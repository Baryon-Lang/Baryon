//! How each parameter arrives: the function's `define` line and entry block, and which locals
//! a body changes, so a read-only parameter it changes gets a copy of its own.
//!
//! A `Borrow` parameter that is not passed by value arrives as a `noalias readonly` pointer to
//! the caller's memory. The language reference ("Values and references") says a copy type is
//! passed by value: the function holds its own copy and may change it without the caller
//! seeing. A `Copy` struct is passed by pointer all the same, so a body that changed it wrote
//! through the caller's pointer: the caller's value changed, and with the pointer marked
//! `readonly` the store was undefined behaviour that let LLVM read a loop's condition once
//! (roadmap 1.9.161). A parameter this module finds changed is copied into a slot of its own on
//! entry instead; one the body only reads keeps the caller's pointer and costs no copy.
//!
//! A [large](crate::ty::Types::large) `Owned` parameter arrives as a pointer too, `noalias`, to
//! memory that the caller does not read again: where the value was before it was moved, or a copy
//! of it. A struct of 521 numbers and pointers used to arrive as 521 arguments, and `clang` took
//! time that grows with the square of them, at each call and in the function (roadmap 2.79).
//!
//! All these pointers are `nocapture`: no function keeps the address of what it borrows, since a
//! reference cannot be stored, and a method that hands out a `Borrow[T]` returns the element's
//! position, not its address (decision 0101). LLVM works that out for most functions, but not for
//! one that calls itself (the [`cycles`](crate::cycles) module). There it took every element
//! stored for a possible change of the array's own header, read the header again for each element,
//! and computed one element at a time (roadmap 2.34).

use super::Function;
use crate::Unsupported;
use crate::literal::global;
use crate::ty::Repr;
use mir::{Argument, Body, LocalKind, Place, StatementKind, TerminatorKind};
use std::fmt::Write as _;
use types::{Mode, Type, TypeKind};

/// How a parameter arrives, which decides where its local lives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Passing {
    /// Not a parameter, or a parameter passed by value: the local is a stack slot.
    Slot,
    /// A borrow passed as a pointer, or a large value that the function owns: the local is the
    /// caller's memory, at the parameter.
    Pointer,
    /// A borrow, or a large value of a copied type, passed as a pointer that the body changes:
    /// the local is a stack slot that the entry block fills from the caller's memory.
    Copied,
}

impl Function<'_, '_, '_> {
    /// The `define` line, and the entry block: a slot per local, each by-value parameter stored
    /// in its slot with its padding set to zero (roadmap 1.9.1131), and a jump to the first
    /// block.
    ///
    /// A boxed `T | None` local (decision 0076) starts as null, `None`. Its drop is guarded by
    /// a drop flag, so that first value is never used; but at `-O2` LLVM may test the pointer
    /// before the flag, and Valgrind then reports a branch on an uninitialised value that
    /// changes nothing (roadmap 1.9.225, found by the 0.4.0 re-scan). One store per such local
    /// keeps the check strict without that report. A local that holds such a box inside it, a
    /// struct, tuple, union or optional with one in a field, is zeroed whole, which leaves each
    /// box null, for the same reason (roadmap 1.9.257).
    pub(super) fn prologue(&mut self, name: &str) -> Result<(String, String), Unsupported> {
        let returns = self.returns()?;
        let mut parameters = Vec::new();
        let mut entry = String::new();
        let changed = changed(self.body);
        // Each parameter stored whole into a slot here, whose padding is then set to zero.
        let mut stored = Vec::new();
        for (index, local) in self.body.locals.iter().enumerate() {
            let Repr::Value(ty) = self.types.repr(local.ty)? else {
                continue;
            };
            let slot = format!("%_{index}");
            let promoted = self.ssa.is_promoted(index);
            let LocalKind::Parameter { mode, .. } = &local.kind else {
                if index == 0 && self.types.large(local.ty) {
                    // The caller's slot for the value returned is the return local itself.
                    parameters.push(format!(
                        "ptr noalias{} {slot}",
                        self.types.pointee(local.ty)
                    ));
                    if self.holds_box(local.ty) {
                        let _ = writeln!(entry, "  store {ty} zeroinitializer, ptr {slot}");
                    }
                } else if !promoted {
                    let _ = writeln!(entry, "  {slot} = alloca {ty}");
                    if self.types.boxed(local.ty) {
                        let _ = writeln!(entry, "  store ptr null, ptr {slot}");
                    } else if self.holds_box(local.ty) {
                        let _ = writeln!(entry, "  store {ty} zeroinitializer, ptr {slot}");
                    }
                }
                continue;
            };
            let argument = format!("%a{index}");
            match mode {
                Mode::Borrow | Mode::Owned if self.types.lent(local.ty, *mode) => {
                    let pointee = self.types.pointee(local.ty);
                    parameters.push(format!(
                        "ptr noalias nocapture readonly{pointee} {argument}"
                    ));
                    self.passing[index] = if changed[index] {
                        // `%copied`, not `%c`: blocks are labelled `c0`, `c1`, ... and share
                        // the namespace (roadmap 1.9.1033, issues #1428 and #1313).
                        let _ = writeln!(entry, "  {slot} = alloca {ty}");
                        if self.types.large(local.ty) {
                            let copy = self.large_copy(&slot, &argument, local.ty)?;
                            let _ = writeln!(entry, "  {copy}");
                        } else {
                            let _ = writeln!(entry, "  %copied{index} = load {ty}, ptr {argument}");
                            let _ = writeln!(entry, "  store {ty} %copied{index}, ptr {slot}");
                        }
                        stored.push((slot.clone(), local.ty));
                        Passing::Copied
                    } else {
                        Passing::Pointer
                    };
                }
                _ if *mode == Mode::InOut || self.types.large(local.ty) => {
                    let pointee = self.types.pointee(local.ty);
                    parameters.push(format!("ptr noalias nocapture{pointee} {argument}"));
                    self.passing[index] = Passing::Pointer;
                }
                _ => {
                    parameters.push(format!("{ty} {argument}"));
                    if !promoted {
                        let _ = writeln!(entry, "  {slot} = alloca {ty}");
                    }
                }
            }
        }
        for (index, local) in self.body.locals.iter().enumerate() {
            if let (LocalKind::Parameter { .. }, Passing::Slot, Repr::Value(ty), false) = (
                &local.kind,
                self.passing[index],
                self.types.repr(local.ty)?,
                self.ssa.is_promoted(index),
            ) {
                let _ = writeln!(entry, "  store {ty} %a{index}, ptr %_{index}");
                stored.push((format!("%_{index}"), local.ty));
            }
        }
        // The body is not written yet, so what `zero_padding` writes is the entry block's.
        for (slot, ty) in stored {
            self.zero_padding(&slot, ty)?;
        }
        entry.push_str(&std::mem::take(&mut self.code));
        if !self.errors.is_empty() {
            parameters.push("ptr noalias %error".to_owned());
        }
        entry.push_str("  br label %bb0\n");
        let signature = format!(
            "define {returns} {}({})",
            global(name),
            parameters.join(", ")
        );
        Ok((signature, entry))
    }
}

impl<'db> Function<'_, '_, 'db> {
    /// Whether a value of `ty` holds a boxed `T | None` inside it, in a field, a tuple item, a
    /// union's member or an optional's value, without passing through another box. A struct
    /// holds no struct by value that holds it by value, so this ends.
    fn holds_box(&self, ty: Type<'db>) -> bool {
        match ty.kind(self.types.db) {
            TypeKind::Optional(_) if self.types.boxed(ty) => true,
            TypeKind::Optional(value) => self.holds_box(*value),
            TypeKind::Union(members) => members.iter().any(|&member| self.holds_box(member)),
            TypeKind::Tuple(_) | TypeKind::Struct(_) => (0..)
                .map_while(|position| self.types.field(ty, position).ok())
                .any(|field| self.holds_box(field)),
            _ => false,
        }
    }
}

/// Whether each local of `body`, by index, is written anywhere in it: assigned whole or in
/// part, added into, dropped, given as a call's destination, or passed where the callee or a
/// `prange` body may change it (`InOut`, a reduction or an accumulation).
///
/// The answer is about the body's text, not its paths: a write in a branch never taken still
/// counts, which at worst copies a parameter that did not need it.
pub(super) fn changed(body: &Body<'_>) -> Vec<bool> {
    let mut changed = vec![false; body.locals.len()];
    let mut mark = |place: &Place| {
        if let Some(flag) = changed.get_mut(place.local.index()) {
            *flag = true;
        }
    };
    for block in &body.blocks {
        for statement in &block.statements {
            match &statement.kind {
                StatementKind::Assign(place, _)
                | StatementKind::Drop(place)
                | StatementKind::Accumulate { place, .. } => mark(place),
            }
        }
        match &block.terminator.kind {
            TerminatorKind::Call {
                arguments,
                destination,
                ..
            } => {
                mark(destination);
                in_out(arguments, &mut mark);
            }
            TerminatorKind::ParallelFor {
                arguments,
                reductions,
                accumulations,
                ..
            } => {
                in_out(arguments, &mut mark);
                for reduction in reductions {
                    mark(&reduction.place);
                }
                for place in accumulations {
                    mark(place);
                }
            }
            _ => {}
        }
    }
    changed
}

/// Marks the place of each `InOut` argument in `arguments`.
fn in_out(arguments: &[Argument<'_>], mark: &mut impl FnMut(&Place)) {
    for argument in arguments {
        if let Argument::InOut(place) = argument {
            mark(place);
        }
    }
}
