//! Format specifications whose width or precision is a value of the program's,
//! `f"{x:{width}.{digits}f}"` (roadmap 1.7.75).
//!
//! Everything but those numbers is known when compiling, so the specification is parsed here and
//! handed on as its parts, the numbers in place, and the running program builds and reads no text.
//! That makes `f"{x:{width}}"` as fast as `f"{x:10}"`.

use crate::builder::Builder;
use mir::{Constant, Local, Operand, Place, Rvalue};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Align, FormatClass, FormatSpec, Integer, Primitive, Sign, Type, TypeKind};

/// The numbers that stand for the values while the text around them is parsed. Neither may appear
/// in the text itself.
const STAND_INS: [u32; 2] = [1_234_567, 7_654_321];

impl<'db> Builder<'db> {
    /// The parts of the specification `format`, computed into a new local, for a value of
    /// type `ty`: a tuple laid out as the runtime's `FilledSpec`, which are the fields of its
    /// `FormatSpec` and which of the two numbers were computed.
    ///
    /// `None`, with nothing written, when a value is not a whole number in the width's or the
    /// precision's place, or when the specification does not fit the value: then it is made as
    /// text, which the runtime reads or refuses.
    pub(crate) fn filled_spec(&mut self, format: NodeId, ty: Type<'db>) -> Option<Local> {
        let (text, numbers) = self.stood_in(format)?;
        let spec = FormatSpec::parse(&text).ok()?;
        let class = self.format_class(ty)?;
        spec.check(class).ok()?;
        let mut width = None;
        let mut precision = None;
        for (number, stand_in) in numbers.into_iter().zip(STAND_INS) {
            if spec.width == Some(stand_in) {
                width = Some(number);
            } else if spec.precision == Some(stand_in) {
                precision = Some(number);
            } else {
                return None;
            }
        }
        Some(self.spec_parts(&spec, (width, precision), format))
    }

    /// The text of the specification `format` with one of [`STAND_INS`] for each value it holds,
    /// and the values. `None` unless each is an integer with nothing after it, and when the text
    /// holds a `-`, which would change what a negative number in it means.
    fn stood_in(&self, format: NodeId) -> Option<(String, Vec<NodeId>)> {
        let mut text = String::new();
        let mut numbers = Vec::new();
        for part in self.tree.children(format) {
            if self.tree.kind(part) == SyntaxKind::FormattedText {
                text.push_str(self.text_of(part));
                continue;
            }
            let value = self.tree.child(part, Role::Value)?;
            let plain = self.tree.node(part).flags().is_empty()
                && self.tree.child(part, Role::Format).is_none();
            if !plain || !self.is_integer(self.ty(value)) {
                return None;
            }
            text.push_str(&STAND_INS.get(numbers.len())?.to_string());
            numbers.push(value);
        }
        let written = STAND_INS[..numbers.len()]
            .iter()
            .all(|number| text.matches(&number.to_string()).count() == 1);
        (written && !text.contains('-')).then_some((text, numbers))
    }

    /// The class of a value of type `ty` in a format specification, for the types whose class is
    /// known here. A complex number has none: it refuses the padding that a width of 0 asks for.
    fn format_class(&self, ty: Type<'db>) -> Option<FormatClass> {
        match ty.kind(self.db) {
            TypeKind::Str => Some(FormatClass::Text),
            TypeKind::Primitive(Primitive::Integer(_)) => Some(FormatClass::Integer),
            TypeKind::Primitive(Primitive::Float(_)) => Some(FormatClass::Float),
            TypeKind::Primitive(Primitive::Bool) => Some(FormatClass::Bool),
            _ => None,
        }
    }

    /// A new local holding the parts of `spec`, with the values of `width` and `precision`, those
    /// given, in place of its own. The types are those of the runtime's `FilledSpec`.
    fn spec_parts(
        &mut self,
        spec: &FormatSpec,
        (width, precision): (Option<NodeId>, Option<NodeId>),
        node: NodeId,
    ) -> Local {
        let integer =
            |integer| Type::new(self.db, TypeKind::Primitive(Primitive::Integer(integer)));
        let (character, byte, number) = (
            integer(Integer::U32),
            integer(Integer::U8),
            integer(Integer::I64),
        );
        let align = match spec.align {
            None => 0,
            Some(Align::Left) => b'<',
            Some(Align::Right) => b'>',
            Some(Align::Center) => b'^',
            Some(Align::AfterSign) => b'=',
        };
        let sign = match spec.sign {
            Sign::Negative => b'-',
            Sign::Always => b'+',
            Sign::Space => b' ',
        };
        let letter =
            |letter: Option<char>| letter.map_or(0, |letter| i128::from(u32::from(letter)));
        let computed = u8::from(width.is_some()) + 2 * u8::from(precision.is_some());
        let mut parts = vec![(character, i128::from(u32::from(spec.fill)))];
        parts.extend(
            [
                i128::from(align),
                i128::from(sign),
                i128::from(spec.alternate),
                i128::from(spec.zero),
                letter(spec.grouping),
                letter(spec.presentation.letter()),
            ]
            .map(|part| (byte, part)),
        );
        let mut operands: Vec<Operand<'db>> = parts
            .iter()
            .map(|&(ty, value)| Operand::Constant(Constant::integer(ty, value)))
            .collect();
        for (given, own) in [(width, spec.width), (precision, spec.precision)] {
            operands.push(if let Some(value) = given {
                self.operand_as(value, number)
            } else {
                let own = own.map_or(-1, i128::from);
                Operand::Constant(Constant::integer(number, own))
            });
        }
        operands.push(Operand::Constant(Constant::integer(byte, computed.into())));
        let mut types: Vec<Type<'db>> = parts.iter().map(|&(ty, _)| ty).collect();
        types.extend([number, number, byte]);
        let whole = Type::new(self.db, TypeKind::Tuple(types));
        let local = self.temporary(whole, node);
        self.assign(Place::from(local), Rvalue::Aggregate(whole, operands), node);
        local
    }
}
