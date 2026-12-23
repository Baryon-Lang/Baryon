# 0102. The image library is `images`, with Pillow's names

Status: Accepted (chief designer, 2026-12-23)
Date: 2026-12-23
Roadmap: D.34, 4.6.3, 4.8.2

## Context

Roadmap 4.6.3 starts a library that opens, changes and saves pictures: PNG first, then JPEG, TIFF
and resizing. The operations of the image editor (row 4.8), such as layers, blend modes, curves
and painting, join the same library
([plan](../design/image-editing-roadmap.md)). D.34 asked what the library is called, and whether
it keeps the names of Pillow, the image library Python programs use.

Three earlier choices bear on it. No Baryon name has "py" in it
([decision 0054](0054-scipy-module-names.md)). AstroBaryon keeps AstroPy's names wherever the
behaviour is the same ([decision 0039](0039-astrobaryon-keeps-astropy-names.md)), and `byplot`
keeps matplotlib's ([decision 0046](0046-plotting.md)). The name `image` is taken by an internal
library file that draws plots.

Pillow 13.0.0 was also run to see what its names stand for. It has no 16-bit colour image: it
opens a 16-bit RGB PNG file as 8-bit without a warning, and refuses to make an image from a 16-bit
or float colour array. Rows 4.6.3 and 4.8.2 need both.

## Decision

The chief designer chose on 2026-12-23 (card 261, "Images, with Pillow's names"):

1. **The module is `images`**: `from images import Image`.
2. **Names are Pillow's where Pillow has them** and the behaviour is the same: `Image.open`,
   `resize`, `crop`, `paste`, `convert`, `save`, `size`, `mode`. As in Pillow, `size` is
   `(width, height)`, the opposite order of an array's shape.
3. **Operations Pillow does not have get names of their own**, such as those of row 4.8.
4. **A 16-bit colour file keeps its 16 bits.** The reference lists this as a difference from
   Pillow.

This record does not settle how a program reads an image's pixels as an array of a type it
chooses, or what the modes deeper than Pillow's are called. Those go to the chief designer once a
prototype shows what the compiler allows.

## Alternatives considered

- **`images` with names of our own**, built around arrays: `image.height`, `image.pixels`, and
  sizes in the order of an array's shape. Cleaner beside array code, but every Pillow program and
  tutorial would need rewriting.
- **A module called `pillow`**, with Pillow's names. It suggests a complete copy of Pillow, and
  borrows another project's name for a library that will hold much that Pillow does not.

## Consequences

- A Pillow program moves over by changing its import and the few lines the reference lists.
- The library takes on Pillow's oddities, such as `"L"` for grey, and mixes borrowed names with
  new ones.
- A program's own `images.byn` must be renamed, as for any standard module.
