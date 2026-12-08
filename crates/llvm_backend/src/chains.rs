//! The drop of a struct that holds itself (decision 0076), written so a long chain of links does
//! not use one stack frame per link.
//!
//! A struct that holds itself is dropped by two [outlined](Function::outlined) functions: `drop`
//! runs its `__del__`, if it has one, and calls `fields`, which drops each field that owns
//! memory, in order. A field that holds the struct itself through a boxed `T | None`, the `next`
//! of a linked list, is not dropped by calling `drop` again, which would recurse once per link
//! and overflow the stack on a list of a few hundred thousand links. `fields` walks the chain in
//! a loop instead:
//!
//! ```text
//! link = value.next; value.next = null
//! while link is not null:
//!     link.__del__()                  # sees its own `next`, as Python's would
//!     after = link.next; link.next = null
//!     fields(link)                    # its `next` is null now, so this does not recurse
//!     free(link)
//!     link = after
//! ```
//!
//! The links are dropped front to back, each one's `__del__` before its fields, as the recursive
//! drop orders them. A structure that nests through a `list` or a `dict`, a tree, still recurses
//! once per level of nesting, which a tree's depth rarely makes deep.

use crate::Unsupported;
use crate::function::Function;
use types::{Type, TypeKind};

impl<'db> Function<'_, '_, 'db> {
    /// Drops the struct of type `ty`, which holds itself, at `address`: calls the outlined
    /// `drop` function of `ty`, writing it and `fields` on first use.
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
            let fields = function.chain_fields(ty)?;
            function.line(&format!("call void {fields}(ptr %value)"));
            Ok(())
        })?;
        self.line(&format!("call void {drop}(ptr {address})"));
        Ok(())
    }

    /// The symbol of the outlined `fields` function of `ty`, which drops each field of a `ty`
    /// that owns memory, in order, walking a chain of links in a loop.
    fn chain_fields(&mut self, ty: Type<'db>) -> Result<String, Unsupported> {
        self.outlined("fields", ty, "ptr %value", &mut |function| {
            let container = function.types.value(ty)?;
            let mut position = 0;
            while let Ok(field) = function.field(ty, position) {
                if function.owns_memory(field) {
                    let at = function.emit(&format!(
                        "getelementptr inbounds {container}, ptr %value, i32 0, i32 {position}"
                    ));
                    if function.is_link(field, ty) {
                        function.walk_chain(&at, ty, position)?;
                    } else {
                        function.drop_value(&at, field)?;
                    }
                }
                position += 1;
            }
            Ok(())
        })
    }

    /// Whether `field` is a boxed `ty | None`, a link to another `ty`.
    fn is_link(&self, field: Type<'db>, ty: Type<'db>) -> bool {
        matches!(field.kind(self.types.db), TypeKind::Optional(value) if *value == ty)
            && self.types.boxed(field)
    }

    /// Drops the chain of `ty`s whose first link is at `at`, field `position` of each: one loop
    /// iteration per link, as the module explains.
    fn walk_chain(&mut self, at: &str, ty: Type<'db>, position: u32) -> Result<(), Unsupported> {
        let layout = types::layout(self.types.db, ty, self.types.declared)
            .map_err(|_| self.types.unsupported(ty))?;
        let container = self.types.value(ty)?;
        let first = self.emit(&format!("load ptr, ptr {at}"));
        self.line(&format!("store ptr null, ptr {at}"));
        let [enter, test, body, done] = [(); 4].map(|()| self.fresh_block());
        let (link, after) = (self.fresh(), self.fresh());
        self.line(&format!("br label %{enter}"));
        self.line_label(&enter);
        self.line(&format!("br label %{test}"));
        self.line_label(&test);
        // The loop's back edge comes from the end of `body`, which `destroy` may split into
        // several blocks, so the edge names the block that ends it, `step`.
        let step = self.fresh_block();
        self.line(&format!(
            "{link} = phi ptr [ {first}, %{enter} ], [ {after}, %{step} ]"
        ));
        let more = self.emit(&format!("icmp ne ptr {link}, null"));
        self.line(&format!("br i1 {more}, label %{body}, label %{done}"));
        self.line_label(&body);
        self.destroy(&link, ty)?;
        let next = self.emit(&format!(
            "getelementptr inbounds {container}, ptr {link}, i32 0, i32 {position}"
        ));
        self.line(&format!("{after} = load ptr, ptr {next}"));
        self.line(&format!("store ptr null, ptr {next}"));
        let fields = self.chain_fields(ty)?;
        self.line(&format!("call void {fields}(ptr {link})"));
        self.deallocate(&link, &layout.size().to_string(), layout);
        self.line(&format!("br label %{step}"));
        self.line_label(&step);
        self.line(&format!("br label %{test}"));
        self.line_label(&done);
        Ok(())
    }
}
