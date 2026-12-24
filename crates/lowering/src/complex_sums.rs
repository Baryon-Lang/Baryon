//! `sum` of a list or a generator into a complex number (roadmap 1.7.101): of complex numbers,
//! and of any numbers with a complex start.
//!
//! It adds as CPython 3.14 does: the real and the imaginary parts are two sums of floats, each
//! with Neumaier's compensation (`compensated`), so `sum([0.1 + 1e16j, 1j, -1e16j])` keeps the
//! `1j` that one `+` at a time loses, as Python 3.13 does. A real number adds to the real part
//! alone, so an infinite one leaves the imaginary part as it is. After a real start the first
//! element is added without compensation, as CPython adds it before its complex loop begins.
//!
//! One sign differs from CPython 3.14: a sum whose imaginary parts are all `-0.0` has the
//! imaginary part `0.0`, since `0 + z` gives that here, as it does in Python 3.13.

use crate::builder::Builder;
use crate::complex::{IMAGINARY, REAL};
use mir::{Local, Operand, Place, Projection, Rvalue};
use syntax::NodeId;
use types::Type;

/// A sum into a complex number while its loop runs.
#[derive(Clone, Copy)]
pub(crate) struct ComplexSum<'db> {
    /// The complex type of the sum.
    ty: Type<'db>,
    /// The total of the real parts and its compensation, floats.
    real: (Local, Local),
    /// The total of the imaginary parts and its compensation, floats.
    imaginary: (Local, Local),
    /// After a real start, whether the first element has been added; `None` otherwise.
    begun: Option<Local>,
}

impl<'db> Builder<'db> {
    /// Begins a sum of the complex type `ty` for the call `node`: from `start`, or from zero.
    pub(crate) fn complex_sum(
        &mut self,
        ty: Type<'db>,
        start: Option<NodeId>,
        node: NodeId,
    ) -> ComplexSum<'db> {
        let part = self.part_type(ty);
        let zero = Operand::Constant(self.number_constant(part, 0));
        let parts = match start {
            Some(start) => {
                let value = self.operand_as(start, ty);
                self.parts_of(value, ty, node)
            }
            None => [zero.clone(), zero.clone()],
        };
        let [real, imaginary] = parts.map(|first| {
            let (total, compensation) = (self.temporary(part, node), self.temporary(part, node));
            self.assign(Place::from(total), Rvalue::Use(first), node);
            self.assign(Place::from(compensation), Rvalue::Use(zero.clone()), node);
            (total, compensation)
        });
        // To zero, which is no start at all, the compensated step adds the first exactly too.
        let real_start = start.is_some_and(|start| !self.is_complex(self.ty(start)));
        ComplexSum {
            ty,
            real,
            imaginary,
            begun: real_start.then(|| self.truth_flag(false, node)),
        }
    }

    /// Adds `term`, a number of type `element`, to `sum`.
    pub(crate) fn add_to_complex_sum(
        &mut self,
        sum: ComplexSum<'db>,
        (term, element): (Operand<'db>, Type<'db>),
        node: NodeId,
    ) {
        let part = self.part_type(sum.ty);
        let real = if self.is_complex(element) {
            let value = self.convert(term, element, sum.ty, node);
            let [real, imaginary] = self.parts_of(value, sum.ty, node);
            self.neumaier_step(sum.imaginary, imaginary, part, node);
            real
        } else {
            self.convert(term, element, part, node)
        };
        match sum.begun {
            Some(begun) => {
                let (total, compensation) = sum.real;
                self.step_after_first((total, compensation, begun), real, part, node);
            }
            None => self.neumaier_step(sum.real, real, part, node),
        }
    }

    /// Ends `sum`: adds each compensation to its total and writes the two parts into `place`.
    pub(crate) fn finish_complex_sum(&mut self, place: &Place, sum: ComplexSum<'db>, node: NodeId) {
        let part = self.part_type(sum.ty);
        for (field, (total, compensation)) in [(REAL, sum.real), (IMAGINARY, sum.imaginary)] {
            self.add_compensation((total, compensation), part, node);
            let target = place.clone().project(Projection::Field(field));
            self.assign(target, Rvalue::Use(Operand::Copy(Place::from(total))), node);
        }
    }

    /// The real and the imaginary part of `value`, a complex number of type `ty`.
    fn parts_of(&mut self, value: Operand<'db>, ty: Type<'db>, node: NodeId) -> [Operand<'db>; 2] {
        let held = Place::from(self.temporary(ty, node));
        self.assign(held.clone(), Rvalue::Use(value), node);
        [REAL, IMAGINARY].map(|field| Operand::Copy(held.clone().project(Projection::Field(field))))
    }
}
