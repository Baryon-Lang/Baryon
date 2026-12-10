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
use std::collections::BTreeMap;
use syntax::{NodeId, Role, SyntaxKind};

/// What was moved where a loop's body jumps: at each `continue`, and at each `break`.
#[derive(Default)]
pub(super) struct Jumps {
    /// The variables moved on some path that reaches a `continue`, with where each moved.
    pub(super) continues: BTreeMap<NodeId, NodeId>,
    /// The variables moved on some path that reaches a `break`, with where each moved.
    pub(super) breaks: BTreeMap<NodeId, NodeId>,
    /// How many `with` blocks were open when the loop began: a jump leaves those past that
    /// many.
    pub(super) held: usize,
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
    /// leaves each `with` block inside the loop, so a name such a block's end consumes gets
    /// that end's mark (roadmap 1.9.368).
    pub(super) fn jump(&mut self, statement: NodeId) {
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
            &mut jumps.breaks
        } else {
            &mut jumps.continues
        };
        for (binding, site) in moved {
            into.entry(binding).or_insert(site);
        }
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
            if entry.moved.contains_key(&binding)
                || !entry.assigned.contains(&binding)
                || self.pass_use(statement, binding) != Use::Read
            {
                continue;
            }
            let name = self.tree.text(binding, self.text);
            let message = format!("`{name}` is moved in one pass of the loop and read in the next");
            self.lowerer.error(
                site,
                &message,
                "moved here, inside a loop",
                Some(
                    "move a copy, `.copy()`, or assign the variable a new value on every path \
                     before the loop's next pass",
                ),
            );
        }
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
