//! Reading an array through its lengths and strides, a run of its elements at a time.
//!
//! A new `Array` keeps its elements side by side, in row-major order (decision 0008). A view of
//! one, a slice or a transpose, may skip elements or walk backwards. The functions that reduce an
//! array read the first kind where it lies ([`View::whole`]) and copy a short run of the second at
//! a time ([`View::read`]), into memory of their own that stays in the first cache.

/// The elements of an array in row-major order.
pub(crate) struct View<'a, T> {
    /// The address of the first element.
    data: *const T,
    /// The length of each dimension.
    lengths: &'a [i64],
    /// How many elements apart neighbours along each dimension are.
    strides: &'a [i64],
    /// How many elements there are.
    count: usize,
    /// Whether they lie side by side: whether each stride is the product of the lengths after it.
    together: bool,
}

#[allow(unsafe_code, reason = "a raw pointer is `!Sync` by default")]
// SAFETY: a view only reads the elements, which nothing writes while it lives ([`View::new`]).
unsafe impl<T: Sync> Sync for View<'_, T> {}

impl<'a, T: Copy> View<'a, T> {
    /// The array at `data` with these `lengths` and as many `strides`, in elements.
    ///
    /// # Safety
    ///
    /// Every element the lengths and strides reach from `data` is initialized, and nothing writes
    /// it while the view lives.
    #[allow(unsafe_code, reason = "reads an array compiled code points to")]
    pub(crate) unsafe fn new(data: *const T, lengths: &'a [i64], strides: &'a [i64]) -> Self {
        let mut count = 1;
        let mut together = true;
        for (&length, &stride) in lengths.iter().zip(strides).rev() {
            together &= stride == count || length == 1;
            count *= length.max(0);
        }
        Self {
            data,
            lengths,
            strides,
            count: usize::try_from(count).unwrap_or(0),
            together,
        }
    }

    /// How many elements there are.
    pub(crate) fn count(&self) -> usize {
        self.count
    }

    /// The elements as one slice when they lie side by side in row-major order.
    pub(crate) fn whole(&self) -> Option<&'a [T]> {
        if self.count == 0 {
            return Some(&[]);
        }
        if !self.together {
            return None;
        }
        // SAFETY: the `count` elements from `data` are the array's, by the promise of `new`.
        #[allow(unsafe_code, reason = "reads an array compiled code points to")]
        Some(unsafe { std::slice::from_raw_parts(self.data, self.count) })
    }

    /// Copies the elements from number `start` on, in row-major order, into `to`, as many as it
    /// holds; the array has that many left.
    pub(crate) fn read(&self, start: usize, to: &mut [T]) {
        let (mut lengths, mut strides) = (self.lengths, self.strides);
        // One column of a matrix is a run of its rows' elements, not many rows of one.
        while let (Some((1, shorter)), Some((_, steps))) =
            (lengths.split_last(), strides.split_last())
            && !shorter.is_empty()
        {
            (lengths, strides) = (shorter, steps);
        }
        let (Some((&length, lengths)), Some((&stride, strides))) =
            (lengths.split_last(), strides.split_last())
        else {
            return;
        };
        // The array is matrices of `rows` by `columns` elements, one after another.
        let (rows, outer) = lengths.split_last().map_or((1, lengths), |(&rows, outer)| {
            (usize::try_from(rows).unwrap_or(1), outer)
        });
        let (down, steps) = strides.split_last().map_or((0, strides), |(&down, steps)| {
            (isize::try_from(down).unwrap_or(0), steps)
        });
        let columns = usize::try_from(length).unwrap_or(1);
        let across = isize::try_from(stride).unwrap_or(0);
        let mut row = start / columns;
        let mut column = start % columns;
        let mut rest = to;
        while !rest.is_empty() {
            let mut above = i64::try_from(row / rows).unwrap_or(0);
            let mut offset = 0;
            for (&length, &stride) in outer.iter().zip(steps).rev() {
                offset += above % length * stride;
                above /= length;
            }
            let matrix = self
                .data
                .wrapping_offset(isize::try_from(offset).unwrap_or(0));
            for below in (0..).skip(row % rows).take(rows - row % rows) {
                let (part, after) = rest.split_at_mut(rest.len().min(columns - column));
                let first = matrix.wrapping_offset(below * down);
                for (place, value) in (0..).skip(column).zip(part.iter_mut()) {
                    // SAFETY: the element's index is below the lengths, so the array has it.
                    #[allow(unsafe_code, reason = "reads an array compiled code points to")]
                    unsafe {
                        *value = *first.wrapping_offset(place * across);
                    }
                }
                row += 1;
                column = 0;
                rest = after;
                if rest.is_empty() {
                    break;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::View;

    /// Every run of a transposed, reversed and thinned view has the elements that walking the
    /// dimensions one index at a time gives.
    #[test]
    #[allow(unsafe_code, reason = "makes a view as compiled code does")]
    fn runs_follow_row_major_order() {
        let values: Vec<i64> = (0..60).collect();
        // `a[::-1, :, 1::2].transpose(2, 0, 1)` of 3 by 4 by 5 elements.
        let (lengths, strides) = ([2_i64, 3, 4], [2_i64, -20, 5]);
        let mut expected = Vec::new();
        for i in 0..2 {
            for j in 0..3 {
                for k in 0..4 {
                    expected.push(41 + 2 * i - 20 * j + 5 * k);
                }
            }
        }
        // SAFETY: the view reaches only the 60 values.
        let view = unsafe { View::new(&raw const values[41], &lengths, &strides) };
        assert_eq!(view.count(), 24);
        assert!(view.whole().is_none());
        for start in 0..24 {
            for end in start..=24 {
                let mut run = vec![0; end - start];
                view.read(start, &mut run);
                assert_eq!(run, expected[start..end]);
            }
        }
    }

    /// Elements side by side are one slice, and a view with an empty dimension has none.
    #[test]
    #[allow(unsafe_code, reason = "makes views as compiled code does")]
    fn arrays_are_read_where_they_lie() {
        let values = [1, 2, 3, 4, 5, 6];
        // SAFETY: the view reaches only the six values.
        let matrix = unsafe { View::new(values.as_ptr(), &[2, 3], &[3, 1]) };
        // SAFETY: an empty view reads nothing.
        let empty = unsafe { View::new(values.as_ptr(), &[0, 3], &[7, 7]) };
        assert_eq!(matrix.whole(), Some(&values[..]));
        assert_eq!(empty.whole(), Some(&[][..]));
        // SAFETY: the view reaches only the first, third and fifth of the six values.
        let down = unsafe { View::new(values.as_ptr(), &[3, 1], &[2, 9]) };
        // SAFETY: as above.
        let across = unsafe { View::new(values.as_ptr(), &[1, 3], &[9, 2]) };
        for column in [down, across] {
            let mut run = [0; 3];
            column.read(0, &mut run);
            assert_eq!(run, [1, 3, 5]);
        }
    }
}
