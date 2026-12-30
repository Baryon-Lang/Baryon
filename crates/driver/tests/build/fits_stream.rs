//! `fits.StreamingHDU`, an image written to a FITS file piece by piece (roadmap 4.2.5.15), against
//! the files of `tests/fixtures/fits_stream/` that `AstroPy` 8.0.3 wrote with its `generate.py`.
//! The programs run under Valgrind on Linux.

use super::time_columns::{fixture, run};
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;

/// Pieces of any shape, two HDUs in one file and an extension in a new one make `AstroPy`'s files
/// byte for byte; and more data than the header promises, another type of number, and headers and
/// names that will not do are refused.
#[test]
fn pieces_make_astropy_s_file() -> io::Result<()> {
    let program = include_str!("../fixtures/fits_stream/main.byn");
    let (shown, written) = run("fits-stream", program, &[], &["made.fits", "small.fits"])?;
    assert_eq!(shown, include_str!("../fixtures/fits_stream/main.txt"));
    let expected = fs::read(fixture("fits_stream/whole.fits"))?;
    assert!(written[0] == expected, "made.fits differs from whole.fits");
    let expected = fs::read(fixture("fits_stream/extension.fits"))?;
    assert!(
        written[1] == expected,
        "small.fits differs from extension.fits"
    );
    Ok(())
}

/// The page's example runs and prints the output the page shows.
#[test]
fn the_page_s_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/data-files.md");
    let section = page.split("### Writing an image piece by piece").nth(1);
    let block = |fence: &str| {
        let text = section.and_then(|section| section.split(fence).nth(1));
        let text = text.unwrap_or_default();
        &text[..text.find("```").unwrap_or_default()]
    };
    let (shown, _) = run("fits-stream-page", block("```python\n"), &[], &[])?;
    assert_eq!(shown, block("```text\n"));
    Ok(())
}

/// What no FITS image holds is refused when compiling.
#[test]
fn a_piece_is_an_array() -> io::Result<()> {
    let source = "import fits\n\n\ndef more(hdu: InOut[fits.StreamingHDU]):\n    \
                  hdu.write([1.0, 2.0])\n";
    let directory = package("fits-stream-list", &[("main.byn", source)])?;
    let (output, _) = baryon_build(&directory)?;
    let shown = stderr(&output);
    assert!(
        shown.starts_with(
            "error: `hdu.write` takes an `Array` of integers or floats, found `list[f64]`"
        ),
        "{shown}"
    );
    Ok(())
}
