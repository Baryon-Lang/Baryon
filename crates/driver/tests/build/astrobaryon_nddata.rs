//! `AstroBaryon`'s cutouts, `astrobaryon.nddata` (roadmap 4.2.15.1), against the results
//! `AstroPy` 8.0.3 recorded in `tests/fixtures/nddata/`, and `AstroPy`'s errors.

use super::examples::prints;
use super::{Scratch, baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// `Cutout2D` gives `AstroPy`'s cutouts, positions, centres, bounding boxes, origins and
/// moved world coordinate systems in 240 recorded cases, or its error, to the bit; a sky
/// position's pixel within 1e-8 pixels.
#[test]
fn cutouts_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/nddata/cutouts.byn");
    let directory = package("astrobaryon-cutouts", &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/nddata");
    fs::copy(fixtures.join("cutouts.txt"), directory.join("cutouts.txt"))?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// A sky position or an angle without a world coordinate system, an unknown mode, a position
/// that is not finite, no overlap and a partial one in `"strict"` mode raise `AstroPy`'s
/// errors with its messages, from each function that places one array on another.
#[test]
fn bad_cutouts_raise_astropy_s_errors() -> io::Result<()> {
    prints(
        "astrobaryon-cutout-errors",
        include_str!("../fixtures/nddata/errors.byn"),
        "wcs must be input if position is a SkyCoord\n\
         wcs must be input if any element of size has angular units\n\
         Valid modes are 'partial', 'trim', and 'strict'.\n\
         Input position contains invalid values (NaNs or infs).\n\
         NoOverlapError: Arrays do not overlap.\n\
         PartialOverlapError: Arrays overlap only partially.\n\
         Mode can be only \"partial\", \"trim\", or \"strict\".\n\
         NoOverlapError: Arrays do not overlap.\n\
         PartialOverlapError: Arrays overlap only partially.\n\
         NoOverlapError: Arrays do not overlap.\n",
    )
}

/// The reference page's example runs and prints the output the page shows.
#[test]
fn the_nddata_page_s_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-nddata.md");
    let block = page.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = page.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("astrobaryon-nddata-page", program, shown)
}

/// The reference page's `NDData` and `CCDData` example runs and prints the output the page
/// shows. It runs in its own package, since it writes `frame.fits`.
#[test]
fn the_nddata_page_s_container_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-nddata.md");
    let block = page.split("```python\n").nth(2).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = page.split("```text\n").nth(2).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    let directory = package("astrobaryon-nddata-containers", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert_eq!(stderr(&ran), "");
    assert_eq!(String::from_utf8_lossy(&ran.stdout), shown);
    Ok(())
}

/// The reference page's example of `header` and `to_hdu` runs and prints the output the page
/// shows. It writes `night.fits`, so it runs in its own package.
#[test]
fn the_nddata_page_s_hdu_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-nddata.md");
    let section = page.split("### The header and the HDUs").nth(1);
    let block = section.unwrap_or_default().split("```python\n").nth(1);
    let (program, after) = block
        .unwrap_or_default()
        .split_once("```")
        .unwrap_or_default();
    let shown = after.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    let directory = package("astrobaryon-nddata-hdus", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert_eq!(stderr(&ran), "");
    assert_eq!(String::from_utf8_lossy(&ran.stdout), shown);
    Ok(())
}

/// Builds the fixture program `name` from `tests/fixtures/nddata/` in a package with copies of
/// the fixture files `files`, runs it there, and gives its output and the package, kept until
/// the caller drops it.
fn run_with(name: &str, files: &[&str]) -> io::Result<(String, Scratch)> {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/nddata");
    let program = fs::read_to_string(fixtures.join(name))?;
    let directory = package(&format!("astrobaryon-{name}"), &[("main.byn", &program)])?;
    for file in files {
        fs::copy(fixtures.join(file), directory.join(file))?;
    }
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    Ok((String::from_utf8_lossy(&ran.stdout).into_owned(), directory))
}

/// `NDData` keeps each of 5,584 unit texts as `AstroPy`'s `str(Unit(text))` writes it, or
/// raises its message: hand-picked texts, every name in its registry, 400 random products,
/// quotients and powers, and 431 products that hold units whose own product is 1 or near it
/// (roadmap 1.9.2054, issue #1971); and an uncertainty's unit ends up as `AstroPy`'s, or raises its
/// message, in 60 random cases (card 204).
#[test]
fn units_and_uncertainties_match_astropy() -> io::Result<()> {
    let (printed, _) = run_with("units.byn", &["units.txt", "uncertainties.txt"])?;
    assert_eq!(printed, "done\n");
    Ok(())
}

/// A unit whose powers no step could hold in an `i64`, written so, multiplied together, raised
/// again or squared for a variance, raises `ValueError`, and so does a decimal power that is no
/// simple fraction; `AstroPy` reads them. A release build used to drop the unit or keep a wrong
/// power (issue #1779). A number whose power is past the largest `f64` raises `AstroPy`'s error,
/// where it gave an infinite unit (issue #1962).
#[test]
fn powers_past_the_limit_raise() -> io::Result<()> {
    let limit = "a power's numerator and denominator can be at most 2147483647.";
    let too_large = "int too large to convert to float";
    let printed = [
        format!("'m**9223372036854775807 m**1' did not parse as unit: {limit}"),
        format!("'m**5000000000000000000' did not parse as unit: {limit}"),
        format!("'(m**10000000000)**10000000000' did not parse as unit: {limit}"),
        format!("'m(1/1000000000) m(1/1000000001)' did not parse as unit: {limit}"),
        format!("'m2147483647 m' did not parse as unit: {limit}"),
        "'m(0.123456)' did not parse as unit: the power 0.123456 is not a fraction with a \
         denominator up to 100."
            .to_owned(),
        "m2147483647".to_owned(),
        format!("'10**400 m' did not parse as unit: {too_large}"),
        format!("'10**309' did not parse as unit: {too_large}"),
        format!("'10+400 m' did not parse as unit: {too_large}"),
        format!("'5 10**400 m' did not parse as unit: {too_large}"),
        "1e+308 m".to_owned(),
        "inf m".to_owned(),
        format!("'m2000000000' did not parse as unit: {limit}"),
    ];
    prints(
        "astrobaryon-unit-limits",
        include_str!("../fixtures/nddata/limits.byn"),
        &(printed.join("\n") + "\n"),
    )
}

/// `CCDData.write` writes `AstroPy`'s files byte for byte, mask, uncertainty, `BUNIT` and
/// history card included, and `CCDData.read` reads `AstroPy`'s files as it does: unit, cards,
/// world coordinate system, uncertainty and mask of any number type, the first image after an
/// empty primary HDU, a blank `BUNIT`, the first extension of a name, and its errors for a bad
/// `BUNIT` or none.
#[test]
fn ccd_files_match_astropy() -> io::Result<()> {
    let written = ["written_1.fits", "written_2.fits", "written_3.fits"];
    let read = ["read_1.fits", "read_2.fits", "read_3.fits"];
    let more = ["read_4.fits", "read_5.fits", "read_6.fits"];
    let masks = ["read_7.fits", "read_8.fits", "read_9.fits"];
    let files: Vec<&str> = written
        .iter()
        .chain(&read)
        .chain(&more)
        .chain(&masks)
        .copied()
        .collect();
    let (printed, directory) = run_with("ccd.byn", &files)?;
    assert_eq!(printed, include_str!("../fixtures/nddata/read.txt"));
    for (index, file) in written.iter().enumerate() {
        let ours = fs::read(directory.join(format!("ours_{}.fits", index + 1)))?;
        assert!(ours == fs::read(directory.join(file))?, "{file} differs");
    }
    Ok(())
}

/// `CCDData.to_hdu` gives the HDUs `AstroPy` 8.0.3 gives, each file the same to the byte, with the
/// parts left out or named otherwise, the uncertainty's kind in another card and the image as an
/// extension; and `header`, `size`, `ndim`, `write` and `read` with those names, and `read` of an
/// HDU by its name, give what `AstroPy`'s do (roadmap 4.2.19.30).
#[test]
fn ccd_hdus_match_astropy() -> io::Result<()> {
    let files = [
        "written_1.fits",
        "written_2.fits",
        "written_3.fits",
        "read_1.fits",
        "read_3.fits",
        "read_6.fits",
        "read_7.fits",
        "read_9.fits",
    ];
    let (printed, _) = run_with("ccd_hdus.byn", &files)?;
    assert_eq!(printed, include_str!("../fixtures/nddata/ccd_hdus.txt"));
    Ok(())
}

/// `CCDData.add`, `subtract`, `multiply` and `divide` give `AstroPy`'s unit, mask, pixels and
/// uncertainty to the bit in 400 random cases: the three kinds of uncertainty, one or none of
/// them, correlations, plain arrays and numbers, repeated rows and columns, and the pairs of
/// units and kinds `AstroPy` refuses.
#[test]
fn ccd_arithmetic_matches_astropy() -> io::Result<()> {
    let (printed, _) = run_with("arithmetic.byn", &["arithmetic.txt"])?;
    assert_eq!(printed, "done\n");
    Ok(())
}

/// `CCDData` arithmetic's messages, and what it gives where `AstroPy` stops: a smaller image's
/// mask and uncertainty are repeated, and a correlation with an exact image changes nothing.
#[test]
fn ccd_arithmetic_at_its_edges() -> io::Result<()> {
    let (printed, _) = run_with("arithmetic_edges.byn", &[])?;
    let shown = "\
Can only apply 'add' function to quantities with compatible dimensions, not 'adu' and 'electron'
Can only apply 'add' function to quantities with compatible dimensions, not 'Jy' and 'm'
the uncertainties 'std' and 'var' are of two kinds: give both images the same kind
operands could not be broadcast together with shapes (2,2) (3,3) 
Unit adu of uncertainty incompatible with unit adu2 of data
handle_meta must be 'first_found' or None, not 'last'
[[2. 4.]
 [2. 4.]]
[[False  True]
 [False  True]]
std adu
[[1. 3.]
 [1. 3.]]
[[2. 2.]
 [2. 2.]]
[[ True  True]
 [ True  True]]
std adu2
[[2. 2.]
 [2. 2.]]
[[3. 3.]
 [3. 3.]]
ivar 1 / adu2
[[4. 4.]
 [4. 4.]]
True False
";
    assert_eq!(printed, shown);
    Ok(())
}

/// The reference page's reduction of a CCD frame runs and prints the output the page shows,
/// which is `AstroPy`'s.
#[test]
fn the_nddata_page_s_arithmetic_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-nddata.md");
    let block = page.split("```python\n").nth(3).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = page.split("```text\n").nth(4).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("astrobaryon-nddata-arithmetic", program, shown)
}

/// Sizes and positions `AstroPy` refuses or cuts to nothing.
const EDGES: &str = "\
from astrobaryon.nddata import Cutout2D, NoOverlapError, PartialOverlapError
from math import inf, nan


def shown(position: tuple[f64, f64], size: tuple[f64, f64], mode: str) -> None:
    image: Array[f64, 2] = Array.zeros((10, 10))
    try:
        cutout = Cutout2D(image, position, size, mode=mode)
        print(cutout.shape, cutout.bbox_original, cutout.input_position_cutout)
    except ValueError as error:
        print(error.message)
    except NoOverlapError as error:
        print(error.message)
    except PartialOverlapError as error:
        print(error.message)


def main() -> None:
    shown((3.0, 3.0), (-2.0, 3.0), \"trim\")
    shown((3.0, 3.0), (3.0, -2.0), \"strict\")
    shown((3.0, 3.0), (-2.0, 3.0), \"partial\")
    shown((3.0, 3.0), (nan, 3.0), \"trim\")
    shown((3.0, 3.0), (3.0, inf), \"trim\")
    shown((3.0, 3.0), (1.0e30, 3.0), \"trim\")
    shown((1.0e30, 3.0), (3.0, 3.0), \"trim\")
";

/// A cutout with a negative side is empty, as `AstroPy`'s is, and a size that is not finite or
/// is too large raises, where each stopped the program (roadmap 1.9.2004, issue #1861).
#[test]
fn cutouts_of_impossible_sizes_are_empty_or_raise() -> io::Result<()> {
    prints(
        "astrobaryon-nddata-edges",
        EDGES,
        "(0, 3) ((4, 1), (2, 4)) (1.0, -1.0)\n\
         (3, 0) ((2, 4), (4, 1)) (-1.0, 1.0)\n\
         negative dimensions are not allowed\n\
         cannot convert float NaN to integer\n\
         cannot convert float infinity to integer\n\
         a side of 1e+30 pixels is too large\n\
         Arrays do not overlap.\n",
    )
}

/// `CCDData.read` still reads the image when its world coordinate system is not built yet: `wcs`
/// is None, and the cards stay in `meta`. A TPV system with both its scales is built.
#[test]
fn an_unbuilt_wcs_leaves_its_cards() -> io::Result<()> {
    let (printed, _) = run_with("unbuilt_wcs.byn", &[])?;
    assert_eq!(
        printed,
        "RA---TPV 0.01 6.0 True\nFalse False False\n\
         RA---TAN 0.01 6.0 True\nFalse False False\n"
    );
    Ok(())
}

/// `CCDData.read` and `write` keep an image's reference time: an `MJDREF` other than 0, or a 0
/// beside another card about that time, stays in `meta`, and no `MJDREF` of 0 is written over it
/// or beside `MJDREFI`, `MJDREFF` or `DATEREF`. `AstroPy` keeps a whole `MJDREF` in its `WCS` and
/// writes it back from there; ours stays in `meta`.
#[test]
fn an_image_keeps_its_reference_time() -> io::Result<()> {
    let (printed, _) = run_with("reference_time.byn", &[])?;
    assert_eq!(
        printed,
        "none False\n  meta:\n  file: MJDREF = 0.0\n\
         zero False\n  meta:\n  file: MJDREF = 0.0\n\
         half False\n  meta: MJDREF = 51544.5\n  file: MJDREF = 51544.5\n\
         whole False\n  meta: MJDREF = 51544.0\n  file: MJDREF = 51544.0\n\
         integer False\n  meta: MJDREF = 51544\n  file: MJDREF = 51544\n\
         parts False\n  meta: MJDREFI = 51544 MJDREFF = 0.5\n  \
         file: MJDREFI = 51544 MJDREFF = 0.5\n\
         date False\n  meta: DATEREF = '2000-01-01'\n  file: DATEREF = '2000-01-01'\n\
         beside_date False\n  meta: MJDREF = 0.0 DATEREF = '2000-01-01'\n  \
         file: MJDREF = 0.0 DATEREF = '2000-01-01'\n\
         beside_parts False\n  meta: MJDREF = 0.0 MJDREFI = 51544 MJDREFF = 0.5\n  \
         file: MJDREF = 0.0 MJDREFI = 51544 MJDREFF = 0.5\n",
    );
    Ok(())
}

/// `CCDData.write` and `fits.writeto` leave `BLANK` out of an image of floats, where the FITS
/// standard forbids it, and keep it in one of whole numbers. `AstroPy` 8.0.3 keeps it in both
/// and warns of an invalid keyword (issue #2084, roadmap 1.9.1422).
#[test]
fn a_missing_pixel_s_number_is_written_with_whole_numbers_only() -> io::Result<()> {
    let (printed, _) = run_with("blank.byn", &[])?;
    assert_eq!(
        printed,
        "whole.fits True [nan  2.]\n\
         single.fits False [-3.2768e+04  2.0000e+00]\n\
         double.fits False [-3.2768e+04  2.0000e+00]\n\
         True\n\
         ccd.fits False [nan  2.]\n",
    );
    Ok(())
}

/// A product or quotient with an exact image has `AstroPy` 8.0.3's uncertainty where a pixel is
/// NaN or infinite: the exact image's term, 0 times that pixel, made it NaN (roadmap 1.9.2117,
/// issue #2147). With both uncertainties, NaN is `AstroPy`'s too.
#[test]
fn an_exact_image_leaves_its_term_out() -> io::Result<()> {
    let program = r#"from math import inf, nan
from astrobaryon.nddata import CCDData, InverseVariance, StdDevUncertainty, Uncertainty


def errors_of(held: Uncertainty | None) -> None:
    if held is not None:
        print(held.array[0, 0], held.array[0, 1], held.array[0, 2])


def shown(result: CCDData) -> None:
    errors_of(result.uncertainty)


def main() -> Raises[None, ValueError]:
    pixels = Array([[nan, inf, 2.0]])
    others = Array([[3.0, 4.0, -inf]])
    errors = Array([[0.5, 0.25, 2.0]])
    exact = CCDData(others, unit="adu")
    std = CCDData(pixels, StdDevUncertainty(errors), unit="adu")
    shown(std.multiply(exact))
    shown(exact.multiply(std))
    shown(std.divide(exact))
    shown(exact.divide(std))
    shown(std.multiply(CCDData(others, StdDevUncertainty(errors), unit="adu")))
    inverse = CCDData(pixels, InverseVariance(errors), unit="adu")
    shown(inverse.multiply(exact, uncertainty_correlation=0.5))
    shown(inverse.divide(exact))
"#;
    prints(
        "nddata-exact-image",
        program,
        "\
1.5 1.0 inf
1.5 1.0 inf
0.16666666666666666 0.0625 nan
nan 0.0 inf
nan inf inf
0.05555555555555555 0.015625 0.0
4.5 4.0 nan
",
    )
}

/// `NDDataRef` has `AstroPy` 8.0.3's pixels, unit, uncertainty, mask and cards for every operation
/// on images with and without a unit and with each kind of uncertainty, a slice and an unknown
/// uncertainty kept as it is; `represent_as` turns each kind into each other as `AstroPy` does
/// (roadmap 4.2.15.9).
#[test]
fn images_without_a_unit_match_astropy() -> io::Result<()> {
    prints(
        "astrobaryon-nddataref",
        include_str!("../fixtures/nddata/ref.byn"),
        include_str!("../fixtures/nddata/ref.txt"),
    )
}

/// An uncertainty of an unknown kind is refused where something would have to be worked out from
/// it or a file would hold it, and so are units and shapes that do not go together.
#[test]
fn what_nddataref_refuses_says_why() -> io::Result<()> {
    prints(
        "astrobaryon-nddataref-errors",
        include_str!("../fixtures/nddata/ref_errors.byn"),
        include_str!("../fixtures/nddata/ref_errors.txt"),
    )
}

/// The reference page's `NDDataRef` example runs and prints the output the page shows.
#[test]
fn the_nddata_page_s_nddataref_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-nddata.md");
    let section = page.split("### Images without a unit").nth(1);
    let block = section.unwrap_or_default().split("```python\n").nth(1);
    let (program, after) = block
        .unwrap_or_default()
        .split_once("```")
        .unwrap_or_default();
    let shown = after.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("astrobaryon-nddataref-page", program, shown)
}

/// A quotient's uncertainty has the bits of dividing by `by ** 4.0`, one image over another, a row
/// and a single number, for numbers the fast fourth power settles, for those it leaves to `**`,
/// zero, NaN, infinity and sizes past its range, and for whole numbers (roadmap 4.2.15.12).
#[test]
fn a_quotient_s_uncertainty_has_the_bits_of_its_formula() -> io::Result<()> {
    let program = r#"from astrobaryon.nddata import CCDData, VarianceUncertainty
from math import inf, isnan, nan


def differing(by: Array[f64, 2]) -> Raises[int, ValueError]:
    image: Array[f64, 2] = Array.ones((60, 50)) * 3.5
    spread = image * 0.1
    quotient = CCDData(image, unit="adu", uncertainty=VarianceUncertainty(spread)).divide(by)
    count = 0
    match quotient.uncertainty:
        case None:
            return -1
        case found:
            for i in range(60):
                for j in range(50):
                    pixel = by[i % by.shape[0], j % by.shape[1]]
                    wanted = abs(pixel * pixel * spread[i, j]) / pixel ** 4.0
                    got = found.array[i, j]
                    if got != wanted and not (isnan(got) and isnan(wanted)):
                        count += 1
    return count


def main() -> Raises[None, ValueError]:
    by: Array[f64, 2] = Array.zeros((60, 50))
    for i in range(60):
        for j in range(50):
            by[i, j] = 0.7 + ((i * 7919 + j * 104729) % 10007) / 10007.0
    whole: Array[f64, 2] = Array.zeros((60, 50))
    for i in range(60):
        for j in range(50):
            whole[i, j] = f64(9742 + 50 * i + j)
    odd = by.copy()
    edges = [0.0, -0.0, nan, inf, -inf, 1e80, -1e-70, 5e-324, 1e60, 1e-60, -2.5]
    for k in range(len(edges)):
        odd[3 * k, 4 * k] = edges[k]
    print(differing(by), differing(whole), differing(odd))
    print(differing(by[:1, :].copy()), differing(by[:1, :1].copy()))

"#;
    prints("astrobaryon-quotient-spread", program, "0 0 0\n0 0\n")
}

/// `CCDData.read` reads the same mask from bytes, from bytes a card gives other values, from other
/// whole numbers and from floats, and refuses one of another shape (roadmap 4.2.15.12).
#[test]
fn a_mask_is_read_from_every_kind_of_image() -> io::Result<()> {
    let program = r#"import fits
from fits import VerifyError
from astrobaryon.nddata import CCDData


def shown() -> Raises[None, ValueError | OSError | KeyError]:
    try:
        ccd = CCDData.read("masked.fits")
        match ccd.mask:
            case None:
                print("none")
            case found:
                print(found[0, 0], found[0, 1], found[1, 2], found.sum(), ccd.unit, ccd.data.sum())
    except ValueError as error:
        print(error)


def main() -> Raises[None, ValueError | OSError | KeyError | VerifyError]:
    header = fits.Header()
    header["BUNIT"] = "adu"
    first = fits.PrimaryHDU(Array.ones((2, 3)), header)
    flags: Array[f64, 2] = Array([[0.0, 1.0, 0.0], [0.0, 0.0, 200.0]])
    fits.HDUList([first.copy(), fits.ImageHDU(flags.astype(u8), name="MASK")]).writeto("masked.fits", overwrite=True)
    shown()
    fits.HDUList([first.copy(), fits.ImageHDU(flags.astype(i16), name="MASK")]).writeto("masked.fits", overwrite=True)
    shown()
    fits.HDUList([first.copy(), fits.ImageHDU(flags, name="MASK")]).writeto("masked.fits", overwrite=True)
    shown()
    # Signed bytes are stored as unsigned ones 128 higher, with a `BZERO` card.
    fits.HDUList([first.copy(), fits.ImageHDU((flags * 0.5).astype(i8), name="MASK")]).writeto("masked.fits", overwrite=True)
    shown()
    fits.HDUList([first.copy(), fits.ImageHDU(flags[:, :2].astype(u8), name="MASK")]).writeto("masked.fits", overwrite=True)
    shown()
"#;
    let bytes = "False True True 2 adu 6.0\n".repeat(3);
    let signed = "False False True 1 adu 6.0\n";
    let refused = "dimensions of mask (2, 2) and data (2, 3) do not match\n";
    prints(
        "astrobaryon-ccd-masks",
        program,
        &format!("{bytes}{signed}{refused}"),
    )
}
