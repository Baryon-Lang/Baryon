//! Functions written once per type beside the function that needs them (decision 0076).
//!
//! Dropping or printing a value is written inline, one type inside another, down to the numbers
//! and `str`s. A struct that holds itself, a tree node with a `list[Node]`, would make that
//! text endless: the node's drop drops the list, whose elements are nodes. Such a struct's drop
//! and print are instead each written once, as an `internal` function that calls itself for the
//! nodes inside, and every place that drops or prints one calls it.
//!
//! Each function written gets its own copy, named after it, `@"main.drop.0"`: the module is
//! assembled from functions written apart, so the copy cannot be shared without a pass over the
//! whole module. An outlined function has no debug location of its own; a debugger shows its
//! frames under the function's name.

use crate::Unsupported;
use crate::debug::FRAME;
use crate::function::Function;
use crate::literal::global;
use types::Type;

/// What a function's state holds while an outlined function is written in its place: the text
/// and the debug locations of the function being written.
struct Saved<'db> {
    /// The instructions written so far.
    code: String,
    /// Its failure blocks.
    failures: String,
    /// Its extra stack slots.
    slots: String,
    /// The slots that values are copied to before a call drops them.
    drop_copies: Vec<(Type<'db>, String)>,
    /// Its debug subprogram.
    scope: Option<String>,
    /// Its fixed debug location.
    fixed_location: Option<String>,
}

impl<'db> Function<'_, '_, 'db> {
    /// The symbol of the internal function that does `what` to a value of type `ty`, taking
    /// `parameter`, such as `ptr %value`, and returning nothing. The first call for a `what` and
    /// `ty` writes it, with `write` filling in its body; `write` may ask for the same function
    /// again, which then calls itself.
    ///
    /// # Errors
    ///
    /// Fails when `write` does: when the body needs what the backend does not build.
    pub(crate) fn outlined(
        &mut self,
        what: &str,
        ty: Type<'db>,
        parameter: &str,
        write: &mut dyn FnMut(&mut Self) -> Result<(), Unsupported>,
    ) -> Result<String, Unsupported> {
        if let Some((_, _, symbol)) = self
            .outlined
            .iter()
            .find(|(done, of, _)| done == what && *of == ty)
        {
            return Ok(symbol.clone());
        }
        let symbol = global(&format!("{}.{what}.{}", self.name, self.outlined.len()));
        self.outlined.push((what.to_owned(), ty, symbol.clone()));
        let saved = Saved {
            code: std::mem::take(&mut self.code),
            failures: std::mem::take(&mut self.failures),
            slots: std::mem::take(&mut self.slots),
            drop_copies: std::mem::take(&mut self.drop_copies),
            scope: self.scope.take(),
            fixed_location: self.fixed_location.take(),
        };
        let (location, ssa) = (self.location.take(), std::mem::take(&mut self.ssa));
        let written = write(self);
        let text = format!(
            "define internal void {symbol}({parameter}) {FRAME} {{\nstart:\n{}{}  ret void\n{}}}\n",
            self.slots, self.code, self.failures
        );
        self.code = saved.code;
        self.failures = saved.failures;
        self.slots = saved.slots;
        self.drop_copies = saved.drop_copies;
        self.scope = saved.scope;
        self.fixed_location = saved.fixed_location;
        self.location = location;
        self.ssa = ssa;
        written?;
        self.helpers.push(text);
        Ok(symbol)
    }
}
