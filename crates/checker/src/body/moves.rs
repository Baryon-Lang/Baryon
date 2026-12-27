//! Moves (language reference, "Values and references", "Moves" and "Parameters"): a value that
//! is not a copy type moves when it is assigned, returned, passed as `Owned`, or placed in a
//! struct, tuple or list being built. After a move, the old owner holds nothing until it is
//! assigned again, and reading it is an error that points at the move:
//!
//! ```text
//! error: `a` was moved
//!    |
//! 11 |     b = a
//!    |         - `a` moved here
//! 12 |     total = a.sum()
//!    |             ^ read after the move
//! ```
//!
//! Only a local variable or an `Owned` parameter can be moved. A read-only or `InOut` parameter
//! belongs to the caller, so moving it, including returning it, is an error that suggests a
//! copy. Moving a field out moves the whole struct. Moving an element out of an array or a
//! list is an error, as is moving a field out of an element, `people[0].name`: the container
//! still owns the element and would free it a second time. Keeping a slice is an error too: a
//! slice is a view of its array, a borrow, which can be passed to a call or assigned to but not
//! stored.
//!
//! A variable moved on some path counts as moved after the paths join, and one moved inside a
//! loop, and not assigned again before the loop's next pass, is reported at the move.

use super::Body;
use crate::traits::{Bound, Trait};
use database::Definition;
use diagnostics::Diagnostic;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Key, Mode, StandardType, Type, TypeKind};

impl<'db> Body<'db> {
    /// Whether a value of `ty` moves when it is used as a value, rather than being copied.
    pub(super) fn moves(&self, ty: Type<'db>) -> bool {
        match ty.kind(self.db) {
            // `*Ts` may stand for a `str` or a list, and a generic body is checked once, with the
            // pack unbound, so its values move, as an unbounded `T`'s do (issue #926).
            TypeKind::Str
            | TypeKind::TextArray
            | TypeKind::OptionalArray(_)
            | TypeKind::List(_)
            | TypeKind::Dict { .. }
            | TypeKind::Array { .. }
            | TypeKind::DeviceArray { .. }
            | TypeKind::DataFrame { .. }
            | TypeKind::Standard(_)
            | TypeKind::Unpacked(_) => true,
            TypeKind::Primitive(_)
            | TypeKind::None
            | TypeKind::Enum(_)
            | TypeKind::Fixed { .. }
            | TypeKind::Callable { .. }
            | TypeKind::Function { .. }
            | TypeKind::Unit(_)
            | TypeKind::Unknown => false,
            // A union of `Copy` members is `Copy`; otherwise it moves (decision 0032).
            TypeKind::Tuple(items) | TypeKind::Union(items) => {
                items.iter().any(|&item| self.moves(item))
            }
            // A quantity is its number or its array (decision 0078).
            TypeKind::Optional(value) | TypeKind::Quantity { value, .. } => self.moves(*value),
            TypeKind::Fallible { value, errors } => {
                self.moves(*value) || errors.iter().any(|&error| self.moves(error))
            }
            TypeKind::Struct(_) => !crate::forms::is_copy(self.db, ty),
            // A bound that is not a trait has had its error; its values count as copies.
            TypeKind::Parameter { file, name } => !matches!(
                crate::traits::written_bound(self.db, self.lowerer.package, *file, *name),
                Some(Bound::Other | Bound::Trait(Trait::Copy | Trait::Number | Trait::Float))
            ),
        }
    }

    /// Moves the value of the expression `node`, of type `ty`, when it is not a copy type:
    /// records its variable as moved, or reports a value that cannot be moved.
    pub(super) fn consume(&mut self, node: NodeId, ty: Type<'db>) {
        if self.swapped.is_some_and(|places| places.contains(&node)) {
            return;
        }
        if !self.moves(ty) || self.initializer_field_moved(node) || self.reads_new_value(node, ty) {
            return;
        }
        if self.tree.kind(node) == SyntaxKind::Name && self.is_loop_character(node) {
            return;
        }
        // `Array.arange(6).reshape(2, 3)` is the new array itself (decision 0074).
        if self.reshapes_new_array(node) {
            return;
        }
        self.claimed.push((node, false));
        match self.tree.kind(node) {
            // `a.T` and `a.reshape(...)` borrow the array, as a slice does (decision 0074).
            SyntaxKind::Attribute | SyntaxKind::Call if self.is_array_view(node) => {
                let hint = self.kept_view_advice(node);
                self.lowerer.error(
                    node,
                    "a view of an array cannot be kept",
                    "a view of the array's memory",
                    Some(&hint),
                );
            }
            SyntaxKind::Name | SyntaxKind::Attribute
                if self.borrowed_by_loop(node, "moved")
                    || self.borrowed_by_capture(node, "moved")
                    || self.lent_to_capture(node, "moved") => {}
            SyntaxKind::Name | SyntaxKind::Attribute
                if !self.inside_element(node) && self.held_by_with(node, "moved") => {}
            SyntaxKind::Name => self.move_variable(node, node),
            SyntaxKind::Attribute if self.is_frame_attribute(node) => {}
            SyntaxKind::Attribute if self.kept_within(node).is_some() => {
                self.moved_out_of_kept(node);
            }
            SyntaxKind::Attribute | SyntaxKind::Subscript if self.is_column_read(node) => {
                self.moved_out_of_frame(node);
            }
            // A field of an element, `people[0].name`, is part of the element: moving it out
            // is moving out of an element, the error below.
            SyntaxKind::Attribute if self.inside_element(node) => self.moved_out_of_element(node),
            SyntaxKind::Attribute if self.field_of_destructor(node) => {
                self.moved_out_of_destructor(node);
            }
            SyntaxKind::Attribute => {
                // Moving a field out moves the whole struct: one with a hole cannot be used.
                if let Some(root) = self.place_root(node) {
                    self.move_variable(root, node);
                }
                self.reached_through(node);
            }
            // `a if c else b` keeps whichever branch runs, so each branch is moved: a borrowed
            // element or a variable in either one is the same error as moving it directly.
            SyntaxKind::Conditional => {
                self.kept.insert(node);
                for role in [Role::Value, Role::Else] {
                    if let Some(branch) = self.tree.child(node, role) {
                        self.consume(branch, ty);
                    }
                }
            }
            SyntaxKind::Subscript if self.is_view(node) => {
                // A view borrows the array, and a borrow cannot be stored (reference,
                // "Slices").
                let copy = format!("{}.copy()", self.tree.text(node, self.text));
                let hint = format!(
                    "a slice shows part of an array and holds no numbers of its own; to keep it, copy it: `{}`",
                    self.line_with(node, &copy)
                );
                self.lowerer.error(
                    node,
                    "a slice of an array cannot be kept",
                    "a view of the array's memory",
                    Some(&hint),
                );
            }
            SyntaxKind::Subscript => self.moved_out_of_element(node),
            _ => {}
        }
    }

    /// Whether reading `node`, of type `ty`, gives a new value each time, as `a[mask]` does,
    /// though it is written as a place. Keeping it moves nothing out of `a`, so it is no claim
    /// against another use of `a` in the same call or statement: `S(x.a[mask], x.b[mask])`
    /// was refused after a check of `x` for `None` (roadmap 1.9.2110).
    pub(super) fn reads_new_value(&self, node: NodeId, ty: Type<'db>) -> bool {
        match self.tree.kind(node) {
            // The parts of a `Path`, such as `path.name`, even of a path a loop borrows (roadmap
            // 1.9.31); a property, computed on every read (decision 0083); a quantity's `value`, a
            // copy of its number (decision 0078); and a unit's `physical_type`, which its type
            // tells, even that of an element (issue #3197).
            SyntaxKind::Attribute => {
                self.is_path_part(node)
                    || self.is_property_read(node) && !self.is_kept_read(node)
                    || self.typed.units.contains_key(&Key(node))
                    || self.is_physical_type(node)
            }
            SyntaxKind::Subscript => {
                // `df[i]` is a new struct, `a[mask]` a new array, and `header["OBJECT"]` a call
                // of a library function, as `x[i]` on a struct is of its `__getitem__`, unless that
                // hands out the element itself.
                if self.is_frame_row(node)
                    || self.is_selection(node)
                    || self.typed.calls.contains_key(&Key(node)) && !self.is_class_element(node)
                {
                    return true;
                }
                // `text[i]` is a new `str` of one character, as in Python: a text holds bytes, so
                // there is no `str` inside it to move out. `os.environ["HOME"]` is a new `str`,
                // and an element of an array of text with missing values is read as a copy, a new
                // `str | None`.
                let from_copies = self.tree.child(node, Role::Value).is_some_and(|value| {
                    self.is_environ(value)
                        || self.typed.expression(value).is_some_and(|array| {
                            matches!(
                                array.kind(self.db),
                                TypeKind::OptionalArray(_) | TypeKind::Str
                            )
                        })
                });
                // A slice of a list is a new list, and of a `str` or a text array a new one of
                // those, as in Python; a slice of any other array is a view.
                from_copies
                    || self.copied_items.contains(&node)
                    || self.is_view(node)
                        && matches!(
                            ty.kind(self.db),
                            TypeKind::List(_) | TypeKind::Str | TypeKind::TextArray
                        )
            }
            _ => false,
        }
    }

    /// Reports `node`, the value a `@cached_property` keeps or a field of it, moved out of the
    /// struct, which still owns it.
    fn moved_out_of_kept(&mut self, node: NodeId) {
        let hint = self.copy_advice(node, "take a copy instead");
        self.lowerer.error(
            node,
            "the value a `@cached_property` keeps cannot be moved out of its struct",
            "moved out here",
            Some(&hint),
        );
    }

    /// Reports `node`, a field moved out of a value whose class has `__del__`.
    fn moved_out_of_destructor(&mut self, node: NodeId) {
        let hint = format!(
            "`__del__` runs on the whole value when it is dropped (decision 0063); {}",
            self.copy_advice(node, "move a copy instead")
        );
        self.lowerer.error(
            node,
            "a field cannot be moved out of a value whose class has `__del__`",
            "moved out here",
            Some(&hint),
        );
    }

    /// Reports `node`, an element or a field of one, moved out of its container. The container
    /// still owns the element and frees it, so the move would free it twice; a copy is the
    /// way to keep it.
    fn moved_out_of_element(&mut self, node: NodeId) {
        let holder = self.holder(node);
        let hint = self
            .typed
            .expressions
            .get(&Key(node))
            .and_then(|&ty| self.axes_note(ty, &self.quoted(node)))
            .unwrap_or_else(|| {
                let copy = self.copy_advice(node, "move a copy instead");
                let text = self
                    .typed
                    .expression(node)
                    .is_none_or(|ty| matches!(ty.kind(self.db), TypeKind::Str));
                if text || self.place_root(node).is_none() || self.copy_of(node).is_none() {
                    copy
                } else {
                    // In Python both names would show the change.
                    format!(
                        "{copy}; changing the copy leaves `{}` as it is",
                        self.quoted(holder)
                    )
                }
            });
        let (element, holder) = (self.quoted(node), self.quoted(holder));
        let message = if holder == "value" {
            // Too long to repeat, or spread over lines.
            "a value cannot be moved out of an element".to_owned()
        } else {
            format!("`{element}` belongs to `{holder}`, so it cannot be moved out")
        };
        self.lowerer
            .error(node, &message, "moved out of an element", Some(&hint));
    }

    /// The value whose element `node` is, or is a part of: `sys.argv` for `sys.argv[1]`, `people`
    /// for `people[0].name`, and `line.split(",")` for `line.split(",")[0]`.
    fn holder(&self, node: NodeId) -> NodeId {
        let mut holder = node;
        let mut part = node;
        while matches!(
            self.tree.kind(part),
            SyntaxKind::Attribute | SyntaxKind::Subscript
        ) && let Some(value) = self.tree.child(part, Role::Value)
        {
            if self.tree.kind(part) == SyntaxKind::Subscript {
                holder = value;
            }
            part = value;
        }
        holder
    }

    /// Whether the subscript `node` is a slice, `a[1:n]` or `grid[:, 0]`, or adds a new axis,
    /// `b[:, None]`, or leaves dimensions out, `m[0]`: a view of its array rather than an element.
    pub(super) fn is_view(&self, node: NodeId) -> bool {
        let Some(index) = self.tree.child(node, Role::Index) else {
            return false;
        };
        let slice =
            |part: NodeId| self.tree.kind(part) == SyntaxKind::None || self.takes_range(part);
        slice(index)
            || (self.tree.kind(index) == SyntaxKind::Tuple
                && self.tree.children_with(index, Role::Item).any(slice))
            || self.leaves_dimensions(node)
    }

    /// The variable a place such as `atoms.forces[i]` or `a.reshape(4)` starts at: its `Name`
    /// node, or `None` when it starts at something else, such as another call.
    pub(super) fn place_root(&self, node: NodeId) -> Option<NodeId> {
        match self.tree.kind(node) {
            SyntaxKind::Name => Some(node),
            SyntaxKind::Attribute | SyntaxKind::Subscript => {
                self.place_root(self.tree.child(node, Role::Value)?)
            }
            // `a.reshape(...)` is a view of `a`'s memory, so it is a place in `a` (decision
            // 0074), as `a.T` is through the arm above.
            SyntaxKind::Call if self.is_array_view(node) => {
                let function = self.tree.child(node, Role::Function)?;
                self.place_root(self.tree.child(function, Role::Value)?)
            }
            _ => None,
        }
    }

    /// Moves the variable named at `name`, at the move site `site`: all of it, or the field of
    /// it that `site` names.
    fn move_variable(&mut self, name: NodeId, site: NodeId) {
        let Some(&Definition::Local(binding)) = self.lowerer.definition(name) else {
            return;
        };
        if self.captured_by_lambda((site, binding), "moved") {
            return;
        }
        let text = self.tree.text(name, self.text);
        match self.modes.get(&binding) {
            Some(Mode::Borrow) => {
                let message =
                    format!("`{text}` is borrowed from the caller, so it cannot be moved");
                let copy = self.copy_advice(site, "move a copy instead");
                let hint = if self.in_lambda() {
                    copy
                } else {
                    let owned = if text == "self" {
                        "Self"
                    } else {
                        self.declared_type(binding)
                    };
                    format!(
                        "a call only lends its values, so the function cannot store or return \
                         one; {copy}, or take it over with `{text}: Owned[{owned}]`"
                    )
                };
                self.lowerer
                    .error(site, &message, "moved here", Some(&hint));
            }
            Some(Mode::InOut) => {
                let message = format!(
                    "`{text}` is borrowed from the caller as `InOut`, so it cannot be moved"
                );
                let hint = format!(
                    "{}, or assign it a new value in place",
                    self.copy_advice(site, "move a copy instead")
                );
                self.lowerer
                    .error(site, &message, "moved here", Some(&hint));
            }
            Some(Mode::Owned) | None => {
                self.state.moved.insert(binding, site);
            }
        }
    }

    /// Reports a read, at `node`, of the variable `binding` after it was moved, and forgets the
    /// move so that each move is reported once.
    pub(super) fn read_moved(&mut self, node: NodeId, binding: NodeId) {
        let Some(site) = self.state.moved.remove(&binding) else {
            return;
        };
        let name = self.tree.text(node, self.text);
        if self.loop_ends.contains(&site) {
            let diagnostic = Diagnostic::error(format!("`{name}` is read after its loop ended"))
                .with_primary(self.tree.span(node), "read after the loop")
                .with_secondary(
                    self.tree.span(site),
                    format!("`{name}` borrows each element only while the loop runs"),
                )
                .with_note(format!(
                    "to keep an element, copy it inside the loop: `last = {name}.copy()`"
                ));
            self.lowerer.diagnostics.push(diagnostic);
            return;
        }
        if self.with_ends.contains(&site) {
            let file = self.locals.get(&binding).is_some_and(|ty| {
                matches!(ty.kind(self.db), TypeKind::Standard(StandardType::File))
            });
            let ends = if file {
                format!("`{name}` is closed when the block ends")
            } else {
                format!("`__exit__` takes `{name}` as `Owned` when the block ends")
            };
            let diagnostic =
                Diagnostic::error(format!("`{name}` is read after its `with` block ended"))
                    .with_primary(self.tree.span(node), "read after the block")
                    .with_secondary(self.tree.span(site), ends)
                    .with_note("read what you need from it inside the block (decision 0053)");
            self.lowerer.diagnostics.push(diagnostic);
            return;
        }
        let standard = self
            .locals
            .get(&binding)
            .and_then(|ty| match ty.kind(self.db) {
                TypeKind::Standard(standard) => Some(*standard),
                _ => None,
            });
        let advice = if standard == Some(StandardType::Philox) {
            // A generator has no copy: two copies would draw the same numbers (decision 0028).
            "a generator cannot be copied, so no two draw the same numbers; make another with its \
             own `stream`"
                .to_owned()
        } else if standard == Some(StandardType::File) {
            "a file has one owner, and `close()` or `with` ends it; open it again to read it again"
                .to_owned()
        } else {
            format!(
                "a value has one owner, so once it is moved `{name}` no longer holds it; {}",
                self.copy_advice(site, "to keep both, move a copy")
            )
        };
        let diagnostic = Diagnostic::error(format!("`{name}` was moved"))
            .with_primary(self.tree.span(node), "read after the move")
            .with_secondary(self.tree.span(site), format!("`{name}` moved here"))
            .with_note(advice);
        self.lowerer.diagnostics.push(diagnostic);
    }
}

/// The words for reading the `T | None` that `place` writes where it is.
pub(super) fn matched(place: &str) -> String {
    format!("read it where it is, with `match {place}:`, `case None:` and `case value:`")
}
