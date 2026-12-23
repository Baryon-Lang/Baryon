//! The pixels a program hands a window, and turning them into the screen's.

/// A borrowed picture: an `Array[u8, 3]` of rows, columns and channels, or a view of one, so a
/// part of a picture is shown without copying it first.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Picture<'a> {
    /// Every byte from the first element to the last, those a view steps over included.
    bytes: &'a [u8],
    /// Rows, columns and channels.
    lengths: [usize; 3],
    /// How many bytes apart the elements of each are.
    strides: [usize; 3],
}

impl<'a> Picture<'a> {
    /// The picture of `lengths` whose elements lie `strides` apart in `bytes`, or `None` when it
    /// has fewer than 3 channels or `bytes` is too short.
    pub(crate) fn new(bytes: &'a [u8], lengths: [usize; 3], strides: [usize; 3]) -> Option<Self> {
        let needed = Self::extent(lengths, strides)?;
        (lengths[2] >= 3 && bytes.len() >= needed).then_some(Self {
            bytes,
            lengths,
            strides,
        })
    }

    /// How many bytes lie from the first element of such a picture to its last, or `None` when
    /// they are too many to count.
    pub(crate) fn extent(lengths: [usize; 3], strides: [usize; 3]) -> Option<usize> {
        if lengths.contains(&0) {
            return Some(0);
        }
        lengths
            .iter()
            .zip(strides)
            .try_fold(1_usize, |end, (length, stride)| {
                end.checked_add((length - 1).checked_mul(stride)?)
            })
    }

    /// How many columns and rows it has.
    pub(crate) fn size(&self) -> (usize, usize) {
        (self.lengths[1], self.lengths[0])
    }

    /// Writes the pixels of row `row` from column `first` into `out`, each as `0xRRGGBB`. A
    /// fourth channel is ignored: a window has nothing behind it to show through.
    ///
    /// # Panics
    ///
    /// When the row or the columns are outside the picture; the caller has clipped them.
    fn row(&self, row: usize, first: usize, out: &mut [u32]) {
        assert!(row < self.lengths[0] && first + out.len() <= self.lengths[1]);
        let [down, along, channel] = self.strides;
        let start = row * down + first * along;
        for (column, pixel) in out.iter_mut().enumerate() {
            let at = start + column * along;
            let part = |index: usize| u32::from(self.bytes[at + index * channel]);
            *pixel = part(0) << 16 | part(1) << 8 | part(2);
        }
    }
}

/// A rectangle of a canvas, in pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Area {
    /// Its left edge.
    pub(super) left: usize,
    /// Its top edge.
    pub(super) top: usize,
    /// Its width.
    pub(super) width: usize,
    /// Its height.
    pub(super) height: usize,
}

/// What a window shows, as the screen stores it: `0xRRGGBB` in each word, row after row. Kept so
/// a part that another window covered is drawn again without asking the program.
#[derive(Clone, Debug, Default)]
pub(super) struct Canvas {
    /// The pixels.
    pub(super) pixels: Vec<u32>,
    /// The width in pixels.
    pub(super) width: usize,
    /// The height in pixels.
    pub(super) height: usize,
}

impl Canvas {
    /// A black canvas of `width` by `height`.
    pub(super) fn new(width: usize, height: usize) -> Self {
        Self {
            pixels: vec![0; width * height],
            width,
            height,
        }
    }

    /// Makes it `width` by `height`, keeping the pixels that are in both sizes, so a window that
    /// grows does not flash black before the program draws again.
    pub(super) fn resize(&mut self, width: usize, height: usize) {
        let mut next = Self::new(width, height);
        let common = width.min(self.width);
        if common > 0 && height > 0 {
            for (to, from) in next
                .pixels
                .chunks_exact_mut(width)
                .zip(self.pixels.chunks_exact(self.width))
            {
                to[..common].copy_from_slice(&from[..common]);
            }
        }
        *self = next;
    }

    /// Draws `picture` with its top-left pixel at (`left`, `top`), leaving out what lies outside
    /// the canvas, and gives the part that changed, or `None` when nothing did.
    ///
    /// Cost: one pass over the pixels that show, about 1 ms for a million.
    pub(super) fn draw(&mut self, picture: &Picture<'_>, left: i64, top: i64) -> Option<Area> {
        let (columns, rows) = picture.size();
        let (first_column, left, width) = clip(left, columns, self.width)?;
        let (first_row, top, height) = clip(top, rows, self.height)?;
        for row in 0..height {
            let start = (top + row) * self.width + left;
            picture.row(
                first_row + row,
                first_column,
                &mut self.pixels[start..start + width],
            );
        }
        Some(Area {
            left,
            top,
            width,
            height,
        })
    }
}

/// Clips `length` pixels placed at `at` to a side of `limit` pixels: how many of the first to
/// leave out, where the rest starts and how many there are, or `None` when none show.
fn clip(at: i64, length: usize, limit: usize) -> Option<(usize, usize, usize)> {
    let skipped = usize::try_from(at.min(0).unsigned_abs()).ok()?;
    let start = usize::try_from(at.max(0)).ok()?;
    let shown = length.checked_sub(skipped)?.min(limit.checked_sub(start)?);
    (shown > 0).then_some((skipped, start, shown))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two rows of three pixels, every byte its own position.
    const BYTES: [u8; 18] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17];

    /// A picture is drawn where it is put, and what falls outside on any side is left out.
    #[test]
    fn a_picture_is_clipped_to_the_canvas() {
        let whole = Picture::new(&BYTES, [2, 3, 3], [9, 3, 1]);
        let mut canvas = Canvas::new(2, 2);
        let mut drawn = |left, top| {
            canvas.pixels.fill(0);
            let area = whole.and_then(|picture| canvas.draw(&picture, left, top));
            (
                area.map(|area| (area.left, area.top, area.width, area.height)),
                canvas.pixels.clone(),
            )
        };
        assert_eq!(
            drawn(0, 0),
            (
                Some((0, 0, 2, 2)),
                vec![0x0102, 0x03_0405, 0x09_0a0b, 0x0c_0d0e]
            )
        );
        assert_eq!(drawn(-2, 1), (Some((0, 1, 1, 1)), vec![0, 0, 0x06_0708, 0]));
        assert_eq!(drawn(1, -1), (Some((1, 0, 1, 1)), vec![0, 0x09_0a0b, 0, 0]));
        assert_eq!(drawn(2, 0), (None, vec![0; 4]));
        assert_eq!(drawn(-3, 0), (None, vec![0; 4]));
        assert_eq!(drawn(i64::MIN, i64::MAX), (None, vec![0; 4]));
    }

    /// A view that steps over columns shows only its own, and one its bytes do not hold is
    /// refused.
    #[test]
    fn a_view_steps_through_the_bytes() {
        let mut canvas = Canvas::new(2, 1);
        let view = Picture::new(&BYTES[..9], [1, 2, 3], [9, 6, 1]);
        assert!(view.is_some_and(|view| canvas.draw(&view, 0, 0).is_some()));
        assert_eq!(canvas.pixels, [0x0102, 0x06_0708]);
        assert!(Picture::new(&BYTES[..8], [1, 2, 3], [9, 6, 1]).is_none());
        assert!(Picture::new(&BYTES, [2, 3, 2], [9, 3, 1]).is_none());
        assert_eq!(Picture::extent([2, usize::MAX, 3], [9, 3, 1]), None);
        assert_eq!(Picture::extent([0, 3, 3], [9, 3, 1]), Some(0));
    }

    /// A canvas keeps what it held when its size changes.
    #[test]
    fn a_resized_canvas_keeps_its_pixels() {
        let mut canvas = Canvas {
            pixels: vec![1, 2, 3, 4],
            width: 2,
            height: 2,
        };
        canvas.resize(3, 1);
        assert_eq!(
            (canvas.pixels.as_slice(), canvas.width, canvas.height),
            (&[1, 2, 0][..], 3, 1)
        );
        canvas.resize(0, 0);
        canvas.resize(1, 1);
        assert_eq!(canvas.pixels, [0]);
    }
}
