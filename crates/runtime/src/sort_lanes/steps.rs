//! The steps of the sort over registers, written once for both kinds of processor.
//!
//! A macro rather than a trait, because a function compiled for processor features can call
//! another safely only when both name the same features, which a trait's methods cannot.

/// Writes `sort` for one kind of processor: `$vector` holds `$lanes` floats, and each function runs
/// with `$features`. After them stand the merges of a network's columns, from pairs up to the whole
/// register: `$turn` puts the lanes of each group of columns in the opposite order, and `$order`
/// are the comparisons within a register that end the merge.
///
/// The module that calls it defines these and `splat`, `load`, `store`, `least`, `greatest` and
/// `dealt` by the same names on every processor.
macro_rules! sort_steps {
    ($vector:ty, $lanes:literal, $features:literal, $($turn:ident => $($order:ident),+);+) => {
        /// The floats in one register.
        const LANES: usize = $lanes;

        /// The most floats one network sorts.
        const BLOCK: usize = ROWS * LANES;

        /// Sorts `values`, none of them a NaN or `-0.0`, from the smallest. After `splits` splits
        /// that leave a long run it leaves that run to the standard library's sort, whose cost is
        /// bounded.
        #[target_feature(enable = $features)]
        pub(super) fn sort(values: &mut [f64], splits: u32) {
            let mut rest = values;
            let mut splits = splits;
            while rest.len() > BLOCK {
                if splits == 0 {
                    rest.sort_unstable_by(f64::total_cmp);
                    return;
                }
                splits -= 1;
                let pivot = pivot(rest);
                let count = split::<true>(rest, pivot);
                if count == rest.len() {
                    // Nothing is above the pivot: the largest numbers are equal to it, and in
                    // their place once those below it are split off.
                    let below = split::<false>(rest, pivot);
                    rest = &mut rest[..below];
                } else {
                    let (low, high) = rest.split_at_mut(count);
                    sort(high, splits);
                    rest = low;
                }
            }
            sort_block(rest);
        }

        /// One of `values`, more than [`BLOCK`], likely near their middle: the median of 64 of a
        /// long run, and of a short one, where that would take as long as the split, a median of
        /// three medians of three.
        #[target_feature(enable = $features)]
        fn pivot(values: &[f64]) -> f64 {
            /// So many numbers are worth a sample of 64.
            const LONG: usize = 8192;
            let count = values.len();
            if count >= LONG {
                let mut sample = [0.0; 64];
                for (at, one) in sample.iter_mut().enumerate() {
                    *one = values[(2 * at + 1) * (count / 128)];
                }
                sort_block(&mut sample);
                return sample[32];
            }
            let third = count / 3;
            let [a, b, c] = [0, 1, 2].map(|part| load(values, part * third + third / 2));
            let mut medians = [0.0; LANES];
            store(&mut medians, 0, greatest(least(a, b), least(greatest(a, b), c)));
            let [a, b, c, ..] = medians;
            a.min(b).max(a.max(b).min(c))
        }

        /// Puts the numbers of `values` below `bound` before the others and gives how many they
        /// are, also for the few that [`split`] does not take.
        #[target_feature(enable = $features)]
        pub(super) fn split_any(values: &mut [f64], bound: f64) -> usize {
            if values.len() < BLOCK {
                sort_block(values);
                return values.partition_point(|&value| value < bound);
            }
            split::<false>(values, bound)
        }

        /// Puts the numbers of `values`, at least [`BLOCK`], below `pivot`, or with `EQUAL` those
        /// up to it, before the others and gives how many they are.
        ///
        /// The numbers at both ends are set aside, which makes room for [`STRIDE`] registers at
        /// each. The next registers are always read on the side with less room, so that what they
        /// hold fits on either; at the end the numbers set aside fill what is left.
        #[target_feature(enable = $features)]
        fn split<const EQUAL: bool>(values: &mut [f64], pivot: f64) -> usize {
            /// The floats read at once.
            const STEP: usize = STRIDE * LANES;
            let count = values.len();
            let extra = count % STEP;
            let mut aside = [0.0; 3 * STEP];
            let aside = &mut aside[..2 * STEP + extra];
            aside[..STEP].copy_from_slice(&values[..STEP]);
            aside[STEP..].copy_from_slice(&values[count - STEP - extra..]);
            let pivots = splat(pivot);
            // The numbers before `low` and from `high` on are in place, and those from `left` up
            // to `right` still to be read.
            let (mut low, mut high) = (0, count);
            let (mut left, mut right) = (STEP, count - STEP - extra);
            while left < right {
                let from = if left - low <= high - right {
                    left += STEP;
                    left - STEP
                } else {
                    right -= STEP;
                    right
                };
                let mut rows = [pivots; STRIDE];
                for (at, row) in rows.iter_mut().enumerate() {
                    *row = load(values, from + at * LANES);
                }
                for row in rows {
                    let (packed, below) = dealt::<EQUAL>(row, pivots);
                    store(values, low, packed);
                    store(values, high - LANES, packed);
                    low += below;
                    high -= LANES - below;
                }
            }
            let mut from = 0;
            while high - low >= 2 * LANES {
                let (packed, below) = dealt::<EQUAL>(load(aside, from), pivots);
                store(values, low, packed);
                store(values, high - LANES, packed);
                low += below;
                high -= LANES - below;
                from += LANES;
            }
            for &value in &aside[from..] {
                // Both ends of the gap take the number and one keeps it: no branch to guess.
                let below = usize::from(if EQUAL { value <= pivot } else { value < pivot });
                values[low] = value;
                values[high - 1] = value;
                low += below;
                high -= 1 - below;
            }
            low
        }

        /// Sorts up to [`BLOCK`] numbers with a network: infinity fills the block, and as the
        /// largest number stays behind them.
        #[target_feature(enable = $features)]
        fn sort_block(values: &mut [f64]) {
            let whole = values.len() / LANES;
            let mut rows = [splat(f64::INFINITY); ROWS];
            for (at, row) in rows[..whole].iter_mut().enumerate() {
                *row = load(values, at * LANES);
            }
            let rest = &mut values[whole * LANES..];
            let mut last = [f64::INFINITY; LANES];
            if !rest.is_empty() {
                last[..rest.len()].copy_from_slice(rest);
                rows[whole] = load(&last, 0);
            }
            sort_rows(&mut rows);
            if !rest.is_empty() {
                store(&mut last, 0, rows[whole]);
                rest.copy_from_slice(&last[..rest.len()]);
            }
            for (at, &row) in rows[..whole].iter().enumerate() {
                store(values, at * LANES, row);
            }
        }

        /// Sorts the numbers in `rows`, read row by row.
        ///
        /// Two groups of sorted columns side by side are merged by comparing each number of the one
        /// with that as far from the end of the other, whose row is turned: the smaller halves of
        /// both land in the upper rows, side by side in the same way. That goes on with half as
        /// many rows each time until every row holds its own numbers, which `$order` then sorts.
        #[target_feature(enable = $features)]
        fn sort_rows(rows: &mut [$vector; ROWS]) {
            sort_columns(rows);
            $(
                for height in [16, 8, 4, 2] {
                    for top in (0..ROWS).step_by(height) {
                        for row in 0..height / 2 {
                            let (upper, lower) = (top + row, top + height - 1 - row);
                            let (a, b) = (rows[upper], $turn(rows[lower]));
                            rows[upper] = least(a, b);
                            rows[lower] = greatest(a, b);
                        }
                    }
                }
                for row in rows.iter_mut() {
                    $(*row = $order(*row);)+
                }
            )+
        }

        /// Puts the smaller numbers of `rows` `low` and `high` in `low`, lane by lane.
        #[inline]
        #[target_feature(enable = $features)]
        fn compare(rows: &mut [$vector; ROWS], low: usize, high: usize) {
            let (a, b) = (rows[low], rows[high]);
            rows[low] = least(a, b);
            rows[high] = greatest(a, b);
        }

        /// Sorts each lane down the rows with a network of 61 comparisons in 10 steps. A network
        /// that sorts every column of zeros and ones sorts any numbers (Knuth, The Art of Computer
        /// Programming 5.3.4), and a test tries all of those.
        #[inline]
        #[target_feature(enable = $features)]
        fn sort_columns(rows: &mut [$vector; ROWS]) {
            sort_steps!(@compare rows,
                0 13, 1 12, 2 15, 3 14, 4 8, 5 6, 7 11, 9 10,
                0 5, 1 7, 2 9, 3 4, 6 13, 8 14, 10 15, 11 12,
                0 1, 2 3, 4 5, 6 8, 7 9, 10 11, 12 13, 14 15,
                0 2, 1 3, 4 10, 5 11, 6 7, 8 9, 12 14, 13 15,
                1 2, 3 12, 4 6, 5 7, 8 10, 9 11, 13 14,
                1 4, 2 6, 5 8, 7 10, 9 13, 11 14,
                2 4, 3 6, 9 12, 11 13,
                3 5, 6 8, 7 9, 10 12,
                3 4, 5 6, 7 8, 9 10, 11 12,
                6 7, 8 9);
        }
    };
    (@compare $rows:ident, $($low:literal $high:literal),+) => {
        $(compare($rows, $low, $high);)+
    };
}

pub(super) use sort_steps;
