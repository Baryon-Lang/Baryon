//! Tests that a write to a file whose header is damaged raises before it touches the file, and
//! that a write of no values costs nothing.

use super::*;
use crate::files::netcdf::Item;

/// A variable of [`crafted`]: its name, two letters; its dimensions, by index; its type's
/// number, 4 for `NC_INT` and 5 for `NC_FLOAT`; and where it says it begins.
type Crafted<'a> = (&'a [u8; 2], &'a [u32], u32, u64);

/// The bytes of a CDF-2 file with no records, an unlimited dimension `t`, a dimension `x` of
/// `length` and `variables`, then 4096 bytes of values, all ones.
fn crafted(length: u32, variables: &[Crafted]) -> Vec<u8> {
    let mut bytes = b"CDF\x02\0\0\0\0\0\0\0\x0a\0\0\0\x02\0\0\0\x01t\0\0\0\0\0\0\0".to_vec();
    bytes.extend(b"\0\0\0\x01x\0\0\0");
    bytes.extend(length.to_be_bytes());
    bytes.extend([0; 8]);
    bytes.extend(b"\0\0\0\x0b\0\0\0");
    bytes.push(u8::try_from(variables.len()).unwrap());
    for (name, dimensions, kind, begin) in variables {
        bytes.extend(b"\0\0\0\x02");
        bytes.extend(*name);
        bytes.extend(b"\0\0\0\0\0");
        bytes.push(u8::try_from(dimensions.len()).unwrap());
        for dimension in *dimensions {
            bytes.extend(dimension.to_be_bytes());
        }
        let size = if dimensions.contains(&1) {
            length.saturating_mul(4)
        } else {
            4
        };
        // No attributes, then the type and one record's size.
        bytes.extend([0; 8]);
        bytes.extend(kind.to_be_bytes());
        bytes.extend(size.to_be_bytes());
        bytes.extend(begin.to_be_bytes());
    }
    bytes.extend([1; 4096]);
    bytes
}

/// Checks that writing one value to `v2` of a file of `bytes` raises `message` and changes
/// nothing in the file.
fn refused(test: &str, bytes: &[u8], message: &str) {
    let path = file(test);
    fs::write(&path, bytes).unwrap();
    let failure = os(write(&path, ("v2", &[]), Pixel::I64, &[1], &longs(&[7])).unwrap_err());
    assert_eq!(failure.kind, ErrorKind::InvalidData);
    assert_eq!(failure.strerror, message, "{test}");
    assert!(fs::read(&path).unwrap() == bytes, "{test} changed the file");
    fs::remove_file(&path).unwrap();
}

#[test]
fn records_that_would_destroy_other_bytes_are_refused_before_any_is_written() {
    // Neon's two files (roadmap 1.9.1248, issue #1769): two record variables in one place,
    // whose record is larger than the write's buffer, and whose record is smaller, which wrote
    // over the header; then the header and a fixed-size variable in the way.
    let overlap = "record variables that overlap";
    let (t, tx, x): (&[u32], &[u32], &[u32]) = (&[0], &[0, 1], &[1]);
    let large = crafted(300_000, &[(b"v1", tx, 5, 200), (b"v2", t, 4, 200)]);
    refused("overlap-large", &large, overlap);
    let small = crafted(4, &[(b"v1", t, 4, 0), (b"v2", t, 4, 0)]);
    refused("overlap-small", &small, overlap);
    let header = crafted(4, &[(b"v1", t, 4, 0), (b"v2", t, 4, 4)]);
    refused(
        "records-in-header",
        &header,
        "a record variable that begins inside the header",
    );
    let fixed = crafted(4, &[(b"v1", x, 4, 200), (b"v2", t, 4, 212)]);
    refused(
        "records-in-values",
        &fixed,
        "records that begin before a fixed-size variable ends",
    );
}

#[test]
fn a_write_that_adds_no_record_keeps_other_variables_too() {
    // Neon's file (roadmap 1.9.1345, issue #1924): two record variables in one place, and two
    // records already there. Writing one put its value in the other. So for two fixed-size
    // variables, whose values no record moves.
    let (t, x): (&[u32], &[u32]) = (&[0], &[1]);
    let mut records = crafted(4, &[(b"v1", t, 4, 200), (b"v2", t, 4, 200)]);
    records[4..8].copy_from_slice(&2_u32.to_be_bytes());
    refused("overlap-kept", &records, "record variables that overlap");
    let fixed = crafted(1, &[(b"v1", x, 4, 200), (b"v2", x, 4, 200)]);
    refused("overlap-fixed", &fixed, "fixed-size variables that overlap");
}

#[test]
fn values_placed_inside_the_header_are_refused() {
    // A fixed-size variable adds no records, so only its own values could destroy the header.
    let bytes = crafted(1, &[(b"v2", &[1], 4, 0)]);
    refused(
        "values-in-header",
        &bytes,
        "a variable that begins inside the header",
    );
}

#[test]
fn a_write_of_no_values_lists_no_positions_and_adds_no_record() {
    // Neon's file (roadmap 1.9.1247, issue #1768): the second axis is two billion long, whose
    // positions took 16 GB. `netCDF4` adds no record for a slice past the last one either.
    let bytes = crafted(2_000_000_000, &[(b"v2", &[0, 1], 4, 200)]);
    let path = file("empty-write");
    fs::write(&path, &bytes).unwrap();
    let slice = |start, stop| Item::Slice {
        start,
        stop,
        stride: None,
    };
    for (start, stop) in [(0, 0), (5, 5)] {
        let items = [slice(Some(start), Some(stop)), slice(None, None)];
        write(&path, ("v2", &items), Pixel::I32, &[0, 2_000_000_000], &[]).unwrap();
        assert_eq!(fs::read(&path).unwrap(), bytes);
    }
    let items = [slice(Some(0), Some(3)), slice(Some(0), Some(0))];
    write(&path, ("v2", &items), Pixel::I32, &[3, 0], &[]).unwrap();
    assert_eq!(fs::read(&path).unwrap(), bytes);
    fs::remove_file(&path).unwrap();
}
