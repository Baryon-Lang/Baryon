//! Which values of a `NetCDF` variable a subscript picks, `var[0, :, ::2]`, as `netCDF4` picks
//! them (decision 0047): an integer takes one position along its axis and drops the axis, a
//! slice takes the positions Python's `slice.indices` gives and keeps it, and the axes after
//! the last item are taken whole.
//!
//! A read takes positions within the dimensions' lengths, the records written for the unlimited
//! one. A write may go past the last record: its positions along the unlimited dimension are
//! not bounded, and a slice there with no end takes as many records as the array has rows.

use crate::files::npy::fits_memory;
use crate::files::{ErrorKind, OsFailure};
use slices::{count, indices, resolve};

mod slices;

/// Why a subscript picks no values, sorted by the error `netCDF4` raises for it: an index
/// past its axis, or more indexes than axes, is an `IndexError`; a step of 0 is a
/// `ValueError`, as Python's slices raise; the rest, which the format or the array refuses, is
/// an `OSError` with the kind `INVALID_DATA`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// An `IndexError`, with its message.
    Index(String),
    /// A `ValueError`, with its message.
    Value(String),
    /// An `OSError` with the kind `INVALID_DATA`, with its message.
    Data(String),
}

/// A failed read or write of a subscript of a variable: an `OSError`, or the `IndexError` or
/// `ValueError` of a [`Refusal`], each with its message.
#[derive(Debug)]
pub(crate) enum SubscriptFailure {
    /// An `OSError`.
    Os(OsFailure),
    /// An `IndexError`'s message.
    Index(String),
    /// A `ValueError`'s message.
    Value(String),
}

impl From<OsFailure> for SubscriptFailure {
    fn from(failure: OsFailure) -> Self {
        Self::Os(failure)
    }
}

impl Refusal {
    /// The failure of a read or write of the file at `path` that this refusal stops.
    pub(crate) fn at(self, path: &str) -> SubscriptFailure {
        match self {
            Self::Index(message) => SubscriptFailure::Index(message),
            Self::Value(message) => SubscriptFailure::Value(message),
            Self::Data(message) => {
                SubscriptFailure::Os(OsFailure::new(ErrorKind::InvalidData, message, path))
            }
        }
    }
}

/// The most records a classic file holds: its record count is a 32-bit field, and the C
/// library keeps the all-ones value for a file still being written. A write past it is refused
/// before anything is made for it.
pub(crate) const MOST_RECORDS: u64 = u32::MAX as u64 - 1;

/// The word compiled code passes for a slice's start, stop or step that the program left out.
pub(crate) const LEFT_OUT: i64 = i64::MIN;

/// One item of a subscript, as compiled code passes it: four 64-bit words, `0` and the index,
/// `1` and the slice's start, stop and step, each [`LEFT_OUT`] when the program left it out,
/// or `2` for `...`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Item {
    /// An integer index, which may count from the end when negative.
    Index(i64),
    /// A slice, `start:stop:stride`, Python's `start:stop:step`.
    Slice {
        /// Where it starts, or `None` for the axis's first position (last for a negative step).
        start: Option<i64>,
        /// Where it stops, or `None` for past the axis's end.
        stop: Option<i64>,
        /// Its stride, Python's step, or `None` for 1.
        stride: Option<i64>,
    },
    /// `...`, as many whole axes as the other items leave; an HDF5 dataset's subscript takes
    /// it, which [`crate::files::hdf5::selection::select`] expands.
    Ellipsis,
}

impl Item {
    /// The items `words` holds, four words each.
    pub(crate) fn from_words(words: &[i64]) -> Vec<Self> {
        let given = |word: i64| (word != LEFT_OUT).then_some(word);
        words
            .chunks_exact(4)
            .map(|item| match *item {
                [0, index, _, _] => Self::Index(index),
                [2, _, _, _] => Self::Ellipsis,
                [_, start, stop, stride] => Self::Slice {
                    start: given(start),
                    stop: given(stop),
                    stride: given(stride),
                },
                _ => Self::Index(0),
            })
            .collect()
    }

    /// Whether the item takes a whole axis, `:`.
    fn is_whole(self) -> bool {
        matches!(
            self,
            Self::Slice {
                start: None,
                stop: None,
                stride: None | Some(1),
            }
        )
    }
}

/// Whether every item takes a whole axis, as `var[:]` does.
pub(crate) fn is_whole(items: &[Item]) -> bool {
    items.iter().all(|item| item.is_whole())
}

/// The positions along one axis of a variable that a subscript picks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Axis {
    /// The positions, in the order the values are read or written. A
    /// subscript that picks no value at all lists none on any axis, since nothing is read or
    /// written (roadmap 1.9.906, 1.9.868 and 1.9.1247).
    pub(crate) positions: Vec<u64>,
    /// How many positions the subscript picks along the axis, listed or not.
    pub(crate) picked: usize,
    /// Whether the result keeps the axis: a slice keeps it, an integer drops it.
    pub(crate) kept: bool,
}

/// The positions a subscript picks along each axis of a variable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Selection {
    /// One for each of the variable's axes, slowest first.
    pub(crate) axes: Vec<Axis>,
}

impl Selection {
    /// The shape of the values picked: the number of positions along each kept axis.
    pub(crate) fn shape(&self) -> Vec<usize> {
        self.axes
            .iter()
            .filter(|axis| axis.kept)
            .map(|axis| axis.picked)
            .collect()
    }

    /// The number of values picked, which [`select`] has checked fits in an `i64`.
    pub(crate) fn count(&self) -> usize {
        self.axes.iter().map(|axis| axis.picked).product()
    }

    /// Calls `run` for each stretch of picked values that lie together in a variable's slot, in
    /// the order the values are picked: the record (`None` for a fixed variable), the position
    /// of the stretch's first value within the record or the variable, counted in values, and
    /// the number of values. `lengths` are the axes' lengths within a record, the axes after the
    /// unlimited one for a record variable, which `record` says this is. Neighbouring values
    /// form one stretch when the last axes are taken whole and the one before them in steps of
    /// 1, so `var[:]` of a fixed variable is one stretch.
    ///
    /// # Errors
    ///
    /// Stops at the first error `run` gives, and gives it.
    pub(crate) fn runs<E>(
        &self,
        record: bool,
        lengths: &[u64],
        mut run: impl FnMut(Option<u64>, u64, u64) -> Result<(), E>,
    ) -> Result<(), E> {
        if self.axes.iter().any(|axis| axis.positions.is_empty()) {
            return Ok(());
        }
        let inner = &self.axes[usize::from(record)..];
        let consecutive = |axis: &Axis| {
            axis.positions
                .windows(2)
                .all(|pair| pair[1] == pair[0].wrapping_add(1))
        };
        // The inner axes from `split` on form the stretches, of `size` values each.
        let mut split = inner.len();
        let mut size = 1_u64;
        for (at, axis) in inner.iter().enumerate().rev() {
            if !consecutive(axis) {
                break;
            }
            split = at;
            size = size.saturating_mul(axis.positions.len() as u64);
            let whole =
                axis.positions.first() == Some(&0) && axis.positions.len() as u64 == lengths[at];
            if !whole {
                break;
            }
        }
        // What one step along each inner axis moves, in values.
        let mut strides = vec![1_u64; inner.len()];
        for at in (0..inner.len().saturating_sub(1)).rev() {
            strides[at] = strides[at + 1].saturating_mul(lengths[at + 1]);
        }
        let first: u64 = inner[split..]
            .iter()
            .zip(&strides[split..])
            .map(|(axis, &stride)| axis.positions[0].saturating_mul(stride))
            .sum();
        // An odometer over the axes outside the stretches, the record axis among them.
        let outer = &self.axes[..self.axes.len() - (inner.len() - split)];
        let mut index = vec![0_usize; outer.len()];
        loop {
            let mut at_record = None;
            let mut offset = first;
            for (axis_number, (axis, &at)) in outer.iter().zip(&index).enumerate() {
                let position = axis.positions[at];
                if record && axis_number == 0 {
                    at_record = Some(position);
                } else {
                    let stride = strides[axis_number - usize::from(record)];
                    offset = offset.saturating_add(position.saturating_mul(stride));
                }
            }
            run(at_record, offset, size)?;
            let mut axis = outer.len();
            loop {
                if axis == 0 {
                    return Ok(());
                }
                axis -= 1;
                index[axis] += 1;
                if index[axis] < outer[axis].positions.len() {
                    break;
                }
                index[axis] = 0;
            }
        }
    }
}

/// The values of the variable `name`, whose axes are the dimensions `names` of the lengths
/// `lengths`, that `items` pick. `writing` is the shape of the array a write takes, which
/// unbounds the record axis when `record` says the first axis is the unlimited one.
///
/// # Errors
///
/// A [`Refusal`] when there are more items than axes, an index is past its axis's bounds, a step
/// is 0, a write steps backwards along the unlimited dimension or past [`MOST_RECORDS`], or a
/// write's slice picks more positions than its array has rows. Each is found from the items'
/// numbers before any list of positions is made, so a huge index or stop costs nothing.
pub(crate) fn select(
    name: &str,
    items: &[Item],
    (names, lengths): (&[&str], &[u64]),
    record: bool,
    writing: Option<&[usize]>,
) -> Result<Selection, Refusal> {
    if items.len() > lengths.len() {
        return Err(Refusal::Index(format!(
            "the NetCDF variable {name} has {} dimensions, fewer than the {} indexes given",
            lengths.len(),
            items.len()
        )));
    }
    let mut kept = 0;
    let mut picks = Vec::with_capacity(lengths.len());
    for (axis, &length) in lengths.iter().enumerate() {
        let item = items.get(axis).copied().unwrap_or(WHOLE);
        let unbounded = record && axis == 0 && writing.is_some();
        let rows = writing.and_then(|shape| shape.get(kept).copied());
        let positions = match item {
            Item::Index(index) => {
                let position = if index < 0 {
                    index.checked_add_unsigned(length)
                } else {
                    Some(index)
                };
                match position.and_then(|position| u64::try_from(position).ok()) {
                    Some(position) if unbounded && position >= MOST_RECORDS => {
                        return Err(too_many_records(name));
                    }
                    Some(position) if unbounded || position < length => {
                        Positions::Listed(vec![position])
                    }
                    _ => {
                        return Err(Refusal::Index(format!(
                            "index {index} is out of bounds for the dimension {} of length \
                             {length}",
                            names[axis]
                        )));
                    }
                }
            }
            Item::Ellipsis => return Err(ellipsis(name)),
            Item::Slice {
                start,
                stop,
                stride,
            } => {
                let stride = stride.unwrap_or(1);
                if stride == 0 {
                    return Err(Refusal::Value("slice step cannot be zero".to_owned()));
                }
                if unbounded && stride < 0 {
                    return Err(Refusal::Data(format!(
                        "the NetCDF variable {name} is written forwards along its unlimited \
                         dimension {}, with a positive stride",
                        names[axis]
                    )));
                }
                if unbounded && stop.is_none() {
                    let start = resolve(start, length, (0, i64::MAX)).unsigned_abs();
                    let count = rows.unwrap_or(0) as u64;
                    let stride = stride.unsigned_abs();
                    let last = count
                        .checked_sub(1)
                        .map(|steps| steps.checked_mul(stride)?.checked_add(start));
                    if matches!(last, Some(None)) || last.flatten() >= Some(MOST_RECORDS) {
                        return Err(too_many_records(name));
                    }
                    Positions::Listed((0..count).map(|row| start + row * stride).collect())
                } else {
                    // A write's explicit stop may pass the records written, up to the most a
                    // file holds. A negative one counts back from them, so it passes nothing.
                    let last = stop.filter(|_| unbounded);
                    let last = last.map_or(0, |stop| u64::try_from(stop).unwrap_or(0));
                    if last > MOST_RECORDS {
                        return Err(too_many_records(name));
                    }
                    let length = length.max(last);
                    // A write picks as many positions as its array has rows. Past the records
                    // written, more is an error the shape check would report, found here
                    // before they are listed; elsewhere the file's own length bounds them.
                    let count = count(start, stop, stride, length);
                    if let Some(rows) = rows.filter(|&rows| unbounded && count > rows as u64) {
                        return Err(Refusal::Data(format!(
                            "the values picked of the NetCDF variable {name} have {count} \
                             positions along its dimension {}, which an array of {rows} \
                             rows does not fill",
                            names[axis]
                        )));
                    }
                    Positions::Later {
                        slice: (start, stop, stride),
                        length,
                        count,
                    }
                }
            }
        };
        let is_kept = matches!(item, Item::Slice { .. });
        kept += usize::from(is_kept);
        picks.push((positions, is_kept));
    }
    listed(name, picks)
}

/// Whether memory has room to list `count` positions, for the axis's list and for the lists the
/// NetCDF-4 reader makes of it: a damaged header can give an axis of billions, and the list
/// ended the program where a program can catch an error (roadmap 1.9.2196). The memory is asked for
/// and given back untouched, so this costs two system calls at most.
fn room_for(count: u64) -> bool {
    let bytes = count
        .checked_mul(3 * size_of::<u64>() as u64)
        .and_then(|bytes| usize::try_from(bytes).ok());
    let mut room: Vec<u8> = Vec::new();
    bytes.is_some_and(|bytes| room.try_reserve_exact(bytes).is_ok())
}

/// The selection of `picks`, each item's positions and whether the result keeps its axis,
/// in a subscript of the variable `name`, with the positions listed.
///
/// A subscript that picks nothing lists nothing: `v[:]` of a variable of shape
/// (0, 2 * 10**9) listed two billion positions along the second axis, and took gigabytes,
/// before it read no value (roadmap 1.9.906 and 1.9.868, Neon's issues #1250 and #1321), and
/// `v[0:0, :] = empty` did before it wrote none (roadmap 1.9.1247, Neon's issue #1768). A write
/// that picks nothing adds no record, wherever its slice of records lies, as in `netCDF4`.
///
/// # Errors
///
/// A [`Refusal`] when the values picked are more than memory holds, as [`fits_memory`] counts
/// them, found before any position is listed.
fn listed(name: &str, picks: Vec<(Positions, bool)>) -> Result<Selection, Refusal> {
    let empty = picks.iter().any(|(positions, _)| positions.count() == 0);
    // A product that wrapped would size the result's memory far smaller than the shape it is given
    // with, and compiled code reads by the shape (roadmap 1.9.114, Neon's 1.9.965). A value takes
    // at most 8 bytes.
    if !fits_memory(picks.iter().map(|(positions, _)| positions.count()), 8) {
        return Err(Refusal::Data(format!(
            "the values picked of the NetCDF variable {name} are more than an array can hold"
        )));
    }
    let listed: u64 = picks.iter().map(|(positions, _)| positions.count()).sum();
    if !empty && !room_for(listed) {
        return Err(Refusal::Data(format!(
            "the values picked of the NetCDF variable {name} do not fit in memory"
        )));
    }
    let axes = picks
        .into_iter()
        .map(|(positions, kept)| Axis {
            picked: usize::try_from(positions.count()).unwrap_or(usize::MAX),
            positions: match positions {
                _ if empty => Vec::new(),
                Positions::Listed(positions) => positions,
                Positions::Later {
                    slice: (start, stop, stride),
                    length,
                    ..
                } => indices(start, stop, stride, length),
            },
            kept,
        })
        .collect();
    Ok(Selection { axes })
}

/// The positions an item picks along one axis, before [`select`] lists them.
enum Positions {
    /// Listed already: an index's one, or a write's rows past the records written.
    Listed(Vec<u64>),
    /// A slice's, `count` of them, listed only when the read or write takes values.
    Later {
        /// The slice's start, stop and stride.
        slice: (Option<i64>, Option<i64>, i64),
        /// The length of the axis it picks along.
        length: u64,
        /// How many positions it picks.
        count: u64,
    },
}

impl Positions {
    /// How many positions there are.
    fn count(&self) -> u64 {
        match self {
            Self::Listed(positions) => positions.len() as u64,
            Self::Later { count, .. } => *count,
        }
    }
}

/// The item `:`, which picks a whole axis.
const WHOLE: Item = Item::Slice {
    start: None,
    stop: None,
    stride: None,
};

/// The refusal of `...` in a subscript of the variable `name`, which the checker refuses
/// first, so compiled code never passes it.
fn ellipsis(name: &str) -> Refusal {
    Refusal::Data(format!(
        "a subscript of the NetCDF variable {name} has `...`, which is not read yet"
    ))
}

/// The message for a write past [`MOST_RECORDS`] of the variable `name`.
fn too_many_records(name: &str) -> Refusal {
    Refusal::Data(format!(
        "a NetCDF classic file holds at most {MOST_RECORDS} records, fewer than a write of \
         the variable {name} needs"
    ))
}

#[cfg(test)]
mod tests;
