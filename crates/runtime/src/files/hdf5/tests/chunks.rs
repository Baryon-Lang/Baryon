//! A chunk index whose bytes were altered: a chunk at a place its dataset has not is refused, not
//! read into another place with the fill value where it belonged (roadmap 1.9.2196).

use super::{fixture, read};
use crate::files::ErrorKind;

#[test]
fn a_chunk_where_the_dataset_has_none_is_refused() {
    // `deflated` of `earliest.h5` is 6 by 5 in chunks of 4 by 2. In its B-tree the second chunk's
    // key gives its size, 28 bytes, its mask and its place: row 0, column 2, byte 0.
    let whole = std::fs::read(fixture("earliest.h5")).unwrap();
    let key = |column: u64| {
        let mut key = [28_u32.to_le_bytes(), 0_u32.to_le_bytes()].concat();
        key.extend([0, column, 0].iter().flat_map(|place| place.to_le_bytes()));
        key
    };
    let at = whole
        .windows(32)
        .position(|window| window == key(2))
        .unwrap();
    // Not a chunk's corner; past the last column; where the first chunk is.
    for column in [1, 6, 0] {
        let mut bytes = whole.clone();
        bytes[at..at + 32].copy_from_slice(&key(column));
        let name = format!("baryon-hdf5-chunk-{column}-{}.h5", std::process::id());
        let path = std::env::temp_dir().join(name);
        std::fs::write(&path, bytes).unwrap();
        // An absolute path stands for itself when it is joined to the fixtures' directory.
        let failure =
            read(path.to_str().unwrap(), "deflated", &mut |_| Ok(vec![0; 64])).unwrap_err();
        std::fs::remove_file(&path).unwrap();
        assert_eq!(failure.kind, ErrorKind::InvalidData);
        assert_eq!(
            failure.strerror,
            "the HDF5 file has a chunk where the dataset has none, in the HDF5 dataset deflated"
        );
    }
}
