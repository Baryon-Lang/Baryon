//! Some columns of a FITS binary table, read on every core (roadmap 4.2.5.27).
//!
//! A table lies in its file row after row, and a program wants a few of its columns. The rows are
//! read a [`CHUNK`] at a time into memory of the thread's own, and the cells asked for are copied
//! out while the chunk is in the processor's cache, their numbers turned from big-endian. So the
//! memory a read takes is that of its columns and a chunk for each core, however large the file.
//! Where a row holds [`APART`] bytes or more that nobody asked for, such as a spectrum of 32,768
//! channels beside its time, those are not read at all.
//!
//! `<std>/frame_fits_columns.byn` and `<std>/fits_column_numbers.byn` say what to read in a path no
//! file can have, which `abi::array_files` hands to [`read`]:
//! a NUL, `cells`, a NUL, the [`Wanted`] as text, a NUL and the file's own path.

use super::source::{Bytes, Source};
use super::{CHUNK, ErrorKind, OsFailure, on_every_piece};
use std::io;

/// The most bytes between two cells that are read to be passed over: 128 KiB, what Linux reads
/// ahead of a program. With fewer the system fetches most of them from the disk anyway, and one
/// read after another is faster: on an SSD a cell in every 32 KiB took three times as long as the
/// whole file, and one in every 128 KiB half as long.
const APART: u64 = 128 * 1024;

/// The error for a file that ends too soon.
const SHORT: &str = "the file ends before the rows of its table";

/// One of the columns asked for.
#[derive(Clone, Copy, Debug)]
struct Cell {
    /// How many bytes into a row its cell starts.
    offset: u64,
    /// The bytes of its cell in a row.
    width: usize,
    /// The bytes of one of its numbers, whose order is turned; 1 for text and logical values.
    size: usize,
}

impl Cell {
    /// The byte of a row after the cell.
    fn end(&self) -> u64 {
        self.offset + self.width as u64
    }
}

/// Which cells of a table to read.
#[derive(Debug)]
pub(crate) struct Wanted<'a> {
    /// The file the table is in.
    path: &'a str,
    /// The bytes of a row.
    stride: u64,
    /// The columns, in the order they are given back.
    cells: Vec<Cell>,
}

impl<'a> Wanted<'a> {
    /// What `text` asks for: the bytes of a row, then the offset, the width and the size of a
    /// number of each column, all with a space between, then a NUL and the path. `None` for a text
    /// the library does not write: one with a cell past the end of its row, or whose numbers do
    /// not fill it.
    pub(crate) fn parse(text: &'a str) -> Option<Self> {
        let (numbers, path) = text.split_once('\0')?;
        let numbers: Vec<u64> = numbers
            .split(' ')
            .map(str::parse)
            .collect::<Result<_, _>>()
            .ok()?;
        let (&stride, cells) = numbers.split_first()?;
        let cells = cells
            .chunks(3)
            .map(|cell| {
                let &[offset, width, size] = cell else {
                    return None;
                };
                let fits = offset.checked_add(width)? <= stride;
                let width = usize::try_from(width).ok()?;
                let size = usize::try_from(size).ok()?;
                (fits && size > 0 && width.is_multiple_of(size)).then_some(Cell {
                    offset,
                    width,
                    size,
                })
            })
            .collect::<Option<Vec<_>>>()?;
        Some(Self {
            path,
            stride,
            cells,
        })
    }

    /// The bytes the cells of one row take together.
    fn row(&self) -> usize {
        self.cells.iter().map(|cell| cell.width).sum()
    }

    /// The columns in groups that lie [`APART`] bytes or more from each other in a row, each with
    /// the places of its columns in [`cells`](Self::cells). Columns without bytes are in none.
    fn groups(&self) -> Vec<Vec<usize>> {
        let mut places: Vec<usize> = (0..self.cells.len())
            .filter(|&place| self.cells[place].width > 0)
            .collect();
        places.sort_by_key(|&place| self.cells[place].offset);
        let mut groups: Vec<Vec<usize>> = Vec::new();
        let mut end = 0;
        for place in places {
            let cell = self.cells[place];
            match groups.last_mut() {
                Some(group) if cell.offset.saturating_sub(end) < APART => group.push(place),
                _ => groups.push(vec![place]),
            }
            end = end.max(cell.end());
        }
        groups
    }
}

/// Reads cells of the table whose first wanted row starts at byte `start` of the file into
/// `memory`: every cell of the first column asked for, then every one of the next. The size of
/// `memory` says how many rows.
///
/// # Errors
///
/// Fails as the operating system does, and with `INVALID_DATA` when the file ends before the rows
/// do or `memory` is not a whole number of rows.
pub(crate) fn read(wanted: &Wanted<'_>, start: u64, memory: &mut [u8]) -> Result<(), OsFailure> {
    let invalid =
        |message: &str| OsFailure::new(ErrorKind::InvalidData, message.to_owned(), wanted.path);
    if memory.is_empty() {
        return Ok(());
    }
    let row = wanted.row();
    if row == 0 || !memory.len().is_multiple_of(row) {
        return Err(invalid("the cells are not those of whole rows"));
    }
    let rows = memory.len() / row;
    let failed = |error: io::Error| OsFailure::from_io(&error, wanted.path);
    // A file that ends inside the last row is cut short, whoever asked for what is missing.
    let length = std::fs::metadata(wanted.path).map_err(failed)?.len();
    let end = (rows as u64)
        .checked_mul(wanted.stride)
        .and_then(|bytes| bytes.checked_add(start));
    if end.is_none_or(|end| end > length) {
        return Err(invalid(SHORT));
    }
    let input = Source::from(wanted.path).input()?;
    let groups = wanted.groups();
    let per_piece = usize::try_from(CHUNK as u64 / wanted.stride)
        .unwrap_or(usize::MAX)
        .clamp(1, rows);
    // For each piece, the memory of its rows in every column.
    let mut pieces: Vec<Vec<&mut [u8]>> = Vec::new();
    pieces.resize_with(rows.div_ceil(per_piece), Vec::new);
    let mut rest = memory;
    for cell in &wanted.cells {
        let (column, after) = rest.split_at_mut(rows * cell.width);
        rest = after;
        if cell.width == 0 {
            for piece in &mut pieces {
                piece.push(&mut []);
            }
            continue;
        }
        for (piece, part) in pieces
            .iter_mut()
            .zip(column.chunks_mut(per_piece * cell.width))
        {
            piece.push(part);
        }
    }
    let turn = |index: usize, columns: &mut Vec<&mut [u8]>| {
        let first = start + (index * per_piece) as u64 * wanted.stride;
        let count = per_piece.min(rows - index * per_piece);
        groups
            .iter()
            .try_for_each(|group| fetch(wanted, group, &input, (first, count), columns))
    };
    on_every_piece(pieces, &turn).map_err(|error: io::Error| {
        if error.kind() == io::ErrorKind::UnexpectedEof {
            invalid(SHORT)
        } else {
            failed(error)
        }
    })
}

/// Reads the cells of the columns `group` of `rows`, the byte where the first row starts and how
/// many there are, into the memory `columns` has for each column.
///
/// # Errors
///
/// Fails as [`Bytes::read`] does.
fn fetch(
    wanted: &Wanted<'_>,
    group: &[usize],
    input: &Bytes<'_>,
    rows: (u64, usize),
    columns: &mut [&mut [u8]],
) -> io::Result<()> {
    let (first, count) = rows;
    let (Some(start), Some(end)) = (
        group.iter().map(|&place| wanted.cells[place].offset).min(),
        group.iter().map(|&place| wanted.cells[place].end()).max(),
    ) else {
        return Ok(());
    };
    let span = usize::try_from(end - start).unwrap_or(usize::MAX);
    let alone = wanted.stride - (end - start) >= APART;
    if let (&[place], true) = (group, alone || count == 1) {
        // A cell on its own goes straight to where it belongs, however long it is.
        let cell = wanted.cells[place];
        for (row, memory) in columns[place].chunks_exact_mut(cell.width).enumerate() {
            input.read(memory, first + row as u64 * wanted.stride + cell.offset)?;
            turn_around(memory, cell.size);
        }
        return Ok(());
    }
    let stride = usize::try_from(wanted.stride).unwrap_or(usize::MAX);
    let (steps, at_once) = if alone { (count, 1) } else { (1, count) };
    let mut held = vec![0_u8; (at_once - 1) * stride + span];
    for step in 0..steps {
        input.read(&mut held, first + step as u64 * wanted.stride + start)?;
        for &place in group {
            let cell = wanted.cells[place];
            let from = usize::try_from(cell.offset - start).unwrap_or(usize::MAX);
            let memory = &mut columns[place][step * cell.width..][..at_once * cell.width];
            pick(&held[from..], stride, cell, memory);
        }
    }
    Ok(())
}

/// Copies the cells of a column, which lie `stride` bytes apart in `held`, into `memory`, one
/// after the other, each number's bytes turned around. Numbers of 2, 4 and 8 bytes alone in their
/// cells, which most columns are, have a loop the compiler knows the size in.
fn pick(held: &[u8], stride: usize, cell: Cell, memory: &mut [u8]) {
    match (cell.width, cell.size) {
        (2, 2) => pick_numbers::<2>(held, stride, memory),
        (4, 4) => pick_numbers::<4>(held, stride, memory),
        (8, 8) => pick_numbers::<8>(held, stride, memory),
        _ => {
            for (row, to) in memory.chunks_exact_mut(cell.width).enumerate() {
                to.copy_from_slice(&held[row * stride..][..cell.width]);
                turn_around(to, cell.size);
            }
        }
    }
}

/// [`pick`] of cells of one number of `SIZE` bytes.
fn pick_numbers<const SIZE: usize>(held: &[u8], stride: usize, memory: &mut [u8]) {
    let (numbers, _) = memory.as_chunks_mut::<SIZE>();
    for (to, from) in numbers.iter_mut().zip(held.chunks(stride)) {
        if let Some(number) = from.first_chunk::<SIZE>() {
            *to = *number;
            to.reverse();
        }
    }
}

/// Turns the bytes of each number of `size` bytes in `memory` around.
fn turn_around(memory: &mut [u8], size: usize) {
    match size {
        1 => {}
        2 => turn_numbers::<2>(memory),
        4 => turn_numbers::<4>(memory),
        8 => turn_numbers::<8>(memory),
        _ => memory.chunks_exact_mut(size).for_each(<[u8]>::reverse),
    }
}

/// [`turn_around`] of numbers of `SIZE` bytes, a size the compiler knows.
fn turn_numbers<const SIZE: usize>(memory: &mut [u8]) {
    memory
        .as_chunks_mut::<SIZE>()
        .0
        .iter_mut()
        .for_each(|number| number.reverse());
}

#[cfg(test)]
mod tests;
