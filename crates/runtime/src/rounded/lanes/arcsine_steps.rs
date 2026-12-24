//! The first step of `asin` over lanes, written once for every kind of processor, as
//! [`fast_steps`](super::steps::fast_steps) are, which this macro follows and whose functions it
//! uses.

/// Writes the fast step of an arcsine for one kind of processor, with the arguments of
/// `fast_steps`.
macro_rules! arcsine_steps {
    ($vector:ty, $width:literal, $features:literal) => {
        /// The arcsine of each lane, and which lanes are settled: `arcsine::asin` with fused
        /// multiply-add, for numbers between `2**-26` and 1.0 in size. Both ways to the angle, by
        /// the number itself and by the half angle, are worked out as one: only what they start
        /// from differs.
        #[inline]
        #[target_feature(enable = $features)]
        fn arcsine(x: $vector) -> ($vector, u32) {
            /// Half of pi, its high and low parts.
            const HALF_PI: (f64, f64) = (std::f64::consts::FRAC_PI_2, 6.123_233_995_736_766e-17);

            let whole = size(x);
            let small = less(whole, splat(0.5));
            // The square whose root the ratio is of, and twice that root or the number itself:
            // `arcsine::small_arcsine` and `arcsine::half_angle_arccosine`.
            let own = product(whole, whole);
            let half = multiply(splat(0.5), subtract(splat(1.0), whole));
            let root = square_root(half);
            let rest = negative_multiply_add(root, root, half);
            let square = choose(small, own.0, half);
            let square_low = choose(small, own.1, splat(0.0));
            let start = (
                choose(small, whole, add(root, root)),
                choose(small, splat(0.0), divide(rest, root)),
            );

            // `arcsine::arcsine_ratio`.
            let steps = multiply_add(square, splat(32.0), splat(SHIFT));
            let row = subtract(steps, splat(SHIFT));
            let y = sum(
                negative_multiply_add(row, splat(1.0 / 32.0), square),
                square_low,
            );
            let y_square = multiply(y.0, y.0);
            let term = |pair: usize| {
                let (constant, slope) = look_up(&ARCSINES[pair], steps, 0);
                multiply_add(y.0, slope, constant)
            };
            let first = multiply_add(y_square, term(3), term(2));
            let second = multiply_add(y_square, term(5), term(4));
            let tail = multiply_add(multiply(y_square, y_square), second, first);
            let constant = look_up(&ARCSINES[0], steps, 0);
            let linear = times(y, look_up(&ARCSINES[1], steps, 0));
            let total = sum(constant.0, linear.0);
            let low = add(add(constant.1, linear.1), total.1);
            let ratio = (total.0, multiply_add(y_square, tail, low));
            let error = multiply_add(
                y_square,
                splat(power_of_two(-51)),
                splat(power_of_two(-101)),
            );

            // The angle, or for the half angle a quarter turn less it.
            let angle = times(start, ratio);
            let error = multiply(start.0, error);
            let across = sum(splat(HALF_PI.0), negate(angle.0));
            let across_low = add(across.1, subtract(splat(HALF_PI.1), angle.1));
            let value = (
                choose(small, angle.0, across.0),
                choose(small, angle.1, across_low),
            );
            let error = add(error, choose(small, splat(0.0), splat(power_of_two(-101))));
            let (value, settled) = rounded(value, error, whole, (power_of_two(-26), 1.0));
            (with_sign(value, x), settled)
        }

        /// `asin` of the eight `arguments`, written to `results`.
        #[target_feature(enable = $features)]
        #[allow(
            improper_ctypes_definitions,
            reason = "never called from C: its convention keeps the arguments in registers"
        )]
        pub(super) extern "C" fn arcsines(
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
                |x| one(arcsine(x)),
                crate::rounded::asin,
            );
        }
    };
}

pub(super) use arcsine_steps;
