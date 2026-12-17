//! `with` statements (language reference, "Statements", "`with`"; decisions 0036 and 0053).
//!
//! A `with` item is one of three things:
//!
//! - `unsafe`, which allows unchecked indexing in the block;
//! - a file, a `NetCDF` `Dataset` or an `h5by` `File` (the `files` module);
//! - a value of a class that defines `__enter__` and `__exit__`, a context manager
//!   (decision 0053). `__enter__(self: Owned[Self]) -> Self` takes the value and gives it back;
//!   the name after `as` holds it for the block, and lowering calls `__exit__(self)` on it on
//!   every way out of the block.
//!
//! `__exit__` must find its value where `__enter__` left it, so the name after `as` cannot be
//! moved or assigned in the block:
//!
//! ```text
//! error: `log` is held by a `with` block, so it cannot be moved
//!  --> main.byn:3:16
//!   |
//! 3 |         keep = log
//!   |                ^^^ moved here
//!  ::: main.byn:2:31
//!   |
//! 2 |     with Section("solve") as log:
//!   |                              --- `__exit__` is called on `log` when the block ends
//!   = note: keep a copy instead: `log.copy()`
//! ```

use super::calls::Arguments;
use super::exclusive::Passed;
use super::{Body, relations};
use database::Definition;
use diagnostics::Diagnostic;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Callee, Item, Key, Mode, Signature, Type, TypeKind};

/// A variable an enclosing `with` block holds for `__exit__`.
pub(super) struct Held {
    /// The variable's first binding, which the resolver gives every use of it.
    binding: NodeId,
    /// The name after `as` that binds it in the `with` statement.
    target: NodeId,
    /// Whether it is a file `open` gave, which the block's end closes, rather than a value
    /// whose `__exit__` runs then.
    file: bool,
    /// Whether the block's end consumes it: a file, or a value whose `__exit__` takes
    /// `Owned[Self]`. An error out of the block ends it too (the `errors` module).
    pub(super) ends: bool,
}

impl Held {
    /// The variable and its target, when the block's end consumes it.
    pub(super) fn consumed(&self) -> Option<(NodeId, NodeId)> {
        self.ends.then_some((self.binding, self.target))
    }
}

/// A `with` block whose end can fail: an `__exit__` that returns `Raises[None, E]`, or the
/// close of a file. Its error reaches only the `try` statements around the `with`, with what
/// the block moved by then (roadmap 1.9.391). Before, the error was recorded at the `with`
/// item, before the body, so a handler could read a value the body had moved or that
/// `__exit__` had consumed.
///
/// The end runs on every way out of the block, and each records it:
///
/// - falling through, in `with_statement`;
/// - `break` and `continue`, in `jump`, for the blocks inside the loop;
/// - `return`, for every block;
/// - an error raised inside the block that no `try` inside it handles, from a `raise`, a call,
///   an inner block's failing end or an inner loop's next value, in `leave_blocks`, called by
///   `propagate`, `fetch_raises` and `block_end_raises` (1.9.401);
/// - a later item of the same `with` that fails to enter, through `propagate`, since each
///   item's end joins the block as it enters (1.9.401).
///
/// A loop's next value is the other end that runs after its body, recorded by
/// `fetch_raises`; `try` has no `finally` and `match` no end, so no other block runs code on
/// the way out.
pub(super) struct BlockEnd<'db> {
    /// How many `try` statements enclose the `with` statement.
    tries: usize,
    /// The errors its items' ends can fail with.
    errors: Vec<Type<'db>>,
}

/// The two methods of a context manager's class, with the class's type arguments in their
/// signatures.
struct Manager<'db> {
    /// `__enter__` and its signature.
    enter: (Item<'db>, Signature<'db>),
    /// `__exit__` and its signature.
    exit: Signature<'db>,
}

impl<'db> Body<'db> {
    /// `with item, ...: body`: each item in turn, then the block. A context manager's variable
    /// is held for the block, and one whose `__exit__` takes `self` as `Owned` is moved after
    /// it. Returns whether control can reach the end of the statement.
    pub(super) fn with_statement(&mut self, statement: NodeId) -> bool {
        let items: Vec<NodeId> = self.tree.children_with(statement, Role::Item).collect();
        let held = self.held.len();
        let mut consumed = Vec::new();
        let mut ends = Vec::new();
        let mut unsafe_block = false;
        // The block's end is known item by item: when an item fails, the items before it have
        // entered, and their ends run on the way out (roadmap 1.9.401).
        self.block_ends.push(BlockEnd {
            tries: self.raised.len(),
            errors: Vec::new(),
        });
        for item in items {
            self.block_end_so_far(statement, &ends);
            let (Some(value), target) = (
                self.tree.child(item, Role::Value),
                self.tree.child(item, Role::Target),
            ) else {
                continue;
            };
            let ty = self.expression(value, None);
            match self.manager(value, ty) {
                Some(Ok(manager)) => {
                    if let TypeKind::Fallible { errors, .. } = manager.exit.returns.kind(self.db) {
                        ends.extend(errors.iter().copied());
                    }
                    consumed.extend(self.enter(item, (value, ty), target, &manager));
                    continue;
                }
                Some(Err(())) => continue,
                None => {}
            }
            let is_unsafe = self.tree.kind(value) == SyntaxKind::Name
                && self.tree.text(value, self.text) == "unsafe";
            match target {
                Some(target) => {
                    if let Some(ty) = self.with_file(statement, value, ty) {
                        self.wider_with_target(target, ty);
                        self.bind(target, ty, Some(value));
                        // The block's end closes the file, which consumes it, as `__exit__`
                        // taking `Owned[Self]` does: the block holds it, and after the block
                        // it is moved. Before, closing, moving or reassigning `f` in the
                        // block freed it twice, and a use after the block read freed memory
                        // (roadmap 1.9.190, Neon's 1.9.974).
                        if self.tree.kind(target) == SyntaxKind::Name
                            && let Some(&Definition::Local(binding)) =
                                self.lowerer.definition(target)
                        {
                            self.held.push(Held {
                                binding,
                                target,
                                file: true,
                                ends: true,
                            });
                            consumed.push((binding, target));
                        }
                    }
                }
                None if is_unsafe => unsafe_block = true,
                None => {
                    if self.with_file(statement, value, ty).is_some() {
                        self.lowerer.error(
                            value,
                            "a file in `with` needs a name",
                            "not named",
                            Some("name it to use it in the block: `with open(path) as f:`"),
                        );
                    }
                }
            }
        }
        self.block_end_so_far(statement, &ends);
        self.unsafe_blocks += usize::from(unsafe_block);
        let reachable = self.block(statement, Role::Body);
        self.unsafe_blocks -= usize::from(unsafe_block);
        if reachable {
            self.block_end_raises(self.block_ends.len() - 1);
        }
        self.block_ends.pop();
        self.held.truncate(held);
        for (binding, target) in consumed {
            self.consumed_by_with(binding, target);
        }
        reachable
    }

    /// Records that the end of a `with` block consumed the value its `as` target `target`, the
    /// variable `binding`, holds: a file it closed or a manager whose `__exit__` takes
    /// `Owned[Self]`. An `InOut` parameter cannot be left consumed, since the caller still owns
    /// the place and would read or free it again, so binding one there is an error (roadmap
    /// 1.9.1170, Neon's issue #1599).
    fn consumed_by_with(&mut self, binding: NodeId, target: NodeId) {
        if self.modes.get(&binding) == Some(&Mode::InOut) {
            let text = self.tree.text(target, self.text);
            let message = format!(
                "`{text}` is borrowed from the caller as `InOut`, so the end of the `with` block \
                 cannot consume it"
            );
            self.lowerer.error(
                target,
                &message,
                "consumed when the block ends",
                Some("bind the block's value to a name of its own: `with ... as other:`"),
            );
            return;
        }
        self.state.moved.insert(binding, target);
        self.with_ends.insert(target);
    }

    /// The context manager methods of the class of `ty`, the type of the `with` item `value`,
    /// with their signatures checked against decision 0053. `None` when the class defines
    /// neither, so the item is something else; `Err` after reporting a class that defines one
    /// but not the other, or either with another signature.
    fn manager(&mut self, value: NodeId, ty: Type<'db>) -> Option<Result<Manager<'db>, ()>> {
        let (enter, exit) = (
            self.dunder_method(ty, "__enter__"),
            self.dunder_method(ty, "__exit__"),
        );
        if enter.is_none() && exit.is_none() {
            return None;
        }
        let shown = self.show(ty);
        let (Some(enter), Some((_, exit))) = (enter, exit) else {
            let message = format!("`{shown}` needs both `__enter__` and `__exit__` for `with`");
            self.lowerer.error(
                value,
                &message,
                "not a context manager",
                Some(
                    "define `def __enter__(self: Owned[Self]) -> Self` and `def __exit__(self)` \
                    (decision 0053)",
                ),
            );
            return Some(Err(()));
        };
        let none = |ty: Type<'db>| matches!(ty.kind(self.db), TypeKind::None);
        let enter_returns = match enter.1.returns.kind(self.db) {
            TypeKind::Fallible { value, .. } => *value,
            _ => enter.1.returns,
        };
        if !matches!(enter.1.parameters.as_slice(), [only] if only.mode == Mode::Owned)
            || enter_returns != ty
        {
            let message = format!(
                "`{shown}.__enter__` must take `self: Owned[Self]` and return `Self` for `with`"
            );
            self.lowerer.error(
                value,
                &message,
                "used by this `with`",
                Some(
                    "the value moves into the block, and `__exit__` is called on the one \
                    `__enter__` returns: `return self` (decision 0053)",
                ),
            );
            return Some(Err(()));
        }
        let exit_returns = match exit.returns.kind(self.db) {
            TypeKind::Fallible { value, .. } => *value,
            _ => exit.returns,
        };
        if exit.parameters.len() != 1 || !none(exit_returns) {
            let message =
                format!("`{shown}.__exit__` must take only `self` and return `None` for `with`");
            self.lowerer.error(
                value,
                &message,
                "used by this `with`",
                Some(
                    "`__exit__` cannot see or suppress an error; handle errors with `try` around \
                    the `with` (decision 0053)",
                ),
            );
            return Some(Err(()));
        }
        Some(Ok(Manager { enter, exit }))
    }

    /// The `with` item `item` whose value `value`, of type `ty`, is a context manager: records
    /// the call of `__enter__`, which moves the value, binds `target` to what it returns,
    /// checks that the errors of `__enter__` and `__exit__` are handled, and holds `target` for
    /// the block. Returns the variable and its target when `__exit__` takes `self` as
    /// `Owned`, which moves it at the end of the block.
    fn enter(
        &mut self,
        item: NodeId,
        (value, ty): (NodeId, Type<'db>),
        target: Option<NodeId>,
        manager: &Manager<'db>,
    ) -> Option<(NodeId, NodeId)> {
        let (enter, signature) = &manager.enter;
        let receiver = Passed {
            node: value,
            mode: Mode::Owned,
            ty,
        };
        let arguments = Arguments {
            positional: Vec::new(),
            keywords: Vec::new(),
        };
        let returns = self.check_call(
            item,
            "__enter__",
            signature,
            Some(receiver),
            Callee::Method(*enter),
            &arguments,
        );
        if let TypeKind::Fallible { errors, .. } = returns.kind(self.db) {
            let errors = errors.clone();
            self.typed.errors.insert(Key(item), errors.clone());
            self.propagate(item, "`__enter__` can fail with", &errors);
        }
        if let TypeKind::Fallible { errors, .. } = manager.exit.returns.kind(self.db) {
            let errors = errors.clone();
            self.propagate(
                item,
                "`__exit__` at the end of this `with` can fail with",
                &errors,
            );
        }
        // A target that is not one name was reported by the syntax check.
        let target = target.filter(|&target| self.tree.kind(target) == SyntaxKind::Name)?;
        self.wider_with_target(target, ty);
        self.bind(target, ty, Some(value));
        let Some(&Definition::Local(binding)) = self.lowerer.definition(target) else {
            return None;
        };
        let owned = manager
            .exit
            .parameters
            .first()
            .is_some_and(|parameter| parameter.mode == Mode::Owned && self.moves(ty));
        self.held.push(Held {
            binding,
            target,
            file: false,
            ends: owned,
        });
        owned.then_some((binding, target))
    }

    /// Reports `node`, a use that `verb` describes, "moved" or "assigned", when its variable is
    /// held by an enclosing `with` block for `__exit__`. Returns whether it was reported.
    pub(super) fn held_by_with(&mut self, node: NodeId, verb: &str) -> bool {
        let Some(root) = self.place_root(node) else {
            return false;
        };
        let Some(&Definition::Local(binding)) = self.lowerer.definition(root) else {
            return false;
        };
        let Some((target, file)) = self
            .held
            .iter()
            .rev()
            .find(|held| held.binding == binding)
            .map(|held| (held.target, held.file))
        else {
            return false;
        };
        let name = self.tree.text(root, self.text);
        let (ends, advice) = if file {
            (
                format!("`{name}` is closed when the block ends"),
                "use the file inside the block; the block's end closes it".to_owned(),
            )
        } else {
            (
                format!("`__exit__` is called on `{name}` when the block ends"),
                String::new(),
            )
        };
        let advice = if file {
            advice
        } else if verb == "moved" {
            format!(
                "keep a copy instead: `{}.copy()`",
                self.tree.text(node, self.text)
            )
        } else {
            "give the new value another name".to_owned()
        };
        let diagnostic = Diagnostic::error(format!(
            "`{name}` is held by a `with` block, so it cannot be {verb}"
        ))
        .with_primary(self.tree.span(node), format!("{verb} here"))
        .with_secondary(self.tree.span(target), ends)
        .with_note(advice);
        self.lowerer.diagnostics.push(diagnostic);
        true
    }

    /// Reports a `with` target whose variable already has a wider type than the value it is
    /// bound to, as `g: Gate | None` then `with Gate() as g:`. The variable holds the manager
    /// or file for the block and `__exit__` or the close is called on it, which reads it as
    /// its own type; holding it inside a union is not built yet (roadmap 1.9.390). Before, the
    /// program passed `check` and stopped at `build`.
    fn wider_with_target(&mut self, target: NodeId, ty: Type<'db>) {
        let Some(&Definition::Local(binding)) = self.lowerer.definition(target) else {
            return;
        };
        let Some(&held) = self.locals.get(&binding) else {
            return;
        };
        // Another type entirely is the assignment's own error, reported by `bind`.
        if held == ty || !relations::compatible(self.db, held, ty) {
            return;
        }
        let name = self.tree.text(target, self.text);
        let message = format!(
            "`{name}` has type `{}`; binding a `with` value of type `{}` to it is not built yet",
            self.show(held),
            self.show(ty)
        );
        self.lowerer.error(
            target,
            &message,
            "a wider variable",
            Some("give the `with` target a name of its own"),
        );
    }

    /// Sets the errors the end of the innermost `with` block, `statement`, can fail with:
    /// `exits`, those of the `__exit__` methods of its items so far, and the close of each
    /// file among them, which `with_file` records at the statement.
    fn block_end_so_far(&mut self, statement: NodeId, exits: &[Type<'db>]) {
        let mut errors = exits.to_vec();
        if let Some(closes) = self.typed.errors.get(&Key(statement)) {
            errors.extend(closes.iter().copied());
        }
        if let Some(end) = self.block_ends.last_mut() {
            end.errors = errors;
        }
    }

    /// Records the error edge of the end of each `with` block from the `depth`th innermost
    /// outward, as falling through, `break`, `continue` or `return` leaves it: what is moved
    /// here goes with each `try` around that block that handles its end's errors, and the
    /// names held by the blocks left get their end marks (`raise_moves`).
    pub(super) fn block_end_raises(&mut self, depth: usize) {
        let start = self.parallel.last().map_or(0, |parallel| parallel.handled);
        let ends: Vec<(usize, usize, Vec<Type<'db>>)> = self
            .block_ends
            .iter()
            .enumerate()
            .skip(depth)
            .filter(|(_, end)| !end.errors.is_empty())
            .map(|(index, end)| (index, end.tries, end.errors.clone()))
            .collect();
        for (index, tries, errors) in ends {
            self.raise_moves(start..tries.max(start), &errors);
            // A failing end leaves the blocks around this one too, running their ends.
            self.leave_blocks(tries, index, &errors);
        }
    }

    /// Records the ends of the `with` blocks an error leaves: `errors`, raised inside the
    /// first `blocks` blocks of `block_ends` with `from` `try` statements around it, leaves
    /// each such block that no `try` between it and the error handles, and that block's end
    /// runs on the way out. When the end can fail, its error replaces the first, so it goes
    /// with each `try` around the block that handles it with what is moved here, and it
    /// leaves the blocks further out in turn (roadmap 1.9.401). Before, only falling through,
    /// `break`, `continue` and `return` ran a block's end, so a handler for the end's error
    /// could read a value moved before the first error.
    pub(super) fn leave_blocks(&mut self, from: usize, blocks: usize, errors: &[Type<'db>]) {
        let start = self.parallel.last().map_or(0, |parallel| parallel.handled);
        let mut flying: Vec<(Type<'db>, usize)> =
            errors.iter().map(|&error| (error, from)).collect();
        for index in (0..blocks.min(self.block_ends.len())).rev() {
            let (tries, ends) = {
                let end = &self.block_ends[index];
                (end.tries, end.errors.clone())
            };
            // An error cannot leave a parallel loop's body, so a block around it is never
            // left by one (reported in `propagate`).
            if tries < start {
                break;
            }
            if ends.is_empty() {
                continue;
            }
            let leaves = flying.iter().any(|&(error, origin)| {
                !self
                    .handled
                    .get(tries..origin)
                    .unwrap_or_default()
                    .iter()
                    .any(|frame| frame.contains(&error))
            });
            if leaves {
                self.raise_moves(start..tries, &ends);
                flying.extend(ends.into_iter().map(|error| (error, tries)));
            }
        }
    }
}
