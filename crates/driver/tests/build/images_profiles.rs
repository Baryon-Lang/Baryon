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

/// Pictures in print are those of Little CMS for each kind of table and each intent, colours beyond
/// ink are marked, and damaged profiles are refused.
#[test]
fn a_proof_gives_the_print_of_little_cms() -> io::Result<()> {
    let found = printed_beside(
        "images-proofs",
        include_str!("../fixtures/images/proofs.byn"),
        &[],
        &["proofs.npy", "proofs_in.npy", "proofs_to.npy"],
    )?;
    assert_eq!(found, PROOFS);
    Ok(())
}

/// What `proofs.byn` prints. For each printer: the largest difference of a sample and the mean.
const PROOFS: &str = "\
Printer 0: 3 0.24, 2 0.19, 1 0.19, 1 0.19, 1 0.19
Printer 1: 2 0.27, 6 0.18, 1 0.20, 1 0.20, 2 0.21
Printer 2: 3 0.20, 7 0.22
Printer 3: 2 0.18, 1 0.18, 2 0.19
Printer 4: 1 0.17, 1 0.18, 1 0.17
Printer 0 paper [241 241 229]
without [254 254 254]
RGBA [ 68 127  51 128] RGB;16 [ 68 126  51]
RGB [89 90 85]
by a profile: True
marked marked fine fine
marked marked fine fine
marked marked fine fine
marked marked fine fine
this is no colour profile
the colour profile is not that of a printer
mark: unknown color specifier: 'no colour'
floats have no profile: change the picture first, `convert(\"RGB\")`
the colour profile does not fit a picture of mode L
damaged: 600 True True
";

/// An `Editor` shows its picture in print within a few steps of `Proof.shown`, through strokes,
/// undo and another profile, and neither its samples nor its files change.
#[test]
fn an_editor_shows_the_look_in_print() -> io::Result<()> {
    let found = printed_beside(
        "images-editing-proofs",
        include_str!("../fixtures/images/editing_proofs.byn"),
        &[],
        &["printer.icc"],
    )?;
    assert_eq!(found, EDITING_PROOFS);
    Ok(())
}

/// What `editing_proofs.byn` prints.
const EDITING_PROOFS: &str = "\
at first: True 0
Printer 0
in print: True True steps: False
the samples: 0
blue: [109  39  93] True True
undone: True True True
vivid: True True
file: 0
marked: [255   0 255]
fine: True
on the screen: True 0
";

/// The reference page's programs print what the page shows.
#[test]
fn the_page_of_profiles_holds() -> io::Result<()> {
    page_holds(
        "image-profiles",
        include_str!("../../../../docs/reference/image-profiles.md"),
        5,
    )
}
