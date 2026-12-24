//! What an index is made of: a sum of products of the loop's counter, values the loop does not
//! change, and constants, such as `start + k * stride + 1` (roadmap 2.15 and 2.17).

use mir::{BinaryOperator, Local};

/// The largest constant part of an index, and the largest constant factor in it, at any step of
/// computing it. Bounding them keeps every step far from `i64`'s limits once the checks before
/// the loop pass, since an array's length is far below them.
const LARGEST_CONSTANT: i128 = 1 << 32;

/// The most terms an index may have. Together with [`LARGEST_TERM`] it keeps their sum, and every
/// part of it, inside `i64`.
const MOST_TERMS: usize = 4;

/// The largest size of one term for the copy without checks to run. Four of them and the longest
/// dimension add up to less than `i64::MAX`, so neither the sums made before the loop nor the
/// steps to the index inside it overflow.
const LARGEST_TERM: i128 = 1 << 59;

/// The largest value that the counter, or a value multiplied by another unchanging one, may take
/// in a product: 17 billion for the counter, which may run over a long array.
const LARGEST_COUNTER: i128 = 1 << 34;

/// The largest value the counter may be multiplied by. Times [`LARGEST_COUNTER`] it is
/// [`LARGEST_TERM`].
const LARGEST_STEP: i128 = LARGEST_TERM / LARGEST_COUNTER;

/// The largest size of each of two unchanging values multiplied together. Its square is at most
/// [`LARGEST_TERM`].
const LARGEST_FACTOR: i128 = 1 << 29;

/// A value an index is computed from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Factor {
    /// The loop's counter, which runs from its value on entry to the stop, less 1.
    Counter,
    /// A local the loop does not write, which holds on every pass its value on entry.
    Invariant(Local),
    /// The counter of a loop inside the loop, which runs from the same start to the same stop on
    /// every pass.
    Inner(Local),
}

/// One factor, or two multiplied together, times a constant that is not 0. At most one factor is
/// a counter, so a term rises or falls by the same step on every pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Term {
    /// The constant.
    pub(crate) constant: i128,
    /// The first factor: a counter when either is.
    pub(crate) factor: Factor,
    /// The local the factor is multiplied by, when there is one, which the loop does not write.
    pub(crate) times: Option<Local>,
}

impl Term {
    /// Whether the term is its first factor alone, neither multiplied nor taken away.
    pub(crate) fn is_plain(self) -> bool {
        self.constant == 1 && self.times.is_none()
    }

    /// Whether the term holds the counter.
    pub(crate) fn counts(self) -> bool {
        self.factor == Factor::Counter
    }

    /// Whether the term holds the counter of an inner loop.
    pub(crate) fn is_inner(self) -> bool {
        matches!(self.factor, Factor::Inner(_))
    }

    /// The largest sizes the first factor and the local it is multiplied by may have, for the
    /// term, and each step of computing it, to be at most [`LARGEST_TERM`] in size.
    pub(crate) fn limits(self) -> (i128, i128) {
        let (first, second) = match (self.factor, self.times) {
            (_, None) => (LARGEST_TERM, 0),
            (Factor::Counter | Factor::Inner(_), Some(_)) => (LARGEST_COUNTER, LARGEST_STEP),
            (Factor::Invariant(_), Some(_)) => (LARGEST_FACTOR, LARGEST_FACTOR),
        };
        (first / self.constant.abs(), second)
    }

    /// The product of two terms, unless it has more than two factors or two counters.
    fn times(self, other: Self) -> Option<Self> {
        let (factor, times) = match (self, other) {
            (Self { times: Some(_), .. }, _) | (_, Self { times: Some(_), .. }) => return None,
            (first, second) => match (first.factor, second.factor) {
                (factor, Factor::Invariant(times)) | (Factor::Invariant(times), factor) => {
                    (factor, times)
                }
                _ => return None,
            },
        };
        Some(Self {
            constant: self.constant * other.constant,
            factor,
            times: Some(times),
        })
    }
}

/// An index: a sum of terms plus a constant.
///
/// Terms are never merged, so `i - i` keeps two: every value the index is computed from is still
/// in it, and is checked against its limit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Affine {
    /// The terms, at most [`MOST_TERMS`].
    pub(crate) terms: Vec<Term>,
    /// The constant added to them.
    pub(crate) offset: i128,
}

impl Affine {
    /// `factor` itself.
    pub(crate) fn factor(factor: Factor) -> Self {
        Self {
            terms: vec![Term {
                constant: 1,
                factor,
                times: None,
            }],
            offset: 0,
        }
    }

    /// The constant `offset`, unless it is too large.
    pub(crate) fn constant(offset: i128) -> Option<Self> {
        Self {
            terms: Vec::new(),
            offset,
        }
        .within_limits()
    }

    /// `left operator right`, when it is a sum of few enough terms.
    pub(crate) fn combine(operator: BinaryOperator, left: Self, right: Self) -> Option<Self> {
        match operator {
            BinaryOperator::Add => Some(left.plus(right)),
            BinaryOperator::Subtract => Some(left.plus(right.scaled(-1))),
            BinaryOperator::Multiply => left.product(&right),
            _ => None,
        }?
        .within_limits()
    }

    /// The index plus `other`.
    fn plus(mut self, other: Self) -> Self {
        self.terms.extend(other.terms);
        self.offset += other.offset;
        self
    }

    /// The index times a constant.
    fn scaled(mut self, constant: i128) -> Self {
        for term in &mut self.terms {
            term.constant *= constant;
        }
        self.offset *= constant;
        self
    }

    /// The index times `other`. A constant 0 is refused: it would drop the values it multiplies,
    /// and with them the check that computing them does not overflow.
    fn product(&self, other: &Self) -> Option<Self> {
        if (self.terms.is_empty() && self.offset == 0)
            || (other.terms.is_empty() && other.offset == 0)
        {
            return None;
        }
        let mut terms = Vec::new();
        for &term in &self.terms {
            for &by in &other.terms {
                terms.push(term.times(by)?);
            }
        }
        let offset = self.offset * other.offset;
        for (side, constant) in [(self, other.offset), (other, self.offset)] {
            if constant != 0 {
                terms.extend(side.clone().scaled(constant).terms);
            }
        }
        Some(Self { terms, offset })
    }

    /// The index, unless it has too many terms or too large a constant.
    fn within_limits(self) -> Option<Self> {
        let small = |constant: i128| constant.abs() <= LARGEST_CONSTANT;
        (self.terms.len() <= MOST_TERMS
            && small(self.offset)
            && self.terms.iter().all(|term| small(term.constant)))
        .then_some(self)
    }
}
