//! `NumPy`'s array methods `a.clip(lo, hi)`, `a.round(decimals)` and `a.nonzero()` (roadmap
//! 1.14.12), with `NumPy`'s results bit for bit.
//!
//! `clip` and `round` work on arrays of any rank, so each writes a loop nest over a new array
//! of the receiver's shape. `nonzero` of a rank-1 array is the function of that name in
//! `<std>/arrays.byn`, generic over the element type, as `argmax` is; past one dimension it is
//! two loop nests, one to count and one to fill an array of positions per dimension (1.14.24).

use crate::builder::Builder;
use mir::{
    BinaryOperator, Constant, ConstantValue, Local, MathFunction, Operand, Place, Projection,
    Rvalue,
};
use syntax::{NodeId, SyntaxKind};
use types::{Primitive, Type, TypeKind};

/// The most decimals `round` counts powers of ten for: ten to the 309th is already infinite in
/// an `f64`, so any larger count gives the same result.
const LARGEST_DECIMALS: i128 = 400;

impl<'db> Builder<'db> {
    /// `a.clip(lo, hi)` into `place`: a new array of `a`'s shape whose elements are `a`'s,
    /// raised to `lo` and then lowered to `hi`, as `NumPy`'s `minimum(maximum(a, lo), hi)`.
    /// The bounds are read from the call `node`, by position or as `min=` and `max=`; one left
    /// out or written `None` is skipped, so `a.clip(None, hi)` only lowers (roadmap 1.14.23).
    ///
    /// The elements are converted to the result's element type first, which is a float type
    /// when the bounds are floats and `a` holds whole numbers. A NaN element stays NaN, and a
    /// NaN bound makes every element NaN, as `NumPy`'s `maximum` and `minimum` give. When `lo`
    /// is above `hi` every element is `hi`. On a tie between `0.0` and `-0.0`, one bound gives
    /// the bound and two keep the element, as `NumPy` does (roadmap 1.9.91).
    ///
    /// Cost: one allocation and one pass over the elements.
    pub(crate) fn array_clip(&mut self, place: Place, array: NodeId, node: NodeId) {
        let (from, to) = (self.ty(array), self.ty(node));
        let (source_element, element) = (self.element(from), self.element(to));
        let float = self.is_float(element);
        let boolean = self.boolean_type();
        let (positional, keywords) = self.call_arguments(node);
        let mut given = [positional.first().copied(), positional.get(1).copied()];
        for (name, value) in keywords {
            match name {
                "min" | "lower" => given[0] = Some(value),
                "max" | "upper" => given[1] = Some(value),
                _ => {}
            }
        }
        let given =
            given.map(|bound| bound.filter(|&bound| self.tree.kind(bound) != SyntaxKind::None));
        // One bound is `NumPy`'s `maximum` or `minimum`, which gives the bound on a tie, so
        // `-0.0` raised to `0.0` is `0.0`; with two, its `clip` keeps the element on a tie.
        let operators = if given.iter().flatten().count() == 1 {
            [BinaryOperator::LessEqual, BinaryOperator::GreaterEqual]
        } else {
            [BinaryOperator::Less, BinaryOperator::Greater]
        };
        let mut bounds = Vec::new();
        for (operator, bound) in operators.into_iter().zip(given) {
            let Some(bound) = bound else {
                continue;
            };
            let value = self.operand_as(bound, element);
            let value = self.held(element, value, node);
            let nan = float.then(|| self.is_nan(value, boolean, node));
            bounds.push((operator, value, nan));
        }
        let source = self.borrow(array);
        let lengths: Vec<Operand<'db>> = (0..self.rank(from))
            .map(|dimension| self.length(&source, from, dimension, node))
            .collect();
        let result = self.temporary(to, node);
        self.assign(
            Place::from(result),
            Rvalue::NewArray(to, lengths.clone()),
            node,
        );
        let value = self.temporary(element, node);
        let past = self.temporary(boolean, node);
        self.loop_nest(&lengths, &mut Vec::new(), node, &mut |builder, indices| {
            let index = Projection::Index(indices.to_vec());
            let read = Operand::Copy(source.clone().project(index.clone()));
            let read = if source_element == element {
                Rvalue::Use(read)
            } else {
                Rvalue::Convert(read, element)
            };
            builder.assign(Place::from(value), read, node);
            for &(operator, bound, nan) in &bounds {
                let current = Operand::Copy(Place::from(value));
                let test = Rvalue::Binary(operator, current, Operand::Copy(Place::from(bound)));
                builder.assign(Place::from(past), test, node);
                if let Some(nan) = nan {
                    let either = Rvalue::Binary(
                        BinaryOperator::BitOr,
                        Operand::Copy(Place::from(past)),
                        Operand::Copy(Place::from(nan)),
                    );
                    builder.assign(Place::from(past), either, node);
                }
                let (replace, join) = (builder.new_block(), builder.new_block());
                builder.branch(Operand::Copy(Place::from(past)), (replace, join), node);
                builder.start(replace);
                let bound = Rvalue::Use(Operand::Copy(Place::from(bound)));
                builder.assign(Place::from(value), bound, node);
                builder.terminate(mir::TerminatorKind::Goto(join), node);
                builder.start(join);
            }
            let at = Place::from(result).project(index);
            builder.assign(at, Rvalue::Use(Operand::Copy(Place::from(value))), node);
        });
        let moved = self.take(Place::from(result), to);
        self.assign(place, Rvalue::Use(moved), node);
    }

    /// `a.round(decimals)` into `place`: a new array of `a`'s shape with each element rounded
    /// to `decimals` places, half to even, as `NumPy` rounds: with `f` ten to the power of
    /// `|decimals|`, `rint(x * f) / f` when `decimals` is 0 or more and `rint(x / f) * f` when
    /// it is less. `f` is a float made by multiplying 1 by 10 that many times, which is the
    /// value `NumPy` uses, exact up to 22 places.
    ///
    /// Whole numbers are copied when `decimals` is 0 or more. Otherwise they are rounded as
    /// `NumPy` rounds them, through an `f64`, so a value past 2**53 rounds as that float does,
    /// and the result converts back, panicking where it does not fit.
    ///
    /// Cost: one allocation and one pass over the elements, plus `|decimals|` multiplications.
    pub(crate) fn array_round_to(
        &mut self,
        place: Place,
        (array, decimals): (NodeId, NodeId),
        node: NodeId,
    ) {
        let ty = self.ty(array);
        let int = self.int_type();
        let decimals = self.operand_as(decimals, int);
        let decimals = self.held(int, decimals, node);
        let source = self.borrow(array);
        let result = self.rounded_array(&source, ty, decimals, node);
        let moved = self.take(Place::from(result), ty);
        self.assign(place, Rvalue::Use(moved), node);
    }

    /// The new array of [`Builder::array_round_to`], for the array of type `ty` borrowed at
    /// `source` and the number of `decimals` a local holds. The caller owns it.
    pub(crate) fn rounded_array(
        &mut self,
        source: &Place,
        ty: Type<'db>,
        decimals: Local,
        node: NodeId,
    ) -> Local {
        let element = self.element(ty);
        let float = if self.is_float(element) {
            element
        } else {
            Type::new(
                self.db,
                TypeKind::Primitive(Primitive::Float(types::Float::F64)),
            )
        };
        let (scale, negative) = self.power_of_ten(decimals, float, node);
        let lengths: Vec<Operand<'db>> = (0..self.rank(ty))
            .map(|dimension| self.length(source, ty, dimension, node))
            .collect();
        let result = self.temporary(ty, node);
        self.assign(
            Place::from(result),
            Rvalue::NewArray(ty, lengths.clone()),
            node,
        );
        let whole = !self.is_float(element);
        let value = self.temporary(float, node);
        self.loop_nest(&lengths, &mut Vec::new(), node, &mut |builder, indices| {
            let index = Projection::Index(indices.to_vec());
            let read = Operand::Copy(source.clone().project(index.clone()));
            let at = Place::from(result).project(index);
            let join = builder.new_block();
            if whole {
                // Whole numbers with `decimals` of 0 or more keep their value.
                let (keep, round) = (builder.new_block(), builder.new_block());
                builder.branch(Operand::Copy(Place::from(negative)), (round, keep), node);
                builder.start(keep);
                builder.assign(at.clone(), Rvalue::Use(read.clone()), node);
                builder.terminate(mir::TerminatorKind::Goto(join), node);
                builder.start(round);
            }
            let read = if whole {
                Rvalue::Convert(read, float)
            } else {
                Rvalue::Use(read)
            };
            builder.assign(Place::from(value), read, node);
            builder.scaled_round(value, (scale, negative), node);
            let rounded = Operand::Copy(Place::from(value));
            let written = if whole {
                Rvalue::Convert(rounded, element)
            } else {
                Rvalue::Use(rounded)
            };
            builder.assign(at, written, node);
            builder.terminate(mir::TerminatorKind::Goto(join), node);
            builder.start(join);
        });
        result
    }

    /// `a.nonzero()` of an `Array` of numbers or `bool`s, into `place`: for rank 1, a call of
    /// `nonzero` in `<std>/arrays.byn`, which gives a tuple of one array, the positions of the
    /// elements that are not zero. `bool`s go as `i64`s, 0 and 1, as `argmax` sends them. An
    /// array of rank 2 or more goes to `array_nonzero_nest`.
    pub(crate) fn array_nonzero(&mut self, place: Place, array: NodeId, node: NodeId) {
        if self.rank(self.ty(array)) > 1 {
            return self.array_nonzero_nest(place, array, node);
        }
        let (source, returns) = (self.borrow(array), self.ty(node));
        let element = self.element(self.ty(array));
        let flag = matches!(element.kind(self.db), TypeKind::Primitive(Primitive::Bool));
        let walked = if flag { self.int_type() } else { element };
        let source = self.converted(source, element, walked, node);
        let Some(result) = self.frame_call("nonzero", vec![walked], vec![source], returns, node)
        else {
            return;
        };
        let moved = self.take(Place::from(result), returns);
        self.assign(place, Rvalue::Use(moved), node);
    }

    /// `a.nonzero()` on an `Array` of rank 2 or more, into `place`: a tuple of one
    /// `Array[i64, 1]` for each dimension, the positions of the elements that are not zero in
    /// row-major order, as `NumPy` gives them (roadmap 1.14.24). Element `k` of the arrays
    /// together is the index of the `k`-th such element. A NaN is not zero, `-0.0` is, and a
    /// `bool` is its own test.
    ///
    /// Cost: two passes over the elements, one to count and one to fill, and one allocation
    /// per dimension.
    fn array_nonzero_nest(&mut self, place: Place, array: NodeId, node: NodeId) {
        let (ty, returns) = (self.ty(array), self.ty(node));
        let element = self.element(ty);
        let (int, boolean) = (self.int_type(), self.boolean_type());
        let flag = matches!(element.kind(self.db), TypeKind::Primitive(Primitive::Bool));
        let zero = Operand::Constant(self.number_constant(element, 0));
        let source = self.borrow(array);
        let lengths: Vec<Operand<'db>> = (0..self.rank(ty))
            .map(|dimension| self.length(&source, ty, dimension, node))
            .collect();
        let test = self.temporary(boolean, node);
        let tested = |builder: &mut Self, indices: &[Local]| {
            let read = Operand::Copy(source.clone().project(Projection::Index(indices.to_vec())));
            let value = if flag {
                Rvalue::Use(read)
            } else {
                Rvalue::Binary(BinaryOperator::NotEqual, read, zero.clone())
            };
            builder.assign(Place::from(test), value, node);
        };
        let start = Rvalue::Use(Operand::Constant(self.number_constant(int, 0)));
        let count = self.temporary(int, node);
        self.assign(Place::from(count), start.clone(), node);
        self.loop_nest(&lengths, &mut Vec::new(), node, &mut |builder, indices| {
            tested(builder, indices);
            builder.when(test, node, &mut |builder| builder.increment(count, node));
        });
        let positions = Type::new(
            self.db,
            TypeKind::Array {
                element: int,
                rank: 1,
            },
        );
        let each: Vec<Local> = lengths
            .iter()
            .map(|_| {
                let made = self.temporary(positions, node);
                let length = vec![Operand::Copy(Place::from(count))];
                self.assign(Place::from(made), Rvalue::NewArray(positions, length), node);
                made
            })
            .collect();
        let next = self.temporary(int, node);
        self.assign(Place::from(next), start, node);
        self.loop_nest(&lengths, &mut Vec::new(), node, &mut |builder, indices| {
            tested(builder, indices);
            builder.when(test, node, &mut |builder| {
                for (&made, &index) in each.iter().zip(indices) {
                    let at = Projection::Index(vec![next]);
                    let written = Rvalue::Use(Operand::Copy(Place::from(index)));
                    builder.assign(Place::from(made).project(at), written, node);
                }
                builder.increment(next, node);
            });
        });
        let moved = each
            .into_iter()
            .map(|made| self.take(Place::from(made), positions))
            .collect();
        self.assign(place, Rvalue::Aggregate(returns, moved), node);
    }

    /// Runs `then` when the `bool` in `test` holds, and carries on after it either way.
    pub(crate) fn when(&mut self, test: Local, node: NodeId, then: &mut dyn FnMut(&mut Self)) {
        let (set, after) = (self.new_block(), self.new_block());
        self.branch(Operand::Copy(Place::from(test)), (set, after), node);
        self.start(set);
        then(self);
        self.terminate(mir::TerminatorKind::Goto(after), node);
        self.start(after);
    }

    /// Rounds the float in `value` in place, half to even, at the scale `NumPy` uses:
    /// `rint(value * scale) / scale`, or `rint(value / scale) * scale` when `negative` holds.
    fn scaled_round(&mut self, value: Local, (scale, negative): (Local, Local), node: NodeId) {
        let copy = |local: Local| Operand::Copy(Place::from(local));
        let (up, down, join) = (self.new_block(), self.new_block(), self.new_block());
        self.branch(copy(negative), (down, up), node);
        let orders = [
            (up, BinaryOperator::Multiply, BinaryOperator::Divide),
            (down, BinaryOperator::Divide, BinaryOperator::Multiply),
        ];
        for (block, first, second) in orders {
            self.start(block);
            let scaled = Rvalue::Binary(first, copy(value), copy(scale));
            self.assign(Place::from(value), scaled, node);
            self.math_call(
                Place::from(value),
                MathFunction::RoundEven,
                vec![copy(value)],
                node,
            );
            let back = Rvalue::Binary(second, copy(value), copy(scale));
            self.assign(Place::from(value), back, node);
            self.terminate(mir::TerminatorKind::Goto(join), node);
        }
        self.start(join);
    }

    /// Ten to the power of `|decimals|` as the float type `float`, made as `NumPy` makes it by
    /// multiplying 1 by 10 that many times in an `f64`, and whether `decimals` is negative.
    /// `decimals` is first held to −400 to 400: ten to the 309th is already infinite, so the
    /// result is the same, where counting to `|decimals|` took forever and `-decimals`
    /// overflowed at the smallest `int` (roadmap 1.9.874, Neon's issue #1327).
    fn power_of_ten(&mut self, decimals: Local, float: Type<'db>, node: NodeId) -> (Local, Local) {
        let (int, boolean) = (self.int_type(), self.boolean_type());
        let double = Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Float(types::Float::F64)),
        );
        let copy = |local: Local| Operand::Copy(Place::from(local));
        let integer = |value: i128| {
            Operand::Constant(Constant {
                ty: int,
                value: ConstantValue::Integer(value),
            })
        };
        let decimals = self.clamped(decimals, LARGEST_DECIMALS, node);
        let negative = self.temporary(boolean, node);
        let less = Rvalue::Binary(BinaryOperator::Less, copy(decimals), integer(0));
        self.assign(Place::from(negative), less, node);
        let count = self.temporary(int, node);
        self.assign(Place::from(count), Rvalue::Use(copy(decimals)), node);
        let (flip, counted) = (self.new_block(), self.new_block());
        self.branch(copy(negative), (flip, counted), node);
        self.start(flip);
        let flipped = Rvalue::Binary(BinaryOperator::Subtract, integer(0), copy(decimals));
        self.assign(Place::from(count), flipped, node);
        self.terminate(mir::TerminatorKind::Goto(counted), node);
        self.start(counted);
        let power = self.temporary(double, node);
        let one = Operand::Constant(Constant {
            ty: double,
            value: ConstantValue::Float(1.0_f64.to_bits()),
        });
        self.assign(Place::from(power), Rvalue::Use(one), node);
        let ten = Operand::Constant(Constant {
            ty: double,
            value: ConstantValue::Float(10.0_f64.to_bits()),
        });
        self.loop_nest(&[copy(count)], &mut Vec::new(), node, &mut |builder, _| {
            let times = Rvalue::Binary(BinaryOperator::Multiply, copy(power), ten.clone());
            builder.assign(Place::from(power), times, node);
        });
        if float == double {
            return (power, negative);
        }
        let scale = self.temporary(float, node);
        self.assign(
            Place::from(scale),
            Rvalue::Convert(copy(power), float),
            node,
        );
        (scale, negative)
    }

    /// The `int` in `value` held to `-bound` to `bound`, as a new local.
    fn clamped(&mut self, value: Local, bound: i128, node: NodeId) -> Local {
        let (int, boolean) = (self.int_type(), self.boolean_type());
        let integer = |value: i128| Operand::Constant(Constant::integer(int, value));
        let held = self.temporary(int, node);
        self.assign(
            Place::from(held),
            Rvalue::Use(Operand::Copy(Place::from(value))),
            node,
        );
        for (operator, limit) in [
            (BinaryOperator::Greater, bound),
            (BinaryOperator::Less, -bound),
        ] {
            let past = self.temporary(boolean, node);
            let test = Rvalue::Binary(operator, Operand::Copy(Place::from(value)), integer(limit));
            self.assign(Place::from(past), test, node);
            let (cut, kept) = (self.new_block(), self.new_block());
            self.branch(Operand::Copy(Place::from(past)), (cut, kept), node);
            self.start(cut);
            self.assign(Place::from(held), Rvalue::Use(integer(limit)), node);
            self.terminate(mir::TerminatorKind::Goto(kept), node);
            self.start(kept);
        }
        held
    }

    /// Whether the float in `value` is NaN, `value != value`, as a new local of `boolean`.
    fn is_nan(&mut self, value: Local, boolean: Type<'db>, node: NodeId) -> Local {
        let copy = Operand::Copy(Place::from(value));
        let local = self.temporary(boolean, node);
        let test = Rvalue::Binary(BinaryOperator::NotEqual, copy.clone(), copy);
        self.assign(Place::from(local), test, node);
        local
    }
}
