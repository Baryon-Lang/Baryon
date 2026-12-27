//! `images.profiles` (roadmap 4.8.90): colour profiles against Little CMS, in files, damaged, and
//! in an `Editor`, and the reference page's programs.

use super::images::{page_holds, printed};
use super::images_maths::printed_beside;
use std::io;

/// Pictures turned into sRGB and out of it are Little CMS's to 1 of 255 for 36 profiles, 16 bits
/// agree with 8, every kind of file gives a profile back, and damaged ones are refused.
#[test]
fn profiles_give_the_colours_of_little_cms() -> io::Result<()> {
    let found = printed_beside(
        "images-profiles",
        include_str!("../fixtures/images/profiles.byn"),
        &[],
        &[
            "profiles.npy",
            "profiles_in.npy",
            "profiles_to.npy",
            "profiles_from.npy",
        ],
    )?;
    assert_eq!(found, PROFILES);
    Ok(())
}

/// What `profiles.byn` prints.
const PROFILES: &str = "\
Profile 0, Profile 1, Profile 2,  far: 1 16 bits: 1 sRGB: 3
png Display P3 520 True
jpg Display P3 520 True
tif Display P3 520 True
xcf Display P3 520 True
png Display P3 150000 True
jpg Display P3 150000 True
tif Display P3 150000 True
xcf Display P3 150000 True
[255 128   0] (20, 10)
[255 128   0]
True
a .bmp file has no room for a colour profile: use PNG, JPEG, TIFF or WebP, or `to_srgb` first
a .gif file has no room for a colour profile: use PNG, JPEG, TIFF or WebP, or `to_srgb` first
the colour profile does not fit a picture of mode LA
floats have no profile: change the picture first, `convert(\"RGB\")`
damaged: 600 True True
";

/// An editor keeps the samples of a photograph, shows the colours that its profile means, and puts
/// the profile into the files that have room for one.
#[test]
fn an_editor_shows_and_keeps_the_colours_of_a_profile() -> io::Result<()> {
    let found = printed(
        "images-editing-profiles",
        include_str!("../fixtures/images/editing_profiles.byn"),
        &[],
    )?;
    assert_eq!(found, EDITING);
    Ok(())
}

/// What `editing_profiles.byn` prints: the largest differences of a sample, and names of profiles.
const EDITING: &str = "\
kept: 0 shown: 1
False False
#ff8000 #ef8733 [255, 128, 1]
#12345678 #1b335378 [87, 58, 56]
#ffffff #ffffff [255, 255, 255]
after undo: 1
1
png Display P3 0 False
webp Display P3 0 False
tif Display P3 0 False
jpg Display P3 -1 False
xcf Display P3 0 False
bmp none 0 False
sRGB: 0 #ff8000
sRGB
without: True 0
none
a colour profile for another kind of colour than red, green and blue
True True 0
png True True (60, 40)
tif True True (60, 40)
xcf True True (60, 40)
jpg True True (60, 40)
";

/// The reference page's programs print what the page shows.
#[test]
fn the_page_of_profiles_holds() -> io::Result<()> {
    page_holds(
        "image-profiles",
        include_str!("../../../../docs/reference/image-profiles.md"),
        3,
    )
}
