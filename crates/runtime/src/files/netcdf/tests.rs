//! Tests of `NetCDF` files, classic and NetCDF-4: the files read are the ones `netCDF4` 1.7.2
//! wrote for the driver's build tests (`crates/driver/tests/fixtures/netcdf`), and the corrupt
//! ones are those files cut short or changed by these tests, under the system's temporary
//! directory.

mod dimensions;

use super::reading::place;
use super::*;
use crate::files::{ErrorKind, OsFailure};
use std::fs;

/// The classic (CDF-1) file `netCDF4` wrote.
const CLASSIC: &[u8] = include_bytes!("../../../../driver/tests/fixtures/netcdf/classic.nc");

/// The same file in the 64-bit offset format (CDF-2).
const OFFSET: &[u8] = include_bytes!("../../../../driver/tests/fixtures/netcdf/offset.nc");

/// The same file as NetCDF-4, stored as HDF5.
const NETCDF4: &[u8] = include_bytes!("../../../../driver/tests/fixtures/netcdf/netcdf4.nc");

/// The NetCDF-4 file again, its `temp` compressed with deflate.
const DEFLATED: &[u8] = include_bytes!("../../../../driver/tests/fixtures/netcdf/deflated.nc");

/// Writes `bytes` to a file named after one test and this process, and gives its path.
fn file(test: &str, bytes: &[u8]) -> String {
    let path = std::env::temp_dir().join(format!("baryon-netcdf-{}-{test}.nc", std::process::id()));
    fs::write(&path, bytes).unwrap();
    path.to_str().unwrap().to_owned()
}

/// Reads `name` of the file at `path` as `count` elements of `pixel`.
fn read(path: &str, name: &str, pixel: Pixel, count: usize) -> Result<Vec<u8>, OsFailure> {
    let header = read_header(path)?;
    let variable = header
        .variables
        .iter()
        .find(|variable| variable.name == name)
        .unwrap();
    let mut memory = vec![0_u8; count * pixel.size()];
    let selection = header.everything(variable);
    read_variable(
        path,
        &header,
        (variable, &selection),
        pixel,
        &mut memory,
        &mut refuse,
    )?;
    Ok(memory)
}

/// Inflates nothing: these tests read no deflated chunk except to see it refused, since the
/// runtime leaves inflating to the standard library's `zlib`.
fn refuse(_: &[u8]) -> Result<Vec<u8>, String> {
    Err("no inflated chunks were given".to_owned())
}

/// `memory` as `f32`s.
fn floats(memory: &[u8]) -> Vec<f32> {
    memory
        .chunks_exact(4)
        .map(|bytes| f32::from_ne_bytes(bytes.try_into().unwrap()))
        .collect()
}

#[test]
fn both_classic_formats_describe_the_same_header() {
    let expected = [
        "D\ttime\t2\t1",
        "D\tlat\t2\t0",
        "D\tlon\t3\t0",
        "A\t\tstr\t1\ttitle\ttest grid",
        "A\t\tint\t1\tversion\t3",
        "A\t\tfloat\t2\tweights\t0.5,1.25",
        "V\ttemp\tf4\ttime,lat,lon",
        "A\ttemp\tstr\t1\tunits\tK",
        "V\tpacked\ti2\ttime,lat,lon",
        "A\tpacked\tfloat\t1\tscale_factor\t0.10000000149011612",
        "A\tpacked\tfloat\t1\tadd_offset\t250.0",
        "V\tcount\ti4\ttime",
        "V\tlat\tf8\tlat",
        "A\tlat\tstr\t1\tunits\tdegrees_north",
        "V\tflags\ti1\tlon",
    ];
    for (test, bytes) in [("describe-classic", CLASSIC), ("describe-offset", OFFSET)] {
        let header = read_header(&file(test, bytes)).unwrap();
        assert_eq!(describe(&header), expected);
    }
}

#[test]
fn record_variables_are_read_record_by_record() {
    for (test, bytes) in [("records-classic", CLASSIC), ("records-offset", OFFSET)] {
        let path = file(test, bytes);
        let temp = floats(&read(&path, "temp", Pixel::F32, 12).unwrap());
        let expected: Vec<f32> = (0..12_u8).map(|value| f32::from(value) + 270.5).collect();
        assert_eq!(temp, expected);
        let count = read(&path, "count", Pixel::I64, 2).unwrap();
        assert_eq!(count[..8], 7_i64.to_ne_bytes());
        assert_eq!(count[8..], (-8_i64).to_ne_bytes());
    }
}

#[test]
fn fixed_variables_are_read_whole() {
    let path = file("fixed", CLASSIC);
    let lat = read(&path, "lat", Pixel::F64, 2).unwrap();
    assert_eq!(lat[..8], 10.0_f64.to_ne_bytes());
    assert_eq!(lat[8..], 20.0_f64.to_ne_bytes());
    let flags = read(&path, "flags", Pixel::I8, 3).unwrap();
    assert_eq!(flags, [0xFF, 0, 1]);
}

#[test]
fn scaled_values_are_netcdf4s_float32_values() {
    // The bits of the values `netCDF4` 1.7.2 gives for `packed[:]`, a `float32` array, as
    // `.ravel().view("u4")` gives them.
    let bits: [u32; 12] = [
        0x4379_B333,
        0x437A_6666,
        0x437B_199A,
        0x437B_CCCD,
        0x437C_8000,
        0x437D_3333,
        0x437D_E666,
        0x437E_999A,
        0x437F_4CCD,
        0x4380_0000,
        0x4380_599A,
        0x4380_B333,
    ];
    let expected = bits.map(f32::from_bits);
    let path = file("scaled", CLASSIC);
    assert_eq!(
        floats(&read(&path, "packed", Pixel::F32, 12).unwrap()),
        expected
    );
    let wide = read(&path, "packed", Pixel::F64, 12).unwrap();
    let wide: Vec<f64> = wide
        .chunks_exact(8)
        .map(|bytes| f64::from_ne_bytes(bytes.try_into().unwrap()))
        .collect();
    assert_eq!(wide, expected.map(f64::from));
}

#[test]
fn a_type_that_cannot_hold_the_values_is_refused() {
    let path = file("refused", CLASSIC);
    let narrow = read(&path, "count", Pixel::I16, 2).unwrap_err();
    assert_eq!(narrow.kind, ErrorKind::InvalidData);
    assert_eq!(
        narrow.strerror,
        "the NetCDF variable count holds i4, which does not read as `i16`; read it as a float \
         array"
    );
    let scaled = read(&path, "packed", Pixel::I32, 12).unwrap_err();
    assert_eq!(
        scaled.strerror,
        "the NetCDF variable packed holds i2 scaled by scale_factor or add_offset, which does not \
         read as `i32`; read it as a float array"
    );
}

#[test]
fn files_that_are_not_classic_netcdf_are_refused() {
    let mut streaming = CLASSIC.to_vec();
    streaming[4..8].copy_from_slice(&[0xFF; 4]);
    // Neon's 28-byte file, whose first dimension's name is a billion bytes long: the reader
    // asked for a gigabyte before it found the file's end (roadmap 1.9.1075, issue #1478).
    let mut named = b"CDF\x01\0\0\0\0\0\0\0\x0a\0\0\0\x01".to_vec();
    named.extend(1_000_000_000_u32.to_be_bytes());
    named.extend(b"badname\0");
    let cases: [(&str, &[u8], &str); 6] = [
        (
            "text",
            &b"hello"[..],
            "the file is not a NetCDF file: it does not start with CDF",
        ),
        (
            "cdf5",
            &b"CDF\x05\0\0\0\0"[..],
            "the file is a 64-bit data NetCDF file (CDF-5), which is not read yet",
        ),
        (
            "hdf5",
            &NETCDF4[..100],
            "the HDF5 file is shorter than its superblock says",
        ),
        (
            "short",
            &CLASSIC[..100],
            "the file ends inside a NetCDF header",
        ),
        (
            "long-name",
            &named[..],
            "the file ends inside a NetCDF header",
        ),
        (
            "streaming",
            &streaming[..],
            "the NetCDF file is still being written (its number of records is not set), which is \
             not read yet",
        ),
    ];
    for (test, bytes, message) in cases {
        let failure = read_header(&file(test, bytes)).unwrap_err();
        assert_eq!(failure.kind, ErrorKind::InvalidData, "{test}");
        assert_eq!(failure.strerror, message, "{test}");
    }
}

#[test]
fn a_file_cut_inside_a_variable_is_refused() {
    let path = file("cut", &CLASSIC[..560]);
    let failure = read(&path, "temp", Pixel::F32, 12).unwrap_err();
    assert_eq!(
        failure.strerror,
        "the file ends inside the NetCDF variable temp"
    );
}

#[test]
fn a_dimension_the_file_does_not_have_is_refused() {
    let mut bytes = CLASSIC.to_vec();
    // The first dimension index of `temp`, at byte 176, names dimension 9 of 3.
    bytes[179] = 9;
    let failure = read_header(&file("dimension", &bytes)).unwrap_err();
    assert_eq!(
        failure.strerror,
        "the NetCDF variable temp names a dimension the file does not have"
    );
}

#[test]
fn python_floats_are_printed_as_python_prints_them() {
    assert_eq!(python_float(1.0), "1.0");
    assert_eq!(python_float(1e300), "1e+300");
    assert_eq!(python_float(1e16), "1e+16");
    assert_eq!(python_float(0.25), "0.25");
    assert_eq!(python_float(1.5e-7), "1.5e-07");
    assert_eq!(python_float(f64::NEG_INFINITY), "-inf");
    assert_eq!(python_float(f64::NAN), "nan");
}

/// Reads the values `items` pick of `name` of the file at `path` as `count` elements of `pixel`.
fn read_picked(path: &str, name: &str, items: &[Item], pixel: Pixel, count: usize) -> Vec<u8> {
    let header = read_header(path).unwrap();
    let variable = header
        .variables
        .iter()
        .find(|variable| variable.name == name)
        .unwrap();
    let names: Vec<&str> = variable
        .dimensions
        .iter()
        .map(|&dimension| header.dimensions[dimension].0.as_str())
        .collect();
    let lengths: Vec<u64> = variable
        .dimensions
        .iter()
        .map(|&dimension| header.length(dimension))
        .collect();
    let record = header.is_record(variable);
    let selection = select(name, items, (&names, &lengths), record, None).unwrap();
    assert_eq!(selection.count(), count);
    let mut memory = vec![0_u8; count * pixel.size()];
    read_variable(
        path,
        &header,
        (variable, &selection),
        pixel,
        &mut memory,
        &mut refuse,
    )
    .unwrap();
    memory
}

#[test]
fn slices_read_what_netcdf4_reads() {
    for (test, bytes) in [("slices", CLASSIC), ("slices4", NETCDF4)] {
        slices(&file(test, bytes));
    }
}

/// Reads slices of the classic file's variables from the file at `path`, as `netCDF4` reads
/// them.
fn slices(path: &str) {
    let every = Item::Slice {
        start: None,
        stop: None,
        stride: None,
    };
    let from = |start: i64| Item::Slice {
        start: Some(start),
        stop: None,
        stride: None,
    };
    let by = |stride: i64| Item::Slice {
        start: None,
        stop: None,
        stride: Some(stride),
    };
    let temp =
        |items: &[Item], count: usize| floats(&read_picked(path, "temp", items, Pixel::F32, count));
    // `temp[1, :, ::2]`, `temp[-1, 1]`, `temp[:, 0, 1]` and `temp[0, ::-1, 2]`, as `netCDF4`
    // 1.7.2 reads them.
    assert_eq!(
        temp(&[Item::Index(1), every, by(2)], 4),
        [276.5, 278.5, 279.5, 281.5]
    );
    assert_eq!(
        temp(&[Item::Index(-1), Item::Index(1)], 3),
        [279.5, 280.5, 281.5]
    );
    assert_eq!(
        temp(&[every, Item::Index(0), Item::Index(1)], 2),
        [271.5, 277.5]
    );
    assert_eq!(
        temp(&[Item::Index(0), by(-1), Item::Index(2)], 2),
        [275.5, 272.5]
    );
    // `packed[1, 1, 1:]`, unpacked in `float32` as `netCDF4` unpacks it.
    let packed = floats(&read_picked(
        path,
        "packed",
        &[Item::Index(1), Item::Index(1), from(1)],
        Pixel::F32,
        2,
    ));
    assert_eq!(packed, [0x4380_599A, 0x4380_B333].map(f32::from_bits));
    let lat = read_picked(path, "lat", &[from(1)], Pixel::F64, 1);
    assert_eq!(lat, 20.0_f64.to_ne_bytes());
}

#[test]
fn a_netcdf4_file_reads_as_its_classic_twin() {
    let classic = read_header(&file("twin", CLASSIC)).unwrap();
    let path = file("twin4", NETCDF4);
    let header = read_header(&path).unwrap();
    // The same dimensions, attributes and variables, the variables in name order.
    let mut lines = describe(&classic);
    lines.sort();
    let mut lines4 = describe(&header);
    lines4.sort();
    assert_eq!(lines4, lines);
    let names: Vec<&str> = header
        .variables
        .iter()
        .map(|variable| variable.name.as_str())
        .collect();
    assert_eq!(names, ["count", "flags", "lat", "packed", "temp"]);
    for (name, count) in [
        ("temp", 12),
        ("packed", 12),
        ("count", 2),
        ("lat", 2),
        ("flags", 3),
    ] {
        assert_eq!(
            read(&path, name, Pixel::F64, count).unwrap(),
            read(&file("twin", CLASSIC), name, Pixel::F64, count).unwrap(),
            "{name}"
        );
    }
    let counts = read(&path, "count", Pixel::I32, 2).unwrap();
    assert_eq!(counts, [7_i32, -8].map(i32::to_ne_bytes).concat());
}

#[test]
fn deflated_chunks_are_listed_for_the_library_to_inflate() {
    let path = file("deflated", DEFLATED);
    let header = read_header(&path).unwrap();
    let chunks = |name: &str| {
        let variable = header
            .variables
            .iter()
            .find(|variable| variable.name == name)
            .unwrap();
        deflated_chunks(&path, &header, (variable, &header.everything(variable))).unwrap()
    };
    // `temp` is stored a record at a time, each chunk a zlib stream; the rest are plain.
    let listed = chunks("temp");
    assert_eq!(listed.len(), 2);
    for chunk in &listed {
        assert_eq!(DEFLATED[usize::try_from(chunk.address).unwrap()], 0x78);
    }
    assert!(chunks("count").is_empty());
    // A classic file's variables are never compressed.
    let classic = file("undeflated", CLASSIC);
    let header = read_header(&classic).unwrap();
    let variable = &header.variables[0];
    let listed = deflated_chunks(&classic, &header, (variable, &header.everything(variable)));
    assert_eq!(listed.unwrap(), []);
    // Without the chunks inflated, the read stops at the first one.
    let failure = read(&path, "temp", Pixel::F64, 12).unwrap_err();
    assert_eq!(failure.kind, ErrorKind::InvalidData);
    assert_eq!(
        failure.strerror,
        "no inflated chunks were given, in the HDF5 dataset temp"
    );
    assert!(read(&path, "count", Pixel::F64, 2).is_ok());
}

#[test]
fn writing_a_netcdf4_file_is_refused() {
    let failure = define(&file("unwritten", NETCDF4), "D\tx\t3").unwrap_err();
    assert_eq!(
        failure.strerror,
        "the file is a NetCDF-4 (HDF5) file, which is not written yet"
    );
}

#[test]
fn a_dimension_longer_than_the_file_is_refused_before_listing_positions() {
    // `lon`, of length 3, made 0xFFFFFFFE long: `flags[:]` would list four billion positions,
    // 32 GiB, before finding the file too short (roadmap 1.9.128, Neon's 1.9.967).
    let mut bytes = CLASSIC.to_vec();
    let lon = b"\0\0\0\x03lon\0\0\0\0\x03";
    let at = bytes
        .windows(lon.len())
        .position(|window| window == lon)
        .unwrap();
    bytes[at + 8..at + 12].copy_from_slice(&0xFFFF_FFFE_u32.to_be_bytes());
    let path = file("huge-dimension", &bytes);
    let header = read_header(&path).unwrap();
    let flags = header
        .variables
        .iter()
        .find(|variable| variable.name == "flags")
        .unwrap();
    let failure = within_file(&path, &header, flags).unwrap_err();
    assert_eq!(failure.kind, ErrorKind::InvalidData);
    assert_eq!(
        failure.strerror,
        "the file ends inside the NetCDF variable flags"
    );
    let whole = read_header(&file("whole-dimension", CLASSIC)).unwrap();
    assert!(within_file(&path, &whole, &whole.variables[0]).is_ok());
}

#[test]
fn each_scaling_step_is_in_the_precision_numpy_promotes_it_to() {
    // `netCDF4` 1.7.5 under NumPy 2 computes `data * scale_factor + add_offset`: an `i2` times
    // an `NC_FLOAT` factor is a `float32`, rounded before an `NC_DOUBLE` offset is added in
    // `float64`; an `i4` times an `NC_FLOAT` is a `float64`. The bits are `.view("u8")`'s.
    let variable = |kind, factor_kind, offset_kind| Variable {
        name: "v".to_owned(),
        dimensions: Vec::new(),
        attributes: [
            ("scale_factor", factor_kind, 1.054_525_732_994_079_6),
            ("add_offset", offset_kind, 48.029_876_708_984_375),
        ]
        .map(|(name, kind, value)| Attribute {
            name: name.to_owned(),
            kind,
            values: Values::Numbers(vec![value]),
        })
        .to_vec(),
        kind,
        begin: 0,
        size: 0,
    };
    let scaled = |variable: &Variable, stored: f64| {
        let mut element = [0_u8; 8];
        place(stored, scaling(variable).unwrap(), Pixel::F64, &mut element);
        f64::from_ne_bytes(element).to_bits()
    };
    let mut mixed = variable(Kind::Short, Kind::Float, Kind::Double);
    mixed.attributes[1].values = Values::Numbers(vec![48.029_875_604_648_68]);
    assert_eq!(
        [11965.0, -7.0, 300.0].map(|stored| scaled(&mixed, stored)),
        [
            0x40C8_BCB7_12F6_BC75,
            0x4044_52F8_12BC_7508,
            0x4076_C633_9ED7_8EA1
        ]
    );
    let wide = variable(Kind::Int, Kind::Float, Kind::Float);
    assert_eq!(scaled(&wide, 2_000_000_001.0), 0x41DF_6D64_9EC4_A4DA);
    let single = variable(Kind::Short, Kind::Float, Kind::Float);
    assert_eq!(scaled(&single, 11965.0), 0x40C8_BCB7_2000_0000);
    let mut several = single.clone();
    several.attributes[1].values = Values::Numbers(vec![1.0, 2.0]);
    assert_eq!(
        scaling(&several).unwrap_err(),
        "the attribute add_offset of the NetCDF variable v holds 2 numbers, not one"
    );
}
