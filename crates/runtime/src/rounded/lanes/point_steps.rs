//! The first steps of `atan`, `atan2` and `hypot` over lanes, written once for every kind of
//! processor, as [`fast_steps`](super::steps::fast_steps) are, which this macro follows and
//! whose functions it uses.

/// Writes the fast steps of a point's angle and distance for one kind of processor, with the
/// arguments of `fast_steps`.
macro_rules! point_steps {
    ($vector:ty, $width:literal, [$($group:literal),+], $features:literal) => {
        /// `a / b`, as [`Pair::over`].
        #[inline]
        #[target_feature(enable = $features)]
        fn over(a: Pairs, b: Pairs) -> Pairs {
            let inverse = divide(splat(1.0), b.0);
            let high = multiply(a.0, inverse);
            let rest = negative_multiply_add(b.0, high, a.0);
            let low = negative_multiply_add(b.1, high, a.1);
            (high, multiply(inverse, add(rest, low)))
        }

        /// The angle of the point `(x, y)` of each lane, and which lanes are settled:
        /// `arctangent::atan2` with fused multiply-add, for coordinates of ordinary sizes.
        #[inline]
        #[target_feature(enable = $features)]
        fn angle(y: $vector, x: $vector) -> ($vector, u32) {
            /// Half of pi, its high and low parts.
            const HALF_PI: (f64, f64) = (std::f64::consts::FRAC_PI_2, 6.123_233_995_736_766e-17);
            /// Pi, its high and low parts.
            const PI: (f64, f64) = (std::f64::consts::PI, 1.224_646_799_147_353_2e-16);

            let (x_size, y_size) = (size(x), size(y));
            let steep = less(x_size, y_size);
            let small = choose(steep, x_size, y_size);
            let large = choose(steep, y_size, x_size);
            // The bounds of the function of one number, but for a ratio below 2**-53, not 2**-54.
            // A NaN fails them.
            let ordinary = all_of(
                less(splat(power_of_two(-800)), small),
                less(large, splat(power_of_two(900))),
                less(multiply(large, splat(power_of_two(-53))), small),
            );
            // What the angle is counted from, with the opposite sign: 0, half a turn, or a quarter.
            let left = less(x, splat(0.0));
            let base_part = |half_pi: f64, pi: f64| {
                let across = choose(left, splat(-pi), splat(0.0));
                let up = choose(left, splat(half_pi), splat(-half_pi));
                choose(steep, up, across)
            };
            let base = (base_part(HALF_PI.0, PI.0), base_part(HALF_PI.1, PI.1));

            // `arctangent::ratio_angle`.
            let ratio = divide(small, large);
            let index = multiply_add(ratio, splat(64.0), splat(SHIFT));
            let entry = look_up(&ARCTANGENTS, index, 0);
            let step = multiply(subtract(index, splat(SHIFT)), splat(1.0 / 64.0));
            let taken = product(large, step);
            let top = sum(subtract(small, taken.0), negate(taken.1));
            let added = product(small, step);
            let bottom = sum(large, added.0);
            let q = over(top, (bottom.0, add(bottom.1, added.1)));

            let square = multiply(q.0, q.0);
            let fourth = multiply(square, square);
            let cube = multiply(square, q.0);
            let first = multiply_add(square, splat(1.0 / 5.0), splat(-1.0 / 3.0));
            let second = multiply_add(square, splat(1.0 / 9.0), splat(-1.0 / 7.0));
            let tail = multiply_add(fourth, second, first);
            let low = multiply_add(subtract(fourth, square), q.1, q.1);
            let low = multiply_add(cube, tail, low);

            let start = sum(base.0, entry.0);
            let total = sum(start.0, q.0);
            let low = add(add(total.1, add(start.1, low)), add(entry.1, base.1));
            let error = multiply_add(
                size(cube),
                splat(power_of_two(-51)),
                multiply(size(total.0), splat(power_of_two(-101))),
            );
            let (value, settled) = rounded(
                (total.0, low),
                error,
                small,
                (0.0, f64::INFINITY),
            );
            (with_sign(value, y), settled & ordinary)
        }

        /// The hypotenuse of the sides `x` and `y` of each lane, and which lanes are settled:
        /// `hypotenuse::hypot` with fused multiply-add, for sides of ordinary sizes that both
        /// matter.
        #[inline]
        #[target_feature(enable = $features)]
        fn hypotenuse(x: $vector, y: $vector) -> ($vector, u32) {
            let (x, y) = (size(x), size(y));
            let turned = less(x, y);
            let large = choose(turned, y, x);
            let small = choose(turned, x, y);
            let ordinary = all_of(
                less(splat(power_of_two(-400)), small),
                less(large, splat(power_of_two(500))),
                less(multiply(large, splat(power_of_two(-28))), small),
            );

            let square = product(large, large);
            let other = product(small, small);
            let total = sum(square.0, other.0);
            let low = add(total.1, add(square.1, other.1));
            let estimate = square_root(total.0);
            let rest = subtract(low, multiply_subtract(estimate, estimate, total.0));
            let low = divide(rest, add(estimate, estimate));
            let error = multiply(estimate, splat(power_of_two(-100)));
            let (value, settled) =
                rounded((estimate, low), error, small, (0.0, f64::INFINITY));
            (value, settled & ordinary)
        }

        /// `atan` of the eight `arguments`, written to `results`.
        #[target_feature(enable = $features)]
        #[allow(
            improper_ctypes_definitions,
            reason = "never called from C: its convention keeps the arguments in registers"
        )]
        pub(super) extern "C" fn arctangents(
            results: &mut [f64; LANES],
            first: Two,
            second: Two,
            third: Two,
            fourth: Two,
            needed: u32,
        ) {
            let arguments = [first, second, third, fourth];
            all(results, arguments, needed, |x| one(angle(x, splat(1.0))), crate::rounded::atan);
        }

        /// `atan2` of the eight ordinates `y`, in the first four registers, and the eight abscissas
        /// `x`, in the others, written to `results`.
        #[target_feature(enable = $features)]
        #[allow(
            improper_ctypes_definitions,
            reason = "never called from C: its convention keeps the arguments in registers"
        )]
        #[allow(
            clippy::too_many_arguments,
            reason = "an array of registers would go through memory"
        )]
        pub(super) extern "C" fn angles(
            results: &mut [f64; LANES],
            first: Two,
            second: Two,
            third: Two,
            fourth: Two,
            first_abscissas: Two,
            second_abscissas: Two,
            third_abscissas: Two,
            fourth_abscissas: Two,
            needed: u32,
        ) {
            let ordinates = [first, second, third, fourth];
            let abscissas = [
                first_abscissas,
                second_abscissas,
                third_abscissas,
                fourth_abscissas,
            ];
            let (y, x) = (gather(ordinates), gather(abscissas));
            let mut settled = !needed & ((1 << LANES) - 1);
            // One register after another, as in `all`.
            $(
                let (values, good) = one(angle(y[$group], x[$group]));
                results[$group * $width..][..$width].copy_from_slice(&values);
                settled |= good << ($group * $width);
            )+
            if settled != (1 << LANES) - 1 {
                finish_two(results, ordinates, abscissas, settled, crate::rounded::atan2);
            }
        }

        /// `hypot` of the eight ones `y`, in the first four registers, and the eight others
        /// `x`, in the others, written to `results`.
        #[target_feature(enable = $features)]
        #[allow(
            improper_ctypes_definitions,
            reason = "never called from C: its convention keeps the arguments in registers"
        )]
        #[allow(
            clippy::too_many_arguments,
            reason = "an array of registers would go through memory"
        )]
        pub(super) extern "C" fn hypotenuses(
            results: &mut [f64; LANES],
            first: Two,
            second: Two,
            third: Two,
            fourth: Two,
            first_others: Two,
            second_others: Two,
            third_others: Two,
            fourth_others: Two,
            needed: u32,
        ) {
            let ones = [first, second, third, fourth];
            let others = [
                first_others,
                second_others,
                third_others,
                fourth_others,
            ];
            let (x, y) = (gather(ones), gather(others));
            let mut settled = !needed & ((1 << LANES) - 1);
            // One register after another, as in `all`.
            $(
                let (values, good) = one(hypotenuse(x[$group], y[$group]));
                results[$group * $width..][..$width].copy_from_slice(&values);
                settled |= good << ($group * $width);
            )+
            if settled != (1 << LANES) - 1 {
                finish_two(results, ones, others, settled, crate::rounded::hypot);
            }
        }
    };
}

pub(super) use point_steps;
