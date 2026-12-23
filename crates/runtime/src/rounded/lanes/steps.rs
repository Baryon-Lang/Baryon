//! The first steps of `exp`, `sin`, `cos` and the last two together over lanes, written once for
//! every kind of processor.
//!
//! A macro rather than a trait, because a function compiled for processor features can call
//! another safely only when both name the same features, which a trait's methods cannot.

/// Writes the fast steps for one kind of processor: `$vector` holds `$width` floats, eight are
/// the registers numbered `$group`, and each function runs with `$features`. The module that
/// calls it defines the operations the steps are made of, `add` to `pairs`, by the same names on
/// every processor.
macro_rules! fast_steps {
    ($vector:ty, $width:literal, [$($group:literal),+], $features:literal) => {
        /// A pair of floats a lane, as [`Pair`] holds one: the high and the low parts.
        type Pairs = ($vector, $vector);

        /// `a + b` exactly, where `a` is zero or not smaller than `b` in size.
        #[inline]
        #[target_feature(enable = $features)]
        fn sum(a: $vector, b: $vector) -> Pairs {
            let high = add(a, b);
            (high, subtract(b, subtract(high, a)))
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

        /// An angle taken apart: a whole number of steps of pi/128 and a small rest, as what the
        /// sum of angles needs of it.
        struct Angle {
            /// The steps, in the last bits of each lane.
            steps: $vector,
            /// The high part of the rest, about pi/256 in size at most.
            rest: $vector,
            /// The sine of the rest, less `rest`.
            sine: $vector,
            /// The cosine of the rest, less 1.
            cosine: $vector,
            /// A bound on the error of a result made from them.
            error: $vector,
        }

        /// Takes the angles `x`, below `2**16` in size, apart.
        #[inline]
        #[target_feature(enable = $features)]
        fn take_apart(x: $vector) -> Angle {
            // `reduction::reduce`: pi/128 in three parts, the products with the first two exact.
            let steps = add(multiply(x, splat(40.743_665_431_525_21)), splat(SHIFT));
            let count = subtract(steps, splat(SHIFT));
            let second = splat(9.495_469_541_099_947e-13);
            let first = negative_multiply_add(count, splat(0.024_543_692_605_220_713), x);
            let rest = negative_multiply_add(count, second, first);
            let low = negative_multiply_add(count, second, subtract(first, rest));
            let low = negative_multiply_add(count, splat(3.159_791_013_743_673e-23), low);

            // `Rest::new`: the Taylor series of the sine and the cosine.
            let square = multiply(rest, rest);
            let odd = multiply_add(square, splat(-1.0 / 5040.0), splat(1.0 / 120.0));
            let odd = multiply_add(square, odd, splat(-1.0 / 6.0));
            let sine = multiply_add(multiply(square, rest), odd, low);
            let even = multiply_add(square, splat(1.0 / 40320.0), splat(-1.0 / 720.0));
            let even = multiply_add(square, even, splat(1.0 / 24.0));
            let even = multiply_add(square, even, splat(-0.5));
            let cosine = multiply_subtract(square, even, multiply(rest, low));
            let error = multiply_add(square, splat(ERROR_PER_SQUARE), splat(ERROR_LEAST));
            Angle {
                steps,
                rest,
                sine,
                cosine,
                error,
            }
        }

        /// `Rest::sine_past`: `base * cos(b) + other * sin(b)`, where `rest` and `sine` are those
        /// of the angle `b` in `angle` or both their negatives, and which lanes are settled. `x` is
        /// the whole angle.
        #[inline]
        #[target_feature(enable = $features)]
        fn turn(
            x: $vector,
            angle: &Angle,
            base: Pairs,
            other: Pairs,
            (rest, sine): ($vector, $vector),
        ) -> ($vector, u32) {
            // Below the first the error bound is no longer small beside the sine; from the second
            // the reduction is not right.
            const RANGE: (f64, f64) = (power_of_two(-25), power_of_two(16));

            let product = multiply(other.0, rest);
            let product_error = multiply_subtract(other.0, rest, product);
            let total = sum(base.0, product);
            let low = multiply_add(base.0, angle.cosine, base.1);
            let low = multiply_add(other.0, sine, low);
            let low = multiply_add(other.1, rest, low);
            let low = add(total.1, add(low, product_error));
            rounded((total.0, low), angle.error, size(x), RANGE)
        }

        /// The sine of each lane, or the cosine with a `quarter` of 64 steps, and which lanes
        /// are settled.
        #[inline]
        #[target_feature(enable = $features)]
        fn sine(x: $vector, quarter: i64) -> ($vector, u32) {
            let angle = take_apart(x);
            // sin(a + b) = sin(a) * cos(b) + cos(a) * sin(b).
            let base = look_up(&SINES, angle.steps, quarter);
            let other = look_up(&SINES, angle.steps, quarter + 64);
            turn(x, &angle, base, other, (angle.rest, angle.sine))
        }

        /// The sine and the cosine of each lane, and in which lanes both are settled.
        #[inline]
        #[target_feature(enable = $features)]
        fn sine_and_cosine(x: $vector) -> ($vector, $vector, u32) {
            let angle = take_apart(x);
            let sine = look_up(&SINES, angle.steps, 0);
            let cosine = look_up(&SINES, angle.steps, 64);
            // cos(a + b) = cos(a) * cos(b) + sin(a) * -sin(b).
            let back = (negate(angle.rest), negate(angle.sine));
            let (cosines, settled) = turn(x, &angle, cosine, sine, back);
            let (sines, both) = turn(x, &angle, sine, cosine, (angle.rest, angle.sine));
            (sines, cosines, settled & both)
        }

        /// Runs `step` over the eight `arguments`, then `function` for the lanes it leaves among
        /// those `needed` marks.
        ///
        /// The registers are taken one by one rather than in a loop: where the compiler kept the
        /// loop, it read them back from memory in other sizes than it wrote them, which took
        /// longer than the arithmetic.
        #[inline]
        #[target_feature(enable = $features)]
        fn all<Result: Copy>(
            results: &mut [Result; LANES],
            arguments: Arguments,
            needed: u32,
            step: impl Fn($vector) -> ([Result; $width], u32),
            function: fn(f64) -> Result,
        ) {
            let registers = gather(arguments);
            let mut settled = !needed & ((1 << LANES) - 1);
            $(
                let (values, good) = step(registers[$group]);
                results[$group * $width..][..$width].copy_from_slice(&values);
                settled |= good << ($group * $width);
            )+
            if settled != (1 << LANES) - 1 {
                finish(results, arguments, settled, function);
            }
        }

        /// The lanes of one result, as [`all`] takes them.
        #[inline]
        #[target_feature(enable = $features)]
        fn one((values, settled): ($vector, u32)) -> ([f64; $width], u32) {
            (floats(values), settled)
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
            needed: u32,
        ) {
            let arguments = [first, second, third, fourth];
            all(results, arguments, needed, |x| one(exp(x)), crate::rounded::exp);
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
            needed: u32,
        ) {
            let arguments = [first, second, third, fourth];
            all(results, arguments, needed, |x| one(sine(x, 0)), crate::rounded::sin);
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
            needed: u32,
        ) {
            let arguments = [first, second, third, fourth];
            all(results, arguments, needed, |x| one(sine(x, 64)), crate::rounded::cos);
        }

        /// `sin` and `cos` of the eight `arguments`, written to `results` side by side.
        #[target_feature(enable = $features)]
        #[allow(
            improper_ctypes_definitions,
            reason = "never called from C: its convention keeps the arguments in registers"
        )]
        pub(super) extern "C" fn sines_and_cosines(
            results: &mut [[f64; 2]; LANES],
            first: Two,
            second: Two,
            third: Two,
            fourth: Two,
            needed: u32,
        ) {
            let step = |x| {
                let (sines, cosines, settled) = sine_and_cosine(x);
                (pairs(sines, cosines), settled)
            };
            let arguments = [first, second, third, fourth];
            all(results, arguments, needed, step, super::sine_beside_cosine);
        }
    };
}

pub(super) use fast_steps;
