//! f-strings (decision 0022): the values interpolated into one, and each format specification
//! checked against the type of the value it formats, so a specification Python would reject at
//! run time is an error at compile time.

use super::Body;
use crate::traits::Trait;
use syntax::{Flags, NodeId, Role, SyntaxKind};
use types::{Align, FormatClass, FormatSpec, Primitive, Type, TypeKind};

impl<'db> Body<'db> {
    /// Types the values interpolated into an f-string.
    pub(super) fn interpolations(&mut self, node: NodeId) {
        let parts: Vec<NodeId> = self.tree.children(node).collect();
        for part in parts {
            match self.tree.kind(part) {
                SyntaxKind::Interpolation => {
                    if !self.in_message {
                        self.unsupported_flags(part);
                    }
                    let value = self.tree.child(part, Role::Value);
                    let ty = value.map(|value| self.expression(value, None));
                    if let (Some(value), Some(ty)) = (value, ty) {
                        self.shown(value, ty);
                    }
                    if let Some(format) = self.tree.child(part, Role::Format) {
                        self.interpolations(format);
                        // A specification formats a present value (roadmap 1.9.152).
                        if let (Some(value), Some(ty)) = (value, ty)
                            && !self.maybe_none(value, ty)
                        {
                            self.format_spec(format, ty);
                        }
                    }
                }
                SyntaxKind::FormatSpecification => self.interpolations(part),
                _ => {}
            }
        }
    }

    /// Reports `{value=}`, `!r` and `!a` on the interpolation `part`, which are not built yet
    /// (language reference, "Strings"), so the error comes from the checker with the rest of
    /// the program's errors rather than stopping lowering. `!s` is what an interpolation does
    /// anyway, so it is allowed. An `assert` message is not lowered yet, so they pass there.
    fn unsupported_flags(&mut self, part: NodeId) {
        let flags = self.tree.node(part).flags();
        let (message, note) = if flags.contains(Flags::DEBUG) {
            (
                "`{value=}` in an f-string is not supported yet",
                "write the name before the value: `f\"xs={xs}\"`",
            )
        } else if flags.contains(Flags::CONVERT_REPR) {
            (
                "`!r` in an f-string is not supported yet",
                "leave out `!r`; for text, write the quotes: `f\"'{name}'\"`",
            )
        } else if flags.contains(Flags::CONVERT_ASCII) {
            (
                "`!a` in an f-string is not supported yet",
                "leave out `!a`; the value is shown as `print` shows it",
            )
        } else {
            return;
        };
        self.lowerer
            .error(part, message, "not supported yet", Some(note));
    }

    /// Checks the format specification `format` against `ty`, the type of the value it formats,
    /// with the rules Python applies when it formats one (decision 0022): `{x:.2f}` of a `str` is
    /// an error. A specification with a value inside, `{x:{width}}`, is checked when it is
    /// formatted, and so is a value of a type a specification does not apply to yet.
    fn format_spec(&mut self, format: NodeId, ty: Type<'db>) {
        let mut text = String::new();
        for part in self.tree.children(format) {
            if self.tree.kind(part) != SyntaxKind::FormattedText {
                return;
            }
            text.push_str(self.tree.text(part, self.text));
        }
        if matches!(ty.kind(self.db), TypeKind::Parameter { .. }) && !text.is_empty() {
            return self.parameter_format_spec(format, ty, &text);
        }
        let class = match ty.kind(self.db) {
            TypeKind::Primitive(Primitive::Integer(_)) => FormatClass::Integer,
            TypeKind::Primitive(Primitive::Float(_)) => FormatClass::Float,
            TypeKind::Primitive(Primitive::Bool) => FormatClass::Bool,
            TypeKind::Primitive(Primitive::Complex(_)) => FormatClass::Complex,
            // An enum member formats as its name, as Python's `Enum` does, though not yet with
            // a specification (roadmap 1.9.442).
            TypeKind::Enum(_) if !text.is_empty() => {
                let hint = "format the member without one: `f\"{member}\"`";
                self.lowerer.error(
                    format,
                    "a format specification on an enum member is not built yet",
                    "not built yet",
                    Some(hint),
                );
                return;
            }
            TypeKind::Str | TypeKind::Enum(_) => FormatClass::Text,
            // Python's lists, tuples, dicts, structs, `None` and arrays take no specification
            // (roadmap 1.9.425).
            TypeKind::List(_)
            | TypeKind::Tuple(_)
            | TypeKind::Dict { .. }
            | TypeKind::Struct(_)
            | TypeKind::None
            | TypeKind::Union(_)
            | TypeKind::Array { .. }
            | TypeKind::Fixed { .. }
                if !text.is_empty() =>
            {
                let message = format!(
                    "a value of type `{}` takes no format specification",
                    ty.display(self.db)
                );
                self.lowerer
                    .error(format, &message, "a format specification", None);
                return;
            }
            _ => return,
        };
        self.check_format_spec(format, ty, &text, class);
    }

    /// Checks the specification `text` at `format` on a value of the type parameter `ty`
    /// against every kind of number its bound allows: an integer and a float under `Number`, a
    /// float under `Float`. A value of any other type parameter may be text, a number or a list,
    /// so it takes only fill, alignment and width, which mean the same for text and numbers
    /// (roadmap 1.9.441, 1.9.449).
    fn parameter_format_spec(&mut self, format: NodeId, ty: Type<'db>, text: &str) {
        let classes: &[FormatClass] = match self.trait_of(ty) {
            Some(Trait::Number) => &[FormatClass::Integer, FormatClass::Float],
            Some(Trait::Float) => &[FormatClass::Float],
            // Fill, alignment and width pad a number or text alike, and an instance whose value
            // takes no specification, such as a list, stops in the backend, where Python raises
            // `TypeError` (roadmap 1.9.449).
            _ if FormatSpec::parse(text).is_ok_and(|spec| pads_only(&spec)) => return,
            _ => {
                let message = format!(
                    "a value of type `{}` takes no format specification",
                    ty.display(self.db)
                );
                let hint = "only fill, alignment and width apply to any type parameter; \
                            bound it by `Number` or `Float` for more";
                self.lowerer
                    .error(format, &message, "a format specification", Some(hint));
                return;
            }
        };
        for &class in classes {
            if !self.check_format_spec(format, ty, text, class) {
                return;
            }
        }
    }

    /// Checks `text`, a specification at `format` on a value of type `ty`, against the kind of
    /// value `class`, reports it when it does not fit, and returns whether it fits.
    fn check_format_spec(
        &mut self,
        format: NodeId,
        ty: Type<'db>,
        text: &str,
        class: FormatClass,
    ) -> bool {
        let checked = FormatSpec::parse(text).and_then(|spec| spec.check(class));
        if let Err(error) = checked {
            let message = format!("{error}");
            let label = format!("formats a value of type `{}`", ty.display(self.db));
            self.lowerer.error(
                format,
                &message,
                &label,
                Some("an f-string's format specification follows Python's format mini-language"),
            );
            return false;
        }
        true
    }
}

/// Whether `spec` holds nothing but fill, alignment other than `=` and width, such as `>6` or
/// `*^9`: a specification that pads text and numbers alike, as Python does.
fn pads_only(spec: &FormatSpec) -> bool {
    let padded = FormatSpec {
        fill: spec.fill,
        align: spec.align,
        width: spec.width,
        ..FormatSpec::default()
    };
    *spec == padded && spec.align != Some(Align::AfterSign)
}
