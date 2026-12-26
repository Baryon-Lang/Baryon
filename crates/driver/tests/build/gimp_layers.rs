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

/// Groups, masks, offsets, opacities and compositing make the picture GIMP makes of them.
#[test]
fn stacks_of_layers_match_gimp() -> io::Result<()> {
    // A program cannot overload a function, as the rest of this file does.
    let modes = include_str!("../../library/images_modes.byn");
    let modes = modes.split("\n\n\ndef regrouped").next().unwrap_or(modes);
    let directory = package(
        "gimp-layers",
        &[
            ("main.byn", include_str!("../fixtures/gimp_layers/main.byn")),
            (
                "images_adjusted.byn",
                include_str!("../../library/images_adjusted.byn"),
            ),
            (
                "images_adjustment_tables.byn",
                include_str!("../../library/images_adjustment_tables.byn"),
            ),
            (
                "images_adjustments.byn",
                include_str!("../../library/images_adjustments.byn"),
            ),
            (
                "images_checks.byn",
                include_str!("../../library/images_checks.byn"),
            ),
            (
                "images_layered.byn",
                include_str!("../../library/images_layered.byn"),
            ),
            (
                "images_light.byn",
                include_str!("../../library/images_light.byn"),
            ),
            ("images_modes.byn", modes),
            (
                "images_numbers.byn",
                include_str!("../../library/images_numbers.byn"),
            ),
            (
                "images_shapes.byn",
                include_str!("../../library/images_shapes.byn"),
            ),
            (
                "images_solid.byn",
                include_str!("../../library/images_solid.byn"),
            ),
            (
                "images_tables.byn",
                include_str!("../../library/images_tables.byn"),
            ),
            (
                "images_texts.byn",
                include_str!("../../library/images_texts.byn"),
            ),
            (
                "images_blend.byn",
                include_str!("../../library/images_blend.byn"),
            ),
            (
                "images_hues.byn",
                include_str!("../../library/images_hues.byn"),
            ),
            (
                "images_tones.byn",
                include_str!("../../library/images_tones.byn"),
            ),
            (
                "images_colors.byn",
                include_str!("../../library/images_colors.byn"),
            ),
        ],
    )?;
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
