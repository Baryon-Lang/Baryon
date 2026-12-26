//! Dropping a struct or tuple that owns much by a call instead of in place (roadmap 2.62).
//!
//! A value is dropped wherever a function can end, and every call that can fail is such a place.
//! Written in place each time, the drop of a struct with thirty arrays, lists and `str`s is
//! hundreds of instructions at each of them: in a long `main` with ten such values, most of the
//! program's text, which LLVM then takes most of its time to read. So such a struct is dropped by
//! an [outlined](Function::outlined) function, written once for each function that needs it.
//!
//! The function gets a copy of the value, not the value's own address. LLVM keeps the fields of a
//! struct in registers only while no call can reach them, and a loop over arrays that a struct
//! holds, `gas.x[i] += gas.u[i]`, took two and a half times as long when the drop at the end took
//! the address of `gas`.

use crate::Unsupported;
use crate::function::Function;
use types::{Type, TypeKind};

/// How many arrays, lists, `str`s and the like a value owns at least to be dropped by a call.
/// Between 4 and 16 a large program builds equally fast.
const MANY: usize = 8;

/// How many bytes a value has at most to be dropped by a call. A longer one, which holds a large
/// `Fixed`, is not worth the time and the stack of a copy.
const LARGEST: u64 = 4096;

impl<'db> Function<'_, '_, 'db> {
    /// Whether dropping the struct or tuple of type `ty` takes so much text that a call is to do
    /// it.
    pub(crate) fn is_long_to_drop(&self, ty: Type<'db>) -> bool {
        self.owned_within(ty) >= MANY
            && types::layout(self.types.db, ty, self.types.declared)
                .is_ok_and(|layout| layout.size() <= LARGEST)
    }

    /// How many drops are written to drop a value of type `ty`, where a struct that holds itself,
    /// which has functions of its own for that, counts as one.
    fn owned_within(&self, ty: Type<'db>) -> usize {
        match ty.kind(self.types.db) {
            TypeKind::Struct(_) if types::holds_itself(self.types.db, ty, self.types.declared) => 1,
            TypeKind::Tuple(_) | TypeKind::Struct(_) => (0..)
                .map_while(|position| self.types.field(ty, position).ok())
                .map(|field| self.owned_within(field))
                .sum(),
            TypeKind::Optional(value) => self.owned_within(*value),
            TypeKind::List(value) => 1 + self.owned_within(*value),
            _ => usize::from(self.owns_memory(ty)),
        }
    }

    /// Drops the struct or tuple of type `ty` at `address` through a copy and a call of its
    /// outlined `drop`, which is written on first use. All drops of one type copy into one stack
    /// slot.
    ///
    /// # Errors
    ///
    /// Fails when a field's drop needs what the backend does not build.
    pub(crate) fn drop_by_call(&mut self, address: &str, ty: Type<'db>) -> Result<(), Unsupported> {
        let container = self.types.value(ty)?;
        let drop = self.outlined("drop", ty, "ptr %value", &mut |function| {
            function.drop_fields("%value", ty)
        })?;
        let layout = types::layout(self.types.db, ty, self.types.declared)
            .map_err(|_| self.types.unsupported(ty))?;
        let written = self.drop_copies.iter().find(|(of, _)| *of == ty);
        let copy = if let Some((_, slot)) = written {
            slot.clone()
        } else {
            let slot = self.slot(&container);
            self.drop_copies.push((ty, slot.clone()));
            slot
        };
        self.declare("llvm.memcpy.p0.p0.i64", crate::bytes::MEMCPY);
        self.line(&format!(
            "call void @llvm.memcpy.p0.p0.i64(ptr {copy}, ptr {address}, i64 {}, i1 false)",
            layout.size()
        ));
        self.line(&format!("call void {drop}(ptr {copy})"));
        Ok(())
    }
}
