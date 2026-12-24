//! Superblocks with one field changed, refused or read as h5py 3.16.0 refuses or reads them
//! (roadmap 1.9.1402, Neon's issue #2045). Each expectation was recorded by opening the same
//! change of a file h5py wrote.

use super::super::{Deflated, deflated_chunks, describe, read_file};
use super::loops::{header, refused, summed, superblock};
use super::{fixture, never, read};

/// Opens `bytes`, a file named after `name`, and says whether it reads.
fn reads(name: &str, bytes: &[u8]) -> bool {
    let path = std::env::temp_dir().join(format!("baryon-hdf5-{name}-{}.h5", std::process::id()));
    std::fs::write(&path, bytes).unwrap();
    let read = read_file(path.to_str().unwrap()).is_ok();
    std::fs::remove_file(&path).unwrap();
    read
}

#[test]
fn a_damaged_field_of_an_early_superblock_is_refused() {
    let file = std::fs::read(fixture("earliest.h5")).unwrap();
    assert_eq!(file[8], 0, "the superblock's version");
    let damaged = "the HDF5 file has a damaged superblock";
    let short = "the HDF5 file is shorter than its superblock says";
    let cases = [
        (9, 1, damaged),    // the version of the free-space storage
        (10, 255, damaged), // of the root group's entry
        (12, 255, damaged), // of the shared header messages
        (16, 0, damaged),   // half the entries of a group's leaf, 0
        (18, 0, damaged),   // and of its tree's nodes
        (20, 8, damaged),   // a consistency flag the format does not define
        (23, 1, damaged),
        (32, 0, damaged), // an address of the free space, which no file has
        (47, 1, short),   // an end past the file's
        (48, 0, damaged), // the driver's block past any file's end
        (72, 4, damaged), // what the root group's entry keeps
    ];
    for (at, value, message) in cases {
        let mut changed = file.clone();
        changed[at] = value;
        assert_eq!(refused(&format!("early-{at}"), &changed), message, "{at}");
    }
    assert_eq!(refused("cut", &file[..file.len() - 1]), short);
}

#[test]
fn a_field_the_library_passes_over_is_read() {
    let file = std::fs::read(fixture("earliest.h5")).unwrap();
    // Reserved bytes, flags the format defines, the root's link name and a driver's block where
    // the file has ended.
    for (at, value) in [(11, 255), (15, 255), (20, 7), (55, 0), (56, 255), (72, 0)] {
        let mut changed = file.clone();
        changed[at] = value;
        assert!(reads(&format!("passed-{at}"), &changed), "{at}");
    }
    // The base address written is not used: the superblock's own place is.
    let mut changed = file.clone();
    changed[24] = 1;
    let end = u64::from_le_bytes(file[40..48].try_into().unwrap()) + 1;
    changed[40..48].copy_from_slice(&end.to_le_bytes());
    assert!(reads("base", &changed));
    let longer = [&file[..], b"after"].concat();
    assert!(reads("longer", &longer));
}

#[test]
fn a_damaged_field_of_a_late_superblock_is_refused() {
    let mut root = header(&[]);
    root.extend([0; 16]);
    let file = [superblock(48, 48 + root.len() as u64), root].concat();
    assert!(reads("late", &file));
    let changed = |at: usize, value: u8, version: u8| {
        let mut start = file[..44].to_vec();
        start[8] = version;
        start[at] = value;
        [&summed(start), &file[48..]].concat()
    };
    let damaged = "the HDF5 file has a damaged superblock";
    assert_eq!(refused("late-flags", &changed(11, 8, 2)), damaged);
    assert_eq!(refused("late-extension", &changed(20, 0, 2)), damaged);
    assert_eq!(
        refused("late-end", &changed(29, 1, 2)),
        "the HDF5 file is shorter than its superblock says"
    );
    assert_eq!(
        refused("late-writing", &changed(11, 1, 3)),
        "the HDF5 file is open for writing, or was not closed"
    );
    assert!(reads("late-closed", &changed(11, 2, 3)));
    assert!(reads("late-older", &changed(11, 1, 2)));
}

/// A user block, bytes of another program before the superblock, moves every address of the file:
/// MATLAB 7.3 writes one of 512 bytes. The chunks a caller inflates were looked for that much too
/// early (roadmap 1.9.2081, issue #2065).
#[test]
fn compressed_chunks_after_a_user_block_are_found() {
    for name in ["earliest.h5", "latest.h5"] {
        let mut bytes = vec![b' '; 512];
        bytes.extend(std::fs::read(fixture(name)).unwrap());
        let path = std::env::temp_dir().join(format!("baryon-hdf5-user-{}", std::process::id()));
        std::fs::write(&path, &bytes).unwrap();
        let text = path.to_str().unwrap();
        let file = read_file(text).unwrap();
        let dataset = file.find("deflated").unwrap().dataset.as_ref().unwrap();
        let found = deflated_chunks(text, &file, ("deflated", dataset, &[])).unwrap();
        std::fs::remove_file(&path).unwrap();
        assert_eq!(found.len(), 6, "{name}");
        for Deflated { address, .. } in found {
            // The first byte of a zlib stream.
            assert_eq!(bytes[usize::try_from(address).unwrap()], 0x78, "{name}");
        }
    }
}

/// A symbol table's names are found by an offset of the size of lengths, and a heap of texts pads
/// its headers to 8 bytes, so files whose addresses and lengths differ in size read as h5py reads
/// them (roadmap 1.9.1417, issue #2067).
#[test]
fn addresses_and_lengths_may_differ_in_size() {
    for name in ["sizes_8_4.h5", "sizes_2_8.h5"] {
        assert_eq!(
            read(name, "data", &mut never).unwrap(),
            [0.0, 1.0, 2.0, 3.0],
            "{name}"
        );
        assert_eq!(
            read(name, "soft", &mut never).unwrap(),
            [5.0, 6.0],
            "{name}"
        );
        let description = describe(&read_file(&fixture(name)).unwrap()).join("\n");
        assert!(description.contains("km"), "{name}: {description}");
    }
}
