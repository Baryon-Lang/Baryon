//! Photoshop files (roadmap 4.8.23.1): built programs open those of `tests/fixtures/photoshop`,
//! which Photoshop and GIMP saved, and compare the pictures with what those show; write files with
//! every blend mode, group and mask, whose pictures psd-tools shows the same; and open damaged ones.

use super::{Scratch, baryon_build, package, program_command, stderr};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// The folder of the files and programs.
fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/photoshop")
}

/// Builds the program `main`, runs it beside the files of the fixtures, checks that it prints
/// `expected`, and gives the folder it ran in. The files that `write.byn` writes are there when it
/// `has_written` them already.
///
/// # Errors
///
/// Fails when a file cannot be read or written, or the program cannot be run.
fn run(name: &str, main: &str, has_written: bool, expected: &str) -> io::Result<Scratch> {
    let tell = include_str!("../fixtures/photoshop/tell.byn");
    let directory = package(name, &[("main.byn", main), ("tell.byn", tell)])?;
    let files = fs::read_dir(fixtures())?.chain(fs::read_dir(fixtures().join("drawn"))?);
    for entry in files {
        let path = entry?.path();
        let file = path.file_name().unwrap_or_default().to_string_lossy();
        let is_data = [".psd", ".psb", ".npy"]
            .iter()
            .any(|end| file.ends_with(end));
        if is_data && (has_written || !file.starts_with("written")) {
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

/// Layers, groups, masks, modes and depths give the picture that Photoshop or GIMP shows; what is
/// left out is named, what cannot be read is refused, and an editor keeps all of it.
#[test]
fn files_give_the_picture_photoshop_shows() -> io::Result<()> {
    let main = include_str!("../fixtures/photoshop/main.byn");
    let expected = include_str!("../fixtures/photoshop/printed.txt");
    run("photoshop", main, true, expected)?;
    Ok(())
}

/// Adjustment layers make the colours that Photoshop made with the same settings, and are kept in
/// files, groups and an editor (roadmap 4.8.23.3).
#[test]
fn adjustments_make_the_colours_photoshop_makes() -> io::Result<()> {
    let main = include_str!("../fixtures/photoshop/adjust.byn");
    let expected = include_str!("../fixtures/photoshop/adjusted.txt");
    run("photoshop-adjust", main, false, expected)?;
    Ok(())
}

/// Gradients of many colours go along one curve through all, with the middles that a person moved,
/// within 5 of 255 of a file that Photoshop saved (roadmap 4.8.266).
#[test]
fn gradients_of_many_colours_bend_as_in_photoshop() -> io::Result<()> {
    let main = include_str!("../fixtures/photoshop/middles.byn");
    let expected = include_str!("../fixtures/photoshop/middles.txt");
    run("photoshop-middles", main, false, expected)?;
    Ok(())
}

/// Brightness/Contrast without "Use Legacy" comes within 6 of 255 of what Photoshop made of
/// 192 colours, a gradient map colours by brightness, and both go through a file (roadmap 4.8.265).
#[test]
fn brightness_curves_and_gradient_maps_work() -> io::Result<()> {
    let main = include_str!("../fixtures/photoshop/tones.byn");
    let expected = include_str!("../fixtures/photoshop/tones.txt");
    run("photoshop-tones", main, false, expected)?;
    Ok(())
}

/// The fill opacity weakens the colour of a layer in the modes where Photoshop does so, and its
/// cover in the others, through a file and in an editor (roadmap 4.8.23.4).
#[test]
fn a_fill_opacity_works_as_photoshop_does_it() -> io::Result<()> {
    let main = include_str!("../fixtures/photoshop/fill.byn");
    let expected = include_str!("../fixtures/photoshop/filled.txt");
    run("photoshop-fill", main, false, expected)?;
    Ok(())
}

/// The files written are, byte for byte, those that psd-tools showed the same picture for.
#[test]
fn written_photoshop_files_are_those_psd_tools_opened() -> io::Result<()> {
    let main = include_str!("../fixtures/photoshop/write.byn");
    let expected = include_str!("../fixtures/photoshop/written.txt");
    let directory = run("photoshop-write", main, false, expected)?;
    for name in [
        "written-modes.psd",
        "written-modes-16.psd",
        "written-stack.psd",
        "written-stack.psb",
        "written-grey.psd",
        "written-float.psd",
    ] {
        let same = fs::read(directory.join(name))? == fs::read(fixtures().join(name))?;
        assert!(same, "{name}");
    }
    Ok(())
}

/// Every kind of layer effect gives the same picture as light and as numbers, alone and beside a
/// hidden layer, and through a file; groups, masks, clipped layers and an editor keep them; and
/// settings out of range are refused.
#[test]
fn layer_effects_show_in_every_way_layers_are_mixed() -> io::Result<()> {
    let main = include_str!("../fixtures/photoshop/effects.byn");
    let expected = include_str!("../fixtures/photoshop/effects.txt");
    run("photoshop-effects", main, false, expected)?;
    Ok(())
}

/// Shadows and glows inside of a layer, satins and contours look as in two files that Photoshop
/// saved, give the same shape in light and in numbers, and stay in a file (roadmap 4.8.241).
#[test]
fn inner_effects_and_contours_look_as_in_photoshop() -> io::Result<()> {
    let main = include_str!("../fixtures/photoshop/inner.byn");
    let expected = include_str!("../fixtures/photoshop/inner.txt");
    run("photoshop-inner", main, false, expected)?;
    Ok(())
}

/// The mode Dissolve covers whole pixels, as many as Photoshop does, and the same ones in every way
/// that layers are put together, saved and opened (roadmap 4.8.264).
#[test]
fn dissolve_covers_whole_pixels() -> io::Result<()> {
    let main = include_str!("../fixtures/photoshop/dissolve.byn");
    let expected = include_str!("../fixtures/photoshop/dissolve.txt");
    run("photoshop-dissolve", main, false, expected)?;
    Ok(())
}

/// The locks and colour tags of layers are those that the names of a file from Photoshop say, and
/// there again after both kinds of file and the steps of an editor (roadmap 4.8.245).
#[test]
fn locks_and_colour_tags_come_back() -> io::Result<()> {
    let main = include_str!("../fixtures/photoshop/locks.byn");
    let expected = include_str!("../fixtures/photoshop/locks.txt");
    run("photoshop-locks", main, false, expected)?;
    Ok(())
}

/// Smart objects come back byte for byte, their corners go where an editor puts the layer, and what
/// changes the pixels ends them (roadmap 4.8.231).
#[test]
fn smart_objects_come_back_as_they_were() -> io::Result<()> {
    let main = include_str!("../fixtures/photoshop/smart.byn");
    let expected = include_str!("../fixtures/photoshop/smart.txt");
    run("photoshop-smart", main, false, expected)?;
    Ok(())
}

/// The picture inside a smart object opens, and another takes its place in every layer that shows
/// it, through files and the steps of an editor (roadmap 4.8.247).
#[test]
fn a_placed_picture_opens_and_is_replaced() -> io::Result<()> {
    let main = include_str!("../fixtures/photoshop/placed.byn");
    let expected = include_str!("../fixtures/photoshop/placed.txt");
    run("photoshop-placed", main, false, expected)?;
    Ok(())
}

/// A layer that knocks out shows its group, the lowest layer or nothing below it, in every kind of
/// group, through files and in an editor (roadmap 4.8.23.10).
#[test]
fn a_knockout_shows_what_lies_further_below() -> io::Result<()> {
    let main = include_str!("../fixtures/photoshop/knockout.byn");
    let expected = include_str!("../fixtures/photoshop/knocked.txt");
    run("photoshop-knockout", main, false, expected)?;
    Ok(())
}

/// Texts mix at the gamma that Photoshop uses for them, artboards have their edges and colour, and
/// effects follow the mask of a layer whose clear parts count as solid (roadmap 4.8.23.11).
#[test]
fn texts_and_artboards_look_as_in_photoshop() -> io::Result<()> {
    let main = include_str!("../fixtures/photoshop/texts.byn");
    let expected = include_str!("../fixtures/photoshop/texts.txt");
    run("photoshop-texts", main, false, expected)?;
    Ok(())
}

/// A text of one look stays a text, with its words, size, colour, font and place, in an editor and
/// in a file for GIMP too. One with more to it, or that is damaged, stays pixels (roadmap 4.8.227).
#[test]
fn texts_of_photoshop_files_say_what_they_say() -> io::Result<()> {
    let main = include_str!("../fixtures/photoshop/say.byn");
    let expected = include_str!("../fixtures/photoshop/said.txt");
    run("photoshop-say", main, false, expected)?;
    Ok(())
}

/// A file cut short or changed anywhere is refused, or read as a stack that makes a picture.
#[test]
fn damaged_photoshop_files_are_refused() -> io::Result<()> {
    let main = include_str!("../fixtures/photoshop/damaged.byn");
    let expected = include_str!("../fixtures/photoshop/damaged.txt");
    run("photoshop-damaged", main, true, expected)?;
    Ok(())
}

/// What only says how it is drawn cannot stop a program or take more memory than the picture may
/// have: a layer with wrong settings is named as left out, and a small file that asks for much is
/// refused (roadmap 4.8.10.37).
#[test]
fn photoshop_files_that_ask_for_too_much_are_refused() -> io::Result<()> {
    let main = include_str!("../fixtures/photoshop/drawn.byn");
    let expected = include_str!("../fixtures/photoshop/drawn.txt");
    run("photoshop-drawn", main, true, expected)?;
    Ok(())
}

/// The shapes and fill layers of Photoshop's files are drawn anew as Photoshop drew them, but for
/// lines much thinner than a pixel, and what cannot be drawn so stays pixels (roadmap 4.8.229).
#[test]
fn shapes_are_drawn_as_photoshop_drew_them() -> io::Result<()> {
    let main = include_str!("../fixtures/photoshop/shapes.byn");
    let expected = include_str!("../fixtures/photoshop/shapes.txt");
    run("photoshop-shapes", main, false, expected)?;
    Ok(())
}
