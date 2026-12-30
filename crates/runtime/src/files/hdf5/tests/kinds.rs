//! Files in which a field that the format fixes, or that another field repeats, was altered: each
//! is refused, where the reader once took no notice and gave wrong values (issue #3707, roadmap
//! 1.9.2268). A checksum over the field is made right again, so it is the field that is refused.

use super::super::{cursor, messages, read_file};
use super::{fixture, read};

/// The datasets of `earliest.h5` and `latest.h5` in chunks, one for each kind of index and more.
const CHUNKED: [&str; 7] = [
    "plain", "deflated", "shuffled", "single", "grow", "long", "grow2",
];

/// Where `signature` stands in `bytes`.
fn places(bytes: &[u8], signature: &[u8]) -> Vec<usize> {
    let windows = bytes.windows(signature.len());
    let found = windows
        .enumerate()
        .filter(|(_, window)| *window == signature);
    found.map(|(at, _)| at).collect()
}

/// `whole` with `value` added to the byte at `at`, and the checksum of the structure that starts
/// at `start`, when it has one, made right again.
fn altered(whole: &[u8], start: usize, at: usize, value: u8) -> Vec<u8> {
    let sum = |bytes: &[u8], end: usize| cursor::checksum(&bytes[start..end]).to_le_bytes();
    let end = (start + 8..(start + 8192).min(whole.len() - 4))
        .find(|&end| whole[end..end + 4] == sum(whole, end));
    let mut bytes = whole.to_vec();
    bytes[at] = bytes[at].wrapping_add(value);
    if let Some(end) = end {
        let mended = sum(&bytes, end);
        bytes[end..end + 4].copy_from_slice(&mended);
    }
    bytes
}

/// The first failure of opening the file `bytes`, named after `name`, and of reading every dataset
/// of [`CHUNKED`], whose chunks inflate to too little; empty when there is none before that.
fn failure(name: &str, bytes: &[u8]) -> String {
    let path = std::env::temp_dir().join(format!("baryon-hdf5-{name}-{}.h5", std::process::id()));
    std::fs::write(&path, bytes).unwrap();
    let text = path.to_str().unwrap();
    let found = match read_file(text) {
        Err(failure) => failure.strerror,
        Ok(_) => CHUNKED
            .iter()
            .filter_map(|dataset| read(text, dataset, &mut |_| Err("inflated".to_owned())).err())
            .map(|failure| failure.strerror)
            .find(|message| !message.starts_with("inflated"))
            .unwrap_or_default(),
    };
    std::fs::remove_file(&path).unwrap();
    found
}

#[test]
fn a_structure_of_another_kind_than_its_place_asks_for_is_refused() {
    // The fixtures hold every index of chunks and names, so every structure below is one that a
    // read of the file or of a dataset meets.
    let latest = std::fs::read(fixture("latest.h5")).unwrap();
    let signatures: [&[u8]; 8] = [
        b"BTHD", b"BTLF", b"FAHD", b"FADB", b"EAHD", b"EAIB", b"EADB", b"EASB",
    ];
    let mut met = 0;
    for (number, signature) in signatures.iter().enumerate() {
        for start in places(&latest, signature) {
            // The version, then the type or class.
            for field in [4, 5] {
                let bytes = altered(&latest, start, start + field, 1);
                let message = failure(&format!("kind-{number}-{start}-{field}"), &bytes);
                assert!(
                    message.contains("of another version or kind"),
                    "{start} {field}: {message}"
                );
                met += 1;
            }
            // The address of the header that a block belongs to.
            if !signature.ends_with(b"HD") && *signature != b"BTLF" {
                let bytes = altered(&latest, start, start + 6, 8);
                let message = failure(&format!("owner-{number}-{start}"), &bytes);
                assert!(
                    message.contains("that belongs to another array"),
                    "{start}: {message}"
                );
                met += 1;
            }
        }
    }
    assert_eq!(met, 67);
    let earliest = std::fs::read(fixture("earliest.h5")).unwrap();
    for start in places(&earliest, b"TREE") {
        // A group's node is of type 0, a chunk index's of type 1.
        let value = if earliest[start + 4] == 0 { 1 } else { 255 };
        let message = failure(
            &format!("tree-{start}"),
            &altered(&earliest, start, start + 4, value),
        );
        assert!(
            message.contains("a B-tree node of another type"),
            "{start}: {message}"
        );
    }
}

#[test]
fn a_chunk_that_starts_inside_an_element_is_refused() {
    // The first key of the node: a chunk's size and mask, then its row, column and byte.
    let whole = std::fs::read(fixture("earliest.h5")).unwrap();
    let node = places(&whole, b"TREE\x01")[0];
    let bytes = altered(&whole, node, node + 24 + 8 + 16, 4);
    assert!(
        failure("inside", &bytes)
            .starts_with("the HDF5 file has a chunk that starts inside an element")
    );
}

#[test]
fn a_shape_of_no_values_over_stored_bytes_is_refused() {
    // `run1/temp` is contiguous and of shape (2, 3, 4).
    let whole = std::fs::read(fixture("earliest.h5")).unwrap();
    let shape: Vec<u8> = [2_u64, 3, 4].iter().flat_map(|n| n.to_le_bytes()).collect();
    let at = places(&whole, &shape)[0];
    let message = failure("empty", &altered(&whole, at, at + 8, 253));
    assert_eq!(
        message,
        "the dataset holds bytes but its shape has no values, so the file is damaged, in the HDF5 \
         object /run1/temp"
    );
}

#[test]
fn messages_the_format_does_not_define_are_refused() {
    for version in [0, 6, 15] {
        let message = [version << 4, 8, 0, 0, 4, 0, 0, 0];
        assert_eq!(
            messages::datatype(&message).unwrap_err(),
            format!(
                "the HDF5 file has a datatype message of version {version}, which the format does \
                 not define"
            )
        );
    }
    let source = cursor::Source::open(&fixture("latest.h5")).unwrap();
    // Version 2: the rank, the flags, the type, and a length for each axis.
    let axis = [6, 0, 0, 0, 0, 0, 0, 0];
    let space = |rank: u8, kind: u8| {
        messages::dataspace(&source, &[&[2, rank, 0, kind], &axis[..]].concat())
    };
    assert_eq!(space(0, 0).unwrap(), Some((Vec::new(), Vec::new())));
    assert_eq!(space(1, 1).unwrap(), Some((vec![6], vec![6])));
    assert_eq!(space(0, 2).unwrap(), None);
    for (rank, kind) in [(1, 0), (1, 2), (0, 3), (1, 3)] {
        assert_eq!(
            space(rank, kind).unwrap_err(),
            "the HDF5 file has a dataspace whose type and rank disagree"
        );
    }
}

#[test]
fn a_shuffle_filter_without_an_element_size_is_refused() {
    // The filter's message in `earliest.h5`: number 2, no name, optional, one parameter, 8.
    let whole = std::fs::read(fixture("earliest.h5")).unwrap();
    let filter = places(&whole, b"shuffle\0\x08\0\0\0");
    assert!(!filter.is_empty());
    let mut bytes = whole;
    for at in filter {
        bytes[at + 8] = 0;
    }
    let path = std::env::temp_dir().join(format!("baryon-hdf5-shuffle-{}.h5", std::process::id()));
    std::fs::write(&path, bytes).unwrap();
    let failure = read(path.to_str().unwrap(), "shuffled", &mut |_| Ok(Vec::new())).unwrap_err();
    std::fs::remove_file(&path).unwrap();
    assert_eq!(
        failure.strerror,
        "the shuffle filter has no element size, in the HDF5 dataset shuffled"
    );
}
