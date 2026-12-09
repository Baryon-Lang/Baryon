//! The numerical core of `AstroBaryon`'s cosmology (roadmap 4.2.8.1), built and run against the
//! values `AstroPy` 8.0.3 gives: every FLRW class, the eight built-in parameter sets, and models
//! with massless, massive and no neutrinos, and without radiation.
//!
//! The core is five files of the standard library, `<std>/cosmology_*.byn`, which no program
//! can import until the public `cosmology` module wraps them with units (decision 0078). So
//! each test puts those same files into its package, where the program imports them as its own
//! modules, as the Snappy codec's tests do.
//!
//! `tests/fixtures/cosmology/values.txt` holds `AstroPy`'s values, one per line, and
//! `record.py` beside it wrote them; its `README.md` says how.

use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// The core's files, each the name a program imports it by and the text the library holds.
const CORE: [(&str, &str); 5] = [
    (
        "cosmology_flrw.byn",
        include_str!("../../library/cosmology_flrw.byn"),
    ),
    (
        "cosmology_closed.byn",
        include_str!("../../library/cosmology_closed.byn"),
    ),
    (
        "cosmology_densities.byn",
        include_str!("../../library/cosmology_densities.byn"),
    ),
    (
        "cosmology_integrals.byn",
        include_str!("../../library/cosmology_integrals.byn"),
    ),
    (
        "cosmology_realizations.byn",
        include_str!("../../library/cosmology_realizations.byn"),
    ),
];

/// The largest relative difference from `AstroPy`'s value a line may have. Most lines match to
/// the bit, since the core follows `AstroPy`'s formulas in its order of operations and `quad`
/// gives `SciPy`'s bits. The rest differ in the last digits where `AstroPy`'s `NumPy` functions,
/// such as `sinh`, round differently from the C library's, or where a closed form subtracts
/// two close values of `hyp2f1` or `ellipkinc`, which this library and `SciPy` round
/// differently: at most 6e-14 in the values recorded.
const TOLERANCE: f64 = 1e-13;

/// The tolerance for `comoving_volume` of a curved model, whose closed form subtracts two
/// nearly equal terms at small `z`: 1.2e-12 at worst in the values recorded.
const VOLUME_TOLERANCE: f64 = 5e-12;

/// Every quantity of every model matches `AstroPy`'s value within [`TOLERANCE`], and the lines
/// come in `values.txt`'s order, so none is missing or extra. On GNU targets, at least 90% of
/// the lines match to the bit.
#[test]
fn every_model_matches_astropy() {
    let mut files = vec![("main.byn", include_str!("../fixtures/cosmology/main.byn"))];
    files.extend(CORE);
    let directory = package("cosmology-values", &files).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output().unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(ran.status.code(), Some(0));
    let printed = String::from_utf8_lossy(&ran.stdout);
    let expected = include_str!("../fixtures/cosmology/values.txt");
    let mut lines = 0;
    let mut exact = 0;
    for (got, want) in printed.lines().zip(expected.lines()) {
        let (got_key, got_value) = split(got);
        let (want_key, want_value) = split(want);
        assert_eq!(got_key, want_key, "lines out of step");
        let tolerance = if want_key.contains(" comoving_volume ") {
            VOLUME_TOLERANCE
        } else {
            TOLERANCE
        };
        let difference = (got_value - want_value).abs();
        assert!(
            difference <= tolerance * want_value.abs(),
            "{got_key}: {got_value} where AstroPy gives {want_value}"
        );
        lines += 1;
        exact += usize::from(got_value.to_bits() == want_value.to_bits());
    }
    assert_eq!(lines, expected.lines().count());
    assert_eq!(printed.lines().count(), lines);
    // glibc's libm rounds `pow`, `exp` and `sinh` as the C library AstroPy was recorded with
    // does; Apple's rounds some of them 1 or 2 ulps apart, so the count of exact lines holds
    // on GNU targets only, and the tolerance above holds everywhere.
    if cfg!(target_env = "gnu") {
        assert!(
            exact * 10 >= lines * 9,
            "only {exact} of {lines} lines match to the bit"
        );
    }
}

/// A line of `values.txt`, split into its key, the model, quantity and redshift, and its
/// value.
fn split(line: &str) -> (&str, f64) {
    let (key, value) = line.rsplit_once(' ').unwrap_or((line, ""));
    (key, value.parse().unwrap_or(f64::NAN))
}

/// `flrw` refuses what `AstroPy`'s constructors refuse, with `AstroPy`'s messages, and takes a
/// negative `H0`, `Ode0` or `Tcmb0`, as `AstroPy` does.
#[test]
fn invalid_parameters_raise_astropy_s_errors() -> io::Result<()> {
    let program = "\
from cosmology_flrw import DarkEnergy, flrw


def attempt(Om0: f64, Neff: f64, m_nu: list[f64], Ob0: f64) -> None:
    try:
        model = flrw(DarkEnergy.LAMBDA, False, -70.0, Om0, -0.7, -2.7, Neff, m_nu, Ob0)
        print(model.H0, model.Tcmb0, model.shape.Ode0)
    except ValueError as error:
        print(error.message)


def main() -> None:
    attempt(-0.3, 3.04, [0.0], 0.0)
    attempt(0.3, -1.0, [0.0], 0.0)
    attempt(0.3, 3.04, [0.1, 0.1], 0.0)
    attempt(0.3, 3.04, [-0.1], 0.0)
    attempt(0.3, 3.04, [0.0], 0.4)
    attempt(0.3, 3.04, [0.0], -0.1)
    attempt(0.3, 3.04, [0.0, 0.0, 0.1], 0.05)
";
    let mut files = vec![("main.byn", program)];
    files.extend(CORE);
    let directory = package("cosmology-errors", &files)?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "Om0 cannot be negative.\n\
         Neff cannot be negative.\n\
         unexpected number of neutrino masses — expected 3, got 2.\n\
         invalid (negative) neutrino mass encountered.\n\
         baryonic density can not be larger than total matter density.\n\
         Ob0 cannot be negative.\n\
         -70.0 -2.7 -0.7\n"
    );
    Ok(())
}
