//! Names and texts holding a tab, a comma or a `%` in HDF5 and `NetCDF` classic files, built and
//! run: the lines between the standard library and the runtime escape them
//! (`<std>/line_fields.byn`), so each stays one name or one text, is written to the file as it
//! is, and reads back the same (roadmap 1.9.1162, Neon's issue #1589). Before, a tab in an
//! attribute's name added a field, and `attrs["k\tstr\tx"] = 42` stored the text `x\tint\t42`.

use super::{baryon_build, package};
use std::fs;
use std::io;
use std::process::Command;

/// Builds `program` as the package `name`, runs it in its directory, and gives what it printed
/// and the bytes of the file `file` it wrote.
///
/// # Errors
///
/// Fails when the package cannot be written, the program cannot be run, or it wrote no `file`.
fn written(name: &str, program: &str, file: &str) -> io::Result<(String, Vec<u8>)> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{output:?}");
    let run = Command::new(&executable).current_dir(&directory).output()?;
    assert!(run.status.success(), "{run:?}");
    let printed = String::from_utf8_lossy(&run.stdout).into_owned();
    Ok((printed, fs::read(directory.join(file))?))
}

/// Whether `bytes` hold `text`'s bytes somewhere.
fn holds(bytes: &[u8], text: &str) -> bool {
    bytes
        .windows(text.len())
        .any(|window| window == text.as_bytes())
}

/// An HDF5 group, dataset and attributes named with tabs, commas and `%`, and a text holding
/// them, keep their names and values in the file and when read back.
#[test]
fn hdf5_names_with_tabs_stay_whole() {
    let program = "\
import h5by


def main() -> Raises[None, OSError | KeyError | IndexError | ValueError]:
    with h5by.File(\"out.h5\", \"w\") as f:
        f.create_group(\"g\\textra,1%\")
        f.attrs[\"k\\tstr\\tinjected\"] = 42
        f.attrs[\"s,t\"] = \"a\\tb,c%09\"
        f[\"g\\textra,1%\"].attrs[\"m\\tx\"] = Array.zeros(3)
        f.create_dataset(\"d\\t<i4\\t3\", data=Array([1.5, 2.5, 3.5]))
    with h5by.File(\"out.h5\") as back:
        k: int = back.attrs[\"k\\tstr\\tinjected\"]
        s: str = back.attrs[\"s,t\"]
        g: h5by.Group = back[\"g\\textra,1%\"]
        m: Array[f64, 1] = g.attrs[\"m\\tx\"]
        d: Array[f64, 1] = back[\"d\\t<i4\\t3\"][...]
        print(back.keys(), back.attrs.keys(), g.attrs.keys())
        print(k, s == \"a\\tb,c%09\", m, d)
";
    let (printed, bytes) = written("hdf5_tabbed_names", program, "out.h5").unwrap();
    assert_eq!(
        printed,
        "['d\\t<i4\\t3', 'g\\textra,1%'] ['k\\tstr\\tinjected', 's,t'] ['m\\tx']\n\
         42 True [0. 0. 0.] [1.5 2.5 3.5]\n"
    );
    for name in [
        "g\textra,1%",
        "k\tstr\tinjected",
        "m\tx",
        "d\t<i4\t3",
        "a\tb,c%09",
    ] {
        assert!(holds(&bytes, name), "{name:?}");
    }
}

/// A `NetCDF` classic file's dimension, variable and attributes named with tabs and commas, and a
/// text holding them, keep their names and values in the file and when read back.
#[test]
fn netcdf_names_with_tabs_stay_whole() {
    let program = "\
from netCDF4 import Dataset


def main() -> Raises[None, OSError | KeyError | AttributeError | IndexError | ValueError]:
    with Dataset(\"out.nc\", \"w\", format=\"NETCDF3_CLASSIC\") as ds:
        ds.setncattr(\"k\\tignored\", \"val\\t,x%\")
        ds.setncattr(\"m\\tstr\\tpwn\", 123)
        ds.createDimension(\"x\\t,y\", 2)
        v = ds.createVariable(\"v\\tx\", \"i4\", (\"x\\t,y\",))
        v[:] = Array([10, 20])
        v.setncattr(\"a\\tsuffix\", \"hello\")
    with Dataset(\"out.nc\", \"r\") as back:
        text: str = back.getncattr(\"k\\tignored\")
        number: int = back.getncattr(\"m\\tstr\\tpwn\")
        var = back.variables[\"v\\tx\"]
        values: Array[i32, 1] = var[:]
        print(back.ncattrs(), text == \"val\\t,x%\", number)
        print(var.dimensions, back.dimensions[\"x\\t,y\"].size, values, var.ncattrs())
";
    let (printed, bytes) = written("netcdf_tabbed_names", program, "out.nc").unwrap();
    assert_eq!(
        printed,
        "['k\\tignored', 'm\\tstr\\tpwn'] True 123\n\
         ['x\\t,y'] 2 [10 20] ['a\\tsuffix']\n"
    );
    for name in [
        "k\tignored",
        "val\t,x%",
        "m\tstr\tpwn",
        "x\t,y",
        "v\tx",
        "a\tsuffix",
    ] {
        assert!(holds(&bytes, name), "{name:?}");
    }
}
