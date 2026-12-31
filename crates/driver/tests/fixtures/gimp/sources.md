# Where each filter comes from

GIMP is GPL, so nothing in the image library may be taken from its code. This page says, filter by
filter, where the steps and the numbers come from. A new filter adds its row here in the pull
request that adds it.

A match with GIMP's output shows that a formula is right, not where it came from. Each row
therefore names one of these:

- **Published:** a paper, a standard, a textbook or GIMP's manual gives it.
- **Read off:** the number can be read from GIMP's output with no formula assumed. The row says how.
- **Tried:** several candidates were compared with GIMP's output, and one fitted.
- **Our own:** a simple rule chosen here, without GIMP. The filter does what GIMP's does, but the
  same settings give another picture, so it is not compared with GIMP.

A filter that fits none of these is left out. Antialias, Neon and the noise filters that work in hue
are, and so is **Red Eye Removal**.

"The greys" below are the 33 greys at the start of `chart.png`.

## Colours, one pixel at a time (`images_tones`, `images_hues`)

| Function | Source |
| --- | --- |
| `levels` | Published: the manual describes the stretch and the gamma. Tried: in which light, and what happens below the range |
| `curve_through` | Published: Catmull and Rom (1974). Tried: the slopes at the two ends |
| `brightness_contrast` | Our own: the share of the way to white or black, and a line through middle grey with the slope (1 + contrast) / (1 - contrast) |
| `exposure` | Published: a stop doubles the light. Tried: what the black level moves |
| `posterized`, `is_between` | Published: the manual |
| `luminance` | Published: the weights of red, green and blue in the ICC's sRGB profile |
| `hsl_lightness`, `average`, `value_inverted` | Published: the manual's formulas of Desaturate, and HSV |
| `saturated`, `mixed` | Published: the manual describes the mix. Tried: in which light |
| `sepia` | Published: the nine weights in common use, printed in many programming guides |
| `hue_weight`, `hue_saturated` | Read off: how far each hue of the chart turns, against its hue |
| `color_balanced` | Published: Bernstein's polynomials of degree 2 (1912) as the weights. Our own: using them for the shadows, midtones and highlights |
| `colorized` | Published: HSL. Read off: the greys give the lightness |
| `hue_chroma` | Published: LCh, CIE 015:2018 |
| `temperature_gains` | Published: Krystek (1985). It differs a little from GIMP's |
| `color_to_alpha` | Published: the manual says what the two thresholds do. Tried: how they act on each channel |

## Empty edges and half clear pixels (`images_filters_clear`)

| Function | Source |
| --- | --- |
| `crop_to_content` | Published: the manual says what Crop to Content and Zealous Crop take away. Our own: which corner gives the background, and the tolerance |
| `threshold_alpha` | Published: the manual |
| `semi_flatten` | Published: the manual, and the mix of `with_layer` in light |

## Bending (`images_distort`, `images_light_between`, `images_filters_distorts`)

What each filter is for and its settings are in GIMP's manual. The formulas are not from it.

| Function | Source |
| --- | --- |
| `moved` | Published: Heckbert (1989), "Fundamentals of texture mapping and image warping", inverse mapping. Our own: the mean of up to 8 by 8 places where a picture shrinks |
| `ripple`, `waves` | Our own: a wave of the height and the length given, across its way or along it |
| `whirl_pinch` | Our own: the share (1 - d²)² of the turn, and the distance to the power of 4 to the power of -pinch |
| `spherize` | Geometry: a cap of a ball seen from above, and its inverse |
| `apply_lens` | Published: Snell's law, in half an ellipsoid of glass |
| `lens_distortion` | Published: Brown (1966), "Decentering distortion of lenses", its two radial terms |
| `polar_coordinates`, `kaleidoscope` | Geometry |
| `shift` | Our own: a random whole number for each row |
| `wind`, `value_propagate` | Our own, from what the manual says each does |
| `blinds`, `curve_bend` | Geometry: a slat seen narrower by the cosine of its angle, and the way between two curves; the curves are those of `curves` |
| `page_curl` | Geometry: a sheet rolled round a cylinder. Its shade and shadow are our choice |

## Relief, prints and tiles (`images_filters_prints`, `images_filters_mosaic`)

| Function | Source |
| --- | --- |
| `emboss` | Published: Lambert, *Photometria* (1760), the cosine law; the slope is Sobel's. The height is our choice, the luminance of the sRGB numbers |
| `engrave` | Our own: a line in the middle of each band, as thick as keeps the mean light |
| `newsprint` | Published: ordered halftones, the Euclidean spot function in the *PostScript Language Reference*, 3rd edition, chapter 6, and grey component replacement. The ranks of the places in a cell are geometry |
| `mosaic` | Published: Voronoi tiles, with weights as in Aurenhammer, *Power Diagrams* (1987). Edges at 45 degrees lit by Lambert's law are our choice |
| `video_degradation` | Our own: which of the three colours a pixel keeps |

## Pictures seen through another (`images_filters_map`, `images_relief`)

| Function | Source |
| --- | --- |
| `bump_map` | Published: Lambert, *Photometria* (1760), as for `emboss`. The three ways to bend a height are geometry: a line, a quarter of a circle and half a cosine wave |
| `displace` | Published: the rule in GIMP's manual, whose four worked examples it gives. The polar form is our own |
| `little_planet`, `panorama_view` | Published: Snyder, *Map Projections: A Working Manual* (1987), chapters 21 and 22, for the unit sphere |
| `fractal_trace` | Published: Mandelbrot's z² + c. Which part of the picture a number shows is geometry |
| `illusion` | Our own: half the picture, half a ring of copies |

## Pictures laid in pieces (`images_filters_tiles`)

| Function | Source |
| --- | --- |
| `tile`, `small_tiles` | Geometry: copies beside each other |
| `tile_seamless` | Our own: the picture and the same moved by half its size, weighed by sin² and cos² of the way across |
| `paper_tile` | Our own: pieces moved by random numbers |
| `recursive_transform` | Geometry: one change of place made again and again. Porter and Duff, "Compositing digital images" (1984) for laying one copy on another |
| `bloom` | Our own rule: scattered light in a lens is added to the picture, and a blur stands for the scattering. The smooth step where the glow sets in is the usual cubic |
| `vignette` | Geometry: distances from the middle in five shapes. How the fade goes is our own |
| `supernova` | Our own rule: light that falls as one over the distance, as the manual says, and rays whose strengths are drawn with `Philox` |
| `sparkle` | Our own rule: straight rays that fade as the square of what is left of their length |
| `gradient_flare` | Published: the manual names the parts of a flare and their settings. Our own: every rule, size, chance and colour |
| `lens_flare` | Geometry: reflections in a lens lie on the line through the lamp and the middle of the picture. Their sizes, places and colours are our own |
| `drop_shadow`, `inner_glow` | Geometry: the shape grown by the distances of `distance_map`, moved and blurred. Porter and Duff, "Compositing digital images" (1984) for laying the picture on its shadow |
| `long_shadow` | Geometry: at each place the darkest thing on the line back to the light. The two ways to fade are our own |
| `perspective_shadow` | Geometry: lines on level ground meet at the horizon (Alberti, *De pictura*, 1435) |
| `bevel` | Published: Lambert, *Photometria* (1760), as for `emboss`. The two shapes of the edge are geometry: the distance to the edge, and a blurred shape |
| `lift` | What the manual says that the Xach-Effect puts on a picture: a shadow, a rim and a shine. The numbers are our own |
| `lighting` | Published: Phong, "Illumination for computer generated pictures" (Communications of the ACM 18, 1975); Lambert, *Photometria* (1760); Blinn and Newell, "Texture and reflection in computer generated images" (Communications of the ACM 19, 1976) for the surroundings; the inverse square law. The settings and their numbers are our own |
| `on_plane`, `on_sphere`, `on_box`, `on_cylinder` | Published: Whitted, "An improved illumination model for shaded display" (Communications of the ACM 23, 1980) for a ray through each pixel; Williams, "Pyramidal parametrics" (Computer Graphics 17, 1983) for the smaller copies of a picture. Where a ray meets a body is geometry, and the light is that of `lighting` |
| `cartoon`, `photocopy` | Published: Winnemöller, Kyprianidis and Olsen, "XDoG: an eXtended difference-of-Gaussians compendium" (Computers & Graphics 36, 2012), for ink where a fine blur is darker than a wide one. The curve from paper to ink and the settings are our own |
| `oilify` | Published: Papari, Petkov and Campisi, "Artistic edge and corner enhancing smoothing" (IEEE Transactions on Image Processing 16, 2007), for places around a pixel that count by a power of how even they are. That the places are eight blurred ones beside the pixel, as the four windows of Kuwahara and others (1976), is our choice, and makes the cost independent of the radius |
| `cubism` | Our own rule, after the strokes of Haeberli, "Paint by numbers" (Computer Graphics 24, 1990): squares in the colour of the picture under their middle |
| `glass_tile` | Geometry: each brick is a lens that halves what lies behind it |
| `apply_canvas` | Published: Peirce, "The geometry of cloth structure" (Journal of the Textile Institute 28, 1937), for round threads that go over and under each other; that they do so in a sine, and get thinner by chance, is our own. The light is that of `bump_map` |
| `clothify` | Our own rule: chance dots, drawn out by the fast Gaussian of Young and van Vliet, one set across and one down. The light is that of `bump_map` |
| `weave` | Geometry and our own rule: ribbons that bend in a sine, with threads by chance |
| `van_gogh` | Published: Cabral and Leedom, "Imaging vector fields using line integral convolution" (SIGGRAPH 1993); Brox, Weickert, Burgeth and Mrázek, "Nonlinear structure tensors" (Image and Vision Computing 24, 2006), here with a Gaussian mean, as in Kyprianidis and Döllner, "Image abstraction by structure adaptive filtering" (2008), for the direction |
| `superpixels` | Published: Achanta and others, "SLIC superpixels compared to state-of-the-art superpixel methods" (IEEE Transactions on Pattern Analysis and Machine Intelligence 34, 2012). Ours: each pixel looks at the clusters of its cell and the eight around, and islands stay |
| `waterpixels` | Published: Machairas and others, "Waterpixels" (IEEE Transactions on Image Processing 24, 2015), and Meyer, "Topographic distance and watershed lines" (Signal Processing 38, 1994). Ours: the grid is of squares, and the water of a cell rises from its lowest pixel near the middle |
| `brush_strokes` | Published: Litwinowicz, "Processing images and video for an impressionist effect" (SIGGRAPH 1997), and Hertzmann, "Painterly rendering with curved brush strokes of multiple sizes" (SIGGRAPH 1998). The strokes are straight, as in the first; bristles, relief and settings are our own |
| `add_border` | GIMP's manual, "Add Border", which says how light each side is. That the corners are cut at a slant is our choice |
| `fuzzy_border` | Our own rule: a square is there with a chance that falls evenly from the border inwards |
| `round_corners` | Geometry |
| `slide` | Published: ISO 1007, the sizes of 35 mm film for cameras. Where the letters stand is our choice |
| `fog`, `old_photo` | Our own rules, from the noise of `images.render` and the filters above |
| `stains` | Published: Deegan and others, "Capillary flow as the cause of ring stains from dried liquid drops" (Nature 389, 1997), for the dark rim, and Beer's law for how a layer darkens. The outline is our own |
| `carve` | Lambert's law on the blurred stencil, as in `bump_map`, and a shadow of our own |
| `chrome` | Published: Blinn and Newell, "Texture and reflection in computer generated images" (Communications of the ACM 19, 1976), for the mirror. The round edge is geometry, and the sky and the land are our own |
| `depth_merge` | GIMP's manual, "Depth Merge", for what the settings do. How their numbers count and the straight ramp of `overlap` are our own |
| `filmstrip` | Published: ISO 1007, as for `slide` |
| `image_map` | Published: the HTML standard, "Image maps" |
| `blend_frames`, `burn_in` | GIMP's manual for the names of the settings. The steps in light, the straight fall of the glow and its blurred light are our own |
| `globe_frames`, `ripple_frames`, `wave_frames` | `on_sphere`, `displace` with the noise of `images.render`, and `waves`, moved a step from each picture to the next |
| `antialias` | GIMP's manual names Scale3x. Published: Mazzoleni's rule, as "Pixel-art scaling algorithms" on Wikipedia gives it. Then the mean of the nine, in light |
| `nl_filter` | The manual page of Netpbm's `pnmnlfilt`, which GIMP's manual points to, for the seven hexagons and the three ways. Published: Bednar and Watt, "Alpha-trimmed means and their relationship to median filters" (1984), and Lee, "Digital image enhancement and noise filtering by use of local statistics" (1980). What `alpha` counts in the last two ways is our own |
| `neon` | Published: Canny, "A computational approach to edge detection" (1986), for the slope of a blurred picture. The scale is worked out so that a step from 0 to 1 gives 1 |
| `hsv_noise`, `lch_noise` | GIMP's manual for what the settings do. The draws and the rule of `dulling` are our own |

## Parts of a colour and other colours (`images_parts`, `images_recolor`)

| Function | Source |
| --- | --- |
| `parts_of`, `color_of` | Published: the manual names the models. BT.601 and BT.709 give lightness and colour differences. Read off: a straight line through the 400 colours of the chart gives the scale of each part, to 0.000002: L* by 100, a* and b* by 255 with 0 in the middle, chroma by 200, hues by a full turn. GIMP's models whose names end in 256 give the same numbers in float |
| `gradient_color` | Published: the manual |
| `palette_entry` | Published: the manual. Tried: equal parts, or the nearest colour |
| `brightness` | Published: the manual speaks of how dark or light a pixel is. Tried: eight measures. The sRGB number of the luminance fits both tools, to 0.00002 |
| `hue_moved`, `hues_rotated` | Published: the manual. Not compared with GIMP. That it works in HSV is our choice |

Color Exchange is left out. The manual does not say what it works out.

## Colours as signals (`images_signals`)

| Function | Source |
| --- | --- |
| `alien` | Published: the manual speaks of a sine with a frequency and a phase for each channel. Read off: a sine fitted freely to 256 greys, at 28 pairs of a frequency and a phase, has its mean and its height at 0.5, one turn per unit of frequency, and the phase counted from the middle grey |
| `cooled` | Published: brightness, the two colour differences and the 7.5 units of NTSC's black from SMPTE 170M, the display gammas 2.2 and 2.8 from ITU-R BT.470, and the limits of 50 and 110 units for composite video. Tried: whether GIMP puts the light or the numbers of the file in. Our own: `broadcast_safe` puts the light in, where GIMP puts the numbers |

## By other methods than GIMP's (`images_transfer`, `images_focus`)

These are other methods than GIMP's, so they are not compared with it. They are tested against
NumPy and SciPy instead.

| Function | Source |
| --- | --- |
| `colors_given` | Published: Reinhard, Ashikhmin, Gooch and Shirley (2001). It does the work of Sample Colorize. Our own: the least light, 1/65535 |
| `variably_blurred` | Published: the manual for what the mask does, and Williams (1983) for mixing the two nearest of several blurs and for keeping the wide ones in larger cells. Our own: a mix with the variance asked for, a margin of cells, when the cells are doubled, and blurs that grow by the square root of 2, chosen by measuring how far the mix is from a true Gaussian |
| `focus_shares` | Published: the manual, and Perlin and Hoffert (1989) for the midpoint. Our own: how the distance is measured in each shape |
| `seamlessly_blurred` | Published: the manual |

## Photographs (`images_filters_photos`)

| Function | Source |
| --- | --- |
| `shadows_highlights` | Published: N. Moroney, "Local Color Correction Using Non-Linear Masking", IS&T/SID Eighth Color Imaging Conference, 2000, as equations 2 to 5 of J. G. Gomila Salas and J. L. Lisani, "Local Color Correction", Image Processing On Line, 2011. A strength for either end is ours. Not compared with GIMP, whose method is another. Within 2 of 255 steps of the formula in NumPy on SciPy's `gaussian_filter` |
| `remove_red_eye` | Our own rule: the red becomes the mean of green and blue where it stands out by more than a threshold. Not compared with GIMP |

## Tone mapping and dithering (`images_range`, `images_stress`, `images_dither`)

These are not compared with GIMP. They follow published papers.

| Function | Source |
| --- | --- |
| `adapted` | Published: Reinhard and Devlin (2005), "Dynamic range reduction inspired by photoreceptor physiology". Of the two means of the luminance it names, the logarithmic one gives the contrast and the plain one the light the eye is used to. Equal to the formulas in NumPy |
| `without_shade` | Published: Petro, Sbert and Morel (2014), "Multiscale Retinex", algorithm MSRCP. That 1 is added before the logarithm is our own. The blurs are the recursive filter of `images_gauss`: with a true Gaussian and scales of 2 and 5 pixels the numbers differ by up to 0.06 |
| `stressed`, `greyed` | Published: Kolås, Farup and Rizzi (2011), "Spatio-temporal Retinex-inspired envelope with stochastic sampling". One table of random places for all pixels is our own. Equal to the equations in NumPy with the same places |
| `diffused` | Published: Floyd and Steinberg (1976), and Ulichney (1987) for every second row the other way. Equal to a plain loop in Python |
| `bayer_matrix` | Published: Bayer (1973). Equal to the matrix built by its rule of doubling |
| `blue_noise` | Published: Ulichney (1993), "The void-and-cluster method for dither array generation" |

Not built: Destripe, Fattal, Lischinski and Werman (2002), and Mantiuk, Myszkowski and Seidel (2006).

## The whole picture first (`images_spread`)

| Function | Source |
| --- | --- |
| `stretched`, `hsv_stretched`, `enhanced` | Published: the manual. Tried: in which light |
| `white_balanced` | Published: the manual, for the 0.05% of the pixels at each end. Our own: an end is the first place that more pixels than that have passed |
| `equalized` | Published: the share of the pixels no brighter. Tried: the number of places |

## Blend modes and compositing (`images_blend`)

How whole stacks of layers go together is in [`../gimp_layers`](../gimp_layers/README.md), and
what GIMP's own files hold in [`../gimp_xcf`](../gimp_xcf/README.md).

| Function | Source |
| --- | --- |
| `laid_over` | Published: Porter and Duff (1984) |
| Normal, Multiply, Screen, Overlay, Darken, Lighten, Dodge, Burn, Hard Light, Difference, Exclusion | Published: W3C, "Compositing and Blending Level 1" |
| Soft Light | Published: the curve known as Pegtop's, `(1 - 2t) b² + 2tb`. GIMP does not use the W3C's |
| Addition, Subtract, Divide, Linear Burn, Linear, Vivid and Pin Light, Hard Mix, Grain Extract and Merge | Published: the usual definitions, which the manual gives for several |
| Luma, Luminance, HSV, HSL and LCh modes | Published: what the name says, in a standard colour space. Read off: what a grey does |
| In which light each works | Tried: both, for every mode |
| `dissolved`, `grain` | Read off: GIMP 3.2.2 covers a pixel or leaves it out, as many as the alpha times the opacity says, by a grain that lies still on the picture and is the same for all layers. The grain is not GIMP's: the hash `pcg2d` of M. Jarzynski and M. Olano, "Hash Functions for GPU Rendering", Journal of Computer Graphics Techniques 9, 2020 |
| `laid_over_older` | Published: [the page on compositing](https://developer.gimp.org/core/algorithm/compositing/) of GIMP's developer site, which has every formula and what the alphas do. Tried: sRGB numbers, and that opacity and mask multiply the smaller alpha. Read off: the next three rows |
| Its Overlay and Soft Light | The page prints the layer in one square where the picture belongs. GIMP's output fits the picture, which gives Pegtop's curve |
| Its middle in Hard Light, Grain Extract and Merge | 128 of 255, where the page has a half. The upper part of Hard Light starts from the picture as it is at that middle, so white ends at 254 of 255 on black |
| Its Saturation on a grey | The grey turns red: its hue is taken as 0 |

## Blurs (`images_blur`, `images_areas`, `images_smooth`, `images_lens`, `images_motion`)

| Function | Source |
| --- | --- |
| `gaussian_blurred`, and `images_gauss` | Published: the Gaussian, and Young and van Vliet (1995). Read off: how far the exact one reaches, from a single bright pixel at 28 deviations |
| `boxed` in `images_areas`, `motion_blurred` | Published: a mean. Read off: its reach, from a single bright pixel |
| `convolved` | Published: the definition. Tried: how alpha counts |
| `balance` | Published: GIMP's manual on Convolution Matrix gives the divisor and the offsets of 128 and 255 |
| `pixelized` | Published: the manual. Read off: where the blocks lie |
| `images_ranks`, `images_order` | Published: Huang, Yang and Tang (1979). They give what `median_blurred` gives |
| `images_middle_ranks` | Published: Huang, Yang and Tang (1979), who count the values of samples. Our own: to count the ranks of the values in their place, so that a sample may have any depth, and a second row of sums |
| `median_blurred` | Published: the median. Read off: the shape of the area. Tried: 18 numbers of steps for the alpha |
| `selected` in `images_areas` | Published: the manual. Read off: the deviation, from a single bright pixel. Tried: which pixels are compared |
| `curvature_blurred` | Published: Osher and Sethian (1988). Read off: the size of a step |
| `lens_blurred` | Published: a mean over a disc. Read off: the disc, and the weight of a pixel against its brightness |
| `zoom_blurred`, `circle_blurred` | Published: a mean along a line or an arc, by the midpoint rule. Our own: one sample for each pixel of its length |
| `zoomed`, `turned` in `images_motion` | Published: the mean along the whole line or arc, by the summed tables of Crow (1984), here in one dimension along rays and rings. It uses no rule for the number of samples, and is not compared with GIMP |

## Edges, thresholds and maps (`images_edges`, `images_local`, `images_maps`)

| Function | Source |
| --- | --- |
| `sharpened` | Published: unsharp masking. Read off: the threshold, from 20 dots of rising contrast |
| `high_passed` | Published: the picture less its blur. Tried: the order of the steps, and 1 / 2.2 against 0.4545 |
| `edges` | Published: the masks of Sobel, Prewitt's eight directions, Roberts and Laplace, in Gonzalez and Woods. Our own: the plain numbers of the masks times `amount` for every kind, and the blocks of `DIFFERENTIAL` |
| `sobel`, `gradient` | Published: the same masks. Tried: factors, borders and which channel counts |
| `gaussian_difference` | Published: Marr and Hildreth (1980) |
| `laplace_lines` | Published: zero crossings, Marr and Hildreth (1980). Our own: the whole difference as the strength. Tried: which neighbours make a crossing |
| `locally_thresholded` | Tried: 16 scales |
| `spread_by_one` | Published: the manual. Tried: which measure of light picks the pixel, over 4,000 pairs of colours |
| `distance_map`, `scaled_to` | Published: Felzenszwalb and Huttenlocher (2012), Rosenfeld and Pfaltz (1966) |
| `normal_map` | Published: the normal of a surface by central differences |

## Cleaning and wavelets (`images_clean`, `images_nearer`)

These are other methods than GIMP's, so they are not compared with it.

| Function | Source |
| --- | --- |
| `wavelet_planes` | Published: the B3-spline "a trous" transform, Starck and Murtagh (2006). GIMP's planes differ |
| `quietened` | Published: Donoho (1995), with the noise of each plane as in Starck and Murtagh. Not the method of GIMP's Noise Reduction |
| `mean_of_nearer` | Published: Harwood, Subbarao, Hakalahti and Davis (1987). GIMP's second form, with groups of four pixels, is left out |
| `deinterlaced` | Published: line averaging, de Haan and Bellers (1998). The first and last row are our own choice. GIMP's block size is left out |

## Adding noise (`images_noise`)

All of these follow what GIMP's manual says in words. Their draws are Baryon's own, so a pattern
cannot be compared with GIMP's. HSV Noise and CIE LCh Noise are left out: the manual does not say
how their Dulling draws its numbers. The normal numbers of `noisy` come from `images_grain`, worked
out in full or from tables that round to the same sample.

| Function | Source |
| --- | --- |
| `noisy` | Published: the manual, which gives half the setting as the standard deviation; Box and Muller (1958). The range of the even noise is our choice |
| `hurled` | Published: the manual |
| `picked`, `slurred` | Published: the manual, the 80% straight above included. The edges are our choice |
| `scattered` | Published: the manual. That a colour is taken and not swapped is our choice |

## Selections (`images_select`, `images_masks`, `images_scissors`,
`images_matting`)

These are not compared with GIMP either. The rim of an ellipse, how alike two colours are, and
feathering, growing, shrinking and bordering follow published definitions, and give other numbers
than GIMP.

| Function | Source |
| --- | --- |
| `round_box`, `filled` | Published: the area of a shape in each pixel, by `raster`, which `byplot` draws with. GIMP's rim is not followed |
| `alike` | Published: CIEDE2000, CIE 142-2001. That a clear pixel shows no colour is in the manual |
| `connected` | Published: the manual, and Rosenfeld and Pfaltz (1966) |
| `joined`, `inverted` | Published: Zadeh (1965) |
| `sharpened_mask` | Published: the manual puts the new edge on the dotted line, where half is selected |
| `feathered` | Published: the Gaussian. That the radius is its standard deviation is our choice |
| `grown`, `shrunk` | Published: Sternberg (1986). The disc of the pixels within the radius is our choice. GIMP's is another |
| `border` | Published: the gradient of Rivest, Soille and Beucher (1993), and the manual's half inside, half outside |
| `without_holes` | Published: Vincent (1993) |
| `distorted` | Our own: each pixel reads the mask some way off, by value noise on a grid with the smooth step 3t² - 2t³. GIMP's Distort has other settings, which the manual calls hard to predict |
| `traced` in `images_scissors` | Published: Mortensen and Barrett (1995) for the weights, and (1998) for the costs and the search. How far a way may leave its ends is our choice |
| `cut_out` in `images_matting` | Published: Levin, Lischinski and Weiss (2006), solved as Hestenes and Stiefel (1952) and Tatebe (1993) describe. |
| What is past the picture's edges, in all of them | Published: the manual's "Selected areas continue outside the image" |

## Paths (`images_paths_curves`, `images_paths_areas`, `images_paths_strokes`,
`images_paths_fit`, `images_paths_svg`)

These are not compared with GIMP. The words for a stroke are those of PDF and SVG, which define them.

| Function | Source |
| --- | --- |
| `place_on`, `split_at`, `bounds_of` | Published: the cubic Bézier curve, as in ISO 32000-1, 8.5.2.2, and de Casteljau's halving |
| `direction_on` | Published: SVG 2, 9.4, where a curve stands still |
| `flattened` | Published: Wang (1984), in Sederberg, "Computer Aided Geometric Design", chapter 10 |
| `length_of` | Published: Gauss and Legendre's rule, on halves until they agree |
| `inside` | Published: the two rules of ISO 32000-1, 8.5.3.3. The areas follow from them |
| `outlines` | Published: ISO 32000-1, 8.4.3.3 to 8.4.3.5, and SVG 2, 9.5.3, for a line of no length |
| `spans` | Published: ISO 32000-1, 8.4.3.6, and SVG 2 for an odd number of lengths. That a closed line's last dash joins the first is our choice, which both leave open |
| `outlines_of` in `images_paths_fit` | Published: marching squares, the two-dimensional case of Lorensen and Cline (1987). That the mean settles pixels that touch by a corner is our choice |
| `_corners` | Published: Chetverikov and Szabó (1999). The sizes of the triangles are our choice. |
| `_fit` | Published: Schneider (1990), written from the text. That a run within the distance of a straight line becomes one is our choice |
| `curves_of`, `text_of` in `images_paths_svg` | Published: SVG 2, 9.3 for the commands and the grammar, 9.5 for arcs out of range |
| `_read_arc` | Published: SVG 2, appendix B.2, for the middle of an arc. The handles, which put the middle of each quarter on the ellipse, follow from that |

Stroking with a paint tool is under "Brushes" below. Not built: ready-made dash patterns, for which a
program gives the lengths, and Distort.

## Brushes (`images_brushes_dabs`, `images_brushes_strokes`)

| Function | Source |
| --- | --- |
| `cover` | Published: `smoothstep` of the RenderMan Interface Specification 3.2, section 15, for the soft edge; Taubin (1991), "Estimation of planar curves, surfaces, and nonplanar space curves", for the distance to it. Lines of a hard round brush cover their width to 0.002 of a pixel |
| `stroked` | Published: the union of fuzzy sets, Zadeh (1965), "Fuzzy Sets". That a mark goes only the share `flow` of the way is our own |
| `dabs_along` | Our own, from what GIMP's manual says the settings and dynamics are for. It gives no formula |
| Airbrush and ink, `rate` | Our own, from what GIMP's manual says the two tools are for. It gives no formula |
| `Stamp` | Published: copies halved again and again, Williams (1983), "Pyramidal parametrics"; coloured marks over each other, Porter and Duff (1984), "Compositing digital images". Marks at their own size on whole pixels equal GIMP 2.10's within 1 of 255, for 36 brush files |
| `Brush.paint`, `Brush.erase` | Our own: a layer of one colour under `with_layer` with the stroke as its selection, and alpha times what the stroke leaves |

Not built: brushes with spikes.

## Fills (`images.fills`)

| Function | Source |
| --- | --- |
| `Gradient`, linear and radial, and `Spread` | Published: SVG 2, section 14.2. Equal to Chromium's SVG gradients within 1 of 255 |
| `Gradient`, conic | Published: CSS Images Module Level 4, section 3.3. Equal to Chromium's within 1 of 255 |
| `Gradient`, square and spiral | Our own geometry: the larger of two distances, and Archimedes' spiral. Equal to the same formulas in NumPy |
| Colours between two stops | Published: CSS Images Module Level 3, section 3.4.2, alpha multiplied in. Within 2 of 255 of Chromium where clear |
| `tiled`, `fill` | Our own: a picture repeated, and `with_layer` |

Not built: gradients that follow an outline, and dithered ones.

## Resource files (`images.resources`)

| Function | Source |
| --- | --- |
| `load_brush` | Published: the pages gbr and gih there, and GIMP's manual, "Creating animated brushes", for what chooses a picture. Measured: white in a grey brush paints in full. The speed that counts as full is our own |
| `load_color_lookup` | Published: Adobe, "Cube LUT Specification", version 1.0. What it leaves open, letters beyond ASCII and words of single programs, is our own rule |
| `load_palette`, `load_gradient`, `load_pattern` | Published: the pages gpl, ggr and pat of GIMP's developer site, https://developer.gimp.org/core/standards/. The order of the bytes in a pattern is not stated there; it is that of the files GIMP 2.10 installs |

Read alike: 40 palettes and 58 patterns by a reader in Python, and 36 gradients by GIMP 2.10 itself,
201 places each, within 0.006 of 1. Not built: curved, sinusoidal and spherical pieces, whose
formulas the page does not give, and Photoshop's brushes (ABR), which Adobe's published format does
not describe.

## Rendering (`images.render`, `images_render_noise`, `images_render_cells`,
`images_render_patterns`, `images_render_fractals`, `images.flames`, `images.figures`)

GIMP's manual says what each filter of its Render menu is for. The random numbers are Baryon's own.

| Function | Source |
| --- | --- |
| `lattice_noise` | Published: Perlin (2002), "Improving noise"; Gustavson and McEwan (2022), "Tiling simplex noise and flow noise in two and three dimensions"; Perlin (1985), "An image synthesizer", for octaves and turbulence. Their hashes are replaced by a table that `random.Philox` draws. Within 0.0000001 of the formulas in NumPy |
| `scattered`, `nearest` | Published: Worley (1996), "A cellular texture basis function". Minkowski's distances for every shape between a diamond and a square. Within 0.0000001 of NumPy, which tries every point |
| `checked`, `ruled` | Plain geometry: the share of each pixel that is covered |
| `rippled` | Published: Young's rule of superposition (1802) |
| `swayed` | Published: Kaneko (1989), "Pattern dynamics in spatiotemporal chaos", Physica D 34. Equal to the same steps in NumPy |
| `escapes` | Published: Peitgen and Richter (1986), "The Beauty of Fractals"; Vepstas (1997), "Renormalizing the Mandelbrot escape", for parts of a round. The Mandelbrot set has the area of the literature, 1.51 |
| `flame` | Published: Barnsley (1988), "Fractals Everywhere"; Draves and Reckase (2003, revised 2008), "The fractal flame algorithm", for the variations, the colours, the logarithm of the count, the last map and the symmetry. That the brightest pixel is 1 and brightness is alpha are our own. Equal to the same jumps in NumPy |
| `spirograph`, `lissajous` | Textbook curves: hypotrochoid, epitrochoid and the figures of Lissajous |
| `maze` | Published: depth first search, and Prim (1957), "Shortest connection networks and some generalizations", the two methods that GIMP's manual names |
| `color_by_brightness` | GIMP's manual for what it is for. Brightness is the grey of `convert("L")` |

GIMP's Solid Noise and Plasma have no function of their own: octaves of noise do the same. Not built
of its Fractal Explorer: Barnsley 1 to 3, Spider and Man-o-War.

## Retouching (`images.retouch`, `images_retouch_move`, `images_retouch_heal`, `images_retouch_light`,
`images_retouch_warp`, `images_retouch_cage`)

| Function | Source |
| --- | --- |
| `clone` | Our own: the picture moved, and `with_layer` in the selection |
| `along_plane` | Published: Heckbert (1989), "Fundamentals of texture mapping and image warping", section 2.2. Within 0.00001 of 1 of OpenCV's `getPerspectiveTransform` and `remap` |
| `healed` | Published: Pérez, Gangnet and Blake (2003), "Poisson image editing", equations 2 to 7, solved as in Tatebe (1993), "The multigrid preconditioned conjugate gradient method". Within 0.000004 of 1 of SciPy's direct solver on 13,984 pixels |
| `dragged` | Published: the upwind scheme of Courant, Isaacson and Rees (1952), "On the solution of nonlinear hyperbolic differential equations by finite differences". Equal to the same steps in NumPy |
| `lit` | Published: photographic stops, and the lightness of CIE 15. The three ranges of tones are our own: Bernstein's polynomials (1912). Equal to the formula in NumPy |
| `warp` | Published: reading a picture back along the inverse of a map, Heckbert (1989), as above; Catmull and Rom (1974), "A class of local interpolating splines". The marks, their fade (1 - t²)² and the length of their steps are our own rule. Equal to the formula for one mark within 0.01 of a pixel |
| `cage` | Published: Floater (2003), "Mean value coordinates", Computer Aided Geometric Design 20; Hormann and Floater (2006), "Mean value coordinates for arbitrary planar polygons", ACM Transactions on Graphics 25. Our own: the moved polygon has the shares, so that the picture is read backwards; what is left behind; the soft edge. GIMP's manual names no method |

Not built: GIMP's modes for keeping the strokes of a clone aligned.

## Filters by GIMP's names (`images_gimp_names`, `images_gimp_tones`, `images_gimp_use`)

These hand the settings that GIMP writes into a file to the functions above.

| Function | Source |
| --- | --- |
| `settings_of` | Read off: the names, order and usual numbers in files that GIMP saved |
| `leveled`, `curved` | Tried: a channel's own change comes first, then that of all channels |
| `hues_turned` | Tried: what is set for all hues and for one range add up |
| `browned`, `clipped`, `split`, `greyed` | Published: the manual says what each setting does. Tried: in which light |
| the amount of Edge | Read off: GIMP's pictures at 1.5, 2 and 3 are the square root of the amount times what Sobel, gradient, Roberts and differential give here, and 1, 4, 4 and 2 times that |
| `halved` | Read off: GIMP's picture of Laplace is half of ours |
| how far a layer grows, and what lies past its edges | Read off: the size of the layer, and which pixels it then shows |

## Fonts (`images_fonts_file`, `images_fonts_truetype`, `images_fonts_lines`,
`images_fonts_tables`, `images_fonts_context`, `images_fonts_shape`, `images_fonts_postscript`,
`images_fonts_along`, `images_fonts_breaks`, `images_fonts_breakclasses`, `images_fonts_fill`, `images_fonts_folders`)

These are not compared with GIMP, which leaves them to other libraries. FreeType was run to compare: every glyph of 57 TrueType fonts,
172,397 in all, has the same points, widths and characters, but for FreeType's rounding of scaled
parts to whole units. HarfBuzz was run too: seven lines of text in 105 fonts have the same glyphs at
the same places, but in one font, which lacks a letter that HarfBuzz puts together from two; an
eighth, of accents, differs in 31 fonts that have no rule for some of them.

| Function | Source |
| --- | --- |
| `read_font`, `advance`, `bearing` | Published: OpenType 1.9.1, the font file, `head`, `hhea`, `hmtx`, `maxp`, and bit 7 of `fsSelection` in `OS/2` |
| `glyph_of` | Published: OpenType 1.9.1, `cmap`, layouts 0, 4, 6, 10 and 12 |
| `truetype_curves` | Published: OpenType 1.9.1, `glyf` and `loca`, and Apple's TrueType Reference Manual, chapter 6. How deep parts may lie in parts is our choice |
| `laid_out` | Published: OpenType 1.9.1, `hmtx` |
| `rules_of`, `coverage_of`, `class_of`, `is_passed` | Published: OpenType 1.9.1, "OpenType Layout Common Table Formats", chapter 2, and `GDEF`. Which features are on follows what the registry of features says of each |
| `found_in` | Published: the sequence contexts of the same chapter |
| `shaped` | Published: OpenType 1.9.1, `GSUB`, `GPOS` and `kern`. A mark has no width since `GDEF` calls it non-spacing |
| `read_postscript`, `postscript_curves` | Published: Adobe Technical Notes 5176 and 5177. All 461,409 glyphs of 47 fonts, and 17,936 of a divided Japanese one, have the points FreeType gives. Commands that calculate, which no font at hand uses, are an error; an accent put on a letter by the last command, which the note calls obsolete, is left out |
| `Font.path_along`, `track_of`, `stand` | Published: SVG 2, section 11.8.3, "Text on a path layout rules". The nodes of 156 letters on three paths are within 0.003 of a pixel of the same rules worked out with svgpathtools and HarfBuzz, but for loose accents, which HarfBuzz first joins to their letters. Chromium sets letters on a circle about a third of a pixel farther along |
| `breaks_of`, `break_classes` | Published: Unicode Standard Annex 14 and the Unicode Character Database, version 18.0.0. All 13,256 of the examples in `LineBreakTest.txt` that are in the scripts drawn come out right |
| `filled`, `widen` | Published: Unicode Standard Annex 14, section 5.4, for soft hyphens; CSS Text Module Level 3, `text-justify`, "inter-word". Lines as full as they go are our own choice |
| `default_font` | The outlines of `dejavu_sans`, whose origin `THIRD-PARTY-NOTICES.md` states, laid out by OpenType 1.9.1. Equal to `DejaVuSans.ttf` read as a file |
| `font_folders` | Published: the XDG Base Directory Specification, and the folders that Font Book on a Mac installs fonts into |
| `needs_shaping` | Our choice, from the Unicode Standard's list of blocks |
