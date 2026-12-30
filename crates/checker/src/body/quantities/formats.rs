//! `unit.to_string("latex")`, `distance.to_string(format="latex", precision=3)` and the
//! specifications an f-string gives a unit or a quantity (roadmap 3.35.1).
//!
//! A unit takes `AstroPy`'s format names, `f"{unit:unicode}"`, and any other specification
//! pads its text as a `str`'s does. A quantity takes `latex` and `latex_inline`; a
//! specification of a float formats its number and leaves the unit after it, and one of text
//! alone, `>12s`, formats the two together. `AstroPy`'s format for FITS files (roadmap
//! 3.35.11) refuses some units, so `to_string` alone takes it and may raise `ValueError`, and so
//! does the one for `VOTable` files, `vounit` (roadmap 3.35.15). The formats of other files, `cds`
//! and `ogip`, are not here.

use super::super::Body;
use super::super::calls::Arguments;
use super::super::operator_methods::Operand;
use super::super::units::Side;
use syntax::{NodeId, SyntaxKind};
use types::{FormatClass, FormatSpec, Primitive, Type, TypeKind};

/// The formats a unit is written in.
const UNIT_FORMATS: [&str; 5] = ["generic", "console", "unicode", "latex", "latex_inline"];

/// The formats a quantity is written in.
const QUANTITY_FORMATS: [&str; 2] = ["latex", "latex_inline"];

/// The formats of files, which the library writes and which refuse some units.
const REFUSING_FORMATS: [&str; 2] = ["fits", "vounit"];

/// Why `AstroPy`'s other formats are refused.
const FILE_FORMATS: &str = "a unit is written as `generic`, `console`, `unicode`, `latex`, \
                            `latex_inline`, `fits` or `vounit`; `AstroPy`'s formats for other \
                            files are not built yet";

impl<'db> Body<'db> {
    /// The kind of value the specification `text` of an f-string formats in a value of type
    /// `ty`: text for a unit, and for a quantity its number, or the whole as text when a
    /// float does not take it. `None` for a format's name, which needs no check, and the class
    /// of any other type is the caller's.
    pub(in super::super) fn unit_format_class(
        &self,
        ty: Type<'db>,
        text: Option<&str>,
    ) -> Option<FormatClass> {
        let takes = |class: FormatClass| {
            text.and_then(|text| FormatSpec::parse(text).ok())
                .is_some_and(|spec| spec.check(class).is_ok())
        };
        match self.side(ty) {
            Side::Unit(_) => {
                let named = text.is_some_and(|text| UNIT_FORMATS.contains(&text));
                (!named).then_some(FormatClass::Text)
            }
            Side::Quantity(value, _) if self.is_number(value) => {
                if text.is_some_and(|text| QUANTITY_FORMATS.contains(&text)) {
                    return None;
                }
                if text.is_some() && !takes(FormatClass::Float) && takes(FormatClass::Text) {
                    return Some(FormatClass::Text);
                }
                Some(FormatClass::Float)
            }
            _ => None,
        }
    }

    /// The type of the call `node` of `value.to_string(...)` on a unit or a quantity, a `str`,
    /// or for a unit as a FITS file or a `VOTable` writes it one that may raise `ValueError`:
    /// the format first or as `format=`, `fraction=` for a unit, and `format=` and
    /// `precision=` for a quantity, each written out, since the text is made when compiling.
    pub(super) fn unit_to_string(
        &mut self,
        node: NodeId,
        value: Operand<'db>,
        arguments: &Arguments,
    ) -> Type<'db> {
        let alone = matches!(self.side(value.1), Side::Unit(_));
        let mut parts = [String::new(), String::new(), String::new()];
        let mut given: Vec<(usize, NodeId)> = Vec::new();
        if let (Some(&first), true) = (arguments.positional.first(), alone) {
            given.push((0, first));
        }
        let mut valid = arguments.positional.len() == given.len();
        for &(keyword, written) in &arguments.keywords {
            match (self.tree.text(keyword, self.text), alone) {
                ("format", _) => given.push((0, written)),
                ("fraction", true) => given.push((1, written)),
                ("precision", false) => given.push((2, written)),
                _ => valid = false,
            }
        }
        for (slot, argument) in given {
            self.expression(argument, None);
            let text = self.tree.text(argument, self.text);
            let fits = match (self.tree.kind(argument), slot) {
                (SyntaxKind::StringLiteral, 0 | 1) | (SyntaxKind::Integer, 2) => true,
                (SyntaxKind::None, 0) => continue,
                _ => text == "True" || text == "False",
            };
            valid &= fits && parts[slot].is_empty();
            text.trim_matches(['"', '\'']).clone_into(&mut parts[slot]);
        }
        let [format, fraction, precision] = &parts;
        let formats: &[&str] = if alone {
            &UNIT_FORMATS
        } else {
            &QUANTITY_FORMATS
        };
        let fractions = ["", "True", "False", "inline", "multiline"];
        if !valid || !fractions.contains(&fraction.as_str()) {
            let hint = if alone {
                "write `unit.to_string(\"latex\")`, with `fraction=False`, `\"inline\"` or \
                 `\"multiline\"` if needed"
            } else {
                "write `distance.to_string(format=\"latex\", precision=3)`"
            };
            return self.lowerer.error(
                node,
                "`to_string` takes a format written out",
                "not such arguments",
                Some(hint),
            );
        }
        let one = |body: &Self, ty: Type<'db>| {
            matches!(ty.kind(body.db), TypeKind::Primitive(Primitive::Float(_)))
        };
        let single = match self.side(value.1) {
            Side::Quantity(number, _) => one(self, number),
            _ => true,
        };
        let refusing = REFUSING_FORMATS.contains(&format.as_str());
        if alone && refusing && fraction.is_empty() {
            let name = format!("Unit.to_string/{format}");
            let text = self.unit_answer(node, &name, &[value.0], TypeKind::Str);
            return self.raises_library_error(node, text, "ValueError");
        }
        if !single || !(format.is_empty() || formats.contains(&format.as_str())) {
            let message = if single {
                let fraction = if refusing { " with `fraction=`" } else { "" };
                format!("`to_string` does not write `{format}`{fraction} yet")
            } else {
                "`to_string` of an array with a unit is not built yet".to_owned()
            };
            let hint = if single && alone {
                FILE_FORMATS
            } else {
                "write it in an f-string, such as `f\"{distance:.3f}\"` or `f\"{distance:latex}\"`"
            };
            return self
                .lowerer
                .error(node, &message, "not built yet", Some(hint));
        }
        if !alone && format.is_empty() {
            if !precision.is_empty() {
                let name = format!("Unit.rounded/{precision}");
                return self.unit_answer(node, &name, &[value.0], TypeKind::Str);
            }
            return self.unit_answer(node, "Unit.shown", &[value.0], TypeKind::Str);
        }
        let name = format!("Unit.to_string/{format}/{fraction}/{precision}");
        self.unit_answer(node, &name, &[value.0], TypeKind::Str)
    }
}
