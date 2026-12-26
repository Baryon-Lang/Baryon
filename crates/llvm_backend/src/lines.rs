//! A [`Builtin::ReduceLines`](mir::Builtin::ReduceLines), the sum, smallest, largest or variance of
//! each line of a large array of floats, as a call of the runtime's `baryon_rt_reduce_lines_f64` or
//! its `f32` form, which shares the lines among the cores (roadmap 3.10.31).

use crate::Unsupported;
use crate::function::{Function, block_label};
use crate::ty::Number;
use mir::{Argument, BlockId, LineReduction};

impl<'db> Function<'_, '_, 'db> {
    /// Writes the `reduction` of each line of an array along `axis` into the new array lowering
    /// made for them, and goes to `target`.
    ///
    /// The lengths and strides are copied into slots of their own. The address of the array's
    /// header would let it be read and written elsewhere, for all LLVM knows, and the loops
    /// lowering writes beside this call for small arrays would then load it again at every step.
    pub(crate) fn reduce_lines(
        &mut self,
        (reduction, axis): (LineReduction, u32),
        arguments: &[Argument<'db>],
        target: BlockId,
    ) -> Result<(), Unsupported> {
        let [
            Argument::Borrow(source),
            Argument::Owned(divisor),
            Argument::InOut(result),
        ] = arguments
        else {
            return Err(Unsupported::new(
                "a reduction along an axis with other arguments than an array, a divisor and a result",
            ));
        };
        let (source_address, ty) = self.place(source)?;
        let (element, rank) = self.array(ty)?;
        let (llvm, suffix) = match self.types.number(element) {
            Some(Number::Float(32)) => ("float", "f32"),
            Some(Number::Float(_)) => ("double", "f64"),
            _ => return Err(self.types.unsupported(element)),
        };
        let header = format!("[{rank} x i64]");
        let [lengths, strides] = [(); 2].map(|()| self.slot(&header));
        for dimension in 0..rank {
            let length = self.length(source, dimension)?;
            let stride = self.stride(source, dimension)?;
            for (slot, value) in [(&lengths, length), (&strides, stride)] {
                let at = self.emit(&format!(
                    "getelementptr inbounds {header}, ptr {slot}, i32 0, i32 {dimension}"
                ));
                self.line(&format!("store i64 {value}, ptr {at}"));
            }
        }
        let data = self.emit(&format!("load ptr, ptr {source_address}"));
        let (result_address, _) = self.place(result)?;
        let into = self.emit(&format!("load ptr, ptr {result_address}"));
        let number = match reduction {
            LineReduction::Sum => 0,
            LineReduction::Min => 1,
            LineReduction::Max => 2,
            LineReduction::Squares => 3,
            LineReduction::Root => 4,
        };
        let (divisor, _) = self.value(divisor)?;
        let function = format!("baryon_rt_reduce_lines_{suffix}");
        self.declare(
            &function,
            &format!(
                "declare void @{function}(ptr nocapture, i32, ptr nocapture, ptr nocapture, i32, \
                 i32, {llvm}, ptr nocapture) nounwind"
            ),
        );
        self.line(&format!(
            "call void @{function}(ptr {data}, i32 {rank}, ptr {lengths}, ptr {strides}, \
             i32 {axis}, i32 {number}, {llvm} {divisor}, ptr {into})"
        ));
        self.line(&format!("br label %{}", block_label(target)));
        Ok(())
    }
}
