//! The elements of an array on the host as a run of bytes, for a copy to or from a device, whose
//! arrays always lie together.
//!
//! An array may be a view that skips elements, such as a column of a matrix, so its elements are
//! taken in row-major order as the longest stretches of bytes its strides allow, and a copy is
//! handed those bytes a part at a time.

#![allow(unsafe_code, reason = "reads and writes arrays compiled code owns")]

/// Where a host array's elements are, and how far a copy has come.
pub(crate) struct Stretches {
    /// The first element.
    data: *mut u8,
    /// The dimensions whose elements do not lie together, each with its length and the distance
    /// in bytes between its elements.
    outer: Vec<(usize, isize)>,
    /// How many bytes lie together from each element of those dimensions on.
    stretch: usize,
    /// How many bytes the array's elements take.
    bytes: usize,
}

impl Stretches {
    /// The elements of an array at `data` with `lengths` and `strides`, in elements of
    /// `element_size` bytes. A length below 0 counts as 0.
    pub(crate) fn new(
        data: *mut u8,
        lengths: &[i64],
        strides: &[i64],
        element_size: usize,
    ) -> Self {
        let length = |length: i64| usize::try_from(length).unwrap_or(0);
        let mut dimensions: Vec<(usize, isize)> = lengths
            .iter()
            .zip(strides)
            .map(|(&count, &stride)| {
                let stride = isize::try_from(stride).unwrap_or(0);
                (length(count), stride * element_size.cast_signed())
            })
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
            data,
            outer: dimensions,
            stretch,
            bytes,
        }
    }

    /// How many bytes the elements take.
    pub(crate) fn bytes(&self) -> usize {
        self.bytes
    }

    /// Calls `each` for each stretch, or part of one, that the `length` bytes from byte `start`
    /// of the elements on cover, with its place, its position in those bytes and its size.
    fn cover(&self, start: usize, length: usize, mut each: impl FnMut(*mut u8, usize, usize)) {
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
            each(self.data.wrapping_offset(offset), done, size);
            done += size;
        }
    }

    /// Copies the elements' bytes from `part.start` on to fill the memory at `part.memory`.
    ///
    /// # Safety
    ///
    /// Every element is readable, and the part is memory of its size that no element is in.
    pub(crate) unsafe fn gather(&self, part: Part) {
        self.cover(part.start, part.length, |element, position, size| {
            let to = part.memory.wrapping_add(position);
            // SAFETY: the caller guarantees both, and `cover` stays inside them.
            unsafe { to.copy_from_nonoverlapping(element, size) };
        });
    }

    /// Copies the memory at `part.memory` to the elements' bytes from `part.start` on.
    ///
    /// # Safety
    ///
    /// Every element is writable, and the part is memory of its size that no element is in.
    pub(crate) unsafe fn scatter(&self, part: Part) {
        self.cover(part.start, part.length, |element, position, size| {
            let from = part.memory.wrapping_add(position);
            // SAFETY: the caller guarantees both, and `cover` stays inside them.
            unsafe { element.copy_from_nonoverlapping(from, size) };
        });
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
