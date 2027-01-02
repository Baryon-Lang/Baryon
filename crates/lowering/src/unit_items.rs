//! Units of the numbers inside lists, tuples and values that may be `None`, where two of them are
//! compared (language reference, "Units of measure"; roadmap 1.9.2287): `lengths == [1.0 * u.km]`,
//! `lengths.index(100.0 * u.cm)`, `perhaps(x) == 1.0`.
//!
//! Lowering sees a quantity as its number, so the unit of an item has to be asked for: the two
//! sides of an item comparison carry the types the checker found, units included, beside the types
//! they are stored in. Two quantities of one kind compare in the left one's unit, as the direct
//! `a == b` does. A length equals no time and no plain number, as in Python with `AstroPy`, and
//! has no order with either, where `AstroPy` raises and the compiled program stops.
//!
//! A comparison in which the units are the same, or in which there are none, is compiled to what
//! it was without this module.

use crate::builder::Builder;
use crate::item_comparisons::Compared;
use crate::unit_questions::same_unit;
use mir::{
    BinaryOperator, Check, Constant, ConstantValue, Operand, Piece, Place, Rvalue, TerminatorKind,
};
use syntax::NodeId;
use types::{Conversion, Type, TypeKind, Unit};

/// How the units of the two sides of a comparison meet.
pub(crate) enum Meeting {
    /// Both sides are compared as the numbers they are stored as.
    Same,
    /// The left number is converted first: a quantity beside a plain number.
    Left(Conversion),
    /// The right number is converted first, to the left one's unit.
    Right(Conversion),
    /// Two units, whose answer is known: whether they are one unit.
    Units(bool),
    /// Two kinds of unit, or a unit and a plain number.
    Unlike,
}

impl<'db> Builder<'db> {
    /// The type the checker gave `node`, units included. Where `node` stands for the value inside
    /// a `T | None` that was checked present, it is the type of that value.
    pub(crate) fn written_type(&self, node: NodeId) -> Type<'db> {
        let Some(written) = self.typed.expression(node) else {
            return self.ty(node);
        };
        match *written.kind(self.db) {
            TypeKind::Optional(value) if self.optional_value(self.ty(node)).is_none() => value,
            _ => written,
        }
    }

    /// How a value of the type `left` and one of the type `right`, units included, are compared.
    pub(crate) fn units_meet(&self, left: Type<'db>, right: Type<'db>) -> Meeting {
        if left == right {
            return Meeting::Same;
        }
        if let (TypeKind::Unit(left), TypeKind::Unit(right)) =
            (left.kind(self.db), right.kind(self.db))
        {
            return Meeting::Units(same_unit(left, right));
        }
        // A unit read as a value is one of it.
        let unit = |ty: Type<'db>| match ty.kind(self.db) {
            TypeKind::Quantity { unit, .. } | TypeKind::Unit(unit) => Some(unit),
            _ => None,
        };
        let conversion = |from: &Unit, to: &Unit| {
            let conversion = from.conversion(to).ok();
            conversion.filter(Conversion::is_straight)
        };
        let number = Unit::number();
        let (meeting, conversion) = match (unit(left), unit(right)) {
            (None, None) => return Meeting::Same,
            (Some(left), None) => (Meeting::Left as fn(_) -> _, conversion(left, &number)),
            (None, Some(right)) => (Meeting::Right as fn(_) -> _, conversion(right, &number)),
            (Some(left), Some(right)) => (Meeting::Right as fn(_) -> _, conversion(right, left)),
        };
        match conversion {
            Some(conversion) if conversion.is_identity() => Meeting::Same,
            Some(conversion) => meeting(conversion),
            None => Meeting::Unlike,
        }
    }

    /// Whether the value `sought` and an element of the list `list` are compared as the numbers
    /// they are stored as, whatever their units.
    pub(crate) fn shares_unit(&self, sought: NodeId, list: NodeId) -> bool {
        let value = match *self.written_type(sought).kind(self.db) {
            TypeKind::Optional(value) => value,
            _ => self.written_type(sought),
        };
        match *self.written_type(list).kind(self.db) {
            TypeKind::List(element) => matches!(self.units_meet(element, value), Meeting::Same),
            _ => true,
        }
    }

    /// The number `side` through `conversion`, in a new temporary that is a plain number.
    pub(crate) fn in_other_unit(
        &mut self,
        side: &Compared<'db>,
        conversion: Conversion,
        node: NodeId,
    ) -> Compared<'db> {
        let place = Place::from(self.temporary(side.ty, node));
        let value = Operand::Copy(side.place.clone());
        self.change_unit(&place, value, conversion, side.ty, node);
        Compared::plain(place, side.ty)
    }

    /// Whether `left operator right` holds, for `<`, `<=`, `>` or `>=` of two numbers or two
    /// quantities, into the `bool` `found`.
    pub(crate) fn numbers_ordered(
        &mut self,
        found: &Place,
        operator: BinaryOperator,
        (left, right): (&Compared<'db>, &Compared<'db>),
        node: NodeId,
    ) {
        let common = (operator, self.comparison_type(left.ty, right.ty));
        match self.units_meet(left.written, right.written) {
            Meeting::Same => self.numbers_compared(found, common, left, right, node),
            Meeting::Left(conversion) => {
                let left = self.in_other_unit(left, conversion, node);
                self.numbers_compared(found, common, &left, right, node);
            }
            Meeting::Right(conversion) => {
                let right = self.in_other_unit(right, conversion, node);
                self.numbers_compared(found, common, left, &right, node);
            }
            Meeting::Units(_) | Meeting::Unlike => {
                self.no_order_between(left, right, node);
                self.decide(found, false, node);
            }
        }
    }

    /// Stops the program where the order of `left` and `right` is asked for, two kinds of unit or
    /// a unit and a plain number, naming both types. `AstroPy` raises `UnitConversionError` there.
    fn no_order_between(&mut self, left: &Compared<'db>, right: &Compared<'db>, node: NodeId) {
        let message = format!(
            "`{}` and `{}` have no order: they are different kinds of unit; compare \
             the other parts, or the numbers, `.value`",
            left.written.display(self.db),
            right.written.display(self.db)
        );
        let text = Place::from(self.temporary(Type::new(self.db, TypeKind::Str), node));
        let pieces = Rvalue::Format(vec![Piece::Text(message)]);
        self.assign(text.clone(), pieces, node);
        let target = self.new_block();
        let never = Operand::Constant(Constant {
            ty: self.boolean_type(),
            value: ConstantValue::Bool(false),
        });
        self.terminate(
            TerminatorKind::Assert {
                condition: never,
                check: Check::Assertion {
                    message: Some(Operand::Move(text)),
                },
                target,
            },
            node,
        );
        self.start(target);
    }
}
