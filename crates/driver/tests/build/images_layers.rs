//! The layers a program keeps with `images.layers`, and the XCF files it opens and saves (roadmap
//! 4.8.12 and 4.8.18). The maths is compared with GIMP in `gimp_layers.rs` and the files in
//! `gimp_xcf.rs`; these check the public functions, every mode of picture and the errors.

use super::images::{page_holds, printed};
use super::{baryon_build, package, program_command, stderr};
use std::os::unix::fs::{PermissionsExt, symlink};
use std::{fs, io};

/// Layers in every mode come back from a file as they were, the result has the depth of the
/// deepest, and wrong settings are refused.
#[test]
fn layers_go_into_a_file_and_back() -> io::Result<()> {
    let found = printed(
        "images-layers",
        include_str!("../fixtures/images/layers.byn"),
        &[],
    )?;
    assert_eq!(found, LAYERS);
    Ok(())
}

/// What `layers.byn` prints.
const LAYERS: &str = "\
L RGBA LA RGBA True 0
RGB RGBA RGBA RGBA True 0
Ground Blend.NORMAL 1.0 (0, 0) True False
Group Blend.HARD_LIGHT 0.5 (0, 0) True True
Lit Blend.SCREEN 0.75 (-4, 6) True False
Cut Blend.NORMAL 1.0 (12, 3) True False
Passing Blend.NORMAL 1.0 (0, 0) True True
Hidden Blend.NORMAL 1.0 (0, 0) False False
RGBA RGBA RGBA RGBA True 0
I;16 RGBA;16 LA;16 RGBA;16 True 0
RGB;16 RGBA;16 RGBA;16 RGBA;16 True 0
RGBA;16 RGBA;16 RGBA;16 RGBA;16 True 0
RGB;F RGBA;F RGBA;F RGBA;F True 0
RGBA;F RGBA;F RGBA;F RGBA;F True 0
no size: a picture is at least 1 by 1
no size: a picture is at least 1 by 1
opacity: opacity is 0 to 1, not 1.5
opacity: opacity is 0 to 1, not 1.5
mask: a mask is 9 by 9 and its layer 40 by 30
mask: a mask is 9 by 9 and its layer 40 by 30
No such file or directory
[0 0 0 0]
";

/// A large file, which goes to the disk in parts and is opened without all of it in memory, is the
/// one that is put together in memory, and takes the place of an old one with its permissions.
#[test]
fn large_layers_go_into_a_file_in_parts() -> io::Result<()> {
    let program = include_str!("../fixtures/images/large_layers.byn");
    let directory = package("images-large-layers", &[("main.byn", program)])?;
    for end in ["xcf", "psd"] {
        let large = directory.join(format!("large.{end}"));
        fs::write(&large, "old")?;
        fs::set_permissions(&large, fs::Permissions::from_mode(0o640))?;
        symlink(
            format!("target.{end}"),
            directory.join(format!("linked.{end}")),
        )?;
    }
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&program).current_dir(&directory).output()?;
    assert_eq!(stderr(&ran), "");
    let device = if cfg!(target_os = "linux") {
        "/dev/full\n"
    } else {
        ""
    };
    let expected = format!("True\n(3010, 3001) 2 2\nTrue\nTrue\nTrue\n{device}");
    let found = String::from_utf8_lossy(&ran.stdout).into_owned();
    assert!(found.starts_with(&expected), "{found}");
    for end in ["xcf", "psd"] {
        let large = directory.join(format!("large.{end}"));
        let is_same = fs::read(&large)? == fs::read(directory.join(format!("target.{end}")))?;
        assert!(is_same, "the two .{end} files differ");
        assert_eq!(fs::metadata(&large)?.permissions().mode() & 0o777, 0o640);
        assert!(directory.join(format!("linked.{end}")).is_symlink());
    }
    for entry in fs::read_dir(&directory)? {
        let name = entry?.file_name();
        assert!(
            !name.to_string_lossy().contains(".baryon-"),
            "{}",
            name.display()
        );
    }
    Ok(())
}

/// The shorter ways that layers, pasting, brushes, `threshold` and `resample` take for the commonest
/// pictures give what the general ones give.
#[test]
fn shorter_ways_give_the_same_pictures() -> io::Result<()> {
    let found = printed(
        "images-shortcuts",
        include_str!("../fixtures/images/shortcuts.byn"),
        &[],
    )?;
    assert_eq!(found, SHORTCUTS);
    Ok(())
}

/// What `shortcuts.byn` prints: for each mode how many of 24 layers agree, and whether the rest do.
const SHORTCUTS: &str = "\
L 24 True True
LA 24 True True
RGB 24 True True
RGBA 24 True True
L True
LA True
RGB True
RGBA True
True
True
True
";

/// Plain layers of 8 bits make the same picture by the short way as by the one for any stack.
#[test]
fn plain_layers_make_the_same_picture_faster() -> io::Result<()> {
    let found = printed(
        "images-flat-layers",
        include_str!("../fixtures/images/flat_layers.byn"),
        &[],
    )?;
    assert_eq!(found, FLAT);
    Ok(())
}

/// What `flat_layers.byn` prints: how many of 330 stacks agree, and whether the large ones do.
const FLAT: &str = "\
330
Blend.SCREEN True
Blend.MULTIPLY True
Blend.SOFT_LIGHT True
Blend.DIVIDE True
Blend.LUMINANCE True
half clear Blend.NORMAL True
half clear Blend.MULTIPLY True
half clear Blend.SOFT_LIGHT True
half clear Blend.HSV_HUE True
";

/// Levels and the like over 8-bit layers make the same picture by a table as pixel by pixel.
#[test]
fn adjustments_make_the_same_picture_faster() -> io::Result<()> {
    let found = printed(
        "images-flat-adjustments",
        include_str!("../fixtures/images/flat_adjustments.byn"),
        &[],
    )?;
    assert_eq!(found, "compared\n");
    Ok(())
}

/// Black and white and other adjustments that mix the channels make the same picture with tables as
/// with powers, in 8 and 16 bits and in floats.
#[test]
fn mixing_adjustments_make_the_same_picture_faster() -> io::Result<()> {
    let found = printed(
        "images-mixing-adjustments",
        include_str!("../fixtures/images/mixing_adjustments.byn"),
        &[],
    )?;
    assert_eq!(found, "compared\n");
    Ok(())
}

/// Layers that mix as in GIMP 2.8 make the same picture with tables as with powers, and come back
/// from a file as they were.
#[test]
fn older_layers_make_the_same_picture_faster() -> io::Result<()> {
    let found = printed(
        "images-older-layers",
        include_str!("../fixtures/images/older_layers.byn"),
        &[],
    )?;
    assert_eq!(found, OLDER);
    Ok(())
}

/// What `older_layers.byn` prints.
const OLDER: &str = "\
128 RGBA True
False True
True True
True True
130 RGBA True
False True
True True
True True
";

/// Each program of the page on layers prints what the page says.
#[test]
fn the_page_on_layers_prints_what_it_says() -> io::Result<()> {
    page_holds(
        "image-layers",
        include_str!("../../../../docs/reference/image-layers.md"),
        17,
    )
}
