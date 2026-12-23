//! `AstroBaryon`'s colour images and `hist` (roadmap 4.2.10.4), against the results `AstroPy`
//! 8.0.3 recorded in `tests/fixtures/astrobaryon_colour_images/`, and `AstroPy`'s errors.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// The bounds `colour.byn` reads, between two bytes and between two stretched values: none on
/// Linux, where `asinh` is glibc's, as `NumPy`'s was when recording; elsewhere one byte, for a
/// value on the edge between two, and 1e-14 relative.
fn tolerance() -> &'static str {
    if cfg!(target_os = "linux") {
        "0 0"
    } else {
        "1 1e-14"
    }
}

/// `make_rgb`, `make_lupton_rgb`, the older mappings and the Lupton stretches give `AstroPy`'s
/// bytes and values in 72 recorded cases, within [`tolerance`].
#[test]
fn colour_images_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/astrobaryon_colour_images/colour.byn");
    let directory = package("astrobaryon-colour-images", &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let recorded = fixtures.join("astrobaryon_colour_images/colour.txt");
    fs::copy(recorded, directory.join("colour.txt"))?;
    fs::write(directory.join("tolerance.txt"), tolerance())?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "72 cases done\n");
    Ok(())
}

/// Images and settings `AstroPy` refuses raise its messages, a colour image is written as a PNG
/// file, and `hist` returns `AstroPy`'s counts and edges.
#[test]
fn bad_colour_images_raise_astropy_s_errors() -> io::Result<()> {
    prints(
        "astrobaryon-colour-image-errors",
        include_str!("../fixtures/astrobaryon_colour_images/errors.byn"),
        "The image shapes must match. r: (2, 3), g: (2, 3) b: (2, 2)\n\
         please provide 1 or 3 instances for interval.\n\
         please provide 1 or 3 values for minimum.\n\
         filename must end in .png, got sky.jpg\n\
         Stretch must be non-negative! stretch=-1.0\n\
         Q must be non-negative! Q=-2.0\n\
         float division by zero\n\
         2.0 0.1\n\
         2.0 10000000000.0\n\
         [0.4186084 0.4186084 0.4186084]\n\
         you must provide an image if you don't set both minimum and maximum\n\
         minimum and maximum values must not be equal\n\
         please provide 1 or 3 values for minimum.\n\
         minimum and maximum values must not be equal\n\
         Input 'image' must be a single image or a stack/3xMxN array of 3 images! image.shape=(2, 3, 4)\n\
         [173  86   0] True [80 78 71]\n\
         scott [6. 2.] [1.         5.45649105 9.9129821 ] 2\n\
         blocks [8.] [1. 8.] 1\n\
         Histogram has too many bins: 2. Use max_bins to increase the number of allowed bins or range to restrict the histogram range.\n\
         unrecognized bin code: 'best'\n\
         [1. 2.] [0. 2. 4.]\n\
         [1. 2.] [0.  1.5 9. ]\n\
         Histogram has too many bins: 100001. Use max_bins to increase the number of allowed bins or range to restrict the histogram range.\n",
    )
}

/// The reference page's example of a colour image and a histogram runs and prints the output the
/// page shows.
#[test]
fn the_visualization_page_s_colour_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-visualization.md");
    let section = page.split("## Colour images").nth(1).unwrap_or_default();
    let block = section.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = section.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("astrobaryon-colour-images-page", program, shown)
}
