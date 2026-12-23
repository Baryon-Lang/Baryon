//! Tests of writing `NetCDF` classic files: each makes, change by change, a file `netCDF4` 1.7.2
//! wrote with the same calls (the driver's `tests/fixtures/netcdf`, whose `README.md` holds the
//! script), and compares the bytes.

use super::*;
use crate::files::netcdf::{read_header, read_variable};
use std::fs;

mod damaged;

/// A path for one test's file, named after it and this process.
fn file(test: &str) -> String {
    let path = std::env::temp_dir().join(format!(
        "baryon-netcdf-write-{}-{test}.nc",
        std::process::id()
    ));
    path.to_str().unwrap().to_owned()
}

/// The bytes of the fixture `name` that `netCDF4` wrote.
fn fixture(name: &str) -> Vec<u8> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../driver/tests/fixtures/netcdf/"
    );
    fs::read(format!("{path}{name}")).unwrap()
}

/// The `OSError` a failed write raised, as these writes raise no other error.
fn os(failure: SubscriptFailure) -> OsFailure {
    match failure {
        SubscriptFailure::Os(failure) => failure,
        other => panic!("not an OSError: {other:?}"),
    }
}

/// Applies each of `lines` to the file at `path`.
fn apply(path: &str, lines: &[&str]) {
    for line in lines {
        define(path, line).unwrap();
    }
}

/// The machine-order bytes of `values`.
fn longs(values: &[i64]) -> Vec<u8> {
    values
        .iter()
        .flat_map(|value| value.to_ne_bytes())
        .collect()
}

#[test]
fn attributes_and_a_record_match_netcdf4() {
    let path = file("written");
    apply(
        &path,
        &[
            "C\t1",
            "A\t\tint\tn\t3",
            "A\t\tfloat\tx\t2.5",
            "A\t\tstr\ts\thi",
            "D\tt\t0",
            "D\tx\t3",
            "V\tv\ti2\tt,x",
        ],
    );
    write(&path, ("v", &[]), Pixel::I64, &[1, 3], &longs(&[1, 2, 3])).unwrap();
    apply(&path, &["V\tw\tf4\tx", "V\tz\tf8\tt"]);
    assert_eq!(fs::read(&path).unwrap(), fixture("written.nc"));
}

#[test]
fn values_not_written_are_filled_as_netcdf4_fills() {
    let path = file("filled");
    apply(
        &path,
        &[
            "C\t2",
            "D\tt\t0",
            "D\tx\t3",
            "V\ta\ti2\tt,x",
            "V\tb\ti1\tt",
            "V\tc\ti2\tx",
            "V\td\tf8\tt",
        ],
    );
    let doubles: Vec<u8> = [1.0_f64, 2.0]
        .iter()
        .flat_map(|value| value.to_ne_bytes())
        .collect();
    write(&path, ("d", &[]), Pixel::F64, &[2], &doubles).unwrap();
    apply(&path, &["A\ta\tstr\tunits\tm"]);
    assert_eq!(fs::read(&path).unwrap(), fixture("filled.nc"));
}

#[test]
fn a_new_record_is_filled_padding_and_all_before_it_is_written() {
    let path = file("padded");
    apply(
        &path,
        &["C\t1", "D\tt\t0", "D\tx\t3", "V\ta\ti2\tt,x", "V\tb\ti1\tt"],
    );
    write(&path, ("a", &[]), Pixel::I64, &[1, 3], &longs(&[4, 5, 6])).unwrap();
    assert_eq!(fs::read(&path).unwrap(), fixture("padded.nc"));
}

#[test]
fn the_only_record_variable_is_unpadded_until_another_joins() {
    let path = file("single");
    apply(&path, &["C\t1", "D\tt\t0", "V\te\ti2\tt"]);
    write(&path, ("e", &[]), Pixel::I64, &[3], &longs(&[5, 6, 7])).unwrap();
    assert_eq!(fs::read(&path).unwrap(), fixture("single.nc"));
    apply(&path, &["V\tf\ti2\tt"]);
    assert_eq!(fs::read(&path).unwrap(), fixture("moved.nc"));
    let header = read_header(&path).unwrap();
    let mut memory = vec![0_u8; 3 * 8];
    let variable = &header.variables[0];
    let selection = header.everything(variable);
    read_variable(
        &path,
        &header,
        (variable, &selection),
        Pixel::I64,
        &mut memory,
        &mut |_: &[u8]| Err(String::new()),
    )
    .unwrap();
    assert_eq!(memory, longs(&[5, 6, 7]));
}

#[test]
fn what_the_format_refuses_is_refused() {
    let path = file("refused");
    apply(&path, &["C\t1", "D\tt\t0", "D\tx\t2", "V\tv\tf8\tx"]);
    let cases = [
        ("D\tt\t4", "NetCDF: String match to name in use"),
        ("D\tu\t0", "NetCDF: NC_UNLIMITED size already in use"),
        ("V\tw\tf8\tx,t", "NetCDF: NC_UNLIMITED in the wrong index"),
        ("V\tw\tf8\ty", "the NetCDF file has no dimension y"),
        (
            "V\tw\tu2\tx",
            "u2 is not a type a classic NetCDF file holds",
        ),
        ("A\tw\tstr\tunits\tK", "the NetCDF file has no variable w"),
        (
            "A\t\tint\tbig\t3000000000",
            "3000000000 does not fit the 32-bit integer of a classic file",
        ),
    ];
    for (line, message) in cases {
        let failure = define(&path, line).unwrap_err();
        assert_eq!(failure.kind, ErrorKind::InvalidData, "{line}");
        assert_eq!(failure.strerror, message, "{line}");
    }
    let failure = os(write(&path, ("v", &[]), Pixel::F64, &[3], &[0; 24]).unwrap_err());
    assert_eq!(
        failure.strerror,
        "the NetCDF variable v has the shape (2), which an array of shape (3) does not fill"
    );
}

/// A text holding a tab or a comma comes escaped, is stored as it is, and is described escaped
/// again (`files::fields`, roadmap 1.9.1162).
#[test]
fn an_attributes_text_may_hold_tabs() {
    let path = file("tabs");
    apply(&path, &["C\t1", "A\t\tstr\tnote%091\ta%09b%2Cc"]);
    let header = read_header(&path).unwrap();
    assert!(matches!(
        &header.attributes[0].values,
        Values::Text(text) if text == "a\tb,c"
    ));
    assert_eq!(header.attributes[0].name, "note\t1");
    assert_eq!(
        crate::files::netcdf::describe(&header),
        ["A\t\tstr\t1\tnote%091\ta%09b%2Cc"]
    );
}

#[test]
fn a_header_that_claims_more_than_the_file_holds_is_refused() {
    // `written.nc` with its record count, bytes 4 to 8, raised to 2^31 - 1: a write must report
    // the short file, not try to hold two billion records in memory.
    let mut bytes = fixture("written.nc");
    bytes[4..8].copy_from_slice(&0x7FFF_FFFF_u32.to_be_bytes());
    let path = file("claims");
    fs::write(&path, bytes).unwrap();
    for failure in [
        define(&path, "D\ty\t2").unwrap_err(),
        os(write(&path, ("w", &[]), Pixel::F64, &[3], &[0; 24]).unwrap_err()),
    ] {
        assert_eq!(failure.kind, ErrorKind::InvalidData);
        assert_eq!(
            failure.strerror,
            "the file ends inside the NetCDF variable v"
        );
    }
}

#[test]
fn sizes_past_the_formats_32_bits_are_refused() {
    let path = file("sizes");
    apply(&path, &["C\t2", "D\tx\t4000000000", "D\ty\t4"]);
    let cases = [
        ("D\tz\t5000000000", "NetCDF: Invalid dimension size"),
        (
            "V\tv\tf8\tx,y",
            "NetCDF: One or more variable sizes violate format constraints",
        ),
    ];
    for (line, message) in cases {
        let failure = define(&path, line).unwrap_err();
        assert_eq!(failure.kind, ErrorKind::InvalidData, "{line}");
        assert_eq!(failure.strerror, message, "{line}");
    }
    assert!(read_header(&path).unwrap().variables.is_empty());
}

#[test]
fn slices_write_what_netcdf4_writes() {
    let every = Item::Slice {
        start: None,
        stop: None,
        stride: None,
    };
    // `a[2] = [4, 5, 6]`, which adds three records, then `a[0, ::2] = [7, 8]`.
    let path = file("rows");
    apply(
        &path,
        &["C\t1", "D\tt\t0", "D\tx\t3", "V\ta\ti2\tt,x", "V\tb\ti1\tt"],
    );
    write(
        &path,
        ("a", &[Item::Index(2)]),
        Pixel::I64,
        &[3],
        &longs(&[4, 5, 6]),
    )
    .unwrap();
    let alternate = Item::Slice {
        start: None,
        stop: None,
        stride: Some(2),
    };
    let items = [Item::Index(0), alternate];
    write(&path, ("a", &items), Pixel::I64, &[2], &longs(&[7, 8])).unwrap();
    assert_eq!(fs::read(&path).unwrap(), fixture("rows.nc"));
    // `a[1, 1] = 9` of the only record variable.
    let path = file("point");
    apply(&path, &["C\t1", "D\tt\t0", "D\tx\t3", "V\ta\ti2\tt,x"]);
    let items = [Item::Index(1), Item::Index(1)];
    write(&path, ("a", &items), Pixel::I64, &[], &longs(&[9])).unwrap();
    assert_eq!(fs::read(&path).unwrap(), fixture("point.nc"));
    // `c[1:3, -1] = [1.5, 2.5]` of a fixed variable.
    let path = file("grid");
    apply(&path, &["C\t1", "D\tx\t4", "D\ty\t3", "V\tc\tf4\tx,y"]);
    let middle = Item::Slice {
        start: Some(1),
        stop: Some(3),
        stride: None,
    };
    let values: Vec<u8> = [1.5_f64, 2.5]
        .iter()
        .flat_map(|value| value.to_ne_bytes())
        .collect();
    let items = [middle, Item::Index(-1)];
    write(&path, ("c", &items), Pixel::F64, &[2], &values).unwrap();
    assert_eq!(fs::read(&path).unwrap(), fixture("grid.nc"));
    // An array of another shape than the values picked is refused.
    let failure = os(write(
        &path,
        ("c", &[every, Item::Index(0)]),
        Pixel::F64,
        &[2],
        &values,
    )
    .unwrap_err());
    assert_eq!(
        failure.strerror,
        "the values picked of the NetCDF variable c have the shape (4), which an array of shape \
         (2) does not fill"
    );
}

#[test]
fn huge_record_positions_are_refused_before_anything_is_made() {
    let path = file("huge");
    apply(&path, &["C\t1", "D\tt\t0", "D\tx\t3", "V\ta\ti2\tt,x"]);
    let before = fs::read(&path).unwrap();
    let too_many = "a NetCDF classic file holds at most 4294967294 records, fewer than a write \
                    of the variable a needs";
    let slice = |start, stop| Item::Slice {
        start,
        stop,
        stride: None,
    };
    let cases: [(Item, &str); 4] = [
        // `a[10**12] = row`
        (Item::Index(1_000_000_000_000), too_many),
        // `a[0:2**62] = row`
        (slice(Some(0), Some(1 << 62)), too_many),
        // `a[0:4_000_000_000] = row`, within the format but far more rows than the array's.
        (
            slice(Some(0), Some(4_000_000_000)),
            "the values picked of the NetCDF variable a have 4000000000 positions along its \
             dimension t, which an array of 1 rows does not fill",
        ),
        // `a[i64::MAX - 1:] = row`, whose last position overflows.
        (slice(Some(i64::MAX - 1), None), too_many),
    ];
    for (item, message) in cases {
        let shape: &[usize] = if matches!(item, Item::Index(_)) {
            &[3]
        } else {
            &[1, 3]
        };
        let failure =
            os(write(&path, ("a", &[item]), Pixel::I64, shape, &longs(&[1, 2, 3])).unwrap_err());
        assert_eq!(failure.kind, ErrorKind::InvalidData, "{item:?}");
        assert_eq!(failure.strerror, message, "{item:?}");
    }
    assert_eq!(fs::read(&path).unwrap(), before);
}

#[test]
fn a_definition_streams_records_past_one_buffer() {
    // 200,000 records of three `i2`s, 1.2 MB, more than one buffer of the copy, then a second
    // record variable, which pads every slot of the first from 6 bytes to 8.
    let path = file("stream");
    apply(&path, &["C\t1", "D\tt\t0", "D\tx\t3", "V\ta\ti2\tt,x"]);
    let count: usize = 200_000;
    let values: Vec<i64> = (0..i64::try_from(count * 3).unwrap())
        .map(|value| value % 30_000)
        .collect();
    write(&path, ("a", &[]), Pixel::I64, &[count, 3], &longs(&values)).unwrap();
    let before = fs::read(&path).unwrap();
    let old = read_header(&path).unwrap();
    let start = usize::try_from(old.variables[0].begin).unwrap();
    apply(&path, &["A\ta\tstr\tunits\tm", "V\tb\ti1\tt"]);
    let after = fs::read(&path).unwrap();
    let new = read_header(&path).unwrap();
    // Each record now holds `a`'s 8 bytes, read from where its record began, the first two
    // bytes of the next record and zeros past the end, then `b`'s byte of fill and padding.
    let mut records = Vec::new();
    for record in 0..count {
        let from = start + record * 6;
        let mut slot = before[from..(from + 8).min(before.len())].to_vec();
        slot.resize(8, 0);
        records.extend(slot);
        records.extend([0x81, 0x81, 0x81, 0x81]);
    }
    let begin = usize::try_from(new.variables[0].begin).unwrap();
    assert_eq!(after.len(), begin + records.len());
    assert!(after[begin..] == records[..], "the records moved wrongly");
    fs::remove_file(&path).unwrap();
}

#[test]
fn a_write_of_values_changes_only_its_bytes_in_place() {
    // Two record variables, so each record holds `a`'s 6 bytes and 2 of padding, then `b`'s
    // byte and 3 of padding: 12 bytes.
    let path = file("in-place");
    apply(
        &path,
        &["C\t1", "D\tt\t0", "D\tx\t3", "V\ta\ti2\tt,x", "V\tb\ti1\tt"],
    );
    write(
        &path,
        ("a", &[]),
        Pixel::I64,
        &[2, 3],
        &longs(&[1, 2, 3, 4, 5, 6]),
    )
    .unwrap();
    // A second name for the same file sees every later write: the file is changed, not
    // replaced by a new one.
    let link = format!("{path}.link");
    let _ = fs::remove_file(&link);
    fs::hard_link(&path, &link).unwrap();
    let before = fs::read(&path).unwrap();
    let begin = usize::try_from(read_header(&path).unwrap().variables[0].begin).unwrap();
    // `a[1, 2] = 9` changes the two bytes of one value.
    write(
        &path,
        ("a", &[Item::Index(1), Item::Index(2)]),
        Pixel::I64,
        &[],
        &longs(&[9]),
    )
    .unwrap();
    let after = fs::read(&link).unwrap();
    let mut expected = before.clone();
    expected[begin + 12 + 4..begin + 12 + 6].copy_from_slice(&9_i16.to_be_bytes());
    assert_eq!(after, expected);
    // `b[3] = 7` adds records 2 and 3, filled, then writes the value and the count.
    write(
        &path,
        ("b", &[Item::Index(3)]),
        Pixel::I64,
        &[],
        &longs(&[7]),
    )
    .unwrap();
    let after = fs::read(&link).unwrap();
    expected[4..8].copy_from_slice(&4_u32.to_be_bytes());
    // `b`'s values in the first two records were filled when `a`'s were written.
    let mut fill = [
        0x80, 0x01, 0x80, 0x01, 0x80, 0x01, 0x80, 0x01, 0x81, 0x81, 0x81, 0x81,
    ];
    expected.extend(fill);
    fill[8] = 7;
    expected.extend(fill);
    assert_eq!(after, expected);
    assert_eq!(read_header(&path).unwrap().records, 4);
    fs::remove_file(&link).unwrap();
    fs::remove_file(&path).unwrap();
}

#[test]
fn a_record_past_one_buffer_is_filled_in_pieces() {
    // A record of 1.2 MB, more than one buffer, is written variable by variable, not made whole
    // first: a variable of a billion values made a record of 4 GB, asked for at once (roadmap
    // 1.9.906, Neon's issue #1250).
    let path = file("big-record");
    apply(
        &path,
        &[
            "C\t1",
            "D\tt\t0",
            "D\tx\t300000",
            "V\ta\tf4\tt,x",
            "V\tb\ti1\tt",
        ],
    );
    write(
        &path,
        ("b", &[Item::Index(1)]),
        Pixel::I64,
        &[],
        &longs(&[5]),
    )
    .unwrap();
    let header = read_header(&path).unwrap();
    let after = fs::read(&path).unwrap();
    let begin = usize::try_from(header.variables[0].begin).unwrap();
    // `NC_FILL_FLOAT`, 9.9692100e36.
    let fill_a = [0x7C, 0xF0, 0, 0];
    let mut record = fill_a.repeat(300_000);
    record.extend([0x81; 4]);
    let mut written = record.clone();
    let b = written.len() - 4;
    written[b] = 5;
    assert_eq!(after.len(), begin + 2 * record.len());
    assert!(
        after[begin..begin + record.len()] == record[..],
        "record 0 is not filled"
    );
    assert!(
        after[begin + record.len()..] == written[..],
        "record 1 is not filled"
    );
    fs::remove_file(&path).unwrap();
}

#[test]
fn a_record_variable_placed_past_2_to_the_64_is_refused() {
    // Neon's 124-byte file (roadmap 1.9.1074, issue #1477): two record variables of one `i4`,
    // the second said to begin at 2^64 - 2, where adding its size overflowed.
    let mut bytes = b"CDF\x02\0\0\0\0\0\0\0\x0a\0\0\0\x01\0\0\0\x03rec\0\0\0\0\0".to_vec();
    bytes.extend([0; 8]);
    bytes.extend(b"\0\0\0\x0b\0\0\0\x02");
    for (name, begin) in [(b"v1", 0_u64), (b"v2", u64::MAX - 1)] {
        bytes.extend(b"\0\0\0\x02");
        bytes.extend(name);
        // Two bytes of padding, one dimension, the first, and no attributes.
        bytes.extend(b"\0\0\0\0\0\x01\0\0\0\0");
        bytes.extend([0; 8]);
        bytes.extend(b"\0\0\0\x04\0\0\0\x04");
        bytes.extend(begin.to_be_bytes());
    }
    let path = file("past-64");
    fs::write(&path, &bytes).unwrap();
    let failure = os(write(&path, ("v1", &[]), Pixel::I64, &[1], &longs(&[42])).unwrap_err());
    assert_eq!(failure.kind, ErrorKind::InvalidData);
    assert_eq!(failure.strerror, "a record past 2^64 bytes");
    fs::remove_file(&path).unwrap();
}
