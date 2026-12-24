//! `fits.open(name, mode="update")` (roadmap 4.2.19.16): what `flush`, `close` and the end of a
//! `with` block save, and that a full disk or a killed program, in the middle of either way to save,
//! loses nothing. The file saved is `AstroPy` 8.0.3's for the same changes, byte for byte.

use super::time_columns::{fixture, run};
use super::{baryon_build, package, stderr};
use std::io;
use std::path::Path;
use std::process::{Command, Output};
use std::{fs, os::unix::process::ExitStatusExt};

/// Cards changed and added, an image changed, HDUs added and taken out, a file with checksums, a
/// list saved twice, and what is refused.
const SAVES: &str = r#"
import fits
import warnings
from pathlib import Path


def main() -> Raises[None, OSError | ValueError | KeyError | fits.VerifyError]:
    name = "star.fits"
    fits.writeto(name, Array.arange(6).astype(f32).reshape((2, 3)))
    with fits.open(name, mode="update") as hdul:
        hdul[0].header["OBJECT"] = ("Vega", "a star")
        image: Array[f32, 2] = hdul[0].data
        hdul[0].data = image * f32(2.0)
        hdul.append(fits.ImageHDU(Array.arange(4).astype(i16), name="SCI"))
        hdul.flush()
        line: Array[f32, 1] = hdul[1].data
        print(len(fits.open(name)), line)
        hdul["SCI"].header["EXPTIME"] = 30.0
        del hdul[0].header["EXTEND"]
    print("EXTEND" in fits.getheader(name))
    kept: Array[f32, 2] = fits.getdata(name)
    print(kept)
    seconds: float = fits.getheader(name, 1)["EXPTIME"]
    print(seconds)
    hdul = fits.open(name, mode="update")
    del hdul["SCI"]
    for card in range(40):
        hdul[0].header[f"K{card}"] = card
    hdul.close()
    hdul[0].header["LATE"] = 1
    hdul.close()
    with fits.open(name) as after:
        print(len(after), len(after[0].header), "LATE" in after[0].header)
    fits.writeto("sums.fits", Array.arange(6).astype(f32), checksum=True)
    with fits.open("sums.fits", mode="update") as hdul:
        hdul[0].header["OBJECT"] = "Vega"
    with warnings.catch_warnings():
        # A checksum that does not fit would be an error.
        warnings.simplefilter("error")
        summed: Array[f32, 1] = fits.getdata("sums.fits", checksum=True)
        print(summed.sum())
    with warnings.catch_warnings(record=True) as told:
        with fits.open(name, mode="denywrite") as hdul:
            hdul[0].header["LATE"] = 1
            hdul.flush()
        print(told.records()[0].message, "LATE" in fits.getheader(name))
    hdul = fits.open(name, mode="update")
    hdul[0].header["OBJECT"] = "Deneb"
    fits.writeto(name, Array.zeros(3), overwrite=True)
    try:
        hdul.flush()
    except OSError as error:
        print(error.strerror)
    try:
        fits.open("none.fits", mode="update")
    except OSError as error:
        print(error.strerror, Path("none.fits").exists())
    hdul = fits.open(name, mode="update")
    hdul[0] = fits.ImageHDU(Array.zeros(3))
    try:
        hdul.close()
    except OSError as error:
        print("0th element is not a primary HDU" in error.strerror)
"#;

/// What [`SAVES`] prints.
const SAVED: &str = "\
2 [0. 1. 2. 3.]
True
[[ 0.  2.  4.]
 [ 6.  8. 10.]]
30.0
1 47 False
15.0
Flush for 'readonly' mode is not supported. False
star.fits: the HDUs of the file changed after it was opened
No such file or directory False
True
";

/// Changes are saved by `flush`, `close` and the end of a block, and no others.
#[test]
fn changes_are_saved() -> io::Result<()> {
    let (shown, _) = run("fits-update-mode", SAVES, &[], &[])?;
    assert_eq!(shown, SAVED);
    Ok(())
}

/// The changes that `fixtures/fits_update_mode/record.py` makes with `AstroPy`: in place, with
/// longer headers, and with HDUs added, put between others and taken out.
const CHANGES: &str = r#"
import fits


def main() -> Raises[None, OSError | ValueError | KeyError | fits.VerifyError]:
    name = "updated.fits"
    fits.writeto(name, Array.arange(6).astype(f32).reshape((2, 3)))
    header = fits.Header()
    header["EXTNAME"] = "SCI"
    fits.append(name, Array.arange(4).astype(i16), header)
    with fits.open(name, mode="update") as hdul:
        hdul[0].header["OBJECT"] = ("Vega", "a star")
        image: Array[f32, 2] = hdul[0].data
        hdul[0].data = image * f32(2.0)
        hdul.append(fits.ImageHDU(Array.arange(4).astype(f64), name="NEW"))
        hdul.flush()
        hdul["SCI"].header["EXPTIME"] = 30.0
        told = ["made by a pipeline " for _ in range(6)]
        hdul["NEW"].header["HISTORY"] = "".join(told)
        del hdul[0].header["OBJECT"]
    with fits.open(name, mode="update") as hdul:
        for card in range(40):
            hdul["SCI"].header[f"K{card}"] = card
        hdul.insert(1, fits.ImageHDU(Array.zeros((2, 2)).astype(u8), name="MASK"))
        del hdul["NEW"]
"#;

/// The file saved is the one `AstroPy` saves.
#[test]
fn the_file_saved_is_astropys() -> io::Result<()> {
    let (_, kept) = run("fits-update-astropy", CHANGES, &[], &["updated.fits"])?;
    let expected = fs::read(fixture("fits_update_mode/updated.fits"))?;
    assert!(kept[0] == expected, "the files differ");
    Ok(())
}

/// Makes a file of two HDUs, the second after 1.6 MB of pixels; when it is there, changes a card of
/// each header, and with the file `grow` there too, adds an image.
const LIMITED: &str = r#"
import fits
from pathlib import Path


def main() -> Raises[None, OSError | fits.VerifyError]:
    name = "large.fits"
    if not Path(name).exists():
        image = Array.arange(400000).astype(f32).reshape((400, 1000)).copy()
        first = fits.PrimaryHDU(image)
        first.header["OBJECT"] = "Vega"
        second = fits.ImageHDU(Array.zeros(3), name="SCI")
        second.header["OBJECT"] = "Vega"
        fits.HDUList([first, second]).writeto(name)
        return
    try:
        with fits.open(name, mode="update") as hdul:
            hdul[0].header["OBJECT"] = "Deneb"
            hdul[1].header["OBJECT"] = "Deneb"
            if Path("grow").exists():
                hdul.append(fits.ImageHDU(Array.zeros(3)))
        print("saved")
    except OSError as error:
        print(error.strerror)
"#;

/// Runs `executable` in `directory` where no file may grow past 1 MB, or be written to there:
/// what lies beyond fails, as on a full disk, or with `killed` ends the program there and then.
/// The shell counts the limit in blocks of 512 bytes on Linux and of 1,024 on macOS.
fn limited(executable: &Path, directory: &Path, killed: bool) -> io::Result<Output> {
    let trap = if killed { "" } else { "trap '' XFSZ; " };
    Command::new("sh")
        .arg("-c")
        .arg(format!("{trap}ulimit -c 0; ulimit -f 1000; exec \"$0\""))
        .arg(executable)
        .current_dir(directory)
        .output()
}

/// How many files in `directory` have a name that starts with `start`.
fn count(directory: &Path, start: &str) -> io::Result<usize> {
    let mut found = 0;
    for entry in fs::read_dir(directory)? {
        found += usize::from(entry?.file_name().to_string_lossy().starts_with(start));
    }
    Ok(found)
}

/// How many cards of the file `held` say each of the two objects, the pixels being those of
/// `original` still.
fn objects(held: &[u8], original: &[u8]) -> (usize, usize) {
    assert_eq!(held.len(), original.len());
    let mut told = [0, 0];
    for (now, before) in held.chunks(80).zip(original.chunks(80)) {
        let which = ["Vega", "Deneb"]
            .iter()
            .position(|name| now.starts_with(format!("OBJECT  = '{name:<8}'").as_bytes()));
        match which {
            Some(which) => told[which] += 1,
            None => assert_eq!(now, before),
        }
    }
    (told[0], told[1])
}

/// A save that fails halfway, or a program killed there, leaves the old file when a new one is
/// written, and in place whole headers, each the old or the new, and every pixel.
#[test]
fn a_save_stopped_halfway_loses_nothing() -> io::Result<()> {
    let program = LIMITED.trim_start();
    let directory = package("fits-update-limited", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let whole = || Command::new(&executable).current_dir(&directory).output();
    let path = directory.join("large.fits");
    let _ = fs::remove_file(&path);
    let _ = fs::remove_file(directory.join("grow"));
    assert!(whole()?.status.success());
    let original = fs::read(&path)?;
    assert_eq!(objects(&original, &original), (2, 0));

    // In place: the first header is written, and the second, past the limit, is not.
    let failed = limited(&executable, &directory, false)?;
    assert_eq!(String::from_utf8_lossy(&failed.stdout), "File too large\n");
    assert_eq!(objects(&fs::read(&path)?, &original), (1, 1));
    fs::write(&path, &original)?;
    let killed = limited(&executable, &directory, true)?;
    assert!(killed.status.signal().is_some(), "{killed:?}");
    assert_eq!(objects(&fs::read(&path)?, &original), (1, 1));

    // A new file: the old one stays, and the new one goes, unless the program is killed.
    fs::write(&path, &original)?;
    fs::write(directory.join("grow"), "")?;
    let failed = limited(&executable, &directory, false)?;
    assert_eq!(String::from_utf8_lossy(&failed.stdout), "File too large\n");
    assert_eq!(fs::read(&path)?, original);
    assert_eq!(count(&directory, ".large.fits.baryon-")?, 0);
    let killed = limited(&executable, &directory, true)?;
    assert!(killed.status.signal().is_some(), "{killed:?}");
    assert_eq!(fs::read(&path)?, original);
    assert_eq!(count(&directory, ".large.fits.baryon-")?, 1);

    // With room, the save goes through.
    let saved = whole()?;
    assert_eq!(String::from_utf8_lossy(&saved.stdout), "saved\n");
    let grown = fs::read(&path)?;
    assert_eq!(objects(&grown[..original.len()], &original), (0, 2));
    assert_eq!(grown.len(), original.len() + 5760);
    Ok(())
}

/// Makes a file, and when it is there, writes over it, or changes it, in each of the ways that end
/// in one call.
const CALLS: &str = r#"
import fits
from pathlib import Path


class Star(Struct):
    flux: f64


def tried(name: str, way: int) -> Raises[None, OSError | KeyError | ValueError | fits.VerifyError]:
    image = Array.ones((400, 1000), f32)
    if way == 0:
        fits.setval(name, "LAST", ext=1, value=1)
    elif way == 1:
        fits.delval(name, "K0")
    elif way == 2:
        fits.append(name, image)
    elif way == 3:
        try:
            fits.update(name, image, 1)
        except IndexError as error:
            print(error.message)
    elif way == 4:
        fits.writeto(name, image, overwrite=True)
    elif way == 5:
        fits.HDUList([fits.PrimaryHDU(image)]).writeto(name, overwrite=True)
    elif way == 6:
        fits.writeto(name, DataFrame([Star(1.0) for _ in range(200000)]), overwrite=True)


def filled(cards: int) -> fits.Header:
    header = fits.Header()
    for card in range(cards):
        header[f"K{card}"] = card
    return header


def main() -> Raises[None, OSError | KeyError | ValueError | fits.VerifyError]:
    name = "large.fits"
    if not Path(name).exists():
        # One card fewer, and the first header needs a block less; one more, and the second needs
        # another.
        fits.writeto(name, Array.zeros((400, 1000), f32), filled(31))
        fits.append(name, Array.zeros(3), filled(29))
        print(len(fits.getheader(name)), len(fits.getheader(name, 1)))
        return
    for way in range(7):
        try:
            tried(name, way)
            print(way, "written")
        except OSError as error:
            print(way, error.strerror)
"#;

/// What [`CALLS`] prints when each of its calls ends as `told` says.
fn lines(told: &str) -> String {
    let lines: Vec<String> = (0..7).map(|way| format!("{way} {told}\n")).collect();
    lines.concat()
}

/// Every call that writes over a file leaves the old one when it cannot write the new one whole.
#[test]
fn calls_that_fail_halfway_leave_the_file() -> io::Result<()> {
    let directory = package("fits-calls-limited", &[("main.byn", CALLS.trim_start())])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let whole = || Command::new(&executable).current_dir(&*directory).output();
    let path = directory.join("large.fits");
    assert_eq!(String::from_utf8_lossy(&whole()?.stdout), "36 35\n");
    let original = fs::read(&path)?;
    let failed = limited(&executable, &directory, false)?;
    let shown = String::from_utf8_lossy(&failed.stdout).into_owned();
    let expected = lines("File too large");
    assert_eq!(shown, expected);
    assert_eq!(fs::read(&path)?, original);
    assert_eq!(count(&directory, ".large.fits.baryon-")?, 0);
    let killed = limited(&executable, &directory, true)?;
    assert!(killed.status.signal().is_some(), "{killed:?}");
    assert_eq!(fs::read(&path)?, original);
    let shown = String::from_utf8_lossy(&whole()?.stdout).into_owned();
    let expected = lines("written");
    assert_eq!(shown, expected);
    Ok(())
}
