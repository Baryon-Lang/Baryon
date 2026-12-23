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

/// `images.fonts` as a program calls it: lines of text, sizes, characters the font lacks, scripts
/// that cannot be drawn yet, and every error.
#[test]
fn text_becomes_a_path() -> io::Result<()> {
    let found = printed_beside(
        "images-fonts",
        include_str!("../fixtures/images/fonts.byn"),
        &[],
        &[
            "baryon-test.ttf",
            "baryon-postscript.otf",
            "baryon-divided.otf",
        ],
    )?;
    assert_eq!(found, FONTS);
    Ok(())
}

/// What `fonts.byn` prints.
const FONTS: &str = "\
100.0 (90.0, 20.0)
0 characters: 0 0 nothing
1 characters: 25 0 nothing
4 characters: 160 6 12 128 162 205
3 characters: 145 4 10 130 155 200
4 characters: 120 6 10 120 132 319
2 characters: 60 4 10 120 70 200
4 characters: 50 4 10 145 60 443
1 characters: 100 3 35 135 85 195
1 characters: 50 2 15 130 55 200
16.0 10.2 192.8 25.2 200.5
6.3
baryon-postscript.otf 160 10 128 162 205
baryon-divided.otf 160 10 128 162 205
cannot draw the script of the character U+05E9 yet
cannot draw the script of the character U+0633 yet
cannot draw the script of the character U+0928 yet
cannot draw the script of the character U+0E2A yet
cannot draw the script of the character U+202E yet
한국어 6
cannot draw the script of the character U+1112 yet
日本 4
Ωж 4
ქართ 8
አማ 4
size must be above 0, not 0.0
size must be above 0, not -1.0
size must be above 0, not nan
size must be above 0, not inf
size must be above 0, not 0.0
start must be finite
none.ttf No such file or directory
baryon-test.ttf cannot read the font: it has no font 1
";

/// Pairs, ligatures, marks and rules that wait for other letters give the places that `HarfBuzz`
/// gives for the same font, and rules with a damaged byte come to an end.
#[test]
fn the_rules_of_a_font_place_its_letters() -> io::Result<()> {
    let found = printed_beside(
        "images-font-rules",
        include_str!("../fixtures/images/font_rules.byn"),
        &[
            (
                "images_fonts_context.byn",
                include_str!("../../library/images_fonts_context.byn"),
            ),
            (
                "images_fonts_file.byn",
                include_str!("../../library/images_fonts_file.byn"),
            ),
            (
                "images_fonts_lines.byn",
                include_str!("../../library/images_fonts_lines.byn"),
            ),
            (
                "images_fonts_shape.byn",
                include_str!("../../library/images_fonts_shape.byn"),
            ),
            (
                "images_fonts_tables.byn",
                include_str!("../../library/images_fonts_tables.byn"),
            ),
        ],
        &["baryon-test.ttf"],
    )?;
    assert_eq!(found, FONT_RULES);
    Ok(())
}

/// What `font_rules.byn` prints.
const FONT_RULES: &str = "\
'Viol' 1600: 3 at 0; 6 at 600; 4 at 850; 5 at 1350;
'AVA' 1720: 2 at 0; 3 at 520; 2 at 1120;
'AoVoA' 2720: 2 at 0; 4 at 560; 3 at 1060; 4 at 1620; 2 at 2120;
'oo' 1000: 9 at 0;
'ooo' 1500: 9 at 0; 4 at 1000;
'lll' 750: 5 at 0; 6 at 250; 5 at 500;
'llll' 1000: 5 at 0; 6 at 250; 5 at 500; 5 at 750;
'VlA' 1440: 3 at 0; 5 at 600; 2 at 840;
'ViA' 1440: 3 at 0; 6 at 600; 2 at 840;
'Vl' 850: 3 at 0; 5 at 600;
'A°' 600: 2 at 0; 7 at 600, -20;
'Å' 600: 2 at 0; 7 at 600, -20;
'o°°V°' 1100: 4 at 0; 7 at 550, -160; 7 at 550, -40; 3 at 500; 7 at 1050, -160;
'l°' 250: 5 at 0; 7 at 250;
'A°V' 1200: 2 at 0; 7 at 600, -20; 3 at 600;
'oЖo' 1500: 4 at 0; 0 at 500; 4 at 1000;
'o o' 1250: 4 at 0; 1 at 500; 4 at 750;
'' 0:
' ' 250: 1 at 0;
the older table of pairs, for a font without rules
'AVA' 1670: 2 at 0; 3 at 530; 2 at 1070;
'oo' 1005: 4 at 0; 4 at 505;
'A°V' 1130: 2 at 0; 7 at 530; 3 at 530;
damaged
6580 still read, 844 refused
";

/// The programs of PostScript outlines draw what they say, in a whole font and a divided one, and a
/// damaged byte is an error at worst.
#[test]
fn postscript_outlines_are_drawn() -> io::Result<()> {
    let found = printed_beside(
        "images-font-postscript",
        include_str!("../fixtures/images/font_postscript.byn"),
        &[
            (
                "images_fonts_file.byn",
                include_str!("../../library/images_fonts_file.byn"),
            ),
            (
                "images_fonts_postscript.byn",
                include_str!("../../library/images_fonts_postscript.byn"),
            ),
            (
                "images_paths_curves.byn",
                include_str!("../../library/images_paths_curves.byn"),
            ),
        ],
        &["baryon-postscript.otf", "baryon-divided.otf"],
    )?;
    assert_eq!(found, POSTSCRIPT);
    Ok(())
}

/// What `font_postscript.byn` prints.
const POSTSCRIPT: &str = "\
0: 500 wide
  4 nodes, 2200.00 long, (50, 0, 450, 700)
  4 nodes, 1800.00 long, (100, 50, 400, 650)
1: 250 wide
2: 600 wide
  7 nodes, 2975.89 long, (0, 0, 600, 700)
3: 600 wide
  7 nodes, 2975.90 long, (0, 0, 600, 700)
4: 500 wide
  4 nodes, 1731.34 long, (0, -50, 500, 550)
  4 nodes, 1154.95 long, (100, 50.5, 400, 450.5)
5: 250 wide
  4 nodes, 1580.00 long, (80, 0, 170, 700)
6: 250 wide
  5 nodes, 1180.82 long, (80, 0, 172.222, 500.889)
  7 nodes, 362.04 long, (77.7778, 630, 170, 720)
divided the same: True
damaged
3148 still read, 596 refused
3331 still read, 685 refused
";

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
one byte: 7050 still read, 422 refused
cut short: 1136 of 1868 refused
";
