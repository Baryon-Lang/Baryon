//! Checking HDF5 files (decision 0052), end to end: programs that use and misuse the `h5by`
//! module go through the parser, the syntax check, the resolver and the checker, and the
//! rendered diagnostics are compared in full.

use driver::Session;

/// Checks a package of one file, `main.byn`, and returns every diagnostic, rendered and joined
/// by blank lines. The program's first newline, which only lets a test start it on its own
/// line, is dropped.
fn check_one(text: &str) -> String {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", text.strip_prefix('\n').unwrap_or(text)) {
        return error.to_string();
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// A program that reads a file well has no diagnostics, whether it imports `File` or the
/// module, and a group or a dataset is passed to a function by its class.
#[test]
fn reading_checks() {
    let program = r#"
import h5by
from h5by import Dataset, File, Group

def mean(dataset: Dataset) -> Raises[float, OSError]:
    values: Array[f64, 1] = dataset[...]
    return values.mean()

def names(group: Group) -> list[str]:
    return group.keys()

def main() -> Raises[None, OSError | KeyError | IndexError | ValueError]:
    f = File("run.h5", "r")
    temp: Array[f32, 3] = f["run1"]["temp"][0:2, :, ::2]
    print(temp, mean(f["lat"]), f["run1"].keys(), "lat" in f, "x" not in f["run1"])
    run: h5by.Group = f["run1"]
    print(names(run), run["temp"].shape, "units" in run["temp"].attrs)
    units: str = f["run1/temp"].attrs["units"]
    scale: float = run.attrs["scale"]
    print(units, scale, f.attrs.keys())
    f.close()
    with h5by.File("other.h5") as other:
        print(other.keys())
"#;
    assert_eq!(check_one(program), "");
}

/// A lookup used as a group after it took the type `Dataset`, a group indexed by numbers, an
/// untyped attribute, an array type no dataset holds, a float index, a mode not offered, and a
/// member not built.
#[test]
fn what_cannot_be_read_is_explained() {
    let program = r#"
import h5by

def main() -> Raises[None, OSError | KeyError | IndexError | ValueError]:
    f = h5by.File("run.h5")
    run = f["run1"]
    temp: Array[f32, 3] = run["temp"][...]
    grid: Array[f64, 2] = f[0]
    units = f["temp"].attrs["units"]
    flags: Array[bool, 1] = f["flags"][...]
    half: Array[f64, 1] = f["lat"][0.5]
    out = h5by.File("out.h5", "a")
    h5by.get_config()
"#;
    assert_eq!(
        check_one(program),
        r#"error: `run` is an HDF5 dataset, which is not read by name
 --> main.byn:6:27
  |
6 |     temp: Array[f32, 3] = run["temp"][...]
  |                           ^^^^^^^^^^^ a dataset
  = note: if it is a group, give it the type, as `run: h5by.Group = ...` (decision 0052)

error: an HDF5 file is read by name
 --> main.byn:7:27
  |
7 |     grid: Array[f64, 2] = f[0]
  |                           ^^^^ not a name
  = note: for example `f["temp"]`, then a subscript of the dataset

error: the type of an HDF5 attribute comes from where it goes
 --> main.byn:8:13
  |
8 |     units = f["temp"].attrs["units"]
  |             ^^^^^^^^^^^^^^^^^^^^^^^^ type not known
  = note: give it a type, such as `units: str = dset.attrs["units"]`; an attribute is read as a `str`, an `int`, a `float` or an `Array[f64, 1]` (decision 0052)

error: an HDF5 dataset cannot be read into an `Array[bool, 1]`
 --> main.byn:9:29
  |
9 |     flags: Array[bool, 1] = f["flags"][...]
  |                             ^^^^^^^^^^^^^^^ not a type an HDF5 dataset holds
  = note: datasets of integers and floats are read so far, into an array such as `Array[f32, 3]` (decision 0052)

error: an HDF5 dataset is indexed by integers and slices, found `f64`
  --> main.byn:10:36
   |
10 |     half: Array[f64, 1] = f["lat"][0.5]
   |                                    ^^^ not an integer
   = note: for example `dset[...]`, `dset[0, :, ::2]` or `dset[0, ...]`; other indexes come later under decision 0052

error: an HDF5 file is opened to read or made new, so far
  --> main.byn:11:31
   |
11 |     out = h5by.File("out.h5", "a")
   |                               ^^^ not built yet
   = note: write the mode `"r"` or `"w"`; mode `"a"` is not offered (decision 0052)

error: the `h5by` module has no `get_config` yet
  --> main.byn:12:5
   |
12 |     h5by.get_config()
   |     ^^^^^^^^^^^^^^^^^ not built yet
   = note: decision 0052 builds `File`, for reading and writing HDF5 files"#
    );
}

/// A program that writes a file through the `File`, as card 74 settled, has no diagnostics:
/// groups, datasets with their storage keywords, and attributes of each kind.
#[test]
fn writing_checks() {
    let program = r#"
import h5by

def main() -> Raises[None, OSError | KeyError | ValueError]:
    x = Array.zeros(8)
    with h5by.File("out.h5", "w") as f:
        f.create_group("runs")
        f.create_dataset("runs/t", data=x)
        f["runs"].create_dataset("u", data=x, chunks=(4,), shuffle=True, fletcher32=True)
        f.create_dataset("v", data=x, chunks=True)
        f.create_dataset("w", data=x, compression="gzip", compression_opts=9, shuffle=True)
        f["runs"].create_dataset("z", data=x, compression=1)
        f.attrs["title"] = "run"
        f["runs/t"].attrs["units"] = "s"
        f["runs/t"].attrs["n"] = 8
        f["runs/t"].attrs["scale"] = 0.5
        f["runs"].attrs["edges"] = x
"#;
    assert_eq!(check_one(program), "");
}

/// A write through a kept group or dataset, a compression other than gzip, a level with no
/// gzip or past 9, chunk lengths
/// that are not literals, an attribute of a type HDF5 files do not hold here, and a write
/// through a `File` no variable holds.
#[test]
fn what_cannot_be_written_is_explained() {
    let program = r#"
import h5by

def main() -> Raises[None, OSError | KeyError | ValueError]:
    x = Array.zeros(8)
    n = 4
    f = h5by.File("out.h5", "w")
    runs: h5by.Group = f["runs"]
    runs.create_dataset("t", data=x)
    runs.attrs["n"] = 1
    f.create_dataset("u", data=x, compression="lzf")
    f.create_dataset("o", data=x, compression_opts=4)
    f.create_dataset("p", data=x, compression="gzip", compression_opts=12)
    f.create_dataset("v", data=x, chunks=(n,))
    f.attrs["flags"] = [1, 2]
    h5by.File("other.h5", "w").create_group("g")
"#;
    assert_eq!(
        check_one(program),
        r#"error: `runs` is an HDF5 group read from the file, which is not written through
 --> main.byn:8:5
  |
8 |     runs.create_dataset("t", data=x)
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ a copy of what was read
  = note: write through the file, as `f["runs"].create_dataset(...)` (decision 0052)

error: `runs` is an HDF5 group read from the file, which is not written through
 --> main.byn:9:5
  |
9 |     runs.attrs["n"] = 1
  |     ^^^^^^^^^^^^^^^ a copy of what was read
  = note: write through the file, as `f["runs/t"].attrs["units"] = "K"` (decision 0052)

error: an HDF5 dataset is compressed with `"gzip"` or a gzip level, so far
  --> main.byn:10:47
   |
10 |     f.create_dataset("u", data=x, compression="lzf")
   |                                               ^^^^^ not gzip
   = note: for example `compression="gzip"`; LZF and szip are not offered

error: `compression_opts=` gives the level of `compression="gzip"`
  --> main.byn:11:52
   |
11 |     f.create_dataset("o", data=x, compression_opts=4)
   |                                                    ^ no gzip to give it to
   = note: write `compression="gzip", compression_opts=6`

error: a gzip level is an integer literal from 0 to 9
  --> main.byn:12:72
   |
12 |     f.create_dataset("p", data=x, compression="gzip", compression_opts=12)
   |                                                                        ^^ not a level
   = note: for example `compression_opts=6`; 9 compresses most and slowest

error: `chunks=` is written as `True` or as lengths
  --> main.byn:13:42
   |
13 |     f.create_dataset("v", data=x, chunks=(n,))
   |                                          ^^^^ not lengths written out
   = note: for example `chunks=(100, 10)` or `chunks=True` for h5py's guess

error: an HDF5 attribute is written from a `str`, an `int`, a `float` or an array of numbers, found `list[i64]`
  --> main.byn:14:24
   |
14 |     f.attrs["flags"] = [1, 2]
   |                        ^^^^^^ not an attribute's type

error: an HDF5 file is written through the `File` a variable holds, one name deep
  --> main.byn:15:5
   |
15 |     h5by.File("other.h5", "w").create_group("g")
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not written through a file
   = note: for example `f["runs"].create_group(...)` (decision 0052)"#
    );
}

/// The value an attribute or a FITS card is set to is checked once, so a value moved into a
/// call there is moved once, not read again after its move (roadmap 1.9.1166, Neon's issue
/// #1594).
#[test]
fn a_value_moved_into_a_store_is_moved_once() {
    let program = r#"
import fits
import h5by


def take_str(s: Owned[str]) -> str:
    return s + "-ok"


def take_arr(a: Owned[Array[f64, 1]]) -> Array[f64, 1]:
    return a


def attributes(
    f: InOut[h5by.File], s: Owned[str], t: Owned[str], a: Owned[Array[f64, 1]]
) -> Raises[None, OSError | ValueError | KeyError]:
    f.attrs["k"] = take_str(s)
    f["g"].attrs["k"] = take_str(t)
    f.attrs["ka"] = take_arr(a)


def card(h: InOut[fits.Header], s: Owned[str], t: Owned[str]):
    h["KEY"] = take_str(s)
    h["NOTE"] = (take_str(t), "a comment")


def main():
    print("ok")
"#;
    assert_eq!(check_one(program), "");
}

/// The value `Header.get` and `setncattr` are given is checked once too, with the arguments
/// before it, as the call computes them, so a value moved there is moved once; a name that the
/// same call moves is the error of any call that uses and moves one value (roadmap 1.9.1169,
/// Neon's issue #1598).
#[test]
fn a_value_moved_into_get_or_setncattr_is_moved_once() {
    let program = r#"
import fits
import netCDF4


def take(s: Owned[str]) -> str:
    return s


def card(h: fits.Header) -> Raises[str, KeyError]:
    s = "default"
    return h.get("KEY", take(s))


def attributes(ds: InOut[netCDF4.Dataset], v: InOut[netCDF4.Variable]) -> Raises[None, OSError]:
    s = "title"
    ds.setncattr("title", take(s))
    t = "K"
    v.setncattr("units", value=take(t))


def both(ds: InOut[netCDF4.Dataset]) -> Raises[None, OSError]:
    s = "title"
    ds.setncattr(s, take(s))


def main():
    print("ok")
"#;
    assert_eq!(
        check_one(program),
        "\
error: `s` is moved by a call in this statement and is also used in it
  --> main.byn:23:18
   |
23 |     ds.setncattr(s, take(s))
   |                  ^ `s` is used here
  ::: main.byn:23:21
   |
23 |     ds.setncattr(s, take(s))
   |                     ------- this call moves `s`
   = note: the rest of the statement may see `s` before or after the call; compute one of them in \
a statement of its own: `value = take(s)`"
    );
}
