//! The number conversions, `f64(n)`, `int(x)` and `float(text)`: calls of a number type's name,
//! which give a number of that type from another number or from the text of one.

use super::Body;
use super::calls::Arguments;
use crate::literals;
use syntax::NodeId;
use types::{Float, Integer, Primitive, Type, TypeKind, Value};

impl<'db> Body<'db> {
    /// The type of `name(value)`, the conversion to the number type `target` that `name` names:
    /// of a number, or of the text of one.
    pub(super) fn number_conversion(
        &mut self,
        node: NodeId,
        name: &str,
        target: Primitive,
        all: &[NodeId],
        types: &[Type<'db>],
    ) -> Type<'db> {
        if let Some(ty) = self.complex_conversion(node, name, target, all, types) {
            return ty;
        }
        if types.len() != 1 {
            let message = format!("`{name}(...)` converts one value, found {}", types.len());
            return self
                .lowerer
                .error(node, &message, "wrong number of arguments", None);
        }
        if matches!(types[0].kind(self.db), TypeKind::Str) {
            return self.number_from_text(node, all[0], (name, target));
        }
        if let Some(ty) = self.conversion_of_parameter(all[0], name, types[0]) {
            return ty;
        }
        Type::new(self.db, TypeKind::Primitive(target))
    }

    /// `int(text)` or `float(text)` (decision 0037): `Raises[int, ValueError]` or
    /// `Raises[float, ValueError]`, since text may not be a number. A literal that writes a
    /// number, `float("nan")`, cannot fail, so it has the plain type. Another number type, such as
    /// `f32(text)`, is an error that names the two that read text.
    fn number_from_text(
        &mut self,
        node: NodeId,
        text: NodeId,
        (name, target): (&str, Primitive),
    ) -> Type<'db> {
        if !matches!(
            target,
            Primitive::Integer(Integer::I64) | Primitive::Float(Float::F64)
        ) {
            let message = format!("`{name}(...)` cannot read a number from a `str`");
            return self.lowerer.error(
                node,
                &message,
                "not `int` or `float`",
                Some("read it with `int(text)` or `float(text)`, then convert the number"),
            );
        }
        let value = Type::new(self.db, TypeKind::Primitive(target));
        if literals::text(self.tree, self.text, text)
            .and_then(|text| number_written(target, &text))
            .is_some()
        {
            return value;
        }
        self.raises_library_error(node, value, "ValueError")
    }
}

/// The library's file and function that read `int(text, base)`.
const IN_BASE: (&str, &str) = ("integer_text", "integer_in_base");

impl<'db> Body<'db> {
    /// The type of the call `node` of `int` with `arguments` when it names a base, `int(text, 16)`
    /// or `int(text, base=16)` (roadmap 1.7.154): a call of the library's function, which raises
    /// `ValueError`. `None` for a call with one value.
    pub(super) fn integer_in_base(
        &mut self,
        node: NodeId,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        if arguments.positional.len() != 2 && self.keyword_value(arguments, "base").is_none() {
            return None;
        }
        let (file, function) = self.library_function(IN_BASE.0, IN_BASE.1)?;
        Some(self.call_item(node, "int", file, function, arguments))
    }

    /// The type of `hex(n)`, `bin(n)` or `oct(n)`, the call `node` of `name` with the arguments
    /// `all` of types `types`: a `str`, for an integer of any type (roadmap 1.7.154).
    pub(super) fn digits_of(
        &mut self,
        node: NodeId,
        name: &str,
        (all, types): (&[NodeId], &[Type<'db>]),
    ) -> Type<'db> {
        let &[ty] = types else {
            let message = format!("`{name}(...)` takes one integer, found {}", types.len());
            return self
                .lowerer
                .error(node, &message, "wrong number of arguments", None);
        };
        match ty.kind(self.db) {
            TypeKind::Unknown => ty,
            TypeKind::Primitive(Primitive::Integer(_)) => Type::new(self.db, TypeKind::Str),
            kind => {
                let hint = matches!(kind, TypeKind::Primitive(Primitive::Float(_)))
                    .then(|| format!("round it first: `{name}(int(x))`"));
                let message = format!("`{name}` takes an integer, found `{}`", self.show(ty));
                self.lowerer
                    .error(all[0], &message, "not an integer", hint.as_deref())
            }
        }
    }
}

/// The number `text` writes, as `int(text)` or `float(text)` reads it, `target` being `i64` or
/// `f64`, when the compiler can read it itself: digits, a sign, a point and an exponent, or `inf`,
/// `infinity` or `nan` in any case. `None` for any other text, which is read as the program runs:
/// text that is no number, and the spaces and underscores Python allows beside these.
///
/// Rust reads each text it accepts here as the number Python does, rounded to the nearest float,
/// so lowering reads the same text the same way.
pub(crate) fn number_written(target: Primitive, text: &str) -> Option<Value> {
    match target {
        Primitive::Integer(Integer::I64) => text.parse().ok().map(Value::Integer),
        Primitive::Float(Float::F64) => {
            let number: f64 = text.parse().ok()?;
            Some(Value::Float(number.to_bits()))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::number_written;
    use types::{Float, Integer, Primitive, Value};

    /// The compiler reads the plain forms, and leaves the rest to the running program.
    #[test]
    fn a_plain_number_is_read_and_other_text_is_not() {
        let float = |text| number_written(Primitive::Float(Float::F64), text);
        for (text, number) in [
            ("-1.5e3", -1500.0),
            (".5", 0.5),
            ("+7", 7.0),
            ("-Infinity", f64::NEG_INFINITY),
            ("1e400", f64::INFINITY),
        ] {
            assert_eq!(
                float(text),
                Some(Value::Float(f64::to_bits(number))),
                "{text}"
            );
        }
        assert!(matches!(float("NaN"), Some(Value::Float(bits)) if f64::from_bits(bits).is_nan()));
        for text in ["", "abc", " 1.5", "1_000.5", ".", "1e"] {
            assert_eq!(float(text), None, "{text}");
        }
        let integer = |text| number_written(Primitive::Integer(Integer::I64), text);
        assert_eq!(integer("-42"), Some(Value::Integer(-42)));
        for text in ["", "4.0", " 4", "1_000", "9223372036854775808", "0x10"] {
            assert_eq!(integer(text), None, "{text}");
        }
    }
}
