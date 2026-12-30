//! The chunks of a chunked dataset: where each is stored, how many bytes it takes after its
//! filters, and which filters were skipped for it.
//!
//! h5py's default files index chunks with a version 1 B-tree whose keys hold each chunk's
//! position. Files written with `libver="latest"` choose the index by the dataset's shape: one
//! chunk alone, a fixed array when no dimension can grow, an extensible array when one can, and
//! a version 2 B-tree when several can. An array lists the chunks in order: the dimension that
//! can grow slowest, then the others in the dataset's order.

use super::cursor::{Cursor, Failure, Source, UNDEFINED, Visited, checked};
use super::groups::node;
use super::{Chunk, Index, btree2};
use std::collections::HashSet;

/// What the chunk index needs to know about the dataset.
pub(super) struct Grid<'a> {
    /// The dataset's shape.
    pub(super) shape: &'a [u64],
    /// The largest shape it may grow to, `u64::MAX` along a dimension without limit.
    pub(super) most: &'a [u64],
    /// The chunk's shape.
    pub(super) chunk: &'a [u64],
    /// The size of one element in bytes.
    pub(super) element: u64,
    /// Whether the dataset has filters, which changes how array entries are stored.
    pub(super) filtered: bool,
}

impl Grid<'_> {
    /// The bytes of one chunk before its filters.
    pub(super) fn chunk_bytes(&self) -> u64 {
        // The dataset's check at open keeps a chunk under 4 GiB; saturating all the same.
        self.chunk
            .iter()
            .fold(self.element, |bytes, &length| bytes.saturating_mul(length))
    }

    /// The number of chunks along each dimension of `shape`.
    fn counts(&self, shape: &[u64]) -> Vec<u64> {
        shape
            .iter()
            .zip(self.chunk)
            .map(|(&length, &chunk)| length.div_ceil(chunk.max(1)))
            .collect()
    }

    /// The position of the chunk at the `linear`th place of an array index, in elements, with
    /// the chunk counts `counts` and the dimension `first` taken slowest.
    pub(super) fn position(&self, mut linear: u64, counts: &[u64], first: usize) -> Vec<u64> {
        let mut order: Vec<usize> = (0..counts.len()).filter(|&axis| axis != first).collect();
        if first < counts.len() {
            order.insert(0, first);
        }
        let mut scaled = vec![0; counts.len()];
        for &axis in order.iter().skip(1).rev() {
            let count = counts[axis].max(1);
            scaled[axis] = linear % count;
            linear /= count;
        }
        if let Some(&axis) = order.first() {
            scaled[axis] = linear;
        }
        scaled
            .iter()
            .zip(self.chunk)
            // Saturating: a position past the dataset picks nothing, where a wrapped one would
            // pick the wrong values.
            .map(|(&at, &chunk)| at.saturating_mul(chunk))
            .collect()
    }
}

/// Every chunk the index `index` lists for a dataset of the grid `grid`; chunks never written
/// are left out, and read as the fill value.
///
/// # Errors
///
/// A damaged index, or an index stored as the reader does not read yet, is reported.
pub(super) fn chunks(
    source: &mut Source,
    index: &Index,
    grid: &Grid,
) -> Result<Vec<Chunk>, Failure> {
    let bytes = grid.chunk_bytes();
    // An index never allocated, as HDF5 leaves a dataset of no values or one never written,
    // has the undefined address whatever its kind: no chunks, so every value is the fill.
    let (Index::Tree(address)
    | Index::Single { address, .. }
    | Index::Implicit(address)
    | Index::Fixed(address)
    | Index::Extensible(address)
    | Index::Tree2(address)) = *index;
    if address == UNDEFINED {
        return Ok(Vec::new());
    }
    match *index {
        Index::Tree(address) => {
            let mut found = Vec::new();
            tree(
                source,
                address,
                grid,
                &mut found,
                (0, &mut Visited::default()),
            )?;
            placed(found, grid)
        }
        Index::Single { address, filtered } => {
            let (size, mask) = filtered.unwrap_or((bytes, 0));
            Ok(vec![Chunk {
                offset: vec![0; grid.shape.len()],
                address,
                size,
                mask,
            }])
        }
        Index::Implicit(address) => {
            let counts = grid.counts(grid.most);
            // Every chunk is stored, one after another, so they must all lie inside the file.
            let total = counts
                .iter()
                .try_fold(1_u64, |total, &count| total.checked_mul(count));
            let end = total
                .and_then(|total| total.checked_mul(bytes))
                .and_then(|size| size.checked_add(address));
            let Some(total) = total.filter(|_| end.is_some_and(|end| end <= source.end())) else {
                return Err("the HDF5 file ends inside a dataset's chunks".to_owned());
            };
            Ok((0..total)
                .map(|linear| Chunk {
                    offset: grid.position(linear, &counts, 0),
                    address: address + linear * bytes,
                    size: bytes,
                    mask: 0,
                })
                .collect())
        }
        Index::Fixed(address) => fixed(source, address, grid),
        Index::Extensible(address) => super::extensible::chunks(source, address, grid),
        Index::Tree2(address) => {
            let records = btree2::records(
                source,
                address,
                if grid.filtered {
                    btree2::FILTERED_CHUNKS
                } else {
                    btree2::CHUNKS
                },
            )?;
            let entry = |record: &Vec<u8>| -> Result<Chunk, Failure> {
                let mut cursor = source.cursor(record);
                let address = cursor.address()?;
                let (size, mask) = if grid.filtered {
                    let width = record
                        .len()
                        .checked_sub(usize::from(source.offsets) + 4 + 8 * grid.shape.len())
                        .ok_or_else(|| "the HDF5 file has a chunk record cut short".to_owned())?;
                    (cursor.sized(width)?, cursor.u32()?)
                } else {
                    (bytes, 0)
                };
                let offset = grid
                    .chunk
                    .iter()
                    .map(|&chunk| cursor.u64().map(|scaled| scaled.saturating_mul(chunk)))
                    .collect::<Result<_, _>>()?;
                Ok(Chunk {
                    offset,
                    address,
                    size,
                    mask,
                })
            };
            let found = records.iter().map(entry).collect::<Result<_, _>>()?;
            placed(found, grid)
        }
    }
}

/// `found`, the chunks of an index that stores each one's position, once checked that every
/// position is a chunk's corner inside the dataset and that no two are the same. HDF5 takes a
/// chunk out of the index when the dataset shrinks past it, so any other position is damage:
/// the chunk's values would go to the wrong place, and its own place read as the fill value,
/// with nothing said (roadmap 1.9.2196).
fn placed(found: Vec<Chunk>, grid: &Grid) -> Result<Vec<Chunk>, Failure> {
    let mut seen = HashSet::with_capacity(found.len());
    let corner = |offset: &[u64]| {
        offset
            .iter()
            .zip(grid.shape.iter().zip(grid.chunk))
            .all(|(&at, (&length, &chunk))| at < length && at.is_multiple_of(chunk.max(1)))
    };
    if found
        .iter()
        .all(|chunk| corner(&chunk.offset) && seen.insert(&chunk.offset))
    {
        return Ok(found);
    }
    Err("the HDF5 file has a chunk where the dataset has none".to_owned())
}

/// Adds the chunks under the version 1 B-tree node at `address` to `found`. `visited` holds
/// the nodes read so far, each of which may be read once.
fn tree(
    source: &mut Source,
    address: u64,
    grid: &Grid,
    found: &mut Vec<Chunk>,
    (depth, visited): (usize, &mut Visited),
) -> Result<(), Failure> {
    visited.first(address, "B-tree node")?;
    let rank = grid.shape.len();
    let key = 8 + 8 * (rank as u64 + 1);
    let (level, children) = node(source, address, Some(key), depth)?;
    for child in children {
        if level > 0 {
            tree(source, child.address, grid, found, (depth + 1, visited))?;
            continue;
        }
        let mut cursor = Cursor::plain(&child.key);
        let size = u64::from(cursor.u32()?);
        let mask = cursor.u32()?;
        let offset = (0..rank).map(|_| cursor.u64()).collect::<Result<_, _>>()?;
        // The offset inside an element, which is 0: a chunk holds whole elements.
        if cursor.u64()? != 0 {
            return Err("the HDF5 file has a chunk that starts inside an element".to_owned());
        }
        found.push(Chunk {
            offset,
            address: child.address,
            size,
            mask,
        });
    }
    Ok(())
}

/// The chunks of a fixed array index whose header is at `address`. Its data block holds one
/// entry per chunk, or, past `1 << page_bits` entries (1,024 by default), a bitmap of the pages
/// written, with the entries in pages of that many after the block, each page with its own
/// checksum; a page never written holds no chunk and is not read (roadmap 1.9.256).
fn fixed(source: &mut Source, address: u64, grid: &Grid) -> Result<Vec<Chunk>, Failure> {
    let offsets = u64::from(source.offsets);
    let size = 4 + 1 + 1 + 1 + 1 + u64::from(source.lengths) + offsets + 4;
    let header = source.bytes(address, size)?;
    checked(&header, "fixed array header")?;
    let mut cursor = source.cursor(&header);
    let class = u8::from(grid.filtered);
    cursor.structure(*b"FAHD", class, "fixed array header")?;
    let entry = u64::from(cursor.u8()?);
    let page_bits = cursor.u8()?;
    let count = cursor.length()?;
    let block = cursor.address()?;
    let too_large = || "the HDF5 file has a fixed array of chunks too large to hold".to_owned();
    let prefix = 4 + 1 + 1 + offsets;
    // A page of entries; the whole block when it is not paged.
    let per_page = if page_bits < 64 && count > 1 << page_bits {
        1 << page_bits
    } else {
        count
    };
    let pages = if per_page == count {
        0
    } else {
        count.div_ceil(per_page)
    };
    let inline = if pages == 0 { count } else { 0 };
    let size = inline
        .checked_mul(entry)
        .and_then(|size| size.checked_add(prefix + pages.div_ceil(8) + 4))
        .ok_or_else(too_large)?;
    let bytes = source.bytes(block, size)?;
    checked(&bytes, "fixed array data block")?;
    let mut cursor = source.cursor(&bytes);
    cursor.structure(*b"FADB", class, "fixed array data block")?;
    cursor.belongs(address, "fixed array data block")?;
    let counts = grid.counts(grid.most);
    let mut found = Vec::new();
    let mut add = |cursor: &mut Cursor<'_>, first: u64, entries: u64| -> Result<(), Failure> {
        for linear in first..first + entries {
            let (address, size, mask) = element(cursor, grid, entry)?;
            if address != UNDEFINED {
                found.push(Chunk {
                    offset: grid.position(linear, &counts, 0),
                    address,
                    size,
                    mask,
                });
            }
        }
        Ok(())
    };
    if pages == 0 {
        add(&mut cursor, 0, count)?;
        return Ok(found);
    }
    let bitmap = cursor.take(usize::try_from(pages.div_ceil(8)).map_err(|_| too_large())?)?;
    let mut at = block.checked_add(size).ok_or_else(too_large)?;
    for page in 0..pages {
        let first = page * per_page;
        let entries = per_page.min(count - first);
        let length = entries
            .checked_mul(entry)
            .and_then(|length| length.checked_add(4))
            .ok_or_else(too_large)?;
        // The bitmap's first bit, its first byte's highest, is the first page's.
        let written = usize::try_from(page / 8)
            .ok()
            .and_then(|index| bitmap.get(index))
            .is_some_and(|byte| byte & (0x80 >> (page % 8)) != 0);
        if written {
            let bytes = source.bytes(at, length)?;
            checked(&bytes, "fixed array data block page")?;
            add(&mut source.cursor(&bytes), first, entries)?;
        }
        at = at.checked_add(length).ok_or_else(too_large)?;
    }
    Ok(found)
}

/// A chunk's address, its size after its filters and its filter mask.
pub(super) type Entry = (u64, u64, u32);

/// One entry of a fixed or extensible array, `entry` bytes: a chunk's address, and, when the
/// dataset has filters, its size after them and its filter mask.
pub(super) fn element(cursor: &mut Cursor<'_>, grid: &Grid, entry: u64) -> Result<Entry, Failure> {
    let address = cursor.address()?;
    if !grid.filtered {
        return Ok((address, grid.chunk_bytes(), 0));
    }
    let width = usize::try_from(entry)
        .ok()
        .and_then(|entry| entry.checked_sub(usize::from(cursor.offsets()) + 4))
        .filter(|&width| width <= 8)
        .ok_or_else(|| {
            "the HDF5 file has a chunk index entry of a size no file needs".to_owned()
        })?;
    Ok((address, cursor.sized(width)?, cursor.u32()?))
}
