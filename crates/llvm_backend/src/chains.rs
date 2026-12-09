//! The drop of a struct that holds itself (decision 0076), written so a long chain of links does
//! not use one stack frame per link.
//!
//! A struct that holds itself holds a *box*, a boxed `T | None` that points to the next value
//! on the heap or is null: in a field of its own, as the `next` of a linked list or the `left`
//! and `right` of a tree, or inside a struct or tuple it holds by value, as in `Outer.inner:
//! Inner` with `Inner.next: Outer | None`. The box may hold another type, so two structs may
//! hold each other, `A.b: B | None` and `B.a: A | None`. Dropping what a box holds by calling
//! the drop again would take one stack frame per link and overflow the stack on a chain of a
//! few hundred thousand links. So each type has three [outlined](Function::outlined)
//! functions:
//!
//! - `drop` drops a value in place: its `__del__`, then every box taken off it, then its
//!   fields, then what the boxes held, through `release`;
//! - `fields` drops each field that owns memory, in order, its boxes empty by then;
//! - `release` drops a value on the heap the same way and frees its memory.
//!
//! What the boxes held is released in field order, and the last box that is not empty is
//! released by a tail call, `musttail`, which LLVM turns into a jump at every optimization
//! level:
//!
//! ```text
//! release(link):
//!     link.__del__()                  # sees its own boxes, as Python's would
//!     boxes = take every box off link
//!     fields(link); free(link)
//!     release(box) for each box but the last that is not empty
//!     musttail release(last box that is not empty)
//! ```
//!
//! So a chain, whatever fields and types its links go through, drops in constant stack,
//! front to back, each value's `__del__` before what it holds, as the recursive drop orders
//! them. A value with more than one box that is not empty, a node of a tree with two
//! children, calls `release` for all but the last, so a tree takes one frame per such node on
//! the way down, not one per link (roadmap 1.9.221 and 1.9.254). A `__del__` of a struct held
//! by value on the way, the `Inner` of `Outer.inner`, runs after its boxes are taken off, so
//! it sees `None` there.
//!
//! A structure that nests through a `list` or a `dict`, a tree, still recurses once per level
//! of nesting, which a tree's depth rarely makes deep.

use crate::Unsupported;
use crate::function::Function;
use std::fmt::Write as _;
use types::{Type, TypeKind};

/// A box taken off a value: the pointer it held, null for `None`, and the type it points to.
type Taken<'db> = (String, Type<'db>);

impl<'db> Function<'_, '_, 'db> {
    /// Drops the struct of type `ty`, which holds itself, at `address`, in place: calls the
    /// outlined `drop` function of `ty`, writing it, `fields` and `release` on first use.
    ///
    /// # Errors
    ///
    /// Fails when a field's drop needs what the backend does not build.
    pub(crate) fn drop_holding_itself(
        &mut self,
        address: &str,
        ty: Type<'db>,
    ) -> Result<(), Unsupported> {
        let drop = self.outlined("drop", ty, "ptr %value", &mut |function| {
            function.destroy("%value", ty)?;
            let taken = function.take_boxes("%value", ty)?;
            let fields = function.chain_fields(ty)?;
            function.line(&format!("call void {fields}(ptr %value)"));
            function.release_taken(&taken)
        })?;
        self.line(&format!("call void {drop}(ptr {address})"));
        Ok(())
    }

    /// The symbol of the outlined `fields` function of `ty`, which drops each field of a `ty`
    /// that owns memory, in order.
    fn chain_fields(&mut self, ty: Type<'db>) -> Result<String, Unsupported> {
        self.outlined("fields", ty, "ptr %value", &mut |function| {
            let container = function.types.value(ty)?;
            let mut position = 0;
            while let Ok(field) = function.field(ty, position) {
                if function.owns_memory(field) {
                    let at = function.emit(&format!(
                        "getelementptr inbounds {container}, ptr %value, i32 0, i32 {position}"
                    ));
                    function.drop_value(&at, field)?;
                }
                position += 1;
            }
            Ok(())
        })
    }

    /// The symbol of the outlined `release` function of `ty`, which drops the `ty` on the heap
    /// at its parameter as `drop` does, frees its memory, and releases what its boxes held, the
    /// last by a tail call, as the module explains.
    fn release(&mut self, ty: Type<'db>) -> Result<String, Unsupported> {
        self.outlined("release", ty, "ptr %value", &mut |function| {
            let layout = types::layout(function.types.db, ty, function.types.declared)
                .map_err(|_| function.types.unsupported(ty))?;
            function.destroy("%value", ty)?;
            let taken = function.take_boxes("%value", ty)?;
            let fields = function.chain_fields(ty)?;
            function.line(&format!("call void {fields}(ptr %value)"));
            function.deallocate("%value", &layout.size().to_string(), layout);
            function.release_taken(&taken)
        })
    }

    /// Releases what the boxes in `taken` held, in order: each box that is not empty and is
    /// followed by one that is not empty by a call, and the last that is not empty by a tail
    /// call, so a chain goes on in the same stack frame. Ends the block after a tail call with
    /// its `ret`, and goes on after the boxes when all are empty.
    fn release_taken(&mut self, taken: &[Taken<'db>]) -> Result<(), Unsupported> {
        let present: Vec<String> = taken
            .iter()
            .map(|(pointer, _)| self.emit(&format!("icmp ne ptr {pointer}, null")))
            .collect();
        for (index, (pointer, ty)) in taken.iter().enumerate() {
            let Some(later) = present[index + 1..]
                .iter()
                .cloned()
                .reduce(|left, right| self.emit(&format!("or i1 {left}, {right}")))
            else {
                break;
            };
            let both = self.emit(&format!("and i1 {}, {later}", present[index]));
            let [call, done] = [(); 2].map(|()| self.fresh_block());
            self.line(&format!("br i1 {both}, label %{call}, label %{done}"));
            self.line_label(&call);
            let release = self.release(*ty)?;
            self.line(&format!("call void {release}(ptr {pointer})"));
            self.line(&format!("br label %{done}"));
            self.line_label(&done);
        }
        for ((pointer, ty), present) in taken.iter().zip(&present).rev() {
            let [last, next] = [(); 2].map(|()| self.fresh_block());
            self.line(&format!("br i1 {present}, label %{last}, label %{next}"));
            self.line_label(&last);
            let release = self.release(*ty)?;
            self.line(&format!("musttail call void {release}(ptr {pointer})"));
            self.line("ret void");
            self.line_label(&next);
        }
        Ok(())
    }

    /// Takes every box off the value of `ty` at `address`, in field order: returns each one's
    /// pointer and type, and leaves null, `None`, in its place.
    fn take_boxes(&mut self, address: &str, ty: Type<'db>) -> Result<Vec<Taken<'db>>, Unsupported> {
        let container = self.types.value(ty)?;
        let mut taken = Vec::new();
        for (path, to) in self.boxes(ty) {
            let mut indices = String::new();
            for position in &path {
                let _ = write!(indices, ", i32 {position}");
            }
            let at = self.emit(&format!(
                "getelementptr inbounds {container}, ptr {address}, i32 0{indices}"
            ));
            let pointer = self.emit(&format!("load ptr, ptr {at}"));
            self.line(&format!("store ptr null, ptr {at}"));
            taken.push((pointer, to));
        }
        Ok(taken)
    }

    /// Every box in a value of `ty`, reached through its fields and tuple items without passing
    /// another box: each one's path of field positions and the type in it.
    fn boxes(&self, ty: Type<'db>) -> Vec<(Vec<u32>, Type<'db>)> {
        let mut found = Vec::new();
        self.boxes_within(ty, &mut Vec::new(), &mut found);
        found
    }

    /// The boxes of [`boxes`](Self::boxes) inside the value of `ty` at `path`, added to `found`.
    /// A struct holds no struct by value that holds it by value, so this ends.
    fn boxes_within(
        &self,
        ty: Type<'db>,
        path: &mut Vec<u32>,
        found: &mut Vec<(Vec<u32>, Type<'db>)>,
    ) {
        let mut position = 0;
        while let Ok(field) = self.field(ty, position) {
            path.push(position);
            match field.kind(self.types.db) {
                TypeKind::Optional(value) if self.types.boxed(field) => {
                    found.push((path.clone(), *value));
                }
                TypeKind::Tuple(_) | TypeKind::Struct(_) => self.boxes_within(field, path, found),
                _ => {}
            }
            path.pop();
            position += 1;
        }
    }
}
