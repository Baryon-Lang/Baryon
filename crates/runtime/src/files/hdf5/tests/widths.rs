//! Numbers in a file too large for what they count, as Neon built them: an attribute whose shape
//! multiplies past `u64`, a field wider than 8 bytes, and a shuffle filter whose element is
//! larger than its chunk (roadmap 1.9.993, 1.9.915 and 1.9.914; issues #1243, #1260 and #1259).

use super::super::cursor::Cursor;
use super::super::values::unshuffle;
use super::loops::{header, packed, refused, superblock};

#[test]
fn an_attribute_whose_shape_multiplies_past_u64_is_refused() {
    // A 2 by 2**63 attribute of 8-byte integers on the root group: its count wrapped to 0.
    let datatype = packed(&[(0x10, 1), (8, 1), (0, 2), (8, 4)]);
    let dataspace = packed(&[(2, 1), (2, 1), (0, 1), (1, 1), (2, 8), (1 << 63, 8)]);
    let mut attribute = packed(&[
        (3, 1),
        (0, 1),
        (2, 2),
        (datatype.len() as u64, 2),
        (dataspace.len() as u64, 2),
        (0, 1),
    ]);
    attribute.extend_from_slice(b"a\x00");
    attribute.extend(datatype);
    attribute.extend(dataspace);
    let root = header(&[(0x0C, attribute)]);
    let mut file = superblock(48, 48 + root.len() as u64);
    file.extend(root);
    assert_eq!(
        refused("attribute-shape", &file),
        "the HDF5 file has an attribute whose values are cut short, in the HDF5 object /"
    );
}

#[test]
fn a_field_wider_than_eight_bytes_reads_only_when_it_fits() {
    // 20 bytes holding 16: the upper bytes are zero, so the value fits.
    let mut bytes = packed(&[(16, 8)]);
    bytes.extend([0; 12]);
    assert_eq!(Cursor::plain(&bytes).sized(20), Ok(16));
    // 16 + 2**80, whose upper bytes were dropped to read 16.
    bytes[10] = 1;
    assert_eq!(
        Cursor::plain(&bytes).sized(20),
        Err("the HDF5 file has a number too large to read".to_owned())
    );
}

#[test]
fn a_shuffle_element_larger_than_its_chunk_leaves_the_chunk_as_it_is() {
    // An element of u32::MAX bytes looped that many times over a 16-byte chunk.
    let bytes: Vec<u8> = (0..16).collect();
    assert_eq!(unshuffle(&bytes, u32::MAX as usize), bytes);
    assert_eq!(unshuffle(&bytes, 16), bytes);
    assert_eq!(unshuffle(&[0, 2, 1, 3], 2), [0, 1, 2, 3]);
}
