//! The copy of a struct that holds itself (decision 0076), a linked list or a tree, written so a
//! long chain of links does not use one stack frame per link, as its drop is (the `chains`
//! module).
//!
//! Each type has one [outlined](Function::outlined) function, `copy`, that takes the bytes of a
//! value already copied to where the copy goes and copies everything they still share with the
//! original, in one loop with a worklist on the heap:
//!
//! ```text
//! copy(value):
//!     loop:
//!         for each part of value that owns memory:
//!             a box, `T | None` with a `T`: allocate one, copy the bytes of the `T` into it,
//!                                           and push it, to be worked on later
//!             anything else: copy it here
//!         value = pop one, else stop
//! ```
//!
//! So a chain of links has one box waiting at a time, and a tree as many as it has branches
//! left to visit. A link whose struct defines its own `copy` calls that method instead. A
//! structure that nests through a `list` or a `dict` still recurses once per level of nesting,
//! as its drop does.

use crate::Unsupported;
use crate::chain_worklist::Worklist;
use crate::function::Function;
use std::fmt::Write as _;
use types::{Type, TypeKind};

/// What the loop that copies a struct that holds itself knows while it is written.
pub(super) struct Links<'db> {
    /// The value in hand, and the boxes that wait.
    list: Worklist,
    /// The types the links of the first value reach, that type first. A value's state on the
    /// worklist is the position of its type here.
    kinds: Vec<Type<'db>>,
}

impl<'db> Function<'_, '_, 'db> {
    /// Copies what the struct of type `ty` at `address`, which holds itself, still shares with
    /// the value its bytes were copied from: calls the outlined `copy` function of `ty`,
    /// writing it on first use.
    pub(super) fn copy_holding_itself(
        &mut self,
        address: &str,
        ty: Type<'db>,
    ) -> Result<(), Unsupported> {
        let copy = self.outlined("copy", ty, "ptr %value", &mut |function| {
            let links = Links {
                list: function.worklist(),
                kinds: function.reached(ty),
            };
            function.line(&format!("store ptr %value, ptr {}", links.list.link));
            function.line(&format!("store i64 0, ptr {}", links.list.state));
            function.copy_links(&links)
        })?;
        self.line(&format!("call void {copy}(ptr {address})"));
        Ok(())
    }

    /// The loop over the value in hand and the boxes that wait: goes to the block of the
    /// value's type, which copies its fields, then takes the next box.
    fn copy_links(&mut self, links: &Links<'db>) -> Result<(), Unsupported> {
        let [top, next, done] = [(); 3].map(|()| self.fresh_block());
        self.line(&format!("br label %{top}"));
        self.line_label(&top);
        let value = self.emit(&format!("load ptr, ptr {}", links.list.link));
        let state = self.emit(&format!("load i64, ptr {}", links.list.state));
        let blocks: Vec<String> = links.kinds.iter().map(|_| self.fresh_block()).collect();
        let mut cases = String::new();
        for (state, block) in blocks.iter().enumerate().skip(1) {
            let _ = write!(cases, " i64 {state}, label %{block}");
        }
        self.line(&format!(
            "switch i64 {state}, label %{} [{cases} ]",
            blocks[0]
        ));
        for (&kind, block) in links.kinds.iter().zip(&blocks) {
            self.line_label(block);
            self.own_fields(&value, kind, Some(links))?;
            self.line(&format!("br label %{next}"));
        }
        self.line_label(&next);
        self.take_next(&links.list, &top, &done);
        self.line_label(&done);
        self.free_worklist(&links.list);
        Ok(())
    }

    /// Replaces the box of the boxed `T | None` at `address`, whose `T` is `ty`, with a new one
    /// that holds a copy of its value, when it holds one. Inside the loop `links` the new box
    /// waits on the worklist with the parts it still shares.
    pub(super) fn copy_box(
        &mut self,
        address: &str,
        ty: Type<'db>,
        links: Option<&Links<'db>>,
    ) -> Result<(), Unsupported> {
        let layout = types::layout(self.types.db, ty, self.types.declared)
            .map_err(|_| self.types.unsupported(ty))?;
        let shared = self.emit(&format!("load ptr, ptr {address}"));
        let present = self.emit(&format!("icmp ne ptr {shared}, null"));
        let [copy, done] = [(); 2].map(|()| self.fresh_block());
        self.line(&format!("br i1 {present}, label %{copy}, label %{done}"));
        self.line_label(&copy);
        let own = self.allocate_elements("1", layout);
        self.copy_bytes(&shared, &own, ty)?;
        self.line(&format!("store ptr {own}, ptr {address}"));
        let waits = links.and_then(|links| {
            let state = links.kinds.iter().position(|&kind| kind == ty)?;
            Some((links, state))
        });
        match (waits, ty.kind(self.types.db)) {
            (Some((links, state)), TypeKind::Struct(nominal))
                if (self.types.copier)(nominal).is_none() && !self.has_destructor(ty) =>
            {
                self.push_box(&links.list, &own, &state.to_string());
            }
            _ => self.own_parts(&own, ty, None)?,
        }
        self.line(&format!("br label %{done}"));
        self.line_label(&done);
        Ok(())
    }
}
