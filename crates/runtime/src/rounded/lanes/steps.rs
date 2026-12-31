//! The first steps of `exp`, `sin`, `cos`, the last two together, and `pow` over lanes, written once
//! for every kind of processor.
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

        /// `a * b` exactly, as [`Pair::product`].
        #[inline]
        #[target_feature(enable = $features)]
        fn product(a: $vector, b: $vector) -> Pairs {
            let high = multiply(a, b);
            (high, multiply_subtract(a, b, high))
        }

        /// The product of two pairs, as [`Pair::times`].
        #[inline]
        #[target_feature(enable = $features)]
        fn times(a: Pairs, b: Pairs) -> Pairs {
            let (high, error) = product(a.0, b.0);
            (high, multiply_add(a.1, b.0, multiply_add(a.0, b.1, error)))
        }

        /// The binary logarithm of each lane, a normal float above zero:
        /// `power::binary_logarithm` with fused multiply-add.
        #[inline]
        #[target_feature(enable = $features)]
        fn binary_logarithm(x: $vector) -> Pairs {
            /// `1 / log(2)`, its high and low parts.
            const FIRST: (f64, f64) = (std::f64::consts::LOG2_E, 2.035_527_374_093_103_3e-17);
            /// `1 / (3 * log(2))`, the high part to 40 bits.
            const THIRD: (f64, f64) = (0.480_898_346_962_986_3, 1.524_089_891_568_024_2e-15);

            let (exponent, entry, mantissa) = split(x);
            let (reciprocal, entry) = look_up_logarithm(&LOGARITHMS2, entry);
            let u = multiply_add(reciprocal, mantissa, splat(-1.0));
            let second = product(u, splat(FIRST.0 / -2.0));
            let leading = sum(splat(FIRST.0), second.0);
            let low = multiply_add(u, splat(THIRD.1), splat(FIRST.1 / -2.0));
            let low = multiply_add(u, low, add(splat(FIRST.1), add(leading.1, second.1)));
            let square = multiply(u, u);
            let first = multiply_add(
                u,
                splat(0.288_539_008_177_616_63),
                splat(-0.360_673_760_222_240_8),
            );
            let second = multiply_add(
                u,
                splat(0.206_099_327_637_438_05),
                splat(-0.240_449_173_519_777_5),
            );
            let third = multiply_add(
                u,
                splat(0.158_642_212_853_557_48),
                splat(-0.180_336_265_513_382_44),
            );
            let tail = multiply_add(square, second, first);
            let tail = multiply_add(multiply(square, square), third, tail);
            let tail = multiply_add(u, tail, splat(THIRD.0));
            let low = multiply_add(square, tail, low);
            let rest = product(u, leading.0);
            let rest_low = multiply_add(u, low, rest.1);

            let start = sum(add(exponent, entry.0), rest.0);
            let total = sum(start.0, add(rest_low, entry.1));
            (total.0, add(total.1, start.1))
        }

        /// Each lane of `x` to the power in the same lane of `y`, and which lanes are settled:
        /// `power::positive_power` with fused multiply-add, for bases that are normal floats
        /// above zero and results that are normal floats.
        #[inline]
        #[target_feature(enable = $features)]
        fn power(x: $vector, y: $vector) -> ($vector, u32) {
            /// `log(2) / 64`, its high and low parts.
            const STEP: (f64, f64) = (
                std::f64::consts::LN_2 / 64.0,
                2.319_046_813_846_299_6e-17 / 64.0,
            );
            // Between these the exponent of the result, in steps of 1/64, is added to its bits.
            const RANGE: (f64, f64) = (-1.0, 64.0 * 1021.0);

            let exponent = size(y);
            let ordinary = all_of(
                less(splat(NORMAL.0), x),
                less(x, splat(NORMAL.1)),
                less(splat(power_of_two(-65)), exponent),
            );
            let logarithm = binary_logarithm(x);
            let y_steps = multiply(splat(64.0), y);
            let steps = product(y_steps, logarithm.0);
            let steps_low = multiply_add(y_steps, logarithm.1, steps.1);
            let count = subtract(add(steps.0, splat(SHIFT)), splat(SHIFT));
            let rest = sum(subtract(steps.0, count), steps_low);
            // Twice the count: the table and the scaling go by steps of 1/128.
            let twice = add(add(count, count), splat(SHIFT));
            let power = look_up(&POWERS, twice, 0);

            // 2**(rest / 64) is 1 + rest * log(2) / 64 + rest**2 * polynomial(rest).
            let scaled = times(rest, (splat(STEP.0), splat(STEP.1)));
            let start = sum(splat(1.0), scaled.0);
            let u = rest.0;
            let square = multiply(u, u);
            let first = multiply_add(
                u,
                splat(2.117_313_715_546_477_6e-7),
                splat(5.864_904_955_056_17e-5),
            );
            let second = multiply_add(
                u,
                splat(1.241_784_369_960_563_6e-12),
                splat(5.732_851_688_268_262e-10),
            );
            let third = multiply_add(
                u,
                splat(3.468_771_581_628_778e-18),
                splat(2.241_629_002_427_246_4e-15),
            );
            let low = multiply_add(square, first, add(start.1, scaled.1));
            let tail = multiply_add(square, third, second);
            let low = multiply_add(multiply(square, square), tail, low);
            let value = times(power, (start.0, low));

            // It grows with `y`, as the error of the logarithm does. A `y` of 2**65 or more has
            // too many steps unless `x` is 1.0, where the error is too large to settle.
            let error = multiply_add(
                exponent,
                splat(1.5 * power_of_two(-73)),
                splat(power_of_two(-64)),
            );
            let (value, settled) = rounded(value, error, size(steps.0), RANGE);
            (scale(value, twice), settled & ordinary)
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

        /// `pow` of the eight bases, in the first four registers, and the eight exponents, in the
        /// others, written to `results`.
        #[target_feature(enable = $features)]
        #[allow(
            improper_ctypes_definitions,
            reason = "never called from C: its convention keeps the arguments in registers"
        )]
        #[allow(
            clippy::too_many_arguments,
            reason = "an array of registers would go through memory"
        )]
        pub(super) extern "C" fn powers(
            results: &mut [f64; LANES],
            first: Two,
            second: Two,
            third: Two,
            fourth: Two,
            first_exponents: Two,
            second_exponents: Two,
            third_exponents: Two,
            fourth_exponents: Two,
            needed: u32,
        ) {
            let bases = [first, second, third, fourth];
            let exponents = [
                first_exponents,
                second_exponents,
                third_exponents,
                fourth_exponents,
            ];
            let (x, y) = (gather(bases), gather(exponents));
            let mut settled = !needed & ((1 << LANES) - 1);
            // One register after another, as in `all`.
            if let Some((count, inverse)) = same_whole(&y) {
                $(
                    let (values, good) = one(whole_power(x[$group], count, inverse));
                    results[$group * $width..][..$width].copy_from_slice(&values);
                    settled |= good << ($group * $width);
                )+
            } else {
                $(
                    let (values, good) = one(power(x[$group], y[$group]));
                    results[$group * $width..][..$width].copy_from_slice(&values);
                    settled |= good << ($group * $width);
                )+
            }
            if settled != (1 << LANES) - 1 {
                finish_two(results, bases, exponents, settled, crate::rounded::pow);
            }
        }
    };
}

pub(super) use fast_steps;
