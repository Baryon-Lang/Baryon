//! The example FITS viewer, `docs/examples/fits_viewer.byn` (roadmap 4.6.10.3): its functions called
//! without a window on every system, and the whole program used on a screen of the test's own.

#[cfg(target_os = "linux")]
use super::gui::wait_for;
#[cfg(target_os = "linux")]
use super::window::{Screen, build};
use super::{baryon_build, package, stderr};
use std::io;
#[cfg(target_os = "linux")]
use std::path::Path;
use std::process::Command;

/// The program itself.
const VIEWER: &str = include_str!("../../../../docs/examples/fits_viewer.byn");

/// A `main` in place of the viewer's: it measures stars of a known flux, one beside the click, one
/// at the image's edge and one with a dead pixel; reads images with and without a place in the sky;
/// and draws one of four pixels with each stretch.
const CHECKS: &str = r#"
def star_field(rows: int, columns: int, stars: list[tuple[f64, f64, f64]]) -> Array[f32, 2]:
    """A sky of 100 with a slight ripple in place of noise, and Gaussian `stars` of a width of 3.53
    pixels, each its column, its row and its whole flux."""
    values: Array[f32, 2] = Array.zeros((rows, columns), dtype=f32)
    for row in range(rows):
        for column in range(columns):
            values[row, column] = f32(100.0 + 0.5 * float((row * 7 + column * 3) % 5 - 2))
    for x, y, flux in stars:
        for row in range(max(int(y) - 12, 0), min(int(y) + 13, rows)):
            for column in range(max(int(x) - 12, 0), min(int(x) + 13, columns)):
                far = (float(column) - x) ** 2 + (float(row) - y) ** 2
                peak = flux / (2.0 * math.pi * 2.25)
                values[row, column] += f32(peak * math.exp(-far / 4.5))
    return values


def say(star: Star | None) -> None:
    """Prints a measured star."""
    if star is None:
        print("no star")
    else:
        print(f"{star.x:.2f} {star.y:.2f} {star.flux:.0f} {star.sky:.1f} {star.fwhm:.2f} {star.whole}")


def main() -> Raises[None, KeyError | OSError | ValueError | fits.VerifyError]:
    values = star_field(60, 80, [(40.3, 30.8, 5000.0), (1.0, 20.0, 5000.0), (60.0, 45.0, 5000.0)])
    values[45, 61] = f32(math.nan)
    values[0, 79] = f32(math.nan)
    say(measure(values, 43.0, 29.0, 6.0))  # beside a star
    say(measure(values, 0.0, 23.0, 6.0))  # beside one at the edge
    say(measure(values, 60.0, 45.0, 6.0))  # one with a dead pixel
    say(measure(values, 20.0, 50.0, 6.0))  # none
    say(measure(values, 79.0, 0.0, 2.0))  # a corner without a value
    empty: Array[f32, 2] = Array.fill((9, 9), f32(math.nan))
    say(measure(empty, 4.0, 4.0, 6.0))
    say(measure(values, 500.0, -500.0, 6.0))  # outside the image
    print(place(Sky(values.copy(), make_wcs((60, 80), galactic=True)), 40.0, 30.0))
    print(limits(empty, 0), limits(empty, 1), limits(empty, 2))
    fits.writeto("plain.fits", values, overwrite=True)
    header = make_wcs((60, 80)).to_header()
    cube: Array[f32, 3] = Array.zeros((2, 3, 4), dtype=f32)
    fits.HDUList([
        fits.PrimaryHDU(), fits.ImageHDU(cube), fits.ImageHDU(values, header, name="SCI")
    ]).writeto("placed.fits", overwrite=True)
    fits.CompImageHDU(values, compression_type="GZIP_1", quantize_level=0.0).writeto("packed.fits.fz", overwrite=True)
    fits.writeto("cube.fits", cube, overwrite=True)
    for name in ["plain.fits", "placed.fits", "packed.fits.fz", "cube.fits"]:
        try:
            sky = read_sky(name)
            print(name, sky.values.shape, under(sky, (40.0, 30.0)))
            print(under(sky, (79.0, 0.0))[1], under(sky, (80.0, 0.0)))
        except ValueError as error:
            print(name, error)
    print(words(Star(3.0, 4.0, 50.0, 2.0, 1.0, math.nan, True)))
    try:
        print(read_sky("plain.fits.gz").values.shape)
    except ValueError as error:
        print(error.message)
    for rule in range(3):
        print(limits(values, rule))
    small: Array[f32, 2] = Array.zeros((2, 2), dtype=f32)
    small[1, 0] = 4.0
    small[1, 1] = f32(math.nan)
    small[0, 1] = 1.0
    for stretch in range(4):
        picture: Array[u8, 3] = Array.zeros((2, 2, 3), dtype=u8)
        draw(picture, small, 0.0, 4.0, shades(stretch, False))
        print(picture[0, 0, 0], picture[0, 1, 0], picture[0, 1, 1], picture[1, 0, 0], picture[1, 1, 0])
"#;

/// What that program prints. Each star's whole flux is 5000. `AstroPy` 8.0.3 gives the same
/// two places in the sky, the first from Galactic coordinates.
const FOUND: &str = "\
40.30 30.80 4998 100.0 3.52 True
1.43 20.00 4230 100.0 3.18 False
59.94 45.00 4714 100.0 3.61 False
no star
no star
no star
no star
06:18:33.13 +12:42:33.6
(0.0, 1.0) (0.0, 1.0) (0.0, 1.0)
plain.fits (60, 80) ['x 40, y 30', 'Value 399.7152', '']
No value ['', '', '']
placed.fits (60, 80) ['x 40, y 30', 'Value 399.7152', '13:11:34.20 -01:21:55.9']
No value ['', '', '']
packed.fits.fz (60, 80) ['x 40, y 30', 'Value 399.7152', '']
No value ['', '', '']
cube.fits ValueError(message='no image of two axes')
['Star at x 3.00, y 4.00', 'Flux 50 +- 2', 'Sky 1 a pixel']
plain.fits.gz is gzipped: unpack it first, with gunzip
(99.0, 105.10817500963319)
(99.0, 375.68778251648354)
(99.0, 454.1776428222656)
255 96 0 0 64
255 96 0 0 127
255 96 0 0 140
255 96 0 0 204
";

/// The viewer measures a star's flux to 0.1 per cent and its place to 0.01 pixels, says when pixels
/// of it are missing, finds no star in an empty sky, a corner or an image without a value, reads
/// the first image of two axes in a file, and shows a file that gives no place in the sky.
#[test]
fn the_viewers_functions_measure_and_read() -> io::Result<()> {
    let main = VIEWER.replace("def main()", "def show()") + "\n\n" + CHECKS;
    let directory = package("fits-viewer-functions", &[("main.byn", &main)])?;
    let (built, program) = baryon_build(&directory)?;
    assert!(built.status.success(), "{}", stderr(&built));
    let ran = Command::new(program).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), FOUND);
    Ok(())
}

/// Writes a FITS image as large as its place in the window, 752 by 784 pixels: a sky of 100, a star
/// of 9 by 9 pixels of 1000 about column 111 and row 591, and no value in the 20 rows from row 700.
#[cfg(target_os = "linux")]
fn write_star(path: &Path) -> io::Result<()> {
    let cards = [
        "SIMPLE  =                    T",
        "BITPIX  =                  -32",
        "NAXIS   =                    2",
        "NAXIS1  =                  752",
        "NAXIS2  =                  784",
        "END",
    ];
    let mut bytes: Vec<u8> = cards
        .iter()
        .flat_map(|card| format!("{card:80}").into_bytes())
        .collect();
    bytes.resize(2880, b' ');
    for row in 0..784_i32 {
        for column in 0..752_i32 {
            let value: f32 = if (700..720).contains(&row) {
                f32::NAN
            } else if (row - 591).abs() <= 4 && (column - 111).abs() <= 4 {
                1000.0
            } else {
                100.0
            };
            bytes.extend(value.to_be_bytes());
        }
    }
    bytes.resize(bytes.len().next_multiple_of(2880), 0);
    std::fs::write(path, bytes)
}

/// The middle of that star in the window, which shows the image at life size, row 0 lowest.
#[cfg(target_os = "linux")]
const STAR: (usize, usize) = (450, 200);

/// A pixel without a value.
#[cfg(target_os = "linux")]
const HOLE: (usize, usize) = (450, 80);

/// The aperture's circle, 6 pixels to the right of the star's middle.
#[cfg(target_os = "linux")]
const RING: (usize, usize) = (456, 200);

/// In the window, row 0 is at the bottom and a pixel without a value is dark red; a click beside a
/// star draws the aperture round it and a click on empty sky takes it away; and the check box turns
/// the sky white.
#[cfg(target_os = "linux")]
#[test]
fn the_viewer_shows_an_image_and_marks_a_star() -> io::Result<()> {
    let (directory, program) = build("fits-viewer", VIEWER)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    write_star(&directory.join("star.fits"))?;
    let mut running = Command::new(program)
        .arg("star.fits")
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    let places = [STAR, HOLE, RING];
    let red = [96, 0, 0];
    let plain = [[255; 3], red, [0; 3]];
    let begun = wait_for(&screen, places, plain)?;
    screen.act(&format!("mousemove {} {} click 1", STAR.0 + 7, STAR.1 + 3))?;
    let ringed = [[255; 3], red, [90, 230, 90]];
    let marked = wait_for(&screen, places, ringed)?;
    screen.act(&format!("mousemove {} {} click 1", STAR.0 + 80, STAR.1))?;
    let cleared = wait_for(&screen, places, plain)?;
    screen.act("mousemove 18 414 click 1")?;
    let inverted = [[0; 3], red, [255; 3]];
    let dark = wait_for(&screen, places, inverted)?;
    running.kill()?;
    running.wait()?;
    assert_eq!(
        [begun, marked, cleared, dark],
        [plain, ringed, plain, inverted]
    );
    Ok(())
}
