//! `fits.getval`, `setval`, `delval` and `info` (roadmap 4.2.5.8), `fits.open` (4.2.19.2) and the
//! HDUs a program makes and writes (4.2.19.4), against the files `AstroPy`
//! 8.0.3 made with the same calls, recorded in `tests/fixtures/fits_files/` by its `record.py`.

use super::fits_checksum::timeless;
use super::{Scratch, baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// Builds and runs `program` as the package `name` with the fixture's files `files` beside it, and
/// gives what it printed and the package's directory, which is removed when it is dropped.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
fn run(name: &str, program: &str, files: &[&str]) -> io::Result<(String, Scratch)> {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/fits_files");
    let directory = package(name, &[("main.byn", program)])?;
    for file in files {
        fs::copy(fixtures.join(file), directory.join(file))?;
    }
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    Ok((String::from_utf8_lossy(&ran.stdout).into_owned(), directory))
}

/// What [`run`] printed.
///
/// # Errors
///
/// Fails when [`run`] does.
fn printed(name: &str, program: &str, files: &[&str]) -> io::Result<String> {
    Ok(run(name, program, files)?.0)
}

/// A changed header that has checksum cards gets the ones `AstroPy` writes, so every sum of the file
/// still holds; a deleted card stays deleted.
#[test]
fn checksum_cards_are_renewed() -> io::Result<()> {
    let program = include_str!("../fixtures/fits_files/sealed.byn");
    let (shown, directory) = run("fits-sealed", program, &["sealed.fits"])?;
    assert_eq!(
        shown,
        "11.0\nFalse True\nFalse\nKeyword 'KEY3' not found.\n"
    );
    let astropy = include_bytes!("../fixtures/fits_files/sealed_after.fits");
    let ours = fs::read(directory.join("after.fits"))?;
    assert!(timeless(&ours) == timeless(astropy), "after.fits differs");
    Ok(())
}

/// The cores add up the data of a changed file in pieces, to the sum that writing it gave.
#[test]
fn sums_in_pieces_are_the_sums_of_the_whole() -> io::Result<()> {
    let program = include_str!("../fixtures/fits_files/pieces.byn");
    assert_eq!(printed("fits-sum-pieces", program, &[])?, "done\n");
    Ok(())
}

/// Random calls of `setval` and `delval`, on seven types of HDU and with every argument, leave the
/// file `AstroPy` leaves, byte for byte, and raise its `KeyError`s.
#[test]
fn changed_files_are_astropy_s() -> io::Result<()> {
    let program = include_str!("../fixtures/fits_files/changes.byn");
    let shown = printed("fits-changes", program, &["start.fits", "changes.txt"])?;
    assert_eq!(shown, "60 of 60 files are AstroPy's\n");
    Ok(())
}

/// `info` prints `AstroPy`'s lines for every type of HDU, `getval` reads each type of value, and
/// what cannot be done raises an error that leaves the file alone.
#[test]
fn files_are_listed_and_errors_told() -> io::Result<()> {
    let program = include_str!("../fixtures/fits_files/files.byn");
    let shown = printed("fits-files", program, &["start.fits"])?;
    assert_eq!(
        shown,
        "Filename: start.fits\n\
         No.    Name      Ver    Type      Cards   Dimensions   Format\n\
         \x20 0  PRIMARY       1 PrimaryHDU      32   (4, 3)   float32   \n\
         \x20 1  SCI           2 ImageHDU        37   (4, 3)   int16 (rescales to uint16)   \n\
         \x20 2  EMPTY         1 ImageHDU         6   ()      \n\
         \x20 3  CAT           1 BinTableHDU     39   3R x 2C   [J, 5A]   \n\
         \x20 4                1 TableHDU        11   2R x 1C   [F8.2]   \n\
         \x20 5  COMP          1 CompImageHDU     34   (30, 20)   int16   \n\
         \x20 6  COMPRESSED_IMAGE    1 CompImageHDU      9   (30, 20)   int16 (rescales to uint16)   \n\
         \x20 7  HOLES         1 CompImageHDU      8   (30, 20)   float32   \n\
         \x20 8  LOWER         1 ImageHDU         9   (4, 3)   int16 (rescales to float32)   \n\
         \x20 9  BYTES         1 ImageHDU        10   (4, 3)   uint8 (rescales to int8)   \n\
         \x2010                1 ImageHDU         6   (7,)   float64   \n\
         30.0 SCI 2 True 7\n\
         Keyword 'NOPE' not found.\n\
         work.fits: there is no HDU 40, or the file is not a FITS file\n\
         Keyword 'NOPE' not found.\n\
         the cards a header starts with, which say how its data is laid out, cannot be changed, moved or parted\n\
         the cards a header starts with, which say how its data is laid out, cannot be changed, moved or parted\n\
         the cards a header starts with, which say how its data is laid out, cannot be changed, moved or parted\n\
         set\n\
         the cards a header starts with, which say how its data is laid out, cannot be changed, moved or parted\n\
         Keyword 'NOPE' not found.\n\
         6 11.0\n\
         noise.fits: the file is not a FITS file: it does not start with SIMPLE\n"
    );
    Ok(())
}

/// `fits.open` finds each HDU of a file of every type by number, name, and name and version, and
/// reads its header and data, as `AstroPy` does.
#[test]
fn a_file_is_opened_as_astropy_opens_it() -> io::Result<()> {
    let program = include_str!("../fixtures/fits_files/open.byn");
    let shown = printed("fits-open", program, &["start.fits"])?;
    assert_eq!(shown, include_str!("../fixtures/fits_files/open.txt"));
    Ok(())
}

/// An `HDU` read out of a temporary list, a struct's field or an argument gives its data, and one
/// that does not hold what the line asks for raises an error that says what it holds.
#[test]
fn an_hdu_s_data_is_read_wherever_the_hdu_is() -> io::Result<()> {
    let program = r#"import fits


class Row(Struct):
    a: i32
    name: str


class Held(Struct):
    files: list[fits.HDUList]


def rows(path: str) -> Raises[DataFrame[Row], OSError | KeyError | ValueError]:
    return fits.open(path)["CAT"].data


def peak(hdu: fits.HDU) -> Raises[float, OSError]:
    return hdu.data.max()


def main() -> Raises[None, OSError | KeyError | ValueError]:
    held = Held([fits.open("start.fits"), fits.fitsopen("start.fits")])
    print(rows("start.fits").a.sum(), held.files[1][0].data.sum(), peak(held.files[0]["SCI"]))
    for number in [2, 3, 4]:
        try:
            print(held.files[0][number].data.sum())
        except OSError as error:
            print(error.strerror)
    try:
        cube: Array[f32, 3] = held.files[0][0].data
    except OSError as error:
        print(error.strerror)
    try:
        table: DataFrame[Row] = held.files[0][0].data
    except ValueError as error:
        print(error.message)
    images = [hdu.data for hdu in held.files[0] if hdu.name in ["PRIMARY", "SCI"]]
    print(images[1].sum(), len(images))
"#;
    assert_eq!(
        printed("fits-hdu-places", program, &["start.fits"])?,
        "6 66.0 11.0\n\
         HDU 2 of the FITS file holds no image\n\
         HDU 3 of the FITS file is a binary table, not an image; read it into a `DataFrame`\n\
         HDU 4 of the FITS file is an ASCII table, not an image; read it into a `DataFrame`\n\
         HDU 0 of the FITS file holds an image of rank 2, not rank 3 as the program asks\n\
         start.fits: HDU 0 is the primary HDU, an image, not a binary table\n\
         66.0 2\n"
    );
    Ok(())
}

/// HDUs made of every type of number, of a table and of a header alone, and those of a file, are
/// written byte for byte as `AstroPy` writes them, but for the time in the checksum cards. The data
/// of each is read back without a file, and a file can be written over itself.
#[test]
fn made_files_are_astropy_s() -> io::Result<()> {
    let program = include_str!("../fixtures/fits_files/write.byn");
    let files = ["fits_files/start.fits"];
    let (shown, written) =
        super::time_columns::run("fits-made", program, &files, &["made.fits", "joined.fits"])?;
    let list = include_str!("../fixtures/fits_files/write.txt");
    assert_eq!(
        shown.strip_prefix(list),
        Some(
            "5 15 (3, 2) [0 1 2 3 4 5] [[0. 2.]\n [3. 5.]]\n     \
             name   mag  small  big   seen\n\
             0    Vega  0.03      1    7   True\n\
             1  Sirius -1.46   <NA>    9  False\n\
             66.0 66.0 0.0 132.0\n"
        )
    );
    let made = include_bytes!("../fixtures/fits_files/made.fits");
    assert!(timeless(&written[0]) == timeless(made), "made.fits differs");
    let joined = include_bytes!("../fixtures/fits_files/joined.fits");
    assert!(written[1] == joined, "joined.fits differs");
    Ok(())
}

/// The file and the `DATASUM` of an HDU made of 20,001 numbers of each type, turned to a file's
/// order a piece at a time, are those of `fits.writeto`, which the runtime writes (roadmap
/// 4.2.19.40).
#[test]
fn long_images_of_each_type_are_what_writeto_writes() -> io::Result<()> {
    let kinds = [
        "u8", "i8", "i16", "u16", "i32", "u32", "i64", "u64", "f32", "f64",
    ];
    let checks = kinds.map(|kind| {
        format!(
            r#"    {kind}_image = numbers.astype({kind})
    fits.writeto("plain.fits", {kind}_image, overwrite=True)
    fits.PrimaryHDU({kind}_image).writeto("made.fits", overwrite=True)
    same = (Path("made.fits").read_bytes() == Path("plain.fits").read_bytes()).all()
    fits.writeto("plain.fits", {kind}_image, overwrite=True, checksum=True)
    fits.PrimaryHDU({kind}_image).writeto("made.fits", overwrite=True, checksum=True)
    {kind}_read: Array[f64, 1] = fits.getdata("made.fits", checksum=True)
    print("{kind}", same, {kind}_read[20000], datasum("made.fits") == datasum("plain.fits"))
"#
        )
    });
    let program = format!(
        r#"from pathlib import Path

import fits
from fits import VerifyError


def datasum(path: str) -> Raises[str, OSError | KeyError]:
    return fits.getheader(path)["DATASUM"]


def main() -> Raises[None, OSError | KeyError | VerifyError]:
    numbers = Array.arange(20001) * 7919 % 120
{}"#,
        checks.concat()
    );
    let expected: String = kinds
        .map(|kind| format!("{kind} True 40.0 True\n"))
        .concat();
    assert_eq!(printed("fits-long-images", &program, &[])?, expected);
    Ok(())
}

/// What cannot be written or read of a made HDU raises an error that says why: a file that is
/// there, HDUs in the wrong order, with `AstroPy`'s report, data of another kind, rank or type,
/// text that is not ASCII, and a file gone since it was opened. The cards that say how the data is
/// laid out are put back when a program deletes one.
#[test]
fn what_a_made_file_refuses_is_told() -> io::Result<()> {
    let program = include_str!("../fixtures/fits_files/refused.byn");
    let files = ["fits_files/start.fits"];
    let (shown, _) = super::time_columns::run("fits-refused", program, &files, &[])?;
    assert_eq!(shown, include_str!("../fixtures/fits_files/refused.txt"));
    Ok(())
}

/// `fits.append`, `fits.update`, `hdu.data = image` and the changes of an `HDUList`, with
/// `Header.update`, leave the file `AstroPy` leaves, byte for byte, and raise its errors.
#[test]
fn updated_files_are_astropy_s() -> io::Result<()> {
    let program = include_str!("../fixtures/fits_files/update.byn");
    let (shown, written) =
        super::time_columns::run("fits-updated", program, &[], &["updated.fits"])?;
    assert_eq!(shown, include_str!("../fixtures/fits_files/update.txt"));
    let updated = include_bytes!("../fixtures/fits_files/updated.fits");
    assert!(
        timeless(&written[0]) == timeless(updated),
        "updated.fits differs"
    );
    Ok(())
}

/// The page's example of changing the HDUs of a file runs and prints the output the page shows.
#[test]
fn the_page_s_example_of_changing_hdus_runs() -> io::Result<()> {
    let (program, shown) = example("### Changing the HDUs of a file\n");
    let mut trimmed = String::new();
    for line in printed("fits-update-page", program, &[])?.lines() {
        trimmed.push_str(line.trim_end());
        trimmed.push('\n');
    }
    assert_eq!(trimmed, shown);
    Ok(())
}

/// The first program and the first output of the section `title` of the data files page.
fn example(title: &str) -> (&'static str, &'static str) {
    let page = include_str!("../../../../docs/reference/data-files.md");
    let section = page.split(title).nth(1).unwrap_or_default();
    let block = |fence: &str| {
        let text = section.split(fence).nth(1).unwrap_or_default();
        &text[..text.find("```").unwrap_or_default()]
    };
    (block("```python\n"), block("```text\n"))
}

/// The page's example of `fits.open` runs and prints the output the page shows.
#[test]
fn the_page_s_example_of_opening_a_file_runs() -> io::Result<()> {
    let (program, shown) = example("### Opening a file\n");
    assert_eq!(printed("fits-open-page", program, &[])?, shown);
    Ok(())
}

/// The page's example of writing several HDUs runs and prints the output the page shows.
#[test]
fn the_page_s_example_of_writing_hdus_runs() -> io::Result<()> {
    let (program, shown) = example("### Writing a file of several HDUs\n");
    let mut trimmed = String::new();
    for line in printed("fits-write-page", program, &[])?.lines() {
        trimmed.push_str(line.trim_end());
        trimmed.push('\n');
    }
    assert_eq!(trimmed, shown);
    Ok(())
}

/// The reference page's example runs and prints the output the page shows, which has no spaces at
/// the ends of its lines.
#[test]
fn the_data_files_page_s_example_runs() -> io::Result<()> {
    let (program, shown) = example("### Changing and listing a file\n");
    let mut trimmed = String::new();
    for line in printed("fits-files-page", program, &[])?.lines() {
        trimmed.push_str(line.trim_end());
        trimmed.push('\n');
    }
    assert_eq!(trimmed, shown);
    Ok(())
}
