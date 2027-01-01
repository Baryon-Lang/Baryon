//! Moves inside loops: a variable a loop moves is reported when a later pass may read it
//! before assigning it again (language reference, "Values and references", "Moves").
//!
//! The walk of a loop body ends with what is known on the path that falls off its end, and a
//! `continue` or `break` ends a path early, so each records what was moved where it jumps
//! (`Jumps`). A move counts for the next pass when the end of the body or a `continue` holds
//! it; after the loop, every path out counts, `break` included. A pass reads the moved value
//! when, walking its statements in order, some path reaches a read of the variable before an
//! assignment to it (`first_use`): a conditional assignment, or one that a `continue` skips,
//! does not make the value whole again (roadmap 1.9.110).

use super::Body;
use super::flow::State;
use database::Definition;
use std::collections::{BTreeMap, BTreeSet};
use syntax::{NodeId, Role, SyntaxKind};
use types::Type;

/// What was moved where a loop's body jumps, at each `continue` and at each `break`, and what is
/// known at each `break`.
#[derive(Default)]
pub(super) struct Jumps<'db> {
    /// The variables moved on some path that reaches a `continue`, with where each moved.
    pub(super) continues: BTreeMap<NodeId, NodeId>,
    /// The variables moved on some path that reaches a `break`, with where each moved.
    pub(super) breaks: BTreeMap<NodeId, NodeId>,
    /// Each `break`, with what is known on every path that reaches it.
    pub(super) exits: Vec<(NodeId, State<'db>)>,
    /// The variables assigned at the end of a `while` loop's body.
    pub(super) assigned: BTreeSet<NodeId>,
    /// How many `with` blocks were open when the loop began: a jump leaves those past that
    /// many.
    pub(super) held: usize,
    /// How many `with` blocks whose end can fail were open when the loop began: a jump runs
    /// the ends of those past that many.
    pub(super) ends: usize,
    /// How many `try` statements enclose the loop: the next value's error reaches those.
    pub(super) tries: usize,
    /// The errors fetching the loop's next value can fail with (`fetch_errors`).
    pub(super) fetch: Vec<Type<'db>>,
}

/// What a stretch of code does with one variable first, on its paths.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Use {
    /// Some path reads it before assigning it.
    Read,
    /// Every path assigns it, or leaves the stretch, before any read.
    Assigned,
    /// Every path leaves the stretch early, through `return`, `raise`, `break` or `continue`,
    /// before reading or assigning it.
    Exits,
    /// Some path reaches the end of the stretch neither reading nor assigning it.
    Neither,
}

/// The use of paths that run one after another: the first that decides.
fn then(first: Use, rest: impl FnOnce() -> Use) -> Use {
    match first {
        Use::Neither => rest(),
        decided => decided,
    }
}

/// The use of alternative paths, one of which runs: a read on any is a read, and the value
/// is whole after them only when every one assigns it or leaves.
fn either(paths: &[Use]) -> Use {
    if paths.contains(&Use::Read) {
        Use::Read
    } else if paths.contains(&Use::Neither) {
        Use::Neither
    } else if paths.iter().all(|&path| path == Use::Exits) {
        Use::Exits
    } else {
        Use::Assigned
    }
}

impl<'db> Body<'db> {
    /// Records what is moved at a `continue` or a `break` of the innermost loop. The jump
    /// leaves each `with` block inside the loop, so a name such a block's end consumes gets its
    /// mark (roadmap 1.9.368). A `finally` inside the loop runs first and takes the jump on.
    pub(super) fn jump(&mut self, statement: NodeId) {
        let Some((ends, tries)) = self.jumps.last().map(|jumps| (jumps.ends, jumps.tries)) else {
            let word = self.tree.text(statement, self.text);
            self.lowerer.error(
                statement,
                &format!("`{word}` is outside a loop"),
                "no loop around it",
                Some("a loop's `else` runs after the loop, so it is not inside it"),
            );
            return;
        };
        if self.jumps_through(statement, tries) {
            return;
        }
        self.block_end_raises(ends);
        if self.tree.kind(statement) != SyntaxKind::Break {
            self.fetch_raises();
        }
        let mut moved = self.state.moved.clone();
        let Some(jumps) = self.jumps.last_mut() else {
            return;
        };
        let ended = self.held.iter().skip(jumps.held);
        for (binding, target) in ended.filter_map(super::managers::Held::consumed) {
            moved.insert(binding, target);
            self.with_ends.insert(target);
        }
        let into = if self.tree.kind(statement) == SyntaxKind::Break {
            jumps.exits.push((statement, self.state.clone()));
            &mut jumps.breaks
        } else {
            &mut jumps.continues
        };
        for (binding, site) in moved {
            into.entry(binding).or_insert(site);
        }
    }

    /// Records the error edge of fetching the innermost loop's next value, from here: the end
    /// of its body or a `continue`, where the next pass fetches it. What is moved here goes
    /// with each `try` around the loop that handles the error (roadmap 1.9.392). Before, only
    /// the fetch before the first pass was recorded, so a handler could read a loop variable
    /// or value the body had moved.
    pub(super) fn fetch_raises(&mut self) {
        let Some(jumps) = self.jumps.last() else {
            return;
        };
        if jumps.fetch.is_empty() {
            return;
        }
        let (tries, ends, errors) = (jumps.tries, jumps.ends, jumps.fetch.clone());
        let start = self.parallel.last().map_or(0, |parallel| parallel.handled);
        self.raise_moves(start..tries.max(start), &errors);
        // The error leaves the `with` blocks around the loop, running their ends.
        self.leave_blocks(tries, ends, &errors);
    }

    /// What a loop at `statement` starts tracking for its `break`s and `continue`s.
    pub(super) fn loop_jumps(&self, statement: NodeId) -> Jumps<'db> {
        Jumps {
            held: self.held.len(),
            ends: self.block_ends.len(),
            tries: self.raised.len(),
            fetch: self
                .fetch_errors
                .get(&statement)
                .cloned()
                .unwrap_or_default(),
            ..Jumps::default()
        }
    }

    /// Checks the loop's body again, with `check`, as a later pass sees it: from the state
    /// before the loop, `self.state`, plus what one pass leaves moved or ended at the end of
    /// its body, `inside`, and at its `continue`s. Each point in the body that can raise then
    /// hands the `try` around it what a later pass has moved by then, as well as what the
    /// first pass has (roadmap 1.9.392): `cat = Cat(...)` then `keep(cat)` after a call that
    /// fails on the second pass leaves `cat` moved for the handler. Before, the body was
    /// checked once, from the first pass's state, and the handler could read freed memory.
    ///
    /// This check changes nothing else: its errors are dropped, since the first check
    /// reported each one, and a move that a later pass reads is reported by `moved_in_loop`.
    /// What one pass leaves is the same for every later pass, so a second check reaches the
    /// fixed point. It runs only when a pass leaves something moved, so a loop nested `d`
    /// deep is checked at most `2^d` times.
    pub(super) fn later_passes(
        &mut self,
        statement: NodeId,
        inside: &State<'db>,
        continues: &BTreeMap<NodeId, NodeId>,
        check: &mut impl FnMut(&mut Self) -> bool,
    ) {
        let mut later = self.state.clone();
        let mut changed = false;
        for (&binding, &site) in inside.moved.iter().chain(continues) {
            if let std::collections::btree_map::Entry::Vacant(entry) = later.moved.entry(binding) {
                entry.insert(site);
                changed = true;
            }
        }
        if !changed {
            return;
        }
        let first = std::mem::replace(&mut self.state, later);
        let reported = self.lowerer.diagnostics.len();
        self.jumps.push(self.loop_jumps(statement));
        check(self);
        self.jumps.pop();
        self.forget_errors(reported);
        self.state = first;
    }

    /// Reports each variable the loop `statement` moved that a later pass may read before
    /// assigning it, given what was known before the loop, `entry`, at the end of its body,
    /// `end`, and at its `continue`s: the next pass would read a moved value.
    pub(super) fn moved_in_loop(
        &mut self,
        statement: NodeId,
        entry: &State<'db>,
        end: &State<'db>,
        continues: &BTreeMap<NodeId, NodeId>,
    ) {
        let mut moved = end.moved.clone();
        for (&binding, &site) in continues {
            moved.entry(binding).or_insert(site);
        }
        for (binding, site) in moved {
            if entry.moved.contains_key(&binding) {
                continue;
            }
            if self.raised_again_in_loop(statement, binding, site) {
                continue;
            }
            if !entry.assigned.contains(&binding) || self.pass_use(statement, binding) != Use::Read
            {
                continue;
            }
            let name = self.tree.text(binding, self.text);
            let message = format!("`{name}` is moved in one pass of the loop and read in the next");
            let hint = format!(
                "the first pass moves the value on, so the next has none; {}, or give `{name}` a \
                 new value on every path before the next pass",
                self.copy_advice(site, "move a copy")
            );
            self.lowerer
                .error(site, &message, "moved here, inside a loop", Some(&hint));
            self.offer_copy(site);
        }
    }

    /// Reports a bare `raise` at `site`, inside the loop `statement`, that moved the error of
    /// an `except` block around the loop, `binding` (its variable, or the block itself when
    /// it names none), when a `try` inside the loop caught it so the loop goes on: the next
    /// pass would raise the moved error again, which frees it twice (roadmap 1.9.1174, Neon's
    /// issue #1605). The `raise` names nothing, so the walk of a pass sees no read of it.
    /// Returns whether `site` is such a `raise`, reported or not.
    fn raised_again_in_loop(&mut self, statement: NodeId, binding: NodeId, site: NodeId) -> bool {
        let bare = self.tree.kind(site) == SyntaxKind::Raise
            && self.tree.child(site, Role::Value).is_none();
        let (around, caught) = (self.tree.span(statement), self.tree.span(binding));
        let inside = around.start() <= caught.start() && caught.end() <= around.end();
        if !bare || inside {
            return false;
        }
        let error = if self.tree.kind(binding) == SyntaxKind::Name {
            format!("the error `{}` holds", self.tree.text(binding, self.text))
        } else {
            "the error this `except` caught".to_owned()
        };
        let message = format!("a bare `raise` in a loop raises {error} again on the next pass");
        self.lowerer.error(
            site,
            &message,
            "moved here, and a `try` inside the loop catches it",
            Some("a bare `raise` moves the error caught, so it can run once; raise a new error"),
        );
        true
    }

    /// What one pass of the loop `statement` does first with the variable `binding`: a `for`
    /// pass assigns its target, then runs the body; a `while` pass checks its condition. A
    /// comprehension's clause has no statements, so anything it moved is read by its next
    /// pass.
    fn pass_use(&self, statement: NodeId, binding: NodeId) -> Use {
        match self.tree.kind(statement) {
            SyntaxKind::For => {
                let target = self.tree.child(statement, Role::Target);
                let assigned =
                    target.map_or(Use::Neither, |target| self.target_use(target, binding));
                then(assigned, || self.block_use(statement, Role::Body, binding))
            }
            SyntaxKind::While => {
                let condition = self.tree.child(statement, Role::Condition);
                then(self.optional_read(condition, binding), || {
                    self.block_use(statement, Role::Body, binding)
                })
            }
            _ => Use::Read,
        }
    }

    /// The use of `binding` by the statements of `parent` in the role `role`, in order.
    fn block_use(&self, parent: NodeId, role: Role, binding: NodeId) -> Use {
        let statements: Vec<NodeId> = self.tree.children_with(parent, role).collect();
        statements
            .into_iter()
            .fold(Use::Neither, |found, statement| {
                then(found, || self.statement_use(statement, binding))
            })
    }

    /// The use of `binding` by one statement.
    fn statement_use(&self, statement: NodeId, binding: NodeId) -> Use {
        let child = |role| self.tree.child(statement, role);
        match self.tree.kind(statement) {
            SyntaxKind::Assign | SyntaxKind::AnnotatedAssign => {
                let value = child(Role::Value);
                then(self.optional_read(value, binding), || {
                    if value.is_none() {
                        return Use::Neither;
                    }
                    let targets: Vec<NodeId> =
                        self.tree.children_with(statement, Role::Target).collect();
                    targets.into_iter().fold(Use::Neither, |found, target| {
                        then(found, || self.target_use(target, binding))
                    })
                })
            }
            // `x += 1` reads `x` before it writes it.
            SyntaxKind::AugmentedAssign => {
                let target = child(Role::Target);
                let read = target.map_or(Use::Neither, |target| self.mentions(target, binding));
                read.max_read(self.optional_read(child(Role::Value), binding))
            }
            SyntaxKind::Break | SyntaxKind::Continue => Use::Exits,
            SyntaxKind::Return | SyntaxKind::Raise => {
                then(self.read_use(statement, binding), || Use::Exits)
            }
            SyntaxKind::If => self.if_use(statement, binding),
            SyntaxKind::For | SyntaxKind::While => self.inner_loop_use(statement, binding),
            SyntaxKind::Try => self.try_use(statement, binding),
            SyntaxKind::With => {
                let items: Vec<NodeId> = self.tree.children_with(statement, Role::Item).collect();
                let header = items.into_iter().fold(Use::Neither, |found, item| {
                    then(found, || {
                        then(
                            self.optional_read(self.tree.child(item, Role::Value), binding),
                            || {
                                self.tree
                                    .child(item, Role::Target)
                                    .map_or(Use::Neither, |target| self.target_use(target, binding))
                            },
                        )
                    })
                });
                then(header, || self.block_use(statement, Role::Body, binding))
            }
            SyntaxKind::Match => self.match_use(statement, binding),
            SyntaxKind::ExpressionStatement
                if child(Role::Value).is_some_and(|value| self.ends_program(value)) =>
            {
                then(self.read_use(statement, binding), || Use::Exits)
            }
            _ => self.read_use(statement, binding),
        }
    }

    /// `if`, `elif` and `else`: each condition runs in turn, and one branch, or none when
    /// there is no `else`.
    fn if_use(&self, statement: NodeId, binding: NodeId) -> Use {
        let mut clauses = vec![statement];
        clauses.extend(self.tree.children_with(statement, Role::Else));
        let mut branches = Vec::new();
        let mut has_else = false;
        for clause in clauses {
            let condition = self.tree.child(clause, Role::Condition);
            if self.optional_read(condition, binding) == Use::Read {
                return Use::Read;
            }
            has_else |= condition.is_none();
            branches.push(self.block_use(clause, Role::Body, binding));
        }
        if !has_else {
            branches.push(Use::Neither);
        }
        either(&branches)
    }

    /// A loop inside the pass: its header runs, its body may run any number of times, none
    /// included, and its `break` and `continue` stay inside it, so only a read counts.
    fn inner_loop_use(&self, statement: NodeId, binding: NodeId) -> Use {
        let header = self
            .optional_read(self.tree.child(statement, Role::Iterator), binding)
            .max_read(self.optional_read(self.tree.child(statement, Role::Condition), binding));
        // A `for` pass assigns its target before its body runs.
        let target = self.tree.child(statement, Role::Target);
        let assigned = target.map_or(Use::Neither, |target| self.target_use(target, binding));
        let body = then(assigned, || self.block_use(statement, Role::Body, binding));
        let otherwise = self.block_use(statement, Role::Else, binding);
        if [header, body, otherwise].contains(&Use::Read) {
            Use::Read
        } else {
            Use::Neither
        }
    }

    /// `try`: the body may stop at any statement and a handler run instead; `else` runs after
    /// a body that finished, and `finally` after all of them.
    fn try_use(&self, statement: NodeId, binding: NodeId) -> Use {
        let body = then(self.block_use(statement, Role::Body, binding), || {
            self.block_use(statement, Role::Else, binding)
        });
        let mut paths = vec![body];
        let handlers: Vec<NodeId> = self.tree.children_with(statement, Role::Handler).collect();
        // A handler may run before the body assigned anything, so it is a path of its own.
        for handler in handlers {
            paths.push(self.block_use(handler, Role::Body, binding));
        }
        let finally = self.block_use(statement, Role::Finally, binding);
        if finally == Use::Read {
            return Use::Read;
        }
        then(either(&paths), || finally)
    }

    /// `match`: the subject, then each case's guard and body, or no case.
    fn match_use(&self, statement: NodeId, binding: NodeId) -> Use {
        if self.optional_read(self.tree.child(statement, Role::Value), binding) == Use::Read {
            return Use::Read;
        }
        let mut paths = vec![Use::Neither];
        let cases: Vec<NodeId> = self.tree.children_with(statement, Role::Case).collect();
        for case in cases {
            if self.optional_read(self.tree.child(case, Role::Condition), binding) == Use::Read {
                return Use::Read;
            }
            paths.push(self.block_use(case, Role::Body, binding));
        }
        either(&paths)
    }

    /// The use of `binding` by an assignment's target: a name assigns it, and a tuple or list
    /// of targets assigns each name in it; a subscript or a field, `x[0]` or `x.a`, reads the
    /// variable it changes part of.
    fn target_use(&self, target: NodeId, binding: NodeId) -> Use {
        match self.tree.kind(target) {
            SyntaxKind::Name => {
                if self.names(target, binding) {
                    Use::Assigned
                } else {
                    Use::Neither
                }
            }
            SyntaxKind::Tuple | SyntaxKind::List | SyntaxKind::Starred => {
                let parts: Vec<NodeId> = self.tree.children(target).collect();
                let uses: Vec<Use> = parts
                    .into_iter()
                    .map(|part| self.target_use(part, binding))
                    .collect();
                if uses.contains(&Use::Read) {
                    Use::Read
                } else if uses.contains(&Use::Assigned) {
                    Use::Assigned
                } else {
                    Use::Neither
                }
            }
            _ => self.mentions(target, binding),
        }
    }

    /// `Read` when `node`, if there is one, reads `binding`, and `Neither` otherwise.
    fn optional_read(&self, node: Option<NodeId>, binding: NodeId) -> Use {
        node.map_or(Use::Neither, |node| self.read_use(node, binding))
    }

    /// `Read` when the name of `binding` appears anywhere inside `node` other than as a name
    /// an assignment binds, and `Neither` otherwise.
    fn read_use(&self, node: NodeId, binding: NodeId) -> Use {
        if self.tree.node(node).role() == Role::Target {
            return match self.target_use(node, binding) {
                Use::Read => Use::Read,
                _ => Use::Neither,
            };
        }
        self.mentions(node, binding)
    }

    /// `Read` when `node` is a name of `binding` or reads it inside, and `Neither` otherwise.
    fn mentions(&self, node: NodeId, binding: NodeId) -> Use {
        if self.names(node, binding) {
            return Use::Read;
        }
        let children: Vec<NodeId> = self.tree.children(node).collect();
        if children
            .into_iter()
            .any(|child| self.read_use(child, binding) == Use::Read)
        {
            Use::Read
        } else {
            Use::Neither
        }
    }

    /// Whether `node` is a name of the variable `binding`.
    fn names(&self, node: NodeId, binding: NodeId) -> bool {
        self.tree.kind(node) == SyntaxKind::Name
            && self.lowerer.definition(node) == Some(&Definition::Local(binding))
    }
}

impl Use {
    /// `Read` when either is, and `Neither` otherwise: for two parts of a header that both
    /// run.
    fn max_read(self, other: Self) -> Self {
        if self == Use::Read || other == Use::Read {
            Use::Read
        } else {
            Use::Neither
        }
    }
}
