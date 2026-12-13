//! The example programs in `docs/examples` built and run, each compared with what it prints, so
//! an example that builds today keeps building. Roadmap item 1.9.12 adds each example here as
//! lowering learns what it needs; `docs/reference/status.md` lists the ones still missing.

use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::Command;

/// Builds the program `text` as the `main.byn` of the package `name`, runs it, and checks that
/// it prints `expected`, nothing else, and exits with status 0.
///
/// # Errors
///
/// When writing the package or starting `baryon` or the program fails.
pub(super) fn prints(name: &str, text: &str, expected: &str) -> io::Result<()> {
    let directory = package(name, &[("main.byn", text)])?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output()?;
    assert_eq!(stderr(&ran), "");
    assert_eq!(String::from_utf8_lossy(&ran.stdout), expected);
    assert_eq!(ran.status.code(), Some(0));
    Ok(())
}

/// The 3D heat equation: a stencil in a `prange` loop, `copy()`, a swap by unpacking and
/// `sum()`. `NumPy`, running the same steps, prints the same total.
#[test]
fn heat_equation_builds_and_runs() {
    prints(
        "example-heat-equation",
        include_str!("../../../../docs/examples/heat_equation.byn"),
        "heat remaining after 100 steps: 1000.000000\n",
    )
    .unwrap();
}

/// A rod with a different boundary condition at each end: a union of structs passed as an
/// argument and taken apart by `match`. Python, running the same steps, prints the same numbers.
#[test]
fn rod_boundaries_builds_and_runs() {
    prints(
        "example-rod-boundaries",
        include_str!("../../../../docs/examples/rod_boundaries.byn"),
        "held at 100 and 0: mean 49.931500, ends 98.996621 and 0.996621\n\
         heated end, cooled end: mean 2.677841, ends 4.985044 and 0.477661\n\
         a ring: mean 2.000000, ends 2.000000 and 2.000000\n",
    )
    .unwrap();
}

/// A harmonic oscillator under leapfrog steps inside a context manager's `with` block, whose
/// `__exit__` reports the energy drift, then a `for` loop over an iterator of samples
/// (decision 0053). Python, running the same steps, prints the same numbers.
#[test]
fn energy_audit_builds_and_runs() {
    prints(
        "example-energy-audit",
        include_str!("../../../../docs/examples/energy_audit.byn"),
        "100 steps: relative energy drift -7.494e-04\n\
         x(10) = -0.836795\n\
         1000 steps: relative energy drift -7.400e-06\n\
         x(10) = -0.839049\n\
         largest error against cos(t): 3.299e-05\n",
    )
    .unwrap();
}

/// Unpacking a tuple, a tuple display and a `Fixed` vector; a copy that changes apart from its
/// original; and sums of a 2D array, an integer array, a `Fixed` vector and an empty array.
#[test]
fn unpacking_copy_and_sum_build_and_run() {
    let program = "\
Vec3 = Fixed[f64, (3,)]


def main():
    a = Array.zeros((2, 3))
    a[0, 0] = 1.0
    a[1, 2] = 4.5
    b = a.copy()
    b[0, 1] = 10.0
    print(a.sum(), b.sum())
    short = Array.ones((2,))
    a_row = Array.zeros((5,))
    short, a_row = a_row, short
    print(len(short), len(a_row))
    x, y = 3, 4.5
    print(x, y)
    p, q, r = Vec3(1.0, 2.0, 3.0)
    print(p, q, r, Vec3(1.0, 2.0, 3.0).sum())
    pair = (Array.fill((4,), 2), 7)
    twos, n = pair
    print(twos.sum(), n, Array.zeros((0,)).sum())
";
    prints(
        "unpacking-copy-sum",
        program,
        "5.5 15.5\n5 2\n3 4.5\n1.0 2.0 3.0 6.0\n8 7 0.0\n",
    )
    .unwrap();
}

/// `**` on floats, `**=`, and `dot` and `round` of a `Fixed` vector, through `llvm.pow` and
/// `llvm.roundeven`: ties round to even, so -1.25 gives -1.0 and 0.75 gives 1.0.
#[test]
fn powers_dot_and_round_build_and_run() {
    let program = "\
Vec3 = Fixed[f64, (3,)]


def main():
    v = Vec3(1.5, -2.5, 3.0)
    w = (v / 2.0).round()
    x = 2.0
    print(x ** 3, 2.0 ** 0.5, v.dot(v), w[0], w[1], w[2], Vec3(2.5, 3.5, -0.5).round()[0])
    x **= 2.0
    print(x)
";
    prints(
        "powers-dot-round",
        program,
        "8.0 1.4142135623730951 17.5 1.0 -1.0 2.0 2.0\n4.0\n",
    )
    .unwrap();
}

/// Lennard-Jones molecular dynamics: `Fixed` vector arithmetic, `dot`, `round`, a half-list
/// `prange` force loop that adds each pair into both atoms through `accumulate=`, and
/// `math.sqrt`. An independent `NumPy` run of the same steps prints the same energies, and the
/// total stays constant to four digits, the standard check of the integrator.
#[test]
fn lennard_jones_builds_and_runs() {
    prints(
        "example-lennard-jones",
        include_str!("../../../../docs/examples/lennard_jones.byn"),
        "\
step   50  kinetic    10.8151  potential -1991.7744  total -1980.9594  temperature 0.0141  rms speed 0.2055
step  100  kinetic     3.6545  potential -1984.6125  total -1980.9581  temperature 0.0048  rms speed 0.1195
step  150  kinetic     7.8174  potential -1988.7601  total -1980.9426  temperature 0.0102  rms speed 0.1747
step  200  kinetic     6.0588  potential -1987.0009  total -1980.9420  temperature 0.0079  rms speed 0.1538
",
    )
    .unwrap();
}

/// The `math` functions, called as `math.exp` and imported as `sqrt`, give the bits Python's
/// `math` module gives. An integer argument converts to `f64`, and an `f32` stays an `f32`.
#[test]
fn math_functions_build_and_run() {
    let program = "\
import math
from math import sqrt


def main():
    n = 2
    x: f32 = 2.0
    print(sqrt(n), math.exp(1.0), math.log(10), math.sin(0.5), math.cos(0.5))
    print(math.pow(2, 10), math.pow(x, 0.5), sqrt(x), math.log(0.0), math.sqrt(-1.0))
";
    prints(
        "math-functions",
        program,
        "1.4142135623730951 2.718281828459045 2.302585092994046 0.479425538604203 \
         0.8775825618903728\n1024.0 1.4142135 1.4142135 -inf nan\n",
    )
    .unwrap();
}

/// The built-in `round` gives an `int`, rounding ties to even as Python does, so 2.5 gives 2
/// and -0.5 gives 0. An integer is returned as it is.
#[test]
fn round_builds_and_runs() {
    let program = "\
def main():
    print(round(2.5), round(3.5), round(-0.5), round(-1.5), round(7), round(10.0 / 0.001))
";
    prints("round", program, "2 4 0 -2 7 10000\n").unwrap();
}

/// `a.sum()` of floats adds in `NumPy`'s pairwise tree, so it prints the bits `numpy.sum` gives:
/// the harmonic sum to 1000 is `7.485470860550345` both ways, where adding one element at a time
/// gives `7.485470860550343`. `f32` sums keep `f32` arithmetic, as `NumPy` does.
#[test]
fn float_sums_match_numpy() {
    let program = "\
def main():
    a = Array.zeros((1000,))
    b: Array[f32, 1] = Array.zeros((300,))
    for i in range(1000):
        a[i] = 1.0 / f64(i + 1)
    for i in range(300):
        b[i] = f32(1.0) / f32(i + 1)
    print(a.sum(), b.sum())
";
    prints("float-sums", program, "7.485470860550345 6.282665\n").unwrap();
}

/// The Lorenz system with fourth-order Runge-Kutta: a function passed as an argument, compiled
/// into one copy of the generic step per function (decision 0026), and `VectorSpace`
/// arithmetic on a `Fixed` vector. The trajectory is chaotic, so it amplifies any difference in
/// rounding; a `NumPy` run of the same steps in the same order prints the same digits.
#[test]
fn lorenz_rk4_builds_and_runs() {
    prints(
        "example-lorenz-rk4",
        include_str!("../../../../docs/examples/lorenz_rk4.byn"),
        "\
t =  10.0  x =   -4.9027  y =   -3.7439  z =   24.6909
t =  20.0  x =   13.7932  y =   12.9518  z =   34.9016
t =  30.0  x =    6.6853  y =    1.3161  z =   31.1718
t =  40.0  x =    5.2599  y =    1.7159  z =   28.1218
",
    )
    .unwrap();
}

/// Functions passed as arguments: by name, through a local that holds one, and to a generic
/// function. The LLVM backend refuses a call through a function value, so building at all shows
/// each call became a direct one.
#[test]
fn functions_as_arguments_build_and_run() {
    let program = "\
def square(x: f64) -> f64:
    return x * x


def cube(x: f64) -> f64:
    return x * x * x


def apply_twice(f: Callable[[f64], f64], x: f64) -> f64:
    return f(f(x))


def scaled[T: Float](f: Callable[[T], T], x: T, k: T) -> T:
    return k * f(x)


def main():
    g = cube
    print(apply_twice(square, 3.0), apply_twice(g, 2.0), scaled(square, 3.0, 0.5))
";
    prints("functions-as-arguments", program, "81.0 512.0 4.5\n").unwrap();
}

/// Two `Callable` parameters of one signature each call the function passed to them, not both
/// the first: the instances for `(square, half)` and `(half, square)` are distinct functions.
#[test]
fn callable_parameters_of_one_signature_stay_apart() {
    let program = "\
def square(x: f64) -> f64:
    return x * x


def half(x: f64) -> f64:
    return x / 2.0


def compose(f: Callable[[f64], f64], g: Callable[[f64], f64], x: f64) -> f64:
    return g(f(x))


def main():
    print(compose(square, half, 3.0), compose(half, square, 3.0))
";
    prints("callables-of-one-signature", program, "4.5 2.25\n").unwrap();
}

/// A `VectorSpace` function at a `Fixed` vector and at `f64`: scaling by an `f64` applies to
/// every element of the vector, as `NumPy` broadcasting does.
#[test]
fn vector_space_arithmetic_builds_and_runs() {
    let program = "\
Vec3 = Fixed[f64, (3,)]


def step[S: VectorSpace](state: S, h: f64) -> S:
    return state + h / 2 * state - state


def main():
    v = step(Vec3(1.0, 2.0, 3.0), 0.5)
    print(v[0], v[1], v[2], step(2.0, 0.5))
";
    prints("vector-space", program, "0.25 0.5 0.75 0.5\n").unwrap();
}

/// Conjugate gradient on the 5-point Laplacian of a 64 x 64 grid: a matrix built from lists in
/// compressed sparse row form, a struct method with a `prange` loop, and a function that can
/// raise. A `NumPy` run of the same steps converges after 142 iterations to the same value.
#[test]
fn conjugate_gradient_builds_and_runs() {
    prints(
        "example-conjugate-gradient",
        include_str!("../../../../docs/examples/conjugate_gradient.byn"),
        "converged; value at the centre: 311.078468\n",
    )
    .unwrap();
}

/// Monte Carlo pi: 1,024 chunks of a `prange` loop, each drawing from its own `Philox` stream.
/// `NumPy`, drawing from `Generator(Philox(key=2026).jumped(chunk))` for each chunk, counts the
/// same 80,420,174 hits, so the estimate matches to every digit, on any number of cores.
#[test]
fn monte_carlo_pi_builds_and_runs() {
    prints(
        "example-monte-carlo-pi",
        include_str!("../../../../docs/examples/monte_carlo_pi.byn"),
        "pi is about 3.141413 (error -0.000180, expected 0.000162)\n",
    )
    .unwrap();
}

/// `Philox` draws the floats `NumPy`'s `Generator(Philox(key=2026))` draws, across the end of
/// its first block of four, and stream 5 starts where `jumped(5)` does. The constants of `math`
/// print as Python prints them.
#[test]
fn philox_matches_numpy() {
    let program = "\
import math
from random import Philox


def main():
    generator = Philox(2026)
    print(generator.uniform(), generator.uniform(), generator.uniform(), generator.uniform())
    print(generator.uniform(), generator.uniform())
    fifth = Philox(2026, stream=5)
    print(fifth.uniform())
    print(math.pi, math.e, math.tau, math.inf, -math.inf, math.nan)
";
    prints(
        "philox",
        program,
        "0.422034180346073 0.34249750953111324 0.11181606179138992 0.956212079298963\n\
         0.5517286838670085 0.7040319383561433\n\
         0.1452474629941255\n\
         3.141592653589793 2.718281828459045 6.283185307179586 inf -inf nan\n",
    )
    .unwrap();
}

/// A negative seed panics where `Philox` is called, as `NumPy` rejects a negative key.
#[test]
fn a_negative_philox_seed_panics() {
    let directory = package(
        "philox-negative",
        &[(
            "main.byn",
            "from random import Philox\n\n\ndef main():\n    seed = -1\n    Philox(seed)\n",
        )],
    )
    .unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert_eq!(ran.status.code(), Some(101));
    assert_eq!(
        panic_report(&ran),
        "panic: a `Philox` seed and stream must not be negative\n  --> main.byn:6:5\n"
    );
}

/// A Kepler orbit stepped by leapfrog with a `Vec2` struct of the program's own, whose
/// operators are its methods (roadmap 3.34, decision 0081): the energy per unit mass of an
/// orbit with semi-major axis 1 is -1/2, and after one period the planet is back at its start
/// to the step's accuracy.
#[test]
fn kepler_orbit_builds_and_runs() {
    prints(
        "example-kepler-orbit",
        include_str!("../../../../docs/examples/kepler_orbit.byn"),
        "\
energy: -0.500000, largest drift 1.3e-07
angular momentum kept to 1e-12: True
distance from the start after one period: 5.6e-07
back at the start exactly: False
",
    )
    .unwrap();
}

/// The units example prints what the same program prints in `AstroPy` 8.0.3: a period in
/// millions of years from kiloparsecs and kilometres per second, a ratio whose units cancel,
/// and an array of periods (roadmap 3.35).
#[test]
fn galactic_year_builds_and_runs() {
    prints(
        "example-galactic-year",
        include_str!("../../../../docs/examples/galactic_year.byn"),
        "\
one galactic year: 216.2 Myr
orbits since the Sun formed: 21.1
distance travelled: 1089 kpc
[ 52.73519074 105.47038147 216.21428202 421.88152589] Myr
longest: 421.8815258876717 Myr at 16.0 kpc
",
    )
    .unwrap();
}

/// The constants example prints what the same program prints in `AstroPy` 8.0.2: the Sun's
/// surface gravity, escape speed, Schwarzschild radius, solar constant and temperature from
/// `astrobaryon.constants`, with a constant converted where a function names a unit
/// (roadmap 4.2.3.1).
#[test]
fn sun_by_numbers_builds_and_runs() {
    prints(
        "example-sun-by-numbers",
        include_str!("../../../../docs/examples/sun_by_numbers.byn"),
        "\
surface gravity: 274.2 m / s2
escape speed: 617.7 km / s
Schwarzschild radius: 2.953 km
solar constant: 1361.2 W / m2
sunlight takes 8.32 min to reach the Earth
surface temperature: 5772 K
brightest wavelength: 502 nm
Sun to Earth mass: 332946.07832806994
",
    )
    .unwrap();
}

/// The time example prints what the same program prints in `AstroPy` 8.0.2: four exposures
/// across the leap second at the end of 2016, the midpoint in TT and TDB, and a comparison and
/// a difference between scales (roadmap 4.2.2.2).
#[test]
fn leap_second_night_builds_and_runs() {
    prints(
        "example-leap-second-night",
        include_str!("../../../../docs/examples/leap_second_night.byn"),
        "\
start: 2016-12-31 23:59:00.000
end:   2017-01-01 00:00:59.000
elapsed: 120.00000000001876 s
midpoint: 2016-12-31 23:59:60.000
midpoint in TT:  2017-01-01 00:01:08.184
midpoint in TDB: 2017-01-01T00:01:08.184
midpoint MJD (UTC): 57753.99998842606
after the TT reference: True
reference to midpoint: -68.18399999998626 s
",
    )
    .unwrap();
}

/// The observing-list example prints what `AstroPy` 8.0.2 reads from the same two files: the
/// FITS table of five stars as a frame, then names looked up in it and in the `OpenNGC`
/// extract, a miss, and the angle between two of them (roadmap 4.2.4.4 and 4.2.5.1).
#[test]
fn observing_list_builds_and_runs() -> io::Result<()> {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let directory = package(
        "example-observing-list",
        &[(
            "main.byn",
            include_str!("../../../../docs/examples/observing_list.byn"),
        )],
    )?;
    std::fs::copy(
        format!("{root}/crates/driver/tests/fixtures/catalogs/bright.fits"),
        directory.join("bright.fits"),
    )?;
    std::fs::copy(
        format!("{root}/data/openngc/openngc.tsv"),
        directory.join("openngc.tsv"),
    )?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).current_dir(&directory).output()?;
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "     HIP      Name       RAdeg      DEdeg\n\
         0  32349    Sirius  101.287154 -16.716117\n\
         1  30438   Canopus   95.987958 -52.695661\n\
         2  69673  Arcturus  213.915300  19.182408\n\
         3  91262      Vega  279.234733  38.783689\n\
         4  24608   Capella   79.172329  45.997992\n\
         Vega         Vega      279.234733  38.783689  bright.fits\n\
         M57          NGC6720   283.395875  33.028583  openngc.tsv\n\
         Ring Nebula  NGC6720   283.395875  33.028583  openngc.tsv\n\
         m 13         NGC6205   250.423458  36.461306  openngc.tsv\n\
         Unable to find coordinates for name 'Albireo' in bright.fits, openngc.tsv\n\
         the Ring Nebula is 6.667 degrees from Vega\n"
    );
    assert_eq!(ran.status.code(), Some(0));
    Ok(())
}

/// The observing-sites example prints what `AstroPy` 8.0.2 prints for the same target and the
/// same published site coordinates: angles from text, places and heights, altitudes at
/// transit and a distance in kilometres (roadmap 4.2.4.1).
#[test]
fn observing_sites_builds_and_runs() {
    prints(
        "example-observing-sites",
        include_str!("../../../../docs/examples/observing_sites.byn"),
        "target: 5:35:17.3 -5:23:28\n\
         Cerro Tololo -70:48:23 -30d10m10.8s 2241.399999999809 m\n\
         \x20 altitude at transit: 65.22144999999999\n\
         gemini_south -70:44:12 -30d14m26.7s 2722.0000000001255 m\n\
         \x20 altitude at transit: 65.15036111111111\n\
         subaru -155:28:34 19d49m32.0s 4139.000000000389 m\n\
         \x20 altitude at transit: 64.78333333333333\n\
         Tololo to Pachón: 10.374468244349584 km\n",
    )
    .unwrap();
}
