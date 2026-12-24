# 0109. scikit-image's functions are in one module, `images.analysis`

Status: Accepted by the chief designer on 2026-12-24, while the image library is a preview
Date: 2026-12-24
Roadmap: 4.8.42, 4.8.43, 4.8.44

## Context

Programs that find and measure things in pictures are mostly written with scikit-image. It spreads
some 450 functions over about a dozen modules: `skimage.filters`, `measure`, `segmentation`,
`morphology`, `feature`, `exposure` and others. They work on arrays, not on picture objects.

[Decision 0102](0102-image-library-named-images.md) gives `images` Pillow's names, and lets names
from elsewhere in only where Pillow has none. `images.filters` exists and holds functions on `Image`
that do other work, so scikit-image's `filters` cannot be copied as it is. In scikit-image 0.26.0
three names stand for two functions each: `disk` (a footprint in `morphology`, the pixels of a disc
in `draw`), `ellipse` (the same two) and `wiener` (in `filters` and in `restoration`).

## Decision

1. **One module, `images.analysis`,** holds scikit-image's functions under scikit-image's names,
   with its order of arguments and its defaults.
2. **They take and give arrays**, `Image.to_array(u8)` being the way from a picture. `u8` runs from
   0 to 255 and `f64` from 0 to 1, as in scikit-image.
3. **Of two functions with one name, the one the tutorials use more keeps it:** `disk` is the
   footprint, `ellipse` the pixels of an ellipse, `wiener` the one of `restoration`. The other takes
   the name of its part in front: `draw_disk`, `footprint_ellipse`, `filter_wiener`. The reference
   says so at the plain name.
4. **A calculation `ndimage` or `photutils` has already is called, not written again.** Their own
   names stay SciPy's and Photutils'.
5. **It is a preview**, outside the promise of [decision 0105](0105-what-1-0-0-promises.md).

## Alternatives considered

- **scikit-image's layout**, `images.measure`, `images.segmentation` and so on. A program would keep
  the last word of each import, but `filters` would need another name, and a reader has to know
  which of a dozen modules holds a function.
- **`ndimage`**, beside SciPy's functions. `label` and `sobel` exist there with other defaults and
  another scale, so one of each pair would have to change its name.

## Consequences

- One import line brings every function, and the reference needs a table from scikit-image's import
  lines to this one.
- `images.analysis.sobel` and `ndimage.sobel` differ as `skimage.filters.sobel` and
  `scipy.ndimage.sobel` do. Each one's documentation names the other.
- The file grows with every function added. It only re-exports, so it can be split later.
