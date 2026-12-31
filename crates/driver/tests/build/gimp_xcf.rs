//! XCF files that GIMP 3.2.2 and 2.8.22 saved (roadmap 4.8.18.1 and 4.8.18.2): a built program
//! opens those of `tests/fixtures/gimp_xcf`, mixes their layers and compares the pictures with what
//! GIMP shows. It also opens damaged ones. Others write such files (roadmap 4.8.18.3), and read and
//! write saved channels and paths (roadmap 4.8.18.4 and 4.8.18.6). The library's files are copied
//! beside the program because a program cannot import its internal ones.

use super::{Scratch, baryon_build, package, program_command, stderr};
use std::fs;
use std::io;
use std::path::Path;

/// The files of the library that the program needs beside `images`.
const PARTS: [&str; 65] = [
    "css_colors",
    "file_parts",
    "images_adjusted",
    "images_adjustment_tables",
    "images_adjustments",
    "images_bevel_covers",
    "images_bevels",
    "images_beyond",
    "images_blend",
    "images_box",
    "images_checks",
    "images_color_tables",
    "images_colors",
    "images_contours",
    "images_editing_beyond",
    "images_editing_depth",
    "images_effect_covers",
    "images_effect_shapes",
    "images_effect_sheets",
    "images_effected",
    "images_effects",
    "images_fonts_folders",
    "images_gimp_names",
    "images_guides",
    "images_hues",
    "images_knockout",
    "images_layer_filters",
    "images_layered",
    "images_light",
    "images_locks",
    "images_limit",
    "images_modes",
    "images_named",
    "images_numbers",
    "images_ramps",
    "images_shapes",
    "images_smart",
    "images_solid",
    "images_sources",
    "images_tables",
    "images_texts",
    "images_texts_lines",
    "images_texts_parts",
    "images_texts_path",
    "images_tiles",
    "images_tones",
    "images_vectors",
    "images_xcf",
    "xcf_effects",
    "xcf_filters",
    "xcf_filters_write",
    "xcf_floating",
    "xcf_guides",
    "xcf_kept",
    "xcf_out",
    "xcf_paths",
    "xcf_read",
    "xcf_texts",
    "xcf_texts_markup",
    "xcf_texts_write",
    "xcf_tiles",
    "xcf_write",
    "zlib_inflate",
    "zlib_streams",
    "zlib_tables",
];

/// Builds the program `main`, runs it beside the files of the fixtures, checks that it prints
/// `expected`, and gives the folder it ran in.
///
/// # Errors
///
/// Fails when a file cannot be read or written, or the program cannot be run.
fn run(name: &str, main: &str, expected: &str) -> io::Result<Scratch> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let tell = include_str!("../fixtures/gimp_xcf/tell.byn");
    let mut files = vec![
        ("main.byn".to_owned(), main.to_owned()),
        ("tell.byn".to_owned(), tell.to_owned()),
    ];
    for part in PARTS {
        let name = format!("{part}.byn");
        let text = fs::read_to_string(root.join("library").join(&name))?;
        // A program cannot overload a function, as the rest of `images_modes` does.
        let text = text.split("\n\n\ndef regrouped").next().unwrap_or(&text);
        files.push((name, text.to_owned()));
    }
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(name, text)| (name.as_str(), text.as_str()))
        .collect();
    let directory = package(name, &files)?;
    for entry in fs::read_dir(root.join("tests/fixtures/gimp_xcf"))? {
        let path = entry?.path();
        let file = path.file_name().unwrap_or_default().to_string_lossy();
        if !file.starts_with("written") && (file.ends_with(".xcf") || file.ends_with(".npy")) {
            fs::copy(&path, directory.join(&*file))?;
        }
    }
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&program).current_dir(&directory).output()?;
    assert_eq!(stderr(&ran), "");
    assert_eq!(String::from_utf8_lossy(&ran.stdout), expected);
    Ok(directory)
}

/// Every layer, mask, group, mode, kind of sample and kind of tile gives the picture GIMP shows;
/// what is left out is named, and what cannot be read is refused.
#[test]
fn files_from_gimp_give_the_picture_gimp_shows() -> io::Result<()> {
    let main = include_str!("../fixtures/gimp_xcf/main.byn");
    let expected = include_str!("../fixtures/gimp_xcf/printed.txt");
    run("gimp-xcf", main, expected)?;
    Ok(())
}

/// What the program that writes files prints: each stack read back, and what is refused.
const WRITTEN: &str = "\
layers: RGBA True, left out: 0
  Clipped: 30x20 at 10,25 0.50
  Mask turned off: 30x20 at 45,50 1.00 masked
  Hidden: 30x20 at 0,0 1.00 hidden
  Empty: group at 0,0 1.00
  Outer: group at 0,0 1.00
    Masked: 30x20 at 30,30 0.70 masked
    Passes: group at 0,0 0.60
      Deep: 30x20 at 38,10 1.00
  Group: group at 0,0 0.80 masked
    Überlay ✓: 30x20 at 20,40 1.00
    Left of the edge: 30x20 at -5,3 1.00
  Ground: 70x66 at 0,0 1.00
rgb-u16-non-linear: RGBA;16 True, left out: 0
gray-u8-non-linear: LA True, left out: 0
gray-float-non-linear: LA;F True, left out: 0
older-modes: RGBA True, left out: 0
size: a picture is at least 1 by 1
long: a side of 524289 pixels is too long for an XCF file
nothing: 0
";

/// The files written are, byte for byte, those that GIMP opened and showed the same picture for.
#[test]
fn written_files_are_those_gimp_opened() -> io::Result<()> {
    let main = include_str!("../fixtures/gimp_xcf/write.byn");
    let directory = run("gimp-xcf-write", main, WRITTEN)?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/gimp_xcf");
    for name in [
        "written-layers.xcf",
        "written-rgb-u16-non-linear.xcf",
        "written-gray-u8-non-linear.xcf",
        "written-gray-float-non-linear.xcf",
        "written-older-modes.xcf",
    ] {
        let same = fs::read(directory.join(name))? == fs::read(fixtures.join(name))?;
        assert!(same, "{name}");
    }
    Ok(())
}

/// What `channels.byn` prints.
const CHANNELS: &str = "\
rgb-u8 RGBA 1
  Ellipse True
  Slope True
written-rgb-u8 RGBA 0
  Ellipse True
  Slope True
rgb-float RGBA;F 1
  Ellipse True
  Slope True
written-rgb-float RGBA;F 0
  Ellipse True
  Slope True
gray-u16 LA;F 1
  Ellipse True
  Slope True
written-gray-u16 LA;F 0
  Ellipse True
  Slope True
the channel \"Small\" is 5 by 5 and the picture 9 by 7
XCF file: it is 524288 by 524288, more than the limit of 178956970 pixels
XCF file: it is 70 by 66, more than the limit of 4619 pixels
70 by 66
Ellipse, Ellipse #1
";

/// The saved channels of GIMP's files are what GIMP selects by them, in every kind of sample, and
/// the files written with them are, byte for byte, those by whose channels GIMP selected the same.
#[test]
fn saved_channels_are_what_gimp_selects() -> io::Result<()> {
    let main = include_str!("../fixtures/gimp_xcf/channels.byn");
    let directory = run("gimp-xcf-channels", main, CHANNELS)?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/gimp_xcf");
    for kind in ["rgb-u8", "rgb-float", "gray-u16"] {
        let name = format!("written-channels-{kind}.xcf");
        let same = fs::read(directory.join(&name))? == fs::read(fixtures.join(&name))?;
        assert!(same, "{name}");
    }
    Ok(())
}

/// What `paths.byn` prints after the points: how far what each path selects is from what GIMP
/// selects by it, at most and in the mean, and what is said of paths that cannot be saved or read.
const PATHS: &str = "\
Empty 0.000 0.00000
Two boxes and a line 0.000 0.00000
Line 0.000 0.00000
Leaf ✓ 0.091 0.00086
a path must stay within 1e9 pixels of the corner
stroke: XCF file: a path has a stroke of kind 2
numbers: XCF file: the points of a path are damaged
count: XCF file: the file ends too soon
odd count: XCF file: the points of a path are damaged
order: XCF file: the points of a path are out of order
place: XCF file: path \"Leaf ✓\": a path must stay within 1e9 pixels of the corner
older count: XCF file: the file ends too soon
older version: XCF file: a path is of version 4
older order: XCF file: the points of a path are out of order
the same path four times: opened with Leaf ✓, Leaf ✓ #1, Leaf ✓ #2, Leaf ✓ #3
a path without points 46 times: XCF file: it claims more paths than its bytes can hold
the same path 120 times: XCF file: it claims more paths than its bytes can hold
";

/// Every point of the paths in GIMP's files is the one that GIMP finds, in each of the three ways
/// they are written, and the file written with them is, byte for byte, one that GIMP reads as the
/// same.
#[test]
fn paths_have_the_points_gimp_finds() -> io::Result<()> {
    let newer = include_str!("../fixtures/gimp_xcf/paths-newer.txt");
    let mut expected = String::new();
    // GIMP 3.2 also saves its metadata, the one thing that is left out.
    for (name, points) in [
        ("newer 1", newer),
        (
            "older 0",
            include_str!("../fixtures/gimp_xcf/paths-older.txt"),
        ),
        (
            "older-lines 0",
            include_str!("../fixtures/gimp_xcf/paths-older-lines.txt"),
        ),
        (
            "older-vectors 0",
            include_str!("../fixtures/gimp_xcf/paths-older-vectors.txt"),
        ),
        ("written 0", newer),
    ] {
        expected.extend(["== ", name, "\n", points]);
    }
    expected += PATHS;
    let main = include_str!("../fixtures/gimp_xcf/paths.byn");
    let directory = run("gimp-xcf-paths", main, &expected)?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/gimp_xcf");
    let name = "written-paths.xcf";
    let same = fs::read(directory.join(name))? == fs::read(fixtures.join(name))?;
    assert!(same, "{name}");
    Ok(())
}
