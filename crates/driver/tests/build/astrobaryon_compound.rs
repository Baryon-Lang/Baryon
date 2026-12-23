//! `AstroBaryon`'s compound models, `CompoundModel1D` and `CompoundModel2D` of
//! `astrobaryon.modeling.models` and `astrobaryon.modeling.fix_inputs` (roadmap 4.2.7.5), against
//! the values and derivatives `AstroPy` 8.0.3 recorded in `tests/fixtures/astrobaryon_compound/`,
//! their names and parameters, and compounds fitted.
//! A compound joins its models' values point by point as `NumPy` does, so its values are
//! `AstroPy`'s to the last bit where its models' are.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// How far a value may stray from `AstroPy`'s, relative to the larger of the value and the
/// case's largest value: 0, every bit, on Linux, and elsewhere 1e-14, the bound the chief
/// designer approved for the platform's last-bit differences in its maths functions
/// (2026-12-13).
fn tolerance() -> &'static str {
    if cfg!(target_os = "linux") {
        "0\n"
    } else {
        "1e-14\n"
    }
}

/// Builds the program `program` of `tests/fixtures/astrobaryon_compound/`, runs it beside the
/// recorded cases `cases` and [`tolerance`], and checks that it prints `done`.
fn matches_recorded(name: &str, program: &str, cases: &str) -> io::Result<()> {
    let directory = package(name, &[("main.byn", program)])?;
    let fixtures =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/astrobaryon_compound");
    fs::copy(fixtures.join(cases), directory.join(cases))?;
    fs::write(directory.join("tolerance.txt"), tolerance())?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// Compounds of up to six models joined by every operator give `AstroPy`'s values and
/// derivatives in the recorded cases, and None where `AstroPy` gives no derivatives: on Linux
/// to the last bit and elsewhere to [`tolerance`].
#[test]
fn compound_models_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/astrobaryon_compound/compound.byn");
    matches_recorded("astrobaryon-compound", program, "compound.txt")
}

/// Compounds of one-input and two-input models, joined by the operators, `|` and `fix_inputs`
/// at any depth, give `AstroPy`'s values, names and derivatives in the recorded cases, as
/// [`compound_models_match_astropy`] checks them.
#[test]
fn nested_compounds_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/astrobaryon_compound/nested.byn");
    matches_recorded("astrobaryon-nested", program, "nested.txt")
}

/// `LevMarLSQFitter` fits a compound of images and one through `|` to `AstroPy`'s last bit and
/// `TRFLSQFitter` within its stopping tolerance, and both fit a compound of `fix_inputs`, which
/// `AstroPy` refuses. On Linux alone, as [`compound_models_fit_as_astropy`].
#[test]
fn nested_compounds_fit_as_astropy() -> io::Result<()> {
    if !cfg!(target_os = "linux") {
        return Ok(());
    }
    prints(
        "astrobaryon-nested-fits",
        include_str!("../fixtures/astrobaryon_compound/nested_fits.byn"),
        include_str!("../fixtures/astrobaryon_compound/nested_fits.txt"),
    )
}

/// `fix_inputs`'s results and errors, the parts of a nested compound, and the inverses of the
/// one-step models. The last line asks for the part `fix_inputs` holds, which is no model.
const NESTED: &str = r#"from astrobaryon.modeling import fix_inputs
from astrobaryon.modeling.models import (
    Const1D, Const2D, Gaussian1D, Gaussian2D, Multiply, Scale, Shift, Submodel,
)


def show(leaf: Submodel):
    match leaf:
        case Gaussian2D() as star:
            print("star", star.x_mean.value)
        case Scale() as scale:
            print("scale", scale.factor.value)
        case _:
            print("another model")


def cut(values: dict[str, f64]):
    """Prints a star cut at `values`, or why it cannot be."""
    try:
        print(fix_inputs(Gaussian2D(2.0, 5.0, 6.0), values)(5.0))
    except ValueError as error:
        print("ValueError", error.message)


def main() -> Raises[None, KeyError | ValueError]:
    cut({"x": 5.0})
    cut({"y": 6.0})
    cut({"z": 1.0})
    cut({"x": 5.0, "y": 6.0})
    cut({})
    model = fix_inputs(Const2D(1.0) + Gaussian2D(2.0, 5.0, 6.0), {"y": 6.0}) | Scale(3.0)
    print(model.param_names, model.n_submodels, model(5.0))
    show(model.submodel(1))
    show(model.submodel(3))
    show(model.submodel(0))
    model.set_value("factor_3", 0.5)
    print(model(5.0))
    show(model.submodel(3))
    back = Shift(2.0).inverse
    less = Scale(4.0).inverse
    part = Multiply(4.0).inverse
    print(back(8.0), less(8.0), part(8.0))
    before = Shift(-5.0) | (Gaussian1D(1.0, 0.0, 1.0) + Const1D(0.5)) | Scale(2.0)
    print(before.param_names, before(5.0))
    show(model.submodel(2))
"#;

/// [`NESTED`] prints what `AstroPy` gives, with `AstroPy`'s message for an unknown input, and
/// stops at its last line.
#[test]
fn nested_compounds_have_astropy_s_parts() -> io::Result<()> {
    let directory = package("astrobaryon-nested-parts", &[("main.byn", NESTED)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "1.2130613194252668\n\
         2.0\n\
         ValueError Substitution key string not among possible input choices.\n\
         ValueError fix_inputs holds one of the inputs 'x' and 'y'.\n\
         ValueError fix_inputs holds one of the inputs 'x' and 'y'.\n\
         ['amplitude_0', 'amplitude_1', 'x_mean_1', 'y_mean_1', 'x_stddev_1', 'y_stddev_1', \
         'theta_1', 'factor_3'] 4 9.0\n\
         star 5.0\n\
         scale 3.0\n\
         another model\n\
         1.5\n\
         scale 0.5\n\
         6.0 2.0 2.0\n\
         ['offset_0', 'amplitude_1', 'mean_1', 'stddev_1', 'amplitude_2', 'factor_3'] 3.0\n",
    );
    assert!(!ran.status.success());
    assert!(
        stderr(&ran).contains("this submodel is a held input, not a model"),
        "{}",
        stderr(&ran)
    );
    Ok(())
}

/// A compound's names, parameters by name, leaves and errors.
const NAMES: &str = r#"from astrobaryon.modeling.models import (
    Const1D, Gaussian1D, Polynomial1D, Submodel,
)


def show(leaf: Submodel):
    match leaf:
        case Gaussian1D() as bump:
            print(bump.mean.value, bump.param_names[0])
        case _:
            print("not a Gaussian")


def main():
    bump = Gaussian1D(2.0, 4.0, 0.3)
    total = Const1D(0.5) + bump
    for centre in [5.0, 6.0]:
        total = total + Gaussian1D(1.0, centre, 0.3)
    print(" ".join(total.param_names), total.n_submodels, bump.amplitude.value)
    print(total.parameters[4], total(5.0))
    try:
        print(total.parameter("mean_2").value)
        width = total.parameter("stddev_3")
        width.value = 0.6
        width.min = 0.1
        total.set_parameter("stddev_3", width)
        print(total.parameter("stddev_3").min, total(6.0))
        print(total.parameter("mean_9").value)
    except KeyError as error:
        print("KeyError", error.message)
    show(total.submodel(2))
    line = Polynomial1D(1, coefficients=[1.0, 2.0])
    print(" ".join((line * line - line).param_names))
"#;

/// [`NAMES`] prints `AstroPy`'s names and values.
#[test]
fn compound_model_names_are_astropys() -> io::Result<()> {
    prints(
        "astrobaryon-compound-names",
        NAMES,
        "amplitude_0 amplitude_1 mean_1 stddev_1 amplitude_2 mean_2 stddev_2 amplitude_3 \
         mean_3 stddev_3 4 2.0\n\
         1.0 1.5115977604184185\n\
         5.0\n\
         0.1 1.503865920586199\n\
         KeyError 'mean_9'\n\
         5.0 amplitude\n\
         c0_0 c1_0 c0_1 c1_1 c0_2 c1_2\n",
    )
}

/// Fits by `LevMarLSQFitter` of two Gaussians on a straight baseline, free and with one mean
/// held, the steps of the script in [`compound_models_fit_as_astropy`].
const FITS: &str = r#"from astrobaryon.modeling.fitting import LevMarLSQFitter, NonFiniteValueError
from astrobaryon.modeling.models import Gaussian1D, Polynomial1D
from math import exp, sin


def main() -> Raises[None, KeyError | NonFiniteValueError | ValueError]:
    x = Array.zeros(80)
    y = Array.zeros(80)
    for i in range(80):
        x[i] = 0.1 * i
        bump = 2.0 * exp(-0.5 * ((x[i] - 3.0) / 0.4) ** 2)
        wide = 1.2 * exp(-0.5 * ((x[i] - 5.0) / 0.6) ** 2)
        y[i] = 0.3 + 0.05 * x[i] + bump + wide + 0.02 * sin(7.0 * i)
    model = Polynomial1D(1, coefficients=[0.2, 0.0]) + Gaussian1D(1.0, 2.8, 0.5)
    for centre in [5.2]:
        model = model + Gaussian1D(1.0, centre, 0.5)
    fitter = LevMarLSQFitter()
    free = fitter(model, x, y).parameters
    print(" ".join([f"{free[k]}" for k in range(8)]))
    mean = model.parameter("mean_2")
    mean.fixed = True
    model.set_parameter("mean_2", mean)
    held = fitter(model, x, y).parameters
    print(" ".join([f"{held[k]}" for k in range(8)]))
"#;

/// `LevMarLSQFitter` fits a compound through its chain-rule derivatives and gives `AstroPy`
/// 8.0.3's parameters to the last bit on Linux, as this script printed them, run with
/// `NumPy`'s AVX-512 code off:
///
/// ```text
/// import numpy as np, math
/// from astropy.modeling.models import Gaussian1D, Polynomial1D
/// from astropy.modeling.fitting import LevMarLSQFitter
/// x = np.array([0.1 * i for i in range(80)])
/// z = lambda i, mean, width: (float(x[i]) - mean) / width  # squared as Baryon squares, z * z
/// y = np.array([0.3 + 0.05 * x[i] + 2.0 * math.exp(-0.5 * (z(i, 3.0, 0.4) * z(i, 3.0, 0.4)))
///               + 1.2 * math.exp(-0.5 * (z(i, 5.0, 0.6) * z(i, 5.0, 0.6)))
///               + 0.02 * math.sin(7.0 * i) for i in range(80)])
/// model = Polynomial1D(1, c0=0.2, c1=0.0)
/// for centre in [2.8, 5.2]:
///     model = model + Gaussian1D(1.0, centre, 0.5)
/// f = LevMarLSQFitter()
/// print(*f(model, x, y).parameters)
/// model.mean_2.fixed = True
/// print(*f(model, x, y).parameters)
/// ```
///
/// Elsewhere the C library's last bits differ and a fit carries them on, as
/// `astrobaryon_fitting`'s test allows, so the test runs on Linux alone.
#[test]
fn compound_models_fit_as_astropy() -> io::Result<()> {
    if !cfg!(target_os = "linux") {
        return Ok(());
    }
    prints(
        "astrobaryon-compound-fits",
        FITS,
        "0.3024937512758245 0.04934746684640294 2.0017587887143633 2.9994619588420073 \
         0.3989032194846597 1.19982473512818 4.9999606359036814 0.6015832320496363\n\
         0.32596144947984146 0.03935049377747273 1.9889550816288646 3.0084343140549947 \
         0.411864788989051 1.1643353519499446 5.2 0.646084294623241\n",
    )
}

/// The models page's compound examples, read from the page itself, print what the page shows.
#[test]
fn the_reference_s_compound_examples_run() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-modeling.md");
    for (name, heading) in [
        ("astrobaryon-compound-page", "## Compound models\n"),
        ("astrobaryon-images-page", "### Models of images\n"),
        ("astrobaryon-nested-page", "### One model into another\n"),
    ] {
        let section = page.split(heading).nth(1).unwrap_or_default();
        let block = section.split("```python\n").nth(1).unwrap_or_default();
        let program = &block[..block.find("```").unwrap_or_default()];
        let shown = section.split("```text\n").nth(1).unwrap_or_default();
        prints(
            name,
            program,
            &shown[..shown.find("```").unwrap_or_default()],
        )?;
    }
    Ok(())
}

/// Compounds of models a program writes itself, of one input and of two, with each other and
/// with the library's on either side of an operator, have `AstroPy`'s names, values and
/// derivatives to the last bit, and `LevMarLSQFitter` fits them to `AstroPy`'s last bit. On
/// Linux alone, as [`compound_models_fit_as_astropy`].
#[test]
fn compounds_of_own_models_match_astropy() -> io::Result<()> {
    if !cfg!(target_os = "linux") {
        return Ok(());
    }
    prints(
        "astrobaryon-own-compounds",
        include_str!("../fixtures/astrobaryon_compound/own.byn"),
        include_str!("../fixtures/astrobaryon_compound/own.txt"),
    )
}

/// The parts of compounds with leaves the library's operators do not take: a black body, a
/// `Const1D` put in as an own model, which joins as the library leaf it is, and a compound told
/// apart from a leaf by `match`. The last line reads an own leaf with `submodel`, which panics.
const OWN_PARTS: &str = r#"from astrobaryon import units as u
from astrobaryon.modeling.models import (
    BlackBody, CompoundModel1D, CompoundModel2D, Const1D, Const2D, Gaussian1D, Gaussian2D,
    Linear1D, Operand1D,
)


def kind(model: Operand1D) -> str:
    match model:
        case CompoundModel1D() as compound:
            return f"compound of {compound.n_submodels}"
        case _:
            return "leaf"


def main() -> Raises[None, ValueError]:
    star = CompoundModel1D(BlackBody(5000.0 * u.K)) + Linear1D(0.0, 1.0)
    print(star.param_names, star.n_submodels)
    print(star.own_submodel(0).parameters)
    own = CompoundModel1D(Const1D(2.0))
    print((own + own)(0.0), (own + Gaussian1D())(0.0), (Gaussian1D() + own)(0.0))
    print((star - star)(6e14), kind(own + own), kind(Const1D()))
    sky = CompoundModel2D(Const2D(2.0))
    print((sky + Gaussian2D())(0.0, 0.0), (Gaussian2D() - sky)(0.0, 0.0), sky.param_names)
    print(star.submodel(0) is None)
"#;

/// [`OWN_PARTS`] prints the parts and stops at its last line.
#[test]
fn compounds_give_back_own_models() -> io::Result<()> {
    let directory = package("astrobaryon-own-parts", &[("main.byn", OWN_PARTS)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "['temperature_0', 'scale_0', 'slope_1', 'intercept_1'] 2\n\
         [5.e+03 1.e+00]\n\
         4.0 3.0 3.0\n\
         0.0 compound of 2 leaf\n\
         3.0 -1.0 ['amplitude_0']\n"
    );
    assert!(!ran.status.success());
    assert!(
        stderr(&ran).contains("read this submodel with own_submodel"),
        "{}",
        stderr(&ran)
    );
    Ok(())
}
