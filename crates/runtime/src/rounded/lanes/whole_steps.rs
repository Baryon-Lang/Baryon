//! Whole powers over lanes, written once for every kind of processor, as `steps` says.

/// Writes the fast step for one kind of processor, from the operations `steps` names.
macro_rules! whole_steps {
    ($vector:ty, $features:literal) => {
        /// Each lane of `x` to the power `count`, or, when `inverse`, to that power below zero, and
        /// which lanes are settled: `whole_power::whole_power` with fused multiply-add.
        #[inline]
        #[target_feature(enable = $features)]
        fn whole_power(x: $vector, count: u8, inverse: bool) -> ($vector, u32) {
            let mut power = (x, splat(0.0));
            for odd in whole_power::steps(count) {
                power = times(power, power);
                if odd {
                    let (high, error) = product(power.0, x);
                    power = (high, multiply_add(power.1, x, error));
                }
            }
            let reached = size(power.0);
            if inverse {
                let high = divide(splat(1.0), power.0);
                let rest = negative_multiply_add(power.0, high, splat(1.0));
                let rest = negative_multiply_add(power.1, high, rest);
                power = (high, multiply(high, rest));
            }
            let error = multiply(splat(whole_power::ERROR), size(power.0));
            rounded(power, error, reached, whole_power::RANGE)
        }

        /// The exponent of every lane of `y`, as `whole_power::whole` gives it, and whether it is
        /// below zero, where it is the same in all.
        #[inline]
        #[target_feature(enable = $features)]
        fn same_whole(y: &[$vector]) -> Option<(u8, bool)> {
            let first = floats(y[0])[0];
            let count = whole_power::whole(first)?;
            let every = splat(first);
            y.iter()
                .all(|&lanes| {
                    let same = equal(lanes, every);
                    all_of(same, same, same).count_ones() as usize == floats(lanes).len()
                })
                .then_some((count, first < 0.0))
        }
    };
}

pub(super) use whole_steps;
