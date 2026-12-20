//! Adding records to a classic file: each new record holds every record variable's fill
//! value, written through a buffer of about a megabyte.

use super::super::storage::{BUFFER, fill, slot};
use super::super::{Header, Variable};
use std::fs;
use std::io::{self, Seek, SeekFrom, Write};

/// Writes the records from `header`'s last one up to `needed` at the end of the records in
/// `file`, each filled for every record variable, through a buffer of about a megabyte.
///
/// # Errors
///
/// The first error the operating system gives.
pub(super) fn add_records(file: &mut fs::File, header: &Header, needed: u64) -> io::Result<()> {
    let step = header.record_size();
    let records: Vec<&Variable> = header
        .variables
        .iter()
        .filter(|variable| header.is_record(variable))
        .collect();
    let Some(first) = records.iter().map(|variable| variable.begin).min() else {
        return Ok(());
    };
    let too_large = || io::Error::new(io::ErrorKind::InvalidData, "a record past 2^64 bytes");
    let one = usize::try_from(step).map_err(|_| too_large())?;
    // Each variable's place in a record and its fill value, in the order they lie.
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
    slots.sort_by_key(|&(at, ..)| at);
    let start = header
        .records
        .checked_mul(step)
        .and_then(|offset| offset.checked_add(first))
        .ok_or_else(too_large)?;
    file.seek(SeekFrom::Start(start))?;
    let left = needed - header.records;
    if one > BUFFER {
        // A record larger than the buffer is written in pieces, never whole: one variable of
        // a billion values made a record of 4 GB, asked for at once (roadmap 1.9.906, Neon's
        // issue #1250).
        for _ in 0..left {
            let mut written = 0;
            for (at, size, fill) in &slots {
                let gap = at.checked_sub(written).ok_or_else(|| {
                    io::Error::new(io::ErrorKind::InvalidData, "record variables that overlap")
                })?;
                repeated(file, &[0], gap)?;
                repeated(file, fill, *size)?;
                written = at + size;
            }
            repeated(file, &[0], one - written)?;
        }
        return Ok(());
    }
    // One record, each variable's fill value at its place in it.
    let mut record = vec![0_u8; one];
    for (at, size, fill) in &slots {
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
