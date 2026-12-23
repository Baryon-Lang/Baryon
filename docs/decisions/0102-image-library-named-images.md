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

How a program reads an image's pixels, and what the modes deeper than Pillow's are called, was
settled later, in the amendments below.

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

## Amendment 1: pixels and deep modes

The chief designer chose on 2026-12-23 (card 265, "Accept all five"):

1. **Pixels come out by naming the number type:** `image.to_array(u16)`. It takes `u8`, `u16` or
   `f32`, gives height by width by channels, and copies
   ([decision 0096](0096-fields-trait-and-options-structs.md), as amended).
2. **The numbers cover the type's whole range:** white is 255 in `u8`, 65535 in `u16` and 1.0 in
   `f32`, whatever the file held.
3. **`Image.fromarray(pixels)`** makes an image of an array of the same three types.
4. **Deep modes add a suffix to Pillow's codes:** `"RGB;16"` for 16 bits and `"RGB;F"` for float.
   16-bit grey keeps Pillow's `"I;16"`.
5. **Errors are Pillow's:** `OSError` for a file that cannot be read or a mode its format cannot
   hold, `ValueError` for an unknown mode or file extension.

## Amendment 2: how a program calls the tools

Accepted on 2026-12-23 (card 277, "Accept all seven"). What Pillow has on its image, and what changes
the picture itself, is a method; GIMP's operations are functions. So:

1. **Filters and blend modes are functions in modules of their own**, `images.filters` and
   `images.layers`: `gaussian_blur(photo, 14.0)`. A program's own filter is called the same way, and a
   new family of filters never touches `Image`.
2. **Drawing is on the image itself:** `image.line(...)`, `image.rectangle(...)`,
   `image.ellipse(...)`, with Pillow's arguments in Pillow's order.
3. **A colour is text, as Pillow reads it:** a CSS name, `"#ff8800"` or `"rgb(255, 136, 0)"`.
4. **`image.offset(x, y)`** moves a picture round, so that what leaves on one side comes back on the
   other.
5. **`Image.save_all(path, frames, duration, loop)`** saves an animation.
6. **A part of a picture is a `Selection`**, a value of its own in `images.selections`.
7. **A move is a `Transform` value and one function, `resample`**, in `images.transforms`. Places
   there count from the middle of the first pixel, where `image.rotate` counts from its corner, as
   Pillow does: half a pixel apart.

## Amendment 3: opening and saving files

Accepted on 2026-12-23:

1. **`Image.open` turns a photograph upright** as its orientation note says. `upright=False` gives it
   as stored, which is what Pillow gives.
2. **A picture of more than 178,956,970 pixels is refused**, Pillow's number, in every format.
   `max_pixels` says otherwise for one call, and there is no global setting.
3. **`image.save("photo.jpg", quality=75)`** has Pillow's name and default. Alpha, 16 bits and
   floats are an error for JPEG, because dropping them silently loses data.

Two details follow from these. A page of a TIFF file is an argument, `page=1`, like the others,
where Pillow keeps a place in an open file. TIFF is written with deflate, which every reader today
knows and which loses nothing.

## Amendment 4: palettes

Accepted on 2026-12-23: a file with a palette opens in Pillow's mode `"P"`, and saving keeps the
palette. `to_array` gives the colours, by amendment 1. `image.indexes()`, `image.palette()` and
`Image.from_indexes(indexes, palette)` are our own names, since Pillow gives the parts only as lists
and through NumPy.

An operation that makes colours the palette may not hold gives a picture of colours. Pillow instead
takes the nearest pixel or the nearest colour in the palette, which looks wrong and says nothing.

## Amendment 5: the white of Lab colours

Accepted on 2026-12-23: Lab and LCh numbers are against D50, as in Pillow and in ICC profiles, and
against D65 by name: `Model.LAB_D65` and `Model.LCH_D65`, for numbers from scikit-image and tables
of screen colours.
