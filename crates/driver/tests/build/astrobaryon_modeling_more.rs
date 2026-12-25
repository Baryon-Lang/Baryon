//! `AstroBaryon`'s further models and fitters (roadmap 4.2.7.8 and 4.2.7.12): the waves, exponentials, power
//! laws, cluster profiles, disks and Hermite series of `astrobaryon.modeling.models`, and
//! `SimplexLSQFitter` and `FittingWithOutlierRemoval` of `astrobaryon.modeling.fitting`, against
//! what `AstroPy` 8.0.3 recorded in `tests/fixtures/astrobaryon_functional_more/` and
//! `tests/fixtures/astrobaryon_fitting_more/`.

use super::examples::prints;
use super::{baryon_build, package, panic_report, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// How far a model's value may stray from `AstroPy`'s, relative to the larger of the value and
/// the case's largest: 0, every bit, but for `GeneralSersic2D`, bounded at 1e-13 as the other
/// Sersic profiles are (card 214), since it goes through Baryon's own `gammaincinv` where
/// `AstroPy` goes through `SciPy`'s.
const MODEL_TOLERANCE: &str = "0\n1e-13\n";

/// How far a fitted parameter may stray, relative to the larger of the parameter and 1: 0,
/// every bit, for `LevMarLSQFitter` and the simplex, and the bounds the reference page states for
/// `TRFLSQFitter` with derivatives and `LinearLSQFitter`, whose decompositions are not LAPACK's.
const FIT_TOLERANCE: &str = "0\n1e-12\n1e-11\n";

/// Builds `program` beside the recorded `data` of the fixture folder `fixture` and `tolerance`,
/// runs it, and checks that it finds no difference.
fn finds_no_difference(
    fixture: &str,
    program: &str,
    data: &str,
    tolerance: &str,
) -> io::Result<()> {
    let directory = package(&fixture.replace('_', "-"), &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(fixture);
    fs::copy(fixtures.join(data), directory.join(data))?;
    fs::write(directory.join("tolerance.txt"), tolerance)?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// Every model, called on a line of points, a grid and one point, and its `evaluate` and
/// `fit_deriv`, gives `AstroPy`'s values in the recorded cases to [`MODEL_TOLERANCE`].
#[test]
fn further_models_match_astropy() -> io::Result<()> {
    finds_no_difference(
        "astrobaryon_functional_more",
        include_str!("../fixtures/astrobaryon_functional_more/models.byn"),
        "models.txt",
        MODEL_TOLERANCE,
    )
}

/// Every recorded fit by the simplex, or by a fitter that drops outliers, gives `AstroPy`'s
/// parameters to [`FIT_TOLERANCE`], its counts and its mask of clipped points.
#[test]
fn further_fitters_match_astropy() -> io::Result<()> {
    finds_no_difference(
        "astrobaryon_fitting_more",
        include_str!("../fixtures/astrobaryon_fitting_more/fits.byn"),
        "fits.txt",
        FIT_TOLERANCE,
    )
}

/// A fitter that drops outliers takes one weight for every point, as `TRFLSQFitter` does: the fit is
/// that of the weight written out for each point.
#[test]
fn one_weight_serves_every_point_left() -> io::Result<()> {
    let program = r"from astrobaryon.modeling.fitting import (
    FittingWithOutlierRemoval, NonFiniteValueError, TRFLSQFitter,
)
from astrobaryon.modeling.models import Linear1D
from astrobaryon.stats import SigmaClip
from linalg import LinAlgError


def main() -> Raises[None, ValueError | LinAlgError | NonFiniteValueError]:
    x = Array.arange(20.0)
    y = 2.0 * x + 1.0
    y[4] = 90.0
    one = Array([2.0])
    every = Array.zeros(20) + 2.0
    robust = FittingWithOutlierRemoval(TRFLSQFitter(), SigmaClip(sigma=3.0))
    fitted, clipped = robust(Linear1D(), x, y, weights=one)
    wanted, _ = robust(Linear1D(), x, y, weights=every)
    print(clipped.sum(), fitted.slope.value == wanted.slope.value, round(fitted.slope.value, 6))
";
    prints("one-weight-for-every-point", program, "1 True 2.0\n")
}

/// Lines of 131,100 points and grids of 32,870, long enough to be shared out between the cores,
/// hold the bits the model gives at one point: every 23rd is compared.
#[test]
fn many_points_give_the_bits_of_one_point() -> io::Result<()> {
    let program = r#"from astrobaryon import units as u
from astrobaryon.modeling.models import (
    AiryDisk2D, BlackBody, Gaussian1D, Gaussian2D, Moffat2D, PowerLaw1D, Sersic1D, Sersic2D,
    Tabular1D, Tabular2D, Voigt1D,
)

ROWS: Final = 190
COLUMNS: Final = 173
POINTS: Final = 131100


def main() -> Raises[None, ValueError]:
    x, y = Array.zeros((ROWS, COLUMNS)), Array.zeros((ROWS, COLUMNS))
    for i in range(ROWS):
        for j in range(COLUMNS):
            x[i, j] = f64(j) * 0.1
            y[i, j] = f64(i) * 0.1
    star = Gaussian2D(5.0, 9.0, 8.0, 3.0, 2.0, 0.4)
    moffat = Moffat2D(5.0, 9.0, 8.0, 3.0, 2.5)
    galaxy = Sersic2D(1.0, 5.0, 3.0, 9.0, 8.0, 0.4, 1.0)
    airy = AiryDisk2D(5.0, 9.0, 8.0, 3.0)
    table = Tabular2D(lookup_table=star(x, y), bounds_error=False)
    stars, moffats, galaxies = star(x, y), moffat(x, y), galaxy(x, y)
    rings, looked = airy(x, y), table(x, y)
    strays = 0
    for i in range(ROWS):
        for j in range(i % 23, COLUMNS, 23):
            a, b = x[i, j], y[i, j]
            strays += int(stars[i, j] != star(a, b)) + int(moffats[i, j] != moffat(a, b))
            strays += int(galaxies[i, j] != galaxy(a, b)) + int(rings[i, j] != airy(a, b))
            strays += int(looked[i, j] != table(a, b))
    print("grids", strays)
    line = 0.5 + 0.0001 * Array.arange(f64(POINTS))
    bell, voigt = Gaussian1D(5.0, 6.0, 1.2), Voigt1D(6.0, 1.0, 0.5, 0.3)
    power, profile = PowerLaw1D(3.0, 1.0, 1.5), Sersic1D(2.0, 1.5, 4.0)
    body, curve = BlackBody(5000.0 * u.K), Tabular1D(line, line * line)
    bells, voigts, powers = bell(line), voigt(line), power(line)
    profiles, curves = profile(line), curve(line)
    light = body(line * 10000.0 * u.AA)
    spots, lit = star(line, line), galaxy(line, line)
    strays = 0
    for k in range(0, POINTS, 23):
        a = line[k]
        strays += int(bells[k] != bell(a)) + int(voigts[k] != voigt(a))
        strays += int(powers[k] != power(a)) + int(profiles[k] != profile(a))
        strays += int(curves[k] != curve(a)) + int(spots[k] != star(a, a))
        strays += int(lit[k] != galaxy(a, a))
        strays += int(light.value[k] != body(a * 10000.0 * u.AA).value)
    print("lines", strays, bells[POINTS - 1] > 0.0)
"#;
    prints("many-model-points", program, "grids 0\nlines 0 True\n")
}

/// The models' names, bounds and inverses, the ways to build a `Ring2D`, compounds of them,
/// one with an input held, and a Hermite series fitted by `LinearLSQFitter`.
const FORMS: &str = r#"from astrobaryon.modeling import fix_inputs
from astrobaryon.modeling.fitting import LinearLSQFitter, NonFiniteValueError
from astrobaryon.modeling.models import (
    ArcSine1D, Const1D, Cosine1D, Disk2D, Drude1D, Ellipse2D, Exponential1D, Hermite1D,
    KingProjectedAnalytic1D, Logarithmic1D, RedshiftScaleFactor, Ring2D, Scale, Schechter1D, Shift,
    Sine1D, SmoothlyBrokenPowerLaw1D, Tangent1D,
)
from linalg import LinAlgError


def main() -> Raises[None, KeyError | ValueError | LinAlgError]:
    wave = Sine1D(amplitude=2.0, frequency=0.25)
    undone = wave.inverse
    again = undone.inverse
    print(" ".join(wave.param_names), wave(1.0), undone(1.0), again(1.0))
    falling = Cosine1D().inverse
    level = Tangent1D().inverse
    print(ArcSine1D(2.0)(3.0), falling(1.0), level(0.0))
    growth = Exponential1D(5.0, 2.0)
    shrunk = growth.inverse
    grown = Logarithmic1D(2.0, 0.5).inverse
    sent = RedshiftScaleFactor(1.5).inverse
    print(shrunk(growth(1.5)), grown(0.0), sent(1000.0))
    king = KingProjectedAnalytic1D()
    print(king.concentration, king.r_core.min, king(2.0), king(-1.0))
    law = SmoothlyBrokenPowerLaw1D()
    print(" ".join(law.param_names), law.amplitude.min, law.delta.min, law(-1.0))
    print(" ".join(Schechter1D().param_names), " ".join(Drude1D().param_names))
    for ring in [Ring2D(), Ring2D(r_in=2.0), Ring2D(r_out=3.0), Ring2D(width=2.0)]:
        print(ring.r_in.value, ring.width.value)
    for ring in [Ring2D(r_in=2.0, r_out=5.0), Ring2D(width=2.0, r_out=5.0)]:
        print(ring.r_in.value, ring.width.value)
    print(Ring2D(r_in=2.0, width=3.0, r_out=5.0)(5.0, 0.0), " ".join(Ellipse2D().param_names))
    tide = Const1D(1.0) + Sine1D(2.0, 0.25) + (Shift(1.0) | Cosine1D(1.0, 0.5))
    print(" ".join(tide.param_names), tide(1.0))
    cut = fix_inputs(Disk2D(3.0) * Ring2D(2.0, r_in=0.5, width=0.5), {"y": 0.0})
    print(cut(0.75), cut(0.25))
    x = Array([0.0, 1.0, 2.0, 3.0, 4.0])
    fitted = LinearLSQFitter()(Hermite1D(1), x, 2.0 * x + 1.0)
    print(fitted.domain, round(fitted(1.5), 9))
"#;

/// [`FORMS`] prints `AstroPy` 8.0.3's numbers. Its fit gives 3.999999999999999, which prints
/// as 4.0 rounded to 9 places.
#[test]
fn further_models_have_astropys_forms() -> io::Result<()> {
    prints(
        "astrobaryon-further-models",
        FORMS,
        "amplitude frequency phase 2.0 0.33333333333333337 2.0\n\
         nan 0.0 0.0\n\
         1.5 0.5 400.0\n\
         0.3010299956639812 1.1754943508222875e-38 0.0 0.0\n\
         amplitude x_break alpha_1 alpha_2 delta 0.0 0.001 0.0\n\
         phi_star m_star alpha amplitude x_0 fwhm\n\
         1.0 1.0\n\
         2.0 1.0\n\
         1.0 2.0\n\
         1.0 2.0\n\
         2.0 3.0\n\
         3.0 2.0\n\
         1.0 amplitude x_0 y_0 a b theta\n\
         amplitude_0 amplitude_1 frequency_1 phase_1 offset_2 amplitude_3 frequency_3 phase_3 4.0\n\
         6.0 0.0\n\
         (0.0, 4.0) 4.0\n",
    )
}

/// Parameters a model cannot take stop the program and name the fault, where `AstroPy` raises.
#[test]
fn a_model_refuses_impossible_parameters() -> io::Result<()> {
    let cases = [
        (
            "Exponential1D(1.0, 0.0)",
            "0 is not an allowed value for tau",
        ),
        (
            "Ring2D(r_in=1.0, width=1.0, r_out=5.0)",
            "Width must be r_out - r_in",
        ),
        (
            "Ring2D(r_in=3.0, r_out=1.0)",
            "r_in and width must both be >=0",
        ),
        (
            "SmoothlyBrokenPowerLaw1D(delta=0.0)",
            "delta parameter must be >= 0.001",
        ),
    ];
    for (number, (model, message)) in cases.iter().enumerate() {
        let program = format!(
            "from astrobaryon.modeling.models import (\n    Exponential1D, Ring2D, \
             SmoothlyBrokenPowerLaw1D,\n)\n\n\ndef main():\n    print({model}.parameters)\n"
        );
        let name = format!("astrobaryon-refused-model-{number}");
        let directory = package(&name, &[("main.byn", &program)])?;
        let (output, executable) = baryon_build(&directory)?;
        assert!(output.status.success(), "{}", stderr(&output));
        let ran = Command::new(&executable).current_dir(&directory).output()?;
        assert!(!ran.status.success());
        let report = panic_report(&ran);
        assert!(report.contains(message), "{report}");
    }
    Ok(())
}
