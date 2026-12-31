# Photoshop files

Files of Photoshop, of GIMP 3.2.2 and of Baryon, and the pictures they make, which
[`../../build/photoshop.rs`](../../build/photoshop.rs) compares with `open_layers`, `merge_layers`,
`save_layers` and `Editor` of the image library (roadmap 4.8.23.1, 4.8.23.3 to 4.8.23.7, 4.8.23.10
to 4.8.23.12). The format is read from Adobe's
[Photoshop File Formats Specification](https://www.adobe.com/devnet-apps/photoshop/fileformatashtml/).
GIMP is run as a finished program, as [`../gimp/README.md`](../gimp/README.md) says, and so is
[psd-tools](https://github.com/psd-tools/psd-tools) 1.29.

| File | What it is |
| --- | --- |
| `locked.psd`, `blendmodes.psd` | Files that Photoshop saved: drawn lines in groups inside groups, and a layer for each blend mode, all clear. From the gem `psd` 3.9.0, under the [MIT License](../../../../../THIRD-PARTY-NOTICES.md#psdrb) |
| `vivid-light.psd`, `hard-mix.psd`, `clipping-*.psd`, `mask-density-layervectormask.psd`, `layer_mask_data.psd` | Files that Photoshop saved: two modes that go their own way where a layer is black or white, layers clipped to a group that passes through and to one that lets them mix with what is below, and a painted mask and an outline on one layer. From the tests of psd-tools, under the [MIT License](../../../../../THIRD-PARTY-NOTICES.md#psd-tools) |
| `adjustment_clipping.psd`, `passthrough_clipping_mask_adjustment.psd`, `selectivecolor_rgb.psd`, `channelmixer_rgb.psd` | Files with adjustment layers that Photoshop saved: clipped ones, groups of them, one with layers clipped to it, and two kinds with their strongest settings. From the same tests |
| `vivid-flag0-fill128-16bit.psd`, `colorburn-flag1-fill204-16bit.psd`, `linearburn-flag1-fill128-baseclip-ca128-u.psd`, `lineardodge-flag0-fill128-baseclip-ca128-g.psd`, `colordodge-flag1-fill204-clip-a192.psd` | Files with a fill opacity that Photoshop saved: alone, with a layer clipped to them, and clipped themselves. `flag0` is for "Transparency Shapes Layer" off. From the same tests |
| `drop-shadow-*.psd`, `outer-glow-*.psd`, `center-stroke-sizes.psd`, `gradient-overlay-methods.psd`, `clipping-interior-independent.psd`, `clipping-independent.psd`, `pattern-downscale.psd`, `patt-scrn-dodge-fill128-lop255.psd` | Files with layer effects that Photoshop saved: a shadow under a line and under a half clear stroke, both kinds of glow, strokes of five widths, gradients that mix in three ways, patterns made smaller and in a mode of their own, and a colour over a layer that another is clipped to, below that and above it. From the same tests |
| `adjustments.psd` | Fifteen adjustment layers with the settings that Photoshop wrote, 48 colours for each, and the colours that Photoshop made of them as the flat picture. Put together by `record_adjustments.py` from files of the same tests |
| `mask-feather-*.psd`, `vivid-flag0-fill128-vmask-feather.psd`, `vector-mask2.psd`, `gradient-fill-float.psd` | Files that Photoshop saved: soft edges of painted masks and outlines, a fill that a soft mask cuts, one with an outline that has no curve, and a gradient in 32 bits, the last two without their pixels. From the same tests, where the last is `gradient-fill.psd` |
| `knockout-*.psd`, `linearburn-deep-flag1-fill128-knockout.psd` | Files that Photoshop saved: a half filled group that knocks out, deep and shallow in a group that passes through, and deep where no layer is the Background, and a layer that does it in a mode of its own. From the same tests |
| `artboard-duplicate.psd`, `shape-stroke-raster-mask-density.psd`, `mask-fill-canvas-edge-shadow-45.psd` | Files that Photoshop saved: two white artboards with a text on each, a stroke around a gradient that is partly clear, with an outline and a mask of half density, and a fill whose shadow falls into the picture from beyond its edge. From the same tests |
| `dissolve.psd` | Three circles in the mode Dissolve at half opacity that Photoshop saved. From the same tests |
| `gradient-overlay-smooth.psd` | Ten ramps of the method "Smooth" that Photoshop saved, of two to four stops. From the same tests |
| `effect-stroke-gradient.psd` | A stroke with a gradient of six colours and four moved middles, and one of noise, which is left out, that Photoshop saved. From the same tests |
| `brightness.psd` | The same as `adjustments.psd` for Brightness/Contrast without "Use Legacy", at four settings |
| `gradient-map-v3-perceptual.psd` | A gradient map over nothing that Photoshop saved. From the same tests |
| `inner-effects.psd`, `contours.psd` | Letters with an inner shadow, an inner glow, a satin, a shadow, a glow, a bevel and an emboss, and a figure with a glow of many colours and contours, with the pictures that Photoshop made. Parts of `layer_effects.psd` and `layer_params.psd` of the same tests, without what makes the letters a text, written by `record_inner_effects.py` |
| `outline-*.psd` | A shape whose outline has a group of curves left out, taken away or kept, and the picture that Photoshop made. Files of the same tests without the pixels of the shape, written by `record_outlines.py` |
| `gimp-*.psd`, `gimp-extras.psb` | Files that GIMP saved, from files of [`../gimp_xcf`](../gimp_xcf/README.md) |
| `gimp.npy` | What GIMP shows for them, one after another, as red, green, blue and alpha in linear light |
| `main.byn`, `printed.txt` | The program that opens those, and what it prints |
| `write.byn`, `written.txt` | The program that writes files with every blend mode and every way to hold a layer, and what it prints |
| `written-*.psd`, `written-stack.psb` | Those files |
| `psd_tools.npy` | What psd-tools shows for all of them but `written-float.psd`, in steps of 1/65535 |
| `damaged.byn`, `damaged.txt` | The program that cuts files short and changes their bytes, and what it prints |
| `drawn/*.psd` | Small files that say how a layer is drawn and do not hold its pixels: with settings that cannot be, with more to draw than so small a file can hold, and, named `sound-*`, two that are in order. No program saved them: `record_drawn.py` puts them together |
| `placedLayer.psb` | A file that Photoshop saved, with one picture placed in it and two that stay in files of their own. From the same tests |
| `smart.byn`, `smart.txt` | The program that saves, moves and damages the smart objects of it and of `artboard-duplicate.psd`, and what it prints |
| `drawn.byn`, `drawn.txt` | The program that opens those, and what it prints |
| `middles.byn`, `middles.txt` | The program that compares `effect-stroke-gradient.psd`, and what it prints |
| `tones.byn`, `tones.txt` | The program that compares `brightness.psd` and uses gradient maps, and what it prints |
| `adjust.byn`, `adjusted.txt` | The program that compares `adjustments.psd`, writes and edits adjustment layers, and what it prints |
| `fill.byn`, `filled.txt` | The program that mixes and edits layers with a fill opacity in each mode, and what it prints |
| `knockout.byn`, `knocked.txt` | The program that compares each knockout with plain layers, writes and edits them, and what it prints |
| `texts.byn`, `texts.txt` | The program that mixes layers at a gamma, changes the settings of an artboard in the file, and draws a stroke around a layer whose clear parts count as solid, and what it prints |
| `texts.psd` | Layers with a text, each named for what is special about it, such as two sizes or a turn. No program saved it: `record_texts.py` puts it together |
| `say.byn`, `said.txt` | The program that opens it, changes and saves its texts and damages them, and what it prints |
| `effects.byn`, `effects.txt` | The program that draws each effect in every way that layers are mixed, writes and edits them, and what it prints |
| `inner.byn`, `inner.txt` | The program that compares shadows and glows inside of a layer, satins, bevels and contours with those, and draws and writes one of each, and what it prints |
| `tell.byn` | Prints a stack and compares pictures, for the programs |
| `record.py`, `inside_gimp.py` | The scripts that write the files of GIMP and psd-tools, the second run by GIMP |
| `record_outlines.py` | The script that writes `outline-*.psd` |
| `record_inner_effects.py` | The script that writes `inner-effects.psd` and `contours.psd` |
| `record_drawn.py` | The script that writes `drawn/*.psd` |
| `record_texts.py` | The script that writes `texts.psd` |
| `record_adjustments.py`, `before.byn` | The script that writes `adjustments.psd` and `brightness.psd`, and the program that it asks for the colours below each adjustment |

## Read off files that Photoshop saved

A file holds a flat picture beside its layers, so each file of Photoshop says what its layers must
make. The 16 files of the gem, the 8 of Pillow's tests that can be read and the 679 of the tests of
psd-tools were compared; forty are kept here.

| What | Found |
| --- | --- |
| Whether light or numbers are mixed | Numbers. The half clear layers of the gem's `example.psd` are at most 0.5 of 255 from Photoshop's picture that way, and 5.1 when light is mixed |
| How close the pictures are | Within 1 of 255 for the files of the gem and of Pillow without layer effects, away from the edges of texts |
| The edges of texts | Photoshop has a setting for them, "Blend Text Colors Using Gamma", which is 1.45 at first. Each number becomes light, and that the number of a curve of this gamma; these are mixed, and the outcome turned back. Five files saved by four versions, CS5 to 27.11, agree within 1 of 255. A file does not keep the setting: two others were saved with it off and one with another gamma, and their texts are up to 40 away. In 32 bits texts mix as light, as everything there |
| What a text says | The block `TySh` has a matrix and, as `EngineData`, settings with names of their own. Of 306 texts in 21 files of free programs, which are not kept here, 247 have one font, size and colour and are level, 59 have more to them, and all are read as a `Text`. Drawn anew in a font of the same measures, their letters lie within 2 pixels of Photoshop's |
| Where a text begins | At a point: the baseline of its first line. In a box: its top is where that of the letter d is, as Adobe's help for InDesign says of its boxes. 219 of the 306 are in one |
| Artboards | A group whose block `artb` has its edges, which cut what lies in it, and the kind of its background: 1 is white, 2 black, 3 none and 4 the colour in the block. Of the files, some have each but black, and one from before there was a setting has none |
| The mask of a layer that is a shape or a fill | It is in the alpha of the layer already when its flag 8 is set |
| The flat picture where it is partly clear | Laid on white, with the alpha as one more channel |
| Dissolve | A pixel of the layer covers or is left out, by a grain that lies still on the picture: three layers at half opacity in `dissolve.psd` leave out the same pixels, and about half of them. The alpha of pixels counts in that, so that a soft edge becomes grain; the edge of a shape stays soft, which it does not here. The grain here is another one |
| Vivid Light | A layer that is black or white covers, whatever lies below |
| Hard Mix | Where the two numbers add up to exactly 1, the outcome is white only over more than a half |
| "Blend Clipped Layers as Group" off | The clipped layers mix with the picture and the lower layer on it, as if that had no clear part. Its alpha, mask and opacity then say how much of all this shows |
| "Transparency Shapes Layer" off too | The same, but only the mask and the opacity say how much shows |
| Layers clipped to a group that passes through | The group mixes with the picture as it does alone, and they with the outcome, as far as the group covers |
| The fill opacity in Color Burn, Linear Burn, Color Dodge, Linear Dodge, Vivid Light, Linear Light and Difference | The colour of the layer goes towards the one that changes nothing in the mode, white, black or the grey in the middle, by what the fill lacks, and covers as before. In 16 bits the first five are within 0.02 of 255 |
| The fill opacity in Hard Mix | A channel becomes (below − fill · (1 − above)) / (1 − fill), cut to black and white |
| The same with "Transparency Shapes Layer" off | What the alpha lacks moves the colour too, and the layer covers all |
| The same where the picture below is clear | The layer shows its own colour, as far as its alpha times the fill |
| The same with layers clipped to it | They are mixed with the layer first, at full fill, and the fill counts for the outcome |
| The mask of a layer with an outline too | The channel -2 is the painted mask with the outline cut out, and -3 the painted one. The densities of both, and their soft edges, are not in the samples |
| The soft edge of a mask or an outline | Three means in a row, along the rows and the columns: for a softness of r pixels the first is 2r − 1.5 pixels wide and the others 2r + 0.5, where the outermost pixels count in part. Within 1 of 255 for 4, 21 and 48 pixels, and 10 for 2 and 3. Beyond the picture a painted mask goes on as it ends there. The density counts after that |
| How the curves of an outline go together | The number after the count of nodes says it: 0 leaves out what both have, 1 joins, 2 takes away, 3 keeps what both have, and −1 is one more curve of the group before, in which every second one inward is a hole. When the first is 2 or 3 it starts from the whole picture. Without a curve, the record 8 says whether all or nothing shows |
| The edge of an outline | Photoshop's is coarser than the share of each pixel that lies inside, which is used where the file has no samples of it: 16 to 39 of 255 away, and 71 where several curves cross a pixel |
| A colour of grey in a file | How much ink of 100 it has, so 90.6 is 0.094 |
| Knockout | The layer mixes with a picture further down, and that takes the place of the picture below as far as the alpha of the layer says, whatever its fill is. Deep goes down to the Background, the lowest layer when it has no alpha, and to nothing without one; shallow to the picture before the group, and like deep in no group. In a group that does not pass through both go down to nothing. A group that passes through is put together first when it knocks out. All 25 files are within 1 of 255. No file has a knockout with an opacity, which is taken to let less give way, or with effects, which are laid on the picture that is left |
| A fill without pixels | One colour, a gradient or a pattern over the whole picture. A gradient runs over the box of the outline, or of a mask that hides the rest. In 32 bits the numbers of a colour are light, 0 to 1 |

Of the 679 files 39 are CMYK, Lab or multichannel, which are not read, and 21 have no flat picture
in colours to compare. 551 make the flat picture within 2 of 255, and 29 differ and say why in
`left_out`: most have adjustments and effects that are not read, or Dissolve,
whose grain is another one here. The last 48 have
adjustment layers (17, below), have effects (7, below), are 2.1 of 255 away (3), have texts mixed by
another setting or outlines, whose edges are up to 40 and 47 of 255 away (7), have a gradient in
grey, whose way of mixing was not found out (2, up to 19), or hold a flat picture that is not one of
their layers (7).

No layer with a fill opacity in Linear Light, Difference or Hard Mix was there to compare. How the
three treat it was read off `drop-shadow-blend-modes.psd` of the same tests, whose shadows have each
mode and fade: a cover below 1 does there what the fill opacity does to a layer. They are within 2 of
255, and Hard Mix within 4.

## Layer effects

Adobe's help says what a setting is for. How the effects are drawn was read off the files.

| What | Found | How far from Photoshop, of 255, at most |
| --- | --- | --- |
| How all of it mixes | Where the layer is solid, its colour and then what lies on it mix with the picture below; where it is clear, the shadows, glows and strokes outside do. The alpha says how much there is of each of the two, and the opacity of the layer how much of that shows. The fill opacity weakens the layer alone | 1 |
| How far a pixel is from the shape | In steps of 1 to the side, √2 aslant and √5 like a knight in chess. A pixel that is half clear counts as half a step away | |
| Stroke | Covers what is nearer than its size, and fades over the last pixel. In the centre, half the size on each side | 2 |
| Drop shadow | The shape is made larger by the spread times the size. Each pixel is then the mean of a square as wide as the rest of the size, taken twice. Both widths are whole pixels: the solid part is the size times the spread with a half rounded up, and the rest is the rounded size less that. It is moved by whole pixels, and left out under the layer and a stroke around it | 2 |
| Outer glow, "Softer" | The same without moving it, divided by the range | 2 |
| Outer glow, "Precise" | Solid up to the spread times the size, and then fades evenly with the distance | 4 |
| Inner shadow | The blurred shadow of all that the layer is not, moved away from the light. What is beyond the picture is clear, so an edge there casts one too. The spread makes what the layer is not larger | 2 |
| Inner glow | The same without moving it, divided by the range. From the middle it is 1 less that, which no file had with another picture to compare | 1 |
| Satin | How far two blurred shapes differ, each moved by the distance, one along the angle and one against it. "Invert" takes 1 less that | 1 |
| Bevel, the height | The blurred shape, over as many pixels as the size for an inner and an outer bevel, and over half of it, rounded up, for an emboss and a pillow emboss. One pixel counts as two, and none as one. A chisel gives an even slope by the distance | 2 |
| Bevel, the light | The mean slopes of three rows and of three columns, times the width and the depth, but at least 1, turn the surface, and the light is the cosine between it and the direction of the light. Less than 0 is 0. "Soften" blurs that light, where one pixel counts as two | 2; 20 for a size of 0 that is softened |
| Bevel, the colours | Brighter than a flat surface is the highlight, by its share of the way to 1, and darker the shadow, by its share of the way to 0. "Down" turns the slopes round, as the outer side of a pillow emboss does. Beside the layer both end where the height is 0, however soft they are. A bevel lies over all other effects | 2 |
| A contour | The natural cubic spline through its points, from corner to corner where some are corners. It changes how strong each pixel is after the blur and the range | 1 |
| The colours of a glow | The gradient at 1 less the strength, after the contour. It ends where no strength is left, also when its last colour is solid | 1 to 9 where the colours change fast, and 24 in single pixels that touch the shape |
| Gradients | Run over the box of what is solid: the pixels that the layer covers more than half. A stroke's runs over the box of the stroke. Without "Align with Layer" it runs over the whole picture: in `contours.psd` the circles of the stroke lie around the middle of the picture, and half of its pixels are within 1. That the faint edge of a text does not count was seen in `effect-stroke-gradient.psd` | 2; 8 for a diamond over an odd number of pixels |
| The smoothness of a gradient | At 1 each number goes along one cubic curve through all stops. Its slope at a stop is that from the stop before to the one after, and at both ends half of that to the next, and between two stops it stays between their numbers. At 0 the ways are straight, and between that part of both. With two stops, t becomes t + s · ((3t² − 2t³) − t) / 2. Alphas go the same way | 1.2 in the colours and 5 in the alpha of `effect-stroke-gradient.psd`, which has six colours |
| The middle between two stops | At m of the way instead of a half, t becomes t / 2m before it and 1 - (1 - t) / 2(1 - m) after it, before the curve | The same |
| How the colours of a gradient mix | "Classic" mixes sRGB numbers, "Perceptual" Oklab and "Linear" light | 1 |
| The method "Smooth" | Oklab, along a curve: a point is added half way between each two stops, of the colour half way, and the curve goes through all with the slope from the point before to the one after, and at both ends 0.7 of that to the next. Between two points it stays between their numbers. The smoothness does not count. The rule is our own, fitted to ten ramps of `gradient-overlay-smooth.psd` | 1 to 3; 9 beside a stop near the start, 23 in front of a hard edge |
| Where a pattern starts | At the corner that the block `fxrp` names, which moves with the layer, or at that of the picture when it is not linked, and the offset further. When it is not made larger, smaller or turned, all this is rounded to whole pixels, a half up | 0 |
| How a pattern is scaled | Down to a half or less, each two by two pixels become their mean, again and again, while the scale is a half or less. An odd side goes on in the next copy of the pattern. For the rest of the way four pixels are mixed by their distance, from the corners of the pixels: pixel x shows the place x / scale | 2 |
| How a pattern is turned | Around the start, against the clock, with the middles of the pixels turned. Four are mixed here; Photoshop mixes them in a way that was not found out | 0 by 90, 180 and 270 degrees at full size, else 17, and 127 for one of noise that is scaled too |
| What the effects of a fill follow | Its outline with its mask, also where a gradient is clear, as those of a layer with "Transparency Shapes Layer" off follow its mask. A fill goes on beside the picture where its mask shows it there, and its shadow falls in from there | 1 |
| Layers clipped to one with effects | Lie under all its effects. With "Blend Interior Effects as Group" on and "Blend Clipped Layers as Group" off they cover its overlays | 1 |

The bevels were compared on 10 files of a free game, [Dave
Gnukem](https://github.com/davidjoffe/gnukem), too, which are not kept here. Of 105 layers with a
bevel 64 have nothing above them, and 61 of these are within 2 of 255 where the layer is solid. Two
of the others have a contour across the edge (24), and one is dots of a few pixels (16). All outer
bevels there are pressed in. Of a chisel there was one, 4 pixels wide, and none of the soft kind,
which is read as the hard one. The contour across the edge and the texture were not found out, and
`left_out` names them. The colours of these glows were read off one file, `layer_params.psd`, and
the noise and the "Jitter" of a glow off none: `left_out` names them.

Farther away are four pixels under the corners of a half clear stroke (41), single pixels of a
gradient where a step falls on its edge (172), and shapes a few pixels wide (11). The effects of a
group follow what of it lies in the picture, where Photoshop knows the rest too, and the line of a
shape lies under what is clipped to it, where Photoshop draws it over that; `left_out` names both.

## Adjustment layers

Adobe's help says what a setting is for, and the specification how it is stored, but neither has the
formulas. They were read off the files: each holds settings, the colours below and those that came
out. `images_adjusted.byn` and `images_adjustment_tables.byn` of the library hold what was found.

| What | How far from Photoshop, of 255, at most |
| --- | --- |
| Invert, brightness and contrast, channel mixer, black and white, selective colour | 2 |
| The tint of black and white | 1. It is the mode Color over the grey, which is brighter by what the brightness of the tint has after its last whole step of 255 |
| Color Lookup | 1. The file has the table in an ICC profile, which is a published format, and four of its colours are mixed: the box around a colour is cut into six tetrahedra along its diagonal. Photoshop adds noise of a step in 8 bits, "Dither", and this does not; in 16 bits it is 0.01 |
| Levels, colorize | 3 |
| Exposure | 5, in the darkest colours |
| Curves | 12, in 7 pixels where the curve is steepest |
| Lightness | 4 |
| Brightness and contrast without "Use Legacy" | 6, and 1.1 on average. The rule is our own, fitted to the four settings of `brightness.psd` and one of brightness alone in another file of the same tests, where 14 makes 219 of 204. A brightness b of 150 makes s x / (1 + (s⁴ - 1) x⁴)^¼ of x, with s = exp(0.88 (b / 150)^0.8), and a brightness below 0 undoes that. A contrast is a natural cubic spline that moves 0.17 and 0.83 apart by up to 0.09. The contrast comes first, but last when both are below 0. Other settings than these five lie between them, and were not measured |
| Gradient map | Not measured: the only files have nothing below it. It takes the brightness that Threshold does, and the colours that the same gradient has over a layer. The noise of "Dither" is left out |
| Hue and saturation | 21 for colours that are nearly grey and made much stronger, and 63 in a file with several bands. Half a step to 3 on average |
| Threshold and posterize | 0, but for a whole step in the few pixels where what lies below is rounded another way. 8 bits have 256 steps, which Posterize shares out as v · n / 256, and Threshold rounds a brightness, a half down. 16 bits have 32768 steps and one more, shared out as v · n / 32768, and nothing below the level is white |
| Three files with adjustments in groups inside groups | 18 |

Photoshop does not let an adjustment change anything when it lies in a group that passes through and
has layers clipped to it, and neither does this: it is hidden, and named in `left_out`.

psd-tools shows all 26 modes and the stacks of `write.byn` within 0.8 of 255 of what Baryon does, at
8 and at 16 bits. In a picture of 32-bit floats Photoshop mixes light; psd-tools does not, so
`written-float.psd` is compared with nothing but itself.

## GIMP and these files

GIMP opens every file of `write.byn` with all its layers, groups, masks, channels and paths. Its
picture is the same in 13 modes. In the others it differs: some go past 0 and 1 there, it takes
Photoshop's Hue, Saturation, Color and Luminosity for its own LCh modes, and its Soft Light is
another one. That is why `gimp-layers.psd` is opened and listed, and its picture not compared.

A `.psb` file that GIMP 3.2.2 saves with a layer mask is damaged: neither GIMP nor any other program
tried opens it.
