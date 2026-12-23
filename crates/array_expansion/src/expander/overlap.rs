//! When a statement that reads other elements of the array it writes may still write in place
//! (roadmap 2.23).

use super::Expander;
use crate::leaves::ArrayLeaf;
use mir::{BinaryOperator, Constant, Local, Operand, Place, Projection, Rvalue, SliceIndex};

/// How the result of a statement whose destination is a view is written.
pub(super) enum Writing<'db> {
    /// Into the view.
    InPlace,
    /// Into a new array, which is then copied into the view.
    Staged,
    /// Into the view when this `bool` holds, and otherwise into a new array first.
    Tested(Operand<'db>),
}

impl<'db> Expander<'_, '_, 'db> {
    /// How to write the result of a statement that reads `leaves` into the view `destination`.
    ///
    /// A leaf of the same array allows writing in place when it is `destination` itself, whose
    /// elements are each read just before they are written, or shares no element with it. Which
    /// it is follows from the numbers the two views are made of, which only the run can tell:
    /// `a[i, :] = a[i, :] + a[k, :]` writes in place whatever `k` is, since row `k` is row `i` or
    /// another one, and `a[1:n] = a[0:n - 1]` does not, since each element read is the one
    /// written before. So this writes the comparisons, a few of integers for each such leaf.
    pub(super) fn writing(
        &mut self,
        leaves: &[ArrayLeaf<'db>],
        destination: &Place,
    ) -> Writing<'db> {
        let mut pairs: Vec<(&[SliceIndex], &[SliceIndex])> = Vec::new();
        for leaf in leaves {
            // A local that only lends an array is a second handle on any array.
            if self.body.lent.contains(&leaf.place.local) {
                return Writing::Staged;
            }
            if leaf.place == *destination || in_different_fields(&leaf.place, destination) {
                continue;
            }
            match (slices(&leaf.place), slices(destination)) {
                (Some((read_from, read)), Some((written_to, written)))
                    if read_from == written_to =>
                {
                    if !pairs.contains(&(read, written)) {
                        pairs.push((read, written));
                    }
                }
                _ => return Writing::Staged,
            }
        }
        let mut all = None;
        for (read, written) in pairs {
            let safe = match (self.same(read, written), self.apart(read, written)) {
                (Some(same), Some(apart)) => self.test(BinaryOperator::BitOr, same, apart),
                (Some(safe), None) | (None, Some(safe)) => safe,
                (None, None) => return Writing::Staged,
            };
            all = Some(self.both(all, safe));
        }
        all.map_or(Writing::InPlace, Writing::Tested)
    }

    /// Whether two views of one array are the same: every index, range and step is. `None` when
    /// their dimensions differ in kind, as those of a row and a column do.
    fn same(&mut self, read: &[SliceIndex], written: &[SliceIndex]) -> Option<Operand<'db>> {
        let alike = read.len() == written.len()
            && (read.iter().zip(written)).all(|(read, written)| {
                std::mem::discriminant(read) == std::mem::discriminant(written)
            });
        if !alike {
            return None;
        }
        let mut same = None;
        for (read, written) in read.iter().zip(written) {
            for (read, written) in read.locals().into_iter().zip(written.locals()) {
                let equal = self.test(BinaryOperator::Equal, copy(read), copy(written));
                same = Some(self.both(same, equal));
            }
        }
        same
    }

    /// Whether two views of one array share no element, since in some dimension of the array they
    /// take different indices, or ranges of which one ends before the other starts. `None` when
    /// no dimension could tell. Each index and each element of a range lies inside the array,
    /// which was checked before the statement, so equal elements have equal indices.
    fn apart(&mut self, read: &[SliceIndex], written: &[SliceIndex]) -> Option<Operand<'db>> {
        let dimensions = |slices: &[SliceIndex]| -> Vec<SliceIndex> {
            slices
                .iter()
                .filter(|slice| slice.of_base())
                .cloned()
                .collect()
        };
        let mut any = None;
        for pair in dimensions(read).into_iter().zip(dimensions(written)) {
            let apart = match pair {
                (SliceIndex::Index(read), SliceIndex::Index(written)) => {
                    self.test(BinaryOperator::NotEqual, copy(read), copy(written))
                }
                (
                    SliceIndex::Range {
                        start: first,
                        length: many,
                        step,
                    },
                    SliceIndex::Range {
                        start: second,
                        length: more,
                        step: by,
                    },
                ) => {
                    let ahead = self.ends_before((first, many, step), second);
                    let behind = self.ends_before((second, more, by), first);
                    let apart = self.test(BinaryOperator::BitOr, ahead, behind);
                    // A range that walks backwards starts at its last element.
                    let zero = self.zero();
                    let up = self.test(BinaryOperator::Greater, copy(step), zero.clone());
                    let too = self.test(BinaryOperator::Greater, copy(by), zero);
                    let both = self.both(Some(up), too);
                    self.both(Some(both), apart)
                }
                _ => continue,
            };
            any = Some(match any {
                Some(earlier) => self.test(BinaryOperator::BitOr, earlier, apart),
                None => apart,
            });
        }
        any
    }

    /// Whether the last element of the range `start`, `length`, `step`, whose step is above 0, lies
    /// before `other`. An empty range has none; the sum is then `start - step`, which cannot
    /// overflow either, and any answer is right.
    fn ends_before(
        &mut self,
        (start, length, step): (Local, Local, Local),
        other: Local,
    ) -> Operand<'db> {
        let one = Operand::Constant(Constant::integer(self.i64, 1));
        let mut number = |operator, left, right| {
            let result = self.local(self.i64);
            self.assign(Place::from(result), Rvalue::Binary(operator, left, right));
            copy(result)
        };
        let steps = number(BinaryOperator::Subtract, copy(length), one);
        let along = number(BinaryOperator::Multiply, steps, copy(step));
        let last = number(BinaryOperator::Add, copy(start), along);
        self.test(BinaryOperator::Less, last, copy(other))
    }

    /// `left operator right`, a new `bool`.
    fn test(
        &mut self,
        operator: BinaryOperator,
        left: Operand<'db>,
        right: Operand<'db>,
    ) -> Operand<'db> {
        copy(self.compare(operator, left, right))
    }

    /// Whether `earlier`, when there is one, and `holds` both hold.
    fn both(&mut self, earlier: Option<Operand<'db>>, holds: Operand<'db>) -> Operand<'db> {
        match earlier {
            Some(earlier) => self.test(BinaryOperator::BitAnd, earlier, holds),
            None => holds,
        }
    }

    /// The `i64` 0.
    fn zero(&self) -> Operand<'db> {
        Operand::Constant(Constant::integer(self.i64, 0))
    }
}

/// `copy local`.
fn copy<'db>(local: Local) -> Operand<'db> {
    Operand::Copy(Place::from(local))
}

/// Whether two places lie in different variables, or in different fields of one.
fn in_different_fields(first: &Place, second: &Place) -> bool {
    first.local != second.local
        || (first.projections.iter().zip(&second.projections))
            .find(|(first, second)| first != second)
            .is_some_and(|pair| matches!(pair, (Projection::Field(_), Projection::Field(_))))
}

/// The steps from the variable to the array that `place` is a slice of, and the slice's dimensions.
fn slices(place: &Place) -> Option<(&[Projection], &[SliceIndex])> {
    match place.projections.split_last()? {
        (Projection::Slice(dimensions), array) => Some((array, dimensions)),
        _ => None,
    }
}
