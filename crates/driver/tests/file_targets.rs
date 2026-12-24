//! Assigning to what is looked up in a file, end to end (roadmap 1.9.2226, issue #3118): a
//! lookup gives a new value, not a place in memory, so each such statement is an error that
//! shows how to write the file. Programs go through the parser, the syntax check, the resolver
//! and the checker, and the rendered diagnostics are compared in full.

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

/// The statements that do write a file have no diagnostics.
#[test]
fn writing_a_file_checks() {
    let program = r#"
import fits
import h5by
from netCDF4 import Dataset

def main() -> Raises[None, OSError | KeyError | AttributeError | ValueError | IndexError]:
    values = Array([1.0, 2.0])
    ds = Dataset("run.nc", "a")
    ds.variables["temp"][:] = values
    temp = ds.variables["temp"]
    temp[:] = values * 2.0
    f = h5by.File("run.h5", "w")
    f.create_dataset("temp", data=values)
    f["temp"].attrs["units"] = "K"
    f.attrs["steps"] = 3
    header = fits.Header()
    header["EXPTIME"] = 30.0
    header.comments["EXPTIME"] = "seconds"
"#;
    assert_eq!(check_one(program), "");
}

/// A variable and a dimension of a `NetCDF` file, by a plain `=`, by unpacking and by a loop,
/// and a variable's values by `+=`.
#[test]
fn a_netcdf_lookup_is_not_assigned() {
    let program = r#"
from netCDF4 import Dataset

def main() -> Raises[None, OSError | KeyError | AttributeError | ValueError | IndexError]:
    ds = Dataset("run.nc", "a")
    v = ds.variables["temp"]
    d = ds.dimensions["time"]
    ds.variables["temp"] = v
    ds.dimensions["time"] = d
    ds.variables["temp"], count = v, 1
    v[:] += 1.0
    for v[0:2] in [Array([1.0, 2.0])]:
        print(count)
"#;
    assert_eq!(
        check_one(program),
        r#"error: a variable of a NetCDF file cannot be assigned
 --> main.byn:7:5
  |
7 |     ds.variables["temp"] = v
  |     ^^^^^^^^^^^^^^^^^^^^ looks a variable up in the file
  = note: write its values with `ds.variables["temp"][:] = values`; make a new variable with `createVariable`, as `ds.createVariable("temp", "f8", ("time",))`

error: a dimension of a NetCDF file cannot be assigned
 --> main.byn:8:5
  |
8 |     ds.dimensions["time"] = d
  |     ^^^^^^^^^^^^^^^^^^^^^ looks a dimension up in the file
  = note: make a new dimension with `createDimension`, as `ds.createDimension("time", 10)`

error: a variable of a NetCDF file cannot be assigned
 --> main.byn:9:5
  |
9 |     ds.variables["temp"], count = v, 1
  |     ^^^^^^^^^^^^^^^^^^^^ looks a variable up in the file
  = note: write its values with `ds.variables["temp"][:] = values`; make a new variable with `createVariable`, as `ds.createVariable("temp", "f8", ("time",))`

error: the values of a NetCDF variable are written by a plain `=` of their own
  --> main.byn:10:5
   |
10 |     v[:] += 1.0
   |     ^^^^ reads the values into a new array
   = note: read them, change the array and write it back: `values: Array[f64, 1] = v[:]`, then `v[:] = values`

error: the values of a NetCDF variable are written by a plain `=` of their own
  --> main.byn:11:9
   |
11 |     for v[0:2] in [Array([1.0, 2.0])]:
   |         ^^^^^^ reads the values into a new array
   = note: read them, change the array and write it back: `values: Array[f64, 1] = v[0:2]`, then `v[0:2] = values`"#
    );
}

/// A group and a dataset of an HDF5 file, by a plain `=` and by a swap, a dataset's values and
/// an attribute by `+=`.
#[test]
fn an_hdf5_lookup_is_not_assigned() {
    let program = r#"
import h5by

def main() -> Raises[None, OSError | KeyError | ValueError | IndexError]:
    f = h5by.File("run.h5", "w")
    g: h5by.Group = f["run1"]
    d: h5by.Dataset = g["temp"]
    f["run2"] = g
    f["run2/temp"] = d
    f["new"] = Array([1.0, 2.0])
    f["a"], f["b"] = f["b"], f["a"]
    d[...] = Array([1.0, 2.0])
    f["run1/temp"][...] += 1.0
    f.attrs["steps"] += 1
"#;
    assert_eq!(
        check_one(program),
        r#"error: an object of an HDF5 file cannot be assigned
 --> main.byn:7:5
  |
7 |     f["run2"] = g
  |     ^^^^^^^^^ looks an object up in the file
  = note: make a new dataset with `create_dataset`, as `f.create_dataset("run1/temp", data=values)`

error: an object of an HDF5 file cannot be assigned
 --> main.byn:8:5
  |
8 |     f["run2/temp"] = d
  |     ^^^^^^^^^^^^^^ looks an object up in the file
  = note: make a new dataset with `create_dataset`, as `f.create_dataset("run1/temp", data=values)`

error: an object of an HDF5 file cannot be assigned
 --> main.byn:9:5
  |
9 |     f["new"] = Array([1.0, 2.0])
  |     ^^^^^^^^ looks an object up in the file
  = note: make a new dataset with `create_dataset`, as `f.create_dataset("run1/temp", data=values)`

error: an object of an HDF5 file cannot be assigned
  --> main.byn:10:5
   |
10 |     f["a"], f["b"] = f["b"], f["a"]
   |     ^^^^^^ looks an object up in the file
   = note: make a new dataset with `create_dataset`, as `f.create_dataset("run1/temp", data=values)`

error: an object of an HDF5 file cannot be assigned
  --> main.byn:10:13
   |
10 |     f["a"], f["b"] = f["b"], f["a"]
   |             ^^^^^^ looks an object up in the file
   = note: make a new dataset with `create_dataset`, as `f.create_dataset("run1/temp", data=values)`

error: the values of an HDF5 dataset cannot be changed once it is made, so far
  --> main.byn:11:5
   |
11 |     d[...] = Array([1.0, 2.0])
   |     ^^^^^^ reads the values into a new array
   = note: change an array read from `d`, and write it as a new dataset with `create_dataset`, as `f.create_dataset("new", data=values)`

error: the values of an HDF5 dataset cannot be changed once it is made, so far
  --> main.byn:12:5
   |
12 |     f["run1/temp"][...] += 1.0
   |     ^^^^^^^^^^^^^^^^^^^ reads the values into a new array
   = note: change an array read from `f["run1/temp"]`, and write it as a new dataset with `create_dataset`, as `f.create_dataset("new", data=values)`

error: an HDF5 attribute is set by a plain `=` of its own
  --> main.byn:13:5
   |
13 |     f.attrs["steps"] += 1
   |     ^^^^^^^^^^^^^^^^ set some other way here
   = note: write it in a statement of its own: `f.attrs["steps"] = value`"#
    );
}

/// A FITS header's value and comment by unpacking and `+=`, and an array of an `.npz` archive.
#[test]
fn a_header_and_an_archive_are_not_assigned_other_ways() {
    let program = r#"
import fits

def main() -> Raises[None, OSError | KeyError | ValueError]:
    header = fits.Header()
    header["EXPTIME"] = 30.0
    header["EXPTIME"], count = 40.0, 1
    header.comments["EXPTIME"] += " (s)"
    Array.load("run.npz")["temp"] = Array([1.0, 2.0])
    Array.load("run.npz")["temp"], count = Array([1.0, 2.0]), 2
    print(count)
"#;
    assert_eq!(
        check_one(program),
        r#"error: an entry of a FITS header is set by a plain `=` of its own
 --> main.byn:6:5
  |
6 |     header["EXPTIME"], count = 40.0, 1
  |     ^^^^^^^^^^^^^^^^^ set some other way here
  = note: write it in a statement of its own: `header["EXPTIME"] = value`

error: an entry of a FITS header is set by a plain `=` of its own
 --> main.byn:7:5
  |
7 |     header.comments["EXPTIME"] += " (s)"
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^ set some other way here
  = note: write it in a statement of its own: `header.comments["EXPTIME"] = value`

error: an array of an archive cannot be assigned
 --> main.byn:8:5
  |
8 |     Array.load("run.npz")["temp"] = Array([1.0, 2.0])
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ reads the array from the file
  = note: write an archive with `Array.savez`, as `Array.savez("run.npz", temp=values)`

error: an array of an archive cannot be assigned
 --> main.byn:9:5
  |
9 |     Array.load("run.npz")["temp"], count = Array([1.0, 2.0]), 2
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ reads the array from the file
  = note: write an archive with `Array.savez`, as `Array.savez("run.npz", temp=values)`"#
    );
}
