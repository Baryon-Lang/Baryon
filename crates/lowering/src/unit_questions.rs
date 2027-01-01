//! What a program asks of a unit, answered when compiling: `u.km.is_equivalent(u.pc)`,
//! `unit.to_string("latex")`, `unit.physical_type`, and a quantity or a unit in an f-string with
//! a specification, `f"{distance:latex}"` (roadmap 3.35.1).
//!
//! The checker recorded each as a built-in named `Unit.` and the question, whose arguments are
//! read for their types alone. A `bool` and a unit's text are constants; a physical type's name,
//! the LaTeX of a number and a unit as a FITS file or a `VOTable` writes it are the library's
//! `astrobaryon_units_shown.byn`'s, and the units of one kind `astrobaryon_units_alike.byn`'s.

use crate::builder::Builder;
use crate::unit_equivalencies::irreducible;
use crate::unit_text::written;
use mir::{Callee, Constant, ConstantValue, Operand, Piece, Place, Rvalue};
use syntax::NodeId;
use types::{FormatClass, FormatSpec, Type, TypeKind, Unit};

/// The library file whose `physical_kind`, `in_latex`, `unit_in_header` and the other functions of
/// the formats of files the questions are lowered to.
const LIBRARY_FILE: &str = "astrobaryon_units_shown";

/// The library file whose `equivalent_units` lists the units of one kind.
const ALIKE_FILE: &str = "astrobaryon_units_alike";

impl<'db> Builder<'db> {
    /// The answer to `question` of `arguments`, the call or the attribute `node`, into `place`:
    /// `is_equivalent`, `physical_type`, or `to_string` with its format and its fraction,
    /// `to_string/latex/inline`.
    pub(crate) fn unit_question(
        &mut self,
        place: Place,
        question: &str,
        arguments: &[Option<NodeId>],
        node: NodeId,
    ) {
        let Some(units) = (arguments.iter())
            .map(|&argument| self.unit_of(argument?))
            .collect::<Option<Vec<Unit>>>()
        else {
            return self.unsupported(node, "this question of a unit");
        };
        match (question, units.as_slice()) {
            ("is_equivalent" | "equals" | "differs", [left, right]) => {
                let answer = Constant {
                    ty: self.boolean_type(),
                    value: ConstantValue::Bool(match question {
                        "equals" => same_unit(left, right),
                        "differs" => !same_unit(left, right),
                        _ => left.conversion(right).is_ok(),
                    }),
                };
                self.assign(place, Rvalue::Use(Operand::Constant(answer)), node);
            }
            ("physical_type", [unit]) => {
                // A magnitude is of the kind of its flux, as `AstroPy` has it.
                let unit = unit.reference().unwrap_or(unit);
                let units = self.borrowed_text(&irreducible(unit), node);
                self.shown_by_library(place, "physical_kind", vec![units], node);
            }
            ("alike" | "alike/prefixed", [unit]) => {
                let units = self.borrowed_text(&irreducible(unit), node);
                let prefixed = Constant {
                    ty: self.boolean_type(),
                    value: ConstantValue::Bool(question == "alike/prefixed"),
                };
                let flag = self.temporary(prefixed.ty, node);
                let prefixed = Rvalue::Use(Operand::Constant(prefixed));
                self.assign(Place::from(flag), prefixed, node);
                let arguments = vec![units, mir::Argument::Borrow(Place::from(flag))];
                self.library_answer(place, ALIKE_FILE, "equivalent_units", arguments, node);
            }
            ("shown", [_]) => {
                if let &[Some(value)] = arguments {
                    self.text_of_value(place, value, node);
                }
            }
            (question, [unit]) if question.starts_with("rounded/") => {
                self.rounded_quantity(place, unit, (question, arguments), node);
            }
            (question, [unit]) => {
                let mut parts = question.split('/').skip(1);
                let (format, fraction) = (parts.next(), parts.next());
                let refusing = match format {
                    Some("fits") => Some("unit_in_header"),
                    Some("vounit") => Some("unit_in_votable"),
                    Some("cds") => Some("unit_in_catalog"),
                    Some("ogip") => Some("unit_in_spectrum"),
                    _ => None,
                };
                if let Some(function) = refusing {
                    let shown = written(unit, "", "").unwrap_or_default();
                    let shown = self.borrowed_text(&shown, node);
                    return self.shown_by_library(place, function, vec![shown], node);
                }
                let text = written(unit, format.unwrap_or(""), fraction.unwrap_or(""));
                let (Some(text), &[Some(value)]) = (text, arguments) else {
                    return self.unsupported(node, "this format of a unit");
                };
                if let Some(TypeKind::Quantity { .. }) = self.kind_of(value) {
                    return self.quantity_in_latex(place, value, &text, parts.next(), node);
                }
                self.assign(place, Rvalue::Format(vec![Piece::Text(text)]), node);
            }
            _ => self.unsupported(node, "this question of a unit"),
        }
    }

    /// The piece that writes `value`, a unit or a quantity, with the specification `format`
    /// where that is not the number's own: a unit in one of its formats or as text to pad, and a
    /// quantity in LaTeX or as one text, `f"{distance:>12s}"`. `None` for any other value.
    pub(crate) fn unit_formatted(&mut self, value: NodeId, format: NodeId) -> Option<Piece> {
        let unit = self.unit_of(value)?;
        let written_format = self.written_specification(format)?;
        let alone = matches!(self.kind_of(value), Some(TypeKind::Unit(_)));
        if let Some(text) = written(&unit, &written_format, "").filter(|_| alone) {
            self.unit_calls(value);
            return Some(Piece::Text(text));
        }
        if !alone && matches!(written_format.as_str(), "latex" | "latex_inline") {
            let text = self.temporary(Type::new(self.db, TypeKind::Str), format);
            let shown = written(&unit, &written_format, "")?;
            self.quantity_in_latex(Place::from(text), value, &shown, None, format);
            self.drop_later(text);
            return Some(Piece::Value(Place::from(text), FormatSpec::default()));
        }
        let spec = FormatSpec::parse(&written_format).ok()?;
        if !alone && spec.check(FormatClass::Float).is_ok() {
            return None;
        }
        let pieces = self.shown_pieces(value)?;
        let text = self.new_text(pieces, format);
        Some(Piece::Value(Place::from(text), spec))
    }

    /// The quantity `value`, whose unit is `shown` in LaTeX, as one formula
    /// into `place`: `$1.5 \\; \\mathrm{km}$`. Its number has `digits` digits, eight when the call
    /// gives none.
    ///
    /// Cost: two new strings.
    fn quantity_in_latex(
        &mut self,
        place: Place,
        value: NodeId,
        shown: &str,
        digits: Option<&str>,
        node: NodeId,
    ) {
        let digits = digits.filter(|digits| !digits.is_empty()).unwrap_or("8");
        let Ok(spec) = FormatSpec::parse(&format!(".{digits}g")) else {
            return self.unsupported(node, "this precision of a quantity");
        };
        let number = self.borrow(value);
        let number = self.new_text(vec![Piece::Value(number, spec)], node);
        let shown = self.borrowed_text(shown.trim_matches('$'), node);
        let arguments = vec![mir::Argument::Borrow(Place::from(number)), shown];
        self.shown_by_library(place, "in_latex", arguments, node);
    }

    /// `distance.to_string(precision=3)`, the `question` `rounded/3` of the quantity in
    /// `arguments`, into `place`: its number with so many decimals, and its unit `unit` after it.
    /// The library picks between the two ways to write the number once its size is known.
    ///
    /// Cost: a few new strings.
    fn rounded_quantity(
        &mut self,
        place: Place,
        unit: &Unit,
        (question, arguments): (&str, &[Option<NodeId>]),
        node: NodeId,
    ) {
        let digits = question.trim_start_matches("rounded/");
        let &[Some(value)] = arguments else {
            return self.unsupported(node, "this precision of a quantity");
        };
        let number = self.borrow(value);
        let mut given = Vec::new();
        for spec in [
            format!(".{digits}f"),
            format!(".{digits}e"),
            ".17e".to_owned(),
        ] {
            let Ok(spec) = FormatSpec::parse(&spec) else {
                return self.unsupported(node, "this precision of a quantity");
            };
            let text = self.new_text(vec![Piece::Value(number.clone(), spec)], node);
            given.push(mir::Argument::Borrow(Place::from(text)));
        }
        let shown = written(unit, "", "").unwrap_or_default();
        given.push(self.borrowed_text(&shown, node));
        self.shown_by_library(place, "rounded", given, node);
    }

    /// The call of `function` of the file that writes units with `arguments`, into `place`.
    fn shown_by_library(
        &mut self,
        place: Place,
        function: &str,
        arguments: Vec<mir::Argument<'db>>,
        node: NodeId,
    ) {
        self.library_answer(place, LIBRARY_FILE, function, arguments, node);
    }

    /// The call of `function` of the library's `file` with `arguments`, a new value into `place`.
    fn library_answer(
        &mut self,
        place: Place,
        file: &str,
        function: &str,
        arguments: Vec<mir::Argument<'db>>,
        node: NodeId,
    ) {
        let Some(item) = self.library_item(file, function) else {
            return self.unsupported(node, "a unit's text without the library's functions");
        };
        let callee = Callee::Function {
            item,
            type_arguments: Vec::new(),
        };
        self.raising_callee(callee, arguments, place, node);
    }

    /// The unit `node` is, or is in.
    fn unit_of(&self, node: NodeId) -> Option<Unit> {
        match self.kind_of(node)? {
            TypeKind::Unit(unit) | TypeKind::Quantity { unit, .. } => Some(unit.clone()),
            _ => None,
        }
    }

    /// The kind of the type the checker gave `node`, its unit included.
    fn kind_of(&self, node: NodeId) -> Option<&'db TypeKind<'db>> {
        Some(self.typed.expression(node)?.kind(self.db))
    }
}

/// Whether one of `left` is one of `right`, within the rounding `AstroPy` allows when it compares
/// units (`is_effectively_unity`): four units in the last place.
fn same_unit(left: &Unit, right: &Unit) -> bool {
    let one = Unit::number();
    let reference = |unit: &Unit| unit.reference().unwrap_or(&one).clone();
    if left.reference() != right.reference() {
        return same_unit(&reference(left), &reference(right))
            && same_unit(&left.without_reference(), &right.without_reference());
    }
    let rounding = 4.0 * f64::EPSILON;
    left.conversion_factor(right)
        .is_ok_and(|factor| (1.0 - rounding / 2.0..=1.0 + rounding).contains(&factor))
}
