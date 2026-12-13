//! Bytes held in memory as numbers, and back (decision 0036 as amended, roadmap 1.14.6):
//! `Array.frombuffer` is a call of [`Builtin::FromBuffer`] and `a.tobytes()` one of
//! [`Builtin::ToBytes`]. Neither has an error edge: a count or an offset out of range panics.
//! Each call writes a local of its own, which then moves to where the program put the result.
//!
//! - `Array.frombuffer(data, dtype, count, offset, stride, byteorder)` borrows the bytes and
//!   passes the count, the offset, the stride and whether to turn each element's bytes around;
//!   a count left out is -1, which reads to the end of the bytes, an offset left out is 0, a
//!   stride left out is 0, the element's size, and a `byteorder` left out is the machine's. The
//!   checker allows only a string literal as `byteorder`, so whether to turn the bytes is
//!   known here: only for big-endian bytes, `">"` or `"big"`, since every platform Baryon
//!   supports is little-endian. The element type is the destination's, so `dtype` passes
//!   nothing.
//! - `a.tobytes()` borrows the array, so a view or the value of an expression gives the
//!   elements it sees.

use crate::builder::Builder;
use mir::{
    Argument, Builtin, Callee, Constant, ConstantValue, Operand, Place, Rvalue, TerminatorKind,
};
use syntax::NodeId;

impl<'db> Builder<'db> {
    /// `Array.fromfile(...)` or `Array.frombuffer(...)`, whichever the checker recorded for the
    /// call `node`, into `place`; `arguments` are as it recorded them.
    pub(crate) fn array_from(&mut self, place: Place, arguments: &[Option<NodeId>], node: NodeId) {
        let buffer = self.typed.call(node).is_some_and(|call| {
            matches!(&call.callee, types::Callee::Builtin(name) if name == "Array.frombuffer")
        });
        if buffer {
            self.array_frombuffer(place, arguments, node);
        } else {
            self.array_fromfile(place, arguments, node);
        }
    }

    /// `Array.frombuffer(...)` into `place`, a new array; `arguments` are the bytes, the count,
    /// the offset, the stride and the byte order as the checker recorded them, `None` for one
    /// left out.
    fn array_frombuffer(&mut self, place: Place, arguments: &[Option<NodeId>], node: NodeId) {
        let &[Some(data), count, offset, stride, order] = arguments else {
            return self.unsupported(node, "these arguments of `Array.frombuffer`");
        };
        let int = self.int_type();
        let data = Argument::Borrow(self.borrow(data));
        let [count, offset, stride] =
            [(count, -1), (offset, 0), (stride, 0)].map(|(given, default)| {
                Argument::Owned(given.map_or_else(
                    || Operand::Constant(Constant::integer(int, default)),
                    |given| self.operand_as(given, int),
                ))
            });
        let big = order.is_some_and(|order| {
            matches!(
                self.operand(order),
                Operand::Constant(Constant { value: ConstantValue::Str(text), .. })
                    if text == ">" || text == "big"
            )
        });
        let swap = Argument::Owned(Operand::Constant(Constant {
            ty: self.boolean_type(),
            value: ConstantValue::Bool(big),
        }));
        let arguments = vec![data, count, offset, stride, swap];
        self.bytes_call(Builtin::FromBuffer, arguments, place, node);
    }

    /// `array.tobytes()` into `place`, a new `Array[u8, 1]`.
    pub(crate) fn array_tobytes(&mut self, place: Place, array: NodeId, node: NodeId) {
        let array = Argument::Borrow(self.borrow(array));
        self.bytes_call(Builtin::ToBytes, vec![array], place, node);
    }

    /// A call of `builtin`, which cannot fail, for the expression `node`: the new array goes
    /// into a local of its own, which then moves into `place`, so a `place` that already holds
    /// a value drops it as any assignment does.
    fn bytes_call(
        &mut self,
        builtin: Builtin,
        arguments: Vec<Argument<'db>>,
        place: Place,
        node: NodeId,
    ) {
        let made = self.temporary(self.ty(node), node);
        self.then(node, |next| TerminatorKind::Call {
            callee: Callee::Builtin(builtin),
            arguments,
            destination: made.into(),
            target: next,
            error: None,
        });
        self.assign(place, Rvalue::Use(Operand::Move(made.into())), node);
    }
}
