//! `fits.StreamingHDU` (roadmap 4.2.5.17), an image written piece by piece, against the files
//! `AstroPy` 8.0.3 writes, recorded in `tests/fixtures/fits_streaming/` by its `generate.py`.

use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// Images of the six types of pixels, one after the other in a file, and one left incomplete are
/// `AstroPy`'s files byte for byte; a piece that is too long or of another type, and a header that
/// no image fits, are refused and write nothing.
#[test]
fn pieces_make_the_files_astropy_makes() -> io::Result<()> {
    let program = include_str!("../fixtures/fits_streaming/main.byn");
    let directory = package("fits-streaming", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        include_str!("../fixtures/fits_streaming/main.txt")
    );
    let images = std::fs::read(directory.join("images.fits"))?;
    assert_eq!(
        images,
        include_bytes!("../fixtures/fits_streaming/images.fits")
    );
    let short = std::fs::read(directory.join("short.fits"))?;
    assert_eq!(
        short,
        include_bytes!("../fixtures/fits_streaming/short.fits")
    );
    Ok(())
}

/// The page's example runs and prints the output the page shows.
#[test]
fn the_page_s_example_of_an_image_in_pieces_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/data-files.md");
    let section = page.split("### Writing an image piece by piece\n").nth(1);
    let section = section.unwrap_or_default();
    let block = |fence: &str| {
        let text = section.split(fence).nth(1).unwrap_or_default();
        &text[..text.find("```").unwrap_or_default()]
    };
    let (shown, _) = super::time_columns::run("fits-pieces", block("```python\n"), &[], &[])?;
    assert_eq!(shown, block("```text\n"));
    Ok(())
}
