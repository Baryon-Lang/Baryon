//! Stacks of layers against GIMP 3.2.2 (roadmap 4.8.12.2 and 4.8.12.5): a built program puts the
//! stacks of `tests/fixtures/gimp_layers/cases.py` together and compares each with the picture GIMP
//! made of the same layers. The files are copied beside the program because the library's internal
//! files cannot be imported.

use super::{baryon_build, package, program_command, stderr};
use std::fs;
use std::io;
use std::path::Path;

/// What the program prints for what it is not to take, and for no layers at all.
const REFUSED: &str = "\
opacity: opacity is 0 to 1, not 1.5
in a group: opacity is 0 to 1, not -0.5
mask: a mask is 20 by 20 and its layer 11 by 9
mode: Blend.PIN_LIGHT is not one of the older modes
size: a picture is at least 1 by 1
nothing: 0
";

/// How many pictures GIMP made: 63 stacks and 4 changes to a layer.
const CASES: usize = 67;

/// The files of the library that the program needs beside `images`.
const PARTS: [&str; 40] = [
    "css_colors",
    "images_adjusted",
    "images_adjustment_tables",
    "images_adjustments",
    "images_bevel_covers",
    "images_bevels",
    "images_beyond",
    "images_blend",
    "images_checks",
    "images_color_tables",
    "images_colors",
    "images_contours",
    "images_effect_covers",
    "images_effect_shapes",
    "images_effect_sheets",
    "images_effected",
    "images_effects",
    "images_hues",
    "images_knockout",
    "images_layer_filters",
    "images_layered",
    "images_light",
    "images_locks",
    "images_modes",
    "images_named",
    "images_numbers",
    "images_ramps",
    "images_shapes",
    "images_smart",
    "images_solid",
    "images_tables",
    "images_texts",
    "images_texts_bars",
    "images_texts_lines",
    "images_texts_parts",
    "images_texts_path",
    "images_texts_strokes",
    "images_tiles",
    "images_tones",
    "images_vectors",
];

/// Groups, masks, offsets, opacities and compositing make the picture GIMP makes of them.
#[test]
fn stacks_of_layers_match_gimp() -> io::Result<()> {
    let library = Path::new(env!("CARGO_MANIFEST_DIR")).join("library");
    let main = include_str!("../fixtures/gimp_layers/main.byn");
    let mut files = vec![("main.byn".to_owned(), main.to_owned())];
    for part in PARTS {
        let name = format!("{part}.byn");
        let text = fs::read_to_string(library.join(&name))?;
        // A program cannot overload a function, as the rest of `images_modes` does.
        let text = text.split("\n\n\ndef regrouped").next().unwrap_or(&text);
        files.push((name, text.to_owned()));
    }
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(name, text)| (name.as_str(), text.as_str()))
        .collect();
    let directory = package("gimp-layers", &files)?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/gimp_layers");
    for name in [
        "below.png",
        "above.png",
        "third.png",
        "small.png",
        "mask.npy",
        "layers.npy",
        "changes.npy",
    ] {
        fs::copy(fixtures.join(name), directory.join(name))?;
    }
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&program).current_dir(&directory).output()?;
    assert_eq!(stderr(&ran), "");
    let printed = String::from_utf8_lossy(&ran.stdout);
    let (cases, refused): (Vec<&str>, Vec<&str>) = printed
        .lines()
        .partition(|line| line.contains("within") || line.contains("past"));
    let missed: Vec<&&str> = cases.iter().filter(|line| line.contains("past")).collect();
    assert!(missed.is_empty(), "{missed:?}");
    assert_eq!(cases.len(), CASES);
    assert_eq!(refused.join("\n") + "\n", REFUSED);
    Ok(())
}
