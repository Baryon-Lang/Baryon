//! Tests of reading HDF5 files, against the files h5py 3.16 (HDF5 2.0) wrote in the driver's
//! `tests/fixtures/hdf5`, whose `README.md` holds the script: `earliest.h5` in h5py's default
//! layout, and `latest.h5` with the same objects in the layout `libver="latest"` writes.

use super::values::Inflate;
use super::*;
use crate::files::fits::Pixel;
use crate::files::netcdf::{Item, SubscriptFailure};

mod chunks;
mod kinds;
mod loops;
mod superblock;
mod widths;

/// The path of the fixture `name`, or `name` itself when it is an absolute path.
fn fixture(name: &str) -> String {
    let fixtures = concat!(env!("CARGO_MANIFEST_DIR"), "/../driver/tests/fixtures/hdf5");
    let path = std::path::Path::new(fixtures).join(name);
    path.display().to_string()
}

/// The values of the dataset `name` of the fixture `file`, read as `f64`s, the chunks inflated
/// by `inflate`.
fn read(file: &str, name: &str, inflate: &mut Inflate<'_>) -> Result<Vec<f64>, OsFailure> {
    pick(file, (name, &[]), inflate).map_err(|failure| match failure {
        SubscriptFailure::Os(failure) => failure,
        SubscriptFailure::Index(message) | SubscriptFailure::Value(message) => {
            panic!("{message}")
        }
    })
}

/// The values `items` pick of the dataset `name` of the fixture `file`, read as `f64`s, the
/// chunks inflated by `inflate`.
fn pick(
    file: &str,
    (name, items): (&str, &[Item]),
    inflate: &mut Inflate<'_>,
) -> Result<Vec<f64>, SubscriptFailure> {
    let path = fixture(file);
    let hdf5 = read_file(&path)?;
    let object = hdf5.find(name).unwrap();
    let dataset = object.dataset.as_ref().unwrap();
    let axes = selection::select(items, &dataset.shape)?;
    let count = usize::try_from(selection::shape(&axes).iter().product::<u64>()).unwrap();
    let mut memory = vec![0_u8; count * 8];
    read_dataset(
        &path,
        &hdf5,
        (name, dataset, items),
        Pixel::F64,
        &mut memory,
        inflate,
    )?;
    Ok(memory
        .chunks_exact(8)
        .map(|bytes| f64::from_ne_bytes(bytes.try_into().unwrap()))
        .collect())
}

/// An inflater for datasets that are not deflated.
fn never(_: &[u8]) -> Result<Vec<u8>, String> {
    Err("not deflated".to_owned())
}

/// `0, 1, ..., count - 1`, each times `scale`, as `f64`s.
fn steps(count: u32, scale: f64) -> Vec<f64> {
    (0..count).map(|value| f64::from(value) * scale).collect()
}

#[test]
fn both_layouts_describe_the_same_objects() {
    let earliest = describe(&read_file(&fixture("earliest.h5")).unwrap());
    let latest = describe(&read_file(&fixture("latest.h5")).unwrap());
    assert_eq!(earliest, latest);
    let attributes: Vec<String> = (0..10)
        .map(|index| format!("A\t/many\tint\t\ta{index}\t{}", index * 3 - 5))
        .collect();
    let mut expected = vec![
        "G\t/",
        "A\t/\tstr\t\ttitle\ttest run",
        "A\t/\tint\t\tversion\t3",
        "A\t/\tfloat\t2\tweights\t0.5\t1.25",
        "D\t/big\t>i2\t3",
        "D\t/compact\t<i2\t4",
        "D\t/count\t<i4\t3",
        "D\t/deflated\t<f8\t6,5",
        "D\t/grow\t<i8\t10",
        "D\t/grow2\t|u1\t3,4",
        "D\t/long\t<i2\t400",
        "D\t/many\t<f4\t",
    ];
    expected.extend(attributes.iter().map(String::as_str));
    expected.extend([
        "D\t/plain\t<f8\t6,5",
        "G\t/run1",
        "D\t/run1/temp\t<f4\t2,3,4",
        "A\t/run1/temp\tstr\t\tunits\tK",
        "D\t/scalar\t<f8\t",
        "D\t/shuffled\t<f8\t6,5",
        "D\t/single\t<f8\t6,5",
    ]);
    assert_eq!(earliest, expected);
}

#[test]
fn every_layout_and_chunk_index_reads_its_values() {
    let grid = steps(30, 0.5);
    let cases: [(&str, Vec<f64>); 10] = [
        (
            "run1/temp",
            steps(24, 1.0).iter().map(|value| value + 270.5).collect(),
        ),
        ("count", vec![7.0, -8.0, 9.0]),
        ("big", vec![1.0, -2.0, 300.0]),
        ("scalar", vec![2.5]),
        ("compact", vec![1.0, 2.0, 3.0, 4.0]),
        ("plain", grid.clone()),
        ("shuffled", grid),
        ("grow2", steps(12, 1.0)),
        ("long", steps(400, 1.0)),
        ("many", vec![1.5]),
    ];
    for file in ["earliest.h5", "latest.h5"] {
        for (name, values) in &cases {
            assert_eq!(
                &read(file, name, &mut never).unwrap(),
                values,
                "{file} {name}"
            );
        }
    }
}

#[test]
fn deflated_chunks_are_handed_to_the_inflater() {
    for file in ["earliest.h5", "latest.h5"] {
        // `deflated` is 6 by 5 in chunks of 4 by 2: six chunks, each a zlib stream.
        let mut streams = 0;
        let mut inflate = |bytes: &[u8]| {
            assert_eq!(bytes[0], 0x78, "{file}");
            streams += 1;
            Err("stopped".to_owned())
        };
        let failure = read(file, "deflated", &mut inflate).unwrap_err();
        assert_eq!(failure.kind, ErrorKind::InvalidData);
        assert_eq!(failure.strerror, "stopped, in the HDF5 dataset deflated");
        assert_eq!(streams, 1, "{file}");
    }
}

#[test]
fn an_array_that_cannot_hold_the_values_is_refused() {
    let path = fixture("latest.h5");
    let hdf5 = read_file(&path).unwrap();
    let dataset = hdf5.find("/count").unwrap().dataset.as_ref().unwrap();
    let mut memory = vec![0_u8; 3 * 2];
    let failure = read_dataset(
        &path,
        &hdf5,
        ("count", dataset, &[]),
        Pixel::I16,
        &mut memory,
        &mut never,
    )
    .unwrap_err();
    let SubscriptFailure::Os(failure) = failure else {
        panic!("not an OSError");
    };
    assert_eq!(
        failure.strerror,
        "the HDF5 dataset count holds <i4, which does not read as `i16`"
    );
}

#[test]
fn a_file_that_is_not_hdf5_is_refused() {
    let path = format!(
        "{}/../driver/tests/fixtures/netcdf/classic.nc",
        env!("CARGO_MANIFEST_DIR")
    );
    let failure = read_file(&path).unwrap_err();
    assert_eq!(failure.kind, ErrorKind::InvalidData);
    assert_eq!(failure.strerror, "the file is not an HDF5 file");
}

#[test]
fn the_checksum_is_lookup3() {
    // `hashlittle("", 0)` and `hashlittle("Four score and seven years ago", 0)`, from the
    // comments of Bob Jenkins's `lookup3.c`.
    assert_eq!(cursor::checksum(b""), 0xdead_beef);
    assert_eq!(
        cursor::checksum(b"Four score and seven years ago"),
        0x1777_0551
    );
}

#[test]
fn a_subscript_reads_only_the_values_it_picks() {
    let slice = |start, stop, stride| Item::Slice {
        start,
        stop,
        stride,
    };
    for file in ["earliest.h5", "latest.h5"] {
        // `run1/temp[1, ::2, 1:3]`: rows 0 and 2 of the second block, columns 1 and 2.
        let items = [
            Item::Index(1),
            slice(None, None, Some(2)),
            slice(Some(1), Some(3), None),
        ];
        let values = pick(file, ("run1/temp", &items), &mut never).unwrap();
        assert_eq!(values, [283.5, 284.5, 291.5, 292.5], "{file}");
        // `long[-3:]`, the last three of 400 values in chunks of 1: an extensible array or a
        // B-tree read only where it holds them.
        let items = [slice(Some(-3), None, None)];
        let values = pick(file, ("long", &items), &mut never).unwrap();
        assert_eq!(values, [397.0, 398.0, 399.0], "{file}");
        // `deflated[5, ::3]` lies in the two chunks that start at row 4 and columns 0 and 2.
        let mut streams = Vec::new();
        let path = fixture(file);
        let hdf5 = read_file(&path).unwrap();
        let dataset = hdf5.find("deflated").unwrap().dataset.as_ref().unwrap();
        let items = [Item::Index(5), slice(None, None, Some(3))];
        for chunk in deflated_chunks(&path, &hdf5, ("deflated", dataset, &items)).unwrap() {
            // A chunk of 4 by 2 `f64` values inflates to 64 bytes, with some to spare for filters.
            assert_eq!(chunk.most, 64 + 65, "{file}");
            streams.push(chunk.address);
        }
        assert_eq!(streams.len(), 2, "{file}");
        // A subscript that picks nothing raises as h5py does.
        let failure = pick(file, ("count", &[Item::Index(3)]), &mut never).unwrap_err();
        assert!(
            matches!(&failure, SubscriptFailure::Index(message)
                if message == "Index (3) out of range for (0-2)"),
            "{file}: {failure:?}"
        );
    }
}

#[test]
fn a_datatype_of_no_bytes_is_refused() {
    // An integer datatype message, version 1, whose size field a damaged file left at 0: its
    // values would have no width to step by.
    let message = [0x10, 0, 0, 0, 0, 0, 0, 0];
    assert_eq!(
        messages::datatype(&message).unwrap_err(),
        "the HDF5 file has a datatype of 0 bytes"
    );
    // An integer of 3 bytes is no array type's; it reads as no number.
    let message = [0x10, 0, 0, 0, 3, 0, 0, 0];
    assert_eq!(
        messages::datatype(&message).unwrap().name(),
        Datatype::Other { class: 0, size: 3 }.name()
    );
}

#[test]
fn a_file_of_only_the_signature_is_refused() {
    // The eight bytes of the signature and nothing after: the version byte that follows is
    // missing, which must be an error, not a panic across the C boundary (roadmap 1.9.116,
    // Neon's 1.9.966).
    let path =
        std::env::temp_dir().join(format!("baryon-hdf5-signature-{}.h5", std::process::id()));
    std::fs::write(&path, b"\x89HDF\r\n\x1a\n").unwrap();
    let failure = read_file(path.to_str().unwrap()).unwrap_err();
    std::fs::remove_file(&path).unwrap();
    assert_eq!(failure.kind, ErrorKind::InvalidData);
    assert_eq!(failure.strerror, "the HDF5 file ends inside its superblock");
}

#[test]
fn a_damaged_shape_is_refused_before_memory_is_asked_for() {
    // `run1/temp` of `earliest.h5` is contiguous, of shape (2, 3, 4), its dataspace's lengths
    // followed by the same largest lengths. A damaged first length of 2**40 would have a read
    // ask for trillions of bytes and end the program (roadmap 1.9.107).
    let fixture = std::fs::read(fixture("earliest.h5")).unwrap();
    let lengths: Vec<u8> = [2_u64, 3, 4].iter().flat_map(|n| n.to_le_bytes()).collect();
    let at = fixture
        .windows(lengths.len())
        .position(|window| window == lengths)
        .unwrap();
    let huge = (1_u64 << 40).to_le_bytes();
    // `copies` of the lengths changed, the first `axes` lengths of each.
    let refused = |copies: usize, axes: usize| {
        let mut bytes = fixture.clone();
        for copy in 0..copies {
            for axis in 0..axes {
                let start = at + copy * lengths.len() + 8 * axis;
                bytes[start..start + 8].copy_from_slice(&huge);
            }
        }
        let path = std::env::temp_dir().join(format!(
            "baryon-hdf5-damaged-{copies}-{axes}-{}.h5",
            std::process::id()
        ));
        std::fs::write(&path, bytes).unwrap();
        let failure = read_file(path.to_str().unwrap()).unwrap_err();
        std::fs::remove_file(&path).unwrap();
        assert_eq!(failure.kind, ErrorKind::InvalidData);
        failure.strerror
    };
    assert_eq!(
        refused(1, 1),
        "the dataset is larger than its largest shape, so the file is damaged, in the HDF5 \
         object /run1/temp"
    );
    assert_eq!(
        refused(2, 1),
        "the dataset needs more bytes than the file holds for it, so the file is damaged, in the \
         HDF5 object /run1/temp"
    );
    // Three lengths of 2**40 count 2**120 values, which `dset.size` cannot hold (roadmap
    // 1.9.137, Neon's 1.9.978).
    assert_eq!(
        refused(2, 3),
        "the dataset holds more values than an int counts, so the file is damaged, in the HDF5 \
         object /run1/temp"
    );
}

#[test]
fn every_path_a_hard_link_gives_lists_the_object() {
    // `links.h5` reaches the dataset `a` by hard, soft and cyclic links, and has two soft links
    // HDF5 cannot follow and an external link (roadmap 1.9.132 and 1.9.133, Neon's 1.9.606 and
    // 1.9.607). A soft link is listed with the path it names and followed when a path through
    // it is looked up (roadmap 1.9.253).
    let file = read_file(&fixture("links.h5")).unwrap();
    let paths: Vec<&str> = file
        .objects
        .iter()
        .map(|object| object.path.as_str())
        .collect();
    assert_eq!(paths, ["/", "/a", "/g", "/g/a2"]);
    assert!(file.objects[3].dataset.is_some());
    assert_eq!(file.dangling, [("/outside".to_owned(), "can't open file")]);
    assert_eq!(SOFT_IN_LINKS, soft(&file));
    assert_eq!(file.aliases, [("/g/back".to_owned(), "/".to_owned())]);
    let lines = describe(&file);
    assert!(lines.contains(&"H\t/g/back\t/".to_owned()));
    assert!(lines.contains(&"S\t/s\t/g".to_owned()), "{lines:?}");
    assert!(lines.contains(&"L\t/outside\tcan't open file".to_owned()));
    assert!(
        file.find("s/a2")
            .is_some_and(|object| object.dataset.is_some())
    );
    assert_eq!(file.find("s/back/a"), file.find("a"));
    assert!(file.find("nowhere").is_none());
}

/// The soft links of `links.h5`, as [`soft`] writes them.
const SOFT_IN_LINKS: &[(&str, &str)] = &[("/g/sa", "/g/../a"), ("/nowhere", "/nope"), ("/s", "/g")];

/// The soft links of `file`, each its path and the path it names.
fn soft(file: &Hdf5) -> Vec<(&str, &str)> {
    file.soft
        .iter()
        .map(|(link, target)| (link.as_str(), target.as_str()))
        .collect()
}

#[test]
fn a_soft_link_is_followed_through_other_soft_links() {
    // `chains.h5` has soft links to a soft link (`chain1` to `chain2` to `soft` to `g/x`),
    // through one (`deep` to `softg/y`, where `softg` is `g/h`), to a path with `.` and an empty
    // part, and a cycle (`c1` and `c2`), which cannot be opened (roadmap 1.9.222).
    let file = read_file(&fixture("chains.h5")).unwrap();
    let paths: Vec<&str> = file
        .objects
        .iter()
        .map(|object| object.path.as_str())
        .collect();
    assert_eq!(paths, ["/", "/g", "/g/h", "/g/h/y", "/g/x"]);
    let shape = |path: &str| {
        file.find(path)
            .and_then(|object| object.dataset.as_ref())
            .map(|dataset| dataset.shape.clone())
    };
    assert_eq!(shape("chain1"), Some(vec![2]));
    assert_eq!(shape("deep"), Some(vec![3]));
    assert_eq!(shape("dotted"), Some(vec![3]));
    assert_eq!(shape("softg/y"), Some(vec![3]));
    assert!(file.find("c1").is_none() && file.find("c2").is_none());
    assert!(file.dangling.is_empty());
}

#[test]
fn chunks_whose_bytes_wrap_are_refused() {
    // The first dataset chunked 4 by 2 of `f8` in `earliest.h5`, its chunk made 2**24 by 2**24:
    // 2**51 bytes, past the 4 GiB HDF5 allows a chunk, whose offsets would wrap in a release
    // build and read other values (roadmap 1.9.136, Neon's 1.9.979).
    let mut bytes = std::fs::read(fixture("earliest.h5")).unwrap();
    let chunk = [4, 0, 0, 0, 2, 0, 0, 0, 8, 0, 0, 0];
    let at = bytes
        .windows(chunk.len())
        .position(|window| window == chunk)
        .unwrap();
    bytes[at..at + 8].copy_from_slice(&[0, 0, 0, 1, 0, 0, 0, 1]);
    let path = std::env::temp_dir().join(format!("baryon-hdf5-chunk-{}.h5", std::process::id()));
    std::fs::write(&path, bytes).unwrap();
    let failure = read_file(path.to_str().unwrap()).unwrap_err();
    std::fs::remove_file(&path).unwrap();
    assert!(
        failure.strerror.starts_with(
            "the dataset's chunks are not of a shape HDF5 writes, so the file is damaged"
        ),
        "{}",
        failure.strerror
    );
}

#[test]
fn a_paged_fixed_array_of_chunks_is_read() {
    // `paged.h5` was written with `libver="latest"`, so its datasets of more than 1,024 chunks
    // keep their chunks in a paged fixed array; `gaps` was written in its first and last pages
    // only, so its middle page was never written (roadmap 1.9.256).
    let full = read("paged.h5", "full", &mut never).unwrap();
    assert_eq!(full.len(), 1100);
    assert_eq!(full, (0_u16..1100).map(f64::from).collect::<Vec<_>>());
    let gaps = read("paged.h5", "gaps", &mut never).unwrap();
    assert_eq!(gaps.len(), 2100);
    assert_eq!(gaps[..4], [5.0, 6.0, 7.0, -1.0]);
    assert_eq!(gaps[2097..], [-1.0, 8.0, 9.0]);
    assert_eq!(gaps.iter().filter(|&&value| value < 0.0).count(), 2095);
}

#[test]
fn a_version_two_header_whose_size_wraps_is_refused() {
    // Neon's 78-byte file (roadmap 1.9.1186, issue #1634): a superblock of version 2 whose root
    // is a version 2 object header with times, an 8-byte size field and a size of 2**64 - 22,
    // so `size + 4` wrapped to 12 bytes in a release build. A checksum of the first 8 bytes,
    // placed in those 12, passed, and slicing the header's body past them panicked.
    for (flags, sum_at) in [(0x23_u8, 8), (0x33, 12)] {
        let mut header = vec![0_u8; 30];
        header[..4].copy_from_slice(b"OHDR");
        header[4] = 2;
        header[5] = flags;
        let sum = cursor::checksum(&header[..sum_at]);
        header[sum_at..sum_at + 4].copy_from_slice(&sum.to_le_bytes());
        let start = if flags & 0x10 != 0 { 26 } else { 22 };
        header.resize(start + 8, 0);
        header[start..start + 8].copy_from_slice(&(u64::MAX - 21).to_le_bytes());
        let mut file = b"\x89HDF\r\n\x1a\n\x02\x08\x08\x00".to_vec();
        for address in [0, u64::MAX, 48 + header.len() as u64, 48] {
            file.extend_from_slice(&address.to_le_bytes());
        }
        let sum = cursor::checksum(&file);
        file.extend_from_slice(&sum.to_le_bytes());
        file.extend_from_slice(&header);
        let path = std::env::temp_dir().join(format!(
            "baryon-hdf5-wrap-{flags}-{}.h5",
            std::process::id()
        ));
        std::fs::write(&path, file).unwrap();
        let failure = read_file(path.to_str().unwrap()).unwrap_err();
        std::fs::remove_file(&path).unwrap();
        assert_eq!(failure.kind, ErrorKind::InvalidData, "{}", failure.strerror);
    }
}

#[test]
fn a_compact_dataset_shorter_than_its_shape_is_refused() {
    // `compact` of `earliest.h5` keeps its four `i2`s, 1 to 4, in its header, after a
    // dataspace of length 4, largest length 4. Lengths of 5 ask for 10 bytes of the 8 there:
    // the two missing read as zeros, and a length of 10**11 asked for 800 GB (roadmap 1.9.869,
    // Neon's issue #1322).
    let fixture = std::fs::read(fixture("earliest.h5")).unwrap();
    let values: Vec<u8> = [1_i16, 2, 3, 4]
        .iter()
        .flat_map(|n| n.to_le_bytes())
        .collect();
    let stored = fixture
        .windows(8)
        .position(|window| window == values)
        .unwrap();
    let lengths: Vec<u8> = [4_u64, 4].iter().flat_map(|n| n.to_le_bytes()).collect();
    let at = fixture[..stored]
        .windows(16)
        .rposition(|window| window == lengths)
        .unwrap();
    for length in [5_u64, 100_000_000_000] {
        let mut bytes = fixture.clone();
        bytes[at..at + 8].copy_from_slice(&length.to_le_bytes());
        bytes[at + 8..at + 16].copy_from_slice(&length.to_le_bytes());
        let path = std::env::temp_dir().join(format!(
            "baryon-hdf5-compact-{length}-{}.h5",
            std::process::id()
        ));
        std::fs::write(&path, bytes).unwrap();
        let failure = read_file(path.to_str().unwrap()).unwrap_err();
        std::fs::remove_file(&path).unwrap();
        assert_eq!(failure.kind, ErrorKind::InvalidData);
        assert_eq!(
            failure.strerror,
            "the dataset needs more bytes than its header holds for it, so the file is damaged, \
             in the HDF5 object /compact"
        );
    }
}
