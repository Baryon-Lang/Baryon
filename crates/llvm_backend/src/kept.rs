//! The slots of `@cached_property` (decision 0125): [`Builtin::KeptFilled`],
//! [`Builtin::KeptFill`] and [`Builtin::KeptEmpty`](mir::Builtin::KeptEmpty).
//!
//! A slot is a `list[list[T]]` of exactly one inner list, which is empty until the property is
//! first read. The inner header lies in memory of its own, not in the struct, so filling it
//! writes nothing through the `readonly noalias` pointer that a borrowed struct arrives as.
//!
//! [`Builtin::KeptFilled`]: mir::Builtin::KeptFilled
//! [`Builtin::KeptFill`]: mir::Builtin::KeptFill

use crate::Unsupported;
use crate::function::{Function, block_label};
use crate::list::HEADER;
use mir::{Argument, BlockId, Place};

/// The bytes of a [`HEADER`]: a pointer and two 64-bit integers.
const HEADER_BYTES: u64 = 24;

impl<'db> Function<'_, '_, 'db> {
    /// Writes `destination = the slot holds a value` and goes to `target`. The load acquires, so
    /// what the thread that filled the slot wrote before is seen after it.
    pub(crate) fn kept_filled(
        &mut self,
        arguments: &[Argument<'db>],
        destination: &Place,
        target: BlockId,
    ) -> Result<(), Unsupported> {
        let [Argument::Borrow(slot)] = arguments else {
            return Err(Unsupported::new("a kept value's test with these arguments"));
        };
        let (slot, _) = self.place(slot)?;
        let filled = self.slot_filled(&slot);
        let (address, _) = self.place(destination)?;
        self.line(&format!("store i1 {filled}, ptr {address}"));
        self.line(&format!("br label %{}", block_label(target)));
        Ok(())
    }

    /// Writes the call that offers a value to a slot, whose destination gets back what the slot
    /// does not keep, and goes to `target`.
    pub(crate) fn kept_fill(
        &mut self,
        arguments: &[Argument<'db>],
        destination: &Place,
        target: BlockId,
    ) -> Result<(), Unsupported> {
        let [Argument::Borrow(slot), Argument::Owned(value)] = arguments else {
            return Err(Unsupported::new("a kept value with these arguments"));
        };
        let (value, _) = self.value(value)?;
        let (slot, _) = self.place(slot)?;
        let (address, _) = self.place(destination)?;
        self.line(&format!("store {HEADER} {value}, ptr {address}"));
        self.exchange(&slot, &address, false);
        self.line(&format!("br label %{}", block_label(target)));
        Ok(())
    }

    /// Writes the emptying of a slot into `destination`, and goes to `target`. A slot that is
    /// empty already, as most are when a struct changes, costs one load and one branch.
    pub(crate) fn kept_empty(
        &mut self,
        arguments: &[Argument<'db>],
        destination: &Place,
        target: BlockId,
    ) -> Result<(), Unsupported> {
        let [Argument::Borrow(slot)] = arguments else {
            return Err(Unsupported::new(
                "a kept value's removal with these arguments",
            ));
        };
        let (slot, _) = self.place(slot)?;
        let (address, _) = self.place(destination)?;
        self.line(&format!("store {HEADER} zeroinitializer, ptr {address}"));
        let filled = self.slot_filled(&slot);
        let (take, target) = (self.fresh_block(), block_label(target));
        self.line(&format!("br i1 {filled}, label %{take}, label %{target}"));
        self.line_label(&take);
        self.exchange(&slot, &address, true);
        self.line(&format!("br label %{target}"));
        Ok(())
    }

    /// Whether the slot at `slot` holds a value, an `i1`: one load in a release build, and a call
    /// that does the same load in a debug build. The nightly race check runs debug builds, and
    /// can follow the call but not the load (`docs/bug-hunts.md`).
    fn slot_filled(&mut self, slot: &str) -> String {
        if !self.constants.wraps {
            self.declare(
                "baryon_rt_kept_length",
                "declare i64 @baryon_rt_kept_length(ptr) nounwind",
            );
            let length = self.emit(&format!("call i64 @baryon_rt_kept_length(ptr {slot})"));
            return self.emit(&format!("icmp ne i64 {length}, 0"));
        }
        let length_at = self.emit(&format!(
            "getelementptr inbounds {HEADER}, ptr {slot}, i32 0, i32 1"
        ));
        let length = self.emit(&format!(
            "load atomic i64, ptr {length_at} acquire, align 8"
        ));
        self.emit(&format!("icmp ne i64 {length}, 0"))
    }

    /// Calls the runtime to exchange the lists at `slot` and `value` when the slot is `filled`.
    fn exchange(&mut self, slot: &str, value: &str, filled: bool) {
        self.declare(
            "baryon_rt_kept_exchange",
            "declare void @baryon_rt_kept_exchange(ptr, ptr, i1 zeroext) nounwind",
        );
        self.line(&format!(
            "call void @baryon_rt_kept_exchange(ptr {slot}, ptr {value}, i1 zeroext {filled})"
        ));
    }

    /// Gives the struct copied to memory that holds `address` a new, empty slot there, in place
    /// of the original's. The copy computes its value again when it is read: copying the kept
    /// one would read it while another thread may be filling the slot.
    pub(crate) fn empty_slot(&mut self, address: &str) {
        let location = self.constants.location(self.span);
        self.declare(
            "baryon_rt_allocate_array",
            "declare noalias nonnull ptr @baryon_rt_allocate_array(i64, i64, i64, ptr) nounwind",
        );
        let inner = self.emit(&format!(
            "call ptr @baryon_rt_allocate_array(i64 1, i64 {HEADER_BYTES}, i64 8, ptr {location})"
        ));
        self.line(&format!("store {HEADER} zeroinitializer, ptr {inner}"));
        let outer = self.emit(&format!("insertvalue {HEADER} poison, ptr {inner}, 0"));
        let outer = self.emit(&format!("insertvalue {HEADER} {outer}, i64 1, 1"));
        let outer = self.emit(&format!("insertvalue {HEADER} {outer}, i64 1, 2"));
        self.line(&format!("store {HEADER} {outer}, ptr {address}"));
    }
}
