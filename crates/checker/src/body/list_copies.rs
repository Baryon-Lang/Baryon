//! Slices, `+` and `*` of lists whose elements own memory (language reference, "Lists", roadmap
//! 1.7.83): a compile error that shows the copies to write.
//!
//! Python's new list holds the same objects as the old one. Baryon has no shared objects, so each
//! element would have to be copied, and a copy of a list of images can be gigabytes. Numbers,
//! other copy types and texts are copied without being asked; a struct, an array or a list is
//! copied only where the program says so, as everywhere else. The chief designer chose the error
//! over the hidden cost.

use super::{Body, relations};
use crate::copies::no_copy;
use crate::forms::is_copy;
use syntax::{NodeId, Operator, Role, SyntaxKind};
use types::{Key, Type, TypeKind};

impl<'db> Body<'db> {
    /// Reports the slice `node` of a list of type `list`, `ps[1:]`, when it would copy elements
    /// that own memory. The target of an assignment, `ps[1:] = others`, reads none.
    pub(super) fn list_sliced(&mut self, node: NodeId, list: Type<'db>) {
        if self.tree.node(node).role() == Role::Target {
            return;
        }
        let Some(element) = self.owning_element(list) else {
            return;
        };
        let hint = self
            .slice_positions(node)
            .and_then(|(values, index, positions)| {
                let read = format!("{values}[{index}]");
                if self.tree.node(node).role() == Role::Iterator {
                    return Some(format!(
                        "loop over the positions, `for {index} in {positions}`, and read `{read}`, \
                         which copies nothing"
                    ));
                }
                let copy = self.element_copied(&read, element)?;
                Some(format!(
                    "write the copies out: `[{copy} for {index} in {positions}]`; to copy \
                     nothing, loop over the positions"
                ))
            })
            .unwrap_or_else(|| {
                "loop over the positions, and copy only the elements the new list needs".to_owned()
            });
        self.unasked_copies(node, "a slice", (list, element), &hint);
    }

    /// Reports `star`, the `*rest` of a pattern on a list of type `list`, when the new list it
    /// makes would copy elements that own memory.
    pub(super) fn rest_copied(&mut self, star: NodeId, list: Type<'db>) {
        if let Some(element) = self.owning_element(list) {
            let hint = "write `*_`, which copies nothing, and read the elements from the list";
            self.unasked_copies(star, "a `*` capture", (list, element), hint);
        }
    }

    /// Reports `left operator right` at `node`, where one is a list of type `list`, when it would
    /// copy elements that own memory: those of a joined list that a variable holds, since a new
    /// list gives its elements up, and those of any repeated list.
    pub(super) fn list_joined(
        &mut self,
        node: NodeId,
        operator: Operator,
        (left, right): (NodeId, NodeId),
        list: Type<'db>,
    ) {
        let Some(element) = self.owning_element(list) else {
            return;
        };
        let written = |side: NodeId| self.tree.text(side, self.text);
        let hint = if operator == Operator::Add {
            if !self.is_held(left) && !self.is_held(right) {
                return;
            }
            let [left, right] = [left, right].map(|side| {
                if self.is_held(side) {
                    format!("{}.copy()", self.grouped(side))
                } else {
                    written(side).to_owned()
                }
            });
            format!("write the copies out: `{left} + {right}`")
        } else {
            // A side whose type is not kept is the target of `ps *= 2`, the list.
            let counts = |side: NodeId| {
                let ty = self.typed.expressions.get(&Key(side));
                ty.is_some_and(|ty| !matches!(ty.kind(self.db), TypeKind::List(_)))
            };
            let (values, count) = if counts(left) {
                (right, left)
            } else {
                (left, right)
            };
            let mut items = self.tree.children_with(values, Role::Item);
            let single = match (self.tree.kind(values), items.next(), items.next()) {
                (SyntaxKind::List, Some(item), None) if self.is_held(item) => {
                    self.element_copied(&self.grouped(item), element)
                }
                (SyntaxKind::List, Some(item), None) => Some(written(item).to_owned()),
                _ => None,
            };
            let count = written(count);
            if let Some(item) = single {
                format!("make each element anew: `[{item} for _ in range({count})]`")
            } else {
                match self.element_copied("value", element) {
                    Some(copy) => format!(
                        "write the copies out: `[{copy} for _ in range({count}) for value in {}]`",
                        self.grouped(values)
                    ),
                    None => "build the list in a loop, one element at a time".to_owned(),
                }
            }
        };
        let what = format!("`{}`", operator.symbol());
        self.unasked_copies(node, &what, (list, element), &hint);
    }

    /// Reports `node`, which adds the elements of the list `other`, of type `list`, to another
    /// one, when it would copy elements that own memory. `written` is the statement up to
    /// `other`, and `end` what follows it.
    pub(super) fn list_added(
        &mut self,
        node: NodeId,
        (written, other, end): (&str, NodeId, &str),
        list: Type<'db>,
    ) {
        if let Some(element) = self.owning_element(list)
            && self.is_held(other)
        {
            let values = self.grouped(other);
            let hint = format!("write the copies out: `{written}{values}.copy(){end}`");
            let what = if end.is_empty() { "`+=`" } else { "`extend`" };
            self.unasked_copies(node, what, (list, element), &hint);
        }
    }

    /// The error for `node`, where `what`, such as "a slice", would copy the elements, of type
    /// `element`, of a list of type `list`. An element that has no copy says so instead of
    /// `hint`, which writes the copies.
    fn unasked_copies(
        &mut self,
        node: NodeId,
        what: &str,
        (list, element): (Type<'db>, Type<'db>),
        hint: &str,
    ) {
        let plain = self.plain_struct(element);
        let which = if plain.is_some() {
            "are not `Copy`"
        } else {
            "own memory"
        };
        let message = format!(
            "{what} of a `{}` would copy elements that {which}",
            self.show(list)
        );
        let reason = no_copy(self.db, self.lowerer.package, element).map(|why| why.note(self.db));
        let hint = match (reason, plain) {
            (Some(reason), _) => reason,
            (None, Some(name)) => format!(
                "{hint}. Or let every copy be made unasked, as a number's is: \
                 `class {name}(Struct, Copy)`"
            ),
            (None, None) => hint.to_owned(),
        };
        self.lowerer
            .error(node, &message, "not copied unasked", Some(&hint));
    }

    /// The name of `ty` when it is a struct of the program's own that could name `Copy` as it
    /// stands: every field is a copy type, and it has no type parameters, no `copy` and no
    /// `__del__` of its own.
    fn plain_struct(&self, ty: Type<'db>) -> Option<String> {
        let TypeKind::Struct(nominal) = ty.kind(self.db) else {
            return None;
        };
        let package = self.lowerer.package;
        let library = nominal.file.source(self.db).name().starts_with("<std>");
        if library || !nominal.arguments.is_empty() {
            return None;
        }
        let own = |name| crate::embed::own(self.db, package, nominal, name).is_some();
        let fields = crate::embed::fields(self.db, package, nominal);
        let plain = !own("copy")
            && !own("__del__")
            && fields.iter().all(|&(_, field)| is_copy(self.db, field));
        plain.then(|| self.show(ty))
    }

    /// An expression that copies the element `text` of type `element`, as
    /// [`copy_expression`](Self::copy_expression) says. `None` also for one that may be `None`,
    /// or a tuple with such an item, whose copy takes more than an expression.
    fn element_copied(&self, text: &str, element: Type<'db>) -> Option<String> {
        let optional = |ty: &Type<'db>| matches!(ty.kind(self.db), TypeKind::Optional(_));
        let unnamed = match element.kind(self.db) {
            TypeKind::Tuple(items) => items.iter().any(optional),
            _ => optional(&element),
        };
        if unnamed {
            return None;
        }
        self.copy_expression(text, element, false)
    }

    /// The text of `node` as `.copy()` or a comprehension takes it: in parentheses when it is
    /// more than a name, a field, an element, a call or a list, as `(ps if flag else qs)` is.
    fn grouped(&self, node: NodeId) -> String {
        let text = self.tree.text(node, self.text);
        match self.tree.kind(node) {
            SyntaxKind::Name
            | SyntaxKind::Attribute
            | SyntaxKind::Subscript
            | SyntaxKind::Call
            | SyntaxKind::List
            | SyntaxKind::ListComprehension => text.to_owned(),
            _ => format!("({text})"),
        }
    }

    /// The element type of `list` when its elements own memory and are not texts or `Path`s, which
    /// are texts too. `None` for a type parameter, which each instance settles.
    fn owning_element(&self, list: Type<'db>) -> Option<Type<'db>> {
        let &TypeKind::List(element) = list.kind(self.db) else {
            return None;
        };
        let owning = self.moves(element)
            && !matches!(element.kind(self.db), TypeKind::Str)
            && !self.is_path(element)
            && !relations::is_open(self.db, element);
        owning.then_some(element)
    }

    /// Whether a variable, a field or an element holds the list `node`. A join copies from such
    /// a list, and moves the elements out of any other, as lowering's `joining` module does.
    fn is_held(&self, node: NodeId) -> bool {
        match self.tree.kind(node) {
            SyntaxKind::Subscript => self
                .tree
                .child(node, Role::Index)
                .is_none_or(|index| self.tree.kind(index) != SyntaxKind::Slice),
            SyntaxKind::List
            | SyntaxKind::ListComprehension
            | SyntaxKind::BinaryOperation
            | SyntaxKind::Call => false,
            _ => true,
        }
    }

    /// The slice `node` as a program writes its positions out: the list, a name for a position
    /// and the `range` of them, `("ps", "i", "range(1, len(ps))")`. `None` where that is not a
    /// short expression: a list with no name, or a step that is no number and leaves a bound out.
    fn slice_positions(&self, node: NodeId) -> Option<(&str, &'static str, String)> {
        let list = self.tree.child(node, Role::Value)?;
        let slice = self.tree.child(node, Role::Index)?;
        let values = self.tree.text(list, self.text);
        let whole = self.tree.text(node, self.text);
        let named = |character: char| character.is_alphanumeric() || character == '_';
        if !values.chars().all(|next| named(next) || next == '.') || whole.contains('\n') {
            return None;
        }
        let index = ["i", "j", "k", "position"]
            .into_iter()
            .find(|&name| whole.split(|next| !named(next)).all(|word| word != name))?;
        let text = |role: Role| {
            self.tree
                .child(slice, role)
                .map(|bound| self.tree.text(bound, self.text))
        };
        // A bound written `-1` counts from the end.
        let bound = |role: Role| {
            text(role).map(|text| match text.strip_prefix('-') {
                Some(back) if back.parse::<u64>().is_ok() => format!("len({values}) - {back}"),
                _ => text.to_owned(),
            })
        };
        let step = text(Role::Step).filter(|&step| step != "1");
        let forward = step.is_none_or(|step| step.parse::<u64>().is_ok());
        let backward = step.is_some_and(|step| {
            step.strip_prefix('-')
                .is_some_and(|step| step.parse::<u64>().is_ok())
        });
        let (default_start, default_stop) = match (forward, backward) {
            (true, _) => ("0".to_owned(), format!("len({values})")),
            (_, true) => (format!("len({values}) - 1"), "-1".to_owned()),
            _ if text(Role::Lower).is_some() && text(Role::Upper).is_some() => {
                (String::new(), String::new())
            }
            _ => return None,
        };
        let start = bound(Role::Lower).unwrap_or(default_start);
        let end = bound(Role::Upper).unwrap_or(default_stop);
        let positions = match step {
            Some(step) => format!("range({start}, {end}, {step})"),
            None if start == "0" => format!("range({end})"),
            None => format!("range({start}, {end})"),
        };
        Some((values, index, positions))
    }
}
