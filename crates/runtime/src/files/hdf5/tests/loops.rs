//! Files whose structures point back at themselves, or share a node between two parents, as
//! Neon built them: each is refused as damaged instead of being read for ever (roadmap 1.9.997,
//! 1.9.998 and 1.9.919; issues #1247, #1248 and #1264). The files are built here byte by byte,
//! with the format's checksums, much smaller than Neon's, since the first repeated node is
//! enough to refuse.

use super::super::{cursor, read_file};
use crate::files::ErrorKind;

/// The undefined address.
const UNDEFINED: u64 = u64::MAX;

/// The little-endian bytes of each value, at the width beside it.
pub(super) fn packed(values: &[(u64, usize)]) -> Vec<u8> {
    values
        .iter()
        .flat_map(|&(value, width)| value.to_le_bytes()[..width].to_vec())
        .collect()
}

/// `bytes` followed by their checksum.
pub(super) fn summed(mut bytes: Vec<u8>) -> Vec<u8> {
    let sum = cursor::checksum(&bytes);
    bytes.extend_from_slice(&sum.to_le_bytes());
    bytes
}

/// A version 2 superblock, 48 bytes, for a file `end` bytes long whose root group's header is
/// at `root`.
pub(super) fn superblock(root: u64, end: u64) -> Vec<u8> {
    let mut bytes = b"\x89HDF\r\n\x1a\n\x02\x08\x08\x00".to_vec();
    bytes.extend(packed(&[(0, 8), (UNDEFINED, 8), (end, 8), (root, 8)]));
    summed(bytes)
}

/// A version 2 object header holding `messages`, each a type and its bytes.
pub(super) fn header(messages: &[(u8, Vec<u8>)]) -> Vec<u8> {
    let body: Vec<u8> = messages
        .iter()
        .flat_map(|(kind, data)| {
            let mut message = packed(&[(u64::from(*kind), 1), (data.len() as u64, 2), (0, 1)]);
            message.extend_from_slice(data);
            message
        })
        .collect();
    let mut bytes = b"OHDR\x02\x00".to_vec();
    bytes.push(u8::try_from(body.len()).unwrap());
    bytes.extend(body);
    summed(bytes)
}

/// The failure message of reading the file `bytes`, named after `name`.
pub(super) fn refused(name: &str, bytes: &[u8]) -> String {
    let path = std::env::temp_dir().join(format!("baryon-hdf5-{name}-{}.h5", std::process::id()));
    std::fs::write(&path, bytes).unwrap();
    let failure = read_file(path.to_str().unwrap()).unwrap_err();
    std::fs::remove_file(&path).unwrap();
    assert_eq!(failure.kind, ErrorKind::InvalidData, "{}", failure.strerror);
    failure.strerror
}

#[test]
fn a_header_continuation_that_names_itself_is_refused() {
    // The root header continues in a block that continues in itself.
    let size = 28;
    let first = header(&[(0x10, packed(&[(0, 8), (0, 8)]))]);
    let block = 48 + first.len() as u64;
    let root = header(&[(0x10, packed(&[(block, 8), (size, 8)]))]);
    let mut continuation = b"OCHK".to_vec();
    continuation.extend(packed(&[(0x10, 1), (16, 2), (0, 1), (block, 8), (size, 8)]));
    let continuation = summed(continuation);
    let end = block + continuation.len() as u64;
    let mut file = superblock(48, end);
    file.extend(root);
    file.extend(continuation);
    assert_eq!(
        refused("continuation-loop", &file),
        format!(
            "the HDF5 file has an object header that continues at {block} twice, in the HDF5 \
             object /"
        )
    );
}

#[test]
fn a_group_b_tree_node_with_two_parents_is_refused() {
    // A group whose version 1 B-tree has two levels: the root points twice to one leaf, which
    // points to one symbol table node.
    let root_header = header(&[(0x11, packed(&[(0, 8), (0, 8)]))]);
    let heap_at = 48 + root_header.len() as u64;
    let mut heap = b"HEAP\x00\x00\x00\x00".to_vec();
    heap.extend(packed(&[(8, 8), (8, 8), (heap_at + 32, 8)]));
    heap.extend_from_slice(b"x\x00\x00\x00\x00\x00\x00\x00");
    let table_at = heap_at + heap.len() as u64;
    let mut table = b"SNOD\x01\x00".to_vec();
    // One entry: its name's offset in the heap, its header, its cache type and 20 bytes more.
    table.extend(packed(&[(1, 2), (0, 8), (48, 8), (0, 4), (0, 4)]));
    table.extend(vec![0; 16]);
    let trees_at = table_at + table.len() as u64;
    let mut trees = Vec::new();
    for (level, child) in [(0, table_at), (1, trees_at)] {
        trees.extend_from_slice(b"TREE\x00");
        trees.extend(packed(&[
            (level, 1),
            (level + 1, 2),
            (UNDEFINED, 8),
            (UNDEFINED, 8),
        ]));
        for _ in 0..=level {
            trees.extend(packed(&[(0, 8), (child, 8)]));
        }
        trees.extend(packed(&[(0, 8)]));
    }
    let root_tree = trees_at + 48;
    let root = header(&[(0x11, packed(&[(root_tree, 8), (heap_at, 8)]))]);
    assert_eq!(root.len(), root_header.len());
    let mut file = superblock(48, trees_at + trees.len() as u64);
    file.extend(root);
    file.extend(heap);
    file.extend(table);
    file.extend(trees);
    assert_eq!(
        refused("group-tree-graph", &file),
        format!(
            "the HDF5 file has a B-tree node at {trees_at} that two nodes point to, in the HDF5 \
             object /"
        )
    );
}

#[test]
fn a_version_two_b_tree_node_with_two_parents_is_refused() {
    // A group of the latest layout whose name index, a version 2 B-tree of 256-byte nodes and
    // 12-byte records, has a root one level up that points three times to one leaf.
    let (node_size, record) = (256_usize, 12_usize);
    let mut file = vec![0_u8; 48];
    let mut heap = b"FRHP\x00".to_vec();
    heap.extend(packed(&[(8, 2), (0, 2), (0, 1), (64, 4)]));
    heap.extend(packed(&[(0, 8), (UNDEFINED, 8), (0, 8), (UNDEFINED, 8)]));
    heap.extend(vec![0; 64]);
    heap.extend(packed(&[
        (1, 2),
        (64, 8),
        (64, 8),
        (16, 2),
        (0, 2),
        (UNDEFINED, 8),
        (0, 2),
    ]));
    let heap_at = file.len() as u64;
    file.extend(summed(heap));
    let leaf_at = file.len() as u64;
    let mut leaf = b"BTLF\x00\x05".to_vec();
    leaf.extend(vec![0; 2 * record]);
    let mut leaf = summed(leaf);
    leaf.resize(node_size, 0);
    file.extend(leaf);
    let root_at = file.len() as u64;
    let mut root = b"BTIN\x00\x05".to_vec();
    root.extend(vec![0; 2 * record]);
    for _ in 0..3 {
        root.extend(packed(&[(leaf_at, 8), (2, 1)]));
    }
    let mut root = summed(root);
    root.resize(node_size, 0);
    file.extend(root);
    let tree_at = file.len() as u64;
    let mut tree = b"BTHD\x00\x05".to_vec();
    tree.extend(packed(&[
        (node_size as u64, 4),
        (record as u64, 2),
        (1, 2),
        (100, 1),
        (40, 1),
    ]));
    tree.extend(packed(&[(root_at, 8), (2, 2), (2, 8)]));
    file.extend(summed(tree));
    let header_at = file.len() as u64;
    file.extend(header(&[(
        2,
        packed(&[(0, 2), (heap_at, 8), (tree_at, 8)]),
    )]));
    let end = file.len() as u64;
    file.splice(..48, superblock(header_at, end));
    assert_eq!(
        refused("name-index-graph", &file),
        format!(
            "the HDF5 file has a B-tree node at {leaf_at} that two nodes point to, in the HDF5 \
             object /"
        )
    );
}

/// A file whose root holds the group `g`, which holds another, `depth` of them in all.
fn nested(depth: u64) -> Vec<u8> {
    let link = |address| {
        let mut message = vec![1, 0, 1, b'g'];
        message.extend(packed(&[(address, 8)]));
        header(&[(0x06, message)])
    };
    let size = link(0).len() as u64;
    let mut last = header(&[]);
    last.extend([0; 512]);
    let mut file = superblock(48, 48 + depth * size + last.len() as u64);
    for group in 1..=depth {
        file.extend(link(48 + group * size));
    }
    file.extend(last);
    file
}

#[test]
fn groups_nested_thousands_deep_are_refused() {
    // Neon's file (roadmap 1.9.1341, issue #1909): 20,000 groups, each in the one before, used up
    // the stack. As many as a file may nest are read.
    assert_eq!(
        refused("deep", &nested(20_000)),
        "the HDF5 file nests groups more than 512 deep"
    );
    let path = std::env::temp_dir().join(format!("baryon-hdf5-nested-{}.h5", std::process::id()));
    std::fs::write(&path, nested(512)).unwrap();
    let file = read_file(path.to_str().unwrap()).unwrap();
    std::fs::remove_file(&path).unwrap();
    assert_eq!(file.objects.len(), 513);
}
