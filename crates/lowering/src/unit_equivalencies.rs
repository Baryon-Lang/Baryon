//! `q.to(unit, equivalencies=e)` and `q.to_value(unit, equivalencies=e)` (decision 0094): a
//! call of the library's `converted`, for a quantity of one `f64`, or `converted_many`, for a
//! quantity of an `Array[f64, 1]`, which the checker recorded as the built-in
//! `Quantity.equivalent` with the quantity, the target unit and `e` as its arguments.
//!
//! Units have no value at run time (decision 0078), so this module reads both units from the
//! types and passes each as the library takes it: its scale in `AstroPy`'s irreducible units,
//! those units and their powers as text, `"kg:1 m:2 s:-2"`, sorted by name, and its name, for
//! `AstroPy`'s message when no pair joins the two. The call can fail with the library's
//! `UnitConversionError`; its error edge goes where any failing call's does.

use crate::builder::Builder;
use mir::{Argument, Callee, Constant, ConstantValue, Elementwise, Operand, Place, Rvalue};
use syntax::NodeId;
use types::{BaseUnit, Conversion, Type, TypeKind, Unit};

/// The library file whose `converted` and `converted_many` the call is lowered to.
const LIBRARY_FILE: &str = "astrobaryon_units_equivalencies";

impl<'db> Builder<'db> {
    /// The call `node` of `Quantity.equivalent` into `place`, with `arguments` the quantity,
    /// the unit and the equivalencies, as the checker recorded them.
    pub(crate) fn equivalent_call(
        &mut self,
        place: Place,
        arguments: &[Option<NodeId>],
        node: NodeId,
    ) {
        let &[Some(value), Some(unit), Some(given)] = arguments else {
            return self.unsupported(node, "this conversion through equivalencies");
        };
        let quantity = self.typed.expression(value).map(|ty| ty.kind(self.db));
        let target = self.typed.expression(unit).map(|ty| ty.kind(self.db));
        let (
            Some(TypeKind::Quantity {
                value: number,
                unit: from,
            }),
            Some(TypeKind::Unit(to)),
        ) = (quantity, target)
        else {
            return self.unsupported(node, "this conversion through equivalencies");
        };
        let (number, from, to) = (*number, from.clone(), to.clone());
        let many = matches!(number.kind(self.db), TypeKind::Array { .. });
        let function = if many { "converted_many" } else { "converted" };
        let Some(item) = self.library_item(LIBRARY_FILE, function) else {
            return self.unsupported(node, "a conversion without the library's equivalencies");
        };
        // A magnitude goes through its flux: the pairs join the units the two are counted from.
        let (flux, target) = (counted_from(&from, &to), counted_from(&to, &from));
        let before = from.conversion(&flux).ok().filter(|_| flux != from);
        let after = target.conversion(&to).ok().filter(|_| target != to);
        let first = match before {
            Some(conversion) => {
                let source = if many {
                    Operand::Copy(self.borrow(value))
                } else {
                    self.operand_as(value, number)
                };
                let converted = self.temporary(number, node);
                self.in_unit_of(&Place::from(converted), source, conversion, number, node);
                self.drop_later(converted);
                Some(Place::from(converted))
            }
            None => None,
        };
        let mut given_arguments = vec![match (first, many) {
            (Some(first), true) => Argument::Borrow(first),
            (Some(first), false) => Argument::Owned(Operand::Copy(first)),
            (None, true) => Argument::Borrow(self.borrow(value)),
            (None, false) => {
                let float = self.float_type();
                Argument::Owned(self.operand_as(value, float))
            }
        }];
        for unit in [&flux, &target] {
            given_arguments.extend(self.unit_arguments(unit, node));
        }
        given_arguments.push(Argument::Borrow(self.borrow(given)));
        let callee = Callee::Function {
            item,
            type_arguments: Vec::new(),
        };
        let Some(conversion) = after else {
            return self.raising_callee(callee, given_arguments, place, node);
        };
        let converted = Place::from(self.temporary(number, node));
        self.raising_callee(callee, given_arguments, converted.clone(), node);
        let source = Operand::Copy(converted.clone());
        self.in_unit_of(&place, source, conversion, number, node);
        if let Some(local) = many.then_some(converted.local) {
            self.drop_later(local);
        }
    }

    /// `value`, a number or an array of type `ty`, through `conversion` into `place`.
    fn in_unit_of(
        &mut self,
        place: &Place,
        value: Operand<'db>,
        conversion: Conversion,
        ty: Type<'db>,
        node: NodeId,
    ) {
        if !self.is_array(ty) {
            return self.change_unit(place, value, conversion, ty, node);
        }
        let element = self.element(ty);
        let tree = Self::tree_in_unit(Elementwise::Leaf(value), conversion, element);
        self.assign(place.clone(), Rvalue::Elementwise(Box::new(tree)), node);
    }

    /// The three arguments that give the library `unit`: its scale in irreducible units, owned,
    /// and its irreducible units and its name, each a `str` borrowed from a temporary that the
    /// end of the statement drops.
    fn unit_arguments(&mut self, unit: &Unit, node: NodeId) -> [Argument<'db>; 3] {
        let decomposed = unit.decomposed();
        let scale = Constant {
            ty: self.float_type(),
            value: ConstantValue::Float(decomposed.scale().to_bits()),
        };
        [
            Argument::Owned(Operand::Constant(scale)),
            self.borrowed_text(&irreducible(unit), node),
            self.borrowed_text(&unit.to_string(), node),
        ]
    }

    /// The `str` `text` in a temporary that the end of the statement drops, borrowed.
    pub(crate) fn borrowed_text(&mut self, text: &str, node: NodeId) -> Argument<'db> {
        let str = Type::new(self.db, TypeKind::Str);
        let local = self.temporary(str, node);
        let constant = Operand::Constant(Constant {
            ty: str,
            value: ConstantValue::Str(text.to_owned()),
        });
        self.assign(Place::from(local), Rvalue::Use(constant), node);
        self.drop_later(local);
        Argument::Borrow(Place::from(local))
    }
}

/// The unit of the flux that a value in `unit` stands for where it is converted to or from `other`:
/// the reference of a magnitude, a plain number for a color beside one, and `unit` itself for any
/// other, a plain magnitude beside a unit with no reference too.
fn counted_from(unit: &Unit, other: &Unit) -> Unit {
    match unit.reference() {
        Some(reference) => reference.clone(),
        None if other.reference().is_some() && unit.is_logarithmic() => Unit::number(),
        None => unit.clone(),
    }
}

/// The irreducible units of `unit` and their powers as the library takes them, sorted by name:
/// `"kg:1 m:2 s:-2"` for a joule.
pub(crate) fn irreducible(unit: &Unit) -> String {
    let decomposed = unit.decomposed();
    let mut parts: Vec<(&str, String)> = BaseUnit::ALL
        .into_iter()
        .map(|base| (base.symbol(), decomposed.dimension().exponent(base)))
        .filter(|(_, power)| power.numerator() != 0)
        .map(|(symbol, power)| {
            let written = if power.denominator() == 1 {
                power.numerator().to_string()
            } else {
                format!("{}/{}", power.numerator(), power.denominator())
            };
            (symbol, written)
        })
        .collect();
    parts.sort_unstable();
    let units: Vec<String> = parts
        .iter()
        .map(|(symbol, power)| format!("{symbol}:{power}"))
        .collect();
    units.join(" ")
}
