//! The order a built-in's arguments are checked in: the order the call computes them, the
//! source's, left to right (the reference's "Errors": "a call computes its arguments left to
//! right").
//!
//! The checker follows a move and an error through a call in the order it checks the call's
//! parts. A built-in checked in the order of its parameters, `header=` before `overwrite=`,
//! took `fits.writeto(p, a, overwrite=take(s), header=fail())` to raise before `s` moved,
//! while the program moved it first, and a handler freed `s` again (roadmap 1.9.1143). Lowering
//! computes a built-in's arguments in source order (the lowering crate's `evaluation_order`
//! module), and a built-in that checks its arguments by parameter checks them in the order
//! [`Body::source_order`] gives. One that must read a later argument first, to choose its
//! signature, checks the ones before it ahead with [`Body::check_early`].

use super::Body;
use syntax::NodeId;
use types::{Type, TypeKind};

impl<'db> Body<'db> {
    /// The type of `node`. `expected` is the type the context needs, which gives a number
    /// literal its type (decision 0014): in `x: f32 = 0.5`, the `0.5` is an `f32`. The type is
    /// recorded for the stages after the checker (`types::TypedBody`). An argument checked
    /// early, with [`check_early`](Self::check_early), is not checked again: its type is the
    /// one found then.
    ///
    /// An expression may be checked more than once: a loop's body again as a later pass, a
    /// call's arguments once for each way to read it. Each check starts without the unit step
    /// of the one before. [`converts`](Self::converts) multiplies the step it finds, as for
    /// `a.to(u.km)` where metres are named, so a step left there converted the value twice, and
    /// `x: Quantity[u.deg] = 60.0 * u.arcmin` in a loop over text was 1/60 (roadmap 1.9.2095).
    pub(super) fn expression(&mut self, node: NodeId, expected: Option<Type<'db>>) -> Type<'db> {
        if let Some(&ty) = self.checked_early.get(&node) {
            return ty;
        }
        self.typed.units.remove(&types::Key(node));
        let ty = self.untracked_expression(node, expected);
        self.typed.expressions.insert(types::Key(node), ty);
        let text = expected.is_some_and(|needed| matches!(needed.kind(self.db), TypeKind::Str));
        if self.iterables.contains(&node) && !text {
            return self.taken_as_list(node, ty);
        }
        ty
    }

    /// The positions in `given`, the arguments of a call by parameter, each `None` when left
    /// out, in the order the call computes them: by where each is written. A left-out argument
    /// computes nothing, and comes last.
    pub(super) fn source_order(&self, given: &[Option<NodeId>]) -> Vec<usize> {
        let mut order: Vec<usize> = (0..given.len()).collect();
        order.sort_by_key(|&position| {
            given[position].map_or(u64::MAX, |node| u64::from(self.tree.span(node).start()))
        });
        order
    }

    /// Checks the argument `node` now, expecting `expected`, ahead of the call that takes it,
    /// which reads the type found when it checks `node` itself: a built-in that must check a
    /// later argument first to know its own signature, as `Array.savetxt` reads the array's
    /// rank, checks the ones before it this way first. [`forget_early`](Self::forget_early)
    /// ends it once the call is checked.
    pub(super) fn check_early(&mut self, node: NodeId, expected: Option<Type<'db>>) -> Type<'db> {
        let ty = self.expression(node, expected);
        self.checked_early.insert(node, ty);
        ty
    }

    /// Ends [`check_early`](Self::check_early) for `nodes`.
    pub(super) fn forget_early(&mut self, nodes: &[NodeId]) {
        for node in nodes {
            self.checked_early.remove(node);
        }
    }
}
