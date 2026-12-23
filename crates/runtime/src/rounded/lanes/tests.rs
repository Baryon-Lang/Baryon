//! Tests that a function of eight numbers gives the bits of the function of one, in every lane
//! and on every path.

use super::{Arguments, LANES, Two, cos, exp, finish, sin, sin_and_cos};
use crate::rounded;

/// The recorded arguments and results of the functions of one number.
const VALUES: &str = include_str!("../../../tests/fixtures/rounded/values.txt");

/// A function's name, the function of one number and the function of eight.
type Function = (
    &'static str,
    fn(f64) -> f64,
    fn(&mut [f64; LANES], Two, Two, Two, Two, u32),
);

/// The sines, or the cosines, of the function of eight numbers that gives both.
fn half<const COSINE: usize>(
    results: &mut [f64; LANES],
    first: Two,
    second: Two,
    third: Two,
    fourth: Two,
    needed: u32,
) {
    let mut pairs = [[0.0; 2]; LANES];
    sin_and_cos(&mut pairs, first, second, third, fourth, needed);
    *results = pairs.map(|pair| pair[COSINE]);
}

/// The functions to compare.
const FUNCTIONS: [Function; 5] = [
    ("exp", rounded::exp, exp),
    ("sin", rounded::sin, sin),
    ("cos", rounded::cos, cos),
    ("sin beside cos", rounded::sin, half::<0>),
    ("cos beside sin", rounded::cos, half::<1>),
];

/// Every lane needed.
const ALL: u32 = 0b1111_1111;

/// Eight floats as compiled code passes them.
fn registers(floats: [f64; LANES]) -> Arguments {
    #[allow(unsafe_code, reason = "plain floats are read as registers")]
    // SAFETY: the reverse of `spread`: the same size and layout, and any bits are a register.
    unsafe {
        std::mem::transmute::<[f64; LANES], Arguments>(floats)
    }
}

/// The next of a fixed sequence of random 64-bit numbers, `splitmix64`.
fn next(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut bits = *state;
    bits = (bits ^ (bits >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    bits = (bits ^ (bits >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    bits ^ (bits >> 31)
}

/// A random float between `-size` and `size`.
fn between(state: &mut u64, size: f64) -> f64 {
    let unit = f64::from_bits(0x3ff0_0000_0000_0000 | next(state) >> 12) - 1.5;
    2.0 * size * unit
}

/// Checks every function on `arguments`, eight at a time.
fn check(arguments: &[f64]) {
    for (name, one, eight) in FUNCTIONS {
        for group in arguments.chunks(LANES) {
            let mut floats = [0.0; LANES];
            floats[..group.len()].copy_from_slice(group);
            let [first, second, third, fourth] = registers(floats);
            let mut results = [0.0; LANES];
            eight(&mut results, first, second, third, fourth, ALL);
            for (x, result) in floats.into_iter().zip(results) {
                let expected = one(x);
                assert!(
                    result.to_bits() == expected.to_bits() || result.is_nan() && expected.is_nan(),
                    "{name}({x:e}) is {result:e} in a lane and {expected:e} alone"
                );
            }
        }
    }
}

/// The recorded arguments, which include those hardest to round, give the recorded results.
#[test]
fn recorded_arguments_give_the_bits_of_one_number() {
    let arguments: Vec<f64> = VALUES
        .lines()
        .filter_map(|line| line.split_whitespace().nth(1))
        .filter_map(|bits| u64::from_str_radix(bits, 16).ok())
        .map(f64::from_bits)
        .collect();
    assert!(arguments.len() > 1000, "only {} arguments", arguments.len());
    check(&arguments);
}

/// Both sides of every bound the lanes test, zeros, infinities and NaN, each in every lane beside
/// ordinary numbers.
#[test]
fn edges_give_the_bits_of_one_number_in_every_lane() {
    let bounds = [
        0.0,
        f64::from_bits(1),
        f64::MIN_POSITIVE,
        f64::EPSILON,
        2.0_f64.powi(-54),
        2.0_f64.powi(-25),
        2.0_f64.powi(16),
        707.0,
        708.396_418_532_264_1,
        709.782_712_893_384,
        745.133_219_101_941_1,
        1e22,
        f64::MAX,
        f64::INFINITY,
        f64::NAN,
    ];
    let mut arguments = Vec::new();
    for bound in bounds {
        for x in [bound.next_down(), bound, bound.next_up()] {
            for x in [x, -x] {
                for lane in 0..LANES {
                    let mut floats = [0.75; LANES];
                    floats[lane] = x;
                    arguments.extend(floats);
                }
            }
        }
    }
    check(&arguments);
}

/// Random arguments of ordinary sizes, where a lane falls back about once in a thousand, and
/// random bits, where most do.
#[test]
fn random_arguments_give_the_bits_of_one_number() {
    let mut state = 1;
    let mut arguments: Vec<f64> = (0..20_000)
        .map(|_| f64::from_bits(next(&mut state)))
        .collect();
    for size in [1e-6, 1.0, 10.0, 750.0, 70_000.0] {
        arguments.extend((0..20_000).map(|_| between(&mut state, size)));
    }
    check(&arguments);
}

/// `finish` computes exactly the lanes that are not marked, which is all of them on an x86-64
/// processor without AVX2.
#[test]
fn unsettled_lanes_are_computed_one_by_one() {
    let arguments = [0.0, 0.5, -1.0, 2.0, 1e-20, 700.0, f64::INFINITY, -800.0];
    for settled in [0, 0b1000_0001, 0b0101_1010, 0b1111_1110] {
        let mut results = [-1.0; LANES];
        finish(&mut results, registers(arguments), settled, rounded::exp);
        for (lane, (result, x)) in results.into_iter().zip(arguments).enumerate() {
            let expected = if settled >> lane & 1 == 1 {
                -1.0
            } else {
                rounded::exp(x)
            };
            assert_eq!(result.to_bits(), expected.to_bits(), "lane {lane}");
        }
    }
}

/// The lanes a caller needs are right beside others that hold a NaN or a number the lanes would
/// leave to the function of one.
#[test]
fn needed_lanes_are_right_whatever_the_others_hold() {
    let mut state = 2;
    for needed in 0..=ALL {
        let floats: [f64; LANES] = std::array::from_fn(|lane| {
            if needed >> lane & 1 == 1 {
                between(&mut state, 10.0)
            } else {
                f64::from_bits(next(&mut state))
            }
        });
        for (name, one, eight) in FUNCTIONS {
            let [first, second, third, fourth] = registers(floats);
            let mut results = [0.0; LANES];
            eight(&mut results, first, second, third, fourth, needed);
            for (lane, (x, result)) in floats.into_iter().zip(results).enumerate() {
                assert!(
                    needed >> lane & 1 == 0 || result.to_bits() == one(x).to_bits(),
                    "{name}({x:e}) is {result:e} in lane {lane} of those in {needed:#b}"
                );
            }
        }
    }
}
