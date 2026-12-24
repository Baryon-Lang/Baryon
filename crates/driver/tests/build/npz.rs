//! `NumPy`'s `.npz` archives (decision 0043), built and run: `Array.load(path)["x"]` reads
//! archives `NumPy` wrote, `Array.savez` writes the bytes `NumPy` writes, and an archive that is
//! damaged, claims more than it holds or lacks the array raises an error.
//!
//! The archives in `tests/fixtures/npz` were written by `NumPy`; its `README.md` says how.

use super::{Scratch, baryon_build, package};
use std::fs;
use std::io;
use std::path::Path;
use std::process::{Command, Output};

/// The directory of archives `NumPy` wrote.
fn fixtures() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/npz"))
}

/// Valgrind set to fail on an error or a lost block, when it can run here.
fn valgrind() -> Option<Command> {
    let there = Command::new("valgrind")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success());
    there.then(|| {
        let mut command = Command::new("valgrind");
        command.args([
            "--quiet",
            "--error-exitcode=99",
            "--leak-check=full",
            "--errors-for-leak-kinds=definite",
        ]);
        command
    })
}

/// Builds `program` as the package `name` with the archives and `more` files beside it, runs it
/// there, under Valgrind where that can run, and returns what it printed and the package's
/// directory, which is removed when it is dropped.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
fn run(name: &str, program: &str, more: &[(&str, &[u8])]) -> io::Result<(Output, Scratch)> {
    let directory = package(name, &[("main.byn", program)])?;
    for file in ["named", "compressed", "lzma", "bomb", "wide"] {
        let file = format!("{file}.npz");
        fs::copy(fixtures().join(&file), directory.join(&file))?;
    }
    for (file, bytes) in more {
        fs::write(directory.join(file), bytes)?;
    }
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{output:?}");
    let mut command = match valgrind() {
        Some(mut command) => {
            command.arg(&executable);
            command
        }
        None => Command::new(&executable),
    };
    let run = command.current_dir(&directory).output()?;
    Ok((run, directory))
}

/// A program reads the arrays of both kinds of archive by name, the ones given by position as
/// `arr_0`, a name held in a variable, and a member by its whole name, and uses the array in an
/// expression.
#[test]
fn numpy_archives_are_read_by_name() {
    let program = "\
def main() -> Raises[None, OSError | KeyError]:
    grid: Array[f64, 2] = Array.load(\"named.npz\")[\"arr_0\"]
    print(grid, grid.shape)
    for name in [\"small\", \"small.npy\"]:
        small: Array[i16, 1] = Array.load(\"named.npz\")[name]
        print(small)
    path = \"named\"
    flags: Array[bool, 1] = Array.load(file=f\"{path}.npz\")[\"flags\"]
    print(flags)
    waves: Array[complex128, 1] = Array.load(\"named.npz\")[\"waves\"]
    print(waves)
    table: Array[f64, 2] = Array.load(\"compressed.npz\")[\"grid\"]
    print(table.shape, table.sum())
    far: Array[i16, 1] = Array.load(\"wide.npz\")[\"small\"]
    print(far)
    print(Array.load(\"bomb.npz\")[\"x\"][2], Array.load(\"bomb.npz\")[\"x\"].sum() + 1.0)
";
    let (output, _) = run("npz_read", program, &[]).unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "[[ 0.  1.  2.]\n \
         [10. 11. 12.]] (2, 3)\n\
         [  1  -2 300]\n\
         [  1  -2 300]\n\
         [ True False  True]\n\
         [ 1.+2.j  -0.-0.5j]\n\
         (400, 3) 7200.0\n\
         [  1  -2 300]\n\
         2.0 4.0\n"
    );
}

/// `savez` writes the bytes `NumPy` writes, `.npz` added to a path without it, and what
/// `savez_compressed` writes reads back: views, an array computed in the call, one with no
/// element and a name outside ASCII. The arguments are computed in the order they are written.
#[test]
fn saved_archives_match_numpy() {
    let program = "\
def said(text: str) -> str:
    print(text)
    return text.copy()


def ones(n: int) -> Array[f64, 1]:
    print(\"ones\", n)
    return Array.ones(n)


def main() -> Raises[None, OSError | KeyError]:
    grid = Array.zeros((2, 3))
    for i in range(2):
        for j in range(3):
            grid[i, j] = 10.0 * i + j
    small: Array[i16, 1] = Array.load(\"named.npz\")[\"small\"]
    flags: Array[bool, 1] = Array.load(\"named.npz\")[\"flags\"]
    waves: Array[complex128, 1] = Array.load(\"named.npz\")[\"waves\"]
    Array.savez(\"out\", grid, small=small, flags=flags, waves=waves)
    empty = Array.zeros((0, 3))
    Array.savez_compressed(σ=ones(3) * 2.0, file=said(\"small.npz\"), empty=empty, column=grid[:, 1])
    print(Array.load(\"small.npz\")[\"σ\"], Array.load(\"small.npz\")[\"column\"])
    again: Array[f64, 2] = Array.load(\"small.npz\")[\"empty\"]
    print(again.shape)
    Array.savez(\"none.npz\")
    try:
        Array.savez(\"missing/out.npz\", ones(2), grid)
    except OSError as error:
        print(error)
";
    let (output, directory) = run("npz_saved", program, &[]).unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "ones 3\nsmall.npz\n[2. 2. 2.] [ 1. 11.]\n(0, 3)\nones 2\n\
         [Errno 2] No such file or directory: 'missing/out.npz'\n"
    );
    let saved = fs::read(directory.join("out.npz")).unwrap();
    let numpy = fs::read(fixtures().join("named.npz")).unwrap();
    assert!(saved == numpy, "the archive is not the one `NumPy` writes");
    // The end record of an archive of no array, which is all of it.
    let none = fs::read(directory.join("none.npz")).unwrap();
    assert_eq!(none, [&b"PK\x05\x06"[..], &[0; 18]].concat());
}

/// An array that is not there raises `KeyError` as in `NumPy`; one of another type, and an
/// archive that is cut off, altered or no archive, raise `OSError`, saying what was found.
#[test]
fn archives_unlike_the_program_raise() {
    let named = fs::read(fixtures().join("named.npz")).unwrap();
    // `small` is the first member, 134 bytes from byte 59, and its last number is 300.
    let mut changed = named.clone();
    changed[59 + 132] ^= 1;
    // Its entry in the central directory: its sizes and where it starts.
    let directory = named
        .windows(4)
        .position(|window| window == b"PK\x01\x02")
        .unwrap();
    let with = |offset: usize, value: u32| {
        let mut bytes = named.clone();
        bytes[directory + offset..directory + offset + 4].copy_from_slice(&value.to_le_bytes());
        bytes
    };
    let (sizes, far, huge) = (with(24, 9), with(42, 900_000), with(20, u32::MAX - 1));
    // The ZIP64 record's place of the directory, a number past what an `int` holds.
    let mut past = fs::read(fixtures().join("wide.npz")).unwrap();
    let place = past.len() - 98 + 48;
    past[place..place + 8].fill(0xFF);
    let program = "\
def read(path: str, name: str) -> None:
    try:
        small: Array[i16, 1] = Array.load(path)[name]
        print(small)
    except KeyError as error:
        print(\"KeyError\", error.message)
    except OSError as error:
        print(error.kind, error.strerror)


def main() -> None:
    read(\"named.npz\", \"smal\")
    read(\"named.npz\", \"waves\")
    for path in [
        \"changed.npz\",
        \"sizes.npz\",
        \"far.npz\",
        \"huge.npz\",
        \"past.npz\",
        \"cut.npz\",
        \"notes.npz\",
        \"one.npy\",
        \"gone.npz\",
    ]:
        read(path, \"small\")
    read(\"lzma.npz\", \"x\")
    path = \"named.npz\"
    try:
        print(Array.load(path))
    except OSError as error:
        print(error.strerror)
";
    let more = [
        ("changed.npz", &changed[..]),
        ("sizes.npz", &sizes),
        ("far.npz", &far),
        ("huge.npz", &huge),
        ("past.npz", &past),
        ("cut.npz", &named[..named.len() - 30]),
        ("notes.npz", b"some notes, not an archive at all"),
        ("one.npy", &named[59..59 + 134]),
    ];
    let (output, _) = run("npz_failing", program, &more).unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "KeyError smal is not a file in the archive\n\
         ErrorKind.INVALID_DATA the array 'waves': the .npy file holds elements of type '<c16', \
         not '<i2' as the program asks\n\
         ErrorKind.INVALID_DATA the array 'small' is damaged: its checksum does not match\n\
         ErrorKind.INVALID_DATA the archive gives two sizes for the array 'small'\n\
         ErrorKind.INVALID_DATA the archive ends before the array 'small'\n\
         ErrorKind.INVALID_DATA the archive ends inside the array 'small'\n\
         ErrorKind.INVALID_DATA the archive ends before its list of arrays\n\
         ErrorKind.INVALID_DATA the file is not a .npz archive, or its end is missing\n\
         ErrorKind.INVALID_DATA the file is not a .npz archive, or its end is missing\n\
         ErrorKind.INVALID_DATA the file is a .npy file, which holds one array: \
         `Array.load(path)` reads it\n\
         ErrorKind.FILE_NOT_FOUND No such file or directory\n\
         ErrorKind.INVALID_DATA the array 'x' is compressed in a way NumPy does not use\n\
         the file is a .npz archive, whose arrays are read by name: Array.load(path)[\"x\"]\n"
    );
}
