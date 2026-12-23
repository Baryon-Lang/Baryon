//! The elements of an array as a run of bytes, for a copy between the host and a device or
//! between two arrays of a device.
//!
//! An array may be a view that skips elements, such as a column of a matrix, so its elements are
//! taken in row-major order as the longest stretches of bytes its strides allow, and a copy is
//! handed those bytes a part at a time.

#![allow(unsafe_code, reason = "reads and writes arrays compiled code owns")]

/// How an array's elements lie, from its first one on.
pub(crate) struct Stretches {
    /// The dimensions whose elements do not lie together, each with its length and the distance
    /// in bytes between its elements.
    outer: Vec<(usize, isize)>,
    /// How many bytes lie together from each element of those dimensions on.
    stretch: usize,
    /// How many bytes the array's elements take.
    bytes: usize,
}

impl Stretches {
    /// The elements of an array with `lengths` and `strides`, in elements of `element_size`
    /// bytes. A length below 0 counts as 0.
    pub(crate) fn new(lengths: &[i64], strides: &[i64], element_size: usize) -> Self {
        let length = |length: i64| usize::try_from(length).unwrap_or(0);
        let mut dimensions: Vec<(usize, isize)> = lengths
            .iter()
            .zip(strides)
            .map(|(&count, &stride)| {
                let stride = isize::try_from(stride).unwrap_or(0);
                (length(count), stride * element_size.cast_signed())
            })
            // One row is as together as its elements are, whatever its stride.
            .filter(|&(count, _)| count != 1)
            .collect();
        let mut stretch = element_size;
        while let Some(&(count, step)) = dimensions.last()
            && step == stretch.cast_signed()
        {
            stretch *= count;
            dimensions.pop();
        }
        let bytes = dimensions
            .iter()
            .map(|&(count, _)| count)
            .product::<usize>()
            * stretch;
        Self {
            outer: dimensions,
            stretch,
            bytes,
        }
    }

    /// How many bytes the elements take.
    pub(crate) fn bytes(&self) -> usize {
        self.bytes
    }

    /// How many bytes at most are in `count` stretches.
    pub(crate) fn within(&self, count: usize) -> usize {
        if self.outer.is_empty() {
            usize::MAX
        } else {
            self.stretch.saturating_mul(count)
        }
    }

    /// Calls `each` for each stretch, or part of one, that the `length` bytes from byte `start`
    /// of the elements on cover, with how many bytes it is past the first element, its position
    /// in those bytes and its size.
    pub(crate) fn cover(
        &self,
        start: usize,
        length: usize,
        mut each: impl FnMut(isize, usize, usize),
    ) {
        assert!(
            start
                .checked_add(length)
                .is_some_and(|end| end <= self.bytes),
            "a copy past the end of an array"
        );
        let mut done = 0;
        while done < length {
            let at = start + done;
            let mut index = at / self.stretch;
            let inside = at % self.stretch;
            let mut offset = inside.cast_signed();
            for &(count, step) in self.outer.iter().rev() {
                offset += (index % count).cast_signed() * step;
                index /= count;
            }
            let size = (self.stretch - inside).min(length - done);
            each(offset, done, size);
            done += size;
        }
    }
}

/// The elements of an array on the host.
pub(crate) struct Elements {
    /// The first one.
    pub(crate) data: *mut u8,
    /// How they lie.
    pub(crate) stretches: Stretches,
}

impl Elements {
    /// Copies the elements' bytes from `part.start` on to fill the memory at `part.memory`.
    ///
    /// # Safety
    ///
    /// Every element is readable, and the part is memory of its size that no element is in.
    pub(crate) unsafe fn gather(&self, part: Part) {
        let copy = |offset, position, size| {
            let element = self.data.wrapping_offset(offset);
            let to = part.memory.wrapping_add(position);
            // SAFETY: the caller guarantees both, and `cover` stays inside them.
            unsafe { to.copy_from_nonoverlapping(element, size) };
        };
        self.stretches.cover(part.start, part.length, copy);
    }

    /// Copies the memory at `part.memory` to the elements' bytes from `part.start` on.
    ///
    /// # Safety
    ///
    /// Every element is writable, and the part is memory of its size that no element is in.
    pub(crate) unsafe fn scatter(&self, part: Part) {
        let copy = |offset, position, size| {
            let element = self.data.wrapping_offset(offset);
            let from = part.memory.wrapping_add(position);
            // SAFETY: the caller guarantees both, and `cover` stays inside them.
            unsafe { element.copy_from_nonoverlapping(from, size) };
        };
        self.stretches.cover(part.start, part.length, copy);
    }
}

/// One part of a copy: some bytes of the elements, and the memory shared with the device that
/// they go through.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Part {
    /// The first of the elements' bytes in this part.
    pub(crate) start: usize,
    /// How many bytes.
    pub(crate) length: usize,
    /// The shared memory, `length` bytes.
    pub(crate) memory: *mut u8,
}
