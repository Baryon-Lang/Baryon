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
use mir::{Argument, Callee, Constant, ConstantValue, Operand, Place};
use syntax::NodeId;
use types::{BaseUnit, Type, TypeKind, Unit};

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
        let mut given_arguments = vec![if many {
            Argument::Borrow(self.borrow(value))
        } else {
            let float = self.float_type();
            Argument::Owned(self.operand_as(value, float))
        }];
        for unit in [&from, &to] {
            given_arguments.extend(self.unit_arguments(unit, node));
        }
        given_arguments.push(Argument::Borrow(self.borrow(given)));
        let callee = Callee::Function {
            item,
            type_arguments: Vec::new(),
        };
        self.raising_callee(callee, given_arguments, place, node);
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
        self.assign(Place::from(local), mir::Rvalue::Use(constant), node);
        self.drop_later(local);
        Argument::Borrow(Place::from(local))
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
