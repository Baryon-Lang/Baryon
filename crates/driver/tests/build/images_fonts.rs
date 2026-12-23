//! The files behind `images.fonts` (roadmap 4.8.15): font files and the outlines in them.

use super::images::printed_beside;
use std::io;

/// The font that `font.py` draws has the measures, characters and outlines it was drawn with, in
/// every layout of `cmap`, and one with a damaged byte or a missing end is an error at worst.
#[test]
fn font_files_give_outlines_and_never_panic() -> io::Result<()> {
    let found = printed_beside(
        "images-font-file",
        include_str!("../fixtures/images/font_file.byn"),
        &[
            (
                "images_fonts_file.byn",
                include_str!("../../library/images_fonts_file.byn"),
            ),
            (
                "images_fonts_truetype.byn",
                include_str!("../../library/images_fonts_truetype.byn"),
            ),
            (
                "images_paths_curves.byn",
                include_str!("../../library/images_paths_curves.byn"),
            ),
            ("font.byn", include_str!("../../library/font.byn")),
            (
                "dejavu_sans.byn",
                include_str!("../../library/dejavu_sans.byn"),
            ),
        ],
        &["baryon-test.ttf"],
    )?;
    assert_eq!(found, FONT_FILE);
    Ok(())
}

/// What `font_file.byn` prints.
const FONT_FILE: &str = "\
10 glyphs, 1000 units to the em
900 up, 200 down, 90 between lines
0: 500 wide, curves (50, 0, 450, 700) (100, 50, 400, 650)
1: 250 wide
2: 600 wide, curves (0, 0, 600, 700) (180, 200, 420, 280)
3: 600 wide, curves (20, 0, 620, 700)
4: 500 wide, curves (0, -50, 500, 550) (100, 50, 400, 450)
5: 250 wide, curves (80, 0, 170, 700)
6: 250 wide, curves (80, 0, 170, 503.125) (71.5625, 630, 170, 720)
7: 0 wide, curves (-350, 720, -250, 820) (-325, 745, -275, 795)
8: 600 wide, curves (0, 0, 600, 700) (180, 200, 420, 280) (250, 700, 350, 800) (275, 725, 325, 775)
9: 1000 wide, curves (250, 50, 750, 650) (350, 150, 650, 550) (477.5, 250, 522.5, 600)
(250.0, 50.0) towards (350.0, 50.0)
(400.0, 250.0) towards (400.0, 383.3)
(250.0, 450.0) towards (150.0, 450.0)
(100.0, 250.0) towards (100.0, 116.7)
characters
all: [1, 2, 3, 6, 8, 7, 4, 5, 4, 2, 3, 6, 9, 0, 0, 0, 0, 0]
the first 65,536: [1, 2, 3, 6, 8, 7, 4, 5, 4, 2, 3, 6, 0, 0, 0, 0, 0, 0]
a run: [0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
a run, in a font of symbols: [0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
a long run: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 9, 0, 0, 0, 0, 0]
a long run, in a font of symbols: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 9, 0, 0, 0, 0, 0]
symbols: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
symbols, in a font of symbols: [0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
bytes: [8, 1, 2, 1, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 6]
bytes, in a font of symbols: [8, 1, 2, 1, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 6]
a collection: [1, 2, 3, 6, 8, 7, 4, 5, 4, 2, 3, 6, 9, 0, 0, 0, 0, 0]
cannot read the font: it has no font 1
cannot read the font: it has no font 2
cannot read the font: the file ends too early
cannot read the font: it is not a TrueType or OpenType font
damaged
one byte: 4407 still read, 441 refused
cut short: 1072 of 1212 refused
";
