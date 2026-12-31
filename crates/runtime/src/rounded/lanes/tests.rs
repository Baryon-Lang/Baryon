//! Tests that a function of eight numbers gives the bits of the function of one, in every lane
//! and on every path.

use super::{
    Arguments, LANES, Two, asin, atan, atan2, cos, exp, finish, finish_two, hypot, log, log2,
    log10, pow, sin, sin_and_cos,
};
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
const FUNCTIONS: [Function; 10] = [
    ("exp", rounded::exp, exp),
    ("log", rounded::log, log),
    ("log2", rounded::log2, log2),
    ("log10", rounded::log10, log10),
    ("sin", rounded::sin, sin),
    ("cos", rounded::cos, cos),
    ("asin", rounded::asin, asin),
    ("atan", rounded::atan, atan),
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

/// A random whole number from 0 to `end`, less 1.
fn below(state: &mut u64, end: u64) -> i32 {
    i32::try_from(next(state) % end).expect("a small number")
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
        2.0_f64.powi(-26),
        2.0_f64.powi(-25),
        0.5,
        1.0,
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

/// Checks `pow` on `pairs` of a base and an exponent, eight at a time.
fn check_powers(pairs: &[(f64, f64)]) {
    for group in pairs.chunks(LANES) {
        let mut bases = [0.75; LANES];
        let mut exponents = [0.25; LANES];
        for (lane, &(x, y)) in group.iter().enumerate() {
            (bases[lane], exponents[lane]) = (x, y);
        }
        let (x, y) = (registers(bases), registers(exponents));
        let mut results = [0.0; LANES];
        pow(
            &mut results,
            x[0],
            x[1],
            x[2],
            x[3],
            y[0],
            y[1],
            y[2],
            y[3],
            ALL,
        );
        for ((x, y), result) in bases.into_iter().zip(exponents).zip(results) {
            let expected = rounded::pow(x, y);
            assert!(
                result.to_bits() == expected.to_bits() || result.is_nan() && expected.is_nan(),
                "pow({x:e}, {y:e}) is {result:e} in a lane and {expected:e} alone"
            );
        }
    }
}

/// `pair` in each lane in turn, beside ordinary numbers.
fn in_every_lane(pair: (f64, f64)) -> impl Iterator<Item = (f64, f64)> {
    (0..LANES * LANES).map(move |place| {
        if place % (LANES + 1) == 0 {
            pair
        } else {
            (1.5, -2.25)
        }
    })
}

/// The recorded powers, hard cases among them, and powers so close to 1.0 that only MPFR told
/// their last digit (issues #2225 and #2253), in every lane.
#[test]
fn recorded_powers_give_the_bits_of_one_number_in_every_lane() {
    let bits = |bits: &str| f64::from_bits(u64::from_str_radix(bits, 16).expect("a float's bits"));
    let mut pairs: Vec<(f64, f64)> = VALUES
        .lines()
        .filter_map(|line| line.strip_prefix("pow "))
        .map(|line| {
            let mut words = line.split_whitespace().map(bits);
            (words.next().expect("x"), words.next().expect("y"))
        })
        .collect();
    assert!(pairs.len() > 900, "only {} pairs", pairs.len());
    pairs.extend(
        [
            (0x4129_7b40_0000_0000, 0x3c62_c665_efd9_62b2),
            (0x4015_3000_0000_0000, 0xbc83_31df_488f_1140),
            (0x3fe0_0800_0000_0000, 0xbcc1_5c78_6d64_a165),
            (0x3fb2_ba50_0000_0000, 0x3cb0_d32d_9a94_1277),
        ]
        .map(|(x, y)| (f64::from_bits(x), f64::from_bits(y))),
    );
    pairs.extend((1..200).map(|k| {
        let x = 1.0 - f64::from(k) * 2.0_f64.powi(-53);
        (x, -x)
    }));
    let everywhere: Vec<(f64, f64)> = pairs.into_iter().flat_map(in_every_lane).collect();
    check_powers(&everywhere);
}

/// Both sides of every bound the lanes test, zeros, infinities and NaN, each base with each
/// exponent.
#[test]
fn edges_of_powers_give_the_bits_of_one_number() {
    let around = |bounds: &[f64]| -> Vec<f64> {
        let near = |&x: &f64| [x.next_down(), x, x.next_up()];
        let sizes = bounds.iter().flat_map(near);
        sizes.flat_map(|x| [x, -x]).collect()
    };
    let bases = around(&[
        0.0,
        f64::from_bits(1),
        f64::MIN_POSITIVE,
        1.0e-9,
        0.5,
        1.0,
        2.0,
        3.0,
        f64::MAX,
        f64::INFINITY,
        f64::NAN,
    ]);
    let exponents = around(&[
        0.0,
        2.0_f64.powi(-65),
        2.0_f64.powi(-53),
        2.0_f64.powi(-30),
        0.25,
        0.5,
        1.0,
        2.0,
        3.0,
        644.0,
        1021.0,
        1022.0,
        1024.0,
        1074.0,
        2.0_f64.powi(53),
        2.0_f64.powi(65),
        f64::INFINITY,
        f64::NAN,
    ]);
    let pairs: Vec<(f64, f64)> = bases
        .iter()
        .flat_map(|&x| exponents.iter().map(move |&y| (x, y)))
        .collect();
    check_powers(&pairs);
}

/// Random powers of ordinary sizes, with exponents near zero, bases near 1.0, results near the
/// largest and the smallest floats, and random bits.
#[test]
fn random_powers_give_the_bits_of_one_number() {
    let mut state = 2;
    let mut pairs = Vec::new();
    for _ in 0..20_000 {
        let x = between(&mut state, 50.0).abs();
        let beside = 1.0 + between(&mut state, 1.0) * 2.0_f64.powi(-below(&mut state, 52));
        let small = between(&mut state, 1.0) * 2.0_f64.powi(-below(&mut state, 70));
        let limit = [1022.0, -1021.0, -1070.0][below(&mut state, 3).unsigned_abs() as usize];
        pairs.extend([
            (x, between(&mut state, 8.0)),
            (x, 0.25),
            (x, small),
            (beside, 1.0 / small),
            (beside, between(&mut state, 1000.0)),
            (x, (limit + between(&mut state, 3.0)) / x.log2()),
            (x.trunc(), f64::from(below(&mut state, 20))),
            (
                f64::from_bits(next(&mut state)),
                f64::from_bits(next(&mut state)),
            ),
        ]);
    }
    // Each kind of pair in each lane: the kinds come in eights too.
    pairs.push((2.0, 0.5));
    let shifted: Vec<(f64, f64)> = pairs.iter().copied().skip(3).collect();
    check_powers(&pairs);
    check_powers(&shifted);
}

/// Lanes with one whole exponent, which take the way of `whole_power`, and lanes where one exponent
/// differs from the others.
#[test]
fn whole_powers_give_the_bits_of_one_number() {
    let mut state = 11;
    let mut pairs = Vec::new();
    for count in (-17..=17).chain([2, 3, -6]) {
        for turn in 0..200 {
            let odd_one = usize::try_from(turn).expect("a small number") % (LANES + 1);
            for lane in 0..LANES {
                let x = match below(&mut state, 8) {
                    0 => f64::from_bits(next(&mut state)),
                    1 => f64::from(below(&mut state, 200_000_000)),
                    2 => between(&mut state, 1.0) * 2.0_f64.powi(-below(&mut state, 600)),
                    _ => between(&mut state, 50.0),
                };
                let other = f64::from(count + i32::from(lane == odd_one));
                pairs.push((x, other));
            }
        }
    }
    check_powers(&pairs);
}

/// `finish_two` computes exactly the lanes that are not marked.
#[test]
fn unsettled_powers_are_computed_one_by_one() {
    let bases = [0.0, 0.5, -1.0, 2.0, 1e-20, 700.0, f64::INFINITY, -800.0];
    let exponents = [2.0, -1.0, 3.0, 0.5, 4.0, 0.0, -1.0, 2.0];
    for settled in [0, 0b1000_0001, 0b0101_1010, 0b1111_1110] {
        let mut results = [-1.0; LANES];
        let (x, y) = (registers(bases), registers(exponents));
        finish_two(&mut results, x, y, settled, rounded::pow);
        for (lane, result) in results.into_iter().enumerate() {
            let expected = if settled >> lane & 1 == 1 {
                -1.0
            } else {
                rounded::pow(bases[lane], exponents[lane])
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
                    needed >> lane & 1 == 0
                        || result.to_bits() == one(x).to_bits()
                        || result.is_nan() && one(x).is_nan(),
                    "{name}({x:e}) is {result:e} in lane {lane} of those in {needed:#b}"
                );
            }
        }
    }
}

/// The powers a caller needs are right beside others of random bits.
#[test]
fn needed_powers_are_right_whatever_the_others_hold() {
    let mut state = 3;
    for needed in 0..=ALL {
        let mut random = |size: f64| -> [f64; LANES] {
            std::array::from_fn(|lane| {
                if needed >> lane & 1 == 1 {
                    between(&mut state, size).abs()
                } else {
                    f64::from_bits(next(&mut state))
                }
            })
        };
        let (bases, exponents) = (random(50.0), random(8.0));
        let (x, y) = (registers(bases), registers(exponents));
        let mut results = [0.0; LANES];
        pow(
            &mut results,
            x[0],
            x[1],
            x[2],
            x[3],
            y[0],
            y[1],
            y[2],
            y[3],
            needed,
        );
        for (lane, result) in results.into_iter().enumerate() {
            let (x, y) = (bases[lane], exponents[lane]);
            assert!(
                needed >> lane & 1 == 0 || result.to_bits() == rounded::pow(x, y).to_bits(),
                "pow({x:e}, {y:e}) is {result:e} in lane {lane} of those in {needed:#b}"
            );
        }
    }
}

/// Checks `atan2` and `hypot` on `points`, an ordinate and an abscissa each, eight at a time.
fn check_points(points: &[(f64, f64)]) {
    for group in points.chunks(LANES) {
        let mut ordinates = [0.75; LANES];
        let mut abscissas = [0.25; LANES];
        for (lane, &(y, x)) in group.iter().enumerate() {
            (ordinates[lane], abscissas[lane]) = (y, x);
        }
        let (y, x) = (registers(ordinates), registers(abscissas));
        let mut angles = [0.0; LANES];
        atan2(
            &mut angles,
            y[0],
            y[1],
            y[2],
            y[3],
            x[0],
            x[1],
            x[2],
            x[3],
            ALL,
        );
        let mut distances = [0.0; LANES];
        hypot(
            &mut distances,
            y[0],
            y[1],
            y[2],
            y[3],
            x[0],
            x[1],
            x[2],
            x[3],
            ALL,
        );
        for (lane, (y, x)) in ordinates.into_iter().zip(abscissas).enumerate() {
            for (name, result, expected) in [
                ("atan2", angles[lane], rounded::atan2(y, x)),
                ("hypot", distances[lane], rounded::hypot(y, x)),
            ] {
                assert!(
                    result.to_bits() == expected.to_bits() || result.is_nan() && expected.is_nan(),
                    "{name}({y:e}, {x:e}) is {result:e} in a lane and {expected:e} alone"
                );
            }
        }
    }
}

/// The recorded points and sides, hard cases among them, in all four quarters of the plane.
#[test]
fn recorded_points_give_the_bits_of_one_number() {
    let bits = |bits: &str| f64::from_bits(u64::from_str_radix(bits, 16).expect("a float's bits"));
    let points: Vec<(f64, f64)> = VALUES
        .lines()
        .filter_map(|line| line.strip_prefix("atan2 ").or(line.strip_prefix("hypot ")))
        .flat_map(|line| {
            let mut words = line.split_whitespace().map(bits);
            let (y, x) = (words.next().expect("y"), words.next().expect("x"));
            [(y, x), (-y, x), (y, -x), (-y, -x), (x, y)]
        })
        .collect();
    assert!(points.len() > 4000, "only {} points", points.len());
    check_points(&points);
}

/// Zeros of both signs, infinities, NaN, the ends of the floats and both sides of every bound the
/// lanes test, each with each and in every lane; and steps of 1/64 in the ratio, where the table's
/// entry changes.
#[test]
fn points_on_edges_give_the_bits_of_one_number_in_every_lane() {
    let bounds = [
        0.0,
        f64::from_bits(1),
        f64::MIN_POSITIVE,
        2.0_f64.powi(-800),
        2.0_f64.powi(-400),
        2.0_f64.powi(-53),
        2.0_f64.powi(-28),
        2.0_f64.powi(-27),
        1.0,
        2.0_f64.powi(28),
        2.0_f64.powi(53),
        2.0_f64.powi(500),
        2.0_f64.powi(900),
        f64::MAX,
        f64::INFINITY,
        f64::NAN,
    ];
    let edges: Vec<f64> = (bounds.into_iter())
        .flat_map(|bound| [bound.next_down(), bound, bound.next_up()])
        .flat_map(|bound| [bound, -bound])
        .collect();
    let mut points: Vec<(f64, f64)> = (edges.iter())
        .flat_map(|&y| edges.iter().map(move |&x| (y, x)))
        .flat_map(in_every_lane)
        .collect();
    for step in 0..=128 {
        let ratio = f64::from(step) / 128.0;
        for y in [ratio.next_down(), ratio, ratio.next_up()] {
            points.extend([(y, 1.0), (-y, 3.0), (1.0, -y), (-7.0, -y)]);
        }
    }
    check_points(&points);
}

/// Random points of ordinary sizes, near and far, and random bits.
#[test]
fn random_points_give_the_bits_of_one_number() {
    let mut state = 3;
    let mut points: Vec<(f64, f64)> = (0..20_000)
        .map(|_| {
            let y = f64::from_bits(next(&mut state));
            (y, f64::from_bits(next(&mut state)))
        })
        .collect();
    for (first, second) in [(1.0, 1.0), (1e-9, 1.0), (1.0, 1e-6), (1e150, 1e155)] {
        points.extend((0..50_000).map(|_| {
            let y = between(&mut state, first);
            (y, between(&mut state, second))
        }));
    }
    check_points(&points);
}
