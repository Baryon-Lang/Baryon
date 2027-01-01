//! Values unpacked into names, `y, x = value`: the type of each name, and which values are only
//! read, a list or a rank-1 array whose elements are copies. Any other value moves into the
//! names, as a tuple does.

use super::Body;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Parameter, Type, TypeKind};

impl<'db> Body<'db> {
    /// Whether `y, x = value`, with the targets `targets`, only reads `value`, a list or an
    /// array of type `ty` whose elements are copies, so a borrowed one, or a slice, may be
    /// unpacked and it stays usable. A list whose elements own memory gives them to the names,
    /// and moves.
    pub(super) fn unpacks_copies(&self, targets: &[NodeId], ty: Type<'db>) -> bool {
        matches!(
            targets,
            [target] if matches!(self.tree.kind(*target), SyntaxKind::Tuple | SyntaxKind::List)
        ) && match ty.kind(self.db) {
            TypeKind::List(element) => !self.moves(*element),
            // One of a higher rank gives each name a copy of its row.
            TypeKind::Array { .. } => true,
            _ => false,
        }
    }

    /// Binds each of the names of `target`, a tuple or a list of them, to its part of a value of
    /// type `ty`. `alone` says that `target` is all an assignment assigns to, not a loop's target
    /// or names inside others.
    pub(super) fn bind_apart(&mut self, target: NodeId, ty: Type<'db>, alone: bool) {
        let targets: Vec<NodeId> = self.tree.children_with(target, Role::Item).collect();
        if self.has_star(&targets) {
            return self.bind_starred(target, &targets, ty, alone);
        }
        let items = match ty.kind(self.db) {
            TypeKind::Tuple(items) if items.len() == targets.len() => items.clone(),
            TypeKind::Fixed { element, shape }
                if shape.rank() == 1 && usize::try_from(shape.elements()) == Ok(targets.len()) =>
            {
                vec![*element; targets.len()]
            }
            // The number of elements is checked at run time.
            TypeKind::List(element) => vec![*element; targets.len()],
            TypeKind::Array { .. } if let Some(part) = self.unpacked_array(ty, alone) => {
                vec![part; targets.len()]
            }
            TypeKind::Unknown => vec![ty; targets.len()],
            // A number type parameter's value holds no parts (roadmap 1.9.430).
            _ if super::relations::is_open(self.db, ty) && !self.scalar_parameter(ty) => {
                vec![self.lowerer.unknown(); targets.len()]
            }
            _ => {
                let message = format!(
                    "a value of type `{}` cannot be unpacked into {} names",
                    self.show(ty),
                    targets.len()
                );
                let hint = self.unpacking_hint(ty);
                self.lowerer.error(
                    target,
                    &message,
                    "does not match the value",
                    hint.as_deref(),
                );
                vec![self.lowerer.unknown(); targets.len()]
            }
        };
        for (target, item) in targets.into_iter().zip(items) {
            self.bind(target, item, None);
        }
    }

    /// The type of each part of an `Array` that unpacks into names: the numbers and other copies
    /// of one of rank 1, `x, y = centroid`, and the rows of one of a higher rank, each copied for
    /// its name (roadmap 1.14.49). Only an assignment of the array `alone` gives rows, since a
    /// loop would borrow them. An array of text or one with missing values does not unpack.
    pub(super) fn unpacked_array(&self, ty: Type<'db>, alone: bool) -> Option<Type<'db>> {
        match *ty.kind(self.db) {
            TypeKind::Array { element, rank: 1 } if !self.moves(element) => Some(element),
            TypeKind::Array { element, rank } if alone && rank > 1 => {
                let rank = rank - 1;
                Some(Type::new(self.db, TypeKind::Array { element, rank }))
            }
            _ => None,
        }
    }

    /// What to write in place of unpacking a value of type `ty`, when there is more to say than
    /// that it does not unpack.
    pub(super) fn unpacking_hint(&self, ty: Type<'db>) -> Option<String> {
        let note = match ty.kind(self.db) {
            // Only an assignment of the array alone gives each name a row.
            TypeKind::Array { rank, .. } if *rank > 1 => {
                "an array unpacks into its rows on a line of its own: `first, second = grid`"
            }
            _ if self.show(ty) == "Figure" => {
                "a figure owns its axes: for one set write `ax = plt.axes()`, and for a grid \
                 `fig = plt.subplots(2, 2)`, then `fig.axes[0].plot(x, y)`; \
                 `plt.subplots(1, 1, figsize=(8.0, 6.0))` sets a size"
            }
            _ => return self.fields_to_read(ty),
        };
        Some(note.to_owned())
    }

    /// What to write in place of a call of `callee` that lacks an argument, when its name is one
    /// Python programmers call without: matplotlib's `top = ax.twiny()`, whose `Axes` is attached
    /// once drawn (decision 0046).
    pub(super) fn missing_hint(
        &self,
        callee: &str,
        parameters: &[Parameter<'db>],
    ) -> Option<&'static str> {
        let attached = parameters.last()?.ty;
        match callee {
            "twiny" if self.show(attached) == "Axes" => Some(
                "draw the second axes, then attach them: `top = plt.axes()`, `top.plot(x, y)`, \
                 then `ax.twiny(top)`",
            ),
            "twinx" if self.show(attached) == "Axes" => Some(
                "draw the second axes, then attach them: `right = plt.axes()`, \
                 `right.plot(x, y)`, then `ax.twinx(right)`",
            ),
            _ => None,
        }
    }
}
