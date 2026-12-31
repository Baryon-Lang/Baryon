//! What to write to keep a value that cannot be moved, for the `moves`, `errors`, `lambdas`
//! and `exclusive` modules: a copy, in the program's own line, and a parameter's type as the
//! program wrote it (roadmap 0.8.36). A newcomer who has never met ownership can paste the line
//! in and go on, where `xs.copy()` alone left open where to write it.

use super::Body;
use super::moves::matched;
use crate::copies::{NoCopy, no_copy};
use database::Definition;
use syntax::{NodeId, Operator, Role, SyntaxKind};
use types::{Key, Type, TypeKind};

/// The most characters of a program's line a note repeats; a longer line shows the changed
/// part alone.
const LONGEST_LINE: usize = 72;

impl<'db> Body<'db> {
    /// The program's line with `replacement` in the place of `node`, ready to paste in:
    /// `nights.append(stars.copy())` for the name in `nights.append(stars)`. The replacement
    /// alone where the statement covers several lines or is too long for a note. A comment at
    /// the end of the line is left out.
    pub(super) fn line_with(&self, node: NodeId, replacement: &str) -> String {
        let span = self.tree.span(node);
        let (start, end) = (span.start() as usize, span.end() as usize);
        let from = self.text[..start].rfind('\n').map_or(0, |at| at + 1);
        let to = self.text[start..]
            .find('\n')
            .map_or(self.text.len(), |at| start + at);
        if end > to {
            return replacement.to_owned();
        }
        let before = self.text[from..start].trim_start();
        let after = self.text[end..to].split("  #").next().unwrap_or_default();
        let line = format!("{before}{replacement}{}", after.trim_end());
        let count = |brackets: [char; 3]| line.matches(brackets).count();
        let whole =
            count(['(', '[', '{']) == count([')', ']', '}']) && !line.ends_with(['\\', ',']);
        if whole && line.chars().count() <= LONGEST_LINE {
            line
        } else {
            replacement.to_owned()
        }
    }

    /// What to write for `word = word.strip()` where `word`, the target `node`, borrows an element
    /// of `collection`: the new value takes a name of its own. A copy would be no help, since the
    /// name itself is the loop's.
    pub(super) fn renamed_note(&self, node: NodeId, collection: NodeId) -> String {
        let name = format!("new_{}", self.tree.text(node, self.text));
        let line = self.line_with(node, &name);
        let example = if line.starts_with(&format!("{name} = ")) {
            line
        } else {
            format!("{name} = ...")
        };
        let advice = format!("give the new value a name of its own: `{example}`");
        if self.place_root(collection).is_none() || !self.has_indices(collection) {
            return advice;
        }
        let collection = self.tree.text(collection, self.text);
        format!(
            "{advice}; to change the element, loop over the indices, \
             `for i in range(len({collection})):`, and assign to `{collection}[i]`"
        )
    }

    /// The type of the parameter named at `binding`, as the program wrote it, `list[int]`, or
    /// `...` where the header has none, as `self` has not.
    pub(super) fn declared_type(&self, binding: NodeId) -> &str {
        self.parameter_named(binding)
            .and_then(|parameter| self.tree.child(parameter, Role::Annotation))
            .map_or("...", |annotation| self.tree.text(annotation, self.text))
    }

    /// The parameter of the function being checked whose name is at `binding`, or `None` when
    /// the name is a local variable's.
    fn parameter_named(&self, binding: NodeId) -> Option<NodeId> {
        self.tree
            .child(self.function, Role::Parameters)
            .into_iter()
            .flat_map(|parameters| self.tree.children(parameters))
            .find(|&parameter| self.tree.child(parameter, Role::Name) == Some(binding))
    }

    /// How a function changes what the read-only parameter `name`, at `binding`, holds: the
    /// caller's value through `InOut`, or a copy of its own. A parameter with a default is only
    /// offered a copy, since a call cannot leave out an `InOut`; a dataset, which has no copy,
    /// only the `InOut`.
    pub(super) fn changing_parameter(&self, binding: NodeId, name: &str) -> String {
        let default = self
            .parameter_named(binding)
            .is_some_and(|parameter| self.tree.child(parameter, Role::Default).is_some());
        let copies = self
            .locals
            .get(&binding)
            .is_none_or(|&ty| self.copy_built(ty));
        let caller = format!(
            "to change the caller's value, declare `{name}: InOut[{}]`",
            self.declared_type(binding)
        );
        match (default, copies) {
            (true, true) => format!("change a copy: start with `work = {name}.copy()`"),
            (false, true) => {
                format!("{caller}; to change a copy, start with `work = {name}.copy()`")
            }
            (_, false) => caller,
        }
    }

    /// Whether `node` is a quotient, `len(xs) / 2`, which is a float even of whole numbers.
    pub(super) fn divides(&self, node: NodeId) -> bool {
        self.tree.kind(node) == SyntaxKind::BinaryOperation
            && self.tree.node(node).operator() == Operator::Divide
    }

    /// How to go on when `+=` would give the whole number named at `target` a fraction: start
    /// it as a float, `total = 0.0`, when its first line gave it a whole number, the way a
    /// Python program starts a sum.
    pub(super) fn starts_whole(&self, target: NodeId) -> Option<String> {
        let Some(&Definition::Local(binding)) = self.lowerer.definition(target) else {
            return None;
        };
        let name = self.tree.text(binding, self.text);
        let after = &self.text[self.tree.span(binding).end() as usize..];
        let value = after.lines().next()?.strip_prefix(" = ")?;
        let value = value.split("  #").next()?;
        let whole = !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_digit());
        whole.then(|| {
            format!("`{name}` started as a whole number; start it as a float: `{name} = {value}.0`")
        })
    }

    /// The advice to keep a copy of the value `node` writes, for a hint that suggests moving
    /// one: `lead`, such as "move a copy instead", and the copy, as [`Body::copy_of`] writes
    /// it, in the program's own line ([`Body::line_with`]). A conditional copy, `o.copy() if o is not None else None`, needs an expected type
    /// where it is assigned, so the advice says to annotate the target. A value with no copy,
    /// such as a file, or whose copy is not built, such as a union, gets no code that would not
    /// build: the advice says so instead (roadmap 1.9.217).
    pub(super) fn copy_advice(&self, node: NodeId, lead: &str) -> String {
        // A bare `raise` moved the error it raises, and no copy can be written for it.
        if self.tree.kind(node) == SyntaxKind::Raise {
            return "a bare `raise` hands the error to the next handler; read what you need \
                    from it first"
                .to_owned();
        }
        match self.copy_of(node) {
            Some(copy) if copy.contains(" if ") => {
                let annotation = self.typed.expressions.get(&Key(node)).map_or_else(
                    || "`T | None`".to_owned(),
                    |ty| format!("`{}`", ty.display(self.db)),
                );
                format!(
                    "{lead}: `{copy}`, and annotate the target as {annotation} if you assign it"
                )
            }
            Some(copy) => format!("{lead}: `{}`", self.line_with(node, &copy)),
            None => {
                let ty = self.typed.expressions.get(&Key(node)).copied();
                if ty.is_some_and(|ty| self.held_optional(ty)) {
                    let text = self.tree.text(node, self.text);
                    return format!("{}, and copy it there with `value.copy()`", matched(text));
                }
                let name =
                    ty.map_or_else(String::new, |ty| format!(" of `{}`", ty.display(self.db)));
                if ty.is_some_and(|ty| self.holds_pack(ty)) {
                    // `*Ts` names types known only per call, so no copy can be written.
                    return format!(
                        "a copy{name} is not built, as its types are known only at each call; \
                         restructure so the value has one owner"
                    );
                }
                let copy = if ty.is_some_and(|ty| self.uncopyable(ty)) {
                    "cannot be made"
                } else {
                    "is not built yet"
                };
                format!("a copy{name} {copy}; restructure so the value has one owner")
            }
        }
    }

    /// An expression that copies the value `node` writes, for a hint that suggests moving a
    /// copy: `xs.copy()` for most values. A tuple has no `copy` method yet, so its copy is a
    /// new tuple of copies of its items, `(t[0].copy(), t[1])`, with an item of a copy type
    /// taken as it is. A `T | None` variable is copied where it is not `None`:
    /// `o.copy() if o is not None else None` (roadmap 1.9.83). `None` when the copy is not
    /// built, as of a union, the value has none, as a file, or it takes a `match`, as a
    /// `T | None` in a field or an element.
    pub(super) fn copy_of(&self, node: NodeId) -> Option<String> {
        let text = self.tree.text(node, self.text);
        let ty = self.typed.expressions.get(&Key(node)).copied();
        let name = self.tree.kind(node) == SyntaxKind::Name;
        match ty {
            Some(ty) => self.copy_expression(text, ty, name),
            None => Some(format!("{text}.copy()")),
        }
    }

    /// An expression that copies the value `text`, of type `ty`, as [`Body::copy_of`] says.
    /// `name` says whether `text` is a variable's name, which an `is not None` test narrows.
    pub(super) fn copy_expression(&self, text: &str, ty: Type<'db>, name: bool) -> Option<String> {
        match ty.kind(self.db) {
            TypeKind::Tuple(items) => {
                let parts = items
                    .iter()
                    .enumerate()
                    .map(|(index, &item)| {
                        let part = format!("{text}[{index}]");
                        if self.moves(item) {
                            self.copy_expression(&part, item, false)
                        } else {
                            Some(part)
                        }
                    })
                    .collect::<Option<Vec<String>>>()?;
                let comma = if parts.len() == 1 { "," } else { "" };
                Some(format!("({}{comma})", parts.join(", ")))
            }
            TypeKind::Optional(value) if name && self.moves(*value) => Some(format!(
                "{} if {text} is not None else None",
                self.copy_expression(text, *value, true)?
            )),
            // Only a name is narrowed by a test, so no one expression copies any other.
            TypeKind::Optional(value) if self.moves(*value) => None,
            _ if !self.copy_built(ty) => None,
            _ => Some(format!("{text}.copy()")),
        }
    }

    /// Whether `ty` is a `T | None` whose `T` owns memory and can be copied: in a field or an
    /// element, it is read in place by a `match`, since a name for it would take it out.
    pub(super) fn held_optional(&self, ty: Type<'db>) -> bool {
        matches!(ty.kind(self.db), TypeKind::Optional(value)
            if self.moves(*value) && self.copy_built(*value))
    }

    /// Whether `.copy()` can be written on a value of `ty`, as far as a hint needs to know: a
    /// union has no `copy` method, and a file or a value that holds one has no copy (the
    /// [`copies`](crate::copies) module). A struct that defines `copy` itself has one, whatever
    /// its shape.
    fn copy_built(&self, ty: Type<'db>) -> bool {
        match ty.kind(self.db) {
            TypeKind::Union(_) => !self.moves(ty),
            TypeKind::Unpacked(_) => false,
            _ => !self.uncopyable(ty),
        }
    }

    /// Whether `ty` is or holds a value that has no copy, such as a file.
    fn uncopyable(&self, ty: Type<'db>) -> bool {
        matches!(
            no_copy(self.db, self.lowerer.package, ty),
            Some(NoCopy::Held(_) | NoCopy::Destroyed(_))
        )
    }

    /// Whether `ty` is or holds `*Ts`, as `tuple[f64, *Ts]` does.
    fn holds_pack(&self, ty: Type<'db>) -> bool {
        match ty.kind(self.db) {
            TypeKind::Unpacked(_) => true,
            TypeKind::Tuple(items) => items.iter().any(|&item| self.holds_pack(item)),
            _ => false,
        }
    }
}
