//! The arithmetic of a slice along one axis, as Python's `slice.indices` and `range` do it:
//! how many positions it takes, and which.

/// How many positions `start:stop:stride` takes along an axis of `length`, worked out from
/// the bounds, as `len(range(...))` is, without listing them; `stride` is not 0.
pub(super) fn count(start: Option<i64>, stop: Option<i64>, stride: i64, length: u64) -> u64 {
    let (start, stop) = bounds(start, stop, stride, length);
    let (start, stop, stride) = (i128::from(start), i128::from(stop), i128::from(stride));
    let span = if stride > 0 {
        stop - start
    } else {
        start - stop
    };
    if span <= 0 {
        return 0;
    }
    let count = (span - 1) / stride.abs() + 1;
    u64::try_from(count).unwrap_or(u64::MAX)
}

/// The first position `start:stop:stride` takes along an axis of `length` and the bound it
/// stops before, as Python's `slice.indices` gives them; `stride` is not 0.
fn bounds(start: Option<i64>, stop: Option<i64>, stride: i64, length: u64) -> (i64, i64) {
    let length = i64::try_from(length).unwrap_or(i64::MAX);
    let range = if stride > 0 {
        (0, length)
    } else {
        (-1, length - 1)
    };
    let (first, last) = if stride > 0 {
        (range.0, range.1)
    } else {
        (range.1, range.0)
    };
    let start = start.map_or(first, |start| {
        resolve(Some(start), length.unsigned_abs(), range)
    });
    let stop = stop.map_or(last, |stop| {
        resolve(Some(stop), length.unsigned_abs(), range)
    });
    (start, stop)
}

/// The positions `start:stop:stride` takes along an axis of `length`, as Python's
/// `slice.indices` and `range` give them; `stride` is not 0. Cost: one position each, so the
/// caller checks [`count`] first where the length is not the file's own.
pub(super) fn indices(start: Option<i64>, stop: Option<i64>, stride: i64, length: u64) -> Vec<u64> {
    let (start, stop) = bounds(start, stop, stride, length);
    let mut positions = Vec::new();
    let mut at = Some(start);
    while let Some(position) =
        at.filter(|&at| (stride > 0 && at < stop) || (stride < 0 && at > stop))
    {
        positions.push(position.unsigned_abs());
        at = position.checked_add(stride);
    }
    positions
}

/// A slice's `bound` along an axis of `length`, counted from the end when negative and held
/// within `(lower, upper)`, as `slice.indices` holds it; a bound left out is `lower`.
pub(super) fn resolve(bound: Option<i64>, length: u64, (lower, upper): (i64, i64)) -> i64 {
    let length = i64::try_from(length).unwrap_or(i64::MAX);
    match bound {
        None => lower,
        Some(bound) if bound < 0 => (bound + length).max(lower),
        Some(bound) => bound.min(upper),
    }
}
