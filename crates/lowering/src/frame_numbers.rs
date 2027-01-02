//! NaN beside `None`: the floats of an array or a column that count as missing (decision 0045,
//! part 3 as amended, roadmap 3.13.43). `isna`, `notna`, `dropna`, `fillna`, `count` and the
//! reductions of an array that may hold `None` treat a NaN as pandas does, and an array of plain
//! floats has the first four.
//!
//! The work is the library's, `<std>/frame_numbers.byn`; whole numbers, `bool`s and text, which
//! cannot be NaN, stay with the functions of the `frame_missing` module. A sum or a mean costs
//! nothing more while there is no NaN: it is reduced as it was, and only an answer that is NaN is
//! worked out again without them.

use crate::builder::Builder;
use crate::optional_arrays::{VALIDITY, VALUES};
use mir::{BinaryOperator, Constant, ConstantValue, Local, Operand, Place, Projection, Rvalue};
use syntax::NodeId;
use types::{Primitive, Type, TypeKind};

/// An array of floats some of which may be missing, or a column of a frame that holds one.
#[derive(Clone)]
pub(crate) struct Floats<'db> {
    /// The type of one float, `f64` or `f32`.
    pub(crate) element: Type<'db>,
    /// The array of the floats.
    pub(crate) values: Place,
    /// Its validity bitmap, when the array may hold `None`.
    pub(crate) bits: Option<Place>,
}

impl Floats<'_> {
    /// The floats and, when there is one, their bitmap: the arguments of a library function.
    pub(crate) fn arguments(&self) -> Vec<Place> {
        std::iter::once(self.values.clone())
            .chain(self.bits.clone())
            .collect()
    }
}

impl<'db> Builder<'db> {
    /// Whether `ty` is a float.
    pub(crate) fn is_a_float(&self, ty: Type<'db>) -> bool {
        matches!(ty.kind(self.db), TypeKind::Primitive(Primitive::Float(_)))
    }

    /// The floats stored at `from` when `element`, the type of an element there as the checker
    /// has it, is a float, a float or `None`, or a float with a unit. `None` for any other.
    pub(crate) fn floats_at(&self, from: &Place, element: Type<'db>) -> Option<Floats<'db>> {
        let number = self.float_inside(element)?;
        let optional = matches!(element.kind(self.db), TypeKind::Optional(_));
        let field = |field| from.clone().project(Projection::Field(field));
        Some(Floats {
            element: number,
            values: if optional {
                field(VALUES)
            } else {
                from.clone()
            },
            bits: optional.then(|| field(VALIDITY)),
        })
    }

    /// The float type of an `element` that [`floats_at`](Self::floats_at) takes.
    pub(crate) fn float_inside(&self, element: Type<'db>) -> Option<Type<'db>> {
        let number = match element.kind(self.db) {
            TypeKind::Optional(inner) => *inner,
            TypeKind::Quantity { value, .. } => *value,
            _ => element,
        };
        self.is_a_float(number).then_some(number)
    }

    /// The floats of the array `array`, borrowed: an `Array` of floats of rank 1, or one with
    /// missing values. `None`, with nothing read, for any other expression.
    pub(crate) fn floats_of(&mut self, array: NodeId) -> Option<Floats<'db>> {
        let element = match self.optional_array_element(array) {
            Some(element) if self.is_a_float(element) => {
                Type::new(self.db, TypeKind::Optional(element))
            }
            Some(_) => return None,
            None => match self.ty(array).kind(self.db) {
                TypeKind::Array { element, rank: 1 } if self.is_a_float(*element) => *element,
                _ => return None,
            },
        };
        let from = self.borrow(array);
        self.floats_at(&from, element)
    }

    /// A new `Array[bool, 1]`, the caller's, that is true where an element of `floats` is
    /// missing, when `missing`, or is a number, when not. `None` after a report.
    pub(crate) fn number_mask(
        &mut self,
        floats: &Floats<'db>,
        missing: bool,
        node: NodeId,
    ) -> Option<Local> {
        let boolean = self.boolean_type();
        let wanted = Operand::Constant(Constant {
            ty: boolean,
            value: ConstantValue::Bool(missing),
        });
        let mut arguments = floats.arguments();
        arguments.push(Place::from(self.held(boolean, wanted, node)));
        let name = if floats.bits.is_some() {
            "not_there"
        } else {
            "not_numbers"
        };
        let mask = self.array_of(boolean);
        self.frame_call(name, vec![floats.element], arguments, mask, node)
    }

    /// `floats` with `value` in place of each `None` and NaN, a new array the caller owns.
    /// `None` after a report.
    pub(crate) fn numbers_filled(
        &mut self,
        floats: &Floats<'db>,
        value: Operand<'db>,
        node: NodeId,
    ) -> Option<Operand<'db>> {
        let value = Place::from(self.held(floats.element, value, node));
        let array = self.array_of(floats.element);
        if floats.bits.is_some() {
            let arguments = floats.arguments().into_iter().chain([value]).collect();
            let types = vec![floats.element];
            let filled = self.frame_call("gaps_filled", types, arguments, array, node)?;
            return Some(Operand::Move(Place::from(filled)));
        }
        // Filled in place, since most columns without `None` have no NaN either: when nothing reads
        // the old column again the copy is the column itself (roadmap 3.13.48).
        let filled = self.copy_view(floats.values.clone(), array, node);
        let changed = vec![Place::from(filled)];
        self.frame_update(
            "fill_nans",
            vec![floats.element],
            (changed, vec![value]),
            node,
        );
        Some(Operand::Move(Place::from(filled)))
    }

    /// Runs `again`, which works the result at `place` out without the NaNs, when the result
    /// is NaN: one comparison when it is a number.
    pub(crate) fn unless_a_number(
        &mut self,
        place: &Place,
        node: NodeId,
        again: impl FnOnce(&mut Self),
    ) {
        let is_nan = self.temporary(self.boolean_type(), node);
        let differs = Rvalue::Binary(
            BinaryOperator::NotEqual,
            Operand::Copy(place.clone()),
            Operand::Copy(place.clone()),
        );
        self.assign(Place::from(is_nan), differs, node);
        let (then, after) = (self.new_block(), self.new_block());
        self.branch(Operand::Copy(Place::from(is_nan)), (then, after), node);
        self.start(then);
        again(self);
        self.terminate(mir::TerminatorKind::Goto(after), node);
        self.start(after);
    }
}
