//! The first steps of `log`, `log2` and `log10` over lanes, written once for every kind of
//! processor, as [`fast_steps`](super::steps::fast_steps) are, which this macro follows and whose
//! functions it uses.

/// Writes the fast steps of the logarithms for one kind of processor, with the vector and the
/// features of `fast_steps`.
macro_rules! logarithm_steps {
    ($vector:ty, $features:literal) => {
        /// The natural logarithm of each lane, a normal float above zero, and a bound on its
        /// error: `logarithm::natural` with fused multiply-add.
        #[inline]
        #[target_feature(enable = $features)]
        fn natural_logarithm(x: $vector) -> (Pairs, $vector) {
            let (exponent, entry, mantissa) = split(x);
            let (reciprocal, entry) = look_up_logarithm(&LOGARITHMS, entry);
            let high = multiply_add(exponent, splat(STEP.high), entry.0);
            let low = multiply_add(exponent, splat(STEP.low), entry.1);

            let u = multiply_add(reciprocal, mantissa, splat(-1.0));
            let total = sum(high, u);
            let square = multiply(u, u);
            let first = multiply_add(
                u,
                splat(0.333_333_333_333_180_9),
                splat(-0.499_999_999_999_999_94),
            );
            let second = multiply_add(
                u,
                splat(0.200_000_031_286_451_72),
                splat(-0.250_000_000_033_728_1),
            );
            let third = multiply_add(
                u,
                splat(0.141_418_787_138_070_74),
                splat(-0.166_666_111_061_797_13),
            );
            let tail = multiply_add(square, third, second);
            let tail = multiply_add(square, tail, first);
            let low = multiply_add(square, tail, add(low, total.1));
            let error = multiply_add(
                square,
                splat(power_of_two(-50)),
                multiply(size(total.0), splat(power_of_two(-85))),
            );
            ((total.0, low), error)
        }

        /// The logarithm of each lane whose `unit` is `1 / log(base)`, and which lanes are
        /// settled: `logarithm::log2` or `logarithm::log10`, for normal floats above zero. The
        /// error of the natural logarithm is multiplied by `growth`, at least `unit`.
        #[inline]
        #[target_feature(enable = $features)]
        fn logarithm(x: $vector, unit: Pair, growth: f64) -> ($vector, u32) {
            let (natural, error) = natural_logarithm(x);
            let value = times(natural, (splat(unit.high), splat(unit.low)));
            rounded(value, multiply(error, splat(growth)), x, NORMAL)
        }

        /// The natural logarithm of each lane, and which lanes are settled: `logarithm::log`, for
        /// normal floats above zero.
        #[inline]
        #[target_feature(enable = $features)]
        fn log(x: $vector) -> ($vector, u32) {
            let (value, error) = natural_logarithm(x);
            rounded(value, error, x, NORMAL)
        }

        /// `log` of the eight `arguments`, written to `results`.
        #[target_feature(enable = $features)]
        #[allow(
            improper_ctypes_definitions,
            reason = "never called from C: its convention keeps the arguments in registers"
        )]
        pub(super) extern "C" fn logs(
            results: &mut [f64; LANES],
            first: Two,
            second: Two,
            third: Two,
            fourth: Two,
            needed: u32,
        ) {
            let arguments = [first, second, third, fourth];
            all(
                results,
                arguments,
                needed,
                |x| one(log(x)),
                crate::rounded::log,
            );
        }

        /// `log2` of the eight `arguments`, written to `results`.
        #[target_feature(enable = $features)]
        #[allow(
            improper_ctypes_definitions,
            reason = "never called from C: its convention keeps the arguments in registers"
        )]
        pub(super) extern "C" fn binary_logs(
            results: &mut [f64; LANES],
            first: Two,
            second: Two,
            third: Two,
            fourth: Two,
            needed: u32,
        ) {
            let arguments = [first, second, third, fourth];
            let step = |x| one(logarithm(x, BINARY, 2.0));
            all(results, arguments, needed, step, crate::rounded::log2);
        }

        /// `log10` of the eight `arguments`, written to `results`.
        #[target_feature(enable = $features)]
        #[allow(
            improper_ctypes_definitions,
            reason = "never called from C: its convention keeps the arguments in registers"
        )]
        pub(super) extern "C" fn decimal_logs(
            results: &mut [f64; LANES],
            first: Two,
            second: Two,
            third: Two,
            fourth: Two,
            needed: u32,
        ) {
            let arguments = [first, second, third, fourth];
            let step = |x| one(logarithm(x, DECIMAL, 1.0));
            all(results, arguments, needed, step, crate::rounded::log10);
        }
    };
}

pub(super) use logarithm_steps;
