//! Adding records to a classic file: each new record holds every record variable's fill
//! value, written through a buffer of about a megabyte.

use super::super::storage::{BUFFER, fill, slot};
use super::super::{Header, Variable};
use std::fs;
use std::io::{self, Seek, SeekFrom, Write};

/// Where a new record goes and what it holds, as [`slots`] works them out.
pub(super) struct Slots {
    /// Where the first new record begins, in bytes from the start of the file.
    start: u64,
    /// The size of one record in bytes.
    one: usize,
    /// Each record variable's place in a record, its slot's size and its fill value, in the
    /// order they lie, none reaching into the next.
    places: Vec<(usize, usize, Vec<u8>)>,
}

/// Where the records after `header`'s last one go; `None` when it has no record variable. Its
/// checks hold for any write to the file, one that adds no record included.
///
/// Everything a write relies on is checked here, before it touches the file: records placed
/// over the header or over other values would destroy them, and no error after that brings
/// them back (roadmap 1.9.1248, Neon's issue #1769).
///
/// # Errors
///
/// `INVALID_DATA` when the record variables lie past 2^64 bytes, inside the header, over a
/// fixed-size variable or over each other, or when two fixed-size variables overlap.
pub(super) fn slots(header: &Header) -> io::Result<Option<Slots>> {
    let step = header.record_size();
    let (records, fixed): (Vec<&Variable>, Vec<&Variable>) = header
        .variables
        .iter()
        .partition(|variable| header.is_record(variable));
    let damaged = |message: &'static str| io::Error::new(io::ErrorKind::InvalidData, message);
    let mut ends: Vec<(u64, u64)> = fixed
        .iter()
        .map(|variable| (variable.begin, slot(header, variable) as u64))
        .filter(|&(_, size)| size > 0)
        .map(|(begin, size)| (begin, begin.saturating_add(size)))
        .collect();
    ends.sort_unstable();
    if ends.windows(2).any(|pair| pair[0].1 > pair[1].0) {
        return Err(damaged("fixed-size variables that overlap"));
    }
    let Some(first) = records.iter().map(|variable| variable.begin).min() else {
        return Ok(None);
    };
    let too_large = || damaged("a record past 2^64 bytes");
    let one = usize::try_from(step).map_err(|_| too_large())?;
    let mut slots = Vec::with_capacity(records.len());
    for variable in &records {
        let at = usize::try_from(variable.begin - first).map_err(|_| too_large())?;
        // A damaged `begin` near 2^64 made `at + size` overflow (roadmap 1.9.1074, Neon's
        // issue #1477).
        let size = slot(header, variable);
        at.checked_add(size)
            .filter(|&end| end <= one)
            .ok_or_else(too_large)?;
        slots.push((at, size, fill(variable)));
    }
    slots.sort_by_key(|&(at, size, _)| (at, size));
    if slots
        .windows(2)
        .any(|pair| pair[0].0 + pair[0].1 > pair[1].0)
    {
        return Err(damaged("record variables that overlap"));
    }
    if first < header.end {
        return Err(damaged("a record variable that begins inside the header"));
    }
    if ends.last().is_some_and(|&(_, end)| end > first) {
        return Err(damaged(
            "records that begin before a fixed-size variable ends",
        ));
    }
    let start = header
        .records
        .checked_mul(step)
        .and_then(|offset| offset.checked_add(first))
        .ok_or_else(too_large)?;
    Ok(Some(Slots {
        start,
        one,
        places: slots,
    }))
}

/// Writes the records from `header`'s last one up to `needed` at the end of the records in
/// `file`, each filled for every record variable as `slots` says, through a buffer of about a
/// megabyte.
///
/// # Errors
///
/// The first error the operating system gives.
pub(super) fn add_records(
    file: &mut fs::File,
    header: &Header,
    slots: &Slots,
    needed: u64,
) -> io::Result<()> {
    let &Slots {
        start,
        one,
        places: ref slots,
    } = slots;
    file.seek(SeekFrom::Start(start))?;
    let left = needed - header.records;
    if one > BUFFER {
        // A record larger than the buffer is written in pieces, never whole: one variable of
        // a billion values made a record of 4 GB, asked for at once (roadmap 1.9.906, Neon's
        // issue #1250).
        for _ in 0..left {
            let mut written = 0;
            for (at, size, fill) in slots {
                repeated(file, &[0], at - written)?;
                repeated(file, fill, *size)?;
                written = at + size;
            }
            repeated(file, &[0], one - written)?;
        }
        return Ok(());
    }
    // One record, each variable's fill value at its place in it.
    let mut record = vec![0_u8; one];
    for (at, size, fill) in slots {
        record[*at..at + size].copy_from_slice(&filled(fill, *size));
    }
    let per_block = (BUFFER / one.max(1)).max(1);
    let block = record.repeat(per_block);
    let mut left = left;
    while left > 0 {
        let count = left.min(per_block as u64);
        // At most `per_block`, which is a `usize`.
        let count = usize::try_from(count).unwrap_or(per_block);
        file.write_all(&block[..count * one])?;
        left -= count as u64;
    }
    Ok(())
}

/// Writes `size` bytes of `pattern` repeated to `file`, a buffer of about a megabyte at a time.
///
/// # Errors
///
/// The first error the operating system gives.
fn repeated(file: &mut fs::File, pattern: &[u8], size: usize) -> io::Result<()> {
    let whole = BUFFER - BUFFER % pattern.len().max(1);
    let chunk = filled(pattern, size.min(whole));
    let mut left = size;
    while left > 0 {
        let count = left.min(chunk.len());
        file.write_all(&chunk[..count])?;
        left -= count;
    }
    Ok(())
}

/// `size` bytes of the fill value `fill` repeated.
fn filled(fill: &[u8], size: usize) -> Vec<u8> {
    fill.iter().copied().cycle().take(size).collect()
}
