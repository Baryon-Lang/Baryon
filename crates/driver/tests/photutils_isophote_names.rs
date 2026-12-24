//! Every name of an isophote class, table or fit setting that `Photutils` 3.2.0 replaced and Baryon
//! 0.5.0 took, on every value and in every call that had it, is an error whose note has the new one
//! (roadmap 1.14.56), and so are the three arguments with names of its own (1.14.58).

use driver::Session;

/// The measured values of an isophote: the name of 0.5.0, then the present one.
const MEASURED: [(&str, &str); 17] = [
    ("intens", "intensity"),
    ("int_err", "intensity_err"),
    ("eps", "ellipticity"),
    ("ellip_err", "ellipticity_err"),
    ("pa", "orientation"),
    ("pa_err", "orientation_err"),
    ("x0", "x_center"),
    ("x0_err", "x_center_err"),
    ("y0", "y_center"),
    ("y0_err", "y_center_err"),
    ("pix_stddev", "pixel_stddev"),
    ("grad", "gradient"),
    ("sarea", "sector_area"),
    ("n_flag", "n_discarded"),
    ("tflux_e", "total_flux_ellipse"),
    ("npix_e", "n_pixels_ellipse"),
    ("npix_c", "n_pixels_circle"),
];

/// The columns of `to_table()`, likewise.
const COLUMNS: [(&str, &str); 10] = [
    ("intens", "intensity"),
    ("intens_err", "intensity_err"),
    ("pa", "orientation"),
    ("pa_err", "orientation_err"),
    ("grad", "gradient"),
    ("x0", "x_center"),
    ("x0_err", "x_center_err"),
    ("y0", "y_center"),
    ("y0_err", "y_center_err"),
    ("n_flag", "n_discarded"),
];

/// The values of an `EllipseSample`, likewise.
const SAMPLED: [(&str, &str); 4] = [
    ("mean", "intensity"),
    ("actual_points", "n_valid"),
    ("total_points", "n_total"),
    ("integrmode", "integration_mode"),
];

/// The fields of an `EllipseGeometry`, likewise.
const GEOMETRY: [(&str, &str); 5] = [
    ("x0", "x_center"),
    ("y0", "y_center"),
    ("eps", "ellipticity"),
    ("pa", "orientation"),
    ("astep", "step"),
];

/// The settings of `fit_image`, likewise, with a value to pass.
const IMAGE_SETTINGS: [(&str, &str, &str); 13] = [
    ("sma0", "sma_start", "9.0"),
    ("minsma", "min_sma", "1.0"),
    ("maxsma", "max_sma", "20.0"),
    ("conver", "convergence", "0.05"),
    ("minit", "miniters", "10"),
    ("maxit", "maxiters", "50"),
    ("fflag", "min_valid_fraction", "0.7"),
    ("maxgerr", "max_gradient_rel_err", "0.5"),
    ("integrmode", "integration_mode", "\"mean\""),
    ("linear", "linear_growth", "True"),
    ("maxrit", "max_iterative_sma", "9.0"),
    ("fix_pa", "fix_orientation", "True"),
    ("fix_eps", "fix_ellipticity", "True"),
];

/// The settings of `fit_isophote`, likewise.
const ISOPHOTE_SETTINGS: [(&str, &str, &str); 7] = [
    ("conver", "convergence", "0.05"),
    ("minit", "miniters", "10"),
    ("maxit", "maxiters", "50"),
    ("fflag", "min_valid_fraction", "0.7"),
    ("integrmode", "integration_mode", "\"mean\""),
    ("linear", "linear_growth", "True"),
    ("maxrit", "max_iterative_sma", "9.0"),
];

/// The arguments of `EllipseSample`, likewise.
const SAMPLE_ARGUMENTS: [(&str, &str, &str); 6] = [
    ("x0", "x_center", "1.0"),
    ("y0", "y_center", "1.0"),
    ("astep", "step", "0.1"),
    ("eps", "ellipticity", "0.1"),
    ("position_angle", "orientation", "0.1"),
    ("integrmode", "integration_mode", "\"mean\""),
];

/// The note for `old`, whose name is now `new`.
fn renamed(old: &str, new: &str) -> String {
    let note = format!("write `{new}`: Photutils has both names, and Baryon one");
    if matches!(old, "pa" | "pa_err" | "position_angle") {
        return format!("{note}; it is an angle with a unit, and `{old}` a number of radians");
    }
    note
}

/// The error of the one statement `line`, in a `main` that has an isophote, a list of them, its
/// table, a sample and a geometry: its note.
fn note(line: &str) -> String {
    let program = format!(
        r#"
from astrobaryon import units as u
from astrobaryon.modeling.models import Gaussian2D
from photutils.datasets import make_model_image, params_table_to_models
from photutils.detection import find_peaks
from photutils.isophote import Ellipse, EllipseGeometry, EllipseSample, IsophoteList
from photutils.psf import EPSFStar, EPSFStars
from photutils.segmentation import SegmentationImage
from photutils.utils import ImageDepth, make_random_cmap


def main() -> Raises[None, ValueError | OSError]:
    image: Array[f64, 2] = Array.zeros((60, 60))
    geometry = EllipseGeometry(30.0, 30.0, 10.0, 0.3, 30.0 * u.deg)
    sample = EllipseSample(image, 10.0, geometry=geometry)
    ellipse = Ellipse(image, geometry)
    isolist = ellipse.fit_image()
    table = isolist.to_table()
    segments = SegmentationImage(Array.zeros((9, 9), i64))
    sources = {{"x_mean": Array([4.0]), "y_mean": Array([4.0])}}
    {line}
"#
    );
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", &program) {
        return error.to_string();
    }
    let errors: Vec<String> = session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect();
    // An old name of an argument with no default leaves the new one without a value.
    assert!(
        errors[1..].iter().all(|error| error.contains("is missing")),
        "{line}: {errors:?}"
    );
    errors[0]
        .split_once("= note: ")
        .map_or_else(|| errors[0].clone(), |(_, note)| note.trim_end().to_owned())
}

/// Every old name read from an isophote, a list of them, their table, a sample and a geometry.
#[test]
fn an_old_name_read_shows_the_new_one() {
    for (old, new) in MEASURED {
        assert_eq!(note(&format!("print(isolist.{old})")), renamed(old, new));
        assert_eq!(note(&format!("print(isolist[0].{old})")), renamed(old, new));
    }
    for (old, new) in COLUMNS {
        let expected = format!("write `{new}`: Photutils has both names, and Baryon one");
        assert_eq!(note(&format!("print(table.{old})")), expected);
        assert_eq!(note(&format!("print(table[\"{old}\"])")), expected);
    }
    for (old, new) in SAMPLED {
        assert_eq!(note(&format!("print(sample.{old})")), renamed(old, new));
    }
    for (old, new) in GEOMETRY {
        assert_eq!(note(&format!("print(geometry.{old})")), renamed(old, new));
    }
}

/// Every old name of an argument, and the two that no longer exist since nothing read them.
#[test]
fn an_old_argument_shows_the_new_one() {
    for (old, new, value) in IMAGE_SETTINGS {
        let call = format!("print(len(ellipse.fit_image({old}={value})))");
        assert_eq!(note(&call), renamed(old, new));
    }
    for (old, new, value) in ISOPHOTE_SETTINGS {
        let call = format!("print(ellipse.fit_isophote(9.0, {old}={value}).sma)");
        assert_eq!(note(&call), renamed(old, new));
    }
    for unused in ["maxgerr=0.5", "going_inwards=True"] {
        let call = format!("print(ellipse.fit_isophote(9.0, {unused}).sma)");
        assert_eq!(
            note(&call),
            "leave it out: Photutils takes it and does not use it"
        );
    }
    for (old, new, value) in SAMPLE_ARGUMENTS {
        let call = format!("print(EllipseSample(image, 9.0, {old}={value}).sclip)");
        assert_eq!(note(&call), renamed(old, new));
    }
    let calls = [
        ("print(find_peaks(image, 1.0, border_width=2))", "border"),
        ("segments.remove_border_labels(border_width=2)", "border"),
        ("print(segments.make_cmap(seed=1))", "rng"),
        ("segments.reset_cmap(seed=1)", "rng"),
        ("print(make_random_cmap(9, seed=1))", "rng"),
        ("print(ImageDepth(3.0, seed=1))", "rng"),
    ];
    for (call, new) in calls {
        assert_eq!(note(call), renamed("", new));
    }
}

/// The three arguments that 0.5.0 called by names `Photutils` never had (roadmap 1.14.58).
#[test]
fn an_argument_has_photutils_name() {
    let calls = [
        (
            "print(len(IsophoteList(isophotes=isolist.isophotes)))",
            "iso_list",
        ),
        (
            "print(EPSFStars(stars=[EPSFStar(image)]).n_stars)",
            "stars_list",
        ),
        (
            "print(len(params_table_to_models(params=sources, model=Gaussian2D())))",
            "params_table",
        ),
        (
            "print(make_model_image((9, 9), Gaussian2D(), params=sources))",
            "params_table",
        ),
    ];
    for (call, name) in calls {
        assert_eq!(note(call), format!("write `{name}`, its name in Photutils"));
    }
}

/// An ellipse's angle needs its unit: a number would be radians in 0.5.0 and in Photutils' older
/// releases, and the value read back is in degrees.
#[test]
fn an_orientation_needs_a_unit() {
    let call = "print(EllipseGeometry(1.0, 1.0, 9.0, 0.3, 0.5).radius(0.0))";
    assert_eq!(note(call), "give the number its unit: `0.5 * u.rad`");
}
