# Where each filter comes from

GIMP is GPL, so nothing in the image library may be taken from its code. This page says, filter by
filter, where the steps and the numbers come from. A new filter adds its row here in the pull
request that adds it.

Nobody read the source of GIMP, GEGL or babl for this work. But the author is an AI model, and such
a model can remember code it once learned from. So a match with GIMP's output is not enough: it
shows that a formula is right, not where it came from. Each row therefore names one of these:

- **Published:** a paper, a standard, a textbook or GIMP's manual gives it.
- **Read off:** the number can be read from GIMP's output with no formula assumed. The row says how.
- **Tried:** several candidates were compared with GIMP's output, and one fitted.
- **Guessed, then read off:** the first guess matched something remembered of GIMP. It stays only
  because the output gives the same rule and numbers by itself, as the row shows.

A filter that fits none of these is left out. Antialias, Neon and the noise filters that work in hue
are, and so is **Red Eye Removal**. Each waits for a published method. **Shadows-Highlights**, whose
many steps cannot be read from the output, is done by one.

"The greys" below are the 33 greys at the start of `chart.png`.

## Colours, one pixel at a time (`images_tones`, `images_hues`)

| Function | Source |
| --- | --- |
| `levels` | Published: the manual describes the stretch and the gamma. Tried: in which light, and what happens below the range |
| `curve_through` | Published: Catmull and Rom (1974). Tried: the slopes at the two ends |
| `brightness_contrast` | Guessed, then read off. At nine brightnesses the greys lie on straight lines through 0 or 1, whose slope falls evenly from 1 to 0.5. At 17 contrasts they lie on lines through the middle, whose angle grows evenly, 45 degrees for each 1, to within 0.00001 degrees |
| `exposure` | Published: a stop doubles the light. Tried: what the black level moves |
| `posterized`, `is_between` | Published: the manual |
| `luminance` | Published: the weights of red, green and blue in the ICC's sRGB profile |
| `hsl_lightness`, `average`, `value_inverted` | Published: the manual's formulas of Desaturate, and HSV |
| `saturated`, `mixed` | Published: the manual describes the mix. Tried: in which light |
| `sepia` | Published: the nine weights in common use, printed in many programming guides |
| `hue_weight`, `hue_saturated` | Read off: how far each hue of the chart turns, against its hue |
| `color_balanced` | Guessed, then read off. What each grey gains is a flat top of 0.7 with straight sides. Lines through the sides meet the floor and the top at 0.208, 0.458, 0.542 and 0.792, to 0.000001 |
| `colorized` | Published: HSL. Read off: the greys give the lightness |
| `hue_chroma` | Published: LCh, CIE 015:2018 |
| `temperature_gains` | Published: Krystek (1985). It differs a little from GIMP's |
| `color_to_alpha` | Published: the manual says what the two thresholds do. Tried: how they act on each channel |

## Parts of a colour and other colours (`images_parts`, `images_recolor`)

| Function | Source |
| --- | --- |
| `parts_of`, `color_of` | Published: the manual names the models. BT.601 and BT.709 give lightness and colour differences. Read off: a straight line through the 400 colours of the chart gives the scale of each part, to 0.000002: L* by 100, a* and b* by 255 with 0 in the middle, chroma by 200, hues by a full turn. GIMP's models whose names end in 256 give the same numbers in float |
| `gradient_color` | Published: the manual |
| `palette_entry` | Published: the manual. Tried: equal parts, or the nearest colour |
| `brightness` | Published: the manual speaks of how dark or light a pixel is. Tried: eight measures. The sRGB number of the luminance fits both tools, to 0.00002 |
| `hue_moved`, `hues_rotated` | Published: the manual. Not compared with GIMP. That it works in HSV is our choice |

Color Exchange and Alien Map are left out. The manual does not say what they work out, and the author
remembers some of it.

## By other methods than GIMP's (`images_relight`, `images_focus`)

These are not compared with GIMP. The author remembers steps of its Shadows-Highlights and of its
blurs that vary, so other methods stand in for them. They are tested against SciPy instead.

| Function | Source |
| --- | --- |
| `guided` | Published: He, Sun and Tang (2013). Past the edges the nearest number repeats, which is our choice |
| `relit` | Published: the idea of changing a picture without its detail, Durand and Dorsey (2002). Our own: how much each brightness changes, and settings in stops |
| `colors_given` | Published: Reinhard, Ashikhmin, Gooch and Shirley (2001). It does the work of Sample Colorize. Our own: the least light, 1/65535 |
| `variably_blurred` | Published: the manual for what the mask does, and Williams (1983) for mixing the two nearest of several blurs and for keeping the wide ones in larger cells. Our own: a mix with the variance asked for, a margin of cells, when the cells are doubled, and blurs that grow by the square root of 2, chosen by measuring how far the mix is from a true Gaussian |
| `focus_shares` | Published: the manual, and Perlin and Hoffert (1989) for the midpoint. Our own: how the distance is measured in each shape |
| `seamlessly_blurred` | Published: the manual |

## The whole picture first (`images_spread`)

| Function | Source |
| --- | --- |
| `stretched`, `hsv_stretched`, `enhanced` | Published: the manual. Tried: in which light |
| `white_balanced` | Guessed, then read off. The straight line from input to output gives the two ends of the range. With the end put where the share is nearest to a fixed one, the ends of a picture's channels, in 16 and in 8 bits, allow only shares from 0.5993% to 0.6033%. A plain cut at a fixed share fits none. The rule for where the end is put was assumed, so this is the weakest of these checks |
| `equalized` | Published: the share of the pixels no brighter. Tried: the number of places |

## Blend modes and compositing (`images_blend`)

| Function | Source |
| --- | --- |
| `laid_over` | Published: Porter and Duff (1984) |
| Normal, Multiply, Screen, Overlay, Darken, Lighten, Dodge, Burn, Hard Light, Difference, Exclusion | Published: W3C, "Compositing and Blending Level 1" |
| Soft Light | Published: the curve known as Pegtop's, `(1 - 2t) b² + 2tb`. GIMP does not use the W3C's |
| Addition, Subtract, Divide, Linear Burn, Linear, Vivid and Pin Light, Hard Mix, Grain Extract and Merge | Published: the usual definitions, which the manual gives for several |
| Luma, Luminance, HSV, HSL and LCh modes | Published: what the name says, in a standard colour space. Read off: what a grey does |
| In which light each works | Tried: both, for every mode |

## Blurs (`images_blur`, `images_areas`, `images_smooth`, `images_lens`, `images_motion`)

| Function | Source |
| --- | --- |
| `gaussian_blurred`, and `images_gauss` | Published: the Gaussian, and Young and van Vliet (1995). Read off: how far the exact one reaches, from a single bright pixel at 28 deviations |
| `boxed` in `images_areas`, `motion_blurred` | Published: a mean. Read off: its reach, from a single bright pixel |
| `convolved` | Published: the definition. Tried: how alpha counts |
| `balance` | Published: GIMP's manual on Convolution Matrix gives the divisor and the offsets of 128 and 255 |
| `pixelized` | Published: the manual. Read off: where the blocks lie |
| `images_ranks` | Published: Huang, Yang and Tang (1979). It gives what `median_blurred` gives |
| `median_blurred` | Published: the median. Read off: the shape of the area. Tried: 18 numbers of steps for the alpha |
| `selected` in `images_areas` | Published: the manual. Read off: the deviation, from a single bright pixel. Tried: which pixels are compared |
| `curvature_blurred` | Published: Osher and Sethian (1988). Read off: the size of a step |
| `lens_blurred` | Published: a mean over a disc. Read off: the disc, and the weight of a pixel against its brightness |
| `zoom_blurred`, `circle_blurred` | Published: a mean along a line or an arc |
| `zoomed`, `turned` in `images_motion` | Published: the mean along the whole line or arc, by the summed tables of Crow (1984), here in one dimension along rays and rings. It uses no rule for the number of samples, and is not compared with GIMP |
| `sample_count` and the 1.41 in `circle_blurred` | Guessed, then read off. For each pixel, every number of samples was tried, and one alone gives GIMP's value. Up to 100 samples these allow only 1.4100 to 1.4103 for each pixel of arc. Of the 15 longer blurs that were measured, 11 took more than 100, and each took 100 and the root of the rest |

## Edges, thresholds and maps (`images_edges`, `images_local`, `images_maps`)

| Function | Source |
| --- | --- |
| `sharpened` | Published: unsharp masking. Read off: the threshold, from 20 dots of rising contrast |
| `high_passed` | Published: the picture less its blur. Tried: the order of the steps, and 1 / 2.2 against 0.4545 |
| `edges` | Published: the masks of Sobel, Prewitt's eight directions, Roberts and Laplace, in Gonzalez and Woods. Guessed, then read off: the factor in front of each, and the blocks of `DIFFERENTIAL`. A single bright pixel, 0.6104 above the rest, gives each mask itself: 4 times that beside it for `GRADIENT` and `ROBERTS`, and 2.83 times in each of the four for `DIFFERENTIAL` |
| `sobel`, `gradient` | Published: the same masks. Tried: factors, borders and which channel counts |
| `gaussian_difference` | Published: Marr and Hildreth (1980) |
| `laplace_lines` | Published: zero crossings, Marr and Hildreth (1980). Guessed, then read off: beside the same pixel the line has half its height. Tried: which neighbours make a crossing |
| `locally_thresholded` | Tried: 16 scales |
| `spread_by_one` | Published: the manual. Tried: which measure of light picks the pixel, over 4,000 pairs of colours |
| `distance_map`, `scaled_to` | Published: Felzenszwalb and Huttenlocher (2012), Rosenfeld and Pfaltz (1966) |
| `normal_map` | Published: the normal of a surface by central differences |

## Cleaning and wavelets (`images_clean`)

These are not compared with GIMP. Its own noise reduction and wavelet plug-in are partly
remembered, so other, published methods were chosen before any code was written.

| Function | Source |
| --- | --- |
| `wavelet_planes` | Published: the B3-spline "a trous" transform, Starck and Murtagh (2006). GIMP's planes differ |
| `quietened` | Published: Donoho (1995), with the noise of each plane as in Starck and Murtagh. Not the method of GIMP's Noise Reduction |
| `neighbors_mean` | Published: Harwood, Subbarao, Hakalahti and Davis (1987). GIMP's second form, with groups of four pixels, is left out |
| `deinterlaced` | Published: line averaging, de Haan and Bellers (1998). The first and last row are our own choice. GIMP's block size is left out |

## Adding noise (`images_noise`)

All of these follow what GIMP's manual says in words. Their draws are Baryon's own, so a pattern
cannot be compared with GIMP's. HSV Noise and CIE LCh Noise are left out: how GIMP's Dulling draws
its numbers is partly remembered, and the manual does not say it.

| Function | Source |
| --- | --- |
| `noisy` | Published: the manual, which gives half the setting as the standard deviation; Box and Muller (1958). The range of the even noise is our choice |
| `hurled` | Published: the manual |
| `picked`, `slurred` | Published: the manual, the 80% straight above included. The edges are our choice |
| `scattered` | Published: the manual. That a colour is taken and not swapped is our choice |

## Selections (`images_select`, `images_masks`, `images_scissors`,
`images_matting`)

These are not compared with GIMP either. The author remembers parts of its code for the rim of an
ellipse, for how alike two colours are, and for feathering, growing, shrinking and bordering. So
each takes another, published definition, chosen before any code was written, and gives other
numbers than GIMP.

| Function | Source |
| --- | --- |
| `round_box`, `filled` | Published: the area of a shape in each pixel, by `raster`, which `byplot` draws with. GIMP's rim is not followed |
| `alike` | Published: CIEDE2000, CIE 142-2001. GIMP compares colours in another way, which is left out, and so is how it softens the edge. That a clear pixel shows no colour is in the manual |
| `connected` | Published: the manual, and Rosenfeld and Pfaltz (1966) |
| `joined`, `inverted` | Published: Zadeh (1965) |
| `sharpened_mask` | Published: the manual puts the new edge on the dotted line, where half is selected |
| `feathered` | Published: the Gaussian. That the radius is its standard deviation is our choice. GIMP divides its radius by a number that the author remembers, and that is left out |
| `grown`, `shrunk` | Published: Sternberg (1986). The disc of the pixels within the radius is our choice. GIMP's is another |
| `border` | Published: the gradient of Rivest, Soille and Beucher (1993), and the manual's half inside, half outside |
| `without_holes` | Published: Vincent (1993) |
| `traced` in `images_scissors` | Published: Mortensen and Barrett (1995) for the weights, and (1998) for the costs and the search. GIMP's weights and its table of directions are remembered, and left out. How far a way may leave its ends is our choice |
| `cut_out` in `images_matting` | Published: Levin, Lischinski and Weiss (2006), solved as Hestenes and Stiefel (1952) and Tatebe (1993) describe. How GIMP does it was not looked at |
| What is past the picture's edges, in all of them | Published: the manual's "Selected areas continue outside the image" |

Distort is left out. Its steps are in a script that GIMP ships, which nobody read.
