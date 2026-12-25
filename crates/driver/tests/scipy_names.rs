//! The notes under the errors a script written for `SciPy` meets first: each says what to write in
//! Baryon (roadmap 3.20.16).

use driver::Session;

/// Checks a `main` with `body`, a line each, after `imports`, and returns the notes of its errors,
/// in order.
fn notes(imports: &str, body: &[&str]) -> Vec<String> {
    let mut program = format!(
        "{imports}\n\n\ndef bowl(x: Array[f64, 1]) -> f64:\n    return (x * x).sum()\n\n\n\
         def main() -> Raises[None, ValueError]:\n    start = Array([1.0, 2.0])\n"
    );
    for line in body {
        program.push_str("    ");
        program.push_str(line);
        program.push('\n');
    }
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", &program) {
        return vec![error.to_string()];
    }
    session
        .check()
        .iter()
        .flat_map(|diagnostic| {
            let text = diagnostics::render(diagnostic, &session).to_string();
            let note = |line: &str| {
                line.trim_start()
                    .strip_prefix("= note: ")
                    .map(str::to_owned)
            };
            text.lines().filter_map(note).collect::<Vec<_>>()
        })
        .collect()
}

/// A function or class with another name here, or whose work another does, one of each module, both
/// imported and read off the module.
#[test]
fn a_name_that_is_not_here_says_which_to_write() {
    let imports = "import integrate\nimport interpolate\nimport ndimage\nimport signal\n\
                   import spatial\nimport stats\nfrom optimize import Bounds, fmin";
    let body = [
        "print(fmin(bowl, start))",
        "box = Bounds(start, start)",
        "print(integrate.simps(start))",
        "print(interpolate.lagrange(start, start))",
        "print(signal.oaconvolve(start, start))",
        "print(signal.StateSpace(start, start, start, start))",
        "print(spatial.distance_matrix(start, start))",
        "print(stats.scoreatpercentile(start, 30.0))",
        "print(ndimage.fourier_uniform(start))",
    ];
    assert_eq!(
        notes(imports, &body),
        [
            "bounds are a tuple of the lowest and the highest values: `bounds=(Array([0.0, -0.5]), Array([1.0, 2.0]))`",
            "write `minimize(f, x0, method=\"Nelder-Mead\").x`",
            "it has a longer name: `simpson`",
            "write `BarycentricInterpolator(x, y)`, which keeps more digits",
            "write `fftconvolve(x, h)`",
            "a system is `TransferFunction(num, den)`; `num, den = zpk2tf(z, p, k)` makes the two from zeros and poles",
            "write `cdist(a, b)`, from `spatial.distance`",
            "write `quantile(x, 0.3)`, a part of 1 and not of 100",
            "write `uniform_filter(a, size=3)`",
        ]
    );
}

/// An option that `SciPy` takes in a dictionary, or under another name, on functions with one form
/// and with several.
#[test]
fn an_option_that_is_not_here_says_how_to_give_it() {
    let imports = "from optimize import minimize, minimize_scalar\nimport stats";
    let body = [
        "print(minimize(bowl, start, method=\"Nelder-Mead\", options=1).x)",
        "print(minimize(bowl, start, method=\"L-BFGS-B\", constraints=1).x)",
        "print(minimize_scalar(lambda v: v * v, options=1).x)",
        "print(stats.norm.stats(moments=\"mv\"))",
    ];
    assert_eq!(
        notes(imports, &body),
        [
            "each option is an argument of its own: `minimize(f, x0, method=\"Nelder-Mead\", xatol=1e-8)`",
            "constraints are functions that give an array: `ineq=` is kept at zero or above and `eq=` at zero, as in `minimize(f, x0, method=\"SLSQP\", ineq=at_least_zero)`",
            "each option is an argument of its own, such as `maxiter=100`",
            "`stats()` gives the mean and the variance",
        ]
    );
}
