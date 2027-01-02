//! Forms that Python runs and no later stage builds yet, each reported by the check with what to
//! write instead (roadmap 1.9.2288).
//!
//! Each passed `baryon check` and then stopped `baryon build` with "the compiler cannot handle ...
//! yet", a message about the compiler, or with an error of the C compiler. The module
//! `unbuilt_builtins` does the same for calls of built-in functions.
//!
//! ```text
//! error: a `prange` loop inside `enumerate` is not built yet
//! ```

use super::calls::Arguments;
use super::{Body, relations};

use syntax::{NodeId, Role};
use types::{Integer, Mode, Parameter, Primitive, Type, TypeKind, Value};

/// The methods of an array that calculate with its elements or order them, which an array of
/// structs or of `Fixed` arrays does not have.
const OF_NUMBERS: [&str; 10] = [
    "sum", "prod", "min", "max", "argmin", "argmax", "argsort", "unique", "nunique", "dot",
];

/// The methods in [`OF_NUMBERS`] that an array of enum members does not have either. The others
/// take the members' positions in their enum.
const OF_MEMBERS: [&str; 7] = ["sum", "prod", "min", "max", "unique", "nunique", "dot"];

impl<'db> Body<'db> {
    /// Whether the elements of an array, of type `element`, are structs that no check of dates
    /// judges: a class of the program's own or `date`.
    fn undated_struct(&self, element: Type<'db>) -> bool {
        matches!(element.kind(self.db), TypeKind::Struct(_)) && self.dated(element).is_none()
    }

    /// Whether the elements of an array, of type `element`, are `Fixed` arrays.
    fn is_fixed(&self, element: Type<'db>) -> bool {
        matches!(element.kind(self.db), TypeKind::Fixed { .. })
    }

    /// Reports the operator `symbol` at `node` on `left` and `right` when one is an array of
    /// `Fixed` arrays, whose numbers no stage goes through in one operation yet. Adding in place
    /// into an array that a parallel loop accumulates is built. Returns whether it did.
    pub(super) fn works_on_no_vectors(
        &mut self,
        node: NodeId,
        symbol: &str,
        (left, right): (Type<'db>, Type<'db>),
    ) -> bool {
        let of_vectors = |ty: Type<'db>| match ty.kind(self.db) {
            TypeKind::Array { element, .. } => self.is_fixed(*element),
            _ => false,
        };
        let Some(array) = [left, right].into_iter().find(|&ty| of_vectors(ty)) else {
            return false;
        };
        let target = self.tree.child(node, Role::Target);
        if matches!(symbol, "+" | "-") && target.is_some_and(|target| self.accumulates(target)) {
            return false;
        }
        let message = format!("`{symbol}` on `{}` is not built yet", self.show(array));
        let hint = "work on one element at a time: `for i in range(len(r)): r[i] += v[i] * step`";
        self.lowerer
            .unbuilt(node, &message, "not built yet", Some(hint));
        true
    }

    /// Reports `==` or `!=`, written `symbol`, at `node` between two values of one union, `ty`,
    /// and returns whether it did.
    pub(super) fn compares_no_unions(&mut self, node: NodeId, symbol: &str, ty: Type<'db>) -> bool {
        let value = match ty.kind(self.db) {
            TypeKind::Optional(value) => *value,
            _ => ty,
        };
        if !matches!(value.kind(self.db), TypeKind::Union(_)) {
            return false;
        }
        let message = format!("`{symbol}` on `{}` is not built yet", self.show(ty));
        let hint = "find out which member each is with `match`, and compare those";
        self.lowerer
            .unbuilt(node, &message, "not built yet", Some(hint));
        true
    }

    /// Reports the method `name` at `node` on an array of type `base` whose elements, of type
    /// `element`, are structs, `Fixed` arrays or enum members, when it calculates with them, and returns the
    /// error type; `None` for every other method and array.
    pub(super) fn method_of_numbers(
        &mut self,
        node: NodeId,
        name: &str,
        (base, element): (Type<'db>, Type<'db>),
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let member = matches!(element.kind(self.db), TypeKind::Enum(_));
        let whole = self.undated_struct(element) || self.is_fixed(element);
        let refused =
            (whole && OF_NUMBERS.contains(&name)) || (member && OF_MEMBERS.contains(&name));
        if !refused {
            return None;
        }
        self.untyped(arguments);
        let message = format!("`{}` has no `{name}`", self.show(base));
        let hint = if self.is_fixed(element) {
            "make an array of numbers of it first: `Array([item[0] for item in items])`"
        } else {
            "make an array of numbers of it first: `Array([item.x for item in items])`"
        };
        Some(
            self.lowerer
                .unbuilt(node, &message, "not numbers", Some(hint)),
        )
    }

    /// Reports a comparison by `symbol` at `node` of arrays whose elements, of types `left` and
    /// `right`, are structs, and returns whether it did.
    pub(super) fn compares_no_structs(
        &mut self,
        node: NodeId,
        symbol: &str,
        (left, right): (Type<'db>, Type<'db>),
    ) -> bool {
        let Some(element) = [left, right]
            .into_iter()
            .find(|&ty| self.undated_struct(ty))
        else {
            return false;
        };
        let shown = self.show(element);
        let message = format!("`{symbol}` on an array of `{shown}` is not built yet");
        let hint = "compare element by element: `Array([a == b for a, b in zip(first, second)])`";
        self.lowerer
            .unbuilt(node, &message, "not built yet", Some(hint));
        true
    }

    /// Reports `value in array` at `node` when the elements of `array`, of type `element`, are
    /// structs or `Fixed` arrays, or enum members and `value` is no member of that enum. Returns whether it did.
    pub(super) fn holds_no_such(
        &mut self,
        node: NodeId,
        value: Type<'db>,
        (array, element): (Type<'db>, Type<'db>),
    ) -> bool {
        let (message, label, hint) = if self.undated_struct(element) || self.is_fixed(element) {
            let message = format!(
                "`in` on an array of `{}` is not built yet",
                self.show(element)
            );
            let hint = if self.is_fixed(element) {
                "ask each element: `any((item == wanted).all() for item in items)`"
            } else {
                "ask each element: `any(item == wanted for item in items)`"
            };
            (message, "not built yet", Some(hint))
        } else if matches!(element.kind(self.db), TypeKind::Enum(_)) && value != element {
            let message = format!(
                "`in` looks for a `{}` in `{}`, found `{}`",
                self.show(element),
                self.show(array),
                self.show(value)
            );
            (message, "never equal", None)
        } else {
            return false;
        };
        self.lowerer.unbuilt(node, &message, label, hint);
        true
    }

    /// Reports `node`, a value of type `ty` that `print`, `str`, `repr` or an f-string shows, when
    /// it is or holds an array of structs, `Fixed` arrays or enum members, whose text is not built.
    pub(super) fn shows_no_struct_array(&mut self, node: NodeId, ty: Type<'db>) {
        let Some(element) = self.array_of_classes(ty) else {
            return;
        };
        let message = format!("an array of `{}` cannot be shown yet", self.show(element));
        let hint = "show its elements: `for item in items: print(item)`";
        self.lowerer
            .unbuilt(node, &message, "not built yet", Some(hint));
    }

    /// The element type of the first array of structs, `Fixed` arrays or enum members that `ty` is, or holds in a
    /// list, a tuple, a dict or an optional.
    fn array_of_classes(&self, ty: Type<'db>) -> Option<Type<'db>> {
        match ty.kind(self.db) {
            TypeKind::Array { element, .. } => (self.undated_struct(*element)
                || self.is_fixed(*element)
                || matches!(element.kind(self.db), TypeKind::Enum(_)))
            .then_some(*element),
            TypeKind::List(item) | TypeKind::Optional(item) => self.array_of_classes(*item),
            TypeKind::Dict { value, .. } => self.array_of_classes(*value),
            TypeKind::Tuple(items) => items.iter().find_map(|&item| self.array_of_classes(item)),
            _ => None,
        }
    }

    /// Reports the call `iterator` of `name`, `prange` or `simd`, when it is not what the `for`
    /// statement goes over but stands inside `enumerate`, `zip` or `reversed`.
    pub(super) fn wrapped_loop_kind(&mut self, iterator: NodeId, name: &str) {
        let whole = self
            .iterating
            .and_then(|statement| self.tree.child(statement, Role::Iterator));
        if whole.is_none_or(|whole| whole == iterator) {
            return;
        }
        let message = format!("`{name}` inside another iterator is not built yet");
        let hint = format!(
            "let the loop go over `{name}` alone, `for i in {name}(...):`, and read each sequence \
             at `i`"
        );
        self.lowerer
            .unbuilt(iterator, &message, "not built yet", Some(&hint));
    }

    /// Reports what `prange` cannot count yet: integers of a type `element` other than `i64`, and
    /// a step, the third of `arguments`, that is not a constant or is 0.
    pub(super) fn prange_counts(&mut self, arguments: &[NodeId], element: Type<'db>) {
        let int = Primitive::Integer(Integer::I64);
        if let &TypeKind::Primitive(found @ Primitive::Integer(_)) = element.kind(self.db)
            && found != int
            && let Some(&bound) = arguments.last()
        {
            let message = format!("`prange` counts in `i64`, found `{}`", self.show(element));
            let hint = format!("convert it: `int({})`", self.quoted(bound));
            self.lowerer
                .unbuilt(bound, &message, "another integer type", Some(&hint));
        }
        let Some(&step) = arguments.get(2) else {
            return;
        };
        let (message, label, hint) = match self.lowerer.evaluate_quietly(step) {
            Some(Value::Integer(0)) => (
                "`prange` with a step of 0 never ends",
                "a step of 0",
                "leave the step out to count by 1",
            ),
            Some(_) => return,
            None => (
                "the step of `prange` must be a constant",
                "known only when the program runs",
                "count the passes and compute the number from each: `for k in prange(n):`, then \
                 `i = start + k * step`",
            ),
        };
        self.lowerer.unbuilt(step, message, label, Some(hint));
    }

    /// Reports the pattern `node`, several patterns joined by `|`, when one of them binds a name.
    pub(super) fn alternatives_bind_nothing(&mut self, node: NodeId) {
        if self.captured_bindings(node).is_empty() {
            return;
        }
        self.lowerer.unbuilt(
            node,
            "a pattern with `|` that binds a name is not built yet",
            "binds a name",
            Some("write a `case` for each pattern"),
        );
    }

    /// Reports `abs` or `round` with digits, the call `node` of `name`, for a value of type
    /// `value` that Python refuses or that no stage builds: an array of structs, dates, `Fixed`
    /// arrays or enum members for `abs`; anything but a number for `round`. Returns the
    /// error type; `None` for every other value.
    pub(super) fn no_size_of(
        &mut self,
        node: NodeId,
        name: &str,
        value: Type<'db>,
    ) -> Option<Type<'db>> {
        let hint = match value.kind(self.db) {
            TypeKind::Array { element, .. } | TypeKind::Fixed { element, .. }
                if name == "abs"
                    && matches!(
                        element.kind(self.db),
                        TypeKind::Struct(_) | TypeKind::Enum(_)
                    ) =>
            {
                "make an array of numbers of it first: `abs(Array([item.x for item in items]))`"
            }
            TypeKind::Array { element, .. } if name == "abs" && self.is_fixed(*element) => {
                "take it of each element: `[abs(item) for item in items]`"
            }
            TypeKind::Array { .. } | TypeKind::DataFrame { .. } if name == "round" => {
                "it is a method there: `values.round(2)`"
            }
            TypeKind::Fixed { .. } if name == "round" => {
                "round each number of it: `round(values[0], 2)`"
            }
            TypeKind::Primitive(Primitive::Bool) if name == "round" => {
                "a `bool` has no digits to round; `int(value)` is the number"
            }
            // An optional is reported as one that may be `None`, and a number has digits.
            TypeKind::Primitive(_)
            | TypeKind::Quantity { .. }
            | TypeKind::Parameter { .. }
            | TypeKind::Optional(_) => return None,
            _ if name == "round" && !relations::is_unknown(self.db, value) => {
                "`round` takes a number and how many digits to keep: `round(2.718, 2)`"
            }
            _ => return None,
        };
        let message = format!("`{name}` does not take `{}`", self.show(value));
        Some(
            self.lowerer
                .unbuilt(node, &message, "not a number", Some(hint)),
        )
    }

    /// Reports `target @= value`, the statement `node`.
    pub(super) fn product_in_place(&mut self, node: NodeId, (target, value): (NodeId, NodeId)) {
        let (target, value) = (self.quoted(target), self.quoted(value));
        let hint = format!("write the product out: `{target} = {target} @ {value}`");
        self.lowerer
            .unbuilt(node, "`@=` is not built yet", "not built yet", Some(&hint));
    }

    /// Reports the class that the statement `node` defines inside a function.
    pub(super) fn class_in_function(&mut self, node: NodeId) {
        self.lowerer.unbuilt(
            node,
            "a class inside a function is not built yet",
            "not built yet",
            Some("define it at the top of the file, before the function"),
        );
    }

    /// The type of `...` at `node` where a value is meant, which is not built: unknown, after the
    /// error.
    pub(super) fn dots_as_value(&mut self, node: NodeId) -> Type<'db> {
        self.lowerer.unbuilt(
            node,
            "`...` is not built as a value",
            "not a value yet",
            Some("for a value that is not there yet, write `None`"),
        )
    }

    /// Reports the change of the conditional expression `node`: `(a if c else b).append(1)` would
    /// change the variable that its branch names.
    pub(super) fn conditional_changed(&mut self, node: NodeId) {
        self.lowerer.unbuilt(
            node,
            "changing the value of a conditional expression is not built yet",
            "not built yet",
            Some("choose with an `if` statement, and change each value in its own branch"),
        );
    }

    /// Reports the literal text at `node` when it names a character, `"\N{BULLET}"`.
    pub(super) fn named_character(&mut self, node: NodeId) {
        if !names_character(self.tree.text(node, self.text)) {
            return;
        }
        self.lowerer.unbuilt(
            node,
            "a character written by its name, `\\N{...}`, is not built yet",
            "not built yet",
            Some("write the character itself, or its number: `\"\\u2022\"` is a bullet"),
        );
    }

    /// Reports the call `node` of `callee` when it leaves out a parameter that the function
    /// changes, `xs: InOut[list[i64]] = [1]`: the default would be changed where no one sees it.
    pub(super) fn leaves_out_changed(
        &mut self,
        node: NodeId,
        callee: &str,
        parameters: &[Parameter<'db>],
        given: &[bool],
    ) {
        let changed = (parameters.iter().zip(given))
            .find(|(parameter, given)| {
                !**given && parameter.default && parameter.mode == Mode::InOut
            })
            .map(|(parameter, _)| &parameter.name);
        if let Some(name) = changed {
            let message = format!("a call cannot leave out `{name}`, which `{callee}` changes");
            let hint = format!("pass a variable for it: `{name}=work`");
            self.lowerer.unbuilt(
                node,
                &message,
                "an `InOut` argument is missing",
                Some(&hint),
            );
        }
    }
}

/// Whether the literal `written`, as the source spells it, holds an escape `\N{...}`. A literal
/// with a raw part, where a backslash is a character, is left to lowering.
fn names_character(written: &str) -> bool {
    let raw = ["r\"", "r'", "R\"", "R'"];
    if raw.iter().any(|start| written.contains(start)) {
        return false;
    }
    let mut characters = written.chars();
    while let Some(next) = characters.next() {
        if next == '\\' && characters.next() == Some('N') && characters.as_str().starts_with('{') {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::names_character;

    #[test]
    fn only_an_escape_names_a_character() {
        assert!(names_character(r#""a \N{BULLET}""#));
        assert!(names_character(r#""\\\N{BULLET}""#));
        assert!(!names_character(r#""\\N{BULLET}""#));
        assert!(!names_character(r#"r"\N{BULLET}""#));
        assert!(!names_character(r#""a" r"\N{BULLET}""#));
        assert!(!names_character(r#""N{BULLET}""#));
    }
}
