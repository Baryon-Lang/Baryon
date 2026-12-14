//! `InOut` arguments that need work around their call (language reference, "Values and
//! references", "Slices", and "Data frames"): a view, `a[1:n]`, is passed as a copy of its
//! elements that is written back after the call, and a frame's column, `df.y`, is passed itself
//! and checked after the call to have kept the frame's number of rows.
//!
//! A callee may assign its `InOut` parameter a new array. A view cannot take one without
//! freeing memory it does not own, so the copy stands in for it and writing it back checks its
//! shape. A column can take one, but every other column and the frame's row count assume one
//! length, so a column given another length would let `df[i]` and `df.itertuples()` read past
//! it (roadmap 1.9.1004, Neon's issue #1375); the check after the call panics as assigning such
//! a column does.

use crate::builder::Builder;
use mir::{Argument, Elementwise, Local, Operand, Place, Rvalue, StatementKind};
use syntax::NodeId;
use types::Type;

/// What [`Builder::copy_views`] did to a call's `InOut` arguments, for
/// [`Builder::copy_back`] to finish after the call.
pub(crate) struct Changed<'db> {
    /// Each view passed and the copy passed in its place.
    views: Vec<(Place, Local)>,
    /// Each frame column passed, with the type it is stored as and its number of rows before
    /// the call.
    columns: Vec<(Place, Type<'db>, Operand<'db>)>,
}

impl Changed<'_> {
    /// Whether the call needs no work after it.
    pub(crate) fn is_empty(&self) -> bool {
        self.views.is_empty() && self.columns.is_empty()
    }
}

impl<'db> Builder<'db> {
    /// The argument for passing `place` as an `InOut` parameter of type `ty`: the place itself,
    /// or for a view a new array holding a copy of its elements, which
    /// [`copy_back`](Self::copy_back) writes back after the call. The view, when there is one,
    /// comes back with the argument.
    fn in_out(
        &mut self,
        place: Place,
        ty: Type<'db>,
        node: NodeId,
    ) -> (Argument<'db>, Option<(Place, Local)>) {
        if !place.is_view() {
            return (Argument::InOut(place), None);
        }
        let copy = self.copy_view(place.clone(), ty, node);
        (Argument::InOut(Place::from(copy)), Some((place, copy)))
    }

    /// Replaces each `InOut` argument of `arguments` that `changed` lists, by position with
    /// its parameter's type and its expression, with what [`in_out`](Self::in_out) passes,
    /// and records the views copied and the frame columns passed, with their number of rows.
    /// The copies are made only once every argument is computed, so an argument after a view
    /// that raises leaves no copy behind (roadmap 1.9.142).
    pub(crate) fn copy_views(
        &mut self,
        arguments: &mut [Argument<'db>],
        changed: Vec<(usize, Type<'db>, NodeId)>,
    ) -> Changed<'db> {
        let mut done = Changed {
            views: Vec::new(),
            columns: Vec::new(),
        };
        for (position, ty, node) in changed {
            if let Some(Argument::InOut(place)) = arguments.get(position).cloned() {
                if self.is_column(node) {
                    let stored = self.ty(node);
                    let rows = self.column_length(place.clone(), Some(stored), node);
                    done.columns.push((place.clone(), stored, rows));
                }
                let (passed, view) = self.in_out(place, ty, node);
                arguments[position] = passed;
                done.views.extend(view);
            }
        }
        done
    }

    /// Writes each copy an `InOut` view argument was passed as back into its view, and drops
    /// the copy. Writing back checks the copy still has the view's shape. Then checks that each
    /// frame column passed still has the number of rows it had before the call.
    pub(crate) fn copy_back(&mut self, changed: &Changed<'db>, node: NodeId) {
        for (view, copy) in &changed.views {
            let leaf = Elementwise::Leaf(Operand::Copy(Place::from(*copy)));
            self.assign(view.clone(), Rvalue::Elementwise(Box::new(leaf)), node);
            self.push(StatementKind::Drop(Place::from(*copy)), node);
        }
        for (column, stored, rows) in &changed.columns {
            let found = self.column_length(column.clone(), Some(*stored), node);
            self.same_length(0, rows.clone(), found, node);
        }
    }
}
