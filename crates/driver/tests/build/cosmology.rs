//! The numerical core of `AstroBaryon`'s cosmology (roadmap 4.2.8.1), built and run against the
//! values `AstroPy` 8.0.3 gives: every FLRW class, the eight built-in parameter sets, and models
//! with massless, massive and no neutrinos, and without radiation; and its array forms and
//! `distances` (roadmap 4.2.8.2) against its scalar functions.
//!
//! The core is six files of the standard library, `<std>/cosmology_*.byn`, which no program
//! can import, as the public `astrobaryon.cosmology` module wraps them with units (decision
//! 0078). So the core's tests put those same files into their package, where the program
//! imports them as its own modules, as the Snappy codec's tests do; the public module's tests
//! import `astrobaryon.cosmology` as any program does.
//!
//! `tests/fixtures/cosmology/values.txt` holds `AstroPy`'s values, one per line, and
//! `record.py` beside it wrote them; its `README.md` says how.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// The core's files, each the name a program imports it by and the text the library holds.
const CORE: [(&str, &str); 6] = [
    (
        "cosmology_arrays.byn",
        include_str!("../../library/cosmology_arrays.byn"),
    ),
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

/// The comoving volumes of the curved models, computed to 50 digits with mpmath from the
/// recorded curvature and distances by `tests/fixtures/cosmology/volumes.py`, as
/// `model comoving_volume z value` lines. A curved model's volume is checked against these, not
/// against `AstroPy`'s, whose closed form loses up to 1.6e-10 of the volume to cancellation
/// where the curvature is small; the library's series keeps them within [`TOLERANCE`], the
/// rounding of the distances they are made from.
const VOLUMES: &str = include_str!("../fixtures/cosmology/volumes.txt");

/// The value a line of `values.txt` is checked against: the mpmath volume of [`VOLUMES`] for a
/// curved model's `comoving_volume`, and `AstroPy`'s recorded value for every other line.
fn reference(key: &str, recorded: f64) -> f64 {
    VOLUMES
        .lines()
        .map(split)
        .find(|(volume_key, _)| *volume_key == key)
        .map_or(recorded, |(_, value)| value)
}

/// Every quantity of every model matches `AstroPy`'s value within [`TOLERANCE`], a curved
/// model's comoving volume the 50-digit one of [`VOLUMES`] instead, and the lines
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
        let expected_value = reference(want_key, want_value);
        let difference = (got_value - expected_value).abs();
        assert!(
            difference <= TOLERANCE * expected_value.abs(),
            "{got_key}: {got_value} where the reference is {expected_value}"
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

/// The public `astrobaryon.cosmology` module gives the same values through `AstroPy`'s
/// constructors, methods and units: the models made as `record.py` makes them, H0 as a number
/// and as a `Quantity`, one mass or an array of masses. `values.txt`'s comoving distances
/// between two redshifts are left out, as `AstroPy` keeps that method private.
#[test]
fn the_public_module_matches_astropy() {
    let files = [("main.byn", include_str!("../fixtures/cosmology/public.byn"))];
    let directory = package("cosmology-public", &files).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output().unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(ran.status.code(), Some(0));
    let printed = String::from_utf8_lossy(&ran.stdout);
    let expected: Vec<&str> = include_str!("../fixtures/cosmology/values.txt")
        .lines()
        .filter(|line| !line.contains(" comoving_distance ") || !line.contains(':'))
        .collect();
    let mut lines = 0;
    for (got, want) in printed.lines().zip(&expected) {
        let (got_key, got_value) = split(got);
        let (want_key, want_value) = split(want);
        assert_eq!(got_key, want_key, "lines out of step");
        let expected_value = reference(want_key, want_value);
        assert!(
            (got_value - expected_value).abs() <= TOLERANCE * expected_value.abs(),
            "{got_key}: {got_value} where the reference is {expected_value}"
        );
        lines += 1;
    }
    assert_eq!(lines, expected.len());
    assert_eq!(printed.lines().count(), lines);
}

/// A curved model's comoving volume keeps its digits at small redshifts, where `AstroPy`'s
/// closed form cancels: within [`TOLERANCE`] of the 50-digit volumes `volumes.py` records for
/// `lcdm_curved` at z = 1e-6, 1e-4 and 0.01, where `AstroPy`'s own are off by 1.4e-3, 1.3e-7 and
/// 2.1e-11 of the volume.
#[test]
fn a_curved_volume_keeps_its_digits_at_small_redshifts() {
    let program = "\
from astrobaryon import units as u
from astrobaryon.cosmology import LambdaCDM
from integrate import IntegrationError


def main() -> Raises[None, ValueError | IntegrationError]:
    model = LambdaCDM(70.0, 0.3, 0.6, Tcmb0=2.725 * u.K, Neff=3.04, Ob0=0.05)
    for z in [1e-06, 0.0001, 0.01]:
        print(\"lcdm_curved comoving_volume\", z, model.comoving_volume(z).value)
";
    let directory = package("cosmology-small-volumes", &[("main.byn", program)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output().unwrap();
    assert_eq!(ran.status.code(), Some(0), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout);
    assert_eq!(printed.lines().count(), 3, "{printed}");
    for line in printed.lines() {
        let (key, got) = split(line);
        let want = reference(key, f64::NAN);
        assert!(
            (got - want).abs() <= TOLERANCE * want,
            "{key}: {got} where mpmath gives {want}"
        );
    }
}

/// `z_at_value` finds `AstroPy`'s redshifts, to the bit on GNU targets and within [`TOLERANCE`]
/// elsewhere, raises `AstroPy`'s `CosmologyError` at an end of the range and a `ValueError` for a
/// value of the wrong unit; a constructor raises `AstroPy`'s error; and the public array forms and
/// `distances` give the scalar methods' bits.
#[test]
fn the_public_module_finds_redshifts_and_runs_arrays() {
    let files = [(
        "main.byn",
        include_str!("../fixtures/cosmology/public_extras.byn"),
    )];
    let directory = package("cosmology-public-extras", &files).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output().unwrap();
    assert_eq!(ran.status.code(), Some(0), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout);
    let redshifts: [f64; 7] = [
        3.191_303_928_287_439,
        1.716_331_297_686_079_4,
        0.904_256_952_614_803_1,
        0.942_001_948_820_337_5,
        0.680_444_522_033_171_4,
        3.782_326_797_334_701_7,
        0.307_546_585_737_510_2,
    ];
    let lines: Vec<&str> = printed.lines().collect();
    assert_eq!(lines.len(), 12, "{printed}");
    for (line, want) in lines.iter().zip(redshifts) {
        let got: f64 = line.parse().unwrap_or(f64::NAN);
        if cfg!(target_env = "gnu") {
            assert_eq!(
                got.to_bits(),
                want.to_bits(),
                "{got} where AstroPy gives {want}"
            );
        } else {
            assert!(
                (got - want).abs() <= TOLERANCE * want,
                "{got} where AstroPy gives {want}"
            );
        }
    }
    assert!(lines[7].starts_with("Best guess z="), "{}", lines[7]);
    assert!(lines[7].ends_with("is very close to the lower z limit 1e-08."));
    assert_eq!(lines[8], "Try re-running with a different zmin.");
    assert_eq!(
        lines[9],
        "z_at_value cannot invert 'age' with a value of this unit"
    );
    assert_eq!(lines[10], "Om0 cannot be negative.");
    assert_eq!(lines[11], "arrays agree");
}

/// The worked example prints what the same program prints with `AstroPy` 8.0.2: distances,
/// sizes and times for five objects, `distances`, a `z_at_value` search and a flat model's age.
/// On GNU targets every digit matches; elsewhere each number is within [`TOLERANCE`].
#[test]
fn the_galaxy_distances_example_prints_astropy_s_numbers() {
    let files = [(
        "main.byn",
        include_str!("../../../../docs/examples/galaxy_distances.byn"),
    )];
    let directory = package("example-galaxy-distances", &files).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output().unwrap();
    assert_eq!(ran.status.code(), Some(0), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout);
    let expected = "\
M87 at z = 0.00428
  luminosity distance: 19.02623665494275 Mpc
  distance modulus: 31.39676447175001 mag
  kpc per arcsecond: 0.09145724890236723
  light travel time: 0.061659007264386466 Gyr
  age of the universe then: 13.725226294745319 Gyr
3C 273 at z = 0.158
  luminosity distance: 780.0425049505548 Mpc
  distance modulus: 39.46059134141735 mag
  kpc per arcsecond: 2.820174726890371
  light travel time: 2.0417991516285685 Gyr
  age of the universe then: 11.745086150381137 Gyr
Abell 1689 at z = 0.183
  luminosity distance: 917.1178781208365 Mpc
  distance modulus: 39.812125797909964 mag
  kpc per arcsecond: 3.177097458451831
  light travel time: 2.3250216922445888 Gyr
  age of the universe then: 11.461863609765118 Gyr
a galaxy at z = 2 at z = 2.0
  luminosity distance: 15924.566651659155 Mpc
  distance modulus: 46.01033811450198 mag
  kpc per arcsecond: 8.578275309405592
  light travel time: 10.510054917517317 Gyr
  age of the universe then: 3.2768303844923885 Gyr
GN-z11 at z = 10.6
  luminosity distance: 113233.94548158419 Mpc
  distance modulus: 50.269883199869675 mag
  kpc per arcsecond: 4.079768574277894
  light travel time: 13.351646613733195 Gyr
  age of the universe then: 0.435238688276509 Gyr
at z = 2: 5308.188883886385 Mpc 1769.396294628795 Mpc 15924.566651659155 Mpc
1 Gyr after the Big Bang: z = 5.665682446408234
flat, H0 = 70, Om0 = 0.3: age today 13.461701298191668 Gyr
";
    if cfg!(target_env = "gnu") {
        assert_eq!(printed, expected);
        return;
    }
    assert_eq!(printed.lines().count(), expected.lines().count());
    for (got, want) in printed.split_whitespace().zip(expected.split_whitespace()) {
        match (got.parse::<f64>(), want.parse::<f64>()) {
            (Ok(got), Ok(want)) => assert!((got - want).abs() <= TOLERANCE * want.abs()),
            _ => assert_eq!(got, want),
        }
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

/// Every array function, under `prange`, and `distances`, from one integral, give the bits of
/// the scalar functions at each of 2,001 redshifts, for `Planck18`, an open model with a massive
/// neutrino, a closed model without radiation, which takes `ellipkinc`'s closed form, and a
/// `w0waCDM` model. The elements are independent, so the bits do not depend on the number of
/// threads.
#[test]
fn arrays_and_distances_give_the_scalar_functions_bits() -> io::Result<()> {
    let mut files = vec![("main.byn", include_str!("../fixtures/cosmology/arrays.byn"))];
    files.extend(CORE);
    let directory = package("cosmology-arrays", &files)?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    assert_eq!(stderr(&ran), "");
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// An array function raises the `IntegrationError` of its lowest failing element, as the
/// scalar function raises it there: a model whose `E(z)²` turns negative between 0.5 and 5,
/// where `quad` reports roundoff, as `SciPy` warns for `AstroPy`.
#[test]
fn an_array_raises_its_first_failing_element_s_error() -> io::Result<()> {
    let program = "\
from cosmology_flrw import DarkEnergy, flrw
from cosmology_arrays import comoving_distance_array
from integrate import IntegrationError


def main() -> Raises[None, ValueError]:
    model = flrw(DarkEnergy.LAMBDA, False, 70.0, 0.3, 1.8, 2.725, 3.04, [0.0], 0.0)
    z = Array.zeros(4)
    z[0] = 0.5
    z[1] = 5.0
    z[2] = 0.1
    z[3] = 5.0
    try:
        print(comoving_distance_array(model, z))
    except IntegrationError as error:
        print(error.message)
";
    let mut files = vec![("main.byn", program)];
    files.extend(CORE);
    let directory = package("cosmology-array-error", &files)?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "The occurrence of roundoff error is detected, which prevents \n  \
         the requested tolerance from being achieved.  The error may be \n  \
         underestimated.\n"
    );
    Ok(())
}

/// A flat model with `Om0` above 1 and no radiation gives the real part of `AstroPy`'s complex
/// distances, and its age past the redshift where it stops growing (roadmap 1.9.1385, issue
/// #2021): each was NaN. The numbers are `AstroPy` 8.0.3's.
#[test]
fn a_flat_model_that_stops_growing_has_distances() -> io::Result<()> {
    let program = "\
from astrobaryon import units as u
from astrobaryon.cosmology import FlatLambdaCDM
from integrate import IntegrationError


def near(found: f64, expected: f64) -> bool:
    return abs(found - expected) <= 1e-14 * abs(expected)


def main() -> Raises[None, ValueError | IntegrationError]:
    model = FlatLambdaCDM(H0=70.0, Om0=1.5, Tcmb0=0.0 * u.K)
    redshifts = [0.5, 1.0, 2.0, 1000.0, -0.3, -0.31, -0.5]
    distances = [
        1435.8252823056378, 2227.881142445912, 3146.7526080594857, 6967.0962964134,
        -2537.227376902194, -3010.964311357314, -3010.9643113573193,
    ]
    ages = [
        4.2101503473944435, 2.70725867929888, 1.466315584431306, 0.00024008251578692199,
        18.46535403908075, 20.68674466080733, 20.68674466080733,
    ]
    for k, z in enumerate(redshifts):
        distance = model.comoving_distance(z).value
        print(near(distance, distances[k]), near(model.age(z).value, ages[k]))
";
    prints("cosmology-recollapsing", program, &"True True\n".repeat(7))?;
    Ok(())
}

/// `cosmology_equal` of twelve cosmologies, each with each, says what `AstroPy` 8.0.3 says: equal,
/// equal only with `allow_equivalent`, or neither (roadmap 4.2.18.4).
#[test]
fn equal_cosmologies_are_astropy_s() -> io::Result<()> {
    prints(
        "cosmology-equal",
        include_str!("../fixtures/cosmology/equal.byn"),
        "E..........e\n\
         .E..........\n\
         ..E.e.......\n\
         ...E........\n\
         ..e.E.......\n\
         .....E......\n\
         ......Ee....\n\
         ......eE....\n\
         ........E...\n\
         .........E..\n\
         ..........E.\n\
         e..........E\n",
    )
}

/// Little h in distances, masses, densities and spectra, and redshifts to and from the cosmic
/// background's temperature, print what `AstroPy` 8.0.3 prints (roadmap 4.2.18.68).
#[test]
fn units_of_cosmology_convert_as_astropy() -> io::Result<()> {
    prints(
        "cosmology-units",
        include_str!("../fixtures/cosmology/cosmology_units.byn"),
        include_str!("../fixtures/cosmology/cosmology_units.expected"),
    )
}

/// The reference page's example of little h runs and prints the output the page shows.
#[test]
fn the_reference_s_example_of_little_h_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-cosmology.md");
    let section = page
        .split("\n## Little h, and redshift as a unit\n")
        .nth(1)
        .unwrap_or_default();
    let program = section.split("```python\n").nth(1).unwrap_or_default();
    let shown = section.split("```text\n").nth(1).unwrap_or_default();
    prints(
        "cosmology-units-page",
        &program[..program.find("```").unwrap_or_default()],
        &shown[..shown.find("```").unwrap_or_default()],
    )
}

/// Every method of one redshift takes an array of them with the scalar's bits, for a flat model
/// with massive neutrinos, a curved one and one without radiation, and gives `AstroPy`'s numbers.
#[test]
fn every_method_takes_an_array_of_redshifts() -> io::Result<()> {
    prints(
        "cosmology-each",
        include_str!("../fixtures/cosmology/each.byn"),
        "[ 67.66        89.22719344 120.63059001] km / (Mpc s)
[8.59881426e-30 1.49544018e-29 2.73331374e-29] g / cm3
[  0.          30.88844405 164.00285577] Gpc3
[0.30966    0.60093626 0.779335  ] [1.         0.66666667 0.5       ]
(0,)
True
",
    )
}

/// The rates and densities of 8,200 redshifts, which go through the steps a block at a time on
/// every core, hold the scalar's bits for ten models and for redshifts no universe has (roadmap
/// 4.2.8.7).
#[test]
fn rates_of_many_redshifts_give_the_scalar_methods_bits() -> io::Result<()> {
    prints(
        "cosmology-rates",
        include_str!("../fixtures/cosmology/rates.byn"),
        "(0,)\n",
    )
}

/// `z_at_value` of many values finds `AstroPy`'s redshifts, those of one value at a time, and raises
/// `AstroPy`'s error for a value out of reach (roadmap 4.2.8.8).
#[test]
fn redshifts_are_found_for_many_values() -> io::Result<()> {
    prints(
        "cosmology-many-redshifts",
        include_str!("../fixtures/cosmology/redshifts.byn"),
        "\
True
True
True
True
True 0
z_at_value cannot invert 'luminosity_distance' with a value of this unit
very close to the lower z limit 1e-08.
Try re-running with a different zmin.
zmin and zmax must be finite, got inf and 1000.0
",
    )
}

/// `default_cosmology` gives `Planck18` and each built-in set by its name, and refuses another name
/// in `AstroPy`'s words.
#[test]
fn a_built_in_set_is_found_by_its_name() -> io::Result<()> {
    prints(
        "cosmology-default",
        r#"
from astrobaryon.cosmology import default_cosmology


def main() -> Raises[None, ValueError]:
    print(default_cosmology.get())
    for name in ["WMAP1", "WMAP3", "WMAP5", "WMAP7", "WMAP9", "Planck13", "Planck15", "Planck18"]:
        print(default_cosmology.validate(name).H0)
    try:
        print(default_cosmology.validate("WMAP2").H0)
    except ValueError as error:
        print(error.message)
"#,
        "FlatLambdaCDM(name=\"Planck18\", H0=67.66 km / (Mpc s), Om0=0.30966, Tcmb0=2.7255 K, Neff=3.046, m_nu=[0.   0.   0.06] eV, Ob0=0.04897)
72.0 km / (Mpc s)
70.1 km / (Mpc s)
70.2 km / (Mpc s)
70.4 km / (Mpc s)
69.32 km / (Mpc s)
67.77 km / (Mpc s)
67.74 km / (Mpc s)
67.66 km / (Mpc s)
Unknown cosmology 'WMAP2'. Valid cosmologies:
('WMAP1', 'WMAP3', 'WMAP5', 'WMAP7', 'WMAP9', 'Planck13', 'Planck15', 'Planck18')
",
    )
}
