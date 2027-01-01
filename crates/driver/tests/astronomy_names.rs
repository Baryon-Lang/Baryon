//! The notes under the errors a script written for `AstroPy` and matplotlib meets first: each says
//! what to write in Baryon (roadmap 4.2.19.32, 4.2.19.47), and so do those of a beginner who forgets a unit
//! (roadmap 4.2.19.37) and those of a script for `Photutils` (roadmap 4.7.70).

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
                .any(|note| note.starts_with("write ") && note.contains(&format!("`{wanted}`"))),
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
        "ax.scatter(Array([1.0]), Array([2.0]), edgecolor=\"k\", lw=0.5)",
        "ax.imshow(Array.zeros((2, 2)), norm=plt.LogNorm())",
        "ax.hist2d(Array([1.0]), Array([2.0]), zorder=2)",
    ];
    assert_eq!(
        notes(PLOTS, &body),
        [
            "write the name in full: `linewidth=`",
            "write the name in full: `linestyle=`",
            "write the name in full: `color=`",
            "write the name in full: `markersize=`",
            "write the name in full: `linewidth=`",
            "write the name in full: `edgecolors=`",
            "write the name in full: `linewidths=`",
            "name it: `ax.imshow(data, norm=\"log\", vmin=1, vmax=1000)` spreads the colors as `LogNorm(1, 1000)` does",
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
        "left = setdiff(both, both)",
    ];
    assert_eq!(
        notes(
            "from astrobaryon.table import QTable, Table, setdiff, vstack",
            &body
        ),
        [
            "`Table` is both: a column whose field is a quantity, `flux: Quantity[u.mJy]`, keeps its unit",
            "write `a.merge(b[[\"name\"]], on=\"name\", how=\"left_anti\")`, the rows of `a` that `b` lacks",
            "write `concat([a, b])`, which is built in",
            "it belongs to the class `Table`: `from astrobaryon.table import Table`, then `Table.write(t, \"stars.ecsv\", overwrite=True)`",
            "`t.columns` lists the names",
            "write `t.sort_values(\"a\")`, which gives a new table",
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

/// A number without its unit, a unit where a number goes, or a unit of another kind, says what to
/// write.
#[test]
fn a_missing_or_wrong_unit_says_what_to_write() {
    let imports = "import astrobaryon.units as u\nimport byplot as plt\n\
                   from astrobaryon.coordinates import SkyCoord\n\
                   from astrobaryon.modeling.models import BlackBody\n\
                   from astrobaryon.time import Time";
    let body = [
        "a = SkyCoord(10.0, 20.0, unit=\"deg\")",
        "b = SkyCoord(10.0, 21.0, unit=\"deg\")",
        "print(a.separation(b) < 5.0)",
        "print(Time(\"2024-01-01\") + 5.0)",
        "print(Time(\"2024-01-01\") + 5.0 * u.km)",
        "print(Time(\"2024-01-01\") > 2460000.5)",
        "star = BlackBody(temperature=5000.0)",
        "days = Array([1.0, 2.0]) * u.day",
        "plt.axes().plot(days, Array([1.0, 2.0]))",
        "far: float = 3.0 * u.pc",
        "print((500.0 * u.nm).to(u.THz))",
        "print((500.0 * u.nm).to(u.s))",
    ];
    assert_eq!(
        notes(imports, &body),
        [
            "give the number its unit, `5.0 * u.arcsec`, or take the angle's, `.arcsec` or `.deg`",
            "a time takes a length of time, such as `5.0 * u.day` or `30.0 * u.min`",
            "a time takes a length of time, such as `5.0 * u.day` or `30.0 * u.min`",
            "a time compares with another time, such as `Time(\"2026-01-01\")` or `Time(2461041.5, format=\"jd\")`",
            "`temperature` takes a quantity: give the number its unit: `5000.0 * u.K`",
            "`x` takes plain numbers: `days.value` is the number alone, in `d`; `.to_value(...)` gives it in a unit you name",
            "`(3.0 * u.pc).value` is the number alone, in `pc`; `.to_value(...)` gives it in a unit you name",
            "a wavelength, a frequency and an energy of light convert with `.to(u.THz, equivalencies=u.spectral())`",
            "`nm` reduces to `0.000000001 m` and `s` to `s`",
        ]
    );
}

/// A unit spelled almost right names the unit, and one like no other the list of them.
#[test]
fn a_unit_spelled_almost_right_names_the_unit() {
    let body = [
        "print(3.0 * u.parsecs)",
        "print(2.0 * u.kev)",
        "print(1.0 * u.ly)",
        "print(1.0 * u.furlong)",
    ];
    assert_eq!(
        notes("import astrobaryon.units as u", &body),
        [
            "the unit is `u.parsec`",
            "the unit is `u.keV`",
            "the unit is `u.lyr`",
            "only a module's constants, such as `math.pi`, and most functions of `math` are read without a call; the language reference lists what `astrobaryon.units` has",
        ]
    );
}

/// `AstroPy`'s `Planck18` is a value, and `AstroBaryon`'s a function that makes it.
#[test]
fn a_cosmology_is_called_first() {
    let body = ["print(cosmo.age(0.0))", "print(cosmo.H0)"];
    assert_eq!(
        notes("from astrobaryon.cosmology import Planck18 as cosmo", &body),
        [
            "call it for the value it makes, as in `cosmo().age`",
            "call it for the value it makes, as in `cosmo().H0`",
        ]
    );
}

/// A variable that holds the function `Planck18` in place of a cosmology says to call it, in a call
/// of a method and in a read of a field; so does any function that takes nothing. One that takes a
/// value has no such advice.
#[test]
fn a_variable_that_holds_a_function_says_to_call_it() {
    let imports = "from astrobaryon.cosmology import Planck18";
    let body = [
        "cosmo = Planck18",
        "print(cosmo.age(0.0))",
        "print(cosmo.H0)",
        "f = total",
        "print(f.shape)",
    ];
    assert_eq!(
        notes(imports, &body),
        [
            "it is a function: call it for the value it makes, as in `cosmo().age`",
            "it is a function: call it for the value it makes, as in `cosmo().H0`",
            "a function is called; it has no attributes",
        ]
    );
}

/// An array written out with one axis where an image is needed is told that the axes differ, once,
/// and how to make a row or a column of it.
#[test]
fn an_array_with_too_few_axes_says_how_to_make_a_row() {
    let row = |value: &str| {
        format!(
            "the array has 1 axis, and 2 are needed: `{value}.reshape((1, -1))` is one row, and \
             `{value}.reshape((-1, 1))` one column"
        )
    };
    assert_eq!(
        notes(
            "from astrobaryon.nddata import NDData",
            &["d = NDData(Array([1.0, 2.0]))"]
        ),
        [row("Array([1.0, 2.0])")]
    );
    let body = [
        "a = Array([1.0, 2.0])",
        "print(total(a))",
        "b: Array[f64, 3] = Array([[1.0, 2.0], [3.0, 4.0]])",
        "c = Array.zeros((2, 3, 4))",
        "print(total(c))",
        "d: Array[f64, 1] = c",
    ];
    assert_eq!(
        notes("", &body),
        [
            row("a"),
            "the array has 2 axes, and 3 are needed".to_owned(),
            "the array has 3 axes, and 2 are needed: `c[0]` is its first part".to_owned(),
            "the array has 3 axes, and 1 is needed: `c.flatten()` holds all its elements in a row"
                .to_owned(),
        ]
    );
}

/// An angle in a unit that no definition of `Angle` takes converts to each of theirs equally well,
/// so the note names the units and shows the conversion to the first.
#[test]
fn an_angle_in_another_unit_says_to_convert_it() {
    let imports = "import astrobaryon.units as u\nfrom astrobaryon.coordinates import Angle";
    let note = |value: &str| {
        format!(
            "`angle` takes `deg`, `hourangle`, `rad`, `arcmin`, `arcsec`, `mas` or `uas`: convert \
             it to one of them, `{value}.to(u.deg)`"
        )
    };
    let body = [
        "a = Angle(30.0 * u.mrad)",
        "small = 30.0 * u.mrad",
        "b = Angle(angle=small)",
        "c = Angle(small.to(u.deg))",
    ];
    assert_eq!(
        notes(imports, &body),
        [note("(30.0 * u.mrad)"), note("small")]
    );
}

/// An image of whole numbers, as a camera writes, is told how it becomes one of floats, by the
/// overload that takes an image.
#[test]
fn an_image_of_whole_numbers_says_to_convert_it() {
    let body = [
        "image = Array([[1, 2], [3, 4]])",
        "print(sigma_clipped_stats(image))",
    ];
    assert_eq!(
        notes("from astrobaryon.stats import sigma_clipped_stats", &body),
        [
            "`data` takes `Array[f64, 1]` or `Array[f64, 2]` or `Array[f64, 3]`, found \
             `Array[i64, 2]`; convert it: `image.astype(f64)`"
        ]
    );
}

/// Every name of `Photutils`' older releases that a script has is answered with the name Baryon
/// takes, in a call, on a value and in a table, and only where there is such a name.
#[test]
fn the_older_names_of_photutils_say_the_newer_ones() {
    let imports = "from photutils.aperture import CircularAperture\n\
                   from photutils.detection import DAOStarFinder\n\
                   from photutils.segmentation import SourceCatalog, SourceFinder\n\
                   from photutils.segmentation import detect_sources";
    let pixels = "pixels = Array.zeros((9, 9))";
    let both = |name: &str| format!("write `{name}`: Photutils has both names, and Baryon one");
    let call = "finder = DAOStarFinder(threshold=3.0, fwhm=2.0, brightest=5)";
    assert_eq!(notes(imports, &[call]), [both("n_brightest")]);
    assert_eq!(
        notes(
            imports,
            &["finder = SourceFinder(npixels=9, progress_bar=False)"]
        ),
        [
            both("n_pixels"),
            "leave it out: no progress is shown".to_owned()
        ]
    );
    let found = [
        pixels,
        "segments = detect_sources(pixels, 1.0, 5)",
        "if segments is None:",
        "    return",
        "print(segments.nlabels)",
        "catalog = SourceCatalog(pixels, segments)",
        "print(catalog.xcentroid, catalog.semimajor_sigma, catalog.fluxfrac_radius(0.5))",
        "print(catalog.sky_centroid_ra_err, catalog.sky_centroid_dec_err)",
        "print(catalog.sky_centroid_win_ra_err, catalog.sky_centroid_win_dec_err)",
        "print(catalog.sky_centroid_quad_ra_err, catalog.sky_centroid_quad_dec_err)",
        "table = catalog.to_table()",
        "print(table.ycentroid, table[\"segment_fluxerr\"])",
    ];
    assert_eq!(
        notes(imports, &found),
        [
            "n_labels",
            "x_centroid",
            "semimajor_axis",
            "flux_radius",
            "sky_centroid_lon_err",
            "sky_centroid_lat_err",
            "sky_centroid_win_lon_err",
            "sky_centroid_win_lat_err",
            "sky_centroid_quad_lon_err",
            "sky_centroid_quad_lat_err",
            "y_centroid",
            "segment_flux_err"
        ]
        .map(both)
    );
    assert_eq!(
        notes(
            imports,
            &[
                pixels,
                "print(CircularAperture((4.0, 4.0), 2.0).do_photometry(pixels))"
            ]
        ),
        [
            "write `aperture_photometry(data, aperture)`, whose column `aperture_sum` has the \
             fluxes: `from photutils.aperture import aperture_photometry`"
        ]
    );
    // A table without the newer name lists its columns.
    let own = notes(
        "",
        &[
            "stars = DataFrame([Star(\"a\", 1.0)])",
            "print(stars.xcentroid)",
        ],
    );
    assert_eq!(own, ["its columns are `name`, `mag`"]);
}
