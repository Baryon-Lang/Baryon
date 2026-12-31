//! XCF files whose layers have filters that GIMP 3 keeps (roadmap 4.8.18.5): a built program opens
//! those of `tests/fixtures/gimp_xcf` that `record_filters.py` had GIMP 3.2.2 save, and compares
//! what each filter makes with what GIMP shows. It also uses them in an editor, and opens damaged
//! files.

use super::images::page_holds;
use super::{baryon_build, package, program_command, stderr};
use std::fs;
use std::io;
use std::path::Path;

/// What the program prints after a line for each filter.
const EXPECTED: &str = " True
  gegl:box-blur [3.0] True
  gimp:desaturate [1.0] False
  gimp:posterize [4.0] True
filters-parts as in GIMP
used again: True
filters-parts-deep as in GIMP
used again: True
part: XCF file: layer \"Paint\" has the filter gegl:invert-gamma at a part of its strength, \
    which is not read: merge it in GIMP
mode: XCF file: layer \"Paint\" has the filter gegl:invert-gamma in a blend mode, \
    which is not read: merge it in GIMP
unknown: XCF file: layer \"Paint\" has the filter gegl:waves, \
    which is not known here: merge it in GIMP
group: XCF file: the group \"Group\" has filters, which are not read
XCF file: layer \"Ground\" has filters, which `images.gimp_filters` reads
chosen: Over the edge 3
changed: True
as before: True
again: True
[55, 155, 205, 255]
there is no filter \"gegl:waves\" here
gegl:sepia has 2 settings, not 0
scale is 0 to 1, not 2.0
gimp:curves has 6 settings, not 2
a setting is 2 to 65536, not 1.0
gegl:saturation works on light here, not in another colour space
refused: True
refused: True
masks: 4
XCF file: the masks of layer \"Picture\" are too large: merge some in GIMP
";

/// Every filter gives the picture that GIMP shows, one after the other too, and what cannot be read
/// is refused by the name of its layer.
#[test]
fn filters_of_gimp_give_the_picture_gimp_shows() -> io::Result<()> {
    let main = include_str!("../fixtures/gimp_xcf/filters.byn");
    let directory = package("gimp-filters", &[("main.byn", main)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/gimp_xcf");
    for entry in fs::read_dir(fixtures)? {
        let path = entry?.path();
        let file = path.file_name().unwrap_or_default().to_string_lossy();
        if file.starts_with("filters") && file.ends_with(".xcf") {
            fs::copy(&path, directory.join(&*file))?;
        }
    }
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&program).current_dir(&directory).output()?;
    assert_eq!(stderr(&ran), "");
    let printed = String::from_utf8_lossy(&ran.stdout);
    let (filters, rest) = printed.split_once("a stack:").unwrap_or_default();
    let unlike: Vec<&str> = filters
        .lines()
        .filter(|line| !line.ends_with(": as in GIMP"))
        .collect();
    assert!(unlike.is_empty(), "{unlike:?}");
    assert_eq!(filters.lines().count(), 80);
    assert_eq!(rest, EXPECTED);
    Ok(())
}

/// What comes of files whose filters say what GIMP would not write.
const ODD: &str = "\
fine: (20, 18)
a colour: XCF file: layer \"Paint\" has the filter gegl:box-blur, whose setting radius is \
    of another kind: merge it in GIMP
no colour: XCF file: layer \"Paint\" has the filter gegl:color-to-alpha, whose setting \
    color is of another kind: merge it in GIMP
text: XCF file: layer \"Paint\" has the filter gegl:invert-gamma, whose setting config is \
    not known: merge it in GIMP
clamp: XCF file: layer \"Paint\" has the filter gegl:box-blur, whose setting config is not \
    known: merge it in GIMP
clamp itself: XCF file: layer \"Paint\" has the filter gimp:levels, whose setting clamp is \
    not known: merge it in GIMP
hue: (16, 14)
hue of levels: (16, 14)
hue light: (16, 14)
odd: XCF file: layer \"Paint\" has the filter gimp:curves, with a damaged curve
many: XCF file: layer \"Paint\" has the filter gimp:curves, int() result out of range: \
    '99999999999999999999'
no number: XCF file: a filter of layer \"Paint\": a setting must be finite
blur: XCF file: a filter of layer \"Paint\": it takes a picture of 6500016 by 6500014, more \
    than 22369649 pixels
endless: XCF file: a filter of layer \"Paint\": a setting must be finite
box: XCF file: a filter of layer \"Paint\": it takes a picture of 20016 by 20014, more than \
    22369649 pixels
motion: XCF file: a filter of layer \"Paint\": length is 0 to 1000, not 1000000.0
threshold: XCF file: a filter of layer \"Paint\": it takes a picture of 6000016 by 6000014, \
    more than 22369649 pixels
steps: XCF file: a filter of layer \"Paint\": a setting is 0 to 500, not 10000.0
shadow: XCF file: a filter of layer \"Paint\": it takes a picture of 6000056 by 6000054, \
    more than 22369649 pixels
shadow far away: XCF file: a filter of layer \"Paint\": it takes a picture of 2000076 by 114, \
    more than 22369649 pixels
grown: XCF file: a filter of layer \"Paint\": grow-radius is -100 to 100, not 101.0
grown far: (316, 314)
clear: XCF file: a filter of layer \"Paint\": opacity is 0 to 1, not -1.0
no ink: XCF file: a filter of layer \"Paint\": opacity is 0 to 1, not inf
maps: XCF file: a filter of layer \"Paint\": a setting is 0 to 1000, not 1001.0
one channel: XCF file: a filter of layer \"Paint\": gegl:normal-map has two directions in one \
    channel, which is not done here
no divisor: XCF file: a filter of layer \"Paint\": divisor must not be 0
border: XCF file: a filter of layer \"Paint\": a setting is 0 to 4, not 9.0
bands: XCF file: a filter of layer \"Paint\": a setting must be finite
empty blocks: XCF file: a filter of layer \"Paint\": a setting is 1 to 1000000, not 0.0
";

/// Settings of another kind, texts of another filter and blurs without an end are errors: they do
/// not end the program, and take no gigabytes of memory.
#[test]
fn odd_filters_of_gimp_are_errors() -> io::Result<()> {
    let main = include_str!("../fixtures/gimp_xcf/filters_odd.byn");
    let directory = package("gimp-filters-odd", &[("main.byn", main)])?;
    let part = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/gimp_xcf")
        .join("filters-part.xcf");
    fs::copy(part, directory.join("filters-part.xcf"))?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&program).current_dir(&directory).output()?;
    assert_eq!(stderr(&ran), "");
    assert_eq!(String::from_utf8_lossy(&ran.stdout), ODD);
    Ok(())
}

/// What the program that saves files with filters prints.
const WRITTEN: &str = "\
filters 022 54 True 1
  edited: True
filters-more 022 26 True 1
  edited: True
filters-stack 022 6 True 1
  edited: True
filters-parts 022 4 True 1
  edited: True
filters-parts-deep 022 4 True 1
  edited: True
changed: [2.0] True
Vignette: 0 True
gegl:box-blur: 0 True
without: 013
";

/// Filters go into a file and come back, and the file is, byte for byte, the one that GIMP opened
/// and showed the same picture for.
#[test]
fn filters_are_saved_as_gimp_keeps_them() -> io::Result<()> {
    let main = include_str!("../fixtures/gimp_xcf/filters_written.byn");
    let directory = package("gimp-filters-written", &[("main.byn", main)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/gimp_xcf");
    for name in [
        "filters.xcf",
        "filters-more.xcf",
        "filters-stack.xcf",
        "filters-parts.xcf",
        "filters-parts-deep.xcf",
    ] {
        fs::copy(fixtures.join(name), directory.join(name))?;
    }
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&program).current_dir(&directory).output()?;
    assert_eq!(stderr(&ran), "");
    assert_eq!(String::from_utf8_lossy(&ran.stdout), WRITTEN);
    let name = "written-filters-stack.xcf";
    assert_eq!(
        fs::read(directory.join(name))?,
        fs::read(fixtures.join(name))?
    );
    Ok(())
}

/// A filter sees all of a layer that reaches past the picture, so the picture does not change when
/// its file is opened again, nor when the filters are used again (roadmap 4.8.289).
#[test]
fn filters_see_what_lies_past_the_picture() -> io::Result<()> {
    let main = include_str!("../fixtures/gimp_xcf/filters_past.byn");
    let directory = package("gimp-filters-past", &[("main.byn", main)])?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&program).current_dir(&directory).output()?;
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        include_str!("../fixtures/gimp_xcf/filters-past-printed.txt")
    );
    Ok(())
}

/// A shadow, a glow and an outline of a layer go into a file as GIMP's Drop Shadow, which draws
/// nearly the same, and the file is, byte for byte, one that GIMP opened (roadmap 4.8.18.10). What
/// that filter does not draw is refused by name.
#[test]
fn layer_effects_are_saved_as_drop_shadows() -> io::Result<()> {
    let main = include_str!("../fixtures/gimp_xcf/effects_written.byn");
    let directory = package("gimp-effects-written", &[("main.byn", main)])?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&program).current_dir(&directory).output()?;
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        include_str!("../fixtures/gimp_xcf/effects-printed.txt")
    );
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/gimp_xcf");
    let name = "written-effects.xcf";
    assert_eq!(
        fs::read(directory.join(name))?,
        fs::read(fixtures.join(name))?
    );
    Ok(())
}

/// The page of the reference holds what its program prints.
#[test]
fn the_page_about_filters_of_gimp_holds() -> io::Result<()> {
    page_holds(
        "gimp-filters",
        include_str!("../../../../docs/reference/image-gimp-filters.md"),
        1,
    )
}
