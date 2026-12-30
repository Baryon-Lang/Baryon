//! The links of a group: the names it gives its members and the addresses of their object
//! headers.
//!
//! An older group, the kind h5py writes by default, has a symbol table message naming a
//! version 1 B-tree, whose leaves are symbol table nodes (`SNOD`) of entries, and a local heap
//! (`HEAP`) that holds the entries' names. A newer group keeps its links as link messages in
//! its own header, or, past eight links, in a fractal heap indexed by a version 2 B-tree, which
//! [`super::dense`] reads.

use super::cursor::{Failure, Source, UNDEFINED, Visited, name};
use super::dense;
use super::header::Message;
use super::messages::{LINK, LINK_INFO, SYMBOL_TABLE, dense as dense_info, link};

/// Where a link leads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Target {
    /// A hard link: the address of the member's object header.
    Hard(u64),
    /// A soft link: the path it names, followed when a path through it is looked up, and
    /// dangling when nothing is there.
    Soft(String),
    /// An external link, to an object of another file, which the reader does not open.
    External,
}

/// A link: the member's name and where it leads.
pub(super) type Link = (String, Target);

/// The links of the group whose header holds `messages`, in name order for an older group
/// and in the file's order for a newer one.
///
/// # Errors
///
/// A damaged B-tree, heap or link is reported.
pub(super) fn links(source: &mut Source, messages: &[Message]) -> Result<Vec<Link>, Failure> {
    if let Some(table) = messages.iter().find(|message| message.kind == SYMBOL_TABLE) {
        let mut cursor = source.cursor(&table.data);
        let tree = cursor.address()?;
        let heap = cursor.address()?;
        let names = local_heap(source, heap)?;
        let mut found = Vec::new();
        symbols(
            source,
            tree,
            &names,
            &mut found,
            (0, &mut Visited::default()),
        )?;
        return Ok(found);
    }
    let mut found = messages
        .iter()
        .filter(|message| message.kind == LINK)
        .map(|message| link(source, &message.data))
        .collect::<Result<Vec<_>, _>>()?;
    if let Some(info) = messages.iter().find(|message| message.kind == LINK_INFO) {
        let (heap, index) = dense_info(source, &info.data, true)?;
        if heap != UNDEFINED {
            for record in dense::records(source, heap, index, true)? {
                found.push(link(source, &record)?);
            }
        }
    }
    Ok(found)
}

/// The data segment of the local heap at `address`.
fn local_heap(source: &mut Source, address: u64) -> Result<Vec<u8>, Failure> {
    let size = 8 + 2 * u64::from(source.lengths) + u64::from(source.offsets);
    let bytes = source.bytes(address, size)?;
    let mut cursor = source.cursor(&bytes);
    cursor.signature(*b"HEAP", "local heap")?;
    cursor.skip(4)?;
    let length = cursor.length()?;
    cursor.length()?;
    let data = cursor.address()?;
    source.bytes(data, length)
}

/// Adds the entries under the group B-tree node at `address` to `found`, `depth` nodes
/// below the root, naming each from `names`. `visited` holds the nodes and symbol table nodes
/// read so far, each of which may be read once.
fn symbols(
    source: &mut Source,
    address: u64,
    names: &[u8],
    found: &mut Vec<Link>,
    (depth, visited): (usize, &mut Visited),
) -> Result<(), Failure> {
    visited.first(address, "B-tree node")?;
    let (level, children) = node(source, address, None, depth)?;
    for child in children {
        if level > 0 {
            symbols(source, child.address, names, found, (depth + 1, visited))?;
        } else {
            visited.first(child.address, "symbol table node")?;
            entries(source, child.address, names, found)?;
        }
    }
    Ok(())
}

/// Adds the entries of the symbol table node at `address` to `found`.
fn entries(
    source: &mut Source,
    address: u64,
    names: &[u8],
    found: &mut Vec<Link>,
) -> Result<(), Failure> {
    let head = source.bytes(address, 8)?;
    let mut cursor = source.cursor(&head);
    cursor.signature(*b"SNOD", "symbol table node")?;
    cursor.skip(2)?;
    let count = u64::from(cursor.u16()?);
    // An entry's link name offset has the size of lengths, not of offsets (roadmap 1.9.1417).
    let entry = u64::from(source.lengths) + u64::from(source.offsets) + 24;
    let bytes = source.bytes(address.saturating_add(8), count * entry)?;
    let mut cursor = source.cursor(&bytes);
    for _ in 0..count {
        let offset = cursor.length()?;
        let header = cursor.address()?;
        // The cache type, 2 for a soft link, whose scratch pad starts with the offset of the
        // path it names in the same heap.
        let cache = cursor.u32()?;
        cursor.skip(4)?;
        let value = cursor.u32()?;
        cursor.skip(12)?;
        let target = if cache == 2 {
            Target::Soft(name(heap_text(names, u64::from(value))?)?)
        } else {
            Target::Hard(header)
        };
        found.push((name(heap_text(names, offset)?)?, target));
    }
    Ok(())
}

/// The bytes from `offset` to the end of a local heap's data `names`, where a name starts.
fn heap_text(names: &[u8], offset: u64) -> Result<&[u8], Failure> {
    usize::try_from(offset)
        .ok()
        .filter(|&start| start < names.len())
        .map(|start| &names[start..])
        .ok_or_else(|| "the HDF5 file names a link outside its local heap".to_owned())
}

/// A child of a version 1 B-tree node: its address, and the key before it, whose bytes are a
/// chunk's size, filter mask and offsets in a chunk B-tree.
pub(super) struct Child {
    /// The address of the child node, or of the chunk.
    pub(super) address: u64,
    /// The key before it.
    pub(super) key: Vec<u8>,
}

/// The level and children of the version 1 B-tree node at `address`, `depth` nodes below the
/// root. A chunk index's keys are `chunk_key` bytes each; a group's, `None`, are a length each.
///
/// # Errors
///
/// A node of another type, a tree deeper than any file needs, or a node cut short is
/// damaged.
pub(super) fn node(
    source: &mut Source,
    address: u64,
    chunk_key: Option<u64>,
    depth: usize,
) -> Result<(u8, Vec<Child>), Failure> {
    if depth > 64 {
        return Err("the HDF5 file has a B-tree deeper than 64 levels".to_owned());
    }
    let head_size = 8 + 2 * u64::from(source.offsets);
    let head = source.bytes(address, head_size)?;
    let mut cursor = source.cursor(&head);
    cursor.signature(*b"TREE", "B-tree node")?;
    // The node's type: 0 for a group's, 1 for a chunk index's.
    if cursor.u8()? != u8::from(chunk_key.is_some()) {
        return Err(
            "the HDF5 file has a B-tree node of another type than its place asks for".to_owned(),
        );
    }
    let level = cursor.u8()?;
    let count = u64::from(cursor.u16()?);
    let key = chunk_key.unwrap_or(u64::from(source.lengths));
    let size = (count + 1) * key + count * u64::from(source.offsets);
    let bytes = source.bytes(address.saturating_add(head_size), size)?;
    let mut cursor = source.cursor(&bytes);
    let mut children = Vec::new();
    for _ in 0..count {
        let key = cursor
            .take(usize::try_from(key).unwrap_or(usize::MAX))?
            .to_vec();
        let address = cursor.address()?;
        children.push(Child { address, key });
    }
    Ok((level, children))
}
