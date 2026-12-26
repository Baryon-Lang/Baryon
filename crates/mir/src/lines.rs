//! What a [`Builtin::ReduceLines`](crate::Builtin::ReduceLines) makes of each line of elements
//! along an axis.

/// The number that stands for a line of floats in the result of a
/// [`Builtin::ReduceLines`](crate::Builtin::ReduceLines).
///
/// Each has the bits of the loops lowering writes for a small array, which add in `NumPy`'s order
/// (roadmap 3.9): a line along the axis whose elements lie closest together in memory in the
/// pairwise tree of [`Builtin::Sum`](crate::Builtin::Sum), and any other line one element at a time
/// from the first, starting at `0.0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, salsa::SalsaValue)]
pub enum LineReduction {
    /// The sum of the elements, as `a.sum(axis=k)`.
    Sum,
    /// The smallest element, as `a.min(axis=k)`: the first of several equal ones, or the last NaN
    /// if there is any.
    Min,
    /// The largest element, as `a.max(axis=k)`, chosen as [`Min`](Self::Min) chooses.
    Max,
    /// The sum of the squared distances of the elements from their mean, which `a.var(axis=k)`
    /// divides: the mean is the line's sum divided by its length, and the squares are added in the
    /// order of the sum.
    Squares,
}

impl LineReduction {
    /// What it does along the axis, for a message or a printed body.
    ///
    /// ```
    /// assert_eq!(mir::LineReduction::Max.name(), "max along an axis");
    /// ```
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Sum => "sum along an axis",
            Self::Min => "min along an axis",
            Self::Max => "max along an axis",
            Self::Squares => "squares along an axis",
        }
    }
}
