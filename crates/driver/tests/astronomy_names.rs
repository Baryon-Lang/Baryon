//! The notes under the errors a script written for `AstroPy` and matplotlib meets first: each says
//! what to write in Baryon (roadmap 4.2.19.32).

use driver::Session;

/// Checks a `main` with `body`, a line each, after `imports`, and returns the notes of its errors,
/// in order.
fn notes(imports: &str, body: &[&str]) -> Vec<String> {
    let mut program = format!(
        "{imports}\n\n\nclass Star(Struct):\n    name: str\n    mag: f64\n\n\n\
         def total(x: Array[f64, 2]) -> f64:\n    return x.sum()\n\n\n\
         def main() -> Raises[None, OSError | ValueError]:\n"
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

/// The import of `byplot` under matplotlib's usual name.
const PLOTS: &str = "import byplot as plt";

/// An error class is imported from the public module that offers it, not from the internal file
/// that defines it, whichever module the call was in.
#[test]
fn an_error_is_imported_from_the_public_module_that_offers_it() {
    let raising = [
        (
            "from astrobaryon.wcs import WCS\nimport fits",
            "print(WCS(fits.getheader(\"m31.fits\")).all_world2pix(Array([1.0]), Array([2.0]), 0))",
            "from astrobaryon.wcs import NoConvergence",
        ),
        (
            "from astrobaryon.nddata import extract_array",
            "print(extract_array(Array.zeros((9, 9)), (3, 3), (4.0, 4.0)))",
            "from astrobaryon.nddata import NoOverlapError",
        ),
        (
            "from astrobaryon.time import Time\nfrom astrobaryon.coordinates import AltAz, \
             EarthLocation, SkyCoord\nimport astrobaryon.units as u",
            "print(SkyCoord(1.0 * u.deg, 2.0 * u.deg).transform_to(AltAz(obstime=Time(60000.0, \
             format=\"mjd\"), location=EarthLocation(lat=1.0 * u.deg, lon=2.0 * u.deg, \
             height=3.0 * u.m))))",
            "from astrobaryon.utils.iers import IERSRangeError",
        ),
    ];
    for (imports, line, wanted) in raising {
        let found = notes(imports, &[line]);
        assert!(
            found
                .iter()
                .any(|note| note.starts_with(&format!("write `{wanted}`, then catch it"))),
            "{found:#?}"
        );
    }
}

/// matplotlib's short keywords are written in full, on methods with one form and with several.
#[test]
fn short_keywords_are_written_in_full() {
    let body = [
        "ax = plt.axes()",
        "ax.plot(Array([1.0]), Array([2.0]), lw=2.0, ls=\"--\", c=\"r\", ms=3.0)",
        "ax.axhline(1.0, lw=2.0)",
        "ax.scatter(Array([1.0]), Array([2.0]), edgecolors=\"k\")",
    ];
    assert_eq!(
        notes(PLOTS, &body),
        [
            "write the name in full: `linewidth=`",
            "write the name in full: `linestyle=`",
            "write the name in full: `color=`",
            "write the name in full: `markersize=`",
            "write the name in full: `linewidth=`",
            "leave it out: `byplot` does not change that yet",
        ]
    );
}

/// A dict of settings, matplotlib's form of `arrowprops` and `bbox`, is written back as the struct
/// that takes them, with the reader's own keys, whether it is given in place or named first; and the
/// arguments of `text` and `annotate` under another name say which.
#[test]
fn dicts_of_settings_are_written_as_structs() {
    let body = [
        "ax = plt.axes()",
        "ax.annotate(\"a\", (1, 2), (3, 4), arrowprops=dict(arrowstyle=\"->\", color=\"r\", lw=1.5))",
        "ax.annotate(\"a\", (1, 2), (3, 4), arrowprops={\"arrowstyle\": \"->\", \"lw\": 1.5})",
        "ax.text(1, 2, \"a\", bbox=dict(facecolor=\"red\", alpha=0.5))",
        "props = dict(boxstyle=\"round\", fc=\"wheat\", alpha=0.5)",
        "ax.annotate(\"a\", (1, 2), arrowprops=plt.FancyArrowPatch(\"->\", fc=\"r\"))",
        "ax.text(1, 2, \"a\", horizontalalignment=\"center\")",
        "ax.text(0.1, 0.9, \"a\", transform=ax.transAxes)",
    ];
    assert_eq!(
        notes(PLOTS, &body),
        [
            "write its keys as arguments: `arrowprops=plt.FancyArrowPatch(arrowstyle=\"->\", color=\"r\", linewidth=1.5)`",
            "write its keys as arguments: `arrowprops=plt.FancyArrowPatch(arrowstyle=\"->\", linewidth=1.5)`",
            "write its keys as arguments: `bbox=plt.FancyBboxPatch(facecolor=\"red\", alpha=0.5)`",
            "`byplot` takes a struct: `plt.FancyBboxPatch(boxstyle=\"round\", facecolor=\"wheat\", alpha=0.5)`",
            "write the name in full: `facecolor=`",
            "write the short name: `ha=`",
            "write at a place in the axes, 0 to 1 each way, with `ax.annotate(\"M31\", (0.05, 0.9), xycoords=\"axes fraction\")`",
        ]
    );
}

/// pyplot's figures and current axes, and a picture handed to `colorbar`, have another form.
#[test]
fn figures_and_colour_bars_have_another_form() {
    let body = [
        "wide = plt.figure(figsize=(8, 6))",
        "fig = plt.subplots(1, 1)",
        "ax = fig.axes[0]",
        "picture = fig.axes[0].imshow(Array.zeros((2, 2)))",
        "fig.axes[0].colorbar(picture)",
        "fig.axes[0].set(xlabel=\"x\")",
        "fig.colorbar(picture)",
        "ax.set_xticklabels([\"a\", \"b\"])",
    ];
    assert_eq!(
        notes(PLOTS, &body),
        [
            "`ax = plt.axes()` is a figure with one set of axes, and `fig = plt.subplots(1, 1, figsize=(8.0, 6.0))` one of another size, drawn on with `fig.axes[0].plot(x, y)`",
            "the figure keeps its axes: draw on them there, `fig.axes[0].plot(x, y)`",
            "`ax.colorbar(label=\"counts\")` shows the last image drawn on the axes, so it needs no picture",
            "write a call for each: `ax.set_xlabel(\"time\")`, `ax.set_ylabel(\"flux\")` and `ax.set_title(\"M31\")`",
            "the axes draw it, for their last image: `fig.axes[0].colorbar(label=\"counts\")`",
            "give the labels with the ticks, `ax.set_xticks(places, names)`, or leave the numbers out with `ax.tick_params(labelbottom=False, labelleft=False)`",
        ]
    );
}

/// The methods and attributes of `AstroPy`'s `Table` that a frame has under another name.
#[test]
fn table_methods_have_another_form() {
    let body = [
        "t: DataFrame[Star] = Table.read(\"stars.ecsv\")",
        "t.write(\"out.ecsv\")",
        "print(t.colnames)",
        "t.sort(\"mag\")",
        "q = QTable.read(\"stars.ecsv\")",
        "both = vstack([t.copy(), t])",
    ];
    assert_eq!(
        notes("from astrobaryon.table import QTable, Table, vstack", &body),
        [
            "it belongs to the class `Table`: `from astrobaryon.table import Table`, then `Table.write(t, \"stars.ecsv\", overwrite=True)`",
            "`t.columns` lists the names",
            "write `t.sort_values(\"a\")`, which gives a new table",
            "`Table` is both: a column whose field is a quantity, `flux: Quantity[u.mJy]`, keeps its unit",
            "write `concat([a, b])`, which is built in",
        ]
    );
}

/// A time holds no place, and an image of whole numbers is converted before it is measured.
#[test]
fn places_and_whole_numbers_are_given_where_they_are_used() {
    let body = [
        "site = EarthLocation(lat=1.0 * u.deg, lon=2.0 * u.deg, height=3.0 * u.m)",
        "print(Time(\"2026-01-01\", location=site))",
        "counts = Array([[1, 2], [3, 4]])",
        "print(total(counts))",
        "print(total(counts + 1))",
    ];
    let imports = "import astrobaryon.units as u\nfrom astrobaryon.coordinates import \
                   EarthLocation\nfrom astrobaryon.time import Time";
    assert_eq!(
        notes(imports, &body),
        [
            "a `Time` holds no place: give it to the call that needs one, as in `t.light_travel_time(star, location=site)`",
            "convert it: `counts.astype(f64)`",
            "convert it: `(counts + 1).astype(f64)`",
        ]
    );
}
