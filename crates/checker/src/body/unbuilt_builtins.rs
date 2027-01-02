//! Calls of built-in functions that Python runs and no later stage builds yet (roadmap
//! 1.9.1420, issue #2071).
//!
//! `list(xs)`, `tuple(xs)`, `dict(d)`, `bool(xs)` and a few others are correct Python,
//! so each passed `check` and then stopped `build` with "the compiler cannot handle ... yet". Each
//! is a check error here, with what to write instead, until lowering learns it. A kind of value
//! that Python refuses too, as in `list(5)`, is reported first, by the `builtin_kinds` module.
//!
//! ```text
//! error: `list` of `str` is not built yet
//! ```

use super::calls::Arguments;
use super::{Body, relations};
use syntax::NodeId;
use types::{Primitive, StandardType, Type, TypeKind};

impl<'db> Body<'db> {
    /// Reports the call `node` of the built-in `name` with `arguments`, whose types are `types`,
    /// positional then keyword, when no later stage builds it, and returns the error type; `None`
    /// when it builds, or is for another check to judge.
    ///
    /// `min`, `max` and `sorted` of a list whose items Python orders, such as `str`s, are left to
    /// the build.
    pub(super) fn unbuilt_builtin(
        &mut self,
        node: NodeId,
        name: &str,
        arguments: &Arguments,
        types: &[Type<'db>],
    ) -> Option<Type<'db>> {
        let arguments = arguments.positional.as_slice();
        let types = types.get(..arguments.len())?;
        if types.iter().any(|&ty| relations::is_unknown(self.db, ty)) {
            return None;
        }
        let is_file = |body: &Self, ty: Type<'db>| {
            matches!(ty.kind(body.db), TypeKind::Standard(StandardType::File))
        };
        if name == "print" {
            let file = types.iter().position(|&ty| is_file(self, ty))?;
            return Some(self.not_walked(name, arguments[file], "a file", "print `f.read()`"));
        }
        if name == "Fixed" {
            let hint = "name the type and give it the numbers: `Vec3 = Fixed[f64, (3,)]`, then \
                        `Vec3(1.0, 2.0, 3.0)`";
            let message = "`Fixed(...)` has no element type and shape";
            return Some(
                self.lowerer
                    .error(node, message, "which `Fixed`?", Some(hint)),
            );
        }
        let (&[argument], &[ty]) = (arguments, types) else {
            return self.wrong_count(node, name, types.len());
        };
        let parameter = matches!(ty.kind(self.db), TypeKind::Parameter { .. });
        let hint = match (name, ty.kind(self.db)) {
            ("list" | "min" | "max", _) if is_file(self, ty) => {
                "read its lines into a list first: `lines = f.readlines()`"
            }
            ("list", _) => "loop over it and append each item",
            ("tuple", _) => {
                "a tuple's length is part of its type, so write its items, `(a, b)`, or keep a list"
            }
            ("dict", _) => "it takes a list of pairs, `zip(keys, values)` or another `dict`",
            ("len", TypeKind::Tuple(items))
                if items
                    .iter()
                    .any(|item| matches!(item.kind(self.db), TypeKind::Unpacked(_))) =>
            {
                "how many items `*Ts` stands for is known only at each call"
            }
            ("str", _) if is_file(self, ty) => "read its text: `f.read()`",
            ("bool", kind)
                if !parameter && !matches!(kind, TypeKind::Primitive(Primitive::Bool)) =>
            {
                "write the test: `x != 0` for a number, or `len(xs) > 0` for a list"
            }
            ("min" | "max", TypeKind::DataFrame { .. }) => {
                "take one column's: `df[\"price\"].max()`"
            }
            _ => return None,
        };
        let shown = format!("`{}`", self.show(ty));
        Some(self.not_walked(name, argument, &shown, hint))
    }

    /// Reports the call `node` of the built-in `name` with `count` values where it takes one, as
    /// in `len()`, which stopped the build too. `None` for a built-in that takes several.
    fn wrong_count(&mut self, node: NodeId, name: &str, count: usize) -> Option<Type<'db>> {
        let hint = match name {
            "list" if count == 0 => "write an empty list as `xs: list[i64] = []`",
            "dict" if count == 0 => "write an empty dict as `d: dict[str, i64] = {}`",
            "str" if count == 0 => "write empty text as `\"\"`",
            "list" | "dict" | "str" | "repr" | "tuple" | "len" | "abs" => "give it one value",
            "min" | "max" | "round" if count == 0 => "give it a value",
            _ => return None,
        };
        let message = format!("`{name}` of {count} values is not built");
        Some(
            self.lowerer
                .error(node, &message, "wrong number of values", Some(hint)),
        )
    }

    /// The type of the call `node` of the built-in `name`, with arguments of `types`, that no other
    /// check took: unknown, and an error for a name that stands in types, in the bases of a class
    /// or before a function, such as `Raises`, `Hashable` and `property`, which makes no value
    /// (roadmap 1.9.2281).
    pub(super) fn makes_no_value(
        &mut self,
        node: NodeId,
        name: &str,
        types: &[Type<'db>],
    ) -> Type<'db> {
        let hint = match name {
            "Self" => "write the name of the class itself",
            "Exception" | "Warning" => {
                "write a class that says what went wrong, `ValueError(\"...\")` or one of your own"
            }
            "File" => "`open(path)` gives one",
            "Borrow" | "Callable" | "Dyn" | "Final" | "InOut" | "Owned" | "Raises" => {
                "it says something about a type, where the type is written"
            }
            "Copy" | "Embed" | "Enum" | "Float" | "Hashable" | "Number" | "Protocol" | "Struct"
            | "VectorSpace" => {
                "it says what a class or a type parameter is: `class Point(Struct):`"
            }
            "bench" | "builtin" | "default_types" | "elementwise" | "layout" | "property"
            | "test" => "it stands before a function or a class, after `@`",
            "unsafe" => "it opens a block: `with unsafe:`",
            _ => return self.lowerer.unknown(),
        };
        if types.iter().any(|&ty| relations::is_unknown(self.db, ty)) {
            return self.lowerer.unknown();
        }
        let (message, label) = if matches!(name, "Self" | "Exception" | "Warning") {
            (format!("`{name}(...)` is not built yet"), "not built yet")
        } else {
            (format!("`{name}(...)` makes no value"), "not a function")
        };
        self.lowerer.unbuilt(node, &message, label, Some(hint))
    }
}
