//! The fast steps of `exp`, `sin` and `cos` over lanes, written once for every kind of processor.
//!
//! A macro rather than a trait, because a function compiled for processor features can call
//! another safely only when both name the same features, which a trait's methods cannot.

/// Writes the fast steps for one kind of processor: `$vector` holds `$width` floats and each
/// function runs with `$features`. The module that calls it defines the operations the steps are
/// made of, `add` to `floats`, by the same names on every processor.
macro_rules! fast_steps {
    ($vector:ty, $width:literal, $features:literal) => {
        /// A pair of floats a lane, as [`Pair`] holds one: the high and the low parts.
        type Pairs = ($vector, $vector);

        /// `a + b` exactly, where `a` is zero or not smaller than `b` in size.
        #[inline]
        #[target_feature(enable = $features)]
        fn sum(a: $vector, b: $vector) -> Pairs {
            let high = add(a, b);
            (high, subtract(b, subtract(high, a)))
        }

        /// The product of two pairs, as [`Pair::times`].
        #[inline]
        #[target_feature(enable = $features)]
        fn times(a: Pairs, b: Pairs) -> Pairs {
            let high = multiply(a.0, b.0);
            let error = multiply_subtract(a.0, b.0, high);
            (high, multiply_add(a.1, b.0, multiply_add(a.0, b.1, error)))
        }

        /// `high + (low + error)`, and in which lanes it is the correctly rounded result: Ziv's
        /// test passes, and `size` lies between `least` and `most`.
        #[inline]
        #[target_feature(enable = $features)]
        fn rounded(
            value: Pairs,
            error: $vector,
            size: $vector,
            range: (f64, f64),
        ) -> ($vector, u32) {
            let upper = add(value.0, add(value.1, error));
            let lower = add(value.0, subtract(value.1, error));
            let settled = all_of(
                equal(upper, lower),
                less(splat(range.0), size),
                less(size, splat(range.1)),
            );
            (upper, settled)
        }

        /// e to each lane's power, and which lanes are settled: `exponential::exp` with fused
        /// multiply-add, for results that are normal floats.
        #[inline]
        #[target_feature(enable = $features)]
        fn exp(x: $vector) -> ($vector, u32) {
            /// `log(2) / 128`, its high and low parts.
            const STEP: (f64, f64) = (
                std::f64::consts::LN_2 / 128.0,
                2.319_046_813_846_299_6e-17 / 128.0,
            );
            // Between these the result is a normal float with room for the error test. The lower
            // bound also keeps out the arguments too small to matter, by their size.
            const RANGE: (f64, f64) = (f64::EPSILON, 707.0);

            let steps = multiply_add(x, splat(128.0 * std::f64::consts::LOG2_E), splat(SHIFT));
            let count = subtract(steps, splat(SHIFT));
            let power = look_up(&POWERS, steps, 0);

            let high = negative_multiply_add(count, splat(STEP.0), x);
            let low = multiply(count, splat(-STEP.1));
            let u = add(high, low);
            let square = multiply(u, u);
            let first = multiply_add(
                u,
                splat(0.166_666_666_666_658_89),
                splat(0.499_999_999_999_967_86),
            );
            let second = multiply_add(
                u,
                splat(0.008_333_335_849_116_903),
                splat(0.041_666_680_840_917_056),
            );
            let tail = multiply_add(square, multiply_add(square, second, first), low);
            let product = multiply_add(power.0, high, power.0);
            let error = multiply_add(power.0, high, subtract(power.0, product));
            let small = multiply_add(power.1, high, power.1);
            let low = add(error, multiply_add(power.0, tail, small));
            let (value, settled) = rounded((product, low), splat(ERROR), size(x), RANGE);
            (scale(value, steps), settled)
        }

        /// The sine of each lane, or the cosine with a `quarter` of 64 steps, and which lanes
        /// are settled: `trigonometry::sin` with fused multiply-add, whose reduction holds below
        /// `2**16`.
        #[inline]
        #[target_feature(enable = $features)]
        fn sine(x: $vector, quarter: i64) -> ($vector, u32) {
            // Below the first the error bound is no longer small beside the sine.
            const RANGE: (f64, f64) = (power_of_two(-25), power_of_two(16));

            // `reduction::reduce`: pi/128 in three parts, the products with the first two exact.
            let steps = add(multiply(x, splat(40.743_665_431_525_21)), splat(SHIFT));
            let count = subtract(steps, splat(SHIFT));
            let second = splat(9.495_469_541_099_947e-13);
            let rest = negative_multiply_add(count, splat(0.024_543_692_605_220_713), x);
            let high = negative_multiply_add(count, second, rest);
            let low = negative_multiply_add(count, second, subtract(rest, high));
            let low = negative_multiply_add(count, splat(3.159_791_013_743_673e-23), low);

            // `trigonometry::small_angle`: the Taylor series of the sine and the cosine.
            let square = multiply(high, high);
            let cube = multiply(square, high);
            let tail = multiply_add(square, splat(-1.0 / 5040.0), splat(1.0 / 120.0));
            let tail = multiply_add(square, tail, splat(-1.0 / 6.0));
            let slope = multiply_add(square, splat(1.0 / 24.0), splat(-0.5));
            let slope = multiply_add(square, slope, splat(1.0));
            let sine = sum(high, multiply_add(cube, tail, multiply(low, slope)));

            let minus_half = multiply(high, splat(-0.5));
            let half = multiply(high, minus_half);
            let half_error = multiply_subtract(high, minus_half, half);
            let start = sum(splat(1.0), half);
            let tail = multiply_add(square, splat(1.0 / 40320.0), splat(-1.0 / 720.0));
            let tail = multiply_add(square, tail, splat(1.0 / 24.0));
            let slope = multiply_add(square, splat(1.0 / 6.0), splat(-1.0));
            let rest = multiply_add(multiply(high, low), slope, add(start.1, half_error));
            let cosine = sum(start.0, multiply_add(multiply(square, square), tail, rest));
            let error = multiply_add(
                size(cube),
                splat(power_of_two(-51)),
                splat(power_of_two(-102)),
            );

            // The sum of angles: sin(a + b) = cos(b) * sin(a) + sin(b) * cos(a).
            let first = times(cosine, look_up(&SINES, steps, quarter));
            let second = times(sine, look_up(&SINES, steps, quarter + 64));
            let total = sum(first.0, second.0);
            let total = (total.0, add(total.1, add(first.1, second.1)));
            rounded(total, error, size(x), RANGE)
        }

        /// Runs `step` over the eight `arguments`, then `function` for the lanes it leaves.
        #[inline]
        #[target_feature(enable = $features)]
        fn all(
            results: &mut [f64; LANES],
            arguments: Arguments,
            step: impl Fn($vector) -> ($vector, u32),
            function: fn(f64) -> f64,
        ) {
            let mut settled = 0;
            let groups = results.chunks_exact_mut($width).zip(gather(arguments));
            for (group, (results, x)) in groups.enumerate() {
                let (values, good) = step(x);
                results.copy_from_slice(&floats(values));
                settled |= good << (group * $width);
            }
            if settled != (1 << LANES) - 1 {
                finish(results, arguments, settled, function);
            }
        }

        /// `exp` of the eight `arguments`, written to `results`.
        #[target_feature(enable = $features)]
        #[allow(
            improper_ctypes_definitions,
            reason = "never called from C: its convention keeps the arguments in registers"
        )]
        pub(super) extern "C" fn exps(
            results: &mut [f64; LANES],
            first: Two,
            second: Two,
            third: Two,
            fourth: Two,
        ) {
            let arguments = [first, second, third, fourth];
            all(results, arguments, |x| exp(x), crate::rounded::exp);
        }

        /// `sin` of the eight `arguments`, written to `results`.
        #[target_feature(enable = $features)]
        #[allow(
            improper_ctypes_definitions,
            reason = "never called from C: its convention keeps the arguments in registers"
        )]
        pub(super) extern "C" fn sines(
            results: &mut [f64; LANES],
            first: Two,
            second: Two,
            third: Two,
            fourth: Two,
        ) {
            let arguments = [first, second, third, fourth];
            all(results, arguments, |x| sine(x, 0), crate::rounded::sin);
        }

        /// `cos` of the eight `arguments`, written to `results`.
        #[target_feature(enable = $features)]
        #[allow(
            improper_ctypes_definitions,
            reason = "never called from C: its convention keeps the arguments in registers"
        )]
        pub(super) extern "C" fn cosines(
            results: &mut [f64; LANES],
            first: Two,
            second: Two,
            third: Two,
            fourth: Two,
        ) {
            let arguments = [first, second, third, fourth];
            all(results, arguments, |x| sine(x, 64), crate::rounded::cos);
        }
    };
}

pub(super) use fast_steps;
