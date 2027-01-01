# What images hold in every mode

The list [`../../build/images.rs`](../../build/images.rs) checks `images` against (roadmap 4.6.3.3,
4.6.4.4, 4.6.5.1, 4.6.5.2, 4.6.5.4, 4.6.13.3 and 4.8.19.7).
4.6.5.1, 4.6.5.2 and 4.6.5.4).
4.6.4.4, 4.6.5.1, 4.6.5.2, 4.6.5.4, 4.6.13.3, 4.8.2.3 and 4.8.19.7).

| File | What it is |
| --- | --- |
| `modes.txt` | For each of the 155 PNG files of [`../png/images.txt`](../png/README.md), the mode it opens in and the CRC-32 of its samples in each of the 12 modes. Pillow 13.0.0 makes the changes among 8-bit modes; it has no 16-bit or float colour, so NumPy makes the others, from the rules [the reference](../../../../../docs/reference/images.md) states |
| `modes.byn` | The program that opens each file, converts it to every mode, and saves it and opens it again in each one PNG can hold |
| `channels.byn` | The program that takes one channel out of a picture in every mode and puts another alpha in |
| `numbers.byn` | The program that changes every 8-bit and 16-bit value to the other types and back, and tries each error |
| `pieces.byn` | The program that saves and opens pictures larger than one piece of the compressor |
| `mixes.byn` | The program that compares pasting through a mask, `blend` and `offset` with what they are defined as |
| `turns.txt` | 19 small JPEG and TIFF files with a note that says how the camera was held, a damaged one among them, and what Pillow makes of each |
| `pages.txt` | A TIFF file of two pages that Pillow wrote |
| `files.byn` | The program that opens these, saves every mode as TIFF and two as JPEG, and tries the size limit and each error |
| `classic.byn` | The program that opens the files of [`../classic`](../classic/README.md), and saves and opens every mode in each older format |
| `classic_printed.txt` | What it prints: for each format the modes it takes, `=` when mode and samples come back the same |
| `palettes.byn` | The program that saves, moves, draws on and filters pictures with a palette, and chooses palettes |
| `palettes_printed.txt` | What it prints |
| `sizes.txt` | What Pillow makes of 565 resizes, crops, pastes and turns of small pictures of noise: a CRC-32 for 8 bits, the samples for 16-bit and float |
| `sizes.txt` | What Pillow makes of 619 resizes, crops, pastes and turns of small pictures of noise: a CRC-32 for 8 bits, the samples for 16-bit and float |
| `sizes.byn` | The program that does the same and compares |
| `shapes.txt` | 617 lines, rectangles and ellipses, and the CRC-32 of a small picture on which Pillow drew each |
| `arcs.txt` | 821 arcs, chords, slices of a pie and polygons and the CRC-32 of the picture Pillow 13.0.0 draws of each, by `record_arcs.py` |
| `places.txt` | 411 calls of `Image.transform`, and the CRC-32 of the picture Pillow 13.0.0 makes by each, by `record_places.py` |
| `rounded.txt` | 644 rectangles with round corners and the CRC-32 of the picture Pillow 13.0.0 draws of each, by `record_rounded.py` |
| `regular.txt` | 400 polygons of equal sides and the CRC-32 of the picture Pillow 13.0.0 draws of each, by `record_regular.py` |
| `colors.txt` | 158 colours written as text, and the samples Pillow gives each in 4 modes |
| `shapes.byn` | The program that draws the shapes and colours and compares, and tries `offset` and the errors |
| `arcs.byn` | The program that draws those of `arcs.txt` and compares, and tries each kind of colour and the errors |
| `places.byn` | The program that makes the calls of `places.txt` and compares, and tries the other depths, a palette and the errors |
| `rounded.byn` | The program that draws those of `rounded.txt` and compares, and tries each kind of colour and the errors |
| `regular.byn` | The program that draws those of `regular.txt` and compares, and tries each kind of colour and the errors |
| `photo_jobs.byn` | The program that changes one channel with `levels` and `curves` in every kind of mode, selects by whole numbers and prints bounds |
| `shortcuts.byn` | The program that compares the shorter ways of layers, pasting, brushes, `threshold` and `resample` with the general ones |
| `animation_times.byn` | The program that writes animations whose pictures show for times of their own, and reads the times |
| `three.gif` | Three pictures of one colour each, for a minute each, which `Image.save_all` wrote |
| `animations.byn` | The program that writes animations and their samples, which [`../../build/images_gif.rs`](../../build/images_gif.rs) reads back |
| `record.py` | The script that writes `modes.txt` |
| `record_files.py` | The script that writes `turns.txt` and `pages.txt` |
| `record_sizes.py` | The script that writes `sizes.txt` |
| `pillow.byn` | The program that calls every filter and function of `images.ImageFilter`, `ImageOps`, `ImageEnhance` and `ImageChops`, and the methods of `Image` beside them |
| `pillow.txt` | What it prints, a CRC-32 for each result, as Pillow makes them |
| `record_pillow.py` | The script that writes `pillow.txt` |
| `pillow_deep.byn` | The program that compares the same calls in 8 bits, 16 bits and floats, and tries the errors |
| `pillow_methods.byn` | The program that calls Pillow's `reduce`, `composite`, `alpha_composite`, `getextrema`, `getcolors`, `rotate` with a colour, `convert` with a matrix and `ImageStat`, and draws in colours of numbers |
| `pillow_methods.txt` | What it prints, as Pillow gives it |
| `record_pillow_methods.py` | The script that writes `pillow_methods.txt` |
| `pillow_methods_deep.byn` | The program that tries the same on 16 bits, floats and palettes, and each error |
| `pillow_methods_deep.txt` | What it prints, worked out by hand |
| `record_shapes.py` | The script that writes `shapes.txt` and `colors.txt` |
| `record_arcs.py` | The script that writes `arcs.txt` |
| `record_places.py` | The script that writes `places.txt` |
| `record_rounded.py` | The script that writes `rounded.txt` |
| `record_regular.py` | The script that writes `regular.txt` |
| `filters.byn` | The program that checks `images.filters` and `images.layers` as a program calls them; the maths behind them is checked in [`../gimp`](../gimp/README.md) |
| `adjust.byn` | The program that checks the colour adjustments of `images.filters` one pixel at a time: what each gives, that all depths agree, and each error |
| `balance.byn` | The same for the colour adjustments that look at the whole picture |
| `middles.byn` | The program that checks the median by which `noise_reduction` measures noise |
| `seamless.byn` | The program that checks the short way from light to a grey sample against the powers, and Tileable Blur and Box Blur from the samples against those of a float picture |
| `turned_ways.byn` | The program that checks `Image.transform` of a wide picture against that of its narrow parts, and every 8-bit colour multiplied by every alpha and divided by it |
| `tiled.byn` | The program that checks that White Balance and Stretch Contrast, which look up the samples of a large picture, make of each of its tiles what they make of the tile alone, and that Selective Blur makes of a wide picture what it makes of its parts |
| `range_maths.byn` | The program that prints what `images_range.byn`, `images_stress.byn` and `images_dither.byn` make of a picture of random light, for comparison with NumPy |
| `range.byn` | The program that checks tone mapping, `stress`, `color_to_grey`, `retinex` and `dither` of `images.filters`: all depths, alpha, grey, what each is for, and every error |
| `areas.byn` | The program that checks the blurs and area filters of `images.filters`: what each makes of a bright speck, that a flat picture stays flat, that all depths agree, and each error |
| `detail.byn` | The program that checks the filters of `images.filters` for edges, detail and noise: what each makes of a bright speck, that all depths agree, what the measuring ones give, and each error |
| `gauss.byn` | The program that compares the fast `gaussian_blur` with slower ways to the same numbers, and the filters that use tables with the formulas |
| `ranks.byn` | The program that compares the two ways `median_blur` finds a median, by counting and by sorting |
| `clean.byn` | The program that compares the filters of `images_clean.byn` and `images_nearer.byn` with the `clean_*.npy` files, and checks what must hold for any picture |
| `clean_in.npy`, `clean_planes.npy`, `clean_quiet.npy`, `clean_neighbors.npy` | A picture of random numbers with a brighter block, its wavelet planes, and what noise reduction and Symmetric Nearest Neighbour make of it |
| `clean.py` | The script that writes those four with NumPy and SciPy |
| `print.byn`, `print.txt` | The program that reads the sizes in print of the files `print-*`, writes them in every format and damages them, and what it prints |
| `print-*` | Small files with a size in print, which `print.py` had Pillow and GIMP write |
| `noise.byn` | The program that compares the filters of `images_noise.byn` with `noise.npy`, measures how strong the noise is, and checks that its tables change no sample |
| `noise.npy` | What eight cases of those filters make of half of `clean_in.npy` |
| `noise.py` | The script that writes it with NumPy, whose `Philox` gives the same draws |
| `select.byn` | The program that compares `images_select.byn` and `images_masks.byn` with the other `select_*.npy` files, and checks what must hold for any selection |
| `select_soft.npy`, `select_masks.npy`, `select_colors.npy`, `select_alike.npy` | A soft selection at random, what each command makes of it, a picture of few colours, and what is selected in it by colour |
| `select.py` | The script that writes those four with NumPy, SciPy and scikit-image |
| `scissors.byn` | The program that compares the ways `images_scissors.byn` finds with `scissors_costs.npy`, and follows a circle in noise |
| `scissors_in.npy`, `scissors_costs.npy` | A small noisy picture, and what the cheapest way from one pixel to each other costs after three blurs |
| `scissors.py` | The script that writes those two with NumPy and SciPy |
| `exif.byn` | The program that reads, tidies, writes and damages the notes of a camera with `images.exif` |
| `exif_low.jpg`, `exif_high.jpg` | A photograph that lies on its side, with the same notes in both orders of bytes, a place and a small copy |
| `record_exif.py` | The script that writes those two files with Pillow |
| `webp.byn` | The program that opens every WebP file of `webp.npy`, compares it with `webp_colors.npy`, and damages it |
| `webp.npy`, `webp_colors.npy` | The bytes of 45 small WebP files, one after another, and the samples that Pillow reads from them |
| `notes.webp` | A small one with a colour profile and a camera's notes that say to turn it |
| `webp_saved.byn` | The program that writes the pictures of `webp.npy`, and others, as WebP without loss and opens them again |
| `record_webp.py` | The script that writes those three with Pillow, NumPy and a small maker of odd lossy pictures |
| `captions.byn` | The program that reads, writes, edits and damages what is written about a picture, with `images.captions` and an `Editor` |
| `captions.npy`, `captions_sizes.npy` | The bytes of 12 small pictures with such texts, one after another, and how many each has |
| `record_captions.py` | The script that writes those two with NumPy and Pillow |
| `exr.byn` | The program that opens every OpenEXR file of `exr.npy`, compares its channels with `exr_channels.npy`, and damages it |
| `exr.npy`, `exr_sizes.npy`, `exr_channels.npy` | The bytes of 34 small OpenEXR files, one after another, how many each has, and the numbers that the official library reads from them |
| `exr_black.npy` | The bytes of an OpenEXR file of 6000 by 40 black pixels, packed as small as any can be |
| `exr_saved.byn` | The program that writes OpenEXR files and opens them again |
| `record_exr.py` | The script that writes those three with NumPy and OpenEXR 3.5.5 |
| `profiles.byn` | The program that compares `images.profiles` with the `profiles*.npy` files, and checks files, damaged bytes and what is refused |
| `profiles.npy`, `profiles_in.npy`, `profiles_to.npy`, `profiles_from.npy` | 36 colour profiles made for the test, a small picture, and what Little CMS 2.19 makes of it, into sRGB and out of it |
| `record_profiles.py` | The script that makes those profiles and writes the four files with Pillow's Little CMS |
| `proofs.byn` | The program that compares `Proof` with the `proofs*.npy` files, and checks the mark, damaged bytes and what is refused |
| `editing_proofs.byn` | The program that holds what an `Editor` shows in print against `Proof.shown`, and checks that samples and files stay |
| `proofs.npy`, `proofs_in.npy`, `proofs_to.npy`, `printer.icc` | Five profiles of made-up printers, one for each kind of table, a small picture, how it looks printed by Little CMS 2.19, and the first of the profiles for the reference page |
| `record_proofs.py` | The script that makes those profiles and writes the files with Pillow's Little CMS |
| `editing_profiles.byn`, `editing_clear.byn`, `editing_merges.byn` | Programs that print what an `Editor` does with a colour profile, clear parts of a picture and merged layers |
| `focus.byn` | The program that compares the blurs of `images_focus.byn` with the `focus_*.npy` files, and checks the shapes of Focus Blur and what must hold for any picture |
| `focus_in.npy`, `focus_shares.npy`, `focus_varied.npy`, `focus_tiled.npy` | A picture of random numbers with alpha, how much to blur each pixel, and the picture after Variable Blur and after Tileable Blur |
| `rules.byn` | The program that holds the filters that follow published rules or our own, not GIMP's, against numbers worked out by hand, and the slower Zoom and Circular Motion Blur against `motion_out.npy` |
| `fast_blurs.byn` | The program that compares Zoom and Circular Motion Blur of `images_motion.byn` with `motion_out.npy`, and checks what must hold for these and for those of `images_areas.byn` |
| `motion.py` | Writes `motion_in.npy`, a soft picture with alpha, and `motion_out.npy`, the two blurs of it as means of 4000 samples |
| `focus.py` | The script that writes those four with NumPy and SciPy |
| `transfer.byn` | The program that compares `images_transfer.byn` with `transfer_colors.npy` |
| `transfer_in.npy`, `transfer_sample.npy`, `transfer_colors.npy` | A picture with a dark corner, one of other colours, and the first with the colours of the second |
| `transfer.py` | The script that writes those three with NumPy |
| `matting.byn` | The program that compares `images_matting.byn` with `matting_shares.npy` |
| `matting_in.npy`, `matting_shares.npy` | A soft disc before another pattern, and what is known of its shares, the true ones and those that SciPy finds |
| `matting.py` | The script that writes those two with NumPy and SciPy |
| `font_rules.byn` | The program that lays texts out by the rules in `baryon-test.ttf`, and again with every byte damaged in turn |
| `font_along.byn` | The program that sets text along straight, bent and closed paths with `baryon-test.ttf` |
| `font_folders.byn` | The program that looks for font files by name in folders of its own |
| `font_lines.byn` | The program that breaks text into lines and aligns them, with `baryon-test.ttf` |
| `font_breaks.byn` | The program that finds where the lines of `font_breaks.txt` may break |
| `font_breaks.txt` | The 200 longest of Unicode's own examples in the scripts that are drawn |
| `font_breaks.py` | The script that writes those examples, and the library's table of characters, from Unicode's files |
| `font_postscript.byn` | The program that reads the next two, whole and with every byte damaged in turn |
| `baryon-postscript.otf`, `baryon-divided.otf` | Fonts of seven glyphs, our own, with PostScript outlines that use every command that draws; the second is divided as large Chinese fonts are |
| `font_postscript.py` | The script that draws those two with fontTools |
| `font_file.byn` | The program that reads `baryon-test.ttf`, whole and with every byte damaged in turn |
| `baryon-test.ttf` | A font of ten glyphs, our own, in each way a TrueType file has of storing an outline, with rules for pairs, ligatures and marks |
| `brushes.byn` | The program that checks the marks of a brush against formulas, and where a stroke has them |
| `painting.byn` | The program that paints and erases with `images.brushes`, and every error |
| `stamps.byn` | The program that paints with brushes made of pictures, and every error |
| `fills.byn` | The program that checks gradients, patterns and fills against numbers worked out by hand |
| `resources.byn` | The program that reads palettes, gradients, patterns and brushes written byte by byte, whole and damaged |
| `boxes.byn` | The program that checks that painting and retouching change only what a mark can reach, over an edge and beside the picture too, with the sums of the same calls on the whole picture |
| `clone_layer.byn` | The program that compares `clone` with a layer that holds the copy, between pictures of eight modes, by whole pixels and between them |
| `retouch.byn` | The program that checks where `clone` copies from and to, also in perspective |
| `heal.byn` | The program that checks `heal` against exact solutions of its equation |
| `resize_parts.byn` | The program that resizes pictures of noise whole and in narrow or low parts and compares the two |
| `dodge_light.byn` | The program that compares `dodge` with its definition, worked out with the powers of sRGB and CIE 15, and `getcolors` of greys with a count of each |
| `smudge.byn` | The program that drags colours with `Brush.smudge` and lightens with `dodge`, against numbers worked out by hand |
| `stroke_boxes.byn` | The program that smudges with tips whose marks are looked for in a narrow box and in a wide one and compares the two, and asks for selections of numbers that are none |
| `symmetry.byn` | The program that checks where mirrored, turned and tiled copies of a path lie |
| `render_noise.byn` | The program that checks noise and cells: their values, tiles and errors |
| `render_more.byn` | The program that checks a flame's symmetry and last map, and `coupled_maps`, against numbers from NumPy |
| `render_flames.byn` | The program that checks `images.flames`: each variation, a fern, and every error |
| `figures.byn` | The program that checks the curves and mazes of `images.figures`, and every error |
| `render_patterns.byn` | The program that checks patterns, the Mandelbrot and Julia sets, and `color_by_brightness` |
| `font_default.byn` | The program that checks the built-in font, and the characters that it lacks |
| `fonts.byn` | The program that checks `images.fonts` as a program calls it, and every error |
| `text.byn`, `text.txt` | The program that checks `Image.text`: where the letters lie, their colours in each mode, text over an edge, and every error; and what it prints |
| `text_boxes.byn`, `text_boxes.txt` | The program that prints the box of `Font.getbbox` for each anchor, alignment and stroke, and Pillow's boxes |
| `record_text.py` | The script that writes `text_boxes.txt` with Pillow |
| `memory.byn`, `memory.txt` | The program that writes pictures to files in memory and reads them back, with every error, and what it prints |
| `font.py` | The script that draws that font with fontTools |
| `outlines.byn` | The program that compares the outlines `images_paths_fit.byn` finds with `outlines.npy`, and the curves it fits with the shapes they came from |
| `outlines_in.npy`, `outlines.npy` | A soft random mask, and how long each line at one half of it is |
| `outlines.py` | The script that writes those two with NumPy, SciPy and scikit-image |
| `paths.byn` | The program that compares the `images_paths_*.byn` files with `paths_masks.npy`, and with shapes whose area is easy to work out |
| `paths_in.npy`, `paths_masks.npy` | Random curves with a pen for each, and how much of each pixel they fill or stroke |
| `paths.py` | The script that writes those two with NumPy and Shapely |
| `paths_public.byn` | The program that checks `images.paths` as a program calls it, and every error |
| `selections.byn` | The program that checks `images.selections` and `with_layer` as a program calls them, and every error |
| `svg.byn` | The program that compares what `Path.from_svg` reads with `svg.npy`, writes it again, and tries texts that are no paths |
| `svg.txt`, `svg.npy` | Random paths as SVG text, and how long each is and the box around it |
| `svg.py` | The script that writes those two with NumPy and svgpathtools |
| `vectors.byn` | The program that checks `images.vectors` as a program calls it, and every error |

## Regenerating

With Pillow 13.0.0, `pypng` 0.20220715.0, NumPy, SciPy, scikit-image, Shapely,
svgpathtools and fontTools installed, run this from this directory:

```sh
python3 record.py
python3 record_files.py
python3 record_sizes.py
python3 record_shapes.py
python3 record_arcs.py
python3 record_places.py
python3 record_rounded.py
python3 record_regular.py
python3 clean.py
python3 noise.py
python3 select.py
python3 scissors.py
python3 matting.py
python3 outlines.py
python3 paths.py
python3 svg.py
python3 font.py
python3 record_text.py
python3 font_postscript.py
python3 transfer.py
python3 focus.py
python3 record_profiles.py
python3 record_proofs.py
python3 record_exif.py
python3 record_webp.py
python3 record_exr.py
python3 record_captions.py
```
