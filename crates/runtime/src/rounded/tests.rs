//! Every function against MPFR's correctly rounded values (`tests/fixtures/rounded/README.md`
//! says how they were recorded and chosen), each of its steps on its own: the fast step with and
//! without fused multiply-add, whatever the processor has, and the accurate step.

use super::arithmetic::{Arithmetic, Fused, Separate};
use super::pair::Pair;
use super::reduction::{Reduced, reduce};
use super::rest::Rest;
use super::sine_tables::SINES;
use super::wide::Wide;
use super::{
    arcsine, arctangent, cube_root, exponential, hyperbolic, hypotenuse, logarithm, power, single,
    tangent, trigonometry,
};

/// The recorded values: on each line a function's name, the bits of its arguments and those of
/// the correctly rounded result.
const VALUES: &str = include_str!("../../tests/fixtures/rounded/values.txt");

/// The ways a function of one number is computed.
struct OneArgument {
    /// The fast step without fused multiply-add, and what follows it.
    separate: fn(f64) -> f64,
    /// The fast step with fused multiply-add, and what follows it.
    fused: fn(f64) -> f64,
    /// The function the runtime exports, which picks one of the two.
    exported: fn(f64) -> f64,
    /// The accurate step.
    wide: fn(f64) -> Wide,
    /// The function for an `f32`, without and with fused multiply-add.
    single: [fn(f32) -> f32; 2],
}

/// The ways a function of two numbers is computed, as [`OneArgument`]'s.
struct TwoArguments {
    /// The fast step without fused multiply-add, and what follows it.
    separate: fn(f64, f64) -> f64,
    /// The fast step with fused multiply-add, and what follows it.
    fused: fn(f64, f64) -> f64,
    /// The function the runtime exports.
    exported: fn(f64, f64) -> f64,
    /// The accurate step.
    wide: fn(f64, f64) -> Wide,
    /// The function for two `f32`s, without and with fused multiply-add.
    single: [fn(f32, f32) -> f32; 2],
}

/// The ways the function `name` of one number is computed, or `None` for another name.
fn one_argument(name: &str) -> Option<OneArgument> {
    macro_rules! ways {
        ($module:ident, $function:ident, $wide:expr) => {
            OneArgument {
                separate: |x| $module::$function(Separate, x),
                fused: |x| $module::$function(Fused, x),
                exported: super::$function,
                wide: $wide,
                single: [
                    |x| single::$function(Separate, x),
                    |x| single::$function(Fused, x),
                ],
            }
        };
    }
    Some(match name {
        "sin" => ways!(trigonometry, sin, |x| {
            trigonometry::wide_sine_and_cosine(x).0
        }),
        "cos" => ways!(trigonometry, cos, |x| {
            trigonometry::wide_sine_and_cosine(x).1
        }),
        "tan" => ways!(tangent, tan, tangent::wide_tangent),
        "asin" => ways!(arcsine, asin, arcsine::wide_arcsine),
        "acos" => ways!(arcsine, acos, arcsine::wide_arccosine),
        "atan" => ways!(arctangent, atan, arctangent::wide_arctangent),
        "exp" => ways!(exponential, exp, exponential::wide_exp),
        "log" => ways!(logarithm, log, logarithm::wide_log),
        "log2" => ways!(logarithm, log2, logarithm::wide_log2),
        "log10" => ways!(logarithm, log10, logarithm::wide_log10),
        "sinh" => ways!(hyperbolic, sinh, hyperbolic::wide_sinh),
        "cosh" => ways!(hyperbolic, cosh, hyperbolic::wide_cosh),
        "tanh" => ways!(hyperbolic, tanh, hyperbolic::wide_tanh),
        "cbrt" => ways!(cube_root, cbrt, |x| cube_root::wide_root(x, x.cbrt())),
        _ => return None,
    })
}

/// The ways the function `name` of two numbers is computed, or `None` for another name.
fn two_arguments(name: &str) -> Option<TwoArguments> {
    macro_rules! ways {
        ($module:ident, $function:ident, $wide:expr) => {
            TwoArguments {
                separate: |x, y| $module::$function(Separate, x, y),
                fused: |x, y| $module::$function(Fused, x, y),
                exported: super::$function,
                wide: $wide,
                single: [
                    |x, y| single::$function(Separate, x, y),
                    |x, y| single::$function(Fused, x, y),
                ],
            }
        };
    }
    Some(match name {
        "atan2" => ways!(arctangent, atan2, |y, x| {
            arctangent::wide_angle(Wide::from_float(y), Wide::from_float(x))
        }),
        "pow" => ways!(power, pow, power::wide_power),
        "hypot" => ways!(hypotenuse, hypot, hypotenuse::wide_hypotenuse),
        _ => return None,
    })
}

/// The `f64` with the bits `text` in hexadecimal.
fn double(text: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(text, 16).expect("64 bits in hexadecimal"))
}

/// The `f32` with the bits `text` in hexadecimal.
fn narrow(text: &str) -> f32 {
    f32::from_bits(u32::from_str_radix(text, 16).expect("32 bits in hexadecimal"))
}

/// Whether two results have the same bits, every NaN counting as one value.
fn same(result: f64, expected: f64) -> bool {
    result.to_bits() == expected.to_bits() || (result.is_nan() && expected.is_nan())
}

/// The recorded lines whose name `belongs`, split at the spaces.
fn lines(belongs: impl Fn(&str) -> bool) -> impl Iterator<Item = Vec<&'static str>> {
    VALUES
        .lines()
        .map(|line| line.split(' ').collect::<Vec<_>>())
        .filter(move |line| belongs(line[0]))
}

/// The wrong results among `results`, each a way's name and its result, as text to show.
fn wrong(line: &[&str], expected: f64, results: &[(&str, f64)]) -> Vec<String> {
    results
        .iter()
        .filter(|(_, result)| !same(*result, expected))
        .map(|(way, result)| format!("{} {way}: {result:e}, not {expected:e}", line.join(" ")))
        .collect()
}

/// Both fast steps and the exported functions give the recorded floats, special values included.
#[test]
fn functions_are_correctly_rounded() {
    let mut failures = Vec::new();
    let mut checked = 0;
    for line in lines(|name| !name.ends_with("_f32")) {
        checked += 1;
        if let Some(function) = one_argument(line[0]) {
            let (x, expected) = (double(line[1]), double(line[2]));
            failures.extend(wrong(
                &line,
                expected,
                &[
                    ("separate", (function.separate)(x)),
                    ("fused", (function.fused)(x)),
                    ("exported", (function.exported)(x)),
                ],
            ));
        } else {
            let function = two_arguments(line[0]).expect("a function's name");
            let (x, y, expected) = (double(line[1]), double(line[2]), double(line[3]));
            failures.extend(wrong(
                &line,
                expected,
                &[
                    ("separate", (function.separate)(x, y)),
                    ("fused", (function.fused)(x, y)),
                    ("exported", (function.exported)(x, y)),
                ],
            ));
        }
    }
    assert!(checked > 3_000, "only {checked} values were read");
    assert_eq!(failures, Vec::<String>::new());
}

/// Whether the function `name` gives its result for `x` without any step, so that its accurate
/// step need not be right there: below `2**-27`, for an arcsine or arccosine of 1.0, and where a
/// hyperbolic tangent is 1.0.
fn answers_at_once(name: &str, x: f64) -> bool {
    let size = x.abs();
    match name {
        "log" | "log2" | "log10" => false,
        "asin" | "acos" => size < 1e-8 || size == 1.0,
        "tanh" => !(1e-8..20.0).contains(&size),
        _ => size < 1e-8,
    }
}

/// The accurate steps alone give the recorded floats wherever they are defined. The functions
/// reach them for so few arguments that their mistakes could hide. `hypot` is left out: it decides
/// in whole numbers, which its recorded middles reach, and uses the 128 bits only for an `f32`.
#[test]
fn accurate_steps_are_correctly_rounded() {
    let mut failures = Vec::new();
    for line in lines(|name| !name.ends_with("_f32") && name != "hypot") {
        let expected = double(line[line.len() - 1]);
        if !expected.is_finite() || expected == 0.0 {
            continue;
        }
        let x = double(line[1]);
        let result = if let Some(function) = one_argument(line[0]) {
            if answers_at_once(line[0], x) {
                continue;
            }
            (function.wide)(x)
        } else {
            let function = two_arguments(line[0]).expect("a function's name");
            let y = double(line[2]);
            let is_plain = x.is_finite() && y.is_finite() && x != 0.0 && y != 0.0;
            if !is_plain || (line[0] == "pow" && (x < 0.0 || x == 1.0)) {
                continue;
            }
            (function.wide)(x, y)
        };
        failures.extend(wrong(&line, expected, &[("wide", result.to_float())]));
    }
    assert_eq!(failures, Vec::<String>::new());
}

/// `x**-x` for `x = 1 - k * 2**-53` is a hair below `1 + k * 2**-53`, closer than the accurate
/// step can tell, so where that lies halfway between two floats it is the lower one (issue #2225).
#[test]
fn a_float_below_one_to_its_opposite_is_never_a_tie() {
    let unit = 2.0_f64.powi(-53);
    for k in (1..70_000_u32).chain([4_194_303, 8_388_605, 8_388_607]) {
        let x = 1.0 - f64::from(k) * unit;
        let expected = 1.0 + f64::from(k / 2) * 2.0 * unit;
        assert_eq!(super::pow(x, -x).to_bits(), expected.to_bits(), "{k}");
    }
}

/// A power with a tiny exponent can lie closer to halfway between 1.0 and the next float than 128
/// bits can tell. The expected values are MPFR's (issue #2253).
#[test]
fn a_power_beside_one_is_never_a_tie() {
    let cases = [
        (
            0x4129_7b40_0000_0000,
            0x3c62_c665_efd9_62b2,
            0x3ff0_0000_0000_0001,
        ),
        (
            0x4015_3000_0000_0000,
            0xbc83_31df_488f_1140,
            0x3fef_ffff_ffff_ffff,
        ),
        (
            0x3fe0_0800_0000_0000,
            0xbcc1_5c78_6d64_a165,
            0x3ff0_0000_0000_0001,
        ),
        (
            0x3fb2_ba50_0000_0000,
            0x3cb0_d32d_9a94_1277,
            0x3fef_ffff_ffff_fffb,
        ),
    ];
    for (x, y, expected) in cases {
        let power = super::pow(f64::from_bits(x), f64::from_bits(y));
        assert_eq!(power.to_bits(), expected, "{x:#x} to the power {y:#x}");
    }
}

/// The functions for an `f32` give the nearest `f32`, also where the nearest `f64` lies halfway.
#[test]
fn single_functions_are_correctly_rounded() {
    let mut failures = Vec::new();
    for line in lines(|name| name.ends_with("_f32")) {
        let name = line[0].trim_end_matches("_f32");
        let x = narrow(line[1]);
        let result = if let Some(function) = one_argument(name) {
            function.single.map(|way| way(x))
        } else {
            let function = two_arguments(name).expect("a function's name");
            function.single.map(|way| way(x, narrow(line[2])))
        };
        let expected = narrow(line[line.len() - 1]);
        failures.extend(wrong(
            &line,
            f64::from(expected),
            &[
                ("separate", f64::from(result[0])),
                ("fused", f64::from(result[1])),
            ],
        ));
    }
    assert_eq!(failures, Vec::<String>::new());
}

/// The sine and the cosine computed together are those computed apart.
#[test]
fn sine_and_cosine_together_match_each_alone() {
    for line in lines(|name| name == "sin" || name == "cos") {
        let x = double(line[1]);
        let expected = (super::sin(x), super::cos(x));
        for (sine, cosine) in [
            super::sin_and_cos(x),
            trigonometry::sine_and_cosine(Separate, x),
            trigonometry::sine_and_cosine(Fused, x),
        ] {
            assert!(same(sine, expected.0), "sine of {x:e}");
            assert!(same(cosine, expected.1), "cosine of {x:e}");
        }
    }
}

/// The first step of a sine and a cosine stays within its error bound, with and without fused
/// multiply-add: at random angles, and where the rest of the angle is as large as it gets and as
/// small. The error is measured against the accurate step, to 120 bits.
#[test]
fn the_first_step_of_a_sine_stays_within_its_error_bound() {
    /// The largest part of the bound that the errors of the sine and the cosine of `x` take.
    fn part(arithmetic: impl Arithmetic, x: f64) -> f64 {
        let Reduced { steps, remainder } = reduce(arithmetic, x);
        let rest = Rest::new(arithmetic, remainder);
        let (sine, cosine) = (SINES[steps], SINES[(steps + 64) & 255]);
        let (wide_sine, wide_cosine) = trigonometry::wide_sine_and_cosine(x);
        let error = |pair: Pair, exact: Wide| {
            let sum = Wide::from_float(pair.high).plus(Wide::from_float(pair.low));
            sum.plus(exact.negated()).to_float().abs() / rest.error
        };
        error(rest.sine_past(arithmetic, sine, cosine), wide_sine).max(error(
            rest.sine_past(arithmetic, cosine, sine.negated()),
            wide_cosine,
        ))
    }

    let mut angles = Vec::new();
    let mut fraction = 0.5_f64;
    for step in 0..20_000 {
        // The golden ratio's multiples spread evenly over every size of angle.
        fraction = (fraction + 0.618_033_988_749_894_9) % 1.0;
        angles.push((fraction * 20.0 - 4.0).exp2());
        let steps = f64::from(step * 133) + 1.0;
        for halves in [2.0 * steps, 2.0 * steps + 1.0] {
            let angle = halves * std::f64::consts::PI / 256.0;
            angles.extend([angle.next_down(), angle, angle.next_up()]);
        }
    }
    let largest = angles
        .into_iter()
        .filter(|&x| x < 65_536.0)
        .map(|x| part(Fused, x).max(part(Separate, x)))
        .fold(0.0, f64::max);
    assert!(largest < 1.0, "an error is {largest} of its bound");
    assert!(
        largest > 0.1,
        "the bound is loose: the largest error is {largest} of it"
    );
}

/// Ziv's test settles a pair only when both ends of its error round to one float.
#[test]
fn an_undecided_pair_is_not_settled() {
    let nearly_halfway = Pair {
        high: 1.0,
        low: f64::EPSILON / 2.0 - 1e-20,
    };
    assert_eq!(super::settled(nearly_halfway, 1e-21), Some(1.0));
    assert_eq!(super::settled(nearly_halfway, 1e-19), None);
}

/// A number of 128 bits rounds to the nearest float, ties to the even one, subnormals included,
/// and to an infinity past the largest.
#[test]
fn wide_numbers_round_to_the_nearest_float() {
    let units = |mantissa: u128, exponent| Wide::normalized(false, exponent, mantissa).to_float();
    let odd = (1 << 53) + 1;
    assert_eq!(units(odd, 0), 9_007_199_254_740_992.0);
    assert_eq!(units(odd + 2, 0), 9_007_199_254_740_996.0);
    assert_eq!(units((odd << 60) + 1, -60), 9_007_199_254_740_994.0);
    assert_eq!(units(1, -1075), 0.0);
    assert_eq!(units(3, -1075), 1e-323);
    assert_eq!(units((1 << 70) + 1, -1145), 5e-324);
    assert_eq!(units((1 << 54) - 1, 970), f64::INFINITY);
    assert_eq!(units((1 << 53) - 1, 971), f64::MAX);
}

/// Division and the square root undo multiplication to within a few of the 128 bits.
#[test]
fn wide_division_and_square_root_are_accurate() {
    for value in [1.0, 1.5, 3.0, 7.0, 0.1, 1e300, 1e-300] {
        let wide = Wide::from_float(value);
        let third = wide.over(Wide::from_float(3.0));
        let rest = third.times(Wide::from_float(3.0)).plus(wide.negated());
        assert!(rest.to_float().abs() <= value * 1e-36, "{value} / 3");
        let root = wide.square_root();
        let rest = root.times(root).plus(wide.negated());
        assert!(
            rest.to_float().abs() <= value * 1e-36,
            "square root of {value}"
        );
    }
}
