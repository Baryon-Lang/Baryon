//! The file on disk behind an open [`Writer`]: after each change it holds the emulated file,
//! closed as the library closes it, writing only what the change touched (decision 0052,
//! amendment of 2026-11-21).
//!
//! It keeps the bytes of every structure it last wrote, object by object. After a change, the
//! structures of the objects the change touched are encoded again and compared with those
//! bytes: a block whose bytes are the same is not written, a block that is gone or moved is
//! overwritten with zeros, and a new or changed block is written. The superblock, which holds
//! the file's end, is written every time. Between structures the file holds zeros, as the
//! library's file does, and values written earlier stay where they are, untouched.
//!
//! When a write fails, what is on disk no longer matches the bytes kept, so the next change
//! writes the whole file again: every structure, zeros between them, and the values left in
//! place.

use super::header::to_usize;
use super::objects::{Kind, Writer};
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Seek, SeekFrom, Write};

/// Structures by address: each one's address and bytes.
type Blocks = Vec<(u64, Vec<u8>)>;

/// Structures as last written: each one's bytes by its address.
type Written = BTreeMap<u64, Vec<u8>>;

/// The file on disk and the structures last written to it.
#[derive(Debug)]
pub(super) struct Disk {
    /// The file, open to write.
    file: fs::File,
    /// Each object's structures as last written, by the object's index.
    written: Vec<Written>,
    /// The global heap's collections as last written.
    global: Written,
    /// Whether the next change writes the whole file, because a write failed.
    whole: bool,
}

impl Disk {
    /// Makes the file at `path`, replacing any there, and writes `writer`'s file to it.
    ///
    /// # Errors
    ///
    /// Fails as the operating system does.
    pub(super) fn create(path: &str, writer: &mut Writer) -> io::Result<Self> {
        let file = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(path)?;
        let mut disk = Self {
            file,
            written: Vec::new(),
            global: Written::new(),
            whole: true,
        };
        disk.update(writer, None, &[])?;
        Ok(disk)
    }

    /// Writes what the changes made to `writer` since the last update touched: its structures,
    /// and the `values` of the dataset at `made` when a dataset was made.
    ///
    /// # Errors
    ///
    /// Fails as the operating system does; the next update then writes the whole file.
    pub(super) fn update(
        &mut self,
        writer: &mut Writer,
        made: Option<usize>,
        values: &[u8],
    ) -> io::Result<()> {
        let touched = writer.take_touched();
        let placed = made.map_or_else(Vec::new, |index| place(&writer.objects[index].kind, values));
        self.written.resize(writer.objects.len(), Written::new());
        let result = if self.whole {
            self.write_whole(writer, &placed)
        } else {
            self.write_touched(writer, touched, &placed)
        };
        self.whole = result.is_err();
        result
    }

    /// Writes every structure of `writer`, zeros between them except over values already
    /// written, and the new values `placed`.
    fn write_whole(&mut self, writer: &mut Writer, placed: &[(u64, Cow<[u8]>)]) -> io::Result<()> {
        let end = writer.closed_end();
        let mut blocks = vec![(0, writer.superblock(end))];
        for index in 0..writer.objects.len() {
            self.written[index] = writer.object_blocks(index).into_iter().collect();
            blocks.extend(
                self.written[index]
                    .iter()
                    .map(|(&at, bytes)| (at, bytes.clone())),
            );
        }
        writer.settle();
        self.global = writer.global_blocks().into_iter().collect();
        blocks.extend(self.global.iter().map(|(&at, bytes)| (at, bytes.clone())));
        blocks.sort_by_key(|block| block.0);
        let mut raw = writer.raw();
        raw.sort_unstable();
        let mut at = 0;
        let mut next = 0;
        // Every stretch between values is written whole: its structures, and zeros between them.
        for stretch in raw.iter().copied().chain([(end, 0)]) {
            if stretch.0 > at {
                let mut bytes = vec![0; to_usize(stretch.0 - at)];
                while let Some((address, block)) = blocks.get(next)
                    && *address < stretch.0
                {
                    let start = to_usize(address - at);
                    bytes[start..start + block.len()].copy_from_slice(block);
                    next += 1;
                }
                self.put(at, &bytes)?;
            }
            at = at.max(stretch.0 + stretch.1);
        }
        self.finish(end, placed)
    }

    /// Writes the structures of the objects in `touched` that changed, zeros over those that
    /// went away, the superblock, and the new values `placed`.
    fn write_touched(
        &mut self,
        writer: &mut Writer,
        touched: impl IntoIterator<Item = usize>,
        placed: &[(u64, Cow<[u8]>)],
    ) -> io::Result<()> {
        let end = writer.closed_end();
        let mut zeros = Vec::new();
        let mut blocks = vec![(0, writer.superblock(end))];
        for index in touched {
            let new = writer.changed_blocks(index);
            // A symbol table node not given is unchanged, never gone.
            let kept = |address: u64| writer.is_node(index, address);
            compare(&mut self.written[index], new, kept, &mut zeros, &mut blocks);
        }
        let global = writer.global_blocks();
        compare(&mut self.global, global, |_| false, &mut zeros, &mut blocks);
        // Zeros first: a block another object gave up may now hold a new one.
        for (address, length) in zeros {
            if address < end {
                let length = length.min(end - address);
                self.put(address, &vec![0; to_usize(length)])?;
            }
        }
        for (address, bytes) in blocks {
            self.put(address, &bytes)?;
        }
        self.finish(end, placed)
    }

    /// Writes the new values `placed` and cuts the file at `end`. The file is complete for any
    /// program that reads it from then on; it is flushed to the disk when the open file is
    /// dropped, not after each change, which would cost a millisecond or more a change, as
    /// h5py does not flush either.
    fn finish(&mut self, end: u64, placed: &[(u64, Cow<[u8]>)]) -> io::Result<()> {
        for (address, values) in placed {
            self.put(*address, values)?;
        }
        self.file.set_len(end)
    }

    /// Writes `bytes` at `address`.
    fn put(&mut self, address: u64, bytes: &[u8]) -> io::Result<()> {
        self.file.seek(SeekFrom::Start(address))?;
        self.file.write_all(bytes)
    }
}

impl Drop for Disk {
    /// Flushes the file to the disk. A failure cannot be raised from a drop; the file is
    /// already complete in the operating system's hands, so it is let go.
    fn drop(&mut self) {
        let _ = self.file.sync_all();
    }
}

/// Brings `old`, structures as last written, up to date with `new`, the structures encoded
/// again: adds to `zeros` the ranges, `(address, length)`, of old blocks that `new` does not
/// cover at the same address with a block as long, and that `kept` does not keep when `new`
/// has nothing there, and to `writes` the blocks of `new` whose bytes
/// `old` does not hold at the same address.
fn compare(
    old: &mut Written,
    new: Blocks,
    kept: impl Fn(u64) -> bool,
    zeros: &mut Vec<(u64, u64)>,
    writes: &mut Blocks,
) {
    let news: BTreeMap<u64, usize> = new
        .iter()
        .map(|(address, bytes)| (*address, bytes.len()))
        .collect();
    old.retain(|address, bytes| {
        let covered = match news.get(address) {
            Some(&length) => length >= bytes.len(),
            // A block `kept` keeps is still there, only not encoded again. Any other block
            // not given is gone, such as a heap's data that moved.
            None => kept(*address),
        };
        if !covered {
            zeros.push((*address, bytes.len() as u64));
            return false;
        }
        true
    });
    for (address, bytes) in new {
        if old.get(&address) != Some(&bytes) {
            writes.push((address, bytes.clone()));
            old.insert(address, bytes);
        }
    }
}

/// Where a new dataset's `values` go: one block, or each chunk as it is stored.
pub(super) fn place<'a>(kind: &Kind, values: &'a [u8]) -> Vec<(u64, Cow<'a, [u8]>)> {
    match kind {
        Kind::Contiguous(address, size) if *size > 0 => vec![(*address, Cow::Borrowed(values))],
        Kind::Chunked(chunked) => chunked
            .chunks(values)
            .into_iter()
            .map(|(address, bytes)| (address, Cow::Owned(bytes)))
            .collect(),
        _ => Vec::new(),
    }
}
