//! f-strings (decision 0022): the values interpolated into one, and each format specification
//! checked against the type of the value it formats, so a specification Python would reject at
//! run time is an error at compile time.

use super::Body;
use crate::traits::Trait;
use syntax::{Flags, NodeId, Role, SyntaxKind};
use types::{Align, FormatClass, FormatError, FormatSpec, Key, Primitive, Type, TypeKind};

impl<'db> Body<'db> {
    /// Types the values interpolated into an f-string.
    pub(super) fn interpolations(&mut self, node: NodeId) {
        let parts: Vec<NodeId> = self.tree.children(node).collect();
        for part in parts {
            match self.tree.kind(part) {
                SyntaxKind::Interpolation => {
                    self.unsupported_flags(part);
                    let flags = self.tree.node(part).flags();
                    let converted =
                        flags.contains(Flags::CONVERT_STR) || flags.contains(Flags::CONVERT_REPR);
                    let value = self.tree.child(part, Role::Value);
                    let ty = value.map(|value| self.expression(value, None));
                    let format = self.tree.child(part, Role::Format);
                    if let Some(format) = format {
                        self.interpolations(format);
                    }
                    if let (Some(value), Some(ty)) = (value, ty) {
                        if self.class_format(part, value, ty) {
                            continue;
                        }
                        self.shown(value, ty);
                    }
                    if let Some(format) = format {
                        // A specification formats a present value (roadmap 1.9.152), or the
                        // text that a conversion makes of any value.
                        if converted {
                            self.format_spec(format, Type::new(self.db, TypeKind::Str));
                        } else if let (Some(value), Some(ty)) = (value, ty)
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

    /// Records the call of `__format__` that the interpolation `part`, with no conversion, makes on
    /// its value, a struct of type `ty` (decision 0108), and returns whether its class has one.
    /// The second argument is the specification as text: its node, or the interpolation itself,
    /// which lowering reads as `""`, when it has none.
    fn class_format(&mut self, part: NodeId, value: NodeId, ty: Type<'db>) -> bool {
        let flags = self.tree.node(part).flags();
        let format = self.tree.child(part, Role::Format);
        let converted = [
            Flags::CONVERT_REPR,
            Flags::CONVERT_STR,
            Flags::CONVERT_ASCII,
        ]
        .into_iter()
        .any(|conversion| flags.contains(conversion));
        if converted || (flags.contains(Flags::DEBUG) && format.is_none()) {
            return false;
        }
        let TypeKind::Struct(nominal) = ty.kind(self.db) else {
            return false;
        };
        if !crate::shown::has_format(self.db, self.lowerer.package, nominal) {
            return false;
        }
        let Some(method) = self.class_methods(ty, "__format__").into_iter().next() else {
            return false;
        };
        let specification = format.unwrap_or(part);
        let text = Type::new(self.db, TypeKind::Str);
        self.typed.expressions.insert(Key(specification), text);
        self.operator_call(
            part,
            "__format__",
            method,
            &[(value, ty), (specification, text)],
        );
        true
    }

    /// Reports `!a` on the interpolation `part`, which is not built (language reference,
    /// "Strings"), so the error comes from the checker with the rest of the program's errors
    /// rather than stopping lowering.
    fn unsupported_flags(&mut self, part: NodeId) {
        if self.tree.node(part).flags().contains(Flags::CONVERT_ASCII) {
            self.lowerer.error(
                part,
                "`!a` in an f-string is not supported yet",
                "not supported yet",
                Some("write `!r`, which leaves letters outside ASCII as they are"),
            );
        }
    }

    /// Checks the format specification `format` against `ty`, the type of the value it formats,
    /// with the rules Python applies when it formats one (decision 0022): `{x:.2f}` of a `str` is
    /// an error. A specification with values inside is checked here when they are all whole
    /// numbers, `{x:{width}.{digits}f}`, whatever the numbers turn out to be; with any other
    /// value, `{x:{align}{width}}`, only its use on this type is, and the rest when it runs.
    fn format_spec(&mut self, format: NodeId, ty: Type<'db>) {
        let text = self.written_spec(format);
        let given = text.as_ref().is_none_or(|text| !text.is_empty());
        if matches!(ty.kind(self.db), TypeKind::Parameter { .. }) && given {
            if let Some(text) = text {
                self.parameter_format_spec(format, ty, &text);
            }
            return;
        }
        // A quantity's specification formats its number and leaves the unit after it, so it is
        // checked, and refused for an array, as the number's is (roadmap 1.9.2176).
        let number = self.quantity_parts(ty).map_or(ty, |(value, _)| value);
        let class = match number.kind(self.db) {
            TypeKind::Primitive(Primitive::Integer(_)) => FormatClass::Integer,
            TypeKind::Primitive(Primitive::Float(_)) => FormatClass::Float,
            TypeKind::Primitive(Primitive::Bool) => FormatClass::Bool,
            TypeKind::Primitive(Primitive::Complex(_)) => FormatClass::Complex,
            // An enum member formats as its name, as Python's `Enum` does, though not yet with
            // a specification (roadmap 1.9.442).
            TypeKind::Enum(_) if given => {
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
            // `AstroPy` pads a unit's text and knows formats for one, such as `latex`; neither is
            // built.
            TypeKind::Unit(_) if given => {
                let hint = "format its text instead: make it with `str(unit)` first";
                self.lowerer.error(
                    format,
                    "a format specification on a unit is not built yet",
                    "not built yet",
                    Some(hint),
                );
                return;
            }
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
            | TypeKind::TextArray
            | TypeKind::OptionalArray(_)
            | TypeKind::DataFrame { .. }
                if given =>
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
        if let Some(text) = text {
            self.check_format_spec(format, ty, &text, class);
        }
    }

    /// The text of the specification `format`, with 1 in place of each whole number it holds, or
    /// `None` when it holds another value, whose text only the running program knows.
    fn written_spec(&self, format: NodeId) -> Option<String> {
        let mut text = String::new();
        for part in self.tree.children(format) {
            if self.tree.kind(part) == SyntaxKind::FormattedText {
                text.push_str(self.tree.text(part, self.text));
                continue;
            }
            let value = self.tree.child(part, Role::Value)?;
            let plain = self.tree.node(part).flags().is_empty()
                && self.tree.child(part, Role::Format).is_none();
            let whole = matches!(
                self.typed.expression(value)?.kind(self.db),
                TypeKind::Primitive(Primitive::Integer(_))
            );
            if !plain || !whole {
                return None;
            }
            text.push('1');
        }
        Some(text)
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
            let message = match error {
                // As the source writes it, since `text` has numbers in place of values.
                FormatError::Invalid(_) => {
                    FormatError::Invalid(self.tree.text(format, self.text).to_owned()).to_string()
                }
                error => error.to_string(),
            };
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
