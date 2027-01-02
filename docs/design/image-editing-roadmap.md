# Image editing roadmap: GIMP remade in Baryon

The chief designer's goal for row 4.8 (2026-12-09): remake the functionality and usability of
GIMP, the GNU Image Manipulation Program, in Baryon, "if that means scanning its code and
porting, or just recreating the functionality natively". Both halves are in scope and sized
separately: an **image library** any Baryon program can call, with no window, and the
**graphical editor** a user works in. This file is the plan from the study of row 4.8.1: what
is built, in which order, from which published sources, how it is checked against GIMP, and how
it reads in Baryon code. [`ROADMAP.md`](../../ROADMAP.md) holds every row's status; this file
cites rows and never copies their status.

The order, set by the chief designer on 2026-12-09: the three studies (Photutils 4.7.1, GIMP
4.8.1, PixInsight 4.9.1) first, then AstroBaryon (4.2), then the three tools. Row 4.8 builds
after AstroBaryon and after the graphics rows of 4.6 that the editor needs.

## The licence rule: a clean recreation

GIMP is licensed GPL-3.0-or-later, and the GEGL and babl libraries under it are LGPL. Baryon is
Apache-2.0 OR MIT ([decision 0055](../decisions/0055-dual-license.md)), which cannot take in
GPL or LGPL code. So:

- **No source code of GIMP, GEGL or babl is read**, by any contributor, for any row of 4.8. Not
  a file, not a merge request, not an excerpt in a forum post.
- **Each operation is recreated from a published source:** a paper, a standard, a textbook, a
  file-format specification, or GIMP's user manual where GIMP's behaviour has no published
  method. Each row's reference entry names its sources.
- **GIMP is run as a black box** to make reference images. Running a program copies none of it,
  and the scripts that drive it are written for Baryon.
- **Permissively licensed libraries that GIMP calls may be ported**, with their notices in
  [`THIRD-PARTY-NOTICES.md`](../../THIRD-PARTY-NOTICES.md), under
  [CONTRIBUTING rule 6](../../CONTRIBUTING.md#rule-6-few-dependencies): Little CMS (MIT) for
  colour management, dav1d (BSD-2-Clause) for AV1, and, if they are
  [asked for again](#from-the-example-editor-to-everyday-use), libmypaint (ISC) for MyPaint's brushes
  and HarfBuzz (Old MIT) for the scripts of India. Each licence is checked again when its row starts.
  Porting them also makes Baryon's numbers match GIMP's, since GIMP calls the same code.
- **GIMP's artwork is not copied**: icons, brushes, patterns, gradients, palettes and splash
  images are its contributors' work. Baryon draws its own.

Porting GIMP's own code would need a separate GPL-licensed package outside this repository. That
is the chief designer's decision, by card, and nothing in this plan assumes it.

## What the library covers

The image library is the one [D.34](../../ROADMAP.md#decisions-needed) names, which 4.6.3 starts
with PNG; row 4.8 adds GIMP's operations to it. Its rows, with the areas of GIMP's manual they
recreate:

| Row | Area | GIMP's manual |
| --- | --- | --- |
| 4.8.2 | Image model and colour spaces: RGB, grey and indexed; 8, 16 and 32-bit; linear and perceptual; sRGB, XYZ, Lab, LCh, HSV, HSL, CMYK | Image > Mode, Precision, Encoding; colour selectors |
| 4.8.3 | Tiled buffers and the operation graph: images larger than memory, mipmaps, region rendering, parallel tiles, non-destructive filters | GEGL's role, recreated from papers |
| 4.8.4 | ICC colour management: profiles, transforms, rendering intents, black point compensation, soft-proofing | Image > Color Management; View > Color Management |
| 4.8.5 | Colour and tone adjustments: levels, curves, balance, hue and saturation, exposure, auto, components, desaturate, map, threshold, posterize | Colors menu |
| 4.8.6 | Tone mapping, colour to grey, Retinex, dither | Colors > Tone Mapping, Desaturate, Dither |
| 4.8.7 | Convolution and blurs | Filters > Blur; Generic > Convolution Matrix |
| 4.8.8 | Enhance, edges, morphology, distance and normal maps, the à trous wavelet | Filters > Enhance, Edge-Detect, Generic |
| 4.8.9 | Geometric transforms and resampling | Transform tools; Image and Layer > Transform; Lens Distortion, projections |
| 4.8.10 | About 80 smaller filters | Filters > Distort, Light and Shadow, Noise, Artistic, Decor, Map, Combine, Web, Animation |
| 4.8.11 | Render filters, noise generators, gradients | Filters > Render; Gradient tool |
| 4.8.12 | Layers, groups, masks, blend and composite modes, layer effects | Layer menu; Layer Modes |
| 4.8.13 | Selections, channels, fuzzy and colour select, intelligent scissors, foreground matting | Selection tools; Select menu; Channels |
| 4.8.14 | Paths and vector layers, stroking and filling | Paths tool and dialog |
| 4.8.15 | Font files, shaping and text layout, text layers | Text tool |
| 4.8.16 | Brush engine, dynamics, paint tools, bucket fill, gradient fill, resource files | Paint tools; Brushes, Patterns, Gradients, Palettes |
| 4.8.17 | Clone, heal, perspective clone, smudge, dodge and burn, symmetry | Paint tools |
| 4.8.18 | XCF, read and written | Save, Open |
| 4.8.19 | Classic raster formats: BMP, GIF, PNM, PAM, PFM, TGA, QOI, Farbfeld, ICO, XPM, XBM, SGI, PCX, Sun, Radiance HDR, DDS | Import and Export |
| 4.8.20 | OpenEXR | Import and Export |
| 4.8.21 | WebP and JPEG 2000 | Import and Export |
| 4.8.22 | JPEG XL and AVIF | Import and Export |
| 4.8.23 | PSD and PSB (done by 4.8.23.1), OpenRaster, SVG rendering, PDF and PostScript export | Import and Export |
| 4.8.24 | DNG and demosaicing; Exif, XMP and IPTC metadata | Import; Image > Metadata |
| 4.8.25 | Command registry, plug-in protocol, batch processing | Procedure browser, plug-ins, batch mode |
| 4.8.26 | The reference-image suite against GIMP | (validation) |

PNG (4.6.3), JPEG (4.6.4), resizing with Pillow's filters (4.6.5) and TIFF (4.6.13, shared with
the PixInsight study) are rows of 4.6, not 4.8.

## What the editor covers

The editor is an application written in Baryon on the window, drawing, event and control rows
of 4.6. Its rows are what it needs beyond them:

| Row | Area |
| --- | --- |
| 4.8.27 | Editor shell: document model, undo and redo with history, image tabs and single-window mode, actions and shortcuts with command search, preferences, sessions |
| 4.8.28 | The canvas: GPU-drawn view with zoom, pan, rotate and flip, colour-managed display, rulers, guides, grid, snapping and overlays; the PixInsight study's image windows reuse it |
| 4.8.29 | Controls beyond 4.6.10: menus, toolbars, dockable and tabbed panels, tree and list views with thumbnails, slider-spin fields, colour wheel, curve and gradient editors, tooltips, themes, high-DPI |
| 4.8.30 | Tool framework and on-canvas tools: handles, live previews, in-place text editing with input methods |
| 4.8.31 | Painting input: tablet pressure, tilt and eraser on X11, Wayland and macOS; brush outline; symmetry |
| 4.8.32 | Dockable dialogs: layers, channels, paths, histogram, navigation, undo history, colours, brushes, patterns, gradients, palettes, fonts, tool options |
| 4.8.33 | Filter and adjustment dialogs with live preview, the non-destructive filter stack, a filter browser, presets |
| 4.8.34 | System integration: file dialogs, clipboard, drag and drop, printing, the display's colour profile, recent files, crash recovery |
| 4.8.35 | The editor's user manual and the transition guide from GIMP |

**Usability** means a GIMP user finds what they know: the same menus in the same places, the same
tools with the same single-key shortcuts, tool options beside the toolbox, dockable dialogs,
single-window mode, live previews and a searchable command list. Menus and shortcuts are
interface conventions, not code, and are recreated. A second shortcut set, matching the
single-key shortcuts other editors use, can be chosen in Preferences; GIMP's set stays the
default (the chief designer, 2026-12-09, card 147; row 4.8.27).

## From the example editor to everyday use

The example [`photo_editor`](../examples/photo_editor/main.byn) and
[`images.editing`](../reference/image-editing.md) under it already open, paint, select, filter,
layer, move, write, crop, scale, undo and save. This list is what still stands between them and the
everyday work people do in GIMP. The order is a judgement, from GIMP's own tutorials and menus and
not from a count of users: what most photographs need comes first.

| Order | Row | What a person cannot do yet |
| --- | --- | --- |
| 1 | 4.8.81 | See a colour change or a filter on the picture before keeping it, and set more than one strength: levels, curves, hue |
| 2 | 4.8.82 | Cut, copy and paste, inside a picture, between two, and with other programs |
| 3 | 4.8.83 | Hide a part of a layer with a mask, and change the mask later |
| 4 | 4.8.84 | Scale or turn one layer |
| 5 | 4.8.85 | Clone, heal, smudge, dodge and burn. The library does these; the editor has no tool for them |
| 6 | 4.8.86 | Select along a free line, or add to a selection |
| 7 | 4.8.87 | Fill an area with a click, or lay a gradient |
| 8 | 4.8.88 | Change the words of a text, or its font |
| 9 | 4.8.89 | Edit for long: every step stays in memory, 96 MB for a filter on 24 million pixels |
| 10 | 4.8.90 | See the colours that a camera or a wide-gamut screen means |
| 11 | 4.8.91 | Choose the quality of a JPEG file, or keep its Exif notes |
| 12 | 4.8.110, 4.8.112 | Open or save WebP |
| 13 | 4.8.116, 4.8.92 | Keep groups, or more than 8 bits for a colour |
| 14 | 4.8.93 | Work with layers as small pictures, single keys for the tools, and several pictures open |
| 15 | 4.8.94 | Line things up by guides |
| 16 | 4.8.106 | Merge a layer down onto the one below |
| 17 | 4.8.131 | Add many layers to a large picture: a clear one takes 96 MB for 24 million pixels |
| 18 | 4.8.134 | Paint with GIMP's brush files, or any tip but a round one |
| 19 | 4.8.138 | See how large the brush is, and change it by a key, also on large pictures |
| 20 | 4.8.140 | Change colours on a layer of their own and come back to the settings, or give a layer a shadow or an outline |
| 21 | 4.8.144 | Begin with an empty picture, bring one to the size a page asks for, and find what GIMP has |
| 22 | 4.8.145 | Make a horizon level |
| 23 | 4.8.148 | Take a tint, noise or a sharp background out of a photograph |
| 24 | 4.8.152 | Come back to an outline drawn by hand, also one from a file of GIMP's or Photoshop's |
| 25 | 4.8.153 | Cut a smooth shape out by hand, or draw a smooth line |
| 26 | 4.8.157 | Keep an outline that took long to draw, also one from a file of GIMP's or Photoshop's |
| 27 | 4.8.160 | Cut a thing out by its edges: a few points on it, or a rough selection round it |
| 28 | 4.8.161 | See whether a picture is too dark, or its light parts have burnt out |
| 29 | 4.8.163 | Make a small PNG file for a page or a letter |
| 30 | 4.8.167 | Set how a layer of a Photoshop file mixes, or make a hole in the layers below |
| 31 | 4.8.168 | Give a photograph the look that a `.cube` file holds |
| 32 | 4.8.136 | Paint with the pen of a tablet, whose pressure counts |
| 33 | 4.8.170 | Push, grow, shrink or swirl a part of a picture under the brush |
| 34 | 4.8.174 | Empty edges cut off, also between things, and half clear pixels made clear or solid |
| 35 | 4.8.5.10, 4.8.165 | Open the dark parts of a photograph, or take red eyes out |
| 36 | 4.8.10.6 to 4.8.10.8 | The filters of the menu Distorts: first those that move pixels, then relief, prints and tiles, then wind, cloth and paper |
| 37 | 4.8.10.9, 4.8.10.10 | The filters of the menu Map: first those that show a picture through another, a sphere or a formula, then those that lay it in pieces |
| 38 | 4.8.10.11 to 4.8.10.13 | The filters of the menu Light and Shadow: first light in a photograph, then the shadows, glows and edges of shapes, then lamps, with Map Object |
| 39 | 4.8.105 | Edit a picture larger than memory |
| 40 | 4.8.298 | Find unsaved work again after a crash, and open a recent file |

Each is one piece, finished with its documentation and tests before the next begins, and most add a
little to `images.editing` and the rest to the example. They take the parts of the larger rows below
that everyday work needs, and those rows keep the rest. The editor draws with the CPU until 4.6.7
exists.

Three things that people also ask of an editor are in none of the rows above:

- **Texts in Arabic, Hebrew and the scripts of India** (4.8.15). Arabic and Hebrew come first, written
  from Unicode's and OpenType's public specifications. Whether the scripts of India come by a port of
  HarfBuzz, by HarfRust or not at all is asked when they come up.
- **MyPaint's brushes** (4.8.17). Nearly all of them need a pen's pressure, so brush files in the
  editor's window and pressure on Linux and a Mac come first, and the port is asked again then.
- **Fattal's tone mapping** (4.8.6), which waits for a decision about a licence.

## Build order

Sizes are the study's estimates, in expert weeks.

1. **Library core, about 41 weeks:** 4.8.26 first, so each later row adds its reference cases as
   it lands; then 4.8.2, 4.8.3, 4.8.5, 4.8.7, 4.8.9, 4.8.12. With PNG, JPEG and TIFF from 4.6,
   a program can open a photograph or a FITS image, adjust it, blur, transform and layer it,
   and save it, in linear `f32`, at any size.
2. **Selection and painting, about 14 weeks:** 4.8.13, 4.8.16.
3. **Editor prototype, about 32 weeks**, once 4.6.6, 4.6.7, 4.6.8 and 4.6.10 exist: 4.8.29,
   4.8.27, 4.8.28, 4.8.33. It opens, views, adjusts, selects, paints, layers, undoes and
   exports. Steps 1 to 3, about 87 weeks, are the usable prototype. Steps 1 and 2 are part of
   release 1.0.0; the editor follows it, with the 4.6 rows it needs (the chief designer,
   2026-12-23).
4. **Library depth, about 50 weeks:** 4.8.4, 4.8.8, 4.8.6, 4.8.14, 4.8.15, 4.8.11, 4.8.10.
5. **Files, about 57 weeks:** 4.8.18 (after 4.8.12 to 4.8.15, whose contents XCF stores),
   4.8.19, 4.8.24, 4.8.20, 4.8.21, 4.8.23.
6. **Editor depth, about 45 weeks:** 4.8.30, 4.8.32, 4.8.31, 4.8.34, 4.8.17, 4.8.25, 4.8.35.
7. **Last, about 32 weeks:** 4.8.22, the modern codecs, which few GIMP users need first.

4.8.35, the manual and transition guide, grows with every editor row and is finished in step 6.

The total is about 270 weeks: about 206 for the library and about 66 for the editor. The
prerequisites below are not counted, since 4.6 builds them for the black hole programs anyway.

## Prerequisites in other rows

| Row | Needed for |
| --- | --- |
| 4.6.3 PNG, 4.6.4 JPEG, 4.6.13 TIFF | Reading and writing the everyday formats |
| 4.6.5 image operations | Resize kernels that 4.8.9 reuses |
| 3.22.1 the `scipy.ndimage` subset | Generic convolution, rank filters and morphology, which 4.8.7 and 4.8.8 extend rather than duplicate |
| 4.6.6, 4.6.7, 4.6.8, 4.6.10 | Windows and input, GPU drawing, event handlers, basic controls for the editor |
| 4.5.1, 4.5.2 | The GPU backend under 4.6.7 |
| D.30 to D.35 | The graphics decisions 4.6 waits on |
| Idea I.508 | Struct field reflection, for generated filter dialogs and saved presets (4.8.33); the PixInsight study cites it too |

## How the library reads in Baryon

The module is `images` and keeps Pillow's names where Pillow has them
([decision 0102](../decisions/0102-image-library-named-images.md)). The other names below are
illustrative: each row settles its own signatures.

```python
from images import Image, Document


def main() -> None:
    photo = Image.open("harbour.jpg")
    work = photo.to_linear(f32)
    work = work.levels(low=0.02, high=0.97, gamma=1.1)
    work = work.curves([(0.0, 0.0), (0.25, 0.20), (0.75, 0.82), (1.0, 1.0)])
    glow = work.gaussian_blur(sigma=6.0)

    document = Document.from_image(work)
    document.add_layer(glow, name="glow", mode="screen", opacity=0.35)
    document.flatten().to_srgb(u8).save("harbour-glow.png")
    document.save("harbour.xcf")
```

What a scientist gains over GIMP: an image's pixels are an array, so array code and image
operations mix with no copy, and a pipeline runs over a directory of files in parallel:

```python
from images import Image


def main() -> None:
    frame = Image.open("m31.tif")
    pixels: Array[f32, 3] = frame.pixels
    pixels -= pixels.min()
    stretched = Image.from_array(pixels).curves([(0.0, 0.0), (0.1, 0.5), (1.0, 1.0)])
    stretched.unsharp_mask(radius=2.0, amount=0.6).save("m31-sharp.png")
```

Modes, interpolations and other choices are strings that only accept the listed values,
`Literal[...]` parameters as `solve_ivp`'s `method=` takes them (row 1.7.19).

## Validation against GIMP

Every row ships reference cases, and none is `Done` without them.

- **The oracle is GIMP 3.2.2**, run headless outside the repository from Ubuntu 26.04's packages,
  with the GEGL 0.4.70 and babl 0.1.124 they depend on. It was planned as 3.2.8, the latest; the
  packages are easier to get again, and a later version of 3.2 can take its place. Scripts written
  for Baryon call each operation at fixed parameters on fixed inputs and export the results, in
  32-bit float for float paths and 8 or 16-bit integer for integer paths. The scripts, GIMP's
  version and the outputs are committed beside the tests, as the oracle fixtures are, so anyone can
  regenerate them.
- **Inputs** are small: synthetic gradients, edges, noise and colour charts generated by a
  committed script, and a few photographs whose licence permits it, listed in
  `THIRD-PARTY-NOTICES.md`. Large-image cases are generated at test time, not committed.
- **Pass marks**, by kind of operation:
  - integer paths, such as levels on 8-bit data: equal;
  - pointwise float operations and blend modes: within 1e-5 of GIMP's value on a scale of 1;
  - neighbourhood filters: largest difference under 1/1024, or PSNR above 60 dB;
  - resampling: PSNR above 50 dB and no new overshoot at edges;
  - colour conversions: within 0.01 ΔE2000 of values computed in `f64` from the standards;
  - random and artistic filters (Dissolve, noise, plasma, Cubism): Baryon's own seeded
    generator, checked by statistics, such as histogram and spectrum, not by pixels;
  - where GIMP's method is unpublished and Baryon's differs: SSIM above 0.98, a picture sheet
    reviewed once, and the difference written in the reference entry.
- **Files** are checked both ways: files GIMP wrote read in Baryon, files Baryon wrote opened in
  GIMP, and public conformance suites where they exist, such as PngSuite, the JPEG XL and AV1
  conformance streams, the OpenEXR test images and XCF files from GIMP 2.10 and 3.2.
- **The editor** is checked by replayed input events and canvas screenshots compared by pixels,
  and by a task list from GIMP's own tutorials (crop, rotate, levels and export; a layer-mask
  composite; a foreground-select cut-out; a heal retouch; a text poster) done in both
  programs, counting the steps.
- **Speed** is measured against GIMP's batch mode on large images, such as a Gaussian blur, a
  levels change and a rotation of a 20,000 by 20,000 `f32` image, in `bench/`.

The suite is `crates/driver/tests/build/gimp_images.rs`, with its files and scripts in
[`crates/driver/tests/fixtures/gimp`](../../crates/driver/tests/fixtures/gimp/README.md). The oracle
tests in `crates/driver/tests/oracle/` are Neon's lane ([agent lanes](../agent-lanes.md)).

## Documentation is a deliverable

No row is `Done` without its reference entry, naming the published sources of each operation,
a worked example run in CI, and its entry in the transition guide from GIMP, which maps each of
GIMP's menu paths to the Baryon call and to the editor's menu. Departures from GIMP are listed
as current limits, worded as the AstroBaryon roadmap words them.

## Where Baryon should beat GIMP

- **Headless and batch first.** Every operation is a library call, runnable in a compiled
  program with `prange`, where GIMP's scripting crosses a process boundary for each call.
- **Images larger than memory**, kept on disk by `scratch` where they do not fit, with `f64` available where science
  needs it.
- **No copy between images and arrays**, so image editing and numerical work share one program.

## Open decisions

- **D.34**, decided by the chief designer on 2026-12-23: the image library is `images`, with
  Pillow's names ([decision 0102](../decisions/0102-image-library-named-images.md)). This plan adds
  GIMP's operations to that library rather than starting a second one.
- **D.37**, decided by the chief designer on 2026-12-09: the editor lives in a separate
  repository in the organisation and depends on released Baryon, as later applications, the
  black hole programs (4.6.11, 4.6.12) included, will. Its name is still open; it cannot be
  called GIMP.
- **D.38**, decided by the chief designer on 2026-12-09: HEIC, whose HEVC coding is covered by
  patent pools, is not read. The reference tells users to convert such files to AVIF, JPEG XL,
  PNG or TIFF first.

## Not planned

- Running Script-Fu, Python-Fu or GIMP plug-ins: that is interop, which comes last.
- HEIC (D.38).
- PDF and PostScript import, which needs a PDF or PostScript renderer of its own.
- WMF import, raw camera formats other than DNG, and C-source, header, HTML-table and ASCII-art
  export.
- Translating the editor into other languages, until Baryon has a translation framework.

## Risks and open estimates

- **Breadth.** About 150 filters, 50 colour operations, 40 tools and 60 layer modes, each with a
  dialog. The long tail (4.8.10) is plus or minus 50%.
- **Codecs.** JPEG XL and AV1 decoders are each larger than any format Baryon reads today; 4.8.22
  could grow, and it is last for that reason.
- **Text.** The scripts of India are the open end of 4.8.15; Arabic and Hebrew are bounded by their
  specifications.
- **Unpublished methods.** A few GIMP operations, such as LoHalo's downsampling, have no published
  description; Baryon documents its own method there, and the reference images show how close
  it is.
