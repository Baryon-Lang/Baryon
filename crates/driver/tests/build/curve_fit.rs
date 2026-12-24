//! `optimize.curve_fit` (roadmap 3.20.2), built and run: four models fitted to data of three
//! sizes, with and without `sigma`, give `SciPy` 1.18.1's parameters and covariance to the last
//! bit. The models use `+ - * /` alone, which round alike on every platform, and the fit is
//! MINPACK's `lmdif` step for step. `SciPy` forms the covariance with `OpenBLAS`, whose
//! fused multiply-adds the library takes in the same order (#1689). `OpenBLAS` picks its kernel
//! by processor: the lines were printed with its `SkylakeX` kernel, and its Haswell kernel gives
//! a different last bit in 3 of the 24 lines. `NumPy` was run with
//! `NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR"`, as for the fitters' fixture. The
//! expected lines were printed by this script:
//!
//! ```text
//! import numpy as np
//! from scipy.optimize import curve_fit
//! def line(x,a,b): return a*x+b
//! def quadratic(x,a,b,c): return (a*x+b)*x+c
//! def rational(x,a,b,c): return a*x*x/(1.0+b*x)+c
//! def saturation(x,a,b): return a*x/(b+x)
//! for m in (5,12,29):
//!     for w in (False,True):
//!         for name,f,t in (("line",line,[2.0,-0.5]),
//!                 ("quadratic",quadratic,[0.3,-1.2,2.0]),
//!                 ("rational",rational,[1.5,0.4,0.7]),("saturation",saturation,[3.0,1.7])):
//!             i=np.arange(m)
//!             x=0.25+0.37*i.astype(float)
//!             y=f(x,*t)+0.05*(((i*i*7)%11).astype(float)/5.0-1.0)
//!             s=0.05+0.01*((i*31)%7).astype(float)
//!             p,c=curve_fit(f,x,y,np.ones(len(t)),sigma=s if w else None)
//!             print(name,m,"sigma" if w else "plain",repr(float(p[0])),
//!                   repr(float(p[1])),repr(float(p[-1])),repr(float(c[0,0])),
//!                   repr(float(c[0,1])),repr(float(c[-1,-1])))
//! ```
//!
//! Then the edge cases: `absolute_sigma`, a covariance that cannot be estimated, the errors
//! `SciPy` raises when the fit stops, and the panics for data of the wrong length.

use super::examples::prints;
use super::{baryon_build, package, panic_report, stderr};
use std::process::Command;

/// The program the expected lines come from, the script's steps in Baryon.
const CURVES: &str = r#"from optimize import curve_fit


def line(x: Array[f64, 1], p: Array[f64, 1]) -> Array[f64, 1]:
    return p[0] * x + p[1]


def quadratic(x: Array[f64, 1], p: Array[f64, 1]) -> Array[f64, 1]:
    return (p[0] * x + p[1]) * x + p[2]


def rational(x: Array[f64, 1], p: Array[f64, 1]) -> Array[f64, 1]:
    return p[0] * x * x / (1.0 + p[1] * x) + p[2]


def saturation(x: Array[f64, 1], p: Array[f64, 1]) -> Array[f64, 1]:
    return p[0] * x / (p[1] + x)


def row(
    name: str,
    f: Callable[[Array[f64, 1], Array[f64, 1]], Array[f64, 1]],
    truth: Array[f64, 1],
    m: int,
    weighted: bool,
) -> Raises[None, RuntimeError]:
    x: Array[f64, 1] = Array.zeros(m)
    noise: Array[f64, 1] = Array.zeros(m)
    sigma: Array[f64, 1] = Array.zeros(m)
    for i in range(m):
        x[i] = 0.25 + 0.37 * f64(i)
        noise[i] = 0.05 * (f64((i * i * 7) % 11) / 5.0 - 1.0)
        sigma[i] = 0.05 + 0.01 * f64((i * 31) % 7)
    y = f(x, truth) + noise
    p0: Array[f64, 1] = Array.zeros(len(truth))
    for j in range(len(truth)):
        p0[j] = 1.0
    if weighted:
        popt, pcov = curve_fit(f, x, y, p0, sigma=sigma)
        k = len(popt) - 1
        print(name, m, "sigma", popt[0], popt[1], popt[k], pcov[0, 0], pcov[0, 1], pcov[k, k])
    else:
        popt, pcov = curve_fit(f, x, y, p0)
        k = len(popt) - 1
        print(name, m, "plain", popt[0], popt[1], popt[k], pcov[0, 0], pcov[0, 1], pcov[k, k])


def main() -> Raises[None, RuntimeError]:
    for m in [5, 12, 29]:
        for weighted in [False, True]:
            row("line", line, Array([2.0, -0.5]), m, weighted)
            row("quadratic", quadratic, Array([0.3, -1.2, 2.0]), m, weighted)
            row("rational", rational, Array([1.5, 0.4, 0.7]), m, weighted)
            row("saturation", saturation, Array([3.0, 1.7]), m, weighted)
"#;

/// [`CURVES`] prints what `SciPy` prints.
#[test]
fn fits_give_scipys_bits() {
    let expected = concat!(
        "line 5 plain 2.013513514964626 -0.5173783801893965 -0.5173783801893965",
        " 0.0010883856890704419 -0.0010775018461092144 0.001364726843682291\n",
        "quadratic 5 plain 0.17999582110466245 -0.9488782120934564 1.8978626698893861",
        " 0.0013175966648341323 -0.002608841373668297 0.0009739438789952752\n",
        "rational 5 plain 1.9644699811028052 0.6855002475921717 0.6357398689616081",
        " 0.03289765248743147 0.020112202951111335 0.0005888785903936842\n",
        "saturation 5 plain 2.991927139514189 1.6908520031526475 1.6908520031526475",
        " 0.09982339460429866 0.09603925053907449 0.0946298395630964\n",
        "line 5 sigma 2.039045743994411 -0.5439035306523156 -0.5439035306523156",
        " 0.0008870442701226223 -0.0006859895849318047 0.0007928304905518983\n",
        "quadratic 5 sigma 0.16647012194246708 -0.9200930640723487 1.8891756713428376",
        " 0.0010321639256136452 -0.0018618172698535796 0.0003826473184510377\n",
        "rational 5 sigma 2.0473886704298563 0.7357170405024396 0.6288270762495382",
        " 0.025226213969363302 0.01612874562521664 0.00020960187988524343\n",
        "saturation 5 sigma 3.3208506612424555 2.010797877130338 2.010797877130338",
        " 0.20138730256835657 0.19021562760606475 0.1839335617669383\n",
        "line 12 plain 1.999999999930303 -0.494999999752941 -0.494999999752941",
        " 7.30460217531788e-05 -0.00016691015735347453 0.0005005563658635305\n",
        "quadratic 12 plain 0.28675539178962245 -1.1394721403722687 1.9574540636694142",
        " 4.4029416108759355e-05 -0.00020121443178199223 0.0009529163081586291\n",
        "rational 12 plain 1.585079957917633 0.43562239441625605 0.6709911806932534",
        " 0.002345261414447963 0.0009604077397703418 0.0006747553892994036\n",
        "saturation 12 plain 2.9768578372598093 1.6487797720148925 1.6487797720148925",
        " 0.004949590720187717 0.006639342688067151 0.009626015737513857\n",
        "line 12 sigma 2.006503114569618 -0.5137341882311061 -0.5137341882311061",
        " 8.10296202034308e-05 -0.00016966534952199522 0.00048772882430849596\n",
        "quadratic 12 sigma 0.28722785667228234 -1.1404715055989945 1.9521150024114617",
        " 4.818595878355151e-05 -0.00020005089827968765 0.0007382986038082183\n",
        "rational 12 sigma 1.5863912951407044 0.4358396876833229 0.6638867630733285",
        " 0.0022108929626281177 0.0009333378709349031 0.0005348069793446009\n",
        "saturation 12 sigma 3.0117237450129104 1.702145661546988 1.702145661546988",
        " 0.007526061925070371 0.01009251709072099 0.014480335057053964\n",
        "line 29 plain 2.0014512048753814 -0.4975352148999444 -0.4975352148999444",
        " 4.039624051661353e-06 -2.1935158247756156e-05 0.00015781963431207732\n",
        "quadratic 29 plain 0.30005997207403773 -1.1992000918246886 2.0036583431640014",
        " 5.49015235839298e-07 -5.962305489489143e-06 0.00038130540916482954\n",
        "rational 29 plain 1.5029801765404287 0.40075614594776304 0.7015689463270922",
        " 0.00020187042531433444 6.482192568285626e-05 0.00037132701403199943\n",
        "saturation 29 plain 3.014815297937482 1.696867452620728 1.696867452620728",
        " 0.00043638771796007626 0.0008659243987564008 0.0020765146332738073\n",
        "line 29 sigma 2.0027320736995438 -0.5046536214198838 -0.5046536214198838",
        " 3.753852473215274e-06 -2.053601978344351e-05 0.0001512918833587269\n",
        "quadratic 29 sigma 0.29956668274896253 -1.1925368140706492 1.986928140304549",
        " 4.6117819170132693e-07 -5.035307861452787e-06 0.0003287485882006808\n",
        "rational 29 sigma 1.5138267067291926 0.4040770529161488 0.6851746349956678",
        " 0.00017574545935483563 5.636397732195483e-05 0.0003175207311890457\n",
        "saturation 29 sigma 3.0262538215621198 1.7184481002077847 1.7184481002077847",
        " 0.00045511329751482266 0.0009252032064612407 0.002264129884049705\n",
    );
    prints("curve-fit", CURVES, expected).unwrap();
}

/// The edge cases, each line what `SciPy` gives.
const EDGES: &str = r"from optimize import curve_fit


def line(x: Array[f64, 1], p: Array[f64, 1]) -> Array[f64, 1]:
    return p[0] * x + p[1]


def rational(x: Array[f64, 1], p: Array[f64, 1]) -> Array[f64, 1]:
    return p[0] * x * x / (1.0 + p[1] * x) + p[2]


def main() -> None:
    x = Array([0.0, 1.0, 2.0, 3.0, 4.0])
    y = Array([1.1, 2.9, 5.2, 7.1, 8.8])
    sigma = Array([0.1, 0.2, 0.1, 0.3, 0.2])
    try:
        popt, pcov = curve_fit(line, x, y, Array([1.0, 1.0]), sigma, True)
        print(popt[0], popt[1], pcov[0, 0], pcov[1, 1])
        popt, pcov = curve_fit(line, Array([0.0, 1.0]), Array([1.0, 3.0]), Array([1.0, 1.0]))
        print(popt[0], popt[1], pcov[0, 0], pcov[1, 0])
        curve_fit(rational, x, y, Array([1.0, 0.5, 0.0]), maxfev=5)
    except RuntimeError as error:
        print(error.message)
    try:
        curve_fit(line, x, y, Array([1.0, 1.0]), ftol=-1.0)
    except RuntimeError as error:
        print(error.message)
";

/// [`EDGES`]: `absolute_sigma` leaves the covariance unscaled, as many points as parameters
/// give a covariance of infinities, and a fit that stops early or cannot start raises
/// `RuntimeError` with `SciPy`'s message.
#[test]
fn edges_follow_scipy() {
    let expected = concat!(
        "1.9732965010917833 1.1270718230448968 0.0023081645077275468 0.008176795463799673\n",
        "2.0 1.0 inf inf\n",
        "Optimal parameters not found: Number of calls to function has reached maxfev = 5.\n",
        "Optimal parameters not found: Improper input parameters.\n",
    );
    prints("curve-fit-edges", EDGES, expected).unwrap();
}

/// Calls whose data have the wrong length, or a NaN or infinite point, which gave `p0` back as
/// the answer (roadmap 1.9.2037, issue #1938), each with the report it stops with, where `SciPy`
/// raises `ValueError` or `TypeError` (decision 0065 point 3).
const BAD_INPUT: [(&str, &str); 5] = [
    (
        "curve_fit(lambda x, a, b: a * x + b, x, y, p0=Array([1.0]))",
        "panic: assertion failed: `p0` holds 1 values and the model takes 2\n  \
         --> <std>/optimize_curve_fit.byn:511:5\n",
    ),
    (
        "curve_fit(line, x, y, Array([1.0, 1.0]), Array([0.1, 0.2]))",
        "panic: assertion failed: `sigma` has incorrect shape.\n  \
         --> <std>/optimize_curve_fit.byn:534:9\n",
    ),
    (
        "curve_fit(line, Array([1.0]), Array([2.0, 3.0]), Array([1.0, 1.0]))",
        "panic: assertion failed: the model gave 1 \
         values for 2\n  --> <std>/optimize_lmdif.byn:29:5\n",
    ),
    (
        "curve_fit(line, x, Array([1.0, 2.9, 1e308 * 10.0 - 1e308 * 10.0, 7.1, 8.8]), Array([1.0, 1.0]))",
        "panic: assertion failed: array must not contain infs or NaNs\n  \
         --> <std>/optimize_curve_fit.byn:531:5\n",
    ),
    (
        "curve_fit(line, Array([0.0, 1.0, 1e308 * 10.0, 3.0, 4.0]), y, Array([1.0, 1.0]))",
        "panic: assertion failed: array must not contain infs or NaNs\n  \
         --> <std>/optimize_curve_fit.byn:531:5\n",
    ),
];

/// Each call of [`BAD_INPUT`] stops its program with status 101 and its report.
#[test]
fn unusable_data_panics() {
    let header = EDGES
        .split("    try:")
        .next()
        .unwrap_or(EDGES)
        .replace("-> None:", "-> Raises[None, RuntimeError]:");
    for (index, (call, report)) in BAD_INPUT.iter().enumerate() {
        let program = format!("{header}    popt, _ = {call}\n    print(popt[0])\n");
        let directory = package(
            &format!("curve-fit-panic-{index}"),
            &[("main.byn", &program)],
        )
        .unwrap();
        let (output, executable) = baryon_build(&directory).unwrap();
        assert!(output.status.success(), "{}", stderr(&output));
        let run = Command::new(&executable).output().unwrap();
        assert_eq!(run.status.code(), Some(101), "{call}");
        assert_eq!(panic_report(&run), *report, "{call}");
    }
}

/// A negative `maxfev` is the default, 200 (n + 1) calls, as in `SciPy`; it was passed on to
/// MINPACK, which refuses it (roadmap 1.9.1394, Neon's issue #2037).
#[test]
fn a_negative_maxfev_is_the_default() {
    let program = "\
from optimize import curve_fit


def scaled(x: Array[f64, 1], p: Array[f64, 1]) -> Array[f64, 1]:
    return p[0] * x


def main() -> Raises[None, RuntimeError]:
    x = Array([1.0, 2.0])
    popt, pcov = curve_fit(scaled, x, Array([2.0, 4.0]), Array([1.0]), maxfev=-5)
    print(popt[0], pcov[0, 0])
";
    let directory = package("curve-fit-negative-maxfev", &[("main.byn", program)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&executable).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&run.stdout), "2.0 0.0\n");
}

/// A model of separate parameters takes the steps of the same model of one array, to the bit, also
/// as a `lambda` that indexes its array: only the overload with an array lets it. For one parameter
/// `p0` tells the two forms apart.
#[test]
fn both_ways_to_write_a_model_give_the_same_bits() {
    let program = "\
from optimize import curve_fit


def spread(x: Array[f64, 1], a: f64, b: f64, c: f64) -> Array[f64, 1]:
    return a * x * x / (1.0 + b * x) + c


def packed(x: Array[f64, 1], p: Array[f64, 1]) -> Array[f64, 1]:
    return p[0] * x * x / (1.0 + p[1] * x) + p[2]


def main() -> Raises[None, RuntimeError]:
    x = Array.linspace(0.25, 6.0, 30)
    y = spread(x, 1.5, 0.4, 0.7) + 0.05 * (x - 3.0) * (x - 1.0) * (x - 5.0)
    one, spread_covariance = curve_fit(spread, x, y)
    other, packed_covariance = curve_fit(packed, x, y, Array([1.0, 1.0, 1.0]))
    print((one == other).all(), (spread_covariance == packed_covariance).all())
    third, _ = curve_fit(
        lambda x, p: p[0] * x * x / (1.0 + p[1] * x) + p[2], x, y, Array([1.0, 1.0, 1.0])
    )
    print((one == third).all())
    packed_slope, _ = curve_fit(lambda x, a: a * x, x, y, p0=Array([1.0]))
    slope, _ = curve_fit(lambda x, a: a * x, x, y, p0=1.0)
    print((packed_slope == slope).all())
";
    prints("curve-fit-both-ways", program, "True True\nTrue\nTrue\n").unwrap();
}

/// The first guess written as a list, as `SciPy`'s scripts have it, gives the bits of the same guess
/// in an array, for two to six parameters, with and without bounds, by place and by name (roadmap
/// 3.20.20).
#[test]
fn a_guess_in_a_list_is_one_in_an_array() {
    let program = "\
from math import exp, sin
from optimize import curve_fit


def main() -> Raises[None, RuntimeError | ValueError]:
    x = Array.linspace(0.0, 5.0, 40)
    y = 2.5 * exp(-1.3 * x) + 0.5 + 0.01 * sin(9.0 * x)
    fit, spread = curve_fit(lambda x, a, b, c: a * exp(-b * x) + c, x, y, p0=[10, 2, 0])
    same, wide = curve_fit(
        lambda x, a, b, c: a * exp(-b * x) + c, x, y, p0=Array([10.0, 2.0, 0.0])
    )
    print((fit == same).all(), (spread == wide).all())
    guess = [2.0, 1.0]
    two, _ = curve_fit(lambda x, a, b: a * exp(-b * x), x, y, guess)
    same, _ = curve_fit(lambda x, a, b: a * exp(-b * x), x, y, Array(guess))
    print((two == same).all(), guess)
    four, _ = curve_fit(
        lambda x, a, b, c, d: a * exp(-b * x) + c + d * x, x, y, [2.0, 1, 0, -0]
    )
    same, _ = curve_fit(
        lambda x, a, b, c, d: a * exp(-b * x) + c + d * x, x, y, Array([2.0, 1.0, 0.0, 0.0])
    )
    print((four == same).all())
    five, _ = curve_fit(
        lambda x, a, b, c, d, e: a * exp(-b * x) + c + d * x + e * x * x, x, y, [2, 1, 0, 0, 0]
    )
    same, _ = curve_fit(
        lambda x, a, b, c, d, e: a * exp(-b * x) + c + d * x + e * x * x,
        x,
        y,
        Array([2.0, 1.0, 0.0, 0.0, 0.0]),
    )
    print((five == same).all())
    six, _ = curve_fit(
        lambda x, a, b, c, d, e, f: a * exp(-b * x) + c + d * x + e * sin(f * x),
        x,
        y,
        [2, 1, 0, 0, 1, 9],
        maxfev=5000,
    )
    same, _ = curve_fit(
        lambda x, a, b, c, d, e, f: a * exp(-b * x) + c + d * x + e * sin(f * x),
        x,
        y,
        Array([2.0, 1.0, 0.0, 0.0, 1.0, 9.0]),
        maxfev=5000,
    )
    print((six == same).all())
    limits = (Array([0.0, 0.0, 0.6]), Array([5.0, 5.0, 5.0]))
    held, _ = curve_fit(
        lambda x, a, b, c: a * exp(-b * x) + c, x, y, p0=[2, 1, 1], bounds=limits
    )
    same, _ = curve_fit(
        lambda x, a, b, c: a * exp(-b * x) + c,
        x,
        y,
        p0=Array([2.0, 1.0, 1.0]),
        bounds=limits,
    )
    print((held == same).all(), held[2] >= 0.6)
";
    prints(
        "curve-fit-list-guess",
        program,
        "True True\nTrue [2.0, 1.0]\nTrue\nTrue\nTrue\nTrue True\n",
    )
    .unwrap();
}
