//! Calls of built-in functions that Python runs and no later stage builds yet (roadmap
//! 1.9.1420, issue #2071).
//!
//! `list(xs)`, `tuple(xs)`, `dict(d)`, `str(5)`, `bool(xs)` and a few others are correct Python,
//! so each passed `check` and then stopped `build` with "lowering does not handle ... yet". Each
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
    /// the build. `str(value)` of a type parameter's value is refused for every `T`, since the
    /// f-string that the hint names builds for each of them (roadmap 1.7.32).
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
            ("list", TypeKind::List(_)) => "copy it: `xs.copy()`",
            ("list", _) => "loop over it and append each item",
            ("tuple", _) => {
                "a tuple's length is part of its type, so write its items, `(a, b)`, or keep a list"
            }
            ("dict", TypeKind::Dict { .. }) => "copy it: `d.copy()`",
            ("dict", _) => "start from `d: dict[str, i64] = {}` and store each item in a loop",
            ("len", TypeKind::Tuple(_)) => {
                "a tuple's length is part of its type, so write the number"
            }
            ("str", _) if is_file(self, ty) => "read its text: `f.read()`",
            // The check that a function is shown says more about one.
            ("str", _) if relations::holds_function(self.db, ty) => return None,
            ("str", TypeKind::Str) => return None,
            ("str", _)
                if !self.is_path(ty) && !self.is_text_array(ty) && !self.is_device_array(ty) =>
            {
                "write it as text: `f\"{x}\"`"
            }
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
            "list" | "dict" | "str" | "tuple" | "len" | "abs" => "give it one value",
            "min" | "max" | "round" if count == 0 => "give it a value",
            _ => return None,
        };
        let message = format!("`{name}` of {count} values is not built");
        Some(
            self.lowerer
                .error(node, &message, "wrong number of values", Some(hint)),
        )
    }
}
