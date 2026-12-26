//! Saving a FITS file that is there already so that no failure loses it: `hdul.flush()` of one
//! opened with `mode="update"` (roadmap 4.2.19.16), and the calls that change a file at once, such
//! as `fits.setval` (4.2.19.17). `<std>/fits_plan.byn` gives the whole file as a list of
//! parts, and this module finds the cheapest safe way to it:
//!
//! - **Nothing**, when the file holds these bytes already.
//! - **In place**, when only headers change and at every moment the file on disk is a sound one.
//!   Cards are written a page of the file at a time, each after the last is on the disk, and a page
//!   is what the system writes in one go. So no card that stays may move, unless every change of
//!   the header is in one page: a value may change, a blank card may be taken, and cards may be
//!   added at the end, whose pages are written from the last to the one with the old `END`, which a
//!   reader stops at until then. `END` itself moves towards the start only within its page.
//!   Whatever stops the program, each header has its old cards or its new ones, slot by slot, and
//!   the pixels are not touched.
//! - **A new file** beside the old one, renamed over it when all of it is on the disk
//!   ([`replace`]): the old file or the new one is there, whole.

use super::{BLOCK, BUFFER, CARD, OsFailure};
use crate::files::replacing::{Replacement, replace};
use std::fs::{self, File};
use std::io::{self, BufWriter, Read, Seek, SeekFrom, Write};
use std::os::unix::fs::{FileExt, MetadataExt};
use std::path::Path;

/// The bytes a system writes in one go: a page of memory, or a part of one, and a sector of a disk.
const PAGE: u64 = 4096;

/// A part of the file to save.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part<'a> {
    /// A header, in whole blocks.
    Header(&'a [u8]),
    /// Data the program made.
    Data(&'a [u8]),
    /// One byte again and again, which fills the last block.
    Fill {
        /// How many times.
        count: u64,
        /// The byte.
        byte: u8,
    },
    /// A part of a file, copied as it is.
    Copied {
        /// The file.
        path: &'a str,
        /// Where the part starts in it.
        offset: u64,
        /// The bytes of the part.
        size: u64,
    },
}

impl Part<'_> {
    /// Its length in bytes.
    fn length(&self) -> u64 {
        match self {
            Part::Header(bytes) | Part::Data(bytes) => bytes.len() as u64,
            Part::Fill { count, .. } => *count,
            Part::Copied { size, .. } => *size,
        }
    }
}

/// Saves the file at `path`, which is there already, as the parts that `plan` lists; an empty
/// `plan` only asks whether the file can be written.
///
/// A plan is lines of text, one for each part, and a line `end`; then the bytes the parts hold, one
/// after the other. The lines are `header <size>`, `data <size>`, `fill <count> <byte>`, which
/// holds none, and `copied <offset> <size> <length>`, which holds the `length` bytes of a file's
/// path. A symbolic link is followed.
///
/// Cost: in place, the changed pages, each sent to the disk; otherwise a copy of the whole file,
/// which the system makes, with room for both on the disk.
///
/// # Errors
///
/// Fails as the operating system does, with `INVALID_DATA` when a file to copy from ends too early,
/// and with `INVALID_INPUT` for a plan that is not one.
pub(crate) fn save(path: &str, plan: &[u8]) -> Result<(), OsFailure> {
    saved(path, plan).map_err(|error| OsFailure::from_io(&error, path))
}

/// Makes what `emit` writes the FITS file at `path`, whatever was there: a program stopped halfway
/// leaves the old file, where it can be replaced ([`Replacement::over`]).
///
/// # Errors
///
/// Fails as the operating system does.
pub(crate) fn write_whole(
    path: &str,
    emit: impl FnOnce(&mut dyn Write) -> io::Result<()>,
) -> Result<(), OsFailure> {
    let written = || {
        let mut new = Replacement::over(Path::new(path))?;
        let mut writer = BufWriter::with_capacity(BUFFER, new.file());
        emit(&mut writer)?;
        writer.flush()?;
        drop(writer);
        new.finish()
    };
    written().map_err(|error| OsFailure::from_io(&error, path))
}

/// Writes what `emit` writes at the end of the file at `path`, making one that is not there: a part
/// of a file written piece by piece (`<std>/fits_stream.byn`). A piece that cannot be written whole
/// is cut off again, so the file is as it was.
///
/// # Errors
///
/// Fails as the operating system does.
pub(crate) fn write_after(
    path: &str,
    emit: impl FnOnce(&mut dyn Write) -> io::Result<()>,
) -> Result<(), OsFailure> {
    let written = || {
        let file = File::options().append(true).create(true).open(path)?;
        let before = file.metadata()?.len();
        let mut writer = BufWriter::with_capacity(BUFFER, &file);
        let result = emit(&mut writer).and_then(|()| writer.flush());
        // What is left in the buffer after a failure must not follow the cut.
        drop(writer.into_parts());
        if result.is_err() {
            file.set_len(before)?;
        }
        result
    };
    written().map_err(|error| OsFailure::from_io(&error, path))
}

/// [`save`], with the system's error.
fn saved(path: &str, plan: &[u8]) -> io::Result<()> {
    // Before anything else: a new file could take the place of one that may not be written.
    let file = File::options().read(true).write(true).open(path)?;
    if plan.is_empty() {
        return Ok(());
    }
    let parts =
        parts_of(plan).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "no plan"))?;
    if let Some(changes) = in_place(&file, &parts)? {
        return written(&changes, |bytes, offset| {
            file.write_all_at(bytes, offset)?;
            file.sync_data()
        });
    }
    replace(&fs::canonicalize(path)?, |new| {
        parts.iter().try_for_each(|part| add(new, part))
    })
}

/// The parts that `plan` lists, or `None` when it is not a plan.
fn parts_of(plan: &[u8]) -> Option<Vec<Part<'_>>> {
    let mut lines = Vec::new();
    let mut rest = plan;
    loop {
        let end = rest.iter().position(|&byte| byte == b'\n')?;
        let line = str::from_utf8(&rest[..end]).ok()?;
        rest = &rest[end + 1..];
        if line == "end" {
            break;
        }
        lines.push(line);
    }
    let mut held = |size: &str| {
        let (bytes, after) = rest.split_at_checked(size.parse().ok()?)?;
        rest = after;
        Some(bytes)
    };
    lines
        .iter()
        .map(|line| {
            let words: Vec<&str> = line.split(' ').collect();
            Some(match words[..] {
                ["header", size] => Part::Header(held(size)?),
                ["data", size] => Part::Data(held(size)?),
                ["fill", count, byte] => Part::Fill {
                    count: count.parse().ok()?,
                    byte: byte.parse().ok()?,
                },
                ["copied", offset, size, length] => Part::Copied {
                    path: str::from_utf8(held(length)?).ok()?,
                    offset: offset.parse().ok()?,
                    size: size.parse().ok()?,
                },
                _ => return None,
            })
        })
        .collect()
}

/// Appends `part` to the new file `new`.
fn add(new: &mut File, part: &Part<'_>) -> io::Result<()> {
    match *part {
        Part::Header(bytes) | Part::Data(bytes) => new.write_all(bytes),
        Part::Fill { count, byte } => io::copy(&mut io::repeat(byte).take(count), new).map(|_| ()),
        Part::Copied { path, offset, size } => {
            let mut old = File::open(path)?;
            old.seek(SeekFrom::Start(offset))?;
            if io::copy(&mut old.take(size), new)? == size {
                Ok(())
            } else {
                let message = "the file ends inside an HDU that was to be copied";
                Err(io::Error::new(io::ErrorKind::InvalidData, message))
            }
        }
    }
}

/// Bytes to write into a file, and where.
#[derive(Debug, PartialEq, Eq)]
struct Change {
    /// Where they go in the file.
    offset: u64,
    /// The new bytes.
    bytes: Vec<u8>,
}

/// The changes that make `file` the file of `parts`, in the order to write them, none when it is
/// that already; or `None` when they cannot be made in place, as the module says.
fn in_place(file: &File, parts: &[Part<'_>]) -> io::Result<Option<Vec<Change>>> {
    let there = file.metadata()?;
    let whole: u64 = parts.iter().map(Part::length).sum();
    // Fewer bytes than a block after the last HDU are not one, and stay.
    if there.len() < whole || there.len() - whole >= BLOCK as u64 {
        return Ok(None);
    }
    let mut changes = Vec::new();
    let mut at = 0;
    for part in parts {
        match *part {
            Part::Header(new) => {
                let mut old = vec![0; new.len()];
                file.read_exact_at(&mut old, at)?;
                let Some(found) = header_changes(&old, new, at) else {
                    return Ok(None);
                };
                changes.extend(found);
            }
            Part::Copied { path, offset, .. } => {
                let from = fs::metadata(path)?;
                if offset != at || (from.dev(), from.ino()) != (there.dev(), there.ino()) {
                    return Ok(None);
                }
            }
            Part::Fill { count: 0, .. } => {}
            Part::Data(_) | Part::Fill { .. } => return Ok(None),
        }
        at += part.length();
    }
    Ok(Some(changes))
}

/// The changes that make the header `old`, at byte `start` of a file, into `new`, of the same
/// length, in the order to write them; or `None` when a part of them could leave neither, or `old`
/// is not one header filled with spaces, as when HDUs that hold no data changed their lengths.
fn header_changes(old: &[u8], new: &[u8], start: u64) -> Option<Vec<Change>> {
    let end = (0..old.len() / CARD).find(|&slot| keyword(old, slot) == b"END     ")?;
    let filling = &old[(end + 1) * CARD..];
    if filling.len() >= BLOCK || filling.iter().any(|&byte| byte != b' ') {
        return None;
    }
    let changed: Vec<usize> = (0..old.len() / CARD)
        .filter(|&slot| card(old, slot) != card(new, slot))
        .collect();
    let (Some(&first), Some(&last)) = (changed.first(), changed.last()) else {
        return Some(Vec::new());
    };
    let change = |first: usize, last: usize| Change {
        offset: start + (first * CARD) as u64,
        bytes: new[first * CARD..(last + 1) * CARD].to_vec(),
    };
    let page = |byte: usize| (start + byte as u64) / PAGE;
    let in_one_page = |slot: usize| page(slot * CARD) == page((slot + 1) * CARD - 1);
    if page(first * CARD) == page((last + 1) * CARD - 1) {
        return Some(vec![change(first, last)]);
    }
    let stays = |slot: usize| slot > end || in_one_page(slot);
    let blank = |header, slot| card(header, slot).iter().all(|&byte| byte == b' ');
    let kept = (0..end).all(|slot| {
        keyword(old, slot) == keyword(new, slot) || blank(old, slot) || blank(new, slot)
    });
    if !kept || !changed.iter().all(|&slot| stays(slot)) {
        return None;
    }
    // An `END` that comes earlier, in the place of blank cards, must be there before the old one
    // goes, which only one page can do.
    let new_end = (0..end).find(|&slot| keyword(new, slot) == b"END     ");
    if new_end.is_some_and(|slot| page(slot * CARD) != page(end * CARD)) {
        return None;
    }
    // From the last page to the first, the slots of one page together; those after the old `END`
    // apart, as they must be there before it goes.
    let mut runs: Vec<(usize, usize)> = Vec::new();
    for &slot in &changed {
        match runs.last_mut() {
            Some((_, last))
                if page(*last * CARD) == page((slot + 1) * CARD - 1)
                    && (*last <= end) == (slot <= end) =>
            {
                *last = slot;
            }
            _ => runs.push((slot, slot)),
        }
    }
    Some(
        runs.iter()
            .rev()
            .map(|&(first, last)| change(first, last))
            .collect(),
    )
}

/// The card in slot `slot` of the header `header`.
fn card(header: &[u8], slot: usize) -> &[u8] {
    &header[slot * CARD..(slot + 1) * CARD]
}

/// The keyword of the card in slot `slot` of the header `header`, its first 8 bytes.
fn keyword(header: &[u8], slot: usize) -> &[u8] {
    &header[slot * CARD..slot * CARD + 8]
}

/// Writes `changes` in order through `write`, stopping at the first that fails.
fn written(
    changes: &[Change],
    mut write: impl FnMut(&[u8], u64) -> io::Result<()>,
) -> io::Result<()> {
    changes
        .iter()
        .try_for_each(|change| write(&change.bytes, change.offset))
}

#[cfg(test)]
mod tests;
