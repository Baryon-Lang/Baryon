//! `optimize.curve_fit` (roadmap 3.20.2), built and run: four models fitted to data of three
//! sizes, with and without `sigma`, give `SciPy` 1.18.1's parameters to the last bit and its
//! covariance to ten digits. The models use `+ - * /` alone, which round alike on every
//! platform, and the fit is MINPACK's `lmdif` step for step. `SciPy` forms the covariance with
//! `OpenBLAS`, whose sums can differ from ours in the last bit or two, so the covariance is
//! compared in ten significant digits. The expected lines were printed by this script:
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
//!                   repr(float(p[1])),repr(float(p[-1])),f"{c[0,1]:.9e}")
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
        print(name, m, "sigma", popt[0], popt[1], popt[len(popt) - 1], f"{pcov[0, 1]:.9e}")
    else:
        popt, pcov = curve_fit(f, x, y, p0)
        print(name, m, "plain", popt[0], popt[1], popt[len(popt) - 1], f"{pcov[0, 1]:.9e}")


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
        "line 5 plain 2.013513514964626 -0.5173783801893965 -0.5173783801893965 -1.077501846e-03\n",
        "quadratic 5 plain 0.17999582110466245 -0.9488782120934564 1.8978626698893861 -2.608841374e-03\n",
        "rational 5 plain 1.9644699811028052 0.6855002475921717 0.6357398689616081 2.011220295e-02\n",
        "saturation 5 plain 2.991927139514189 1.6908520031526475 1.6908520031526475 9.603925054e-02\n",
        "line 5 sigma 2.039045743994411 -0.5439035306523156 -0.5439035306523156 -6.859895849e-04\n",
        "quadratic 5 sigma 0.16647012194246708 -0.9200930640723487 1.8891756713428376 -1.861817270e-03\n",
        "rational 5 sigma 2.0473886704298563 0.7357170405024396 0.6288270762495382 1.612874563e-02\n",
        "saturation 5 sigma 3.3208506612424555 2.010797877130338 2.010797877130338 1.902156276e-01\n",
        "line 12 plain 1.999999999930303 -0.494999999752941 -0.494999999752941 -1.669101574e-04\n",
        "quadratic 12 plain 0.28675539178962245 -1.1394721403722687 1.9574540636694142 -2.012144318e-04\n",
        "rational 12 plain 1.585079957917633 0.43562239441625605 0.6709911806932534 9.604077398e-04\n",
        "saturation 12 plain 2.9768578372598093 1.6487797720148925 1.6487797720148925 6.639342688e-03\n",
        "line 12 sigma 2.006503114569618 -0.5137341882311061 -0.5137341882311061 -1.696653495e-04\n",
        "quadratic 12 sigma 0.28722785667228234 -1.1404715055989945 1.9521150024114617 -2.000508983e-04\n",
        "rational 12 sigma 1.5863912951407044 0.4358396876833229 0.6638867630733285 9.333378709e-04\n",
        "saturation 12 sigma 3.0117237450129104 1.702145661546988 1.702145661546988 1.009251709e-02\n",
        "line 29 plain 2.0014512048753814 -0.4975352148999444 -0.4975352148999444 -2.193515825e-05\n",
        "quadratic 29 plain 0.30005997207403773 -1.1992000918246886 2.0036583431640014 -5.962305489e-06\n",
        "rational 29 plain 1.5029801765404287 0.40075614594776304 0.7015689463270922 6.482192568e-05\n",
        "saturation 29 plain 3.014815297937482 1.696867452620728 1.696867452620728 8.659243988e-04\n",
        "line 29 sigma 2.0027320736995438 -0.5046536214198838 -0.5046536214198838 -2.053601978e-05\n",
        "quadratic 29 sigma 0.29956668274896253 -1.1925368140706492 1.986928140304549 -5.035307861e-06\n",
        "rational 29 sigma 1.5138267067291926 0.4040770529161488 0.6851746349956678 5.636397732e-05\n",
        "saturation 29 sigma 3.0262538215621198 1.7184481002077847 1.7184481002077847 9.252032065e-04\n",
    );
    prints("curve-fit", CURVES, expected).unwrap();
}

/// The edge cases, each line what `SciPy` gives but for the last digit of the first
/// covariance, where `OpenBLAS` gives `0.0023081645077275468`.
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
        "1.9732965010917833 1.1270718230448968 0.002308164507727547 0.008176795463799673\n",
        "2.0 1.0 inf inf\n",
        "Optimal parameters not found: Number of calls to function has reached maxfev = 5.\n",
        "Optimal parameters not found: Improper input parameters.\n",
    );
    prints("curve-fit-edges", EDGES, expected).unwrap();
}

/// Calls whose data have the wrong length, each with the report it stops with, where `SciPy`
/// raises `ValueError` or `TypeError` (decision 0065 point 3).
const BAD_INPUT: [(&str, &str); 2] = [
    (
        "curve_fit(line, x, y, Array([1.0, 1.0]), Array([0.1, 0.2]))",
        "panic: assertion failed: len(sigma) == m, \"`sigma` has incorrect shape.\"\n  \
         --> <std>/optimize.byn:218:9\n",
    ),
    (
        "curve_fit(line, Array([1.0]), Array([2.0, 3.0]), Array([1.0, 1.0]))",
        "panic: assertion failed: len(fitted) == len(ydata), f\"the model gave {len(fitted)} \
         values for {len(ydata)}\"\n  --> <std>/optimize_lmdif.byn:42:5\n",
    ),
];

/// Each call of [`BAD_INPUT`] stops its program with status 101 and its report.
#[test]
fn data_of_the_wrong_length_panics() {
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
