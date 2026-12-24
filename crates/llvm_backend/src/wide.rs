//! The full product of two `u64`s with a carry added,
//! [`Builtin::CarryingProduct`](mir::Builtin::CarryingProduct): LLVM's 128-bit integers do it in one multiplication and one
//! addition of the processor, on `x86_64` and on `aarch64`.

use crate::Unsupported;
use crate::function::{Function, block_label};
use mir::{Argument, BlockId, Place};

impl<'db> Function<'_, '_, 'db> {
    /// Writes the high and the low 64 bits of `a * b + c` into `destination`, a
    /// `tuple[u64, u64]`, and goes to `target`. The largest result, `(2^64 - 1) * 2^64`, fits in
    /// 128 bits, so neither step can overflow.
    pub(crate) fn carrying_product(
        &mut self,
        arguments: &[Argument<'db>],
        destination: &Place,
        target: BlockId,
    ) -> Result<(), Unsupported> {
        let [
            Argument::Owned(a),
            Argument::Owned(b),
            Argument::Owned(carry),
        ] = arguments
        else {
            return Err(Unsupported::new(
                "the carrying product with these arguments",
            ));
        };
        let mut wide = Vec::with_capacity(3);
        for operand in [a, b, carry] {
            let (value, _) = self.value(operand)?;
            wide.push(self.emit(&format!("zext i64 {value} to i128")));
        }
        let product = self.emit(&format!("mul nuw i128 {}, {}", wide[0], wide[1]));
        let sum = self.emit(&format!("add nuw i128 {product}, {}", wide[2]));
        let shifted = self.emit(&format!("lshr i128 {sum}, 64"));
        let (address, _) = self.place(destination)?;
        for (index, half) in [shifted, sum].into_iter().enumerate() {
            let half = self.emit(&format!("trunc i128 {half} to i64"));
            let field = self.emit(&format!(
                "getelementptr inbounds {{ i64, i64 }}, ptr {address}, i32 0, i32 {index}"
            ));
            self.line(&format!("store i64 {half}, ptr {field}"));
        }
        self.line(&format!("br label %{}", block_label(target)));
        Ok(())
    }
}
