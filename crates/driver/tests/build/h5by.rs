//! HDF5 files (decision 0052), built and run: `h5by.File` reads the files h5py wrote, their
//! datasets, whole or picked by a subscript, deflated or not, and their attributes come out as
//! h5py gives them, and a name or a subscript unlike the file raises `KeyError`, `IndexError`
//! or `ValueError` with h5py's messages.
//!
//! The files in `tests/fixtures/hdf5` were written by h5py; its `README.md` says how.

use super::{Scratch, baryon_build, package};
use std::fs;
use std::io;
use std::path::Path;
use std::process::{Command, Output};

/// Builds `program` as the package `name` with h5py's files beside it, runs it there, and
/// returns what it printed and the package's directory, which is removed when it is dropped.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
pub(super) fn run(name: &str, program: &str) -> io::Result<(Output, Scratch)> {
    let fixtures = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/hdf5"));
    let directory = package(name, &[("main.byn", program)])?;
    for file in [
        "earliest.h5",
        "latest.h5",
        "unsigned.h5",
        "links.h5",
        "shared.h5",
        "chains.h5",
        "soft.h5",
        "paged.h5",
    ] {
        fs::copy(fixtures.join(file), directory.join(file))?;
    }
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{output:?}");
    let run = Command::new(&executable).current_dir(&directory).output()?;
    Ok((run, directory))
}

/// A program reads datasets whole and in part, deflated ones among them, as the types it
/// names, and the attributes, groups and names, typed by where they go.
#[test]
fn h5by_files_are_read() {
    let program = "\
import h5by


def main() -> Raises[None, OSError | KeyError | IndexError | ValueError]:
    f = h5by.File(\"latest.h5\")
    temp: Array[f32, 3] = f[\"run1/temp\"][...]
    print(temp.shape, temp[1, 2, 3])
    part: Array[f64, 2] = f[\"run1\"][\"temp\"][1, ::2, 1:3]
    print(part)
    grid: Array[f64, 2] = f[\"deflated\"][...]
    print(grid[5, :])
    picked: Array[f64, 1] = f[\"deflated\"][5, ::3]
    print(picked)
    count: Array[i32, 1] = f[\"count\"][...]
    print(count)
    dset = f[\"run1/temp\"]
    print(dset.name, dset.shape, dset.ndim, dset.size, dset.dtype)
    units: str = dset.attrs[\"units\"]
    title: str = f.attrs[\"title\"]
    version: int = f.attrs[\"version\"]
    weights: Array[f64, 1] = f.attrs[\"weights\"]
    print(units, title, version, weights)
    print(f.keys())
    print(f[\"run1\"].keys(), \"run1/temp\" in f, \"nope\" in f, \"units\" in dset.attrs)
    run: h5by.Group = f[\"run1\"]
    print(run.name, run.keys(), \"temp\" in run, dset.attrs.keys())
    f.close()
    with h5by.File(\"earliest.h5\", \"r\") as old:
        last: Array[i64, 1] = old[\"long\"][-3:]
        big: Array[i16, 1] = old[\"big\"][...]
        print(last, big)
";
    let (output, _) = run("h5by_read", program).unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "(2, 3, 4) 293.5\n\
         [[283.5 284.5]\n [291.5 292.5]]\n\
         [12.5 13.  13.5 14.  14.5]\n\
         [12.5 14. ]\n\
         [ 7 -8  9]\n\
         /run1/temp [2, 3, 4] 3 24 <f4\n\
         K test run 3 [0.5  1.25]\n\
         ['big', 'compact', 'count', 'deflated', 'grow', 'grow2', 'long', 'many', 'plain', \
         'run1', 'scalar', 'shuffled', 'single']\n\
         ['temp'] True False True\n\
         /run1 ['temp'] True ['units']\n\
         [397 398 399] [  1  -2 300]\n"
    );
}

/// A missing object or attribute raises h5py's `KeyError`, a subscript that picks nothing its
/// `IndexError` or `ValueError`, and a file that is not HDF5 `OSError`, each caught by the
/// program.
#[test]
fn h5by_errors_are_raised_as_h5py_raises_them() {
    let program = "\
import h5by


def main() -> Raises[None, OSError]:
    f = h5by.File(\"latest.h5\")
    for name in [\"nope\", \"run1/nope\", \"nope/temp\"]:
        try:
            values: Array[f64, 1] = f[name][...]
            print(values)
        except KeyError as missing:
            print(missing.message)
    try:
        units: str = f[\"count\"].attrs[\"units\"]
        print(units)
    except KeyError as absent:
        print(absent.message)
    try:
        row: Array[f64, 2] = f[\"run1/temp\"][5]
        print(row)
    except IndexError as outside:
        print(outside.message)
    except ValueError as wrong:
        print(wrong.message)
    except KeyError as gone:
        print(gone.message)
    try:
        backwards: Array[f64, 3] = f[\"run1/temp\"][::-1]
        print(backwards)
    except IndexError as past:
        print(past.message)
    except ValueError as negative:
        print(negative.message)
    except KeyError as lost:
        print(lost.message)
    try:
        h5by.File(\"package/main.byn\")
    except OSError as error:
        print(error.strerror)
";
    let (output, _) = run("h5by_errors", program).unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "\"Unable to synchronously open object (object 'nope' doesn't exist)\"\n\
         \"Unable to synchronously open object (object 'nope' doesn't exist)\"\n\
         'Unable to synchronously open object (component not found)'\n\
         \"Unable to synchronously open attribute (can't locate attribute: 'units')\"\n\
         Index (5) out of range for (0-1)\n\
         Step must be >= 1 (got -1)\n\
         the file is not an HDF5 file\n"
    );
}

/// A path opens as h5py opens it: through soft links to soft links (roadmap 1.9.222), and with
/// an empty or a `.` part left out, while the empty path names nothing (roadmap 1.9.223). The
/// output is h5py's for the same lookups.
#[test]
fn h5by_paths_are_followed_as_h5py_follows_them() {
    let program = "\
import h5by


def main() -> Raises[None, OSError | KeyError]:
    f = h5by.File(\"chains.h5\")
    for name in [\"chain1\", \"g//x\", \"g/./x\", \"/g/x\"]:
        dataset: h5by.Dataset = f[name]
        values: Array[f64, 1] = dataset[...]
        print(name, dataset.name, values)
    deep: Array[i64, 1] = f[\"deep\"][...]
    print(deep)
    g: h5by.Group = f[\"g/\"]
    print(g.name, g.keys())
    print(\"g//x\" in f, \"\" in f, \"c1\" in f)
    try:
        nothing: h5by.Group = f[\"\"]
        print(nothing.name)
    except KeyError as empty:
        print(empty.message)
";
    let (output, _) = run("h5by_paths", program).unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "chain1 /chain1 [1.5 2.5]\n\
         g//x /g/x [1.5 2.5]\n\
         g/./x /g/x [1.5 2.5]\n\
         /g/x /g/x [1.5 2.5]\n\
         [7 8 9]\n\
         /g ['h', 'x']\n\
         True False True\n\
         'Unable to synchronously open object (name parameter cannot be an empty string)'\n"
    );
}

/// An unsigned 64-bit attribute reads as an `int` while it fits, and one past an `int`'s largest
/// raises `KeyError` rather than reading as 0 (roadmap 1.9.89, Neon's 1.9.604).
#[test]
fn h5by_unsigned_attributes_too_large_for_an_int_raise() {
    let program = "\
import h5by


def main() -> Raises[None, OSError | KeyError]:
    f = h5by.File(\"unsigned.h5\")
    for name in [\"small\", \"big\"]:
        try:
            value: int = f.attrs[name]
            print(value)
        except KeyError as large:
            print(large.message)
    whole: float = f.attrs[\"big\"]
    print(whole)
";
    let (output, _) = run("h5by_unsigned", program).unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "7\n\
         'the attribute big holds 9223372036854775931, more than an int holds'\n\
         9.223372036854776e+18\n"
    );
}

/// An attribute too large for an object header raises h5py's error and leaves the file as it
/// was, so the next attribute is set and the file reads back, where before its size was cut
/// to 65,535 and the file no longer read (roadmap 1.9.1160, Neon's issue #1587).
#[test]
fn h5by_an_attribute_too_large_for_its_header_is_refused() {
    let program = "\
import h5by


def main() -> Raises[None, OSError | ValueError | KeyError]:
    f = h5by.File(\"big.h5\", \"w\")
    try:
        f.attrs[\"big\"] = Array.zeros(8192)
    except ValueError as large:
        print(large.message)
    f.attrs[\"edge\"] = Array.zeros(8183)
    f.attrs[\"after\"] = 42
    f.close()
    back = h5by.File(\"big.h5\")
    edge: Array[f64, 1] = back.attrs[\"edge\"]
    after: int = back.attrs[\"after\"]
    print(back.attrs.keys(), len(edge), after)
";
    let (output, _) = run("h5by_big_attribute", program).unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "Unable to synchronously create attribute (object header message is too large)\n\
         ['after', 'edge'] 8183 42\n"
    );
}

/// The 64-bit FNV-1a digest of `bytes`, as `writes.txt` records each file h5py wrote.
fn digest(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// A program writes files through the `File` with h5py's calls and gets, byte for byte, the
/// files h5py wrote for the same calls: the scenarios `attr` and `anum` of `writes.txt`, whose
/// values count up from 0. It reads a file as it writes it; a change h5py refuses raises h5py's
/// `ValueError`, and one after `close()` a `ValueError` with Baryon's message.
#[test]
fn h5by_files_are_written_as_h5py_writes_them() {
    let program = "\
import h5by


def main() -> Raises[None, OSError | ValueError | KeyError]:
    x = Array.zeros(6)
    for i in range(6):
        x[i] = float(i)
    y = Array.fill((3,), i32(0))
    for i in range(3):
        y[i] = i32(i)
    f = h5by.File(\"attr.h5\", \"w\")
    f.create_dataset(\"x\", data=x)
    f[\"x\"].attrs[\"units\"] = \"K\"
    f.create_group(\"g\")
    f[\"g\"].create_dataset(\"y\", data=y)
    print(f.keys(), f[\"g\"].keys(), \"g/y\" in f, \"units\" in f[\"x\"].attrs)
    units: str = f[\"x\"].attrs[\"units\"]
    back: Array[i32, 1] = f[\"g/y\"][...]
    print(units, back)
    try:
        f.create_group(\"g\")
    except ValueError as taken:
        print(taken.message)
    f.close()
    try:
        f.create_group(\"late\")
    except ValueError as closed:
        print(closed.message)
    with h5by.File(\"anum.h5\", \"w\") as other:
        other.create_dataset(\"x\", data=x)
        other[\"x\"].attrs[\"n\"] = 3
        other[\"x\"].attrs[\"f\"] = 1.5
        values = Array.zeros(4)
        for i in range(4):
            values[i] = float(i)
        other[\"x\"].attrs[\"arr\"] = values
        n: int = other[\"x\"].attrs[\"n\"]
        print(n, other[\"x\"].attrs.keys())
";
    let (output, directory) = run("h5by_write", program).unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "['g', 'x'] ['y'] True True\n\
         K [0 1 2]\n\
         Unable to synchronously create group (name already exists)\n\
         Unable to synchronously create group (no write intent on file)\n\
         3 ['arr', 'f', 'n']\n"
    );
    for (file, size, expected) in [
        ("attr.h5", 8252, 0x9c51_4023_fa0c_1ecc),
        ("anum.h5", 2096, 0xedc4_e1f3_49c7_67c6),
    ] {
        let bytes = fs::read(directory.join(file)).unwrap();
        assert_eq!((bytes.len(), digest(&bytes)), (size, expected), "{file}");
    }
}

/// A program writes gzip datasets, with the shuffle filter and the fletcher32 checksum, in
/// chunks that pass the dataset's edge, in a group and at a given level, and reads them back
/// from the file opened again to read: the chunks were cut, padded, shuffled and deflated as
/// HDF5's reader expects. h5py 3.16 reads the same files, with the filters and chunks asked
/// for; their compressed bytes are Baryon's zlib's, so they are not compared with h5py's. A
/// dataset of no values takes h5py's guessed chunk, longer than its axis, as h5py's does
/// (roadmap 1.9.113, Neon's 1.9.959).
#[test]
fn h5by_gzip_datasets_read_back() {
    let program = "\
import h5by


def main() -> Raises[None, OSError | ValueError | KeyError | IndexError]:
    x = Array.zeros((7, 5))
    for i in range(7):
        for j in range(5):
            x[i, j] = float(i * 5 + j) + 0.5
    y = Array.fill((1000,), i32(0))
    for i in range(1000):
        y[i] = i32(i % 17 - 8)
    with h5by.File(\"gz.h5\", \"w\") as f:
        f.create_dataset(\"x\", data=x, chunks=(3, 2), compression=\"gzip\", shuffle=True)
        f.create_dataset(\"guessed\", data=x, compression=\"gzip\", fletcher32=True)
        f.create_group(\"g\")
        f[\"g\"].create_dataset(\"y\", data=y, compression=\"gzip\", compression_opts=9)
        f.create_dataset(\"empty\", data=Array.zeros(0), compression=\"gzip\")
        f.create_dataset(\"flat\", data=Array.fill((2, 0), i32(0)), compression=\"gzip\")
        live: Array[f64, 2] = f[\"x\"][...]
        print(live[6, 4])
    with h5by.File(\"gz.h5\") as back:
        a: Array[f64, 2] = back[\"x\"][...]
        b: Array[f64, 2] = back[\"guessed\"][...]
        c: Array[i32, 1] = back[\"g/y\"][...]
        print(a[0, 0], a[6, 4], a[3, 2], b[6, 4], c[0], c[999], c.sum())
        e: Array[f64, 1] = back[\"empty\"][...]
        print(e.size, back[\"flat\"].shape)
";
    let (output, _) = run("h5by_gzip", program).unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "34.5\n0.5 34.5 17.5 34.5 -8 5 -21\n0 [2, 0]\n"
    );
}

/// Every link h5py follows reaches its object, a link it cannot follow is a key that `in`
/// finds and a lookup refuses with h5py's message, and a link back to the root is a key
/// (roadmap 1.9.132, 1.9.133).
#[test]
fn h5by_links_are_followed_as_h5py_follows_them() {
    let program = "\
import h5by


def main() -> Raises[None, OSError | KeyError | IndexError | ValueError]:
    f = h5by.File(\"links.h5\")
    print(f.keys(), f[\"g\"].keys(), f[\"s\"].keys())
    for name in [\"a\", \"g/a2\", \"s/a2\"]:
        values: Array[i64, 1] = f[name][...]
        print(name, values)
    print(\"nowhere\" in f, \"outside\" in f, \"g/back\" in f)
    for name in [\"nowhere\", \"outside\", \"g/sa\"]:
        try:
            missing: Array[i64, 1] = f[name][...]
            print(missing)
        except KeyError as error:
            print(name, error.message)
";
    let (output, _) = run("h5by_links", program).unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "['a', 'g', 'nowhere', 'outside', 's'] ['a2', 'back', 'sa'] ['a2', 'back', 'sa']\n\
         a [1 2]\n\
         g/a2 [1 2]\n\
         s/a2 [1 2]\n\
         True True True\n\
         nowhere 'Unable to synchronously open object (component not found)'\n\
         outside \"Unable to synchronously open object (can't open file)\"\n\
         g/sa 'Unable to synchronously open object (component not found)'\n"
    );
}

/// A path is looked up through the soft links on the way as HDF5 looks it up: a soft link to a
/// group reaches the soft links inside it whatever their names (roadmap 1.9.253), a path may
/// pass through one soft link many times, and a lookup follows at most 16 soft links (roadmap
/// 1.9.255). The output is h5py's for the same lookups, except that h5py raises a
/// `RuntimeError` for too many links.
#[test]
fn h5by_soft_links_are_followed_when_a_path_is_looked_up() {
    let program = "\
import h5by


def main() -> Raises[None, OSError | KeyError]:
    f = h5by.File(\"soft.h5\")
    a: h5by.Group = f[\"a\"]
    z: h5by.Group = f[\"z\"]
    print(a.keys(), z.keys())
    print(\"a/s\" in f, \"z/s\" in f, \"a/dang\" in f, \"a/nope\" in f, \"c17_0\" in f)
    s: Array[i64, 1] = f[\"a/s\"][...]
    t: h5by.Dataset = a[\"t\"]
    x: Array[f64, 1] = t[...]
    units: str = a.attrs[\"units\"]
    scale: int = t.attrs[\"scale\"]
    print(s, t.name, x, units, scale, t.attrs.keys())
    twice: Array[f64, 1] = f[\"g/in/out/in/out/x\"][...]
    up: Array[i64, 1] = f[\"g/k/up/g/k/up/h/d\"][...]
    most: Array[f64, 1] = f[\"c16_0\"][...]
    print(twice, up, most)
    for name in [\"c17_0\", \"a/dang\", \"a/nope\"]:
        try:
            nothing: Array[f64, 1] = f[name][...]
            print(nothing)
        except KeyError as error:
            print(name, error.message)
";
    let (output, _) = run("h5by_soft", program).unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "['dang', 'in', 'k', 's', 't', 'x'] ['dang', 'in', 'k', 's', 't', 'x']\n\
         True True True False True\n\
         [1 2 3 4] /a/t [1.5 2.5] m 2 ['scale']\n\
         [1.5 2.5] [1 2 3 4] [1.5 2.5]\n\
         c17_0 'Special link traversal failed (too many links)'\n\
         a/dang 'Unable to synchronously open object (component not found)'\n\
         a/nope \"Unable to synchronously open object (object 'nope' doesn't exist)\"\n"
    );
}

/// Datasets of more than 1,024 chunks written with `libver="latest"`, whose chunk index is a
/// paged fixed array, read as h5py reads them, deflated chunks and a page never written
/// included (roadmap 1.9.256).
#[test]
fn h5by_reads_a_paged_fixed_array_of_chunks() {
    let program = "\
import h5by


def main() -> Raises[None, OSError | KeyError]:
    f = h5by.File(\"paged.h5\")
    full: Array[u16, 1] = f[\"full\"][...]
    gaps: Array[i16, 1] = f[\"gaps\"][...]
    packed: Array[i32, 1] = f[\"packed\"][...]
    print(full[1099], gaps[1], gaps[1500], gaps[2099], packed[2199], packed.sum())
";
    let (output, _) = run("h5by_paged", program).unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "1099 6 -1 9 1 6595\n"
    );
}
