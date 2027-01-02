# Release notes

What each release of Baryon holds, newest first. A release is a tag on `main`; nothing is
published to a package registry yet. Releases are cut from what `main` holds every two weeks, and
each may carry new features as well as fixes.
[`ROADMAP.md`](ROADMAP.md#releases) tracks the steps of the release in progress.

## Unreleased
### Faster programs
- **PNG files of large images and of long noisy lines**, with the same pixels: an image of
  4096 × 4096 takes 0.07 s on four cores where it took 0.19, a line of a million points 0.05 where
  it took 0.17 (roadmap 3.15.89).
- **Large images in the SVG and PDF files of plots** are packed on every core: 3000 × 3000 pixels of
  noise take 1.7 s in an SVG file where they took 4.1, and 1.1 in a PDF file where they took 2.7
  (roadmap 3.15.71).
- **PNG files of a `scatter` with a size for each point**: 200,000 points take 0.3 s where they
  took 5 (roadmap 3.15.70).
- **PNG files of long noisy lines**, such as a light curve: one of a million points takes 0.25 s
  where it took 3.1 (roadmap 3.15.69).
- **`ax.contour` and `ax.contourf` of large grids**: 20 levels of an image of 1000 × 1000 take
  0.06 s where they took 1.3, and filled ones 0.10 where they took 5.5 (roadmap 3.15.68).
- **Expressions on arrays with short rows**, such as positions of shape `(n, 3)`, run as one loop
  over all the elements where the arrays lie in one piece. With rows of three numbers, arithmetic
  takes 0.4 of the time it did and `exp` 0.3 (roadmap 2.76).
- **`a.astype(float) / 2.0` and `a.copy() * b`** of arrays of floats of two or more dimensions,
  where `a` is a variable or a field: the expression reads `a` and makes no copy of it. For 9
  million numbers `a.copy() / 2.5` takes 25 ms on one core where it took 37 (roadmap 3.1.34).
- **`WCS.world_to_pixel` of many positions** in the frame of the image, with the same bits: 3.2
  million take 0.23 s on one core where they took 0.30. `block_reduce` with a function of your own
  makes no new array for each block (roadmap 4.2.4.18).
- **Compressed images and variables of FITS, HDF5 and netCDF files** are no longer copied once more
  after they are unpacked: 78 MB less for an image of 39 million pixels of 16 bits, and 3 to 5
  hundredths of the time to open it (roadmap 4.2.5.23).
- **Tile-compressed FITS images**, with the same pixels: one of 39 million pixels coded `RICE_1`, as
  sky surveys publish them, opens in 0.38 s on one core where it took 0.66 (roadmap 4.2.5.22).
- **`Background2D` and `LocalBackground` of `photutils.background`**, with the same results: an
  image of 2048 × 2048 in boxes of 50 takes 0.21 s on one core where it took 0.35 (roadmap 4.7.105).
- **`ccdproc.cosmicray_lacosmic`**, with the same results: a frame of 2048 × 2048 takes 0.36 s on
  one core where it took 1.1, and 0.28 on four where it took 0.7 (roadmap 4.2.15.14).
- **Loops that make masks**, arrays of `bool`, in release builds: `p & q` of a million elements
  takes 0.10 ms on one core where it took 0.36, `~p` 0.06 where it took 0.31, and comparing bytes
  with a number a fourteenth of the time (roadmap 2.75).
- **`rotate` and `transform` of `Image` with `BICUBIC`** for 8-bit pictures in colour, with the same
  samples: a tenth less time (roadmap 4.8.209).
- **`noise_reduction` of `images.filters`** for large pictures, with the same samples: a photograph
  of 24 million pixels takes 0.41 s on four cores where it took 0.69, 1.3 on one where it took 1.8,
  and 0.4 GB less memory (roadmap 4.8.208).
- **`shadows_highlights` of `images.filters`** for 8-bit pictures, with the same samples: a
  photograph of 24 million pixels takes 0.44 s on four cores where it took 0.78, and 1.5 on one
  where it took 2.9 (roadmap 4.8.207).
- **Peaks and labels in [`images.analysis`](docs/reference/image-analysis.md)**, with the same
  results. For a picture of 1000 × 1000 on four cores, `local_maxima` takes 5 ms where it took 60,
  `adapted_rand_error` 18 and `variation_of_information` 14 where they took 91, and
  `relabel_sequential` 3.5 where it took 25; scikit-image takes 18, 18, 19 and 24 (roadmap 4.8.80).
- **`a @ b` where `b` has few columns**, with the same bits: a 2000 × 2000 matrix times one of 4
  columns takes 2.1 ms on one core where it took 10, and 1.3 on four where it took 2.4. `moments`
  of a picture takes about half the time (roadmap 3.10.27).
- **Sorting a list of `f64`s**, with the same result: `values.sort()` and `sorted(values)` of a
  thousand numbers in no order take 3.6 microseconds where they took 7.1, of a million 8 ms where
  they took 14, and on four cores 4. It uses the processor's vector instructions, AVX2 or AVX-512,
  and every core from 300,000 numbers on ([reference](docs/reference/collection-types.md#lists),
  roadmap 2.70). `Array.sort(a)` and `a.sort()` of `f64`s do the same on x86-64: a million numbers
  take 8.7 ms where they took 19, on four cores 4 where they took 9.7, and with NaN among them 8.6
  where they took 36 ([reference](docs/reference/array-order.md#sorting), roadmap 2.72). A few sorted
  pieces one after the other take a third to three quarters of what joining them took: 500 numbers
  in six pieces 2.8 microseconds where they took 9.1 (roadmap 2.73).
- **Nearest neighbours of many points**, with the same results: `KDTree.query` of 100,000 points
  among 10,000 in the plane takes 37 ms on one core for the nearest where it took 76, and 90 for the
  nearest eight where it took 134; on four cores 13 and 27 where it took 29 and 42.
  `ShepardIDWInterpolator` takes 87 ms where it took 163, and 24 on four where it took 54
  ([reference](docs/reference/spatial.md#cost), roadmap 3.22.18).
- **Powers with a whole exponent**, with the same bits: `x ** 3.0`, `r ** -6.0` and every other from
  2 to 16 and from -16 to -2 take 1.2 to 1.6 nanoseconds in a loop where they took about 5, and 40
  for `x` below zero, and 9 outside a loop where they took 32
  ([reference](docs/reference/array-functions.md#in-loops), roadmap 1.13.47).
- **Compound models and black bodies at many points**, with the same bits: a sum of three models at a
  million points takes 9 ms on one core where it took 13, and 4 on four where it took 6.5, and a
  black body at a million wavelengths 18 and 10 where it took 23 and 10.6
  ([reference](docs/reference/astrobaryon-modeling.md#cost), roadmap 4.2.14.23).
- **Effects of a small layer in a large photograph**, with the same result: `Editor.change_effects`
  puts together only the part around the layer that they reach: 0.09 s where it took 1.05 for a
  shadow of a stroke in 12 million pixels (roadmap 4.8.216). In the example photo editor a new
  shadow, glow or outline is as wide as suits the size of the picture.
- **Saving a photograph with adjustments or more layers** as JPEG, PNG and other flat files, and
  `Editor.picture`: when the lowest layer is solid all over, the layers are not put together again.
  `picture` takes 12 ms where it took 95 for 12 million pixels and an adjustment, and in the example
  photo editor saving a black and white JPEG takes 0.5 s where it took 1.8 (roadmap 4.8.213).
- **Long lines without a space**, as Chinese has them: the places of 2,000 letters take a tenth of
  the time, and are the same (roadmap 4.8.243).

### Added
- **HDUs by name**: `fits.getdata(path, "EVENTS")`, or `extname=`, and the same in `getheader` and
  `getval`. A name the file does not have raises `KeyError`, as in AstroPy (roadmap 4.2.5.28).
- **`bins="auto"`** and NumPy's seven other rules in `stats.histogram` and `ax.hist`, with NumPy's
  numbers of bins (roadmap 3.16.6).
- **`ax.imshow` of a camera's numbers**: images of `u8`, `i16`, `u16`, `i32` and `f32` as they are
  (roadmap 3.15.107). **`ax.quiver`** takes `headwidth`, `headlength` and `headaxislength`, all 0
  for lines without heads (roadmap 3.15.108).
- **`savefig` of a sky plot** takes `bbox_inches="tight"`, `pad_inches=` and `transparent=`, as
  other plots do, so that the name at the right of a second system of coordinates stays whole
  (roadmap 4.2.10.14).
- **A second system of coordinates over a sky plot**: `ax.get_coords_overlay("galactic")` marks it
  along the top and the right, and `ax.overlays[-1].grid()` draws its grid, with AstroPy's ticks,
  labels and lines (roadmap 4.2.10.13).
- **Small gaps in plots**: `ax.set_facecolor` and `facecolor=` of `plt.axes`, `add_axes` and
  `add_subplot`; `fill_between(interpolate=True)`, up to where the curves cross;
  `errorbar(errorevery=5)`, and `errorbar` of lists; `hatch=["//", "x"]` of `pie` and `stackplot`
  (roadmap 3.15.105).
- **`plt.GridSpec` and `fig.add_gridspec`**: axes over any block of a grid, `fig.add_subplot(gs[0,
  1:])`, with rows and columns of any size, and edges and gaps of the grid's own (roadmap 3.15.104).
- **A legend of your own**: `ax.legend(handles=[plt.Line2D([0], [0], color="r", label="warm"),
  plt.Patch(color="0.8", label="no data")])` shows these entries in place of what is drawn
  (roadmap 3.15.103).
- **Small gaps of plots**: `plot(clip_on=False)` draws the whole of a marker on the edge of the
  axes, `text` and `annotate` take an `alpha`, the colormap `binary` runs from white to black, and a
  formula may hold `\binom{n}{k}` (roadmap 3.15.102).
- **Every letter of Europe's Latin alphabets in PNG and PDF plots**: `"São Paulo"` and `"Čech"` had
  an empty box in place of `ã` and `Č` ([Characters](docs/reference/plot-files.md#png-files),
  roadmap 3.15.100).
- **Errors about lines written as matplotlib writes them** name one that works for 50 more, from
  `ax.spines[["top", "right"]]` and `ax.set_title(loc=)` to `fig.legend` (roadmap 3.15.99).
- **Places in parts of the axes**: `ax.text`, `ax.plot` and `ax.fill_between` take
  `transform=ax.transAxes`, `ax.get_xaxis_transform()` and `ax.get_yaxis_transform()`, and
  `fig.text` writes at a part of the figure
  ([Where a place is](docs/reference/plot-annotations.md#where-a-place-is), roadmap 3.15.99).
- **Ticks, numbers and labels along the top and the right**: `ax.xaxis.tick_top()`,
  `ax.yaxis.tick_right()`, `set_label_position`, and `labeltop` and `labelright` of `tick_params`.
  `ax.xaxis.set_visible(False)` hides an axis
  ([The other edges](docs/reference/plot-layout.md#the-other-edges), roadmap 3.15.98).
- **`layout="constrained"`** of `plt.subplots`, `plt.figure` and `plt.subplot_mosaic` gives every
  label, title and colorbar room each time the figure is saved and keeps the axes of a row and a
  column one size, as matplotlib's does; `layout="tight"` calls `tight_layout` by itself
  ([Room for every label](docs/reference/plot-layout.md#room-for-every-label), roadmap 3.15.97).
- **Axes of any size**: `plt.subplot_mosaic("AAB;CCB")` lays a figure out as a picture of letters,
  and `plt.figure()` starts an empty one, to which `fig.add_subplot(2, 2, (1, 3))` adds axes over
  some cells of a grid and `fig.add_axes((0.6, 0.6, 0.3, 0.2))` axes at any place
  ([Axes of any size](docs/reference/plot-layout.md#axes-of-any-size), roadmap 3.15.96).
- **`contourf(x, y, p, [0, 0.05], colors="none", hatches=[".."])`** marks a region with a pattern,
  such as where a result is significant, and `hatches` gives each band a pattern of its own, in the
  colorbar too ([Patterns over the bands](docs/reference/plot-fields.md#patterns-over-the-bands),
  roadmap 3.15.94).
- **`ax.eventplot(moments)`** draws matplotlib's short line at each moment of an array, and a row of
  them for each array of a list or row of a table, each in a color and at a height of its own
  ([Marks at moments](docs/reference/plot-layout.md#marks-at-moments), roadmap 3.15.82).
- **`hatch="//"`** lays matplotlib's patterns over the bars of `bar`, `barh` and `hist`, over filled
  areas and over patches, in PNG, SVG and PDF files, and `facecolor` and `edgecolor` of
  `fill_between` and `axvspan` color the inside and the edge
  ([Patterns](docs/reference/plot-patches.md#patterns), roadmap 3.15.91).
- **`ax.hist(table)`** of an `Array[f64, 2]` counts each column as a set of data of its own, as
  matplotlib does (roadmap 3.15.92).
- **`fig.colorbar(label="counts")`** draws one colorbar for a whole grid of plots, as matplotlib's
  `fig.colorbar(im, ax=fig.axes)`, and `format="{x:.0f} K"` of a colorbar writes the numbers at its
  ticks (roadmap 3.15.90).
- **`ax.ecdf`** draws the part of the data that is at most each value, `fill_between(step="post")`
  fills under level steps, and `hist(rwidth=0.8)` leaves a gap between the bars
  ([Areas and lines without ends](docs/reference/plot-layout.md#areas-and-lines-without-ends),
  roadmap 3.15.88).
- **`byplot.dates`**, `matplotlib.dates`' rules for an axis of dates: ticks at months, weekdays,
  days or hours with `MonthLocator`, `WeekdayLocator`, `DayLocator`, `HourLocator` and four
  others, and their names by `DateFormatter` and `ConciseDateFormatter`
  ([Ticks of your own](docs/reference/plot-dates.md#ticks-of-your-own), roadmap 3.15.87).
- **`ax.xaxis.set_major_formatter("{x:.1f} km")`** and `set_minor_formatter`, on `ax.yaxis` too:
  numbers with a unit, as percentages with `PercentFormatter` and with SI prefixes with
  `EngFormatter` of `ticker`, and the texts of three others
  ([Numbers with a unit](docs/reference/plot-layout.md#numbers-with-a-unit), roadmap 3.15.86).
- **`ax.xaxis.set_major_locator(plt.MultipleLocator(0.5))`** and `set_minor_locator`, on `ax.yaxis`
  too, place ticks by a rule, as matplotlib's do: at multiples, at whole numbers, at a list, or none
  ([Ticks by rule](docs/reference/plot-layout.md#ticks-by-rule), roadmap 3.15.85).
- **`ax.fill(x, y, "r")`** fills the polygon whose corners are the points, as matplotlib's does
  ([Areas and lines without ends](docs/reference/plot-layout.md#areas-and-lines-without-ends),
  roadmap 3.15.84).
- **Lines written as matplotlib takes them** name the line that works when they stop:
  `ax.plot(x, y, "r--", x, z, "b-")`, `ax.spy(m)`, `plt.rcParams`, `mfc=`, `ax.set_xticks([])`,
  `plt.Polygon([(0.0, 0.0), ...])` and others
  ([Coming from matplotlib](docs/reference/plotting.md#coming-from-matplotlib), roadmap 3.15.83).
- **`ax.pie(shares, labels=names, autopct="%.0f%%")` and `ax.violinplot([a, b])`** draw shares of a
  whole and the shape of samples
  ([Pies and violins](docs/reference/plot-pies.md), roadmap 3.15.80 and 3.15.81).
- **`fig.supxlabel("time (s)")` and `fig.supylabel("height (m)")`** name what all the axes of a
  figure show, and `ax.hlines([1, 2], 0, 5)` and `ax.vlines` take lists
  ([Grids of plots](docs/reference/plotting.md#grids-of-plots), roadmap 3.15.79).
- **`ax.set_yscale("symlog", linthresh=0.1)`** lays an axis out by logarithms on both sides of 0
  ([Logarithms on both sides of 0](docs/reference/plotting.md#logarithms-on-both-sides-of-0),
  roadmap 3.15.78).
- **`ax.hist([a, b])`** draws several sets of data side by side in the same bins, or on one another
  with `stacked=True`
  ([Several sets in one histogram](docs/reference/plotting.md#several-sets-in-one-histogram)).
  **`ax.plot(x, y, "o-", markevery=10)`** marks every tenth point, and `drawstyle="steps-mid"` joins
  the points by steps (roadmap 3.15.77).
- **`ax.stackplot`, `ax.stairs`, `ax.axline` and `ax.fill_betweenx`** draw areas on one another, the
  outline of a histogram that is already counted, a line without ends, and an area on its side
  ([Areas and lines without ends](docs/reference/plot-layout.md#areas-and-lines-without-ends),
  roadmap 3.15.76).
- **`ax.colorbar(orientation="horizontal")`** lays a colorbar under the axes, and `shrink=`, `pad=`,
  `fraction=` and `aspect=` say how long and how far from them it is
  ([Colorbars](docs/reference/plotting.md#colorbars)). **`savefig(bbox_inches="tight")`** cuts the
  page to the plot, and `transparent=True` leaves out the white behind it
  ([The page](docs/reference/plot-files.md#the-page)) (roadmap 3.15.74).
- **`ax.set_ylim(bottom=0)`** and `ax.set_xlim(left=0)` fix one end of an axis and leave the other
  where it is, `ax.margins(x=0)` sets how much is left free beside the data, and `ax.hist` takes
  `range=(low, high)` and `log=True`
  ([Ranges and ticks](docs/reference/plotting.md#ranges-and-ticks), roadmap 3.15.73).
- **`ax.contour(x, y, Z, norm="log")`** colors its lines by logarithms, at powers of ten, and takes
  `vmin`, `vmax` and the other scales of color as `contourf` does, `linestyles="--"` and `alpha`
  (roadmap 3.15.72).
- **`ax.contourf(x, y, Z, norm="log")`** fills bands a power of ten apart in colors by logarithms,
  and `contourf` takes `vmin`, `vmax` and the other scales of color, `plt.TwoSlopeNorm` and
  `plt.BoundaryNorm` among them, as matplotlib's does (roadmap 3.15.67).
- **`ax.get_xlim()` and `ax.get_ylim()`** give the range that a plot shows now, as matplotlib's do
  ([`Axes`](docs/reference/plotting.md#axes), roadmap 3.15.66).
- **`ax.hexbin(x, y)`** counts points in the cells of a honeycomb, or takes the mean of a value
  there, as matplotlib's, for catalogs with more stars than markers can show: 5 million points take
  0.2 s, where matplotlib takes 0.5
  ([Points in a honeycomb](docs/reference/plot-fields.md#points-in-a-honeycomb), roadmap 3.15.65).
- **`plt.BoundaryNorm` and `plt.CenteredNorm`**, matplotlib's scales of one color a class and of
  colors around a middle value, for `imshow`, `pcolormesh`, `hist2d` and `scatter`
  ([Other scales of color](docs/reference/plot-fields.md#other-scales-of-color), roadmap 3.15.63).
- **`zorder` for texts, arrows, boxes and patches**: `text`, `annotate`, `quiver`, `streamplot`,
  `boxplot` and the patches of `byplot` take it, to go under or over the rest of a plot
  ([reference](docs/reference/plot-layout.md#what-is-drawn-over-what), roadmap 3.15.62).
- **Dates on a plot's axis**: `plot`, `scatter` and `fill_between` take a `date` or a `datetime`,
  the ticks fall and are named as matplotlib's, and `fig.autofmt_xdate()` turns the names (roadmap
  3.15.39). `bar`, `errorbar`, `text` and `set_xticks` take them too (roadmap 3.15.40).
- **Dates up an axis and counted**: `plot`, `scatter`, `barh`, `text` and `set_yticks` take dates as
  y, `hist` counts dates, and `pcolormesh` takes them along either axis (roadmap 3.15.41).
- `tick_params` takes the `length`, the `width` and the `pad` of the ticks, `bar` takes errors that
  differ below and above, `barh` takes `xerr`, `hist(histtype="step")` lies on its side with
  `orientation="horizontal"`, and `boxplot(whis=(5, 95))` ends the whiskers at percentiles (roadmap
  3.15.42).
- A legend's box has round corners, as matplotlib's has, so every figure with a legend looks a
  little different from before. `fancybox=False` leaves the corners square, and `framealpha` sets
  the box's opacity (roadmap 3.15.43).
- `ax.grouped_bar({"2025": [...], "2026": [...]}, tick_labels=[...])` draws sets of bars side by
  side, and `ax.label_outer()` leaves out the labels inside a grid of plots (roadmap 3.15.44).
- `ax.set(xlabel="time", yscale="log", xlim=(0, 5))` sets several things at once (roadmap 3.15.45).
- `plt.subplots(2, 3, sharex="col", sharey="row")` shares an axis within each column or row (roadmap
  3.15.46).
- `norm=plt.SymLogNorm(linthresh=0.01)`, `plt.PowerNorm(0.5)` and `plt.TwoSlopeNorm(vcenter=0)`
  color an image, a mesh, a `hist2d` or a `scatter` for values of both signs, for small values, and
  about a middle value, and their colorbars show the values (roadmap 3.15.47).
- `ax.quiverkey(Q, 0.9, 1.05, 2, "2 m/s", labelpos="E")` draws the arrow that says how long the
  arrows `Q = ax.quiver(...)` are (roadmap 3.15.48).
- `errorbar` of `byplot` draws a value that is only a limit with an arrow: `uplims`, `lolims`,
  `xuplims` and `xlolims`, for all points or for some. It also takes `elinewidth`, `capthick`,
  `linewidth`, `linestyle` and `marker`, a number for `xerr` alone, and `linestyle="none"` means no
  line everywhere
  ([error bars](docs/reference/plotting.md#error-bars-filled-areas-and-text), roadmap 3.15.49).
- `plot` and `errorbar` of `byplot` take `markerfacecolor`, `markeredgecolor` and
  `markeredgewidth`, for open markers and markers with an edge in another color
  ([markers](docs/reference/plotting.md#markers), roadmap 3.15.50).
- `ax.spines["top"].set_visible(False)` of `byplot` hides a line of the box, and `set_position`,
  `set_bounds`, `set_color` and `set_linewidth` move and change it, for axes through the origin or a
  third axis beside the second
  ([the lines of the box](docs/reference/plot-layout.md#the-lines-of-the-box), roadmap 3.15.51).
- **`pcolormesh` over slanted cells** in `byplot`: a grid in polar coordinates, or the sky of a
  tilted image, with the corners or the middles of its cells
  ([slanted cells](docs/reference/plot-fields.md#slanted-cells), roadmap 3.15.53).
- `legend(loc="upper left", bbox_to_anchor=(1, 1))` of `byplot` puts the legend beside or above the
  axes, `borderaxespad` away ([legends](docs/reference/plotting.md#legends)), and an array of text,
  such as `df["species"].unique()`, names the boxes of `boxplot`, the ticks of `set_xticks` and
  `set_yticks`, and the places of `plot` and `scatter` (roadmap 3.15.55).
- `ax2 = ax.twinx()` is one error, which says what to write, and the lines that use `ax2` are none;
  the same for any method that returns nothing and is called without its arguments (roadmap
  3.15.56).
- `zorder` in `byplot`: `ax.scatter(x, y, zorder=3)` draws the markers over the lines, and most
  methods that draw take it. `ax.set_axisbelow(True)` puts the grid under the bars. The places are
  matplotlib's ([what is drawn over what](docs/reference/plot-layout.md#what-is-drawn-over-what)).
  An outline of `hist(histtype="step")` now lies over the grid, as there (roadmap 3.15.52).
- **Box plots**: `ax.boxplot` draws a box and whiskers for each list, array or column, with
  matplotlib's quartiles, whiskers, notches and elements beyond (roadmap 3.15.37).
- **Grids, labels and ticks of a plot in full**: `ax.grid(which="minor")`, a `color`, a `fontsize`
  and a `labelpad` for `set_xlabel` and `set_ylabel`, and `colors`, `labelcolor` and `labelsize` for
  `tick_params`, beside its `rotation` (roadmap 3.15.36).
- **`ax.hist(orientation="horizontal")`**, `cumulative=True` and `weights=`; `ax.text(i, j, s)`
  and turned ticks at whole numbers held in variables (roadmap 3.15.36).
- **Numbers on bars**: `bar` and `barh` return their bars and `ax.bar_label` writes on them, as
  matplotlib does; `color` and `label` may be lists, a color and a name for each bar; and a name
  that begins with `_` stays out of a legend (roadmap 3.15.35).
- **`ax.errorbar` with errors that differ** below and above, `yerr=[low, high]`, or to the left and
  the right (roadmap 3.15.35).
- **`baryon` names the word that is wrong in a command**, where it gave the usage line alone or the
  system's words: an option that does not exist, with the one that is close; an option before the
  command; a program's arguments without `--`; a folder or a command that is misspelled; a folder
  whose program is in one below it; a source file that is not UTF-8. `baryon test` says
  why no test ran (roadmap 1.11.11).
- **More of what NumPy does with arrays**: `sum` and `mean` of an array of complex numbers along an
  axis and of rank 3, with NumPy's bits, and the built-in `sum` of a line of them;
  `Array([row, other])` of lists held in variables; places in a tuple, `Array.hsplit(m, (3, 4))`;
  `math.fsum` of a generator (roadmap 1.14.73).
- **`simpson`, `romb` and `cumulative_trapezoid` of a matrix**, with `axis=` as `trapezoid` has it
  and SciPy's bits (roadmap 3.19.13).
- `ax.bar` takes `align="edge"`, `yerr=` with `capsize=` and `ecolor=`, and `color="none"` for open
  bars. `ax.imshow` draws RGB and RGBA pictures and takes `interpolation="nearest"`, `"bilinear"`
  and `"none"`. `plot`, `scatter`, `bar`, `barh`, `hist`, `set_xticks` and `set_yticks` take a
  `list[int]` held in a variable (roadmap 3.15.33).
- **The slips of a first hour are named once**, and the rest of the file is still read: `print "hi"`
  gets the call to write, `if x = 5:` the `==`, tabs mixed with spaces the first line that differs,
  and `Path`, `deprecated`, `datetime.now()` and other names pasted without their import get the
  line to add (roadmap 1.11.12).
- **Errors that say what to write** where a program calls an array, a plot or a list as NumPy,
  matplotlib and Python do: `linalg.eigh` of whole numbers, `linalg.eigvals` of complex ones,
  `m.dot(v)`, `np.moveaxis`, `np.set_printoptions`, `ax.show()`, `ax.errorbar` with whole numbers,
  `chain.from_iterable` and `xs.extend((2, 3))`. The errors of `rng.normal` name its parameters
  as the documentation does (roadmap 1.11.13).
- **Locks and colour tags of layers**: `layer.locks` and `layer.tag` of `images.layers` say which
  layers a person locked and how they marked them. `.psd` and `.xcf` files both keep them, also from
  one to the other; until now a Photoshop file lost them
  ([reference](docs/reference/image-layers.md#locks-and-colour-tags), roadmap 4.8.245).
- **Bevel and emboss of a layer**: `Effect.bevel` of `images.layers` slants the edge of a layer
  inwards, outwards or to both sides, with light on one side and shadow on the other, and follows
  the layer. `.psd` files keep it, and those that Photoshop saved look as it shows them. In the
  example photo editor it is in Effects
  ([reference](docs/reference/image-layers.md#a-bevel), roadmap 4.8.242).
- A guide page, [Pictures and windows](docs/guide/pictures-and-windows.md), leads from one photograph
  to a small picture editor in a window of its own, in six programs. The reference has its chapters
  on pictures and windows together, in the order they are needed, and [the chapter on
  controls](docs/reference/gui.md#functions-and-dialogs-of-your-own) says how to write functions and
  dialogs of your own (roadmap 4.8.285).
- A guide page, [Tables and files](docs/guide/tables-and-files.md), reads a table from each kind of
  file and writes it back, in six programs: sales by month, an export with other commas, a file
  without headings, a folder of logs, dates in Parquet, FITS and HDF5. The
  [list of the reference's chapters](docs/reference/README.md) has the pages on astronomy together,
  under headings of their own (roadmap 3.14.14).
- [Data, files and plots](docs/guide/data-files-and-plots.md) fits a curve to measurements and draws
  what is left over, and [Sharing a program](docs/guide/sharing-programs.md) says which other Linux
  systems a built program runs on. The pages that set NumPy's, SciPy's and pandas's guides beside
  Baryon, and the list of what is coming, no longer call things missing that work (roadmap 0.8.47).
- **Shadows and glows inside of a layer, satins and contours**: `Effect.inner_shadow`,
  `Effect.inner_glow` and `Effect.satin` of `images.layers`, a `ramp` for the colours of a glow, and
  `Contour`, a curve for how a shadow, a glow or a satin fades. `.psd` files keep all of them, and
  those that Photoshop saved look as it shows them. In the example photo editor Effects has the
  three ([reference](docs/reference/image-layers.md#layer-effects), roadmap 4.8.241).
- **Text on a path**: `Text(..., path=curve)` of `images.editing` stands on any curve and stays a
  text whose words, looks and size can be changed. `Text.cursors` says where a cursor stands between
  its letters, and `Path.places` gives the places and directions along any curve. In the example
  photo editor Write has On, which puts a text on a path of the picture
  ([reference](docs/reference/image-editing.md#a-text-on-a-path), roadmap 4.8.237).
- **Letters of one text in several fonts, sizes and colours**: `Text.parts` and `TextPart` of
  `images.editing`, `Text.restyle` for some of the letters, and `Text.retype`, which changes the
  words and lets the parts follow. Such texts of GIMP's and Photoshop's files stay texts, and GIMP
  finds them in the `.xcf` files that are saved. In the example photo editor size, font, colour, B
  and I are for the letters that are selected
  ([reference](docs/reference/image-editing.md#letters-that-look-different), roadmap 4.8.236).
- **Texts of Photoshop files** that can still be changed: `open_layers` and `Editor.open` read the
  words, font, size, colour, alignment and box of a text layer in a `.psd` or `.psb` file, which
  keeps Photoshop's pixels until then, and an `.xcf` file saved from it has them for GIMP
  ([reference](docs/reference/image-layers.md#the-texts-of-a-photoshop-file), roadmap 4.8.227).
- **Guides of Photoshop files** are read and written, by `open_layers`, `save_layers` and an
  `Editor` ([reference](docs/reference/image-layers.md#guides), roadmap 4.8.219).
- **What a file held and the editor does not keep is listed**: `Editor.left_out` names each thing
  with its layer ([reference](docs/reference/image-editing.md#files)), and File, Not kept shows them
  in the example photo editor, first those that change how the picture looks. Its filters have
  Seamless tile, for the background of a page (roadmap 4.8.226).
- **Quicker ways with the controls of [`gui`](docs/reference/gui.md#the-keyboard)**: a click on the
  number beside a slider, or Enter on the slider, lets a person type another; in open rows, such as
  a list of fonts, letters find a row; and a double click selects a word (roadmap 4.8.225).
- **An exact colour in the example photo editor**: a click on one of the two chosen colours takes
  `#e0a040`, a name, or red, green and blue as numbers
  ([An editor with a window](docs/guide/coming-from-gimp.md#an-editor-with-a-window), roadmap
  4.8.224).
- **Space between the letters of a text**: `Text.letter_spacing` of the image
  [editor](docs/reference/image-editing.md#texts), and in the example photo editor Letters apart and
  Lines apart. Texts of `.xcf` files with such space stay texts, and GIMP finds it in the files that
  are saved (roadmap 4.8.222).
- **Move the layer in the example photo editor takes what is under the mouse**, and chooses it, so
  that a person need not look for it in the list; with Shift it pulls the chosen layer. A photograph
  that fills the picture is pulled only once it is chosen
  ([An editor with a window](docs/guide/coming-from-gimp.md#an-editor-with-a-window), roadmap
  4.8.223).
- **The example photo editor opens animations and TIFF files of several pages**, every picture on a
  layer of its own, where it showed the first and did not say so. Its Open dialog lists every kind of
  file that `Image.open` reads ([An editor with a window](docs/guide/coming-from-gimp.md#an-editor-with-a-window),
  roadmap 4.8.221).
- **A brush shows the filters above it while it paints** in the example photo editor: a shadow, a
  blur or Curves follow the stroke, as in GIMP 3, where the layer was shown without them until the
  button came up. Filters that need all of the picture still wait (roadmap 4.8.220).
- **XCF files saved while something pasted still floated** above a plain layer open, with
  [that part as a layer of its own](docs/reference/image-layers.md) (roadmap 4.8.218).
- **A wall photographed from below or from the side is straightened** in the example photo editor:
  in Scale and turn, a pull with Control takes one corner anywhere, and lines in the frame show what
  is upright ([the window](docs/reference/gui.md#the-example-photo-editor), roadmap 4.8.210).
- **`Editor.crop(box, rim="white")`** gives the room it adds a colour, in a layer of its own below
  the others, as one step: a frame around a photograph. Canvas size of the example photo editor
  asks for it ([reference](docs/reference/image-editing.md#the-whole-picture), roadmap 4.8.214).
- **What is typed takes the place of the old text** in the controls of
  [`gui`](docs/reference/gui.md#the-keyboard): Tab selects all of a text field or a spin box, and
  `gui.save_file` selects the name up to its ending (roadmap 4.8.211).
- **Texts stay texts when they are scaled**: `resize` and `transform_layer` of an `Editor` write a
  text [anew in its new size](docs/reference/image-editing.md#a-text-that-is-scaled) when it keeps
  its shape, with sharp letters and words that can still be changed. Until now it became pixels
  (roadmap 4.8.212).
- **Painting below the filters of a layer**:
  [`Editor.lift_filters`](docs/reference/image-editing.md#painting-below-filters) takes them off, a
  stroke or `fill` changes what they work on, and `change_filters` puts them back in the same step.
  The brushes, Fill, Gradient, Clear and Cut of the example photo editor do so; until now a stroke
  made what the filters did the layer's own pixels (roadmap 4.8.12.7).
- **Texts fill a box**: `Text(..., box=(300, 200))` of `images.editing` breaks its lines at spaces,
  `align="justify"` makes them all fill the width, and `Text.lines()` says where each letter stands.
  `.xcf` files carry such texts to GIMP and back, where they were pixels until now, and in the
  example photo editor a pull with Write makes the box
  ([a text in a box](docs/reference/image-editing.md#a-text-in-a-box), roadmap 4.8.206).
- **Fine edges of the example photo editor keep legs, tails and handles** that the rough selection
  goes round. `Selection.shrink` takes `keeps_thin=True` for that, which leaves [the middle of thin
  parts](docs/reference/image-selections.md#cutting-out-a-soft-thing) (roadmap 4.8.13.9).
- **Texts are typed on the picture** in the example photo editor, with a cursor where the click was
  and Enter for a new line. They can be bold, italic, centred or to the right, and a click beside a
  letter finds the text too. For this `ui.focus_field` can select a part of a text field,
  `ui.selected_in` says where the person is in it, and `ui.leave_field` takes the keyboard away
  ([the controls](docs/reference/gui.md#the-controls), roadmap 4.8.204).
- **Shadows, glows and outlines of layers go into `.xcf` files**: `save_layers` and `Editor.save`
  write them as [GIMP's Drop Shadow](docs/reference/image-layers.md#effects-in-an-xcf-file),
  where that draws nearly the same, so that GIMP 3 shows and changes them (roadmap 4.8.18.10).
  Until now a layer with an effect could not be saved there.
- **Texts keep their filters, and filters their texts**: a title with a shadow from GIMP opens as a
  text whose words can be changed, in the example photo editor too, and `.xcf` files keep both.
  `Editor.change_text` takes what the filters make of the new letters, `Editor.written`. A text no
  longer turns into pixels when a filter that stays is put on it. Shadows and blurs work only around
  the letters, so typing stays quick in a large picture.
- **Pictures of the files in the Open dialog**: [`gui.open_file(ui, preview=small)`](docs/reference/gui.md#pictures-of-the-files)
  shows a small picture before each name and a large one of the chosen file, as the example photo
  editor does. The rows of `ui.picture_list` may be higher (`row_height=`) and have no box
  (`Row(has_box=False)`), and `ListUse` says which are in sight (roadmap 4.8.203).
- **Fine edges of the example photo editor say that they are at work**: "Finding the edges ..."
  shows in the Select panel meanwhile.
- **Split view and settings kept by a name** in the example photo editor: a line in the picture has
  it without the filter at the left and with it at the right, and the menu Settings keeps what a
  filter is set to for other pictures (roadmap 4.8.200).
- **Black, grey and white picked in the picture** in the example photo editor, for Levels and White
  balance: a click on a grey card takes the colour of the lamp out of a photograph, and the settings
  can be changed further (roadmap 4.8.201).
- **Filters stay when the picture gets another size, and on a selected part**: `Editor.resize`,
  `transpose`, `rotate` and `transform_layer` take `keep_filters=True`, a `LayerFilter` has a
  [`mask`](docs/reference/image-editing.md#filters-that-stay), and `.xcf` files with such filters are
  read and written. The example photo editor uses the filters again after each of these, a blur as
  much smaller as the picture (roadmap 4.8.202).
- **Fewer steps in the example photo editor**: the tool Select has boxes of a fixed shape, such as
  3 to 2, Sharpen a threshold that leaves noise alone, Save as begins with the name of the opened
  file, and a dialog that asks for a size takes the number at once, with the new
  [`ui.focus_number`](docs/reference/gui.md) (roadmap 4.8.199).
- **Two pictures in one** in the example photo editor: Open as layer puts a file above the picture
  that is open, Paste goes into a mask while that is painted, and Mask by brightness lays the bright
  parts of one exposure on another. `Editor.add_mask` takes the mask to give (roadmap 4.8.198). A
  paste leaves the rest of a mask as fine as it was, and `.psb` files show in the dialog (roadmap
  4.8.205).
- **Squares where a picture is clear** in the window of the example photo editor, which had black
  there, and white in a JPEG file. `Editor.alpha` says where that is, quickly after a small change,
  and `Editor.save` takes a `background` for formats without clear parts (roadmap 4.8.197).
- **A photograph is ready to be changed once it is open** in the example photo editor: the layer it
  is on is chosen, not the clear one above it, so that a filter or a cut works at once. After
  `Editor.undo` of a new layer, the layer that was chosen before is chosen again (roadmap
  4.8.196).
- **A layer mask can be turned off**: `layer.mask_is_off`, and `mask_is_off` of an editor's
  `look()`, show all of the layer and keep the mask, and the files of GIMP and Photoshop hold both
  (roadmap 4.8.10.40). Until now a mask that was turned off in such a file was lost. The example
  photo editor has it in its Layer menu.
- **The data of GIMP's plug-ins stays in `.xcf` files**: a layer keeps it as
  [`layer.kept`](docs/reference/image-layers.md#data-of-plug-ins), an `Editor` also what is attached
  to the picture, and both are written back (roadmap 4.8.18.8). Until now they were lost, and
  `is_simplified` was `True` for such a file.
- **Size in print in the example photo editor**: its Edit menu asks how many pixels are an inch, or
  how wide the picture is on paper, and the saved file says so (roadmap 4.8.10.39).
- **The size in print stays**: an `Editor` keeps how many pixels of a picture are an inch on paper,
  which [`dpi_in`](docs/reference/image-printing.md) of the new module `images.printing` reads from
  JPEG, PNG, TIFF, WebP, BMP, XCF and Photoshop files, and `Image.save` and `save_layers` write with
  `dpi` (roadmap 4.8.24.3). Until now each saved file lost it, so that a picture of 300 pixels an
  inch was printed four times as large.
- **The filter `gegl:median-blur` of layers stays quick at a large radius**, in all three shapes: its
  time grows with the radius, where it grew with the square of it (roadmap 4.8.7.11).
- **A photograph keeps its notes while it has layers**: `.xcf`, `.psd` and `.psb` files carry the
  [camera's notes and the caption](docs/reference/image-layers.md#notes-and-caption), in the forms
  that GIMP and Photoshop use. `Editor.save` writes them, `save_layers` takes `exif` and `xmp`, and
  `exif_in`, `caption_in` and `xmp_in` read them (roadmap 4.8.24.2). Until now they were lost, and
  `is_simplified` was `True` for every file of GIMP 3, which writes notes into all of them.
- **Title and author in the example photo editor**: its File menu asks what to write about a
  picture, which JPEG, PNG, WebP and TIFF files then carry (roadmap 4.8.10.35).
- **Three more filters in the example photo editor**: Strange colours, Safe for television and Sun
  with rays are GIMP's Alien Map, Hot and Gradient Flare (roadmap 4.8.10.34).
- **Texts stay texts in `.xcf` files**: the words, font, size and colour of a text layer of GIMP
  are read into [`layer.text`](docs/reference/image-layers.md#the-letters-of-a-text) and written
  back, so that a text can be changed here and in GIMP. `Text` has `as_gimp`, which lays lines where
  GIMP does (roadmap 4.8.18.7). Until now such a layer became pixels.
- **Six more of GIMP's filters in `.xcf` files**: Drop Shadow, Convolution Matrix, Distance Map,
  Image Gradient, Normal Map and Alien Map are opened with their settings, changed in the example
  photo editor and saved again (roadmap 4.8.10.36). A Linear Motion Blur longer than 1,000 pixels
  and a Mean Curvature Blur of more than 500 steps, which GIMP does not write, are refused: a file
  of 3 kB could keep a program busy for minutes.
- **Filters go back into `.xcf` files**: `save_layers` and `Editor.save` keep the filters of a layer
  that GIMP 3 knows, with its pixels before them, so that GIMP shows and changes them (roadmap
  4.8.10.32).
- **The filters of a GIMP 3 file in the photo editor example**: Filters, in the Layer menu, shows
  those that the file keeps on a layer, to change, hide, move or take away (roadmap 4.8.10.31).
- **Files in which GIMP 3 keeps filters on layers**: `open_filtered` and `open_editor` of
  [`images.gimp_filters`](docs/reference/image-gimp-filters.md) read them and use 35 filters by
  GIMP's names, each compared with the picture GIMP shows (roadmap 4.8.18.5). Such files were
  refused.
- **Filters that stay on a layer**: `change_filters` of an `Editor` keeps a layer's filters apart
  from its pixels, so that their settings
  [can be changed later](docs/reference/image-editing.md#filters-that-stay), or the filters taken
  away (roadmap 4.8.12.6). In the example photo editor every filter stays on its layer unless a
  person says otherwise, and Filters in its Layer menu opens them again (roadmap 4.8.10.29).
- **The last colour and light filters of GIMP**: [`alien_map`](docs/reference/image-colors.md)
  turns slow changes of brightness into bands of colour, `broadcast_safe` is GIMP's Hot and changes
  colours that analogue television cannot carry, and
  [`gradient_flare`](docs/reference/image-lights.md#a-flare-of-your-own) draws a flare with a glow,
  rays and reflections from a program's own gradients (roadmap 4.8.10.33).
- **Captions and copyright in photographs**: the module
  [`images.captions`](docs/reference/image-captions.md) reads and changes the title, author,
  copyright, keywords and other fields in JPEG, PNG, WebP and TIFF files, `Image.save` writes them
  with `xmp`, and an `Editor` keeps them. The notes of a camera are read from and written to TIFF
  files too (roadmap 4.8.24.1). Unlike in 1.0.0, `Editor.save` leaves the serial numbers of the
  camera and the lens out of these notes; `Image.save` still writes what it is given.
- **OpenEXR files**, in which renderers and film studios keep light: `Image.open` and `Image.save`
  take them, and the module [`images.exr`](docs/reference/image-exr.md) reads and writes channels
  such as the depth, and turns light into what a screen shows and back (roadmap 4.8.20). The example
  photo editor opens and saves them too (roadmap 4.8.10.30).
- **An uneven outline and the negative of the light**: `distort` of a
  [selection](docs/reference/image-selections.md#changing) makes its edge look torn, and
  `invert(image, as_light=True)` is GIMP's Linear Invert (roadmap 4.8.10.26). The example photo
  editor shows guides and the grid in their places while it tries a filter on a large picture. A
  shadow or a glow that would take terabytes raises a `ValueError`.
- **A pulled layer follows the mouse on a large picture** in the example photo editor, and so does
  its opacity: 3 ms a step on 24 million pixels, where it took 200 (roadmap 4.8.10.27).
- **A cage around a part of a picture**: `cage` of `images.retouch` bends what lies in a polygon
  to fit [another one](docs/reference/image-retouch.md#cage) (roadmap 4.8.10.24). The example
  photo editor has it in its Layer menu, the nib of an ink pen among its tips, and those tips for
  its retouching brushes too (roadmap 4.8.10.25).
- **Nine groups in the Filter menu** of the example
  [photo editor](docs/examples/photo_editor/main.byn): it has 56 filters where it had 31, and
  turns from one to another of a group while the picture shows it (roadmap 4.8.10.23).
- **Five more filters** of `images.filters`: `antialias`, `nl_filter`, `neon`, `hsv_noise` and
  `lch_noise`, on [the page about detail](docs/reference/image-detail.md) (roadmap 4.8.10.22).
- **Smaller GIF files**: `Image.save_all` stores of each frame only what changes, in a tenth to a
  twentieth of the room for something that moves over a still ground. Such a frame reads back in
  mode `"RGBA"`, no longer `"P"` (roadmap 4.8.10.21).
- **Animations from pictures**: the module `images.animation` with `blend_frames`, `burn_in`,
  `globe_frames`, `ripple_frames` and `wave_frames`, from
  [GIMP's Animation menu](docs/reference/image-animation.md) (roadmap 4.8.10.20).
- **Pictures by depth, film strips and image maps**: `depth_merge` and `filmstrip` of
  `images.filters`, and the module `images.web` with `image_map`, from
  [GIMP's menus Combine and Web](docs/reference/image-combine.md) (roadmap 4.8.10.19).
- **Frames, wear and stencils**: `add_border`, `fuzzy_border`, `round_corners`, `slide`, `fog`,
  `stains`, `old_photo`, `carve` and `chrome` of `images.filters`, from
  [GIMP's Decor menu](docs/reference/image-decor.md) (roadmap 4.8.10.17 and 4.8.10.18).
- **Strokes of a brush and patches of colour**: `brush_strokes`, `superpixels` and `waterpixels` of
  `images.filters` complete [GIMP's Artistic menu](docs/reference/image-paintings.md) (roadmap
  4.8.10.16).
- **Canvas, cloth, ribbons and flowing strokes**: `apply_canvas`, `clothify`, `weave` and `van_gogh`
  of `images.filters`, from [GIMP's Artistic menu](docs/reference/image-paintings.md) (roadmap
  4.8.10.15).
- **Drawings and paintings from a photograph**: `cartoon`, `photocopy`, `oilify`, `cubism` and
  `glass_tile` of `images.filters`, from [GIMP's Artistic menu](docs/reference/image-paintings.md)
  (roadmap 4.8.10.14).
- **Lamps, and pictures on solid bodies**: `lighting` with suns, bulbs and spots, a relief, a
  material and a mirror, and `on_plane`, `on_sphere`, `on_box` and `on_cylinder`, from
  [GIMP's Lighting Effects and Map Object](docs/reference/image-lamps.md) (roadmap 4.8.10.13).
- **Shadows, glows and edges of a shape**: `drop_shadow`, `long_shadow`, `perspective_shadow`,
  `inner_glow`, `bevel` and `lift` of `images.filters`, from
  [GIMP's Light and Shadow menu](docs/reference/image-shadows.md) (roadmap 4.8.10.12).
- **Light in a photograph**: `bloom`, `vignette`, `supernova`, `sparkle` and `lens_flare` of
  `images.filters`, from [GIMP's Light and Shadow menu](docs/reference/image-lights.md) (roadmap
  4.8.10.11).
- **Pictures laid in pieces**: `tile`, `small_tiles`, `tile_seamless`, `paper_tile` and
  `recursive_transform` of `images.filters`, from [GIMP's Map menu](docs/reference/image-tiles.md)
  (roadmap 4.8.10.10).
- **Pictures seen through another**: `bump_map`, `displace`, `little_planet`, `panorama_view`,
  `fractal_trace` and `illusion` of `images.filters`, from
  [GIMP's Map menu](docs/reference/image-mapping.md) (roadmap 4.8.10.9).
- **Wind, cloth and paper**: `wind`, `value_propagate`, `blinds`, `curve_bend` and `page_curl` of
  `images.filters` complete [GIMP's Distorts](docs/reference/image-distorts.md). The example photo
  editor has Wind and Page curl in its Filter menu (roadmap 4.8.10.8).
- **Relief, prints and tiles**: `emboss`, `engrave`, `newsprint`, `video_degradation` and `mosaic`
  of `images.filters` are five more of GIMP's Distorts, on a
  [page of their own](docs/reference/image-prints.md). The example photo editor has three of them in
  its Filter menu (roadmap 4.8.10.7).
- **Arrays larger than memory**: after `scratch.allow()`, or with `BARYON_SCRATCH=/data` before the
  program's name, an array that does not fit in memory lies on disk, on Linux
  ([reference](docs/reference/scratch.md), a preview, roadmap 4.8.184).
- **Bent pictures**: `ripple`, `waves`, `whirl_pinch`, `spherize`, `apply_lens`, `lens_distortion`,
  `polar_coordinates`, `kaleidoscope` and `shift` of `images.filters` are GIMP's
  [Distorts](docs/reference/image-distorts.md) that move pixels. The example photo editor has four
  of them in its Filter menu (roadmap 4.8.10.6).
- **Empty edges and half clear pixels**: `crop_to_content` of
  [`images.filters`](docs/reference/image-filters.md#empty-edges) cuts off the empty edges of a
  picture, or with `inside` every empty row and column. `threshold_alpha` and `semi_flatten` make
  half clear pixels [clear or solid](docs/reference/image-colors.md#half-clear-pixels), as a GIF
  file needs them (roadmap 4.8.174).
- **A warp brush**: `warp(image, places, brush, way, amount)` of
  [`images.retouch`](docs/reference/image-retouch.md#warp) pushes, grows, shrinks and turns parts of
  a picture as if it were of rubber. `Editor.warp` does so along a stroke, with undo, and the example
  photo editor has it in Retouch and on the key W (roadmap 4.8.170).
- **Looks from `.cube` files**: `load_color_lookup(path)` of
  [`images.resources`](docs/reference/image-resources.md#tables-of-colours) reads the tables of
  colours, or LUTs, that programs for photographs and films exchange, as an adjustment of the layers
  below. The example photo editor has it in Adjust (roadmap 4.8.168).
- **How a layer mixes, in the window**: the example photo editor sets for each layer what it lies
  on, which makes holes, whether it mixes as Photoshop does, and the gamma of its edges
  ([reference](docs/reference/gui.md#the-example-photo-editor), roadmap 4.8.167).

- `unit.find_equivalent_units()` lists AstroPy's units of the same kind, as its table, with
  `include_prefix_units=True` those with a prefix too
  ([The units of one kind](docs/reference/quantity-functions.md#the-units-of-one-kind),
  roadmap 3.35.16).
- `Tabular1D` joins other models with `&`, `|` and arithmetic, `Tabular1D(...) & Shift(1.0)`, as in
  AstroPy ([Tables as models](docs/reference/astrobaryon-modeling.md#tables-as-models),
  roadmap 4.2.7.15).
- **Pull a layer about**: `Editor.move_layer((right, down))` of
  [`images.editing`](docs/reference/image-editing.md#moving-a-layer) moves what is on a layer, with
  undo, and the example photo editor has a tool for it (roadmap 4.8.78).
- **Write on a picture**: the example photo editor puts a text of any size on a layer of its own,
  and `Editor.add_layer(name, image, at)` does so with any picture
  ([reference](docs/reference/image-editing.md#a-picture-or-a-text-as-a-layer), roadmap 4.8.79).
- **Levels, curves and the other filters tried on the picture**: the example photo editor shows a
  filter's settings beside the picture, which follows them until Keep or Drop, with a chart of the
  dark and the light pixels. `Editor.replace(image, same_step=True)` puts one try in the
  place of the last ([reference](docs/reference/image-editing.md#filters), roadmap 4.8.81).
- **Cut, copy and paste**: `Editor.cut()`, `copied()` and `paste(cutout)` of
  [`images.editing`](docs/reference/image-editing.md#cut-copy-and-paste) take what is selected of a
  layer, its soft edge too, to a layer of its own, in the same picture or another. The example photo
  editor has them in its Edit menu (roadmap 4.8.82).
- **Layer masks**: an `Editor` keeps the masks of an `.xcf` file, makes one from a selection, lets a
  brush, a fill or a filter change it, and applies or removes it
  ([reference](docs/reference/image-editing.md#masks), roadmap 4.8.83). The example photo editor has
  this in its Layer menu.
- Every method of a cosmology that takes a redshift also takes an array of them, `cosmo.H(z)`,
  `cosmo.critical_density(z)` and `cosmo.comoving_volume(z)` among them, as in AstroPy
  ([Many redshifts at once](docs/reference/astrobaryon-cosmology.md#many-redshifts-at-once),
  roadmap 4.2.8.4).
- `default_cosmology.get()` and `default_cosmology.validate("WMAP9")` in `astrobaryon.cosmology`
  ([Cosmology](docs/reference/astrobaryon-cosmology.md#making-a-cosmology), roadmap 4.2.8.5).
- `fits.TableHDU.from_columns` makes a FITS text table of a list of columns with the formats `"A8"`,
  `"I6"`, `"F8.3"`, `"E15.7"` and `"D25.17"`, each at a `start` of its own if it says one, or of the
  columns of a binary table: AstroPy's file byte for byte, in half its time
  ([Making an ASCII table](docs/reference/fits-tables.md#making-an-ascii-table), roadmap 4.2.5.12).
- `fits.tabledump` writes a FITS table as text files to edit, AstroPy's byte for byte, and
  `fits.tableload` makes a table of them again
  ([A table as text files](docs/reference/fits-tables.md#a-table-as-text-files-to-edit), roadmap
  4.2.5.13).
- `join_skycoord` and `join_distance`, from `astrobaryon.table`, number the rows of two tables whose
  positions or numbers are near each other, so that `merge` joins on them: AstroPy's numbers, five to
  seven times as fast
  ([Joining on near positions](docs/reference/astrobaryon-table.md#joining-on-near-positions), roadmap
  4.2.6.27).
- `cosmo.write("lcdm.mrt")` writes a cosmology as a machine-readable table of the AAS journals,
  AstroPy's file byte for byte, and `Cosmology.read` reads one
  ([Cosmologies in files](docs/reference/astrobaryon-cosmology.md#cosmologies-in-files), roadmap
  4.2.8.6).
- `cube[0]`, `cube[0, :, :]` and `cube[:, y, x]` of a `WCS` give the system of one plane or of the
  spectrum at one pixel, for up to four axes
  ([One plane or one spectrum](docs/reference/astrobaryon-wcs.md#one-plane-or-one-spectrum), roadmap
  3.32.2).
- `DistortionLookupTable` makes a lookup-table distortion by hand, and `w.cpdis1`, `w.cpdis2`,
  `w.det2im1` and `w.det2im2` read or set those of a `WCS`
  ([Lookup tables](docs/reference/astrobaryon-wcs.md#lookup-tables), roadmap 3.32.3).
- `WCSAxes` of a system of one axis plots a spectrum with its wavelengths, frequencies or velocities
  below it, AstroPy's `RectangularFrame1D`, and `ax.coords[0].set_format_unit("Angstrom")` writes
  them in any unit of their kind ([A spectrum](docs/reference/astrobaryon-sky-axes.md#a-spectrum),
  roadmap 4.2.10.8).
- `t.plot_date` and `Time(20103.5, format="plot_date")`, the days from 1970 at which Matplotlib
  places dates ([Time](docs/reference/astrobaryon-time.md), roadmap 4.2.2.7).
- `SkyCoord` takes more of the forms AstroPy's guide shows: texts and plain numbers with a frame
  object, `SkyCoord("1h12m43.2s", "+1d12m43s", frame=Galactic())`, a distance and motions beside one
  text, `l=` and `b=` as texts, two arrays of plain numbers, a longitude beside a quantity, and a
  list of positions, `SkyCoord([vega, altair])`; `FK4(obstime="J1992.21")` takes its time as text
  ([Sky coordinates](docs/reference/sky-coordinates.md), roadmap 4.2.18.75).
- `u.Quantity([1, 2.5], u.m)` and `u.h.to(u.s, [1, 2])` take a list, and `u.Quantity` a list of
  quantities, `[60.0 * u.s, 1.0 * u.min]`, as AstroPy does; `q.decompose(bases=[u.cm, u.g, u.s])`
  writes a quantity in the base units named, and `u.Unit("")` is the unit of a plain number
  ([Units of measure](docs/reference/units.md#making-one-with-quantity), roadmap 3.35.14).
- **Brush files and a pen in an `Editor`**: `Editor.paint` takes a `Stamp`, such as `load_brush`
  reads from GIMP's `.gbr` and `.gih` files, and two `Touch`es with a pen's pressure, tilt and time.
  The marks go on from piece to piece as along one line
  ([reference](docs/reference/image-editing.md#a-pen-and-brushes-from-files), roadmap 4.8.134). The
  example photo editor has a list of tips that opens such files.
- **The pen of a drawing tablet** in windows: an `Event` has `pen`, `pressure`, `tilt` and `time`
  ([reference](docs/reference/window.md#a-pen), roadmap 4.8.136), and the example photo editor
  paints thinner lines with a light hand. No one has tried a real tablet yet.
- **The outline of the brush** follows the mouse in the example photo editor, and the keys `[` and
  `]` change its size, up to a radius of 500 pixels (roadmap 4.8.138).
- **Adjustment layers and layer effects in the example photo editor**: its Adjust menu lays ten
  changes of colour on layers of their own, whose settings open again, and Effects gives a layer a
  shadow, a glow, an outline or one colour ([reference](docs/reference/gui.md#large-pictures),
  roadmap 4.8.140).
- **A new picture, and any size for one**: the example photo editor makes a white, black or clear
  picture, scales one to a width and a height, and gives it a larger or smaller canvas. [Coming from
  GIMP](docs/guide/coming-from-gimp.md#an-editor-with-a-window) says where the editor has what is in
  GIMP's menus (roadmap 4.8.144).
- **Straighten a photograph**: `editor.rotate(angle)` of `images.editing` turns every layer by any
  angle and keeps the largest part that is full to its corners
  ([reference](docs/reference/image-editing.md#straightening)). In the example photo editor a line
  drawn along the horizon says how far (roadmap 4.8.145).
- **Nine more filters in the example photo editor**: white balance, warmth, the browns of an old
  photograph, less noise, smooth surfaces, motion and lens blur, grain and fine detail. The three
  that take seconds for a large photograph show on a small one until Keep. `ui.ruled_canvas` takes
  `corner` and `pixel`, for a part of a picture drawn small
  ([reference](docs/reference/gui.md#rulers-and-lines-to-go-by), roadmap 4.8.148).
- **Paths in an `Editor`**: `editor.paths` of `images.editing` holds curves by their names, and
  `editor.put_paths` changes them as a step. Files in `.xcf` and `.psd` keep them, where an `Editor`
  dropped them, and `crop`, `resize`, `transpose` and `rotate` take them along
  ([reference](docs/reference/image-editing.md#paths), roadmap 4.8.152).
- **Draw a path in the example photo editor**: the tool Path sets points, bends the curve between
  them, and selects inside it or paints along it. It changes the paths of GIMP's and Photoshop's
  files too ([reference](docs/reference/gui.md#the-example-photo-editor), roadmap 4.8.153).
- **Kept selections in an `Editor`**: `editor.put_channel(name, selection)` of `images.editing`
  keeps one with the picture, and `editor.channels` has those that a file of GIMP's or Photoshop's
  brings along, where an `Editor` dropped them. The example photo editor has a menu for them
  ([reference](docs/reference/image-editing.md#kept-selections), roadmap 4.8.157).
- **Edges in the example photo editor**: its tool Path selects along the edges between a few points,
  as GIMP's Scissors Select does, and its tool Select finds hair and soft edges near a rough
  selection, as Foreground Select does ([reference](docs/reference/gui.md), roadmap 4.8.160).
- **Photographs mended**: `shadows_highlights` of `images.filters` opens dark parts and holds bright
  ones back, and `remove_red_eye` takes the red of a flash out of eyes. The example photo editor has
  both ([reference](docs/reference/image-colors.md#photographs), roadmap 4.8.5.10 and 4.8.165).
- **Small PNG files from the example photo editor**: saving one asks whether it keeps all colours,
  greys, or 256, 64 or 16 colours, and shows the result and its size
  ([reference](docs/reference/gui.md), roadmap 4.8.163).
- **A histogram in the example photo editor**: how dark and light the whole picture is, or what is
  selected, for each colour ([reference](docs/reference/gui.md), roadmap 4.8.161).
- **Photoshop files**: `open_layers`, `save_layers`, `Editor.open` and `editor.save` read and write
  `.psd` and `.psb` files with their layers, groups, masks, clipping masks, channels and paths, and
  `merge_layers` mixes them as Photoshop does
  ([reference](docs/reference/image-layers.md#photoshop-files), roadmap 4.8.23.1). A small file
  that asks for more memory than `max_pixels` allows raises an `OSError`, and a gradient or a
  pattern with settings that cannot be is named in `left_out` (roadmap 4.8.10.37).
- **Adjustment layers**: `Layer.adjust(Adjustment.levels(0.1, 0.9))` changes the colours of the
  layers below it and none of their pixels, and so do curves, exposure, hue and saturation, black
  and white and seven more. `.psd` files keep them, `Editor.add_adjustment` and `change_adjustment`
  edit them, and they give the colours of Photoshop
  ([reference](docs/reference/image-layers.md#adjustment-layers), roadmap 4.8.23.3).
- **Fill opacity**: `layer.fill`, and `look.fill` in an `Editor`, is the fill opacity of a Photoshop
  file, which weakens the colour of a layer in modes such as Color Burn and Vivid Light
  ([reference](docs/reference/image-layers.md#a-layer), roadmap 4.8.23.4).
- **Layer effects**: `layer.effects = [Effect.drop_shadow(), Effect.stroke("white", 2.0)]` draws a
  shadow and a line that follow the shape of a layer or a group, and there are outer glows, colour
  overlays and gradient overlays. `.psd` files keep them, `Editor.change_effects` edits them, and
  they look as in Photoshop ([reference](docs/reference/image-layers.md#layer-effects), roadmap
  4.8.23.5).
- **Patterns**: `Effect.pattern_overlay(Pattern(Image.open("paper.png"), scale=0.5))` repeats a small
  picture over a layer, and `Effect.stroke(pattern=...)` along its edge. `.psd` files keep them, and
  they lie where Photoshop puts them, to the pixel
  ([reference](docs/reference/image-layers.md#layer-effects), roadmap 4.8.23.6).
- The soft edges of masks and outlines in a `.psd` file show as in Photoshop, and so do shapes and
  fills whose pixels the file leaves out, as in 32 bits
  ([reference](docs/reference/image-layers.md#photoshop-files), roadmap 4.8.23.7).
- **Knockout**: `layer.knockout = Knockout.LOWEST` lets a layer show the lowest one through those
  between, as a hole in them, and `GROUP` what lies below its group. `.psd` files keep it, and
  `look.knockout` changes it in an `Editor`
  ([reference](docs/reference/image-layers.md#knockout), roadmap 4.8.23.10).
- Texts of a `.psd` file have the edges that Photoshop gives them, through the new `layer.gamma`.
  Artboards have their edges and their background. Effects follow the outline of a shape where its
  gradient is clear, and a shadow falls into the picture from a fill that goes on beyond it
  ([reference](docs/reference/image-layers.md#the-gamma-of-a-layer), roadmap 4.8.23.11).
- **Tables of colours**: `Adjustment.color_lookup(table)` of `images.layers` changes the colours of
  the layers below as a LUT says. Photoshop's Color Lookup opens as one, Black & White takes a
  `tint`, and Threshold and Posterize have the steps of 16 bits with `bits=16`
  ([reference](docs/reference/image-layers.md#a-table-of-colours), roadmap 4.8.23.12).
- Models that give several values, as AstroPy writes them:
  `sky = Shift(-512.0) & Shift(-512.0) | Rotation2D(30.0)`, then `x, y = sky(column, row)` and
  `sky.inverse`, with `AffineTransformation2D`, `Mapping` and `Identity`. Taking the wrong number of
  values does not compile
  ([Models that give several values](docs/reference/astrobaryon-transforms.md), roadmap 4.2.7.7).
- The rotations on the sky and the SIP distortion as models: `RotateNative2Celestial`,
  `RotateCelestial2Native`, `EulerAngleRotation`, `RotationSequence3D`,
  `SphericalRotationSequence`, `SIP` and `InverseSIP`, and `is_separable` and
  `separability_matrix`, which tell which input each value of a model depends on
  ([On the sky](docs/reference/astrobaryon-transforms.md#on-the-sky), roadmap 4.2.7.13).
- `w.wcs.aux` reads, sets and writes the observer's place and the size of the Sun or a planet, and
  `w.wcs.cel` gives a system's projection, which `Prjprm` also gives by itself: AstroPy's `Auxprm`,
  `Celprm` and `Prjprm`
  ([The observer and the projection](docs/reference/astrobaryon-wcs.md#the-observer-and-the-projection),
  roadmap 3.32.4). `to_header()` now keeps cards such as `DSUN_OBS`, which it dropped.
- `HighLevelWCSWrapper`, `values_to_high_level_objects` and `high_level_objects_to_values`, for
  programs written against AstroPy's shared interface of world coordinates
  ([Positions on the sky](docs/reference/astrobaryon-wcs.md#positions-on-the-sky), roadmap 3.32.6).
- `wcs_to_celestial_frame(w)` gives the frame an image is in, ICRS, FK5, FK4 or Galactic, and
  `transform_to` takes it, so a catalog goes into an image's frame without asking which it is
  ([The frame of an image](docs/reference/astrobaryon-wcs.md#the-frame-of-an-image), roadmap
  3.32.7).
- `validate("image.fits")` says what is wrong with the coordinates of a FITS file, in AstroPy's
  words: old dates, units in capitals, axes that don't belong together
  ([Checking a file's coordinates](docs/reference/astrobaryon-wcs.md#checking-a-files-coordinates),
  roadmap 3.32.5).
- AstroPy's models take `fixed=` and `bounds=` when they are made, and polynomials their
  coefficients by name: `Polynomial1D(2, c0=1.0, c1=-2.0)`, then `p.c1.value`
  ([Models](docs/reference/astrobaryon-modeling.md#polynomials), roadmap 4.2.7.11).
- `fits.GroupsHDU`, `GroupData` and `Group` read and write random groups, the `.uvfits` files of
  radio interferometers, as AstroPy does
  ([Random groups](docs/reference/fits-groups.md), roadmap 4.2.5.14).
- `fits.StreamingHDU` writes an image larger than memory to a FITS file piece by piece, AstroPy's
  file byte for byte
  ([Writing an image piece by piece](docs/reference/data-files.md#writing-an-image-piece-by-piece),
  roadmap 4.2.5.15).
- `q.to_string(precision=3)`, `unit.to_string("vounit")`, the way VOTables write units, and
  `u.get_physical_type(q)`, as in AstroPy
  ([Units and quantities as text](docs/reference/quantity-functions.md#units-and-quantities-as-text),
  roadmap 3.35.15).
- **Magnitudes that know their flux:** `20.0 * u.ABmag`, `u.STmag`, `u.M_bol`, `u.m_bol`,
  `u.mag(u.ct / u.s)`, `u.dex(...)`, `u.dB(...)` and `u.Magnitude(flux)`, with AstroPy's spelling
  and numbers. `.to(u.Jy)` gives the flux, a difference of two AB magnitudes is a color, and mixing
  AB and ST magnitudes is a compile error. ECSV and VOTable files keep the unit, `mag(AB)`, and
  tables of the CDS have surface gravities in `[cm/s2]`
  ([Magnitudes of a flux](docs/reference/astrobaryon-units.md#magnitudes-of-a-flux),
  [decision 0119](docs/decisions/0119-magnitudes-of-a-physical-unit.md), roadmap 4.2.3.5).
- `g[1]` and `g[-1]` give a model of a compound one, as in AstroPy
  ([Compound models](docs/reference/astrobaryon-modeling.md#compound-models), roadmap 4.2.7.14).
- `FlagCollection` keeps arrays of flags by name for one image and checks their shapes
  ([Flags by name](docs/reference/astrobaryon-nddata.md#flags-by-name), roadmap 4.2.15.10).
- `Covariance` holds how the errors of a smoothed or rebinned spectrum or image hang together, made
  from a matrix, from draws, or from the weights of the smoothing
  ([Covariance](docs/reference/astrobaryon-nddata.md#covariance), roadmap 4.2.15.11).
- `make_gaussian_noise` of `photutils.simulation` takes a generator that several calls share,
  `rng=rng`, as well as a seed
  ([Random numbers](docs/reference/photutils-simulation.md#random-numbers)); the user guide of
  Photutils 3.2.0 was run in both languages, with the results on
  [its page](docs/reference/photutils-user-guide.md) (roadmap 4.7.101).
- **Scaling and turning one layer**: `editor.transform_layer(transform)` of `images.editing` scales,
  turns, slants or mirrors a layer, or what is selected of it, with soft edges
  ([reference](docs/reference/image-editing.md#scaling-and-turning-a-layer), roadmap 4.8.84). The
  example photo editor does it by handles in the picture. `gui.View` has `lines`, drawn over the
  picture without changing it ([reference](docs/reference/gui.md#large-pictures)).
- **Retouching a layer with a brush**: after `editor.begin()` of `images.editing`, `clone`, `heal`,
  `dodge`, `smudge`, `blur` and `sharpen` go on with a stroke as `paint` does, a piece at a time
  ([reference](docs/reference/image-editing.md#retouching), roadmap 4.8.85). The example photo
  editor has them as the tool Retouch.
- **Selecting as in GIMP** in the example photo editor: one tool for boxes, ellipses, free lines and
  areas of one colour. Shift adds to what is selected, Control takes from it, a pull inside moves
  it, and a menu lets it grow or shrink ([reference](docs/reference/gui.md#large-pictures), roadmap
  4.8.86).
- **The clipboard**: `Window.copy_text`, `copy_png`, `pasted_text` and `pasted_png` of `window`
  exchange text and pictures with other programs, on Linux and on a Mac
  ([reference](docs/reference/window.md#the-clipboard), roadmap 4.8.99). The example photo editor
  copies and pastes pictures with them.
- **Selecting in text fields**: `ui.text_field` and `ui.spin_box` of `gui` select with Shift, the
  mouse or Control and A, and copy, cut and paste ([reference](docs/reference/gui.md#the-keyboard),
  roadmap 4.8.99). `ui.is_typing()` says whether these keys are for a text.
- **Bucket fill**: `Editor.fill(color, area)` fills a selection of its own, such as
  `Selection.region`, all that looks like a place
  ([reference](docs/reference/image-editing.md#a-part-of-the-picture), roadmap 4.8.87). The example
  photo editor has it as the tool Fill, and beside it Gradient, which a pull of the mouse lays.
- **Texts that stay texts**: `editor.add_text(Text("Vega", size=48.0))` of `images.editing` writes
  on a layer of its own, and `text()` and `change_text` change its words, size, colour, font and
  place later ([reference](docs/reference/image-editing.md#texts), roadmap 4.8.88).
  `images.fonts.installed_fonts()` names the fonts of the computer. The tool Write of the example
  photo editor does both.
- `Editor.limit_steps(memory)` and `steps_memory` of `images.editing` say how much memory the steps
  for `undo` may take, 2 GB if not set, and how much they do
  ([reference](docs/reference/image-editing.md#steps), roadmap 4.8.89).
- `Editor.merge_down()` and `Editor.flatten()` of `images.editing` make one layer of two, or of all
  ([reference](docs/reference/image-editing.md#layers), roadmap 4.8.106). The Layer menu of the
  example photo editor has both.
- **Groups of layers**: an `Editor` of `images.editing` keeps the groups of an `.xcf` file, and
  `add_group`, `remove_group` and `merge_group` make, take away and merge them. A group has a look
  and a mask of its own, and moves, turns and is copied as one
  ([reference](docs/reference/image-editing.md#groups), roadmap 4.8.116). The example photo editor
  has this in its Layer menu. `Editor.picture()` gives what all layers make, with what is clear.
- **16 bits and floats for a colour in an `Editor`**: a picture that has them keeps them through
  every change and in its file, and `editor.convert("RGBA;16")` gives them to one that has not. A
  sky made dark and light again keeps its shades, where 8 bits leave bands
  ([reference](docs/reference/image-editing.md#more-than-8-bits-for-a-colour), roadmap 4.8.92). The
  example photo editor has this as the last row of its Edit menu.
- **Lists of the layers and the steps** for a window of your own: `Editor.thumbnail(layer, size)`
  makes a small picture of a layer or its mask, `put_layer(at, depth)` puts a layer anywhere in the
  list and in or out of a group, `rename_layer(name)` names it, and `steps()` and
  `go_to_step(count)` are what GIMP's Undo History does
  ([reference](docs/reference/image-editing.md#a-list-of-layers-in-a-window), roadmap 4.8.93).
- **A list with small pictures** in `gui`: `ui.picture_list` has a box to switch each row on or off
  and lets a person pull rows into another order
  ([reference](docs/reference/gui.md#a-list-with-pictures), roadmap 4.8.93).
  `ui.column(left=x)` starts a column anywhere, and `ui.room()` says what is free.
- **The example photo editor in one window**: the layers and the steps are listed right of the
  picture, the tools have GIMP's single keys, and several pictures can be open
  ([reference](docs/reference/gui.md#a-small-photo-editor), roadmap 4.8.93).
- **Rulers, guides and a grid**: an `Editor` of `images.editing` has
  [guides](docs/reference/image-editing.md#guides), with undo, and `.xcf` files keep them, those of
  GIMP too. `Guides.snapped` and `snapped_box` find what is near one or a grid. `ui.ruled_canvas` of
  `gui` puts [rulers](docs/reference/gui.md#rulers-and-lines-to-go-by) beside a picture, and
  `gui.View` has `marks`, lines each in its own colour. In the example photo editor guides are
  pulled out of the rulers, and most tools and a moved layer snap to them (roadmap 4.8.94).
- `Editor.save` of `images.editing` keeps what is clear in PNG, TIFF and other files with room for
  it, where it laid the picture on black ([reference](docs/reference/image-editing.md#files),
  roadmap 4.8.100).
- **Colour profiles**: `profile_in` of the new module
  [`images.profiles`](docs/reference/image-profiles.md) reads what the colours of a photograph mean,
  such as Display P3 of a phone, `to_srgb` turns them into those of a screen, and `Image.save` and
  `save_layers` write a profile with `icc_profile` (roadmap 4.8.90). An `Editor` shows a photograph
  in its true colours and [keeps its profile](docs/reference/image-editing.md#colours), and so does
  the example photo editor.
- **Camera notes**: `exif_in` of the new module [`images.exif`](docs/reference/image-exif.md) reads
  when, how and where a photograph was taken, `without_place` takes the place out, and `Image.save`
  writes the notes into JPEG and PNG files with `exif` (roadmap 4.8.91).
- **A JPEG file as it will be**: the example photo editor asks for the quality before it saves one,
  shows the picture at that quality and the size of the file, and asks what of the camera's notes
  goes along. `Editor.save` has `quality`, `notes` and `place` for that (roadmap 4.8.91).
- **WebP files open**: `Image.open` and `Image.open_all` of `images` read every kind, with and
  without loss, with alpha and as an animation, with their profile and camera notes
  ([reference](docs/reference/images.md#opening-a-file), roadmap 4.8.110).
- **WebP files saved**: `image.save("a.webp", quality=75)` makes a photograph much smaller, as JPEG
  does, and keeps its alpha; with `lossless=True` every sample stays, in a file smaller than PNG.
  Both take a colour profile and camera notes, and `Editor.save` and the example photo editor
  write them too ([reference](docs/reference/images.md#saving), roadmap 4.8.112).

### How much of AstroPy is there

- 439 of AstroPy's 919 public names are built, 50 more than in 1.0.0, and 28 are to come. That is
  94% of the names meant to be built, from 69%, **and most of the rise is not new work**: 95 names
  that were to come are now left out for good, so fewer names count. That alone made 83% of 1.0.0's
  69%; counted as before, 78% are there. The names left out are mostly error classes, base classes
  and inner parts of AstroPy, and [the list](docs/reference/astropy-coverage.md) says for each what
  to use instead (roadmap 4.2.11.2).
### Fixed
- **The label of an axis whose ticks have no numbers**, after `tick_params(labelbottom=False)` or
  above another axes that shares x, lay 3.5 points too near, over the ticks
  ([#4074](https://github.com/Baryon-Lang/Baryon/issues/4074), roadmap 3.15.96).
- The lines of `hlines`, `vlines` and `stem` stop at their ends. They reached half their width past
  them (#4040).
- **`ax.step` with a marker** marked the corners of its steps as well as the points
  ([#4032](https://github.com/Baryon-Lang/Baryon/issues/4032), roadmap 3.15.77).
- **A legend at `"best"`** could lie over a line with a gap, a NaN point, where another place was
  free ([#4029](https://github.com/Baryon-Lang/Baryon/issues/4029), roadmap 3.15.76).
- **Labels of several lines**, `ax.set_ylabel("height\n(km)")`, of axes, ticks, colorbars and
  legends stood on one line, with a box where the new one starts
  ([#4027](https://github.com/Baryon-Lang/Baryon/issues/4027), roadmap 3.15.75).
- **Filled contours** have no pale lines between their bands, and with `extend="min"` and a
  transparent color the values at the first level are no longer colored twice (roadmap 3.15.68).
- `fig.tight_layout()` no longer shrinks a plot whose title or axis label is longer than its axis;
  matplotlib leaves that length out too (#3917).
- **Plots as matplotlib draws them**: a curve over a histogram is orange and no longer the
  blue of its bars ([#3902](https://github.com/Baryon-Lang/Baryon/issues/3902)); a colorbar stands
  beside an image that keeps its shape ([#3903](https://github.com/Baryon-Lang/Baryon/issues/3903));
  a PNG file with a larger `dpi` keeps the cells of an image sharp
  ([#3904](https://github.com/Baryon-Lang/Baryon/issues/3904)).
- **`baryon check` names `z *= e` of a complex number that a `prange` loop shares**, which only
  `baryon build` refused ([#3898](https://github.com/Baryon-Lang/Baryon/issues/3898)).
- **`accumulate=` of an array of complex numbers** builds and runs, as the reference said; the
  compiler refused every such loop ([#3889](https://github.com/Baryon-Lang/Baryon/issues/3889)).
- **A program built on a new Linux starts on an older one**: one that took the remainder of two
  floats, `x % y`, or started another program, built on Ubuntu 24.04, stopped on Ubuntu 22.04 with
  ``version `GLIBC_2.38' not found``. Every program now runs on any Linux with glibc 2.34 or newer,
  wherever it was built, with the same results to the last bit and as fast as before
  ([#3879](https://github.com/Baryon-Lang/Baryon/issues/3879),
  [Sharing your programs](docs/guide/sharing-programs.md)).
- **The `baryon` command says what was wrong**: `baryon build hello hello` and an output in a folder
  that does not exist name the mistake, where they said that there is a bug in `baryon`
  ([#3873](https://github.com/Baryon-Lang/Baryon/issues/3873)). A build no longer writes over a source
  file ([#3874](https://github.com/Baryon-Lang/Baryon/issues/3874)). `baryon check` of a folder without
  a `.byn` file **now fails with status 2**, where it reported success: a script that checks such a
  folder on purpose has to leave it out ([#3875](https://github.com/Baryon-Lang/Baryon/issues/3875)).
  A `main` with a parameter gets one error and not two
  ([#3876](https://github.com/Baryon-Lang/Baryon/issues/3876)), and `baryon build -W error` shows the
  program's errors beside its warnings ([#3877](https://github.com/Baryon-Lang/Baryon/issues/3877);
  found by Claude, roadmap 1.11.10).
- A damaged `.xcf` file of 3 MB whose layers share one long name or one piece of attached data is an
  `OSError`, where it took more than 3.5 GB of memory
  ([#3790](https://github.com/Baryon-Lang/Baryon/issues/3790), found by Claude, roadmap 4.8.244).
- XCF files that GIMP saved before version 2 open when a name in them has a letter such as "é", where
  "a text is not UTF-8" was raised ([#3762](https://github.com/Baryon-Lang/Baryon/issues/3762),
  roadmap 4.8.218).
- `heal` and `warp` of an `Editor` give all of the picture that they changed beside a layer with a
  shadow, a glow or another effect. A window kept an old rim of it on the screen
  ([#3850](https://github.com/Baryon-Lang/Baryon/issues/3850), found by Claude, roadmap 4.8.280).
- A layer with a filter that stays, such as Drop Shadow, showed a cut-off shadow in the example
  photo editor after it was moved, or in a picture made larger, until its file was opened again. The
  filters are used again now, and `change_filters` of an `Editor` with `same_step=True` is part of
  the step of a `move_layer` or `crop` before it
  ([#3851](https://github.com/Baryon-Lang/Baryon/issues/3851), found by Claude, roadmap 4.8.281).
- An adjustment layer in a picture of 32 bits was gone once the picture was saved as a `.psd` file
  and opened. Saving raises a `ValueError` that names the layer: merge it down, or change the
  picture to 16 bits ([#3853](https://github.com/Baryon-Lang/Baryon/issues/3853), found by Claude,
  roadmap 4.8.282).
- A stroke below the filters that stay on a layer of an `Editor` keeps only the tiles it changed for
  `undo`. It kept the whole layer, 96 MB for one of 24 million pixels, so that `undo` reached back
  no more than 20 strokes ([#3857](https://github.com/Baryon-Lang/Baryon/issues/3857), found by
  Claude, roadmap 4.8.284).
- **`Selection.foreground` in small pictures with few marks** could give shares up to 0.31 off, as
  in 1.0.0 ([#3728](https://github.com/Baryon-Lang/Baryon/issues/3728), roadmap 4.8.13.7). It
  searches for longer now, and each step takes less time, so photographs take no longer.
- `median_blur` of a picture with an alpha channel ended the program at a radius from 817 to 1000
  ([#3705](https://github.com/Baryon-Lang/Baryon/issues/3705), found by Claude).
- `LinearLSQFitter(calc_uncertainties=True)` stopped the program for a model whose parameters are
  all fixed; the model now comes back unchanged with an empty covariance, as in AstroPy (#3511,
  roadmap 4.2.14.22).

- A library function with several versions can again be passed where a `Callable` takes fewer
  parameters, when the rest have defaults, as any other function can: `fft`, `ifft`, `trapezoid`,
  `splev`, `interpn` and `subplots`, which programs for 0.5.0 could pass and 1.0.0 refused
  ([Overloads](docs/reference/overloads.md), roadmap 1.7.159).
- A struct with a quantity among its fields kept no unit when a generic function printed it,
  `Star(distance=3.0)` for `Star(distance=3.0 pc)`, and a struct that holds structs of its own
  class, such as a tree, kept none anywhere: both now write the unit
  ([units](docs/reference/units.md), [#3435](https://github.com/Baryon-Lang/Baryon/issues/3435),
  roadmap 3.35.13).
- In an `Editor`, a half clear lowest layer showed as if it were opaque, so soft edges looked hard.
  Black shows through now ([#3429](https://github.com/Baryon-Lang/Baryon/issues/3429)).
- A class function whose first parameter is another generic class, `Polar.of(point)`, can be called
  ([#3407](https://github.com/Baryon-Lang/Baryon/issues/3407)).
- A FITS file of random groups that was opened and written again lost most of its groups, without an
  error ([#3465](https://github.com/Baryon-Lang/Baryon/issues/3465)).
- Printing an array of `f32` whose smallest value is `0.0001` writes `[0.0001]`, as NumPy does, where
  it wrote `[1.e-04]` ([#3388](https://github.com/Baryon-Lang/Baryon/issues/3388)).
- `baryon check` reports the errors of a class's `__len__` and `__getitem__` in `list(reversed(x))`,
  `list(zip(x, y))`, `max(reversed(x))` and the like, where only `baryon build` stopped before
  ([#3389](https://github.com/Baryon-Lang/Baryon/issues/3389)).
- A source line longer than 65,535 characters builds, such as a table of 14,000 numbers written on
  one ([#3381](https://github.com/Baryon-Lang/Baryon/issues/3381)).
- A loop on a GPU may use the device array and the numbers of a struct that holds a text or a list
  too, where the build stopped ([GPU loops](docs/reference/gpu.md#loops-on-the-gpu),
  [#3398](https://github.com/Baryon-Lang/Baryon/issues/3398)).
- A loop on a GPU that calls `math.sin` starts in 2 seconds with Mesa's driver for the processor,
  where it took 19, with the same results
  ([#3400](https://github.com/Baryon-Lang/Baryon/issues/3400)).
- When a GPU has no memory left to open or to build a loop, what was made up to then is given back
  ([#3399](https://github.com/Baryon-Lang/Baryon/issues/3399)).
- `baryon watch` waits until a saved file has stopped changing, where it could build one that an
  editor had emptied and not yet written, and report that `main` was missing
  ([#3526](https://github.com/Baryon-Lang/Baryon/issues/3526), roadmap 2.2.3).
- A FITS file in which a header with `NAXIS = 0` has a `PCOUNT` above 0 can be read: no data follow
  such a header, and `fits.info` and `fits.getdata` looked for the next one too far on
  ([#3491](https://github.com/Baryon-Lang/Baryon/issues/3491), roadmap 1.9.2262).
- `fits.Column` with a `bzero` of NaN raises the `ValueError` of any other wrong one, where the
  program stopped, and `fits.tableload` refuses a line of more than 10,000 characters about a column,
  which took minutes ([#3647](https://github.com/Baryon-Lang/Baryon/issues/3647), roadmap
  1.9.2265).
- A compressed FITS image that claims a huge size, after a first header that is not a FITS file's,
  raises an `OSError` where the program stopped for lack of memory
  ([#3702](https://github.com/Baryon-Lang/Baryon/issues/3702), roadmap 1.9.2266).
- `gzip.decompress` and `gzip.open` read a file of many small members in one pass: 420 kB of 20,000
  members take 5 ms where they took 14 seconds
  ([#3703](https://github.com/Baryon-Lang/Baryon/issues/3703), roadmap 1.9.2267).
- A damaged HDF5 or NetCDF-4 file whose chunk index, datatype, dataspace or shuffle filter says
  what the format does not allow raises an `OSError`, as in h5py, where some gave wrong numbers
  ([#3707](https://github.com/Baryon-Lang/Baryon/issues/3707), roadmap 1.9.2268).
- A damaged Parquet file raises a `ValueError` when a column's type or repetition contradicts the
  rest of its metadata, or its levels are in an encoding that is not read, where some gave wrong
  numbers ([#3711](https://github.com/Baryon-Lang/Baryon/issues/3711), roadmap 1.9.2269).
- A NetCDF variable whose `scale_factor` or `add_offset` holds several numbers raises an `OSError`,
  where its values were scaled by the first of them
  ([#3713](https://github.com/Baryon-Lang/Baryon/issues/3713), roadmap 1.9.2270).
- A compressed FITS image whose `ZQUANTIZ` card holds no text raises an `OSError`, where its pixels
  kept their dither ([#3714](https://github.com/Baryon-Lang/Baryon/issues/3714), roadmap 1.9.2271).

### Speed
- The first `baryon run` of a program shows its output some milliseconds sooner: the program starts
  at once, and is kept for the next run meanwhile
  ([`baryon run`](docs/reference/commands.md), roadmap 2.57).
- **Programs with loops over arrays build faster**: a table that is grouped and joined in 1.9 s as a
  release build, from 2.2, a fit with `scipy.linalg` in 1.7, from 2.05, and nine image filters in
  7.1, from 7.6. Programs run as fast as before, except that a loop over the samples of pixels in a
  stepped or turned array may take up to 7% longer (roadmap 2.68).
- **Release builds of programs that use pictures** take less time. One that blurs, resizes and saves
  a photograph builds in 5.0 s where it took 6.2, and one with nine filters, cloning, resizing and
  saving in 7.5 s where it took 9.8. The results are the same, and the programs as fast (roadmap
  2.67).
- **`threshold_li`, `match_histograms` and `shannon_entropy`** of `images.analysis` on pictures of
  floats made from bytes, with the same results: a million pixels take 12, 12 and 3 ms on four cores
  where they took 27, 41 and 16, and `mean_squared_error` 1.1 where it took 4.2 (roadmap 4.8.195).
- **`flood`, `flood_fill` and `local_maxima`** of `images.analysis`, with the same results. On a
  photograph of a million pixels `flood` takes 0.8 ms where it took 8.5, as it looks at the area
  alone, and `local_maxima` 17 ms on four cores where it took 50. 34 other places of the image
  library make their masks without an array of floats (roadmap 4.8.193 and 4.8.194).
- **Opening PNG files**, with the same samples as before. Photographs of 24 million pixels take
  0.50 s on four cores where they took 0.80, and Pillow 0.65; a drawn picture takes 0.23 s where it
  took 0.60 ([Cost](docs/reference/images.md#cost), roadmap 4.8.192).
- **`zlib`, `gzip` and every file that holds deflate streams**, such as PNG, `.npz`, HDF5 and FITS
  files, are unpacked faster. The rows of a PNG file of photographs, 24 million pixels, take
  0.27 s where they took 0.56, and 43.8 MB of numbers and text 0.16 s where they took 0.24
  ([Cost](docs/reference/compression.md#zlibdecompress), roadmap 3.27.17).
- **Stars with turned axes take a quarter of the time**: `GaussianPRF` finds each corner its pixels
  share once, so `PSFPhotometry` with it takes about half as long; and every PSF model on a large
  grid uses every core, 1024 by 1024 pixels of `GaussianPRF` 0.08 seconds from 1.2, with the same
  bits ([cost](docs/reference/photutils-psf.md#cost), roadmap 4.7.104).
- **Tables on even steps are read up to six times as fast**: `Tabular2D` at half a million points
  takes 11 ms on one core, from 47, where AstroPy takes 18, and `Tabular1D` at a million in no order
  9, from 53, with the same bits ([models](docs/reference/astrobaryon-modeling.md), roadmap
  4.2.7.16).
- **Maps of pixel areas and splines on a grid use every core**: `compute_pixel_area_map` of 2048 by
  2048 pixels takes 7 ms on four cores, from 63, and 22 on one, where Photutils takes 39; so does
  `RectBivariateSpline` at every point of a grid, with the same bits
  ([splines](docs/reference/fitpack-splines.md#rectbivariatespline), roadmap 3.21.15).
- **Many places on Earth convert on every core**: `earth_geocentric_many` and `earth_geodetic_many`
  take a million places there and back in 28 ms on four cores, from 96, with the same digits
  ([places](docs/reference/angles-and-locations.md#many-places-in-one-call), roadmap 4.2.4.17).
- **Changing a FITS file that has checksums takes a fraction of the time**, since every core adds
  up its own part of the data: `fits.setval` in an image of 64 MB takes 2.9 ms on four cores, from
  33, and 11 on one, from 37 ([cost](docs/reference/fits-updates.md), roadmap 4.2.5.20).
- **`find_peaks` and the star finders look only at the pixels above the threshold**, with the same
  results: `find_peaks` of 4096 by 4096 pixels takes 14 ms on four cores, from 183, and 44 on one,
  from 340; `IRAFStarFinder` and `DAOStarFinder` take 0.06 s, from 0.37, and 0.17 on one core, from
  0.82. An image of whole numbers with `min_separation` no longer compares every pair of equal
  peaks: 2500 by 2500 pixels take 45 ms, from 4.5 s
  ([cost](docs/reference/photutils-detection.md#cost), roadmap 4.7.102).
- **VOTables are read on every core**, with the same rows and the same errors: 300,000 rows of six
  columns take 0.10 s on four cores as text, from 0.33, and 0.14 as `BINARY2`, from 0.46, where
  AstroPy takes 2.1 and 2.7. On one core text takes 0.23, from 0.34
  ([Cost](docs/reference/votable-files.md#cost), roadmap 4.2.6.30).
- **Photutils' background estimators measure an image on every core**, with the same digits:
  `MMMBackground()(image)` of 4096 by 4096 pixels takes 0.37 s on four cores, from 1.60, and 1.27 on
  one, from 1.68. The other estimators of the background and its noise gain as much, and so does
  `SigmaClip` along a line of 200,000 values or more; shorter ones, from 20,000 values on, take
  about two thirds of the time on one core
  ([cost](docs/reference/photutils-background.md#cost), roadmap 4.2.9.20).
- **`detect_sources` takes under half the time**: 4096 by 4096 pixels with 4,000 sources take 60 ms on
  one core where they took 130, and 29 on four, from 72. `ndimage.binary_dilation` and
  `binary_erosion` gain up to a quarter on four cores
  ([Finding sources](docs/reference/photutils-segmentation.md), roadmap 4.7.99).
- **Parallel loops that follow one another start without a wait**: the other cores look for the next
  loop for 30 microseconds before they sleep. On four cores a loop of 20 microseconds' work right
  after another takes 17 microseconds where it took 52, one of 60 takes 30, from 65, and one of 140
  takes 46, from 90 ([Parallel loops](docs/reference/parallel-loops.md), roadmap 2.66).
- **ECSV files read on every core**: `Table.read` finds the rows of a long ECSV or CSV file on all
  cores. A table of a million rows and four columns takes 0.10 s on four cores where it took 0.39, and
  0.32 on one where it took 0.45; AstroPy takes 2.07
  ([Cost](docs/reference/astrobaryon-table.md#cost), roadmap 4.2.6.29).
- **`LombScargle` on several cores**: the `"fast"` and `"fastchi2"` methods, which stayed on one core,
  share their sums among all of them. 100,000 observations at 100,000 frequencies take 0.13 s on four
  cores where they took 0.22, with the same bits
  ([Cost](docs/reference/astrobaryon-lombscargle.md#cost), roadmap 4.2.9.19).
- **`nanmin` and `nanmax`** of `stats` in a third to a half of the time on one core, with the same
  results: of 1,000 numbers 0.3 µs where they took 1.1, of an image of 300 by 300 28 where they took
  92, and of the columns of a table of 500,000 rows and two columns 0.6 ms where they took 2.0
  ([Leaving out NaNs](docs/reference/statistics.md#leaving-out-nans), roadmap 4.2.19.42).
- **`sum`, `mean`, `var`, `std`, `min` and `max` along an axis run on every core** for large float
  arrays, with the same digits: for 15 images of 1024 × 1024, `a.mean(axis=0)` takes 3.6 ms on four
  cores where it took 15, `a.std(axis=0)` 5.6 where it took 32, and `a.max(axis=0)` 3.8 where it took
  18; on one core 1.1 to 2.5 times as fast
  ([reductions along an axis](docs/reference/array-methods.md#reductions-along-an-axis)).
- **`a.sum()`, `a.mean()` and `a.dot(b)` of large arrays run on every core**, with the same bits:
  16 million `f64` take 2.3 ms on four cores where they took 7.5. Those of a view, such as a column,
  a transpose or `image[::2, ::2]`, no longer copy it whole first: 2 to 7 times as fast on one core,
  and a transpose of 3000 × 3000 on four cores in 2.6 ms where it took 54
  ([the order `sum` adds in](docs/reference/array-methods.md#the-order-sum-adds-in)).
- **Photometry through sky apertures** holds the positions of its apertures as columns, not as one
  `SkyCoord` each: on one core, `aperture_photometry` of 2,000 stars takes 3.1 ms where 1.0.0 took
  5.7, and of 100,000 stars 180 ms where it took 530 (Photutils: 4.8 and 290 ms), with the same
  digits. A `SkyPolygonAperture` from a list of positions in two frames now raises the `ValueError`
  of the other sky apertures; its `positions` stopped the program before
  ([sky apertures](docs/reference/photutils-sky-apertures.md)).
- **`a.max(axis=k)`, `a.min(axis=k)`, `a.std(axis=k)` and `a.var(axis=k)` along the axes before the
  last**, on one core: the largest of 15 images of 1024 by 1024 pixels takes 20 ms where it took 38,
  and 2 ms where it took 22 for 8-bit pixels, whose last axis gains as much. `std` and `var` store
  no copy of the array any more and are up to four times as fast. The digits are the same
  ([Reductions along an axis](docs/reference/array-methods.md#reductions-along-an-axis), roadmap
  3.10.29).
- **Statistics that leave out NaNs, along an axis**: `nansum`, `nanmean`, `nanstd`, `nanmin` and
  `nanmax` of `stats` use every core and store no copy of the array. The mean of 15 images of 1024
  by 1024 pixels takes 7 ms on four cores where it took 47, and 23 on one where it took 51 and NumPy
  takes 77; its digits are the same
  ([Leaving out NaNs](docs/reference/statistics.md#leaving-out-nans), roadmap 4.2.19.41). `nanmean`
  and `nanstd` of a matrix with no columns along axis 0 give an empty array, as NumPy's do, where
  they ended the program.
- **Many times from text with no format named, and their decimal years, in less than half the
  time**: `Time(texts)` of 100,000 ISOT texts takes 18 ms on one core where it took 81, and
  `t.decimalyear` 16 ms where it took 40, 5 for a scale without leap seconds. Both were slower than
  AstroPy before (roadmap 4.2.2.8).
- **`SourceCatalog` takes half the time or less where sources look wide**, as on an image whose
  background was not subtracted: 5,560 sources on 4096 by 4096 pixels take 1.2 s on four cores
  where they took 2.1, and one source on 100 by 100 pixels 0.4 ms on one core where it took 0.9.
  With the background subtracted it is up to a third faster. The windowed centroids read the image
  once for all their steps, and the numbers are the same
  ([Cost](docs/reference/photutils-catalog.md#cost), roadmap 4.7.92).
- **Confidence intervals of many counts**: `poisson_conf_interval` works each different count out
  once, so the `"frequentist-confidence"` intervals of 200,000 counts below 1,000 take 2 ms where
  they took 179, and AstroPy takes 211; those of `binom_conf_interval` run on every core for
  `"jeffreys"` and `"flat"` and take a quarter of the time for `"wilson"`. The digits stay the same
  ([Cost](docs/reference/astrobaryon-stats-tests.md#what-it-holds), roadmap 4.2.9.18).
- **`HCOMPRESS_1` images are read and written in less than half the time**, with the same bytes: a
  2048 by 2048 image of `i16`s is written in 65 ms on one core, from 170, and read in 69, from 159,
  where AstroPy takes 118 and 120
  ([Compressed images](docs/reference/fits-compressed.md#compressed-images), roadmap 4.2.5.18).
  Tiles of one value, as in an empty mask, are coded and read without their bit planes: 1500 by
  1500 zeros are written in 10.6 ms on one core, from 16.9, and read in 7.7, from 12.4 (4.2.5.19).
- **`zlib` and `gzip` compress in half to four fifths of the time**, with the same bytes at every
  level, and so do PNG pictures, FITS images coded `GZIP_1` and `GZIP_2` and the other files that
  hold deflate streams. On one core a 1024 by 1024 color picture is saved as PNG in 208 ms, from
  421, and a 2048 by 2048 FITS image of `i16`s coded `GZIP_2` in 0.63 s, from 1.30, where AstroPy
  takes 0.81 ([Compression](docs/reference/compression.md#zlibcompress), roadmap 3.27.15).
- **Photographs are saved as PNG** in 1.1 s on four cores and 2.7 on one for 24 million pixels, where
  it took 4.3 and 13, with the same bytes ([Cost](docs/reference/images.md#cost), roadmap 3.27.16).
- **AstroBaryon's biweight statistics run on every core**, with the same digits:
  `biweight_midvariance` and `biweight_scale` of 4 million values take 10.5 ms on four cores, from
  95, and 43 on one, from 108; `biweight_location` takes 7 ms, from 21
  ([cost](docs/reference/astrobaryon-stats.md#cost), roadmap 4.2.9.17).
- **`RipleysKEstimator` no longer holds every pair of points**, which took 1.6 GB for 10,000 stars,
  and runs on every core: K of 2,000 stars at 50 radii takes 18 ms on four cores, from 145, and 74 on
  one, from 210
  ([modes and cost](docs/reference/astrobaryon-stats-models.md), roadmap 4.2.9.17).
- `Table.write` of ECSV and VOTable files and `to_csv` make the text of the cells on every core:
  500,000 rows of four columns go to an ECSV file in 0.16 s on four cores, from 0.35, and a million
  rows of three to a CSV file in 0.24 s, from 0.50 (pandas 2.0), with the same bytes
  ([Tables with units](docs/reference/astrobaryon-table.md#cost), roadmap 4.2.6.28).
- PSF photometry of a large group of stars, fitted together, takes half the time or less: 100 stars
  0.6 s on four cores, from 1.3, and 400 stars 15 s. `linalg.qr` of 1000 rows takes 74 ms on four
  cores, from 98
  ([PSF photometry](docs/reference/photutils-psf-photometry.md#cost), roadmap 4.7.91).
- `deblend_sources` floods only the pixels of the faint parts it drops, not the whole source for
  each: a crowded field of 540 by 540 pixels takes 0.15 s, from 17.6, with the same labels
  ([Segmentation](docs/reference/photutils-segmentation.md#cost), roadmap 4.7.90).
- `ndimage.rotate`, `affine_transform`, `map_coordinates` and `spline_filter` are up to 5 times as
  fast, with the same values: turning a 512 by 512 image takes 16 ms on one core and 8 on four, from
  45 and 26 ([Image processing](docs/reference/ndimage.md#cost), roadmap 3.22.17).
- `KDTree` is built on every core, and in 0.6 of the time on one: 200,000 points in 30 ms on four
  cores, from 114. Matching 20,000 stars to 200,000 takes 29 ms, from 48, with the same matches
  ([Nearest neighbours](docs/reference/spatial.md#cost), roadmap 3.22.16).
- FITS files of HDUs, `hdul.writeto` and `fits.PrimaryHDU(image).writeto`, take 0.6 of the time for
  large images, with the same bytes: an image was copied six times on its way to the file and is
  copied twice ([FITS files](docs/reference/data-files.md#writing-a-file-of-several-hdus), roadmap
  4.2.19.40).
- Changing times between UTC and TAI, TT or UT1, taking times from each other and adding intervals
  to them take a third of the time: a million times less one in 0.07 s on one core, from 0.19
  ([Many times](docs/reference/astrobaryon-time.md), roadmap 4.2.18.77).
- **`cosmo.z_at_value` takes an array** of ages, distances, distance moduli or plain numbers, as
  AstroPy's does, and finds the redshifts on every core: a thousand ages in 0.21 s on four cores,
  where one call for each took 1.04 and AstroPy takes 3.8
  ([The redshift for a value](docs/reference/astrobaryon-cosmology.md#the-redshift-for-a-value),
  roadmap 4.2.8.8).
- **`LinearLSQFitter` with 1,000 points or more takes two fifths of the time on one core and a sixth
  on four**: a `Polynomial1D(5)` fitted to 200,000 points takes 6.9 ms on one core and 2.7 on four
  where it took 20 and 19 (AstroPy 17), and a `Polynomial2D(3)` to an image of 512 by 512 30 and 10
  from 75 and 71 (AstroPy 69). The last digits change; the errors are as small as they were. A model
  of your own is still given all of its points in one call, and its fits take the time they took
  ([Cost](docs/reference/astrobaryon-fitting.md#cost), roadmap 4.2.14.22).
- **Photutils' `SegmentationImage` is made in half the time or less**, and with it each of its edits
  measures its sources sooner: 2048 by 2048 pixels with 1200 sources take 5 ms on four cores where
  they took 12, and 18 on one where they took 32 (Photutils 19)
  ([Cost](docs/reference/photutils-segmentation.md#cost), roadmap 4.7.89).
- **Smoothing an image that has missing pixels takes half the time**, with the same bits:
  `astrobaryon.convolution.convolve` of 1024 by 1024 pixels with a gap at every 77th takes 26 ms on
  one core where it took 57 (AstroPy 90), and `interpolate_replace_nans`, which now works out only the
  missing pixels, 5 ms where it took 63 (108)
  ([Cost](docs/reference/astrobaryon-convolution.md#cost), roadmap 4.2.9.16).
- **Sigma clipping an image as a whole runs on every core**, with the same bits:
  `sigma_clipped_stats` of 2048 by 2048 pixels takes 41 ms on four cores where it took 120 (AstroPy
  588 on one), and Photutils' `detect_threshold` 60 ms where it took 195 (808)
  ([Cost](docs/reference/astrobaryon-stats.md#cost), roadmap 4.2.9.15).
- **Masks grow and shrink up to 70 times as fast**, with the same pixels: `ndimage.binary_dilation`
  of a 2048 by 2048 mask by a disk of radius 15 takes 28 ms on one core where it took 1,050 (SciPy
  440), and `SegmentationImage.make_source_mask(footprint=circular_footprint(5))` 24 ms where it
  took 367 (Photutils 220) ([Cost](docs/reference/ndimage.md#cost), roadmap 3.22.15).
- **`ccdproc.combine` and `Combiner` sort the values of many pixels side by side**, with the same
  digits but for the sign of a zero: 50 files of 2048 by 2048 pixels, clipped about their median by
  `mad_std` and averaged, take 2.6 s on one core where they took 9.9, and 0.8 s on four from 2.4; a
  median takes half its time ([Cost](docs/reference/ccdproc.md#cost), roadmap 4.2.15.13).
- **Median, percentile and rank filters of images no longer search each window**, with the same
  values: `ndimage.median_filter(image, 15)` of a 1024 by 1024 image takes 0.10 s on one core where
  it took 3.0 and SciPy takes 2.4, and a 3 by 3 one 0.014 s where it took 0.11 and SciPy takes 0.12.
  `ccdproc.ccdmask` of a 2048 by 2048 frame takes 0.35 s on four cores where it took 8.3, and
  `cosmicray_median` with a box of 11 takes 0.19 s where it took 2.0
  ([Cost](docs/reference/ndimage.md#cost), roadmap 3.22.14).
- **Kernels of the library's models are sampled faster, on every core**, with the same bits:
  `Gaussian2DKernel(20.0, mode="oversample")` takes 10 ms on one core and 2.6 on four where it took
  37, a tilted one 17 and 5 where it took 125, and `discretize_model` and `Model2DKernel` of many
  samples a third of the time or less on four cores. A model of your own is still given all of its
  points in one call
  ([Cost](docs/reference/astrobaryon-convolution.md#cost), roadmap 4.2.9.14).
- **CCD images are made and divided faster.** `CCDData(image, unit="adu")` takes 2.4 µs more than
  its copies where it took 50, as do other small jobs that read a unit from text, and dividing a
  512 by 512 image by a flat, both with uncertainties, takes 2.2 ms on one core where it took 4.4;
  the numbers keep every bit. `CCDData.read` no longer
  copies what it read: 0.02 s for a 2048 by 2048 image with an uncertainty and a mask on four
  cores, where it took 0.03 ([Cost](docs/reference/astrobaryon-nddata.md#cost), roadmap 4.2.15.12).
- **Colour images and the limits of an image use every core**, with the same pixels:
  `make_lupton_rgb` of three 2048 by 2048 images takes 0.05 s on four cores where it took 0.20,
  `make_rgb` 0.03 where it took 0.14, and an `ImageNormalize` from the smallest to the largest value
  0.012 where it took 0.041 ([Cost](docs/reference/astrobaryon-visualization.md#cost), roadmap
  4.2.10.10).
- **`jackknife_stats` of `astrobaryon.stats` no longer writes all of its samples first**: the mean of
  10,000 values takes 15 ms on one core where it took 300, with the same digits
  ([What it holds](docs/reference/astrobaryon-stats-tests.md#what-it-holds), roadmap
  4.2.9.13).
- **`photutils.centroids.centroid_sources` uses every core**, with the same centroids: a thousand
  stars fitted by `centroid_2dg` take 0.12 s on four cores where they took 0.37. A `centroid_func`
  of your own is still called for one source after the other
  ([Cost](docs/reference/photutils-centroids.md#cost), roadmap 4.7.88).
- **Lomb-Scargle periodograms use every core**, with the same bits: the methods `"slow"`,
  `"cython"`, `"scipy"` and `"chi2"` of `LombScargle`, `"flexible"` of `LombScargleMultiband` and the
  bootstrap's false-alarm probabilities take a third to a quarter of the time on four cores; 3,000
  observations at 5,000 frequencies by `"slow"` take 0.05 s where they took 0.20
  ([Cost](docs/reference/astrobaryon-lombscargle.md#cost), roadmap 4.2.9.12).
- `H`, `critical_density`, `efunc`, `inv_efunc`, `Om`, `Ob` and `Odm` of a cosmology take an array
  of redshifts several at a time: `Planck18().H(z)` takes 24 ms for a million on one core and 9 on
  four, where one redshift after the other took 74 and 18
  ([Cost](docs/reference/astrobaryon-cosmology.md#cost), roadmap 4.2.8.7).
- **Histograms are counted on every core**, with the same counts: ten million values in 100 bins
  take 0.02 s on four cores where they took 0.075, and bins given as an array or by a rule are found
  without a sort: `astrobaryon.stats.histogram(x, "scott")` of a million values takes 6 ms on one
  core where it took 55, and 3 on four. `HistEqStretch` of an image takes a fifth less time on one
  core and a third less on four
  ([Cost](docs/reference/astrobaryon-blocks.md#cost), roadmap 4.2.9.11).
- `deblend_sources` takes four fifths of the time on one core and three fifths on four, with the same
  labels ([benchmark](bench/photutils/README.md), roadmap 4.7.85).
- **Photometry in exact rectangles, rectangular rings and polygons takes about half to two thirds of
  the time**, with the same digits: 100,000 rectangles in 0.35 s on one core where they took 0.58
  ([benchmark](bench/photutils/README.md#rectangles-and-polygons-by-the-column), roadmap 4.7.84).
- **Programs that save pictures build faster**: the compiler leaves out the writers of the formats
  that a program never saves. One that opens a file and saves a PNG builds with `--release` in
  4.9 s where it took 5.9 ([Saving](docs/reference/images.md#saving), roadmap 2.61).
  `Editor.save` of `images.editing` does the same (roadmap 2.63), and `Editor.open` leaves out the
  readers of GIMP's and Photoshop's files (roadmap 2.64).
- **Painting on a layer with a shadow, a glow or an outline** puts together only the part near the
  brush: a touch takes 2 ms in place of 1,700 in a picture of 24 million pixels (roadmap 4.8.141).
- **Clear layers of an `Editor` take no memory** until something is painted there, and are there at
  once: eight on 24 million pixels take 20 MB and 5 ms together where they took 760 MB and 1.7 s
  ([reference](docs/reference/image-editing.md#layers), roadmap 4.8.131).
- **A stroke of an `Editor` begins at once**: `begin()` takes less than 1 ms on 24 million pixels
  where it copied the whole layer in 30 to 80
  ([reference](docs/reference/image-editing.md#a-first-edit), roadmap 4.8.133).

- `to_string` of 512 angles or positions or more writes on every core: 20,000 positions in 13 ms on
  four cores, from 30
  ([Angles](docs/reference/angles-and-locations.md), roadmap 4.2.18.76).
- **`groupby` by floats with many different values**, slower on one core in 1.0.0 than in 0.5.0: a
  million rows in 500,000 groups take 65 ms on one core where 1.0.0 took 93 and 0.5.0 took 67, and
  300,000 rows in 30,000 groups by a float and a whole number 11 ms, from 21 and 12. Sorting more
  than 100,000 floats is faster too (roadmap 3.13.79).
- **`groupby` by a float and a second key with 8 to 100 rows in each group** takes about half the
  time in many tables: 300,000 rows in groups of 20 take 11 ms on one core where they took 20, as
  in 0.5.0, and 10 ms on four where they took 20. With about 5 rows in each group it still takes up
  to 1.4 times as long as in 0.5.0 on one core. **Sorting 101,000 to 130,000 floats of about 1,000
  different values** takes a quarter less time on one core and a third less on four (roadmap
  3.13.80).
- **`linalg.svd` and `svdvals` of a matrix of more than 20 rows and columns are up to ten times as
  fast**: 300 by 300 takes 22 ms on one core where it took 243. `eigh` of more than 96 rows is up to
  three times as fast, 1000 rows in 0.28 s where it took 0.78. The errors are like LAPACK's
  ([Large matrices](docs/reference/linear-algebra.md#large-matrices), roadmap 3.10.22).
- **Sharpening and finding edges in 8-bit pictures**, with the same samples as before. On one core a
  drawn picture of 24 million pixels takes 1.2 s in `edge` where it took 17.6, 1.7 s in `high_pass`
  where it took 13.8, 2.3 s in `difference_of_gaussians` where it took 5.0, and 1.0 s in
  `unsharp_mask` where it took 1.7, with half the memory or less (roadmap 4.8.98).
- **`hue_saturation`, `color_balance`, `hue_chroma`, `gradient_map`, `palette_map` and
  `rotate_colors` on large 8-bit pictures**, with the same samples as before: they work out each
  colour of the picture once. On one core a picture of 24 million pixels takes 0.10 s in
  `hue_saturation` where it took 0.64, 0.11 s in `color_balance` where it took 0.88, and 0.14 s in
  `hue_chroma` where it took 3.6 ([Cost](docs/reference/image-colors.md#cost), roadmap 4.8.101).
- **`median_blur` up to a radius of 8, and `MedianFilter` and `RankFilter` up to 9 by 9**, of
  pictures of 8 and 16 bits, with the same samples as before. On one core a picture of 24 million
  pixels takes 0.6 s in `median_blur` where it took 3.0, and 0.23 s in `MedianFilter(3)` where it
  took 1.6. In `median_blur` that needs a picture without clear pixels, and in 16 bits a radius of
  at most 6 ([Cost](docs/reference/image-blurs.md#cost), roadmap 4.8.102).
- **`median_blur` of pictures of floats** gives the same samples in a twentieth of the time: 0.9 s
  on four cores for 24 million pixels at a radius of 3 where it took 19, and 2.4 s at a radius of 8
  ([Cost](docs/reference/image-blurs.md#cost), roadmap 4.8.175).
- **`Selection.by_color` and `Selection.region`** in 8-bit pictures, with the same pixels selected
  as before. On one core a picture of 24 million pixels takes 0.20 s in `by_color` where it took 9.7
  and 0.32 s in `region` where it took 11 ([Cost](docs/reference/image-selections.md#cost), roadmap
  4.8.103). Pictures of less than a million pixels, and those of 16 bits or floats, take a quarter
  to a third of the time in both. **`Selection.apply`** on a grey picture of 24 million pixels takes
  0.05 s on four cores where it took 0.73, and on floats 0.57 where it took 0.92 (roadmap 4.8.183).
- **`motion_blur` and `lens_blur`** of 8-bit pictures without clear pixels, with the same samples as
  before. On one core a picture of 24 million pixels takes 0.7 s in `motion_blur` with a length of
  20 where it took 18, and 1.4 s in `lens_blur` with a radius of 8 where it took 19, with a small
  part of the memory ([Cost](docs/reference/image-blurs.md#cost), roadmap 4.8.104). Pictures of 16
  bits take 0.5 s on four cores where they took 2.4, and those of floats 1 s where they took 2.8
  (roadmap 4.8.176).
- **`Image.resize`, `thumbnail` and all that resizes**, with the same samples as before. On one core
  enlarging a grey picture to 24 million pixels with `BICUBIC` takes 0.04 s where it took 0.22,
  one with alpha 0.37 s where it took 0.70, and a colour picture 0.16 s where it took 0.21
  ([Cost](docs/reference/images.md#cost), roadmap 4.8.185).
- **`dodge` and `Image.getcolors`**, with the same results as before. With a whole picture of 24
  million pixels selected `dodge` takes 0.26 s on four cores where it took 1.4, and 0.12 on a grey
  one ([Cost](docs/reference/image-retouch.md#cost), roadmap 4.8.186). `getcolors` counts the greys of
  such a picture in 0.01 s where it took 0.09.
- **Pasting through a mask, `composite`, `blend`, `offset` and `putalpha`**, with the same samples
  as before. On one core, for a colour picture of 24 million pixels, `composite` takes 0.08 s where
  it took 0.24, `blend` 0.05 where it took 0.13, and `offset` 0.02 where it took 0.06
  ([Cost](docs/reference/images.md#cost), roadmap 4.8.189).
- **`clone` of large parts of a picture**, with the same pixels as before. On four cores a copy laid
  on all of a picture of 24 million pixels takes 0.10 s where it took 1.1, 0.09 s on a grey one
  where it took 1.9, and 0.33 s on floats where it took 1.9, without the memory of three such
  pictures on the way ([Cost](docs/reference/image-retouch.md#cost), roadmap 4.8.188).
- **Brush strokes, `heal`, `clone` and `smudge`**, with the same pixels as before. On four cores a
  stroke 500 pixels long on a picture of 24 million pixels takes 0.003 s in `Brush.stroke` where it
  took 0.04, 0.02 s in `paint` where it took 0.07, and 0.04 s in `heal` where it took 0.19. `heal`
  on a disc 1,000 pixels wide takes 0.3 s where it took 1.2, and `erase` from corner to corner 0.06
  s where it took 0.7 ([Cost](docs/reference/image-retouch.md#cost), roadmap 4.8.187).
- **`white_balance` and `stretch_contrast`** of pictures of 8 bits, and of 16 where they are large,
  with the same samples as before. On one core a picture of 24 million pixels takes 0.13 s where
  they took 1.3 and 1.4, with no more memory than one more copy of it
  ([Cost](docs/reference/image-colors.md#cost), roadmap 4.8.108).
- **`selective_blur`**, with the same samples as before. Where a picture's alpha differs from pixel
  to pixel it is up to 19 times as fast: 512 by 512 pixels with a random alpha take 35 ms on one
  core where they took 660. Pictures without an alpha take a tenth to a third less (roadmap
  4.8.109).
- **`noise_reduction`, `variable_blur` and `focus_blur`**, with the same samples as before. On one
  core a picture of 24 million pixels takes 1.9 s in `noise_reduction` where it took 3.5, and one of
  32 by 32 pixels 0.2 ms where it took 1.9. `variable_blur` and `focus_blur` take a tenth to a
  quarter less (roadmap 4.8.111).
- **Opening JPEG files**, with the same samples as before: one of 24 million pixels and 5.3 MB takes
  0.09 s on four cores where it took 0.18, and 0.21 s on one where it took 0.31. Finer ones, of
  10.7 MB, take 0.16 s and 0.35 where they took 0.35 and 0.53, and progressive ones a tenth less.
  A file of one scan is now read on every core, and opening it takes a quarter less memory
  ([Cost](docs/reference/images.md#cost), roadmap 4.8.113, 4.8.190 and 4.8.191).
- **Adding noise to pictures** gives the same samples in a third of the time or less: `rgb_noise`
  takes 1.5 s on one core for 24 million pixels where it took 5.1, `hurl`, `pick`, `slur` and
  `spread` 0.4 to 0.5 s where they took 1.4 to 1.8, and none of them holds the picture as floats
  any more. Small pictures take about half the time (roadmap 4.8.114).
- **`symmetric_nearest_neighbor`** takes 1.8 s on one core for 24 million pixels where it took 4.8,
  and 0.6 on four where it took 2.0, with the same samples and a fraction of the memory for
  pictures of 8 and 16 bits (roadmap 4.8.115).
- **`zoom_blur`** takes about a quarter less time and **`circular_blur`** a sixth less, with the
  same samples: 1.3 and 1.4 s on four cores for 24 million pixels where they took 1.8. Pictures
  below about 100 pixels a side, and low or narrow ones, are shared evenly by the cores, and
  nothing is worked out for the parts of the lines and arcs outside the picture: one of 20 by 600
  takes 3.4 ms on one core where it took 6.5 (roadmap 4.8.117, 4.8.173).
- **`edge`** takes 0.12 s and **`difference_of_gaussians`** 0.46 s on four cores for 24 million
  pixels of 8 bits, where 1.0.0 took 4.7 and 2.0, with the same samples. The change in roadmap
  4.8.98 had brought them to 0.42 and 0.80 (roadmap 4.8.118). With 16 bits `edge` takes 0.26 s
  where it took 4.2, `high_pass` 0.66 where it took 3.8 and `difference_of_gaussians` 0.59 where it
  took 1.9, and the last takes 1.1 s with floats where it took 2.5 (roadmap 4.8.177). `edge`,
  `laplace` and `image_gradient` of floats take 0.5 to 0.7 s where they took 4.5, 2.2 and 2.6
  (roadmap 4.8.178), and `high_pass` 2.4 s where it took 4.0 (roadmap 4.8.180).
- **Filters of float pictures that work on light** take the way there and back in a third of the
  time, with the same samples. On four cores and 24 million pixels `merge_layers` takes 0.7 s where
  it took 1.3, `sobel` 0.75 where it took 0.95, `unsharp_mask` 0.6 where it took 1.0, `box_blur`
  0.46 where it took 0.9 and `exposure` 0.53 where it took 1.2, and about twenty more gain a tenth
  to a third (roadmap 4.8.181).
- **Pillow's `GaussianBlur`** takes 0.46 s on one core for 24 million pixels of 8 bits where it took
  1.06, `BoxBlur` 0.30 where it took 0.55, and `UnsharpMask` 0.61 where it took 1.24, with the same
  samples. Small pictures take about a third of the time (roadmap 4.8.119).
- **`Selection.feather`** takes 0.14 s on one core for 24 million pixels and a radius of 10 where it
  took 0.98, as it works only near the edges of the selection, and **`dilate`** and **`erode`** take
  0.20 s for 8 bits where they took 0.75, with the same results (roadmap 4.8.120).
- **`sobel`** takes 0.41 s on one core for 24 million 8-bit pixels where it took 0.94, 16 bits a
  fifth less time than before, and neither needs the picture as 64-bit floats any more, 1.3 GB
  less. The results are the same (roadmap 4.8.121).
- **Pictures of 16 bits** go through every filter that works on light faster, with the same samples:
  the way back from light to a sample takes about a third of the time. `gaussian_blur` and
  `saturation` take half the time they took or less. Pictures of up to 65,535 samples, such as 140
  by 140 pixels in RGB, no longer wait a millisecond for a table of all samples (roadmap 4.8.122).
- **`laplace`** takes 0.64 s on one core for 24 million 8-bit pixels where it took 4.4, and
  **`image_gradient`** 1.4 s where it took 7.7, with the same results. 16 bits gain as much (roadmap
  4.8.123).
- **`pixelize`** takes 0.09 s on one core for 24 million 8-bit pixels where it took 1.27, 16 bits
  0.14 s for 2.45, and neither needs the picture as 64-bit floats any more. The results are the same
  (roadmap 4.8.124).
- **Filters of small 8-bit pictures** no longer spend most of their time on tables of light: 16
  microseconds less for each call of `box_blur`, `zoom_blur`, `tileable_blur`, `focus_blur` and
  `variable_blur`, where a picture of 4 by 4 pixels took 33 to 62, and about 3 less for most others
  (roadmap 4.8.125).
- **`focus_blur`** takes 2.1 s on one core for 24 million 8-bit pixels where 1.0.0 took 2.8, and
  **`variable_blur`** 2.3 s where it took 3.4. Small pictures and narrow blurs gain too, and the
  results are the same (roadmap 4.8.126).
- **`tileable_blur`** takes 0.73 s on one core for 24 million 8-bit pixels where it took 1.3, and 16
  bits gain as much. **Grey pictures** gain more than a second in each filter that works in light:
  `tileable_blur` takes 0.39 s for 2.6. The results are the same (roadmap 4.8.127).
- **`Image.rotate`** and **`Image.transform`** with `BILINEAR` take 0.45 s on one core for 24
  million 8-bit RGB pixels where they took 0.62, and with an alpha 0.72 s for 1.25, `BICUBIC` 1.4
  for 1.9. With an alpha **`resize`** takes a quarter less time and **`reduce`** half. The results
  are the same (roadmap 4.8.128).
- **`box_blur`** takes 0.4 s on one core for 24 million 8-bit RGB pixels where it took 0.8, with an
  alpha 0.67 for 1.0, 16 bits 0.8 for 2.0 and grey 0.2 for 2.1. A wide blur takes up to a sixth
  longer than a narrow one. The results are the same (roadmap 4.8.129).
- **`deinterlace`** takes 0.15 s on one core for 24 million 8-bit RGB pixels where it took 1.5, with
  an alpha 0.35 s for 1.6, 16 bits 0.34 for 2.6 and grey 0.07 for 1.4. It needs no memory beside the
  picture and its result. The results are the same (roadmap 4.8.130).
- **`normal_map`** takes 0.6 s on one core for 24 million 8-bit pixels where it took 2.8, and 16
  bits 0.8 s for 3.9. Beside the picture and its result it needs 0.2 GB for 1.7. The results are the
  same (roadmap 4.8.132).
- **`stress`** and **`color_to_grey`** take 4.5 s on four cores for 24 million 8-bit RGB pixels
  where they took 13, and grey pictures 2.9 s for 12. Pictures of 8 bits, and of 16 when looked at
  as a whole, need no memory beside the picture and its result. The results are the same (roadmap
  4.8.135).
- **`dither`** takes 0.5 s on four cores for 24 million 8-bit pixels where it took 3.3, and with
  the other `Dots` 0.15 to 0.2 s for 2. On one core it is 6 to 15 times faster. For 8 and 16 bits
  it needs no memory beside the picture and its result. The results are the same (roadmap 4.8.137).
- **`local_threshold`** takes 0.6 s on four cores for 24 million 8-bit or 16-bit pixels where it
  took 1.6 to 2.2, and floats 1.2 s for 2.7. The results are the same (roadmap 4.8.139).
- **`retinex`** takes about 1.2 s on four cores for 24 million pixels where it took 1.6, and with
  one scale 0.6 s for 1.0. The results are the same (roadmap 4.8.142).
- **`tone_map`** takes 0.5 s on four cores for 24 million 8-bit pixels where it took 1.2, 16 bits
  0.7 s for 1.6 and floats 1.4 s for 2.0. The results are the same (roadmap 4.8.143).
- **`wavelet_decompose`** into 3 sizes takes 0.6 s on four cores for 24 million RGB pixels where it
  took 3.2, and grey pictures 0.2 s for 2.5. It needs 2.3 GB for 4.2. The results are the same
  (roadmap 4.8.146).
- **`mean_curvature_blur`** takes 1.4 s on four cores for 24 million RGB pixels where it took 3.4,
  and grey pictures 0.4 s for 3.5. It needs 1.4 GB for 3.5, or 0.5 GB for a grey picture. The
  results are the same (roadmap 4.8.149).
- **`decompose` and `compose`** take 0.45 and 0.4 s on four cores with `Model.LAB` for 24 million
  RGB pixels where they took 1.6 and 1.35, and 0.15 and 0.2 s with `Model.HSV` for 0.75 and 0.9.
  Together with the parts they need 0.5 GB for 1.9. The results are the same (roadmap 4.8.150).
- **`stretch_contrast_hsv` and `color_enhance`** take 0.1 and 0.45 s on four cores for 24 million
  RGB pixels where they took 0.65 and 1.45, and need 0.2 GB for 1.3. The results are the same
  (roadmap 4.8.154).
- **`match_colors`** takes 0.23 s on four cores for 24 million RGB pixels where it took 0.8, and
  grey pictures 0.12 s for 1.5. It needs 0.2 GB for 1.3. The results are the same (roadmap 4.8.155).
- **`color_to_alpha`** takes 0.18 s on four cores for 24 million RGB pixels where it took 0.75, and
  8-bit grey pictures 0.02 s for 0.6. It needs 0.2 GB for 1.6. The results are the same (roadmap
  4.8.158).
- **`convolve`** with 5 by 5 weights takes 0.31 s on four cores for 24 million RGB pixels where it
  took 1.04, and with 3 by 3 weights 0.2 s for 0.56. It needs 0.3 GB for 1.6. The results are the
  same (roadmap 4.8.166).
- **`images.transforms.resample`** of large pictures. 24 million RGB pixels are turned with
  `Kernel.CUBIC` in 0.41 s on four cores where it took 0.66, and shifted or scaled in 0.33 s for
  0.76; on one core in 1.4 s for 2.0 and in 0.8 for 1.8. It needs 0.5 GB for 1.5. Frames gain when
  they are shifted or scaled. The results are the same
  ([Cost](docs/reference/image-transforms.md#cost), roadmap 4.8.172).
- **Saving PNG and TIFF files**, with the same bytes as before: the filters of the rows are chosen in
  less time. On one core a photograph of 24 million pixels is saved as TIFF in 3.4 s where it took
  4.7 ([Cost](docs/reference/images.md#cost), roadmap 4.8.107).
- **Measures of a whole image use every core**, with the same digits: `sigma_clipped_stats` of 4096
  by 4096 pixels takes 0.29 s on four cores where it took 0.52, `detect_threshold` 0.54 where it
  took 1.1, and `gini` 0.38 where it took 0.77. On one core `gini` takes two thirds of the time,
  `ShepardIDWInterpolator` half and `calc_total_error` two fifths; `KDTree.query` of many points is
  shared among the cores too ([benchmark](bench/photutils/README.md#measures-of-a-whole-image),
  roadmap 4.7.86).
- The points of cubes and spectra through a `WCS` use every core: a million take 0.06 s on four
  cores where 1.0.0 took 0.20.
- Sidereal times, offsets, directions and distances in space of many times and positions take a
  quarter to a half of 1.0.0's time on one core, and less than AstroPy's.
- Many positions move between the fixed frames, and into `Galactocentric`, `GCRS` and `CIRS`, in a
  third of 1.0.0's time on one core: 100,000 to the galactic frame in 6.4 ms, where AstroPy
  takes 28. Into `AltAz` they take under two thirds of it.
- `linalg.lstsq` and `linalg.eigh_tridiagonal` take little more than NumPy's and SciPy's time for
  many columns or rows: a fit of 300 curves to 300 points 23 ms on one core where it took 354 (NumPy
  13), and all vectors of 1000 rows 15 ms where they took 890 (SciPy 12)
  ([least squares](docs/reference/linear-algebra.md#linalglstsq-linalgpinv-and-linalgmatrix_rank),
  [three diagonals](docs/reference/banded-matrices.md), roadmap 3.10.24).
- **Layers of 8 bits**: `merge_layers`, and every change of a picture in an `Editor`, with the same
  pixels (roadmap 4.8.95). In a photograph of 24 million pixels, on 4 cores, a filter becomes a step
  in 0.1 seconds instead of 0.7, undo takes 0.1 instead of 0.7, and a new opacity or a layer pulled
  about 0.2 instead of 0.7.
- Levels, curves, exposure, brightness and contrast, posterize and invert as adjustment layers over
  layers of 8 bits: one on 3 million pixels takes 15 ms on 4 cores where it took 104, and several
  that follow each other take no longer (roadmap 4.8.23.9).
- Half clear layers of 8 bits: `merge_layers` of three layers of 330 by 330 takes on one core about
  0.6 of the time that it took in 1.0.0 in Normal and Soft Light, with the same pixels (roadmap
  4.8.23.8).
- `merge_layers` with a group takes the quick way too when its layers have 8 bits: three layers of
  24 million pixels, two of them in a group, take 0.4 seconds instead of 0.7 (roadmap 4.8.116).
- `merge_layers` of tiny layers of floats: two of 4 by 4 take 9 microseconds on one core instead of
  13 (roadmap 4.8.169).
- `merge_layers` of small layers with 16 bits: three of 100 by 100 take 2.6 ms on one core instead
  of 7.6, and three of 300 by 300 11 instead of 17 (roadmap 4.8.156).
- `merge_layers` of colour layers with 16 bits or floats takes a third less time, 0.7 seconds
  instead of 1.0 for two of 24 million pixels in 16 bits, and no longer 16 bytes a pixel beside the
  result (roadmap 4.8.92).
- **A filter's slider on a large photograph**: the example photo editor works on what the window
  shows while the mouse holds the slider. On 24 million pixels a change of the colours shows after
  2 to 30 thousandths of a second instead of 200 to 500 (roadmap 4.8.97).
- Models of `astrobaryon.modeling` at many points, as an image or a long spectrum, use every core: a
  1000 by 1000 `Moffat2D` image takes 3.7 ms on four cores where 1.0.0 took 13. A black body from
  wavelengths takes a quarter less time on one core too.
- **Sorting**: 16 million whole numbers sort in 0.54 s on one core where they took 1.14, and in 0.28
  on four where they took 0.55. A list of 1,000 floats takes 8 microseconds, from 20. An array in
  order already takes an eighth of the time. Every order stays the same
  ([Sorting](docs/reference/array-order.md#sorting), roadmap 1.14.68).
- **Fits of many points use every core**: `TRFLSQFitter` fits a Gaussian to an image of a million
  pixels in 0.37 s on four cores and 0.69 on one, where it took 1.04 on either. A fit to a thousand
  points takes a fifth less time on one core. The last digits of fits of 8,192 points or more change
  once, those of `least_squares` and `curve_fit` too, with errors as small as before
  ([Cost](docs/reference/astrobaryon-fitting.md#cost), roadmap 4.2.14.19).
- `Chebyshev2D` and `Legendre2D` at many points take an eighth of the time on one core: a million
  pixels in 19 ms where they took 149 (roadmap 4.2.14.20).
- **Large programs build faster**: what frees a large value, such as a struct with ten arrays, is
  written once for each function, not at every point where the function can end. The example photo
  editor builds in 17.9 s, from 22.7, as a release build (roadmap 2.62).
- `cdist` and `pdist` with weights take about a third of the time on one core, and half on four,
  for `"euclidean"`, `"sqeuclidean"`, `"cityblock"` and `"chebyshev"`, with the same results
  (roadmap 3.22.13).
- `fft`, `ifft`, `fft2` and `ifft2` of a large matrix take about half the time, with the same
  results: `fft2` of 2,048 by 2,048 complex numbers takes 91 ms on one core, from 157, and 28 on
  four, from 54 (roadmap 3.10.28).
- Floats turn into text in about 0.4 of the time, with the same digits as before: `f"{x}"`
  takes 71 ns, where it took 187, and a list of 900 floats 73 microseconds, from 126. `to_csv`
  writes a million rows of three number columns in 0.30 s on one core, where it took 0.53 (roadmap
  1.13.45).
- A short text made in a [`prange`](docs/reference/parallel-loops.md) loop, such as an f-string of a
  number, no longer waits for the other cores: `f"{x}"` of a number of up to about ten digits takes
  15 ns on 4 cores, where it took 84 to 100 (roadmap 1.13.46).
- `to_csv` works on every core and holds the cells of 65,536 rows at a time, where it held every
  cell of the table. A million rows of three number columns take 0.19 s on 4 cores, where they took
  0.50 and pandas 3.1.2 takes 2.4 ([Cost](docs/reference/csv-files.md#cost), roadmap 3.14.12).
  A small table without a column of floats is written a little slower: 3 to 4% at 1,000 rows, up to 7%
  at 10,000 rows on one core, and 1 to 3 microseconds more for 1 to 100 rows.
- **Growing a source mask is up to hundreds of times faster**:
  `SegmentationImage.make_source_mask(footprint=...)` took longer the larger the footprint, 41 ms for
  the example of Photutils' guide, where Photutils takes 5; it now takes 0.2
  ([Cost](docs/reference/photutils-segmentation.md#cost), roadmap 4.7.100).
- **Undo in less memory**: a step of an `Editor` keeps only the parts of a layer that it changed. On
  24 million pixels a fill of an empty layer takes 4 bytes in place of 96 MB, and a filter on a
  small selection what is selected (roadmap 4.8.89).
- FITS headers with many cards: writing 2,000 cards and reading them back takes 0.12 s where 1.0.0
  took 0.69, and making a `WCS` from a header takes a fifth of the time.
- **Files of GIMP 2.8 and drawings with clear parts**, with the same samples: an `.xcf` file with 11
  layers of a million pixels opens in an `Editor` in 0.3 s where it took 0.6, and a change to a
  clear layer of 2000 × 2000 is shown in two thirds of the time (roadmap 4.8.238).

### What may need a change in your program

- `eigh` and `eigvalsh` of a matrix of more than 96 rows no longer give eigenvalues that are equal
  bit for bit, only to within rounding, which is what the reference promises: compare the two with a
  tolerance. The last digits of `svd`, `svdvals` and `eigh` of large matrices, and of `eigvalsh` past
  800 rows, differ from 1.0.0's, and a vector can come out with the other sign (roadmap 3.10.22).
- Photutils' classes print the text of Photutils 3.2.0, where they printed 3.1.1's:
  `<photutils.aperture.CircularAperture>` for `Aperture: CircularAperture`, for one. Only a program
  that reads or compares printed text notices
  ([how the classes print](docs/reference/photutils-printing.md), roadmap 4.7.103).


- `Editor.save` of `images.editing` gives a picture that is clear in part an alpha in PNG, TIFF,
  BMP, TGA, QOI, PAM, SGI, ICO and GIF files, where 1.0.0 laid it on black. Such a file reads back
  with four channels. `Image.fromarray(editor.flat).save(path)` writes the old one (roadmap 4.8.100).
- `Editor.open` of `images.editing` keeps the colour profile of a file, so that `shown` differs from
  `flat` for a photograph in more vivid colours than sRGB, and `save` writes the profile into PNG,
  JPEG, TIFF and `.xcf` files. A window that drew `flat` draws `shown`, or converts it with
  `to_screen` (roadmap 4.8.90).
- `Editor.save` writes the camera's notes of the file that was opened into JPEG and PNG files, but
  not the place, where 1.0.0 wrote none. `notes=False` leaves them out (roadmap 4.8.91).
- `Editor.open` and `Editor.from_layers` of `images.editing` keep a group, where 1.0.0 made one
  layer of it. Its layers and the group itself are then lines of `layers`, and changing the pixels
  of a group raises `ValueError`. `merge_layers([group], size)` still gives its picture (roadmap
  4.8.116).
- `Editor` keeps 16 bits or floats for a colour, where 1.0.0 made them 8: the images of its layers
  then have the mode `"RGBA;16"` or `"RGBA;F"`, take more memory, and `save` writes a PNG file of 16
  bits. `Editor.from_image(picture.convert("RGB"))` works as before (roadmap 4.8.92).
- `raise_layer` and `lower_layer` of an `Editor` put a layer into a group that it comes to
  (roadmap 4.8.116).
- `Image.open` turns a PNG file upright when a camera's note in it says how it lies, as it does a
  JPEG file. `upright=False` gives it as stored (roadmap 4.8.91).



## 1.0.0: programs that keep building

Baryon reads like Python and runs like Rust, C and Fortran. From this release on, a program that
builds with 1.0.0 keeps building with every 1.x release. The release holds the language; its
libraries, [AstroBaryon](docs/reference/astropy-transition.md) and
[Photutils-Baryon](docs/reference/photutils-coverage.md) with AstroPy's and Photutils' names among
them; a first image library and first windows, as previews; and [Baryon
Basics](docs/guide/basics/README.md), a book for people who have never programmed, with Python
beside every step. Please [open an issue](https://github.com/Baryon-Lang/Baryon/issues) for
anything wrong, unclear or missing, with what `baryon --version` prints.

**Build your release programs again on Linux.** A program built with `--release` on x86-64 by
0.5.0 or an earlier release can give NaN from some call on, with no error, when it uses only some
of three or more floats that a function returns, as `airy(x)[0]` in a loop does
([#3127](https://github.com/Baryon-Lang/Baryon/issues/3127), under Fixed). Debug builds and Macs
do not have the fault.

### What 1.0.0 promises

- A program that builds with 1.0.0 builds with every 1.x release.
- One exception: a fix for a memory-safety bug may refuse a program, when nothing less closes it.
  The notes of that release say so, with the change to make.
- The promise covers the names [the reference](docs/reference/README.md) describes. A name that
  starts with an underscore, or a library field, function or module that no reference page lists,
  may change in any release.
- A union that a library defines may gain members, so end a `match` on one with `case _:`.
- When a later release adds a module with the name of a file in your program, your file wins.
- Previews may change in any release: the image library, loops on a GPU, and windows with their
  controls (`window` and `gui`).

[What 1.0.0 promises](docs/reference/README.md#what-100-promises) has the details.

### Security

- In 0.5.0 and earlier, on a Linux computer shared with other people, another user could replace
  your program with theirs while `baryon run`, `test` or `build` was working, and it would run as
  you. Update to 1.0.0. Until then, set a temporary folder of your own first: `mkdir -p -m 700
  ~/tmp && export TMPDIR=~/tmp` (#3110).
- A project from elsewhere could hang `baryon`, or write control codes to the terminal through its
  error messages (#3120).
- Writing a FITS or NetCDF file again changed its owner and could open a private file to others
  (#3122).
- Storing a variable or a group into an open NetCDF or HDF5 file, `ds.variables["temp"] = v`, read
  memory that was never set. It is a compile error now (#3118).
- **A build in a `TMPDIR` that is open to every user of a computer is safe.** Where the folder
  `TMPDIR` names lets others write and has no sticky bit, another user could rename the folder of a
  build while it ran and put a program of their own in its place. On Linux the build now holds on to
  its own folder; on a Mac it stops and says what to set. `/tmp` was never affected. Found by Claude
  in a search for security faults ([#3167](https://github.com/Baryon-Lang/Baryon/issues/3167)).

### License notices

- 0.5.0 holds code that follows LAPACK, HDF5, h5py, zlib, miniz, Zstandard, bzip2, Expat, Python
  and matplotlib and came without their license notices. 1.0.0 carries them, in
  [`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md).
- A program you build holds some of that code too, and 0.5.0's guide did not say so for all of it.
  If you share a program built with 0.5.0, send 1.0.0's notices file with it. [Sharing a program
  you built](docs/guide/sharing-programs.md) says which modules bring which notices.
- Two pieces of code in the special functions were replaced for licensing reasons. Last digits can
  differ.
  - The core of the Bessel and Kelvin functions and the nodes of the Gauss rules, in 0.3.0 to
    0.5.0, followed the book *Numerical Recipes*. The Bessel code is now ported from
    Boost.Math, under the Boost Software License; the nodes come from `linalg`
    ([#3202](https://github.com/Baryon-Lang/Baryon/pull/3202)).
  - The part of `betainc` for two large shapes, in 0.4.0 to 0.5.0, followed Algorithm 708 of
    ACM's collection, and 27 coefficients of `gammainc` for large shapes were those of
    Algorithm 654. Both now use Temme's method, with coefficients worked out for Baryon
    ([#3203](https://github.com/Baryon-Lang/Baryon/pull/3203)).

### Platforms and install

Linux on x86_64 with glibc 2.34 or newer, such as Ubuntu 22.04, Debian 12 or Red Hat Enterprise
Linux 9, and `clang` 15 or newer; and macOS 13.5 or newer on Apple silicon. Download
`baryon-1.0.0-x86_64-unknown-linux-gnu.tar.gz` or `baryon-1.0.0-aarch64-apple-darwin.tar.gz` as
[Install Baryon](docs/guide/install.md) shows, or build from source with `cargo`. The VS Code
extension, `baryon-1.0.0.vsix`, is attached to the release beside them. The Earth orientation
table the release carries is made from the IERS data of 2026-12-22 ([Earth orientation
data](docs/reference/earth-orientation.md)).

### How much of AstroPy and Photutils is there

- **AstroPy**: of the 919 public names of the fifteen subpackages AstroBaryon has started, 389 are
  built, 172 are planned and 358 are left out with a reason, most of them base classes and parts
  that a compiled language has no use for. So 69% of the names meant to be built are there; 0.5.0
  had 36%, counted without `astropy.modeling` and `astropy.table`, and it is 68% without them.
  A table is a `DataFrame` with pandas's names. [The list](docs/reference/astropy-coverage.md)
  goes through every name.
- **Photutils**: 130 of the 197 names of 3.1.1 are built, and the other 67 are left out, each with
  the reason or what to use instead. Most of what 3.2.0 added is there too ([the
  list](docs/reference/photutils-coverage.md)).

### Speed

Against 0.5.0, with 654 programs, functions and loops timed on one core and 529 on four of a
shared 2.3 GHz Xeon, release builds. The middle case of each group took this share of 0.5.0's
time:

| Group | Cases | One core | Four cores |
| --- | ---: | ---: | ---: |
| Astronomy: sky positions, times, FITS, cosmology | 37 | 50% | 48% |
| Photutils' measurements | 8 | 81% | 77% |
| `groupby` | 15 | 44% | 24% |
| `groupby`, `unique` and `median` by unevenly spread keys | 99 | 43% | 28% |
| Library functions | 13 | 52% | 41% |
| Everyday code: text, lists, dicts, sorting | 40 | 81% | 77% |
| Special functions | 134 | 78% | not timed |
| Large arrays and images | 53 | 82% | 70% |
| Loops over numbers | 34 | 91% | 86% |
| Whole programs of physics and data | 11 | 99% | 100% |
| Sums of 8-, 16- and 32-bit integers | 36 | 182% | 159% |

Slower than in 0.5.0:

- Sums of small integers, up to 11 times for 8-bit ones: 0.5.0 added in the elements' own type and
  could wrap round to a wrong number.
- `groupby` and `unique` by floats with many different values, on one core: up to 1.6 times, and
  up to 1.9 times by a float and a whole number together. On four cores they are level or faster.
  A repair is planned for 1.0.1.
- Building without `--release` a program that uses much of Photutils: 7% longer on four cores, 1.6
  times on one. With `--release` it takes about half as long as before.
- Smaller ones: `UnivariateSpline` with `s`, 6%; `exp` in a loop, up to 6%; `elliprc`, `elliprd`,
  `elliprf` and `elliprg`, 4 to 5%.

Against Python's libraries, on the same machine, slower and faster alike. Python's times leave out
its imports, 0.7 s for the AstroPy programs:

| Task | Python | Baryon, one core | Baryon, four cores |
| --- | ---: | ---: | ---: |
| A star catalog, from FITS file to FITS file | 3.64 s | 1.15 s | 0.66 s |
| Matching two catalogs, with distances | 25.0 s | 10.5 s | 4.50 s |
| A time series of a million rows, UTC to barycentric time | 1.28 s | 0.79 s | 0.40 s |
| Photutils: the background of an image | 3.48 s | 1.97 s | 0.68 s |
| Photutils: finding stars | 2.87 s | 0.98 s | 0.49 s |
| Photutils: a catalog with every property | 0.78 s | 0.99 s | 0.42 s |
| Photutils: the first properties of a catalog | 0.44 s | 0.81 s | 0.36 s |
| Photutils: fitting a star's shape to stars | 2.94 s | 0.14 s | 0.11 s |

| Task, on four cores | Python | Baryon |
| --- | ---: | ---: |
| pandas: `groupby` | 0.20 s | 0.03 s |
| pandas: `sort_values` | 1.65 s | 0.44 s |
| pandas: `merge` | 0.28 s | 0.11 s |
| pandas: reading a CSV file | 0.37 s | 0.56 s, slower |
| pandas: writing a CSV file | 33.0 s | 8.1 s |
| AstroPy: a million positions from ICRS to Galactic | 0.21 s | 0.24 s, slower |
| SciPy: an orbit with `RK45` | 8.68 s | 0.03 s |

All 20 special functions timed against SciPy are as fast or faster.

### What may need a change in your program

Each of these built in 0.5.0. Of its 780 documentation examples and 1,421 test programs, 47 no
longer build, each for a reason below. About 420 print something else, nearly all of them the text
of an error, a note after a panic, or last digits.

#### Builds as before and gives another number

Nothing warns about these, so read them first.

- **`orientation` and `sky_orientation` carry the unit `deg`** in `SourceCatalog`, `ApertureStats`
  and what `data_properties` gives, as in Photutils. They were plain numbers of degrees, which an
  aperture's `theta` took for radians, so `theta=catalog.orientation[0]` measured another ellipse
  without an error. Now it is right as written. **`cos(catalog.orientation[0] * pi / 180)` still
  builds and gives another number**, since `cos` turns degrees into radians itself. Where a
  plain number is needed the compiler says so: add `.value`. The columns of `to_table()` stay plain
  degrees ([page](docs/reference/photutils-catalog.md#an-aperture-of-a-sources-shape), roadmap
  4.7.69).

  ```python
  angle = catalog.orientation[0] * pi / 180.0         # 0.5.0
  angle = catalog.orientation[0].to(u.rad).value      # now
  angle = catalog.orientation[0]                      # for an aperture, `sin` and `cos`
  ```
- **NaN counts as a missing number, as in pandas.** `isna`, `notna`, `dropna` and `fillna` take a
  `NaN` as they take a `None`, in a column of floats, a column that may hold `None`, a column with a
  unit and, for `dropna` and `fillna`, a whole `DataFrame`. `count`, `sum`, `mean`, `min`, `max`,
  `var` and `std` of a column that may hold `None` skip it. A program changes its result where such
  a column holds a `NaN`: `df.dropna()` now drops that row. Arithmetic, comparisons, reading one
  element and the totals of a plain array do not change. To drop only the `None`s, write
  `df[Array([bid is not None for bid in df.bid])]` ([`None` and
  `NaN`](docs/reference/missing-values.md#none-and-nan), roadmap 3.13.43).
- **The angles of a transformed position are in degrees**, as in AstroPy. `.value` gave a number of
  radians without saying so, so a program that turned it into degrees now gets a wrong number and
  no error. `print` and `to_string()` without a unit write degrees too. `.degree`, `.radian` and
  `.to(...)` give what they gave (roadmap 4.2.18.40).

  ```python
  l = degrees(star.galactic.l.value)  # 0.5.0: `.value` was in radians
  l = star.galactic.l.value           # now: it is in degrees
  l = star.galactic.l.degree          # the same number in both
  ```
- **The sum of 8-, 16- and 32-bit integers is a 64-bit integer**, an `int`, or a `u64` for unsigned
  ones, as in NumPy: `sum`, `prod`, `cumsum` and `cumprod`, whole or along an axis, and the built-in
  `sum`. The sum of a 16-bit image wrapped round in a `--release` build with no error, so a number
  that 0.5.0 gave may have been wrong. A program that keeps the sum in the elements' type converts
  it, and a generic function that returned `values.sum()` as its own number type adds in a loop when
  it is called with such integers
  ([Sums of integers](docs/reference/array-methods.md#sums-of-integers), roadmap 1.14.53).

  ```python
  total: u16 = counts.sum()    # 0.5.0
  total = u16(counts.sum())    # now: panics when the sum does not fit 16 bits
  ```
- **`WCS` gives wavelengths, frequencies and velocities in metres, hertz and metres per second**
  whatever the header's `CUNITi`, as AstroPy does. Before, an axis in `Angstrom` came in angstroms,
  so a program that maps one now gets other numbers and no error, and `w.wcs.crval`, `cdelt` and
  `cunit` are in the new unit too (roadmap 4.2.18.49).

  ```python
  wavelength, row = w.pixel_to_world_values(x, y)
  angstroms = wavelength         # 0.5.0, for a header with CUNIT1 = 'Angstrom'
  angstroms = wavelength * 1e10  # now: it is in metres
  ```
- **`theta` of `EllipticalAperture`, `EllipticalAnnulus`, `RectangularAperture` and
  `RectangularAnnulus` is an angle in `rad`**, as in Photutils. It was a plain number of radians,
  which `GaussianPSF(theta=aperture.theta)` took for degrees without an error. The compiler asks for
  `.value` where a program needs the number
  ([page](docs/reference/photutils-aperture.md#ellipticalaperture-and-ellipticalannulus), roadmap
  4.7.71).

  ```python
  turned = aperture.theta * 180.0 / pi       # 0.5.0
  turned = aperture.theta.to(u.deg).value    # now
  ```
- **The mean of an `f32` column in a `groupby`** is an `f64`, as in pandas, where it was an `f32`
  and dropped digits. A declared frame type that names such a column as `f32` needs `f64` (roadmap
  1.9.2217).
- **The sum of a table's unsigned column is a `u64`**, by group or over the whole table, as in
  pandas; it was an `int` ([reductions](docs/reference/dataframe-operations.md#grouping), roadmap
  3.13.52). Convert where the program needs an `int`:

  ```python
  counts: Array[int, 1] = table.groupby("star").sum().counts.copy()              # 0.5.0
  counts: Array[int, 1] = table.groupby("star").sum().counts.astype(int)         # now
  ```
- `HCRS().obstime` and the `obstime` of the FK4 and ecliptic frames are a `Time` when none is given,
  where they were `None`; `AltAz(...).location` is an `EarthLocation`; and `c.pm_lat` and
  `c.pm_lon_coslat` are quantities, in the ecliptic and offset frames only (roadmap 4.2.18.39).
- `c.equinox` of a `SkyCoord` is `None` when its frame has no equinox and it was given none, as in
  AstroPy; it was J2000. Test it with `is not None` before using it (roadmap 4.2.18.44).
- **The errors of blended stars grow.** `PSFPhotometry` counts a pixel in the boxes of several stars
  of a group once, as Photutils 3.2.0 does, not once for each star. Where boxes overlap the errors
  were too small, by an eighth in the reference page's example, and places and fluxes move by less
  than their errors. Stars fitted alone keep every digit
  ([page](docs/reference/photutils-coverage.md#faults-fixed-in-photutils-320), roadmap 4.7.64).
- **The errors of isophotes grow, and the isophotes move a little.** `photutils.isophote` gives the
  numbers of Photutils 3.2.0 instead of 3.1.1's, which were wrong. Neighbouring samples along an
  ellipse read some of the same pixels, and 0.5.0 counted them as independent, so the errors of the
  default `integration_mode="bilinear"` were about 20% too small, and more for ellipses a few pixels
  across. With `"nearest_neighbor"` the centres were half a pixel off. Fits also reach farther out,
  so a list may have more isophotes. What else to look for in a program:

  - `stop_code` is no longer -1; an ellipse that diverged has 5.
  - A mistake in the arguments of `fit_image` raises `ValueError`, never `IndexError`.
  - `fix_center`, `fix_orientation`, `fix_ellipticity` and `linear_growth` hold for one `fit_image`,
    not for the next too.
  - `EllipseSample(x_center=0.0)` means 0, not the image's centre.
  - `find_center` has a default `threshold` of 1.0, not 0.1.

  All changes are [on the page](docs/reference/photutils-isophote.md#what-changed-from-photutils-311)
  (roadmap 4.7.65).
- **What an isophote could not measure is NaN, not None**, as in Photutils 3.2.0: the central
  pixel's `rms`, areas and fluxes, and the errors and deviations of a fit that failed. Write
  `isnan(iso.rms)` for `iso.rms is None`, which is now always false. In an `IsophoteList`, `n_data`,
  `n_discarded`, `n_iter` and `stop_code` are whole numbers and `valid` is booleans, so
  `isolist.sma[isolist.valid]` works; they were floats, and `.astype(f64)` gives those
  ([Isophotes](docs/reference/photutils-isophote.md#isophote-and-isophotelist), roadmap 1.14.62).
- **A caught error prints its message**, as in Python: `print(error)`, `str(error)` and `f"{error}"`
  of a `ValueError("no such mass")` write `no such mass`, where they wrote `ValueError(message='no
  such mass')`. `KeyError` and `OSError` are written as Python writes them, and `f"{error!r}"` as
  `ValueError('no such mass')`. A class of the program with a `message` prints it alone, without its
  other fields, unless it defines `__str__`. An error that ends the program is reported as `error:
  ValueError: no such mass` ([reference](docs/reference/errors.md#what-an-error-prints), roadmap
  4.2.18.27).
- **A seed gives Photutils' and AstroPy's own random numbers.** `make_noise_image`,
  `apply_poisson_noise`, the noise of `make_4gaussians_image` and `make_100gaussians_image`,
  `make_model_params`, `make_random_models_table`, `make_psf_model_image`, `ImageDepth`,
  `make_random_cmap`, `segm.cmap` and `LombScargle`'s bootstrap draw from NumPy's `default_rng`, so
  a noisy image and what is measured on it equal Python's to the digit. A program that uses them
  prints other numbers than with 0.5.0, of the same distribution ([Photutils' data
  sets](docs/reference/photutils-datasets.md), roadmap 4.7.57).
- `WCS(header)` has every axis the header's cards describe, as in AstroPy, where it had `NAXIS` of
  them: an image with a leftover `CTYPE3` has three. `WCS(header, naxis=2)` or
  `WCS(header).celestial` is the image's (roadmap 4.2.18.51).
- `break` or `continue` outside every loop is an error, as in Python. 0.5.0 passed over it and ran
  the rest of the function: take the line out.
- **A class that defines `__str__` or `__repr__` prints as they say**, where `print` wrote its
  fields whatever the class defined. One that takes more than `self`, may raise or returns anything
  but a `str` is a compile error (roadmap 4.2.18.22).
- Some fixes change a number too, all under Fixed: a sum of two units inside an expression that
  calls a function, which could be 1,000 times too large (#2800); a `WCS` header in arcseconds,
  arcminutes or radians (#2788); the header of a tile-compressed image (#2830); an image of the
  Digitized Sky Survey (#2862); a missing unsigned number in a FITS table (#2834).
- The last digits of Fourier transforms, special functions, fits of 1,000 points or more and
  `linalg`'s work on large matrices differ from 0.5.0's, within the stated accuracy.
- **Left-out boxes of `Background2D` use every known box that ties.** Where known boxes are exactly
  as near as the tenth, all of them count, as in Photutils 3.2.0; one of them did, so a left-out box
  and the map around it can move by a few percent. `ShepardIDWInterpolator` does the same, and its
  result no longer changes with the order of the points. `centroid_quad` of a source whose brightest
  pixel is at the edge of its box is the ordinary centroid with its errors, not that pixel with
  errors of NaN ([page](docs/reference/photutils-coverage.md#faults-fixed-in-photutils-320), roadmap
  4.7.74).
- A plot label with two dollar signs, such as `"$5 to $6"`, is now read as a formula, as in
  matplotlib. Write `r"\$5 to \$6"` for the signs themselves. The powers of ten beside a logarithmic
  axis move by up to 0.8 points, to where matplotlib draws them.
- Contour lines start where matplotlib's do, which moves the dashes of negative levels. The lines
  themselves stay where they were.

#### Needs another line

The compiler, or an error when the program runs, says what to write.

- **A file of your program cannot have the name of a new library module.** Rename a file called
  `bisect.byn`, `calendar.byn`, `ccdproc.byn`, `cmath.byn`, `collections.byn`, `colorsys.byn`,
  `csv.byn`, `datetime.byn`, `enum.byn`, `fnmatch.byn`, `functools.byn`, `glob.byn`, `gui.byn`,
  `heapq.byn`, `html.byn`, `images.byn`, `io.byn`, `itertools.byn`, `json.byn`, `re.byn`,
  `regions.byn`, `shlex.byn`, `shutil.byn`, `signal.byn`, `statistics.byn`, `string.byn`,
  `tempfile.byn`, `textwrap.byn` or `window.byn`, and the imports of it; the error names the file. A
  file called `constants.byn` stays as it is: it wins over the library's module ([Source
  files](docs/reference/syntax.md#source-files)).
- **`.std()` and `.var()` of a table's column need `ddof=0` or `ddof=1`.** pandas divides by one
  less than the count, NumPy and AstroPy by the count, and Baryon gave NumPy's number with nothing
  to show it. The error writes both calls for you. Arrays that are not a column keep NumPy's default
  ([Columns](docs/reference/dataframes.md#columns), roadmap 3.13.42).

  ```python
  spread = df.price.std()        # 0.5.0: divided by n; now an error
  spread = df.price.std(ddof=0)  # the same number as before
  spread = df.price.std(ddof=1)  # the number pandas prints
  ```
- `IERS_A.ut1_utc` and `pm_xy` give quantities, in seconds and arcseconds, as in AstroPy, where they
  gave plain numbers: `table.ut1_utc(jd1, jd2).value` is the number (roadmap 4.2.18.44).
- **An item of a tuple cannot be changed**, as in Python: `t[0] = 8` and `t[0] += 1` built in 0.5.0
  and are compile errors. Write a new tuple, `t = (8, t[1])`, which runs as fast, or use a `Struct`,
  whose fields can change ([Tuples](docs/reference/collection-types.md#tuples), roadmap 1.7.121.10).
- `WCS(header)` raises `ValueError` for a header with a lookup-table distortion, `CPDIS1`, as in
  AstroPy, where it left the distortion out: images of the Hubble Space Telescope's ACS and WFC3
  cameras have one. `WCS(header, hdul)` reads the tables (roadmap 4.2.18.51 and 4.2.18.57).
- `pixel_to_skycoord(xs, ys, w)` gives one `SkyCoord` that holds every pixel's position, as
  AstroPy's does, where it gave a list of them. Loops, `positions[0]` and `len(positions)` work as
  before; where the type is written, `positions: list[SkyCoord]`, call `.each()` for the list
  (roadmap 4.2.18.60).
- **`t.datetime` and `t.to_datetime()` of a `Time` give a real
  [`datetime`](docs/reference/astrobaryon-time.md#to-and-from-datetime)**, as in AstroPy, and a list
  of them for many times. They gave its text. `print` and f-strings write the same as before; where
  the text itself is needed, write `str(t.datetime)`. `t.to_datetime("silent")` becomes
  `t.to_datetime(leap_second_strict="silent")`, since AstroPy's first argument is a time zone
  (roadmap 4.2.18.61).
- **Isophotes have the names of Photutils 3.2.0**, which renamed most of them and will drop the old
  ones in 4.0. An old name is an error that shows the new one. The numbers are the same, except that
  a position angle, `pa`, is now `orientation`, an angle with a unit instead of a number of radians
  ([old and new names](docs/reference/photutils-isophote.md#names-since-050), roadmap 1.14.56).

  ```python
  start = EllipseGeometry(x0=60.0, y0=60.0, sma=10.0, eps=0.2, pa=0.5)       # 0.5.0
  start = EllipseGeometry(x_center=60.0, y_center=60.0, sma=10.0, ellipticity=0.2,
                          orientation=0.5 * u.rad)                           # now
  rings = Ellipse(image, start).fit_image(sma0=10.0, maxsma=40.0)            # 0.5.0
  rings = Ellipse(image, start).fit_image(sma_start=10.0, max_sma=40.0)      # now
  print(rings.intens, rings.eps, rings.pa)                                   # 0.5.0
  print(rings.intensity, rings.ellipticity, rings.orientation.to(u.rad))     # now
  ```
- **`rng=` instead of `seed=`** in `make_random_cmap`, `ImageDepth`, `SourceGrouper`'s `plot` and a
  `SegmentationImage`'s `make_cmap` and `reset_cmap`, and **`border=` instead of `border_width=`**
  in `find_peaks` and `remove_border_labels`: Photutils 3.2.0's names. The old ones are errors that
  show the new (roadmap 1.14.56).
- **Arguments with names of Baryon's own have the original's**: `params_table` of `make_model_image`
  and `params_table_to_models` was `params`, `IsophoteList`'s `iso_list` was `isophotes`, and
  `EPSFStars`' `stars_list` was `stars`; in `xml.etree.ElementTree`, `ElementTree(element)` was
  `root`, `parse` and `iterparse` take `source`, `tree.write` takes `file_or_filename`, each of
  which was `path`, and `fromstring` of bytes takes `text`, which was `data`. Only calls that write
  the name change; the field `tree.root` stays (roadmap 1.14.58).
- **32 library functions take their last arguments by name only**, because SciPy, Python, matplotlib
  or Photutils has another argument in that place, and the same call meant something else there. The
  error shows the call to write (roadmap 1.14.54 and 1.14.55). 50 functions that 0.5.0 did not have
  keep the same rule.

  ```python
  smooth = ndimage.uniform_filter(a, 3, "nearest")       # 0.5.0; SciPy's third argument is `output`
  smooth = ndimage.uniform_filter(a, 3, mode="nearest")  # now
  ```

  | Functions | By name from |
  | --- | --- |
  | `ndimage`: `correlate`, `convolve`, `uniform_filter`, `gaussian_filter`, `minimum_filter`, `maximum_filter` and the `1d` form of each, `generic_filter`, `grey_dilation`, `spline_filter`, `spline_filter1d` | `mode`, and `footprint` or `structure` |
  | `ndimage`: `map_coordinates`, `zoom`, `affine_transform` | `order` |
  | `ndimage.binary_dilation` | `border_value`; without a `structure`, `iterations` |
  | `integrate`: `cumulative_trapezoid`, `quad`, `solve_ivp` | `initial`, `epsabs`, `args` |
  | `interpolate.RBFInterpolator`, `optimize.newton`, `lzma.compress` | `smoothing`, `args`, `preset` |
  | `ticker.LogLocator`, `ElementTree.write` | `subs`, `xml_declaration` |
  | `plot` of `SourceGroups` | the first |
  | `ModeEstimatorBackground`, `BiweightLocationBackground`, `BiweightScaleBackgroundRMS` with a `sigma_clip` | `sigma_clip` |
- **`aperture_photometry` returns a data frame**, as Photutils returns a table: `print(table)`,
  `table["aperture_sum"]` and `table.assign(flux=...)` work. A program written for 0.5.0 changes
  these lines, and the compiler names each but the first
  ([reference](docs/reference/photutils-aperture.md#aperture_photometry), roadmap 4.7.53):

  | 0.5.0 | Now |
  | --- | --- |
  | `if table.aperture_sum_err is not None:` | leave it out, or test the values with `isnan`: the column is NaN without `error=` |
  | `sums = table.aperture_sum` | `sums = table.aperture_sum.copy()` |
  | `aperture_photometry(image, aperture, None, None, "exact", 5, wcs)` | `aperture_photometry(image, aperture, wcs=wcs)` |
  | `table.sky_center` of a call without a `wcs`, which was `None` | the column is there only with `wcs=` |
  | `PhotometryTable` | `DataFrame[ApertureRow]`, or `DataFrame[SkyApertureRow]` with `wcs=` |
- **Positions on the sky come back from Photutils as one `SkyCoord` of many**, as in Photutils, so
  `catalog.sky_centroid.ra.degree` is an array and the positions go as they are into a sky aperture
  or `match_to_catalog_sky`. They were a `list[SkyCoord]`: in the ten sky positions of
  `SourceCatalog` and `ApertureStats`, `AperturePhotometry.sky_center`, and `positions` and each
  polygon of `vertices` of the sky apertures. `places[k]`, `len(places)` and `for place in places`
  stay as they were. A list of positions in different frames is now a `ValueError`
  ([reference](docs/reference/photutils-catalog.md#sky-properties), roadmap 4.7.56):

  | 0.5.0 | Now |
  | --- | --- |
  | `Array([place.ra.degree for place in places])` | `places.ra.degree`; the old line works too |
  | `def show(places: list[SkyCoord])` | `def show(places: SkyCoord[Array[f64, 1]])`, or pass `places.each()` |
- `w.pixel_to_world(xs, ys)` of a `WCS` with arrays gives one `SkyCoord` of many positions, as
  AstroPy does, where it gave a list of `SkyCoord`s: `.each()` gives the list (roadmap 4.2.18.19).
- **A cutout off its image raises `NoOverlapError`, and one partly off it in `"strict"` mode
  `PartialOverlapError`,** AstroPy's names, where `Cutout2D`, `overlap_slices`, `extract_array`,
  `add_array` and Photutils' `CutoutImage` raised `ValueError`. A function that uses one of them
  catches both or lists them in `Raises`; the compiler names each place
  ([Cutout2D](docs/reference/astrobaryon-nddata.md#cutout2d), roadmap 4.2.19.6).
- **`t.ut1` raises `IERSRangeError`** for a date past the Earth orientation table, where it stopped
  the program. A function that reads it catches the error or declares it, with `OSError` and
  `ValueError` for a table that cannot be read. `iers_degraded_accuracy = ignore` in the settings
  file accepts the table's last value instead ([UT1](docs/reference/astrobaryon-time.md#ut1),
  roadmap 4.2.2.5).
- **`SkyPolygonAperture.vertices` is a property,** as in Photutils: write `sky.vertices`, not
  `sky.vertices()` ([Sky apertures](docs/reference/photutils-sky-apertures.md), roadmap 4.2.2.4).
- **`_` holds nothing, and reading it is an error.** A program that reads it, as `print(_)` in `for
  _ in range(3):` or `_ += 1` do, no longer builds: write a name such as `value` in place of `_`. In
  return each `_` may be given a value of any type, so `for _ in range(3):` and `slope, _ = line` go
  together in one function. A value given to `_` is now dropped at once, not at the end of the
  function ([The name `_`](docs/reference/syntax.md#the-name-_), [decision
  0113](docs/decisions/0113-underscore-holds-nothing.md), roadmap 1.7.103).
- **A call follows `/` and `*` in a function's parameters**, as in Python. Naming a parameter that
  stands before `/`, "`a` of `f` is passed by position only", or passing one that stands after `*`
  without its name, "`b` of `f` is passed by name only", is now a compile error; both calls ran
  before. So is a method that is stricter than its trait's, and a function used as a value that
  needs an argument by name
  ([reference](docs/reference/function-types.md#parameters-passed-only-by-position-or-only-by-name),
  [decision 0117](docs/decisions/0117-parameters-passed-in-one-way.md), issue #2707, roadmap
  1.9.2168).
- Arguments that AstroPy and matplotlib keep in other places are given by name alone, so a value by
  place cannot set the wrong one: `convolve_fft`'s from `fft_pad` on, the style of `WCSAxes.grid`
  and of one sky axis's, `ax.coords[0].grid`, and `errorbar`'s from `color` on, which matplotlib
  also takes by name alone. A program that gave them by place is told to name them (roadmap
  4.2.19.28).
- **`t.datetime` raises `ValueError`** for a time in a leap second or a year outside 1 to 9999, with
  AstroPy's message, where it stopped the program. A function that reads it catches the error or
  declares it ([Time](docs/reference/astrobaryon-time.md), roadmap 4.2.2.4).
- **The third argument of `ax.plot` is matplotlib's short form**, `"r--"`, where it was `color`. A
  color name there still colors the line; a line width given fourth without its name needs
  `linewidth=` ([Short forms](docs/reference/plotting.md#short-forms), roadmap 3.15.11).
- A change to part of what a property gives, as `a.values[0] = 5.0`, `a.values.append(2.0)` or a
  call that takes `a.values` as `InOut`, is an error that says to name the value first. A property
  gives a new value on every read, so the change was lost without a word
  ([#2501](https://github.com/Baryon-Lang/Baryon/issues/2501), found by Claude, roadmap 4.2.19.1).
- **`SourceCatalog`'s errors on the sky are named for longitude and latitude**, as in Photutils
  3.2.0, because a frame may be galactic: `sky_centroid_lon_err` and `sky_centroid_lat_err` were
  `sky_centroid_ra_err` and `sky_centroid_dec_err`, and the same for `sky_centroid_win_` and
  `sky_centroid_quad_`. An old name is an error that shows the new one (roadmap 1.14.62).
- **Changing the numbers of a quantity through `q.value` is an error.** `q.value` is a copy, so
  `q.value[0] = 9.0`, `q.value.fill(0.0)` and lending `q.value` to a function that changes it did
  nothing, where AstroPy changes `q`. Change `q` itself, `q[0] = 9.0 * u.m`, or name the copy first,
  `numbers = q.value` ([Changing an element](docs/reference/units.md#changing-an-element), roadmap
  3.35.10).
- **Fields that AstroPy keeps private are private here too**: `slope` and `soften` of
  `LuptonAsinhStretch` and `AsinhMapping`, `width` of `LinearMapping`, and the `grid_` fields of a
  sky plot's `CoordinateHelper`, which `grid(...)` sets. The reference now shows [a model of your
  own that is linear](docs/reference/astrobaryon-fitting.md#a-model-linear-in-its-parameters)
  (roadmap 4.2.19.18).
- Fields no page described are private now: `poly` of the cubic interpolators, `y_old`,
  `coefficients`, `terms` and `interpolant` of `OdeSolution`, and `legend_loc`, `aspect_equal` and
  `colorbars` of byplot's `Axes` (roadmap 4.2.19.20).
- **Fields of the sky and time classes that no page named are private**: the two-part equinoxes and
  `has_equinox` of the frames and of `SkyCoord`, its `frame_code`, `radial_velocity_km_s`,
  `position`, `rows`, `attributes` and `moved`, the `frame` and `rows` of the frames of a time, and
  the `scale_code` and `format_code` of `Time` and `TimeDelta` now start with `_`. Read `c.equinox`,
  `c.frame_name`, `c.radial_velocity`, `t.scale` and `t.format` (roadmap 4.2.18.36, 4.2.18.39).
- **A frame's `obstime` and `location` and a position's `pm_lat` are AstroPy's**: `HCRS().obstime`
  is J2000, where it was `None`; `AltAz(...).location` is an `EarthLocation`; and `c.pm_lat` and
  `c.pm_lon_coslat`, in an ecliptic or offset frame, are quantities, where they were plain numbers
  in every frame (roadmap 4.2.18.39).
- **A `defaultdict` whose values cannot be copied is an error in the check**, such as one of a class
  with `__del__`, also where the program only stores into it (#2936). Give the class a method
  `copy`, or use a plain `dict`.
- **`fft.fft`, `fft.ifft`, `integrate.trapezoid`, `interpolate.splev`, `interpolate.interpn` and
  `byplot.subplots` cannot be named without a call.** Each has a second form now, so `area =
  trapezoid` and `use(trapezoid, x)` are refused, as for every function with several forms. Write a
  `lambda`: `use(lambda y: trapezoid(y), x)`. The next release accepts `use(trapezoid, x)` again.

### Fixed

Each entry ends with the issues it closes and who found them.

#### Memory safety, and release builds that gave NaN

- A generic function of your own that takes a `Callable` returning its type parameter, one with a
  parameter such as `build: Callable[[int], T]`, could corrupt memory or crash when it was given a
  function that can raise. The compiler now refuses such a call and says what to write; no other
  program is affected (#3005; found by Claude).
- A release build on x86-64 no longer gives NaN from some call on when a program uses only some of
  the three or more floats that a function returns, as `airy(x)[0]` in a loop could. Earlier
  releases have this fault too: build such a program again. A debug build and arm64 do not have it
  ([#3127](https://github.com/Baryon-Lang/Baryon/issues/3127), found by Claude, roadmap 1.9.2228).
- A function with more than 4 KB of local arrays, called deep in a parallel loop, could write past
  the end of its thread's stack into another thread's. Every function now touches its part of the
  stack in order, so the program stops at the end (memory safety, issue #2677, roadmap 1.9.2177).
  Found by Claude.
- A format specification a float does not take, written on a quantity, is a compile error, as on a
  float. `f"{q:latex}"` built and then read memory nothing had written, and `f"{q:.2x}"` printed the
  number as if the specification were not there. A specification on a unit, a text array, an array
  with missing values or a data frame is a compile error too, as is a unit given to a generic
  function that prints its argument, which wrote `1.0`
  ([#2671](https://github.com/Baryon-Lang/Baryon/issues/2671), found by Claude, roadmap 1.9.2176).
- Assigning to what is looked up in a file is a compile error that shows how to write it.
  `ds.variables["temp"] = v`, `ds.dimensions["time"] = d` and `f["run1/temp"] = d` of a NetCDF or
  HDF5 file **read memory that was never set**; the same by unpacking, `ds.variables["temp"][:] +=
  1.0`, `f["temp"][...] += 1.0`, `header.comments["EXPTIME"] += " (s)"` and
  `Array.load("run.npz")["temp"], n = x, 1` did nothing at all. The forms that write a file have not
  changed ([#3118](https://github.com/Baryon-Lang/Baryon/issues/3118), found by Claude, roadmap
  1.9.2226).

#### Wrong results

- An `"error"` filter that the body of a `prange` loop sets stops the program also when a `prange`
  loop of one step calls the function with that loop; an equal warning shown before hid it
  ([#2350](https://github.com/Baryon-Lang/Baryon/issues/2350), found by Claude, roadmap 1.9.2155).
- `linalg.eig` keeps the digits of an eigenvector for far more matrices that mix entries near 1 with
  ones near 1e-160 or subnormal ones, where it could be wrong in every digit, or NaN; what is left
  fails about as often as in NumPy. `eig` and `eigvals` now set aside rows and columns of zeros as
  LAPACK does, so the eigenvalues of a triangular or sparse matrix can come in another order than
  before, more often NumPy's ([#2171](https://github.com/Baryon-Lang/Baryon/issues/2171), found by
  Neon, roadmap 1.9.1427).
- `special.sph_harm_y` gives the right sign for an odd order when the polar angle is below 0 or past
  π ([#2377](https://github.com/Baryon-Lang/Baryon/issues/2377), found by Neon, roadmap 1.9.1439).
- `special.struve` below its order from about 700 and `special.modstruve` from about 1,600 gave 0 or
  NaN where the value fits an `f64`. Both are now right to orders in the thousands, and `struve` no
  longer takes seconds at a huge order ([#2315](https://github.com/Baryon-Lang/Baryon/issues/2315),
  found by Claude, roadmap 1.9.2150).
- `Image.rectangle` and `Image.ellipse` with a `fill` and a wrong `outline` raise before they draw,
  so the picture stays as it was ([Drawing](docs/reference/images.md), issue #2542, roadmap
  1.9.1444). Found by Neon.
- `re` refuses the flags that Python refuses, `re.A | re.U` and the flag 4, given with the pattern
  or written in it, `(?u)` ([Regular expressions](docs/reference/regular-expressions.md), issue
  #2527, roadmap 1.9.1443). Found by Neon.
- A bare `return` in a function that gives a union with `None`, such as `Cat | Dog | None`, gives
  `None`. It left the value unwritten, so the caller could take it for a `Cat` (roadmap 1.7.96;
  0.5.0 has it).
- A percentage too large for an `f64`, with grouping and zeros, as in `f"{1.7e308:023_.1%}"`, pads
  `inf%` with plain zeros, as Python does (roadmap 1.13.40).
- `WCS(header)` reads celestial axes in arcseconds, arcminutes, milliarcseconds, radians or turns in
  degrees, as AstroPy does. Before, `w.pixel_scale_matrix`, `proj_plane_pixel_scales(w)` and
  `w.wcs.cdelt` were in the header's unit, 3,600 times AstroPy's for arcseconds, and mapping a point
  raised. A program that divided by 3,600 itself no longer should. A celestial axis in a unit that
  is not an angle now raises `ValueError` when the header is read
  ([#2788](https://github.com/Baryon-Lang/Baryon/issues/2788), found by Claude, roadmap 4.2.19.25).
- A sum of quantities in two units, inside an expression that calls a function, converts its right
  side once: `(heights() + 3.0 * u.km) / second()` multiplied it by 1000 twice
  ([#2800](https://github.com/Baryon-Lang/Baryon/issues/2800), found by Claude, roadmap 1.9.2192).
- A `WCS` made from a header whose `DATE-OBS` has no seconds, `2026-01-10 03:04`, or is written
  `10/01/2026` or `10/01/98 03:04`, has its date, as in AstroPy: `w.wcs.mjdobs` was NaN (roadmap
  4.2.18.43).
- A tab or a line end inside a text no longer breaks a printed frame: it prints as `\t`, `\n` or
  `\r`, as in pandas, and so does one in a column's name
  ([#2840](https://github.com/Baryon-Lang/Baryon/issues/2840), found by Claude, roadmap 1.9.2194).
- `linalg.norm` of an empty array with a negative `ord` that asks for the smallest value, such as
  `norm(m, -2)` of a matrix with no rows, panics, where NumPy raises; it gave 0 or `inf`
  ([#2858](https://github.com/Baryon-Lang/Baryon/issues/2858), found by Claude, roadmap 1.9.2197).
- A missing `u16`, `u32` or `u64` in a FITS table that AstroPy wrote is `None`, or a `ValueError`
  where the field has no `None`; it read as the number 16959 or 999999
  ([#2834](https://github.com/Baryon-Lang/Baryon/issues/2834), found by Claude, roadmap 1.9.2193).
- `fits.getheader` of a tile-compressed image gives the image's header, as AstroPy does. It gave
  that of the table that stores the image, so `NAXIS1` was the length of a table row and
  `WCS(header).pixel_shape` was wrong, with no error. **A program that read a card of the
  compression, such as `ZCMPTYPE`, from it now needs `fits.open(name,
  disable_image_compression=True)`** ([The header of a compressed
  image](docs/reference/fits-compressed.md#the-header-of-a-compressed-image),
  [#2830](https://github.com/Baryon-Lang/Baryon/issues/2830), found by Claude, roadmap 4.2.19.26).
- `WCS(header)` of an image of the Digitized Sky Survey uses the survey's own plate solution, as
  AstroPy does. It used the header's other system, which is only near to it, and gave places up to
  0.6 arcseconds away in a cutout of 3 arcminutes
  ([#2862](https://github.com/Baryon-Lang/Baryon/issues/2862), found by Claude, roadmap 1.9.2198).
- `centroid_1dg` of an image whose rows or columns all have one sum says so, as Photutils does; it
  could say "Initial guess is outside of provided bounds"
  ([#2891](https://github.com/Baryon-Lang/Baryon/issues/2891), found by Claude, roadmap 4.7.63).
- The Moon and the planets as `get_body` finds them from a place on the Earth stay seen from there
  in `PrecessedGeocentric`, as in AstroPy. The numbers were those from the Earth's centre, a degree
  off for the Moon ([#2836](https://github.com/Baryon-Lang/Baryon/issues/2836), found by Claude,
  roadmap 4.2.18.44).
- `c.equinox` is `None` for a position in ICRS, Galactic or another frame without an equinox, as in
  AstroPy, and a `SkyCoord` of many positions has an `equinox` too
  ([#2837](https://github.com/Baryon-Lang/Baryon/issues/2837), found by Claude, roadmap 4.2.18.44).
- `star.separation(old)`, with `old` in FK4, no longer depends on an `obstime` that `star`'s frame
  does not have, as in AstroPy; nor do `position_angle`, `separation_3d` and offsets from `star`. It
  was 0.13″ off for a `star` observed in 2016. `old.separation(star)`, with `old` in FK4 or
  FK4NoETerms and no `obstime`, takes `star` at `old`'s equinox, not at `star`'s time: 0.31″
  ([#2838](https://github.com/Baryon-Lang/Baryon/issues/2838), found by Claude, roadmap 4.2.18.44).
- `shapiro` tests values of any size. Values spread over less than 1e-19, as fluxes in SI units are,
  always gave a p-value of 1. Equal values give NaN, as in SciPy 1.18
  ([#2907](https://github.com/Baryon-Lang/Baryon/issues/2907), found by Claude, roadmap 1.9.2202).
- `PSFPhotometry` with a `grouper` gave errors that were too small for stars whose boxes overlap
  ([#2913](https://github.com/Baryon-Lang/Baryon/issues/2913), found by Claude, roadmap 4.7.64).
- `find_peaks` leaves out infinite pixels, and finds no peak in an image that is constant but for
  masked or NaN pixels, where every pixel was one
  ([#2912](https://github.com/Baryon-Lang/Baryon/issues/2912), found by Claude, roadmap 4.7.64).
- A model image has the sky of overlapping stars once, as the mean of theirs, where the skies added
  up ([#2914](https://github.com/Baryon-Lang/Baryon/issues/2914), found by Claude, roadmap 4.7.64),
  and all of an `ImagePSF` whose `origin` is not its middle
  ([#2915](https://github.com/Baryon-Lang/Baryon/issues/2915), found by Claude, roadmap 4.7.64).
- With a `detection_catalog`, `gini` is about the catalog's own image, and a source wholly masked in
  that image alone keeps its apertures and cutouts
  ([#2916](https://github.com/Baryon-Lang/Baryon/issues/2916), found by Claude, roadmap 4.7.64).
- `Background2D` uses a box with exactly `exclude_percentile` percent of its pixels masked for every
  percentage ([#2917](https://github.com/Baryon-Lang/Baryon/issues/2917), found by Claude, roadmap
  4.7.64).
- `special.fresnel` keeps its digits for x from 1e9 to 1e13, where it was off by up to 5e-13
  ([#2934](https://github.com/Baryon-Lang/Baryon/issues/2934), found by Claude, roadmap 1.9.2205).
- `special.airy` and `airye` are right far below 0, to x = −1e11: they were off by 1e-9 of their
  size at −1e8, and by more than their size from about −1e13. Below −1e20, where the phase of the
  waves is lost, they give NaN ([#2943](https://github.com/Baryon-Lang/Baryon/issues/2943), found by
  Claude, roadmap 1.9.2206).
- Isophotes fitted with `integrmode="nearest_neighbor"`, and `EllipseGeometry.find_center`, are no
  longer half a pixel off ([#2945](https://github.com/Baryon-Lang/Baryon/issues/2945), found by
  Claude, roadmap 4.7.65).
- The errors of isophotes no longer count samples that share pixels as independent, which made them
  too small ([#2946](https://github.com/Baryon-Lang/Baryon/issues/2946), found by Claude, roadmap
  4.7.65).
- `Ellipse.fit_image` ends after two uncertain gradients in a row, not one, fits faint galaxies it
  gave up on, and leaves a fixed ellipticity of 0 alone
  ([#2947](https://github.com/Baryon-Lang/Baryon/issues/2947), found by Claude, roadmap 4.7.65).
- `fix_center`, `fix_pa`, `fix_eps` and `linear` of one `fit_image` no longer hold for the next
  ([#2948](https://github.com/Baryon-Lang/Baryon/issues/2948), found by Claude, roadmap 4.7.65).
- `Ellipse` leaves out pixels of NaN and infinity, and a masked central pixel gives an isophote of
  NaN instead of `IndexError` ([#2949](https://github.com/Baryon-Lang/Baryon/issues/2949), found by
  Claude, roadmap 4.7.65).
- `build_ellipse_model` no longer swings round where the position angle passes 0 or 180 degrees,
  draws the last isophote, and raises `ValueError` for too few isophotes instead of a panic
  ([#2950](https://github.com/Baryon-Lang/Baryon/issues/2950), found by Claude, roadmap 4.7.65).
- `WCS` turns `RA` and `DEC` axes that name no projection by `CROTA2`, which it left out, and counts
  them as celestial, as AstroPy does: `pixel_to_world` gives a `SkyCoord`
  ([#2938](https://github.com/Baryon-Lang/Baryon/issues/2938), found by Claude, roadmap 4.2.18.51).
- `WCS` no longer leaves out, without a word, the axes a header describes past `NAXIS`
  ([#2939](https://github.com/Baryon-Lang/Baryon/issues/2939)) and a lookup-table distortion
  ([#2940](https://github.com/Baryon-Lang/Baryon/issues/2940)), both found by Claude (roadmap
  4.2.18.51).
- `moments` and `moments_central` of a source or an aperture without one good pixel are NaN, as in
  Photutils 3.2.0, not 0, and such a source has no centroid or shape where `convolved_data` is
  finite ([#3036](https://github.com/Baryon-Lang/Baryon/issues/3036), found by Claude, roadmap
  4.7.72).
- `PSFPhotometry` no longer raises over errors of 0 or NaN under stars that it does not fit
  ([#3037](https://github.com/Baryon-Lang/Baryon/issues/3037), found by Claude, roadmap 4.7.72).
- `ccdproc.subtract_overscan(median=True)` gives the median of a row that holds infinities of both
  signs, not NaN ([#3038](https://github.com/Baryon-Lang/Baryon/issues/3038), found by Claude,
  roadmap 4.7.72).
- `stats.wilcoxon` ranks infinities of both signs, as SciPy does, where it gave NaN
  ([#3039](https://github.com/Baryon-Lang/Baryon/issues/3039), found by Claude, roadmap 4.7.72).
- The sky, time, cosmology and image coordinates of `astrobaryon` answer unusual inputs as AstroPy
  does, after more than 80,000 random ones were compared with it (roadmap 4.2.18.64, all found by
  Claude):
  - a proper motion at a distance of 0 is NaN in another frame, where it was a number
    ([#3052](https://github.com/Baryon-Lang/Baryon/issues/3052));
  - a longitude past 24 hours is wrapped before it is turned into degrees, and `Otot` of a flat
    model is exactly 1, which changes their last digits
    ([#3053](https://github.com/Baryon-Lang/Baryon/issues/3053));
  - `Time` raises `ValueError` for a `unix` or `gps` count its scale cannot hold, where the program
    stopped ([#3054](https://github.com/Baryon-Lang/Baryon/issues/3054));
  - `match_to_catalog_3d` raises `IndexError` for positions too far to compare, and `separation_3d`
    of none is empty ([#3055](https://github.com/Baryon-Lang/Baryon/issues/3055));
  - `wcs_pix2world`, `wcs_world2pix`, `all_pix2world` and `all_world2pix` take one pixel as two
    numbers, as their page said ([#3056](https://github.com/Baryon-Lang/Baryon/issues/3056)).
- `sigma_clipped_stats` with an infinite `mask_value` masks that infinity alone, where it masked
  every value and gave NaN, and `astrobaryon.stats.histogram` counts the values beside a NaN edge as
  NumPy does, which the rules `"scott"` and `"freedman"` give for data with a NaN (roadmap
  4.2.9.10).
- An `i32`, `i64`, `u32` or `u64` was rounded to an `f32` before it was compared with one, so
  16777217 equalled `f32(16777216.0)`. It is compared in `f64` now, as in NumPy, on single numbers,
  arrays, tuples and lists. `math.floor`, `ceil` and `trunc` of integer arrays and `abs` of an array
  of `bool`s build, and `a.dot(b)` of `bool`s is an error of the check (roadmap 1.9.2217).
- `linalg.eigh` gives orthogonal eigenvectors for a matrix of a low rank, one whose rows repeat such
  as `Array.ones((100, 100))`. Some were far from orthogonal and from length 1, with no error; the
  eigenvalues were right. In `f32` it happened from about 30 rows on. Other matrices keep every bit
  ([#3084](https://github.com/Baryon-Lang/Baryon/issues/3084), found by Claude, roadmap 1.9.2219).
- `Ellipse(image)` without a `geometry` starts from the middle of the image at 0 degrees, as in
  Photutils 3.2.0, not half a pixel off at 90 degrees, so a noisy image can give other isophotes
  (issue #3104, roadmap 1.9.2222). Found by Claude.
- NaN, infinities and wrong parameters no longer give believable numbers in the SciPy modules:
  `stats` gives NaN for `trim_mean` and `moment` of data that hold a NaN and for the mean and
  variance of a distribution whose `scale`, `mu` or `loc` is wrong, `truncnorm` and `f` have their
  far tails, and `jensenshannon` gives NaN for a row that sums to 0. `lfilter` and `filtfilt` with
  one number in `a` keep a NaN of the signal to the values it reaches, `deconvolve` refuses a
  divisor that starts with 0, and `find_simplex` finds a place at 1e200 outside
  ([#3100](https://github.com/Baryon-Lang/Baryon/issues/3100), found by Claude, roadmap 1.9.2221).
- Plots on a logarithmic axis reach 0 as matplotlib's do. Bars and histograms show their real range,
  where 1, 10 and 100 were drawn alike ([#3112](https://github.com/Baryon-Lang/Baryon/issues/3112));
  an error bar longer than its value shows its upper half, where it was left out
  ([#3113](https://github.com/Baryon-Lang/Baryon/issues/3113)); an image's cells lie at their values
  ([#3114](https://github.com/Baryon-Lang/Baryon/issues/3114)); and `set_ylim(0, 10)` no longer
  stops the program ([#3115](https://github.com/Baryon-Lang/Baryon/issues/3115)). All found by
  Claude, roadmap 3.15.20.
- An infinite pixel in `imshow` and `pcolormesh` is left clear, as NaN is
  ([#3116](https://github.com/Baryon-Lang/Baryon/issues/3116)), `hist` leaves NaN elements out, a
  line whose values differ in their last digits alone gets ticks that can be read, and an error
  below 0 in `errorbar` panics with matplotlib's words, found by Claude, roadmap 3.15.20.
- The marker `"D"` is the square of its size turned by 45 degrees, as matplotlib draws it, where it
  had half that area ([#3131](https://github.com/Baryon-Lang/Baryon/issues/3131)). Found by Claude,
  roadmap 3.15.21.
- `TRFLSQFitter`, `DogBoxLSQFitter`, `PSFPhotometry`, `fit_fwhm`, `centroid_2dg` and the other fits
  of Photutils give the same answer in every unit of the data. Near 1e-17 they gave back the start,
  as AstroPy does, and `PSFPhotometry` said that no error was known. `DAOStarFinder` finds the same
  places in such images, where Photutils is off by up to 1.4 pixels
  ([#2929](https://github.com/Baryon-Lang/Baryon/issues/2929), found by Claude, roadmap 1.9.2204).
- A call runs when only the `.unit` of its result is read: `items.pop().unit` takes the last item
  and `measure(x).unit` may raise, in `print` and an f-string too. Development builds after 0.5.0
  skipped the call ([#3184](https://github.com/Baryon-Lang/Baryon/issues/3184), found by Claude,
  roadmap 3.13.57).
- A call in the unit given to `.to(...)`, `.to_value(...)` or `Quantity(value, unit)` runs:
  `q.to(items.pop().unit)` takes the last item and `q.to(measure(x).unit)` may raise. The call was
  skipped without a word ([#3194](https://github.com/Baryon-Lang/Baryon/issues/3194), found by
  Claude, roadmap 1.9.2239).
- `jv`, `yv`, `iv`, `kv`, `hankel1` and `hankel2` of a complex argument are right at large orders.
  From an order of about 300, with |z| about as large, they could be 0 or have few right digits
  where the value is an ordinary number: `iv(2000.0, complex(1500.0, 0.0))` was 0 for 2.49e129
  ([#3212](https://github.com/Baryon-Lang/Baryon/issues/3212)). At an order in the thousands and a
  |z| of 1,000,000 and more, `jv` lost every digit; it is right now and up to 500 times faster
  ([#3205](https://github.com/Baryon-Lang/Baryon/issues/3205)). Both found by Claude ([how they
  work](docs/reference/special-bessel-functions.md#bessel-functions-of-complex-argument), roadmap
  1.9.2241).
- `special.modstruve` keeps its digits at orders below about -170 with x below the size of the
  order, where it could be wrong in every digit: `modstruve(-322.0, 221.75)` was 4.3e8 for -7.3e6.
  `struve` no longer gives 0 or an infinity at a few orders below -2,000
  ([#3214](https://github.com/Baryon-Lang/Baryon/issues/3214),
  [#2546](https://github.com/Baryon-Lang/Baryon/issues/2546), found by Claude and Neon, roadmap
  1.9.2242).
- The median of a group with one value above 9e307, or any odd count of them, is the value in the
  middle, as in pandas, where it was infinite
  ([#3168](https://github.com/Baryon-Lang/Baryon/issues/3168), found by Claude, roadmap 1.9.2247).
- A call that gives a unit itself runs: `units.pop()` takes the unit out of the list, where it was
  named from its type and the list kept it
  ([#3190](https://github.com/Baryon-Lang/Baryon/issues/3190), found by Claude, roadmap 1.9.2248).
- `sum_labels` and `center_of_mass` of `ndimage` keep a label of -1 apart from the pixels labelled
  above 0, which both counted as one, and take labels as large as a survey numbers its sources: they
  needed memory for every number up to the largest label
  ([#3316](https://github.com/Baryon-Lang/Baryon/issues/3316)).
- `hyperu` of `special` keeps its digits for an a below 0 that is not whole with b far from 1, where
  it could lose every one: `hyperu(-33.07, 138.0, 42.2)` was 13 powers of ten too large. Its stated
  range now goes down to an a of −150, from −35 ([the ranges](docs/reference/special-ranges.md),
  roadmap 3.18.56).
- `special.betainc` and `betaincc` keep about one more digit where one shape is far larger than the
  other: `betaincc(751.5, 1e15, 8.3078e-13)` was 1e-13 off. No slower ([the
  ranges](docs/reference/special-ranges.md), roadmap 3.18.57).
- `frames[at()]["v"] = column()` computes the column before `at()`, as Python does
  ([#3192](https://github.com/Baryon-Lang/Baryon/issues/3192), found by Claude, roadmap 1.9.2248).

#### Crashes, long waits and files

- A FITS header that holds a character past ASCII, such as `é` in a comment, reads with a `?` for
  each of its bytes, as in AstroPy. A table's header stopped the program with an index out of range,
  and `fits.getheader` kept the character and then could not read the card's value (issue #2464,
  roadmap 1.9.2190). Found by Claude.
- Repeating a list or a text more often than memory holds, `[0.0] * 10**15`, stops the program at
  once with `out of memory`, where it first filled the memory, and an empty list repeats at once
  ([Lists](docs/reference/collection-types.md#lists), issue #2524, roadmap 1.9.1441). Found by Neon.
- **Damaged data files raise an error that a program can catch.** Every format that Baryon reads was
  tried with hundreds of thousands of altered copies. These six were wrong (found by Claude,
  roadmap 1.9.2196):
  - an HDF5 or NetCDF file that claims more values than memory holds ended the program
    ([#2851](https://github.com/Baryon-Lang/Baryon/issues/2851));
  - an HDF5 chunk with an altered position was read into another place
    ([#2852](https://github.com/Baryon-Lang/Baryon/issues/2852));
  - a Parquet page with an empty run of positions read as other values
    ([#2853](https://github.com/Baryon-Lang/Baryon/issues/2853));
  - a compressed FITS image without its `ZSCALE`, `ZZERO`, `ZDITHER0` or `ZTILEn` read
    as other pixels ([#2854](https://github.com/Baryon-Lang/Baryon/issues/2854));
  - a machine-readable table with a byte range near `2**63` panicked
    ([#2855](https://github.com/Baryon-Lang/Baryon/issues/2855));
  - `Table.info` panicked on a FITS table with two columns of one name, which is now a
    `ValueError`, in `Table.read` too ([#2856](https://github.com/Baryon-Lang/Baryon/issues/2856)).
- A text or an array of bytes gets the memory that freed large arrays keep before the program ends
  with "out of memory"; only arrays of numbers did
  ([#2875](https://github.com/Baryon-Lang/Baryon/issues/2875), found by Claude, roadmap 1.9.2199).
- A project from elsewhere can no longer hang `baryon check`, `build`, `run` or the editor through
  links that lead back to their own folder, a pipe or a device named like a source file, and
  messages show the control characters of a file they quote instead of sending them to the terminal
  ([#3120](https://github.com/Baryon-Lang/Baryon/issues/3120), found by Claude, roadmap 1.9.2225).
- A package whose folders link to each other so often that they are reached over 10,000 times again
  is an error that names the folder; `baryon check` and the editor hung
  ([#3133](https://github.com/Baryon-Lang/Baryon/issues/3133), found by Claude, roadmap 1.9.2229).
- **Endless recursion says so.** A function that never stopped calling itself ended the program with
  a segmentation fault. It now stops with a message that names the function and lists the calls, in
  a parallel loop too, and a long list of the same call is shortened in every panic ([Too many
  nested calls](docs/reference/errors.md#too-many-nested-calls), issue #2678, roadmap 1.9.2178).
  Found by Claude.
- `read_parquet` of a damaged file whose page is shorter than its levels raises `ValueError`; it
  ended the program ([#3138](https://github.com/Baryon-Lang/Baryon/issues/3138), found by Claude,
  roadmap 1.9.2230).
- A font size past 1e9 pixels raises `ValueError`; `Font.default(1e19).getbbox("Ag")` stopped the
  program ([#3068](https://github.com/Baryon-Lang/Baryon/issues/3068), found by Claude, roadmap
  1.9.2216).
- `Path.from_svg` reads an arc with a radius of almost nothing, or almost infinite, as a straight
  line, where it stopped the program ([#3091](https://github.com/Baryon-Lang/Baryon/issues/3091),
  found by Claude, roadmap 4.8.64).
- `signal.ellip` with `rs` not above `rp` stops with the reason, where it ran for ever, and
  `griddata(method="nearest")` and `NearestNDInterpolator` give NaN for no points and for places
  past 1e154, where they stopped the program
  ([#3101](https://github.com/Baryon-Lang/Baryon/issues/3101), found by Claude, roadmap 1.9.2221).
- A release build's panic could print no backtrace, or miss a caller, when the compiler joined two
  checks or two calls into one. The check that failed now always has its line, and a caller whose
  line is lost is listed at an unknown line ([The
  backtrace](docs/reference/errors.md#the-backtrace), issue #2531, roadmap 1.9.2161). Found by
  Claude.
- A `Fixed` array of thousands of numbers builds in a fraction of a second. The time and memory of a
  build grew with the square of the length: `Fixed[f64, (8000,)]` took more than a minute, and
  200,000 numbers more memory than most machines have. An array of up to 256 numbers builds as
  before ([#2708](https://github.com/Baryon-Lang/Baryon/issues/2708), found by Claude, roadmap
  1.9.2167).
- A FITS or NetCDF file that is written again keeps its owner and group where the system allows it,
  never the bits that run a file as its owner, and `shutil.copy`, `copy2`, `copytree` and `move`
  keep the copy of a private file private while it is written
  ([#3122](https://github.com/Baryon-Lang/Baryon/issues/3122), found by Claude, roadmap 1.9.2227).
- `baryon run`, `baryon test` and `baryon build` work in a temporary folder that is always new and
  that nobody else may open. On a computer with several users, another user could make the folder
  first and have their own program started in your name
  ([#3110](https://github.com/Baryon-Lang/Baryon/issues/3110), found by Claude, roadmap 1.9.2224).
- A FITS keyword that starts after spaces, ` A= 5`, and a damaged header given to `WCS` or
  `CCDData.read`, with a huge order or a number past `f64`, no longer stop the program (#2980,
  #2991). Small HDF5, FITS and Parquet files whose parts unpack to gigabytes raise an error (#3011).
  Found by Claude.
- `sum`, `min`, `max`, `first` and `last` of a data frame or its groups take `u64` numbers and
  totals up to 1.8e19, as pandas does, where one past 9.2e18 stopped the program
  ([#3174](https://github.com/Baryon-Lang/Baryon/issues/3174), found by Claude, roadmap 1.9.2247).

#### Programs refused

- A tuple or list of whole-number literals fits an overload that takes floats, as it fits a function
  with one form: `CircularAperture((30, 40), r=3)` was "no overload takes these arguments"
  ([#2401](https://github.com/Baryon-Lang/Baryon/issues/2401), found by Claude, roadmap 1.9.2160).
- A list that holds only `None`, `[None, None]`, builds and prints, as does a struct, a tuple or a
  dict whose type argument is `None`; the build stopped inside the compiler
  ([#2286](https://github.com/Baryon-Lang/Baryon/issues/2286), found by Neon, roadmap 1.9.1434).
- `d.get(k)`, `d.get(k, default)` and `d.setdefault(k, default)` work on a dict whose values may be
  `None`, such as `dict[str, i64 | None]`. A `None` in the dict is found, and is not the default
  ([#2287](https://github.com/Baryon-Lang/Baryon/issues/2287), found by Neon, roadmap 1.9.1433).
- `baryon check` names the mistake when a type, a built-in function or a module stands where a value
  goes, as in `half(i64)`; only the build stopped, with an error about itself
  ([#2295](https://github.com/Baryon-Lang/Baryon/issues/2295), found by Claude, roadmap 1.9.2146).
- `baryon check` refuses an attribute that a list, a dict, a function or a class does not have, as
  `xs.shape` of a list, and a field read off its class, `Gate.n`
  ([#2337](https://github.com/Baryon-Lang/Baryon/issues/2337), found by Neon, roadmap 1.9.1438).
- Two enum members with the same value are an error too when one is written with a shift or a bit
  operator, as `BOTH = READ | WRITE` beside `ALL = 3`, as a tuple, or as a text with an escape
  ([#2356](https://github.com/Baryon-Lang/Baryon/issues/2356), found by Claude, roadmap 1.9.2157).
- `baryon check` refuses `str(value)` of a type parameter's value and says to write `f"{value}"`,
  which builds; only the build stopped (roadmap 1.7.32).
- Two functions of a class without `self` may share a name when only their first parameter differs,
  `make(pixels: Array[u8, 3])` and `make(pixels: Array[u16, 3])`; they were refused as defined twice
  ([Methods defined more than
  once](docs/reference/overloads.md#methods-and-__init__-defined-more-than-once),
  [#2186](https://github.com/Baryon-Lang/Baryon/issues/2186), found by Claude, roadmap 1.9.2121).
- A `Final` constant may be computed from those of `math`: with `from math import pi`, `G: Final =
  4.0 * pi * pi` is a number in every use, and so is one built with `math.sqrt`
  ([Constants](docs/reference/types.md#constants)). Before, the line was accepted and each use but
  `print(G)` stopped the build. Another function of `math`, or `math.sin` without a call, is now an
  error at the constant instead of at its first use.
- `math.trunc(x)` in a generic function, where `x` has a `Float` type parameter's type, builds.
  Before, the build stopped with "clang could not compile the program".
- A library function with several definitions converts a quantity given in another unit of the kind
  its parameter names, as other functions do: `search_around_sky(a, b, 10.0 * u.arcsec)` was refused
  ([#2461](https://github.com/Baryon-Lang/Baryon/issues/2461), roadmap 4.2.18.2). Found by Claude.
- `star in stars`, `stars.count(star)`, `index`, `remove` and `==` on lists and tuples of structs
  call the struct's `__eq__`, in Python's order; the check passed them and the build stopped. For
  items no comparison is built for, and for a slice `stars[0:1] = more` of structs that move, the
  check now says so ([Comparing tuples and
  lists](docs/reference/collection-types.md#comparing-tuples-and-lists), issue #2525, roadmap
  1.9.1442). Found by Neon.
- A whole number fits an `f64 | None` parameter of an overloaded function or method, `ax.imshow(z,
  vmin=-1)`, as it does where there is one definition
  ([#2578](https://github.com/Baryon-Lang/Baryon/issues/2578)). Found by Claude.
- `d.update(other)` takes dicts of lists, structs and any other value with a copy. `d | e`, `==` of
  optional structs without an `__eq__`, `len` of a function or of one number with a unit, `sum` of
  complex numbers and `Fixed([1.0, 2.0])` are errors of the check, which says what to write; each
  passed it and stopped the build ([#2582](https://github.com/Baryon-Lang/Baryon/issues/2582), found
  by Claude, roadmap 1.9.2164).
- `abs` of an array of complex numbers gives the array of their sizes, as in `abs(fft(x))`; it did
  not build ([#2588](https://github.com/Baryon-Lang/Baryon/issues/2588), found by Claude, roadmap
  1.9.2165).
- `a.min()` and `a.max()` of an array of complex numbers are errors when the program is checked, as
  `min(z, w)` is; they stopped the build (roadmap 1.7.32).
- A release build of a program that uses `LombScargle` with an error for each measurement works with
  Ubuntu's `clang` 15, which crashed on it. `baryon build` compiles a file that `clang` 15 or 16
  fails on a second time, without the pass at fault. The results are the same to the bit
  ([#2586](https://github.com/Baryon-Lang/Baryon/issues/2586), found by Neon, roadmap 1.9.1446).
- The errors for a value that may be `None` in a field or an element suggest code that builds, a
  `match star.name:` with `case None:` and `case value:`, where they suggested a copy or a name that
  was refused in turn. `[1.0] if c else None` says to write the type of what it is assigned to
  ([#2784](https://github.com/Baryon-Lang/Baryon/issues/2784), found by Claude, roadmap 1.9.2191).
- In a generic function, arithmetic on arrays of its type parameter can be given to another generic
  function: `largest(a - b)` was "`largest` does not say what `T` is from its arguments"
  ([#2833](https://github.com/Baryon-Lang/Baryon/issues/2833), found by Claude, roadmap 1.9.2195).
- `copy()` of a `Fixed` array builds. An operator on a whole array of `Fixed` arrays, which is not
  built yet, is reported where it stands
  ([#2908](https://github.com/Baryon-Lang/Baryon/issues/2908), found by Claude, roadmap 1.9.2202).
- `z.prod()` of complex numbers, whole and along an axis, builds. The check accepted it and the
  build stopped. The error for `Fixed[f64, (3,)](1.0, 2.0, 3.0)` says to name the type first
  ([#3079](https://github.com/Baryon-Lang/Baryon/issues/3079), found by Claude, roadmap 1.9.2218).
- The error for a value after a comparison and `or`, `x in [1, 2] or 5`, no longer tells to write `x
  in 5`, and for `x == 1 or y == 2 or 3` it writes the nearest question, `y == 3` (roadmap 1.7.148).
- A function with several forms takes a list of whole numbers and floats in any order, as one with a
  single form does: `percentile(x, [2, 50, 97.5])` was an error, and `[2.5, 50, 97.5]` was not
  ([#3151](https://github.com/Baryon-Lang/Baryon/issues/3151), found by Claude, roadmap 1.9.2231).
- A method called through a type parameter, `shape.area()`, may leave out arguments that have a
  default, and takes the default of the type that implements the trait, as in Python (#2729). Where
  that type has no default, the build says so at the call.
- Calling a type parameter's value whose `__call__` takes `self: InOut[Self]` counts as changing it,
  so a read-only parameter or a parallel loop that shares it is an error in the check (#2903).
- The physical type of a unit can be kept when it is read from an element of an array that a call
  returns, `lengths()[1].unit.physical_type` (#3197).
- A list of whole numbers and floats is a list of floats for a function with several forms, and for
  `Array(...)`, when its floats are any expression, as `[0, math.pi / 4]` (#2777).
- A trait's class function that a struct has through `Embed` can be called through a type parameter,
  `T.make(6)` (#3253).
- Names in brackets, `[a, b] = pair`, passed `baryon check` and stopped the build. They build in an
  assignment, a `for` loop, a comprehension and inside other names (#3279, found by Claude).
- `(2, 3) + (4,)` and `(0,) * 3` passed `baryon check` and stopped the build. They build (#3302,
  found by Claude).
- A bytes literal, `b"abc"`, is an error of `baryon check` that says what to write,
  `"abc".encode()`, where it passed the check and stopped the build. There is no `bytes` type yet
  ([#3358](https://github.com/Baryon-Lang/Baryon/issues/3358), found by Claude, roadmap 1.9.2257).

#### New code, pages and tools

- Found and fixed in code new since 0.5.0, before any release had it. Memory safety: an array of
  texts stored over an element of a list or a dict (#2966), `next` over a generator (#2976), a
  copied slice of what a call gives (#3179) and an in-place operator on an item of a class (#3181).
  Wrong results: a dragged control after its window lost the keyboard (#2771), gray DDS files from
  Pillow (#2809), `os.path.exists` of a file with `/.` after its name (#2880), infinite pixels in
  `ccdproc` (#2889, #2890), a NaN given to `linprog`, `milp` and `nnls` (#2905), `odeint` past a
  `tcrit` (#2931), `stats.bootstrap` with infinities (#3080), `Table.info` of cells with underscores
  (#3162), `struve` at half orders (#3207), `shutil.rmtree` of a link with `/` or `/.` after it
  (#3249, #3270), `truncnorm.var` and `hypergeom.median` (#3218), arguments that SciPy refuses
  (#3217), `grow` in `images.stacking.stack` (#3223), `rotate` of 16-bit pictures (#3345), long
  `timedelta`s divided (#3252), the order of named arguments of `rolling` and `between` (#3191),
  `df.price.value_counts()` (#3371), `json.dumps` of a set (#3374) and columns of plain numbers with
  AstroPy's unscaled unit in ECSV files (#2523, found by Neon). Stops and endless runs:
  `median_blur` (#2806), filters of an empty picture (#2807), extreme settings in `images` (#2808),
  `FITSDiff` of damaged files (#2992, #3026), a crafted XCF file (#3106) and FITS tables that claim
  2**63 - 1 columns (#3346) or a time past the calendar (#3363). Builds: a crash of `clang` 18
  (#2944), `sum`, `any` and `all` of a tuple, a set and a dict (#3143), `argmax` of dates (#3373),
  and `json` of one record and of a joined dict (#3354, #3366). The folder of kept programs is safe
  when a folder above it is open to others (#3164). The others found by Claude.
- Also closed, by changes this page describes elsewhere: how a caught error prints (#2655), angles
  after a change of frame (#2754), the date of a `WCS` (#2773), the colorbar of a blank image
  (#2601), the sum of small integers (#3141), infinities in `sigma_clipped_stats` and NaN edges in
  `histogram` (#3050, #3051), and whole numbers compared with an `f32` (#3070, #3071), parameters
  given in one way only (#2707) and a change to what a property gives (#2501). Found by Claude.
- The reference names every public library export (#2591, found by Neon), and five programs in it
  that did not compile do (#2951). The race check reports a lock still held at a panic (#2299), an
  array view in an f-string no longer stops a debug build of the compiler (#2383), the AstroBaryon
  benchmark builds (#2362), and tests of windows, the photo editor and kept programs no longer fail
  by chance (#3152, #3154, #3158, #3166, #3175, #3187). The release's own test builds the examples
  that open a window without running them (#3220). Found by Claude but for the first.
- **Notices that 0.5.0 lacked**: [`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md) now names the
  library files that follow Python's and matplotlib's own source, such as those of `argparse`,
  `base64` and the ticks of `byplot`, with their licenses. A program built with 0.5.0 that you share
  needs this newer file (roadmap 0.8.30).
- The nightly race check no longer reports the runtime's lock around the system's setting for large
  pages when a `prange` body makes the first long array of zeros
  ([#3198](https://github.com/Baryon-Lang/Baryon/issues/3198), found by Claude, roadmap 1.9.2254).

### Bugs fixed

This release fixes 185 bugs, each named with who found it at the end of its entry under Fixed:
memory safety 8; wrong results 98; crashes, hangs and leaks 32; compile errors and messages 33;
documentation 3; tests and tools 11. Found by Neon 13, Claude 172.

### Language and built-ins

- Comparing, sorting and looking up empty strings is up to 20 times as fast on processors with
  AVX-512: `name == ""` takes 3.5 ns where it took 67, and sorting 200,000 short strings, half of
  them empty, 4.3 ms where it took 35 (roadmap 2.41).
- **Errors in a program written as Python show what to write here**: `if word:` gets `len(word) >
  0`, `while queue:` gets `len(queue) > 0`, a field that only `__init__` names gets the line that
  declares it, and `Raises[None, OSError, ValueError]` gets `Raises[None, OSError | ValueError]`. A
  function without a return type and a field no class declares are reported once, not again at every
  use (roadmap 1.7.130).
- `int(text)` takes less than half the time, with the same results: a million short numbers take 8
  ms on one core, where they took 19 in 0.5.0. `float(text)`, 11 to 16% slower since 0.5.0, is level
  with it again (roadmap 2.43).
- **A very long function builds many times faster**: a `main` of 1,200 lines with thousands of sky
  positions took 290 s in a debug build of the compiler and takes 27, and the program is the same
  byte for byte. Each move and drop was looked up among all the values of the function (roadmap
  2.47).
- Sorting more than 4,096 elements by a text, as `sorted(pairs)` of a text and a number or
  `sorted(xs, key=f)` of a text key does, takes about half the time ([Sorting by a
  key](docs/reference/collection-types.md#sorting-by-a-key), roadmap 1.7.140).
- Faster: text built piece by piece on every core. Threads that added to a text waited for each
  other in the system's memory allocator; a text that has room for the piece now takes it without
  asking. Adding a letter in a `prange` loop takes 3 ns where it took 19, and on one core 10 where
  it took 13. The `Time.isot` of 100,000 times takes 0.037 s on four cores, 0.071 in 0.5.0 (roadmap
  2.50).
- **A program that stops says what to do.** After the backtrace comes a line such as `note: the
  indices go from 0 to 2`, or that `d.get(key)` gives `None` for a missing key. It covers indices,
  slices, shapes, keys, integer overflow, conversions, division by zero and negative powers (roadmap
  0.8.38, [#3065](https://github.com/Baryon-Lang/Baryon/pull/3065)).
- Sorting a list that is in order already, that falls all the way or that has new elements at the
  end, and sorting a short list, takes a half to a tenth of the time, for `sorted(pairs)` and with
  `key=`. Comparing two tuples with a text in them reads the text once ([Sorting by a
  key](docs/reference/collection-types.md#sorting-by-a-key), roadmap 1.7.144).
- **An import of a name its module does not have is an error, used or not.** `from math import sqtr`
  now says at the import that `math` has no `sqtr` and asks "did you mean `sqrt`?", as Python
  refuses it; a program that never used the name built before. A misspelled name of one of the
  program's own modules shows the nearest one too ([Source
  files](docs/reference/syntax.md#source-files), roadmap 1.7.147).
- **Faster image tools.** On a photo of 24 megapixels, text and `equalize` take an eighth of the
  time, a brush stroke, `dilate` and `erode` a fifth, `sobel` less than half, and a layer half on
  one core. `sobel` can differ by one level where a result lay in the middle between two, and
  `dilate` and `erode` where two neighbours are equally light.
- **Faster grey, resizing and wide brushes.** On a photo of 24 megapixels, `convert("L")` takes a
  sixth of the time, `resize` and `thumbnail` of an 8-bit picture between half and three quarters,
  and a stroke of a round brush 600 pixels wide about half on one core. `paste` through a mask uses
  all the cores. The pixels are the same.
- `betainc` and what is built on it, such as the beta, F and t distributions, is 4 to 27 times as
  fast near the mean with both shapes from 100 up, by Temme's expansion with coefficients of our
  own; its results move by at most 7e-16 (roadmap 3.18.50).
- Indexing on a class of the program's own: `x[i]`, `x[i] = v`, `del x[i]`, `x[i] += v`, `v in x`,
  `len(x)` and `for v in x` call `__getitem__`, `__setitem__`, `__delitem__`, `__contains__` and
  `__len__`, with one definition for each type of index. `x[1:3]` passes a `slice`, which also
  indexes a list, a `str` or an array. A `__getitem__` that returns `Borrow[T]` hands out the
  element itself, so `root[0].text = "x"` changes the tree
  ([reference](docs/reference/class-indexing.md), roadmap 3.34.3).
- A comprehension goes over such a class, and so do `enumerate`, `zip` and `reversed`. A trait may
  list the methods, so a function with a type parameter uses `x[i]`, `len(x)` and `v in x`
  ([reference](docs/reference/class-indexing.md#through-a-trait), roadmap 3.34.4).
- **`{name!r}` and `{x=}` in f-strings**, as in Python, for text, numbers, and tuples, lists, dicts
  and optionals of them, and a string literal in several parts, `"a" "b"`
  ([Text](docs/reference/types.md#strings), roadmap 1.7.45).
- **Tuples and lists compare item by item**, as in Python: `==`, `!=`, `<`, `<=`, `>` and `>=`, as
  in `a.shape == b.shape`, `pixel == (255, 0, 0)` or `(year, month) < (2026, 6)`; `in` on a tuple
  and on lists of tuples or lists; and `min` and `max` of a tuple ([Comparing tuples and
  lists](docs/reference/collection-types.md#comparing-tuples-and-lists), roadmap 1.7.47).
- Lists have `sort`, with `reverse=`, `reverse` and `count`
  ([Lists](docs/reference/collection-types.md#lists), roadmap 1.7.48).
- A function that can raise may be passed where a `Callable` takes fewer parameters, when the rest
  have defaults ([A function with defaulted extra
  parameters](docs/reference/function-types.md#a-function-with-defaulted-extra-parameters), roadmap
  1.7.49).
- Lists join and repeat, `xs + ys`, `[0.0] * n`, `xs += ys`, `xs *= n` and `xs.extend(ys)`, and text
  repeats, `"-" * 40` ([Lists](docs/reference/collection-types.md#lists), roadmap 1.7.51).
- A class's comparison method may give anything, not only a `bool`: `fluxes > 2.0` can give an
  `Array[bool, 1]`, one for each value, to choose among them
  ([reference](docs/reference/operators.md#comparisons), roadmap 3.34.5).
- A list unpacks into names, `y, x = position` and `for y, x in positions`, and one of another
  length stops the program with both counts ([Lists](docs/reference/collection-types.md#lists),
  roadmap 1.9.428).
- `.copy()` of any struct, and of lists and `dict`s of them or of each other, with a copy of every
  part, in generic functions too. A struct that defines `copy` is copied by it wherever it is held;
  a value that holds a file, or a struct with `__del__` and no `copy`, has no copy, an error ([What
  `.copy()` makes](docs/reference/copy-types.md#what-copy-makes), roadmap 1.9.428).
- `xs[::2] = ys` on a list, whose lengths must match; `reversed` of a `str`; and a `range` step
  known only at run time inside `enumerate`, `zip` and `reversed`
  ([Lists](docs/reference/collection-types.md#lists), [`for`
  loops](docs/reference/syntax.md#enumerate-zip-and-reversed), roadmap 1.7.55).
- `sorted(values, key=f)` and `values.sort(key=f)`, with a function you write, `len`, `abs`,
  `str.lower` or `str.upper`, and keys that may be tuples; and `sum(array, start)` ([Sorting by a
  key](docs/reference/collection-types.md#sorting-by-a-key), roadmap 1.7.56).
- The operators on a class of the program's own that were left: `a < b < c`, `abs(x)` through
  `__abs__`, an operand taken as `Owned` or `InOut`, a method with type parameters of its own,
  `items[next()] += b` without an `__iadd__`, and operators on a type parameter through a trait that
  lists their methods, `[T: Ring]`. A chain with `in` or `is` may share a computed operand, `0 <
  rank(name) in ranks` ([reference](docs/reference/operators.md), roadmap 3.34.1).
- A generic function on `[T: Float]` can use `//`, `%`, `abs(x)`, `round(x, 2)` and `min(x, 0.0)` on
  a `T`, and `sum`, `min`, `max`, `sorted` and `in` on a `list[T]`, with the results the same code
  gives for `f32` and `f64`. Each stopped the build ([Generics](docs/reference/generics.md), roadmap
  1.7.32, its first part).
- **A conditional expression lends the branch that runs**: `print(sys.argv[1] if len(sys.argv) > 1
  else "none")`, `len(xs if ok else ys)` and `show(people()[0].name if ok else name)` build, where
  they were errors that asked for a copy. Nothing is copied or moved, so both variables stay usable
  ([Moves](docs/reference/values-and-references.md#moves), roadmap 1.7.53).
- Lists have `insert`, `clear` and `pop` with an index, `xs.pop(0)`, which was a compile error
  ([Lists](docs/reference/collection-types.md#lists), roadmap 1.7.54).
- Lists have `remove` and `index`, with `index`'s start and stop. A value that is not there stops
  the program and is named, `'flux' is not in the list`
  ([Lists](docs/reference/collection-types.md#lists), roadmap 1.7.58).
- An enum member's `name`, `Phase.GAS.name`, is the `str` `"GAS"`, and a program copied from Python
  keeps its line `from enum import Enum` ([Enums](docs/reference/structs.md#enums), roadmap 1.7.52).
- A variable assigned in a `while True:` loop can be read after it when every `break` comes after
  the assignment, as in `while True: answer = ask()` followed by `if good(answer): break`. The loop
  ends only through a `break`, so the variable always has a value there. Before, the read was an
  error, "`answer` is read before it is assigned", and the variable needed a first value above the
  loop. When some `break` does come first, the error now points at it.
- The functions of `math` can be passed as arguments: `integrate(math.cos, 0.0, 1.0)` works where a
  `Callable[[f64], f64]` is taken, and so do `f = math.sqrt` and a default of `math.exp` ([Functions
  as arguments](docs/reference/function-types.md#functions-as-arguments)). Before, each needed a
  function written around it.
- `match` on text: a string literal is a pattern on its own, `case "stop":`, and inside tuple and
  class patterns ([Unions of structs](docs/reference/structs.md#unions-of-structs), roadmap 1.7.63).
- `match` captures text, lists and other values that are not copied from any subject, so `case
  other:` works on a local variable and on a value made for the `match`, such as `match
  line.split():`. The capture borrows its part, the subject is whole after the `match`, and changing
  either inside the case is an error. Before, only a borrowed subject, such as a parameter, could be
  captured from ([decision 0032](docs/decisions/0032-sum-types-are-unions-of-structs.md)).
- `for ... else` and `while ... else`: the `else` runs when the loop ends without `break` ([`else`
  on a loop](docs/reference/syntax.md#else-on-a-loop), roadmap 1.7.64).
- An enum member's `value`, `Phase.GAS.value`; `auto()`, which numbers the members; and the member
  with a value, `Phase(2)`, which raises `ValueError` when there is none, all as in Python
  ([Enums](docs/reference/structs.md#enums), roadmap 1.7.52).
- `min` and `max` of a list of `bool`s, `str`s or tuples, `max(words, key=len)`, and `min(times,
  default=0.0)` or `default=None` for a list that may be empty ([The smallest and largest
  element](docs/reference/collection-types.md#the-smallest-and-largest-element), roadmap 1.7.57).
- `str(x)` of any value `print` writes, such as `str(1.5)`, `str([1, 2])` or `str(None)` ([Everyday
  built-in functions](docs/reference/built-in-functions.md#str), roadmap 1.7.68).
- `count`, `title`, `isdigit`, `splitlines`, `ljust`, `rjust` and `center` on a `str`, and `chr` and
  `ord`, each as in Python, over every script Unicode knows ([Text
  methods](docs/reference/types.md#indexing-slicing-and-methods), roadmap 1.7.71 and 1.7.74).
- `any` and `all`, and generators in `sum`, `any` and `all`: `sum(x * x for x in xs)` adds as it
  goes and builds no list, and `any(x < 0.0 for x in xs)` stops at the first `True`. `sum` of
  `bool`s counts the `True`s ([Everyday built-in
  functions](docs/reference/built-in-functions.md#any-and-all), roadmap 1.7.69 and 1.7.70).
- f-strings take their format from variables, `f"{x:{width}.{digits}f}"`, as fast as one written
  out, and `!r` and `{x=}` take a value of any type, an array or a struct included
  ([Text](docs/reference/types.md#indexing-slicing-and-methods), roadmap 1.7.75 and 1.7.76).
- `divmod(a, b)`, `pow(a, b)` and `pow(a, b, m)`, exact for every `int` modulus, and `math.isclose`
  ([Everyday built-in functions](docs/reference/built-in-functions.md#divmod), [Nearly equal
  numbers](docs/reference/array-functions.md#nearly-equal-numbers), roadmap 1.7.72 and 1.7.73).
- `sorted(pairs)` and `pairs.sort()` of a list of tuples, and `list(values)` and `sorted(values)` of
  whatever a `for` loop goes over: a `dict`, `d.items()`, `range`, `zip`, `enumerate`, `reversed`,
  the characters of a `str`, a tuple or an array. `sorted(stars, key=f)` takes a list of any type
  that has a copy ([Lists](docs/reference/collection-types.md#lists), roadmap 1.7.65 and 1.7.66).
- `names[i], names[j] = names[j], names[i]` swaps two elements of any type, and two fields the same
  way, without a copy ([Tuple assignment](docs/reference/values-and-references.md#tuple-assignment),
  roadmap 1.7.84).
- The rest of the everyday methods of `str`, each as in Python: `rsplit`, `partition`, `rpartition`,
  `removeprefix`, `removesuffix`, `rfind`, `index`, `rindex`, `capitalize`, `swapcase`, `zfill`,
  `isalpha`, `isalnum`, `isdecimal`, `isnumeric`, `isspace`, `islower` and `isupper`. `split` takes
  `maxsplit`, `replace` a count, `find` the positions to look between, and `startswith` and
  `endswith` a tuple ([Text methods](docs/reference/types.md#indexing-slicing-and-methods), roadmap
  1.7.91).
- **Assignment to several targets**, `rows = columns = 100` and `self.x = self.y = 0.0`, for values
  copied by their bits; for a list, an array or a `str`, which Python would share, the error shows
  the lines to write ([Several targets](docs/reference/values-and-references.md#several-targets),
  roadmap 1.7.98).
- `try` with `finally`: the block runs on every way out of its `try`, whether it falls through,
  returns, breaks, continues or fails, as in Python. `return`, `break` and `continue` that would
  leave the block are errors, since they hide the error on its way out ([Cleaning up with
  `finally`](docs/reference/errors.md#cleaning-up-with-finally), roadmap 1.7.96).
- **Sets**: `{1, 2}`, `set()`, `set(words)` and `{len(w) for w in words}`, with `in`, `add`,
  `remove`, `discard`, `update`, `|`, `&`, `-`, `^` and the comparisons. A set keeps the order its
  elements were added in, as a `dict` does ([Sets](docs/reference/collection-types.md#sets), roadmap
  1.7.97).
- A `dict` finds and adds keys faster: 1.2 to 2 times on a large one, and counting words, `counts[w]
  = counts.get(w, 0) + 1`, 5 times, since a key a variable holds is copied only when it is new to
  the `dict` (roadmap 1.13.35).
- Text is made faster: `f"{x:.3f}"` takes a sixth of the time, `text.copy()` two thirds and
  `line.split(",")` three quarters, and a file is read line by line in two thirds of the time.
  `f.read()` holds the text once in memory, where it held it twice (roadmap 1.13.36).
- `text += piece` and `text = text + piece` add to the text where it is, so building a long text in
  a loop takes time in proportion to its length; each addition copied the whole text before. Fifty
  thousand additions take under 1 ms, where they took 1,026
  ([Strings](docs/reference/types.md#strings), roadmap 1.13.37).
- **`__str__` and `__repr__`** of a class say how `print`, `str`, an f-string and `{x!r}` write it,
  as in Python, inside a list, a tuple, a dict or another class too, and its `__format__` what
  `f"{x:.2f}"` writes
  ([reference](docs/reference/structs.md#how-a-class-prints-__str__-and-__repr__), [decision
  0108](docs/decisions/0108-a-class-writes-itself.md), roadmap 4.2.18.22).
- **`lambda`** as an argument of a call, as in Python: `stars.sort(key=lambda star: star[1])`,
  `quad(lambda x: a * x, 0.0, 1.0)`. It is one expression, reads the variables around it without
  copying them, and runs as fast as a named function there. It cannot be kept in a variable yet ([A
  `lambda`](docs/reference/function-types.md#a-lambda), roadmap 1.7.95).
- **`enumerate` of a `dict`, its views, a file or an iterator**, as in `for i, (name, mass) in
  enumerate(masses.items()):` or `for i, row in enumerate(csv.reader(f)):` ([`for`
  loops](docs/reference/syntax.md#enumerate-zip-and-reversed), roadmap 1.7.105).
- `sum` of complex numbers, in a list or from a generator, and of any numbers with a complex start,
  such as `sum(signal)` or `sum(a * b for a, b in pairs)`. It rounds as CPython 3.14 does, which
  keeps the rounding errors of each part and adds them back at the end
  ([Lists](docs/reference/collection-types.md#lists), roadmap 1.7.101).
- **Generic functions compare and order their values.** `==`, `!=`, `in`, `xs.index(x)` and
  `xs.count(x)` work on a value of any type parameter, and `<`, `//`, `%`, `**`, `abs`, `sum`,
  `min`, `max` and `sorted` under `Number`, where each stopped the build before. The bound says what
  the body may do, so `min(a, b)` on an unbounded `T` is an error in the function that names the
  bound to write. A type that lacks a form, such as complex numbers for `max` or a struct with no
  `__eq__` for `==`, is an error at the call, with the form beside it ([What a bound
  allows](docs/reference/generics.md#what-a-bound-allows), roadmap 1.7.32).
- `text.copy()` copies in one step, where it built the text as an f-string does (roadmap 1.13.38).
- The methods of a set that name an operator: `a.union(b)`, `intersection`, `difference`,
  `symmetric_difference`, each with its `_update` form, `issubset` and `issuperset`; and
  `a.isdisjoint(b)`. Each takes one set, so a list is written `a.union(set(xs))`
  ([Sets](docs/reference/collection-types.md#sets), roadmap 1.7.102).
- `s.pop()` takes the newest element out of a set and gives it, at the same cost at any size. Python
  promises no order there ([Sets](docs/reference/collection-types.md#sets), roadmap 1.7.102).
- `text[i]`, `text[i:j]` and `len(text)` take the same time wherever they are in ASCII text, where
  each searched the text from its start: counting the pieces of a sequence of a million letters
  takes 0.36 s, where it took over 10 ([Strings](docs/reference/types.md#strings), roadmap 1.13.39).
- F-strings with a width, a sign, grouping or `.6g`, such as `f"{i:6d}"` and `f"{x:10.3f}"`, take
  half to a third of the time they took, and `f"{n}"` of a whole number makes no temporary text
  (roadmap 1.13.40).
- `c = text[i]` and `c = text[i:j]` with no `.copy()`: each is a new text already, and keeping one
  was an error. Programs that write `text[i].copy()` build as before and no longer make the text
  twice ([Strings](docs/reference/types.md#indexing-slicing-and-methods), roadmap 1.13.41).
- Characters kept from a loop over a text with no `.copy()`: `found.append(c)` in `for c in text:`,
  and `[c for c in text if c.isdigit()]`. An element kept from a list still needs one
  ([Loops](docs/reference/values-and-references.md#loops-over-collections), roadmap 1.7.120).
- `if __name__ == "__main__": main()` may end a file, as in Python ([Source
  files](docs/reference/syntax.md#source-files), roadmap 1.7.121.5).
- **`next(it, default)`**, which gives the default at the end of an iterator, and `next((s.copy()
  for s in stars if s.hot), None)`, the first value that passes a test
  ([Iterators](docs/reference/syntax.md#iterators), roadmap 1.7.109).
- `min`, `max`, `sum`, `any` and `all` take whatever a `for` loop goes over: `max(d.values())`,
  `max(d, key=f)`, `sum(range(n))`, `sum((1, 2, 3))`, `min(text)`. So do `list` and `sorted` of an
  iterator class; `dict(zip(names, values))` makes a `dict`, and `zip(xs, ys, strict=True)` panics
  when the lengths differ ([Lists](docs/reference/collection-types.md#lists), roadmap 1.7.123 and
  1.7.149).
- **A failed `assert` prints the value of its message**, as Python does, where it printed the source
  of the condition and the message: `assert v < 0.0, f"variance {v}"` ends the program with
  `assertion failed: variance 1.25`. The message is computed only when the condition is false. The
  library's own checks give their reason the same way. A message that calls a function that raises,
  or shows a value that has no text yet, is now checked as it is elsewhere ([The message of an
  `assert`](docs/reference/errors.md#the-message-of-an-assert), roadmap 1.7.44).
- `sum` of a list of floats takes about 14% less time, with the same result bit for bit, rounding
  error included ([Everyday built-in functions](docs/reference/built-in-functions.md), roadmap
  1.7.70).
- A `lambda` chooses between overloads that take different functions by what it gives: an `int` for
  `Callable[[int], int]`, a fraction for `Callable[[int], f64]`
  ([Overloads](docs/reference/overloads.md), roadmap 1.7.119).
- `del xs[i]` and `del xs[i:j]` take elements out of a list
  ([Lists](docs/reference/collection-types.md#lists), roadmap 1.7.121.2).
- `repr(x)` is the text `f"{x!r}"` writes, and [`len` of a
  tuple](docs/reference/built-in-functions.md#len-of-a-tuple) is the number of items its type gives
  (roadmap 1.7.121.4).
- `float("nan")`, `float("inf")` and `int("42")`, [a literal that writes a
  number](docs/reference/types.md#indexing-slicing-and-methods), need no `try` and can be `Final`
  constants (roadmap 1.7.121.6).
- `try` takes an `else`, whose block runs when nothing failed
  ([Errors](docs/reference/errors.md#code-for-when-nothing-failed), roadmap 1.7.121.7).
- `match` takes lists apart: `case []:`, `case [x, y]:` and `case ["go", *rest]:` ([Patterns on
  lists](docs/reference/syntax.md#patterns-on-lists), roadmap 1.7.121.8).
- `list`, `sorted`, `min`, `max`, `dict`, `Counter` and the `join` of a `str` take a generator, `",
  ".join(str(n) for n in ns)` ([Generators](docs/reference/built-in-functions.md#generators),
  roadmap 1.7.121.1 and 1.7.133).
- **One `with` opens several files**, `with open(a) as old, open(b, "w") as new:`, as in Python, and
  takes files and context managers together ([Text
  files](docs/reference/files-and-processes.md#text-files), roadmap 1.7.131). A later item may use
  an earlier one, `with open(p) as a, open(a.readline().strip()) as b:` (roadmap 1.7.134).
- `sys.exit` ends its path as `return` does: after `if value is None: sys.exit(1)` the value is not
  `None`, and after `except OSError: sys.exit(1)` what the `try` gave is there. `sys.exit(message)`
  writes the message to standard error and ends with status 1 ([Exit
  status](docs/reference/files-and-processes.md#exit-status), roadmap 1.7.135).
- **A `lambda` may read a variable that holds a function**: `each(xs, lambda x: -f(x))`, where `f`
  is a parameter of the function around it. The call of `f` is direct
  ([reference](docs/reference/function-types.md#a-lambda), roadmap 1.7.136).
- **Complex numbers on a GPU** (roadmap 4.5.2): as elements of a `DeviceArray` and in the loops over
  it, where `+`, `-`, `*`, `/` and `==` give the processor's bits.
- **Short `prange` loops, and library calls on small inputs, no longer pay for waking the other
  cores.** A loop that took one core less than 20 microseconds starts on one core the next time, and
  a loop that had only tiny iterations hands them out several at a time. On four cores `label` of a
  32 by 32 image takes 7 microseconds where it took 51, `fft2` of it 10 where it took 36, and 1,000
  square roots in a `prange` 5 where they took 116, and `affine_transform` of 256 by 256 pixels
  always 2.5 ms where it took 2.5 or 4.1. Results are the same
  ([reference](docs/reference/parallel-loops.md#prange), roadmap 2.48).
- `levels(photo, gamma=1.2, channel="B")` and `curves(photo, points, channel="B")` change one
  channel; `selection.bounds()` gives the box that `image.crop` takes; and `Selection.rectangle` and
  `ellipse` take whole numbers from variables, as in `(60, 20, photo.width - 60, 300)` (roadmap
  4.8.63).
- The [install page](docs/guide/install.md) covers Red Hat Enterprise Linux 9 and its relatives, on
  which the download runs too, and says what to do on an older Linux or an ARM processor (roadmap
  0.8.41, [#3128](https://github.com/Baryon-Lang/Baryon/pull/3128)).
- **`hex(n)`, `bin(n)` and `oct(n)`**, and **`int(text, base)`** for the bases 2 to 36 and 0, with
  Python's answers and errors ([reference](docs/reference/built-in-functions.md#hex-bin-and-oct),
  roadmap 1.7.154).
- [Star targets](docs/reference/collection-types.md#star-targets), `first, *rest = items`, as in
  Python: the star's name takes the items the others leave, as a new list. The value is a list, an
  array of rank 1 or a tuple. A star in a `for` loop or inside other names is not built yet.
- Two dicts join as in Python: `a | b`, `a |= b` and `{**a, "k": 1}`, for values that are copied
  unasked, such as numbers and texts
  ([dictionaries](docs/reference/collection-types.md#dictionaries)).
- Rarer methods of [`str`](docs/reference/types.md#indexing-slicing-and-methods): `expandtabs`,
  `translate` with a table from `str.maketrans`, `istitle`, `isascii` and `isprintable`, and
  `startswith` and `endswith` between two positions.
- **Any item of a tuple, and slices of one.** `names[i % 3]` reads a tuple of one type at a position
  that only the running program knows, and `a.shape[1:]`, `t[:-1]` and `t[::-1]` give a new tuple,
  as in Python. Both passed `baryon check` and then stopped the build ([Positions and
  slices](docs/reference/collection-types.md#positions-and-slices),
  [#3357](https://github.com/Baryon-Lang/Baryon/issues/3357), found by Claude, roadmap 1.9.2257).

### Python's modules

- **Regular expressions**: the [`re`](docs/reference/regular-expressions.md) module with Python's
  names, patterns and matches, written in Baryon. A pattern that breaks the rules stops the program
  with Python's message, and `re.try_compile` raises instead, for a pattern that a user types.
  `m[1]` and `m["name"]` give plain text, and stop the program for a group that matched nothing. No
  pattern without a backreference takes a time that doubles with each letter (roadmap 3.26).
- **`time.sleep(seconds)`**, and the everyday functions of **`os.path`**: `join`, `split`,
  `splitext`, `basename`, `dirname`, `normpath`, `abspath`, `isabs`, `expanduser`, `exists`,
  `isfile` and `isdir`, each taking a `str` or a `Path`
  ([`os.path`](docs/reference/files-and-processes.md#ospath), roadmap 1.7.92).
- **`csv.reader` and `csv.DictReader`**, with Python's quoting, over a file or a list of lines, and
  **`next(rows)`** and **comprehensions over iterators**, `[row for row in rows]`. `text.split(",")`
  and every other `split` at one character searches up to five times faster ([Rows as
  text](docs/reference/csv-files.md#rows-as-text-the-csv-module), roadmap 1.7.93).
- **`collections.Counter`**, with `most_common`, `update`, `subtract`, `total`, `+`, `-` and a count
  of 0 for a value never seen. For it, a type parameter bounded by `Hashable` may be the key of a
  `dict`, and `counts: Counter[str] = Counter()`, a call with no arguments of any generic struct,
  takes the type arguments of the type it is stored as
  ([Counting](docs/reference/collection-types.md#counting-with-counter), roadmap 1.7.94).
- `re` finds a pattern that starts with plain text faster, since it looks for that text first
  (roadmap 3.26.1).
- **`Path.glob` and `Path.mkdir`**, as in `Path("raw").glob("*.fits")` and `out.mkdir(parents=True,
  exist_ok=True)`, and `sorted` and slices of a list of paths. `glob` gives its paths sorted, where
  Python gives the system's order ([Finding
  files](docs/reference/files-and-processes.md#finding-files-by-a-pattern), roadmap 1.7.107).
- **`Path.with_name`, `Path.with_stem` and `Path.with_suffix`**, as in
  `Path("m31.fits").with_suffix(".png")`, with Python's `ValueError`s
  ([Paths](docs/reference/files-and-processes.md#paths-and-directories), roadmap 1.7.128).
- **`csv.writer` and `csv.DictWriter`**, whose files are Python's byte for byte. A row written in
  the call mixes types, `rows.writerow([name, 1.5, None])`. `open` takes `newline=""`, which reads
  line ends as they are ([Writing rows](docs/reference/csv-files.md#writing-rows), roadmap 1.7.110).
- **`itertools`**, with Python's names and answers: `combinations`, `permutations`, `product`,
  `pairwise`, `accumulate`, `groupby`, `chain`, `zip_longest` and eleven more ([Python's everyday
  modules](docs/reference/python-modules.md#itertools), roadmap 1.7.111).
- **`collections.defaultdict` and `collections.deque`**, with Python's names:
  `groups[kind].append(name)` with no `if`, and a queue that takes from its front at no cost
  ([Grouping](docs/reference/collection-types.md#grouping-with-defaultdict), roadmap 1.7.112).
- **`string`**: `ascii_letters`, `digits`, `punctuation` and Python's other named sets of
  characters, and `capwords` ([`string`](docs/reference/python-modules.md#string), roadmap 1.7.114).
- **`functools.reduce`**, with and without `initial`
  ([`functools`](docs/reference/python-modules.md#functools), roadmap 1.7.116).
- **Whole numbers in `math`**: `gcd`, `lcm`, `factorial`, `comb`, `perm`, `isqrt` and `prod`, exact
  or a panic past 64 bits ([Whole numbers](docs/reference/array-functions.md#whole-numbers), roadmap
  1.7.122).
- **`shutil`**: `copy`, `copy2`, `copyfile`, `copytree`, `move` and `rmtree`, and `os.rmdir`
  ([`shutil`](docs/reference/python-modules.md#shutil), roadmap 1.7.117).
- **`print(counter)`** gives Python's text, `Counter({'a': 3, 'b': 1})`, and a `Counter` is made
  from a `dict` and combined with `&` and `|`; a `deque` prints as Python's too
  ([Counting](docs/reference/collection-types.md#counting-with-counter), roadmap 1.7.108).
- **`statistics`**, with Python's names and Python's digits: `mean`, `median`, `stdev`, `quantiles`,
  `linear_regression` and thirteen more, for a list
  ([`statistics`](docs/reference/python-modules.md#statistics), roadmap 1.7.113).
- **`textwrap`**: `wrap`, `fill`, `shorten`, `dedent`, `indent` and `TextWrapper`, with Python's
  options and line breaks ([`textwrap`](docs/reference/python-modules.md#textwrap), roadmap
  1.7.115).
- **`datetime`**: `date`, `time`, `datetime`, `timedelta` and `timezone`, read and written in any
  form, with Python's results ([Dates and times](docs/reference/datetime.md), roadmap 1.7.118).
- **`glob` and `fnmatch`**: `glob`, `iglob` and `escape`, with `recursive=True` for `**`, and
  `fnmatch`, `fnmatchcase` and `filter` ([`glob` and
  `fnmatch`](docs/reference/python-modules.md#glob-and-fnmatch), roadmap 1.7.127).
- **Python's random numbers.** `rng = random.Random(42)` draws what Python's draws for that seed:
  `randint`, `choice`, `shuffle`, `sample`, `gauss` and the rest
  ([Random](docs/reference/random-numbers.md#random), roadmap 1.7.124).
- **`heapq`** and **`bisect`**, with Python's names and answers, for numbers, texts, tuples and
  structs with `__lt__` ([Python's everyday modules](docs/reference/python-modules.md#heapq),
  roadmap 1.7.132).
- **`os.walk`**, `os.replace` and `os.unlink`; `Path.rename`, `replace`, `unlink`, `touch`, `rglob`,
  `joinpath`, `relative_to`, `is_absolute`, `read_bytes` and `write_bytes`
  ([reference](docs/reference/files-and-processes.md#paths-and-directories), roadmap 1.7.132).
- **`subprocess.check_output`**, `check_call`, `check_returncode` and `CalledProcessError`
  ([reference](docs/reference/subprocess.md#a-program-that-must-succeed), roadmap 1.7.132).
- **`hashlib.md5`**, with Python's name and digests, for finding equal files and not for security,
  and `sha256` and `sha1` use the processor's own instructions where it has them, several times as
  fast; `sha512` takes half the time ([reference](docs/reference/hashlib.md), roadmap 1.7.138 and
  1.7.146).
- **`defaultdict[str, list[int]](list)`** with its types written in the call, and
  `defaultdict(set)`; before, the first passed `baryon check` and stopped at the build. The errors
  for `d.setdefault(k, []).append(x)` and `" ".join("ABC")` say what to write, and
  `datetime.fromisoformat` takes a sixth of the time, less than Python's (roadmap 1.7.141 and
  1.7.145).
- **`argparse.parse_args(Options, args)`** reads a list of arguments instead of the command line, as
  Python's does, so a tool can have several commands ([Command-line
  tools](docs/reference/command-line-tools.md), roadmap 1.7.142).
- **`float(x)`, `int(x)` and `bool(x)` of a class** call its `__float__`, `__int__` or `__bool__`,
  as in Python ([classes](docs/reference/class-indexing.md), roadmap 3.29.4).
- **[`json`](docs/reference/json.md)**, with Python's names. `json.loads(text)` gives a value to
  read as in Python, `float(data["bands"][0]["mag"])`, and `json.loads(text, list[Star])` reads
  straight into a program's own structs, checked as it reads. `json.dumps` writes any mix of dicts,
  lists, numbers and structs, byte for byte as Python does. 200,000 records are read in 0.23 s,
  where Python takes 0.56 (roadmap 3.29.4).
- **`shutil.copytree(..., ignore=...)` and `shutil.rmtree(path, ignore_errors=True)`**, as in
  Python: leave files out of a copy, and remove a folder that may not be there
  ([`shutil`](docs/reference/python-modules.md#shutil), roadmap 1.9.2245).
- **The rest of `math`**: `frexp`, `ldexp`, `modf`, `ulp`, `nextafter`, `remainder`, `dist`,
  `sumprod`, and `hypot` of three or four numbers, with the bits Python gives ([parts of a
  float](docs/reference/array-functions.md#parts-of-a-float), roadmap 1.7.151).
- **`cmath`**, Python's maths for complex numbers: `sqrt(-1)`, `exp`, `log`, `phase`, `polar`,
  `rect`, and the trigonometric and hyperbolic functions with their inverses
  ([`cmath`](docs/reference/python-modules.md#cmath), roadmap 1.7.152).
- **`tempfile.mkdtemp`, `gettempdir` and `gettempprefix`**: a folder of its own for a program's
  temporary files, which no other user can enter
  ([`tempfile`](docs/reference/python-modules.md#tempfile), roadmap 1.7.157).
- **`Path.parts`, `parents`, `suffixes`, `walk`, `absolute`, `expanduser`, `is_relative_to`, `rmdir`
  and `as_posix`**, as in Python's `pathlib` ([Paths and
  directories](docs/reference/files-and-processes.md#paths-and-directories), roadmap 1.7.158).
- **`Path.cwd()`, `Path.home()`, `Path.match`, `Path("runs", name, "out.csv")` and
  `glob.glob(pattern, root_dir=folder)`**, as in Python ([Paths and
  directories](docs/reference/files-and-processes.md#paths-and-directories), roadmap 1.7.160).
- Small names of [`os` and `sys`](docs/reference/files-and-processes.md#facts-of-the-system),
  [`os.path`](docs/reference/files-and-processes.md#ospath) and
  [`time`](docs/reference/time.md#dates-and-their-text): `os.path.getmtime`, `getatime`, `getctime`,
  `islink`, `relpath`, `commonpath` and `commonprefix`; `os.cpu_count`, `getpid`, `name`, `sep` and
  the other separators; `sys.platform`, `maxsize` and `byteorder`; `time.time_ns`,
  `perf_counter_ns`, `monotonic_ns`, `localtime`, `gmtime`, `mktime`, `strftime`, `ctime` and
  `asctime`.
- **`shlex`, `calendar`, `html` and `colorsys`** (roadmap 1.7.161): a command split into words and
  quoted as a shell reads it, months and years printed as calendars, `escape` for a page of HTML,
  and colours between RGB, HSV, HLS and YIQ, with Python's names and answers ([Python's everyday
  modules](docs/reference/python-modules.md#shlex)).
- **`urllib.parse`** (roadmap 1.7.162): `quote`, `unquote`, `urlencode`, `parse_qs` and more, text
  written into a web address and read out of one, with Python's names and answers ([Python's
  everyday modules](docs/reference/python-modules.md#urllibparse)).
- [`statistics.NormalDist`](docs/reference/python-modules.md#normaldist), the normal distribution as
  a value: `pdf`, `cdf`, `inv_cdf`, `quantiles`, `overlap`, `zscore`, `from_samples`, `samples` with
  a seed, and `+`, `-`, `*` and `/`.
- **`io.StringIO`, a text file in memory.** `write`, `read`, `readline`, `readlines`, `getvalue`,
  `seek`, `tell` and `truncate` with Python's names, and `for line in memory:`. Writing and reading
  a million short lines takes as long as in Python ([the `io`
  module](docs/reference/python-modules.md#io), roadmap 1.7.163).
- **`path.open(mode)`** on a `Path`, for `open(path, mode)`: `with path.open("w") as out:` ([Text
  files](docs/reference/files-and-processes.md#text-files), roadmap 1.7.164).

### Arrays

- Faster: `Array.sort`, `Array.unique` and `argsort` in a generic function, with the same results. A
  million `f64`s sort in 49 ms on one core and 19 on four, where they took 117, and a million small
  `i64`s in 9, where they took 85. `argsort` of a short array is faster too, five floats in a third
  of the time ([Sorting](docs/reference/array-order.md#sorting), roadmap 1.14.43).
- Faster: `log`, `log2` and `log10` of an array or in a loop run eight at a time in a release build,
  as `exp` does, with the same bits: 2.2 nanoseconds a number instead of 4.4 on a 2.3 GHz Xeon. The
  magnitudes of a million fluxes, `-2.5 * log10(flux) + 25.0`, take 2.6 ms, where they took 4.9 ([In
  loops](docs/reference/array-functions.md#in-loops), roadmap 1.13.44).
- **`@` of a large matrix and a vector runs on every core**, with the same bits: 3000 × 3000 `f64`s
  take 1.3 ms on four cores, where they took 5.1 ([The matrix
  product](docs/reference/array-methods.md#the-matrix-product), roadmap 3.10.19).
- Faster: `Array.sort` and `argsort` of `f64`s and `i64`s go by the bits of the numbers, with the
  same results. Four million random `f64`s sort in 0.10 seconds on one core and 0.04 on four, where
  they took 0.23 and 0.09, and `argsort` takes 0.16 on one, where it took 0.21. Numbers of very
  different sizes no longer take longer: 0.15 seconds where they took 0.58. A thousand numbers that
  rise or fall already take a third of the time of a thousand in no order
  ([Sorting](docs/reference/array-order.md#sorting), roadmap 1.14.45 and 1.14.51).
- **`math.exp` and `math.sin` of an `f64` in a loop on a GPU**, with the bits the processor gives
  ([Exactness](docs/reference/gpu.md#exactness), roadmap 4.5.8), and tables of constants in `Fixed`
  arrays stored once on the card instead of in every iteration.
- Faster: `a.sum()` and `a.dot(b)` of floats, with the same bits: a thousand `f64`s add up in 0.15
  microseconds on a 2.3 GHz Xeon, where they took 0.25, and their dot product takes 0.26, where it
  took 0.48. `mean`, `var` and `std` gain with them, and the sum of a short vector, such as a
  position, or the dot product of two takes 4 nanoseconds, where they took 5 and 6 ([The order `sum`
  adds in](docs/reference/array-methods.md#the-order-sum-adds-in), roadmap 2.54, 2.56).
- **`@` of a matrix and a vector, on either side, is up to twice as fast**, with the same bits: it
  reads four rows of the matrix together, and a large `v @ m` runs on every core as `m @ v` does
  ([The matrix product](docs/reference/array-methods.md#the-matrix-product), roadmap 3.10.23).
- `Array.zeros(image.shape)`, and `ones` and `fill`, take a shape held in a tuple ([Creating
  arrays](docs/reference/arrays.md#creating-arrays), roadmap 1.7.48).
- Faster: `Array.fromfile` reads a file of more than 4 MiB on every core, 0.05 s for 424 MB where it
  took 0.15 s (roadmap 3.14.4.5).
- **`Array.polyfit(x, y, deg)`** and **`Array.polyval(p, x)`**, NumPy's: the least-squares
  polynomial through measured points, with weights, and its values ([Fitting a
  polynomial](docs/reference/array-functions.md#fitting-a-polynomial), roadmap 3.20.8).
- **Grids of coordinates**: `y, x = Array.indices(image.shape, f64)` and `Array.meshgrid(x, y)`, as
  NumPy's, and `Array.interp` at one number ([Grids of
  coordinates](docs/reference/array-ranges.md#grids-of-coordinates), roadmap 4.7.52).
- **`Array.sort(a)`, `a.sort()`, `Array.flip`, `Array.searchsorted` and `Array.unique`**, the last
  with `return_index=`, `return_inverse=` and `return_counts=`, as in NumPy ([Sorting, searching and
  distinct elements](docs/reference/array-order.md), roadmap 1.14.29).
- A rank-1 array unpacks into names, `x, y = centroid_com(data)` or `x, y = positions[0, :]`, and
  `reshape` takes a shape held in a tuple, `noise.reshape(data.shape)`
  ([Arrays](docs/reference/arrays.md#transpose-and-reshape), roadmap 1.7.100).
- **`a.ndim`, `a.flatten()`, `a.transpose()`, `Array.vstack` and `Array.hstack`**, and
  `Array.concatenate((a, b))` with a tuple, as in NumPy ([Transpose and
  reshape](docs/reference/arrays.md#transpose-and-reshape), [Joining
  arrays](docs/reference/array-ranges.md#joining-arrays), roadmap 1.14.30).
- **`argmax` and `argmin` of images**, whole or with `axis=`, `Array.unravel_index` for the row and
  the column, and `Array.where(condition, x, y)`, with NumPy's results
  ([positions](docs/reference/array-methods.md#positions-in-an-image),
  [choosing](docs/reference/array-methods.md#choosing-between-two-arrays), roadmap 4.2.18.21).
- **NumPy's random numbers.** `from random import default_rng` makes a generator that draws, for a
  seed, what NumPy's `np.random.default_rng(seed)` draws, bit for bit: `random`, `uniform`,
  `normal`, `exponential`, `poisson`, `integers`, `permutation`, `shuffle` and `choice`, one at a
  time or as arrays with `size=` ([Random numbers](docs/reference/random-numbers.md), roadmap
  1.14.31).
- `tobytes`, `Array.frombuffer`, `tofile` and `Array.fromfile` work in a function generic over
  `Number` or `Float`.
- **`a.reshape(3, -1)`** works out the length written as `-1` from the others, as in NumPy
  ([Transpose and reshape](docs/reference/arrays.md#transpose-and-reshape), roadmap 1.14.34).
- Set elements of an array of text: `names[names == "?"] = "unknown"`, `names[1:3] = "x"` or
  `names[mask] = other[mask]`, one element, `names[0] = "x"`, and `None` where the array may hold it
  ([Arrays of text](docs/reference/text-arrays.md#setting-elements), roadmap 3.24.3 and 3.24.7).
- **A parallel loop writes the elements of an array with a unit**, `total[i] = apart[i]`, which was
  refused as if every iteration wrote one element (roadmap 3.35.5).
- **`a = Array.arange(15).reshape(3, 5)`** keeps a newly made array in its new shape, with no
  `.copy()` and nothing copied; an array that has a name still needs one, and the error says why
  ([Keeping a new array in another
  shape](docs/reference/arrays.md#keeping-a-new-array-in-another-shape), decision 0074, roadmap
  1.14.35).
- **More of NumPy's quickstart**: `cumsum` and `cumprod` of a matrix, whole or with `axis=`;
  `median` of a matrix, whole or with `axis=`; `Array.column_stack`; and `Array((a, b))` of arrays,
  `Array((2, 3, 4))` and `Array([(1.5, 2), (3, 4)])` of tuples ([Along an
  axis](docs/reference/array-methods.md#running-totals-along-an-axis), [From nested
  lists](docs/reference/arrays.md#from-nested-lists), roadmap 1.14.32).
- `mask.any(axis=0)` and `mask.all(axis=1)`, along one axis or a tuple of them, with `keepdims=`,
  for arrays of any rank, as in NumPy
  ([reference](docs/reference/array-methods.md#reductions-along-an-axis), roadmap 1.14.37).
- `Array.flip` takes an array of rank 3: `Array.flip(photo, axis=1)` mirrors a colour image
  ([reference](docs/reference/array-order.md#reversing), roadmap 1.14.38).
- `@` in a function with a `[T: Float]` parameter, between arrays of that type
  ([Generics](docs/reference/generics.md#generics), roadmap 3.10.16).
- `a.argmax()` and `a.argmin()` of a long array of floats are three times faster, as fast as
  NumPy's: 1.1 ms for four million numbers in random order (roadmap 1.14.27).
- `a.max()` and `a.min()` of a long array of floats are up to eight times faster, and of `int`s
  twice, with the same results: four million `f64`s take 1.3 ms, where they took 10.5, and as many
  `int`s 1.6, where they took 3.5 ([Array methods](docs/reference/array-methods.md), roadmap
  1.14.28).
- `abs(a - b).max()`, and any `min` or `max` of a whole-array expression of numbers, no longer
  stores the expression: `abs(a).max()` of four million `f64`s takes 4 ms, where it took 25, and
  `abs(a - b).max()` of 100 a quarter of the time, with the same results ([Array
  methods](docs/reference/array-methods.md), roadmap 3.9.2).
- **`Array.zeros` costs no pass over its memory.** One core wrote every zero before a loop could
  write the real values; now the operating system hands out memory that holds zeros. A new array of
  24 million numbers filled by a `prange` loop on four cores takes 0.024 s where it took 0.041
  ([Creating arrays](docs/reference/arrays.md#creating-arrays), roadmap 1.13.33).
- `x.copy()` of an array of two or more dimensions held in a field or a parameter is faster: a
  24-megapixel photograph takes 0.023 s, where it took 0.080 s, and a part cut out of it 0.014 s,
  where it took 0.051 s (roadmap 2.29).
- Faster work on large arrays and FITS headers, with the same results. On Linux an array of 4 MiB or
  more asks for 2 MiB memory pages, as NumPy's do, unless it has more than 32 MiB and a large power
  of two divides its size ([Layout](docs/reference/arrays.md#layout), roadmap 2.27 and 2.46), and
  large arrays start at different distances from a page's edge. Adding up the columns of a 4000 by
  4000 array takes 38 ms instead of 139. On a 2048 by 2048 image `SqrtStretch` takes 27 ms instead
  of 34 and `centroid_com` 36 instead of 47. Setting 1,000 keywords of a FITS header takes 0.22 s
  instead of 1.06 s (roadmap 4.2.14.10).
- `median`, `quantile` and `percentile` of 2,500 elements or more read the array twice where it
  lies, on every core, and copy only the few elements near the one wanted: a million elements take
  1.5 ms on one core and 0.9 on four, where they took 9. The results are the same. For a 2048 by
  2048 image on one core, `sigma_clipped_stats` takes 0.12 s, where it took 0.41, `mad_std` 0.04 s
  from 0.12 and `biweight_location` 0.06 s from 0.22
  ([`median`](docs/reference/statistics.md#median), roadmap 4.2.9.8).
- **`@` of two `f32` or `f64` matrices is 4 to 22 times faster**, with the same bits as before: in
  cache blocks, in the widest vector registers of the processor it runs on, and on every core. Two
  1000 × 1000 matrices take 45 ms on one core and 13 ms on four, from 277 ms ([The matrix
  product](docs/reference/array-methods.md#the-matrix-product), roadmap 3.10.15).
- Faster on Linux: arithmetic, copies and image steps that make a new 2048 by 2048 or 4096 by 4096
  array each time. The memory of a freed array of 32 MiB or more whose size 1 MiB divides, 256 MiB
  at most, serves the next array of its size, where the system had to find and clear thousands of
  small pages. On one core a copy of a 2048 by 2048 array takes 2.5 ms instead of 10, and 300 radial
  profiles of such an image 2.9 s instead of 4.6 ([Layout](docs/reference/arrays.md#layout), roadmap
  2.33).
- `c.T` and `c.transpose(1, 2, 0)` of arrays of three and more dimensions, as in NumPy: views with
  the axes the other way round or in the order you write, without a copy.
- `c.cumsum()` and `c.cumprod()` of arrays of three dimensions, whole or with `axis=`, as in NumPy.
- **NumPy's `.npz` archives**: `Array.savez("run.npz", x=x, y=y)` and `Array.savez_compressed` write
  several arrays into one file, and `Array.load("run.npz")["x"]` reads one of them. NumPy reads the
  files Baryon writes and the other way round ([`.npz`
  archives](docs/reference/data-files.md#npz-archives), roadmap 1.9.2200).
- **`m[0]` is the first row of a matrix, and `c[0]` the first image of a stack**, as in NumPy: the
  dimensions a subscript leaves out are read whole, `m[1:3]` and `x[None]` included. They are views,
  so nothing is copied, `m[0] = 7.0` writes the row, and keeping one needs `.copy()`. `m[i][j]`
  compiles to the same code as `m[i, j]` ([Indexing](docs/reference/arrays.md#indexing), roadmap
  1.14.39).
- `Array.loadtxt(path, usecols=(0, 2))` reads some of a file's columns, past columns of text, and
  `usecols=1` gives that column as a rank-1 array. `Array.savetxt(path, x, fmt="%.3f")` chooses how
  the numbers are written, with one `%` format or one for each column. Both do what NumPy does
  ([Text tables](docs/reference/data-files.md#text-tables), roadmap 1.14.48).
- **More of NumPy's functions, through `Array`**: `eye`, `identity`, `zeros_like`, `ones_like`,
  `full_like`, `diag`, `fill_diagonal`, `trace`, `triu`, `tril`, `outer`, `kron`, `tile`, `repeat`,
  `roll`, `gradient`, `bincount`, `ptp`, `isclose`, `allclose`, `sign`, `sinc`, `angle` and `roots`,
  with NumPy's results; `Array.polyfit(x, y, deg, cov=True)`; and `(a > 0.0).mean()` ([NumPy's
  functions of arrays](docs/reference/numpy-functions.md), roadmap 1.14.47).
- `Array.eye`, `identity`, `zeros_like` and `ones_like` make arrays of `bool`, `Array.sign` takes
  every integer type, and `Array.tile` with a negative count is an error, as in NumPy ([NumPy's
  functions of arrays](docs/reference/numpy-functions.md), roadmap 1.14.52).
- `Array.zeros` of less than 2.5 MiB writes its zeros at once again, so that the threads of a
  `prange` loop do not wait for each other to get its pages: finding and measuring the sources of a
  512 by 512 image takes 0.040 s on four cores, 0.050 in 0.5.0 (roadmap 2.49).
- Faster on Linux: loops that make arrays of 32 KiB to 2.5 MiB on each pass. A new array gets the
  memory of a freed one, where the system often had to find and clear its pages again. `b = a +
  1.0`, `c = b * a` and `d = c - b` together take 0.4 of the time for 100 by 100 numbers, a third
  for 300 by 300 and two thirds for 500 by 500, and a list that grows to 200,000 numbers takes a
  third. Memory that no array uses goes back to the system when arrays take 64 MiB less than they
  once did ([Layout](docs/reference/arrays.md#layout), roadmap 2.51).
- `Array([1, 2.5])` holds floats, as in NumPy: a whole number written before a float used to be an
  error, though `Array([2.5, 1])` worked. Rows mix too, `Array([[1, 2.5], [3, 4]])`. A whole number
  that no `f64` holds exactly stays an error there, and so does a plain list `[1, 2.5]` ([From
  nested lists](docs/reference/arrays.md#from-nested-lists), roadmap 1.14.59).
- `Array.zeros` of more than 32 MiB whose size 1 MiB divides, as one of 4096 by 4096 numbers, has
  its memory cleared when it is made, on every core, so that a `prange` loop that adds into it,
  `result[i, j] += x`, does not wait for the system: 0.020 s on four cores, 0.042 in 0.5.0
  ([Layout](docs/reference/arrays.md#layout), roadmap 2.58).
- Smaller arrays from `Array.zeros` too, of 2.5 MiB or more: the first `prange` loop that adds into
  one takes 0.5 ms for 640 by 640 numbers on four cores, 0.8 in 0.5.0, and 4.9 for 2048 by 2048, 8.9
  in 0.5.0. The same holds on a Linux that is set to give no large pages (roadmap 2.59).
- `a.copy()` of more than about 100 MB, as of an 8192 by 8192 array of `f64`, is as fast as in
  0.5.0: 0.15 s where it took 0.22 since that change (roadmap 2.60).
- Faster: `a.sum()` of arrays of `i8`, `u8`, `i16` and `u16`, from about 100 elements on, with the
  same results: 8 million `i16`s take 0.7 ms on one core, where they took 3 to 8 ([Sums of
  integers](docs/reference/array-methods.md#sums-of-integers), roadmap 3.13.54).
- Faster: `a.astype(f64)` inside a longer expression or straight before a reduction, as in
  `mask.astype(f64).sum()`, stores no array, and `a.min()` and `a.max()` of floats end at the first
  NaN ([Converting elements](docs/reference/array-ranges.md#converting-elements), roadmap 3.13.54).
- **NumPy's `maximum`, `isin`, `convolve` and ten more, through `Array`**: `maximum`, `minimum`,
  `fmax`, `fmin`, `nan_to_num`, `isin`, `intersect1d`, `union1d`, `setdiff1d`, `setxor1d`,
  `digitize`, `convolve` and `correlate`, with NumPy's results ([NumPy's functions of
  arrays](docs/reference/numpy-functions.md), roadmap 1.14.63).
- **`Array.pad`, `Array.diff(a, n, axis)` and more of NumPy's arguments**: `roll` along two axes,
  `repeat` with a count for each element, `repeat` and `tile` of matrices, and `polyder`, `polyint`,
  `polyadd`, `polysub` and `polymul` ([NumPy's functions of
  arrays](docs/reference/numpy-functions.md), roadmap 1.14.64).
- **`Array.append`, `insert`, `delete`, `argwhere`, `cross`, `unwrap` and more of NumPy**:
  `count_nonzero`, `flatnonzero`, `array_equal` and `geomspace` too ([NumPy's functions of
  arrays](docs/reference/numpy-functions.md), roadmap 1.14.65).
- **`Array.split`, `hsplit`, `vsplit`, `array_split`, `rot90`, `tri`, `vander` and more of NumPy**:
  `ravel_multi_index`, `poly`, `polydiv`, and the windows `hanning`, `hamming`, `blackman`,
  `bartlett` and `kaiser`; `append`, `insert` and `delete` take a list too ([NumPy's functions of
  arrays](docs/reference/numpy-functions.md), roadmap 1.14.66).

### Tables

- A debug build of a program that uses tables compiles up to a sixth faster: the loops of the
  library's tables are written once less, for a speed that mostly a release build can use. All other
  functions run as fast as they did, and `groupby` and `sort` 5% slower in a debug build (roadmap
  2.52).
- Faster: `df.sum()`, `df.mean()` and the other reductions of a whole `DataFrame`, for its columns
  of numbers that may hold `None`. The sum of 8 million `f64 | None` takes 30 ms on four cores,
  where it took 160 and pandas takes 28, and a table of 100 rows adds up in less than half the time.
  The bits are the same, but for the median of an odd number of values whose middle one is above 9 ×
  10³⁰⁷, which was infinite and is that value now ([Reducing every
  column](docs/reference/dataframe-operations.md#reducing-every-column), roadmap 3.13.53).
- Faster: `groupby` by a key of which many values are different, in tables of up to 200,000 rows,
  with the same results. By whole numbers past 2⁵³, such as Gaia's source ids, larger tables gain
  too: with 300,000 rows of 150,000 ids in order, a `mean` takes 11 ms on one core, from 23 (roadmap
  3.13.59). In 100,000 rows with 20,000 different floats a `mean` takes 2.8 ms on one core, from
  4.2, and a `first` 2.3, from 3.9. `drop_duplicates` takes 1.9 ms there, from 2.9, and `unique`
  0.9, from 2.3; a `unique` of a million floats, 200,000 of them different, takes 17 ms, from 47
  ([Grouping](docs/reference/dataframe-operations.md#grouping), roadmap 3.13.56 and 3.13.58).
- `groupby` by one column of whole numbers, text or `bool`s runs on every core and does not sort the
  rows when each reduction is a sum of floats or a mean: 10 million rows in 1,000 groups take 0.035
  s on 4 cores and 0.15 s on one, where they took 0.29 s, with the same digits on any number of
  cores (roadmap 3.13.28).
- The sum or mean of a group whose running total passes the largest `f64` on the way and comes back
  is the exact sum, where it was infinite (roadmap 3.13.28).
- `size`, `count`, `min`, `max`, `first`, `last`, `var`, `std` and the sum of whole numbers by one
  such column do not sort the rows either: the `max` of 10 million rows takes 0.02 s on 4 cores and
  0.09 s on one, where it took 0.31 s, and the `std` 0.07 s and 0.20 s, where it took 0.37 s, with
  the same digits (roadmap 3.13.31).
- Faster: `DataFrame.read_csv` reads a file of 128 KiB or more on every core, with the same values
  and the same errors. Ten million rows, 424 MB, take 0.42 s on 4 cores where they took 2.37 s, and
  pandas 3.1 takes 0.28 s. Floats of seventeen digits are read several times as fast. A file under
  128 KiB takes about the same time: up to 5 microseconds more for short decimals, less for long
  ones. A million orders of eight columns, three of them of text, take 0.12 s
  ([Cost](docs/reference/csv-files.md#cost), roadmap 3.14.4.5, 3.14.8 and 3.14.11).
- `df.sort_values` by a column of floats takes less time for tables of 65,537 to 100,000 rows, which
  were sorted in two pieces for no gain ([Sorting](docs/reference/dataframe-operations.md#sorting),
  roadmap 3.13.34).
- `median` and `nunique` in `groupby` use every core and no longer sort the column: for 10 million
  rows in 1,000 groups on 4 cores a `median` takes 0.08 s, from 0.23, and a `nunique` of floats 0.07
  s, from 1.4 ([Grouping](docs/reference/dataframe-operations.md#grouping), roadmap 3.13.33).
- **`df.mean()`, `sum`, `min`, `max`, `count`, `var`, `std`, `median` and `nunique`** reduce every
  column of a frame, with pandas's numbers, to a frame of one row ([Reducing every
  column](docs/reference/dataframe-operations.md#reducing-every-column)), and
  `df[df["name"].isin(["a", "b"])]` keeps the rows whose value is in a list ([Choosing
  rows](docs/reference/dataframes.md#choosing-rows), roadmap 3.13.35).
- **`DataFrame({"a": [1, 2], "b": "x"})`** takes lists and one value for every row as columns, as
  pandas does, beside arrays, and so does `df.assign(c=[3, 4])` ([Building a
  frame](docs/reference/dataframes.md#building-a-frame), roadmap 3.13.36).
- **`DataFrame.read_csv(path, columns={"date": "date.utc"})`** reads a column whose name in the file
  cannot be a field's, such as `date.utc`, `B-V` or `Total (kg)`, into the field named
  ([Keywords](docs/reference/csv-files.md#keywords), roadmap 3.13.39).
- **`df.melt(id_vars=, value_vars=, var_name=, value_name=)`** turns columns into rows, and
  **`df.groupby(k).head(n)`** and `tail(n)` keep the first and last rows of each group, as in
  pandas. `pivot` and `pivot_table` are errors that write out the grouping with the same numbers
  ([Turning columns into rows](docs/reference/dataframe-operations.md#turning-columns-into-rows),
  roadmap 3.13.39).
- `groupby`, `sort_values`, `merge` and `drop_duplicates` by a column of text that repeats, such as
  names, sort only its distinct texts: for 300,000 rows with 200 names a `mean` by name takes 6 ms,
  from 53, and a sort by name 28 ms, from 76
  ([Sorting](docs/reference/dataframe-operations.md#sorting), roadmap 3.13.37).
- **`names.str.lower()`** and pandas's other names for work on a whole column of text: `upper`,
  `strip`, `replace`, `contains`, `startswith`, `len`, `split(",").str.get(0)` and more, missing
  values included. `df["sex"].replace({"male": "M"})` replaces whole elements, of numbers too ([Work
  on every element](docs/reference/text-arrays.md#work-on-every-element), roadmap 3.13.39).
- **`concat` of frames with other columns**: `join="outer"` keeps every column, with `None` where a
  frame lacks one, `join="inner"` keeps the columns all have, and `axis=1` puts frames side by side.
  A left, right or outer join of a frame with units works, and leaves NaN ([Stacking
  frames](docs/reference/dataframe-operations.md#stacking-frames-with-other-columns), roadmap
  4.2.6.20).
- **`df.take(rows)`, `df.round(decimals)`, `df.equals(other)` and `df.to_string()`**: rows by
  position, numbers rounded, two frames compared, and the text of a whole frame. The new page
  [Coming from AstroPy's tables](docs/guide/astropy-tables.md) follows AstroPy's guide to data
  tables section by section (roadmap 4.2.6.21).
- **`df.info()`** prints each column of a frame, its type and how many of its values are there, as
  pandas does ([`info`](docs/reference/dataframes.md#info)), and columns of text or with missing
  values have `shape`, `size` and `ndim` (roadmap 3.13.39).
- **A wide `DataFrame` prints the columns pandas 3 prints**, leaving room for the `...`: some were
  one pair of columns wider than 80 characters. The note on `merge` without `on=` names only columns
  that can be keys.
- `count`, `sum`, `mean`, `var` and `std` of a column that may hold `None` are faster, with the same
  results: a million rows on four cores count in 0.08 ms, from 0.60, and add up in 1.0 ms, from 1.7;
  a column with no gap adds up four times as fast or more, and one of 16 rows with a gap more than
  twice as fast ([Missing values](docs/reference/missing-values.md#reductions-skip-none), roadmap
  3.13.41).
- Faster: `argsort` and `sort_values` of many floats run on every core, 4 million `f64` in 0.13
  seconds where they took 0.22 and `f32` in 0.15 where they took 0.56, and short integers are
  counted as `i64` are. `unique` and `nunique` of whole numbers close together, and a `merge` by one
  such column, need no sort: 4 million in 7 ms, from 111. Nor do `unique` and `nunique` of numbers
  with up to 65,536 distinct values: 35 ms, from 258. The results are the same ([Array
  methods](docs/reference/array-methods.md#sorting-positions), roadmap 3.13.26).
- `left.merge(right, on=key)` with one key of numbers is about five times as fast, inner, left or
  right: 10,000,000 rows join 1,000 in 0.14 s on 4 cores, where it took 0.83 s. The rows and their
  order are the same ([Joining](docs/reference/dataframe-operations.md#joining), roadmap 3.13.27).
- Choosing rows with a mask, `df[mask]` and `dropna()`, and the sums and means of a column with
  missing values run on every core from 262,144 rows on: a filter of 10,000,000 rows takes 0.03 s on
  4 cores, where it took 0.08 s, or 0.13 s when the rows kept follow no pattern. `a[mask]` on an
  array stays on one core, and takes half the time when the mask follows no pattern ([the
  benchmark](bench/dataframe/README.md#rows-chosen-on-every-core-2026-12-23), roadmap 3.13.29 and
  3.13.30).
- Faster: `sort_values`, and every other operation that puts a frame's rows in a new order, copies
  the columns on every core from 100,000 rows up. Ten million rows of four columns sort by floats in
  0.32 s where they took 0.58 on four cores, and by whole numbers in 0.31 s where they took 0.56
  ([Sorting](docs/reference/dataframe-operations.md), roadmap 3.13.32).
- Faster: choosing elements of an array of text, `names[mask]`, `names[order]` or `names[1:3]`,
  `dropna` and `fillna` of one, and the columns of text of a frame that is filtered, sorted or
  joined. A million texts take 7 to 19 ms, where they took 55 to 170; a sort of a frame of a million
  rows with two columns of text takes 0.09 s, where it took 0.32 ([Slices, masks and
  positions](docs/reference/text-arrays.md#slices-masks-and-positions), roadmap 3.24.6).
- `groupby` and `merge` of columns that may hold `None` are faster, with the same results: a million
  rows add up by group in 2.7 ms on four cores, from 14, and join on such a key of numbers in 14 ms,
  from 60 ([Grouping](docs/reference/dataframe-operations.md#grouping), roadmap 3.13.44).
- `DataFrame.read_csv` takes `comment="#"`, `thousands="."` and `decimal=","`, so files with notes
  in them and files that write 1234.5 as `1.234,5` are read without cleaning them first ([CSV
  files](docs/reference/csv-files.md#comments-and-the-marks-of-numbers)).
- `groupby` and `merge` by several columns, by text or by floats, and outer joins, no longer sort
  the rows, and give the same results. On one core a million rows add up by two texts in 42 ms, from
  401 in 0.5.0, by an integer and a text in 28 ms, from 283, and join on a text in 32 ms, from 401;
  four cores halve most of that. `drop_duplicates`, `value_counts`, `unique` and `nunique` are
  faster on such columns too (roadmap 3.13.45).
- pandas's methods that walk down a column, on any array of numbers and on a column that may hold
  `None`: `a.rolling(7).mean()`, and `sum`, `min`, `max`, `median`, `std`, `var` and `count` with
  `min_periods` and `center`; `shift`, `diff`, `pct_change`, `rank`, `median`, `quantile`, `cummax`,
  `cummin`, `ffill`, `bfill`, `interpolate`, `between`, `abs` and `tolist`. Inside each group,
  `df.groupby("key")["a"].transform("sum")`, `cumsum`, `shift`, `rank` and the rest, and
  `df.groupby("key").cumcount()`, give a column for `df.assign` ([Windows, ranks and steps of a
  column](docs/reference/column-methods.md), roadmap 3.13.46).
- About 35 more pandas and NumPy names say what to write here when a program uses them, among them
  `to_datetime`, `cut`, `map` with a dict, `maximum`, `groupby(...).apply`, and masks joined with
  `and` in place of `&`. A cell such as `n/a` in a column of numbers names `na_values=`, which reads
  it as missing (roadmap 3.13.47).
- Faster: `df.to_parquet` works on every core and writes the same file. A million orders of eight
  columns take 0.20 s where they took 0.40 ([Cost](docs/reference/parquet-files.md#cost), roadmap
  3.14.9).
- Faster: `DataFrame.read_parquet` reads the columns at once, each on a core of its own. A million
  orders of eight columns are read in 0.040 s on 4 cores where they took 0.110. It needs room for
  one more column on each core besides the frame, where it needed one in all
  ([Cost](docs/reference/parquet-files.md#cost), roadmap 3.14.10).
- An array of rank 2 or more unpacks into its rows, `first, second = grid`, and into its columns
  with `x, y = grid.T`. Each name gets a copy ([Arrays](docs/reference/arrays.md)). So `t, v =
  Array.loadtxt(path, unpack=True)` gives each name a column of the file, as in NumPy (roadmap
  1.14.49).
- The groups of a table have pandas's `prod`, `quantile` and `cumprod`:
  `df.groupby("key")["a"].quantile(0.9)`, `df.groupby("key").prod()`, also as `"prod"` in `agg` and
  `transform`, and `df.groupby("key")["a"].cumprod()`, a column for `df.assign`. The 0.9 quantile of
  a million rows in 1,000 groups takes 9 ms on four cores, where pandas 3.1.2 takes 76 ([Reductions
  as methods](docs/reference/dataframe-operations.md#reductions-as-methods), roadmap 3.13.61).
- `a.ewm(span=10).mean()`, and `sum`, `var` and `std`: pandas's reductions with weights that fall
  from row to row, by `span`, `com`, `halflife` or `alpha`, with `adjust`, `ignore_na`,
  `min_periods` and `bias`, and pandas's digits. A million rows take 8 ms, where pandas 3.1.2 takes
  14 ([Weights that fall](docs/reference/column-methods.md#weights-that-fall), roadmap 3.13.62).
- **`merge` with `how="left_anti"` or `"right_anti"`**, from pandas 3, keeps the rows of one frame
  that have no partner in the other ([Rows without a
  partner](docs/reference/dataframe-operations.md#rows-without-a-partner), roadmap 3.13.64).
- `df["sex"].map({"male": 0, "female": 1})`: what a dict holds for each element of a column of text,
  whole numbers or `bool`s. An element that is no key gives `None`, as a left join does, where
  pandas gives NaN ([Each value by a dict](docs/reference/column-methods.md#each-value-by-a-dict),
  roadmap 3.13.63).
- `shift` of a column of text, and `ffill` and `bfill` of one that may hold `None`:
  `df["day"].shift(1)` ([Missing values](docs/reference/column-methods.md#missing-values), roadmap
  3.13.67).
- `df.groupby("shop")["sold"].transform(lambda s: s - s.mean())`: a function worked out for the
  values of each group, which gives an array as long or one value. Running windows inside groups are
  `transform(lambda s: s.rolling(3).mean())`. A million rows in 100,000 groups take 0.13 s, where
  pandas 3.1.2 takes 28 ([A function of each
  group](docs/reference/column-methods.md#a-function-of-each-group), roadmap 3.13.69).
- `cut(ages, [0, 18, 65], labels=False)` and `qcut(prices, 4, labels=False)` give the number of the
  interval each value lies in, pandas's functions, and `None` for a value in none. A program with
  its own function or variable of either name keeps it. pandas's default, which names the intervals
  in a column of categories, is an error that shows `map` with a dict
  ([Intervals](docs/reference/column-methods.md#intervals), roadmap 3.13.71).
- `df.groupby("shop")["sold"].agg(["mean", "std"])`, `.agg("mean")` and `.agg(lambda s: s.max() -
  s.min())`, which `apply` takes too: one chosen column reduced by names or by a function of the
  program. A function called for 100,000 groups of a million rows takes 80 ms, where pandas 3.1.2
  takes 5.5 s ([Reductions of one
  column](docs/reference/dataframe-operations.md#reductions-of-one-column), roadmap 3.13.75).
- `df.sort_values` takes pandas's `ignore_index=` and `kind=`, and `df.drop_duplicates` takes
  `ignore_index=`, so a line written for pandas builds. They change nothing: a frame's rows are
  always numbered from 0 and its sort is stable
  ([Sorting](docs/reference/dataframe-operations.md#sorting), roadmap 3.13.76).
- `df.groupby("shop").agg(spread=("price", spread))`: a function defined with `def` in place of a
  reduction's name ([Grouping](docs/reference/dataframe-operations.md#grouping), roadmap 3.13.77).
- Faster: `groupby`, `drop_duplicates` and `unique` by a key the rows are in order of already, with
  the same results: with 300,000 rows of 150,000 floats on one core, `unique` takes 1.5 ms, from 6,
  and a `mean` 6, from 14. For shuffled floats in 30,000 to 100,000 groups a `mean` takes half the
  time on one core and as long on four ([Grouping](docs/reference/dataframe-operations.md#grouping),
  roadmap 3.13.65).
- Faster: `df.sum()`, `df.mean()` and the other reductions of a whole `DataFrame`, for its columns
  of numbers and `bool`s without `None`, with the same bits. Each column is read in its own type,
  where it was copied to 64 bits first. For 8 million rows on one core the sum of an `i32` column
  takes 1.8 ms, where it took 16 and pandas takes 4.5; `min` of a `u8` column 0.3, from 16, and
  pandas 0.35; the mean of an `f32` column 4, from 20, and pandas 8; and `std` of any number type 7
  to 22, from 26 to 45, and pandas 36 to 63 ([Reducing every
  column](docs/reference/dataframe-operations.md#reducing-every-column), roadmap 3.13.54).
- Faster: `df.groupby(keys)["a"].transform("sum")` and the other reductions given back to each row
  no longer sort the rows, with the same results: 8 million rows in 1,000 groups take 55 ms on four
  cores, from 320, and a mean 47 from 300 ([Cost](docs/reference/column-methods.md#cost), roadmap
  3.13.55).
- Choosing rows and then columns, `df[mask][["a", "b"]]` or `df.sort_values("a")[["a", "b"]]`,
  copies only those columns, and `df[mask].copy()` copies once: about twice as fast on 4 million
  rows ([columns](docs/reference/dataframes.md#choosing-and-changing-columns), roadmap 3.13.48).
- Faster: `sort_values` and `groupby` by a column of text whose texts begin alike, such as file
  paths, with the same results: a table of 100,000 paths in ten folders sorts in 18 ms on one core,
  from 24, and one of 60 texts of 100,000 bytes that differ at their ends in 3.4, from 20
  ([Sorting](docs/reference/dataframe-operations.md#sorting), roadmap 3.13.70).
- Faster: `groupby` by two or more keys, one of them floats, in a table whose rows are in the order
  of the keys already, with the same results: a `mean` of 300,000 rows, 300 names with 500 times
  each, takes 12 ms on one core, from 28, and 8 on four, from 16
  ([Grouping](docs/reference/dataframe-operations.md#grouping), roadmap 3.13.72).
- **Dates in tables** (roadmap 3.13.60): a struct's field `when: datetime` is a column of a
  `DataFrame`, and `gap: timedelta` one of spans of time. They print as pandas' do, compare,
  subtract, sort and filter, and are keys of `groupby` and `merge`; `read_csv` and `to_csv` hold a
  column of `datetime` ([Columns of dates](docs/reference/dataframes.md#columns-of-dates)).
- **The parts of a column of dates** (roadmap 3.13.68): `df.when.dt.month`, `dt.weekday`, `dt.hour`,
  `dt.is_month_end`, `dt.day_name()`, `dt.strftime("%Y-%m")` and more, and
  `df.gap.dt.total_seconds()`, with pandas' names and answers ([The parts of a
  date](docs/reference/dataframes.md#the-parts-of-a-date)).

### Numerics: SciPy's modules

- `ndimage.binary_dilation`, and the erosion, opening and closing built on it, look at a row of the
  image at a time: growing a 1024 by 1024 mask twice takes 15 ms on four cores and 17 on one, where
  it took 17 and 26. Results are the same (roadmap 3.22.10).
- `ndimage` gains the rest of everyday `scipy.ndimage`: `median_filter`, `percentile_filter`,
  `rank_filter`, `sobel`, `prewitt`, `laplace`, `gaussian_laplace`, `gaussian_gradient_magnitude`,
  derivatives of the Gaussian, `binary_erosion`, `binary_opening`, `binary_closing`,
  `binary_fill_holes`, `grey_erosion`, `grey_opening`, `grey_closing`, `distance_transform_edt`,
  `center_of_mass`, `shift` and `rotate` ([Image filters and
  measurements](docs/reference/ndimage.md), roadmap 3.22.4).
- Added `interpolate.interp1d` (roadmap 3.21.6), SciPy 1.18.1's legacy 1-D interpolator across
  string kinds (`"linear"`, `"nearest"`, `"nearest-up"`, `"previous"`, `"next"`, `"zero"`,
  `"slinear"`, `"quadratic"`, `"cubic"`) and non-negative integer spline orders, with overloaded
  `__init__` for scalar, `(below, above)` tuple, and `"extrapolate"` `fill_value` forms, matching
  SciPy bit-for-bit on Linux x86_64 for all non-spline kinds, `"zero"`, and `"slinear"` (and
  matching `make_interp_spline`'s OpenBLAS `dgbsv` rounding for `k >= 2`).
- `stats.median` and `stats.quantile` of large arrays in no order are faster, with the same results:
  16 ms instead of 41 for four million values. `SourceCatalog` with local backgrounds takes 0.45 s
  on one core instead of 0.50 for 2,000 sources ([survey field](bench/photutils/survey/README.md),
  roadmap 4.7.39).
- Fitting a model to an image is faster: `TRFLSQFitter` and `optimize.least_squares` with
  `method="trf"` factor the derivatives of 1,000 points or more to a small matrix first, and
  `Sersic2D` uses every core. Nine Sérsic fits of about 50,000 pixels take 0.8 s on four cores and
  1.1 on one instead of 2.5 ([galaxy field](bench/photutils/galaxies/README.md), roadmap 4.7.42,
  4.7.43).
- **`solve_ivp` solves stiff equations**: `method="Radau"` and `method="BDF"` are SciPy's implicit
  methods and take SciPy's steps, with `jac=` for a Jacobian of your own ([Stiff
  equations](docs/reference/differential-equations.md#stiff-equations-radau-and-bdf), roadmap
  3.19.11).
- `integrate`: `fixed_quad`, `dblquad` and `tplquad` matching `scipy.integrate` 1.18.1's names and
  argument orders (roadmap 3.19.6, issue #2161). `fixed_quad` returns a plain `f64` (within a few
  ULP of SciPy via `special.roots_legendre`); `dblquad` and `tplquad` match SciPy's Linux x86-64
  bits, support callable and constant bounds and propagate `IntegrationError`. `nquad` is left out
  of 1.0.0.
- **`linalg.norm`**, with NumPy's orders: the length of a vector, the Frobenius, 1, 2, infinity and
  nuclear norms of a matrix, and `norm(points, axis=1)`, the length of each row. It is right for
  lengths near 1e200 and 1e-200, where NumPy gives `inf` and 0
  ([reference](docs/reference/linear-algebra.md#linalgnorm), roadmap 3.10.13).
- **`z.real`, `z.imag`, `z.conjugate()`, `z.sum()` and `z.mean()` of arrays of complex numbers**, as
  in `fft(x).real`. The sums have NumPy's bits. `z.real` is a new array, so changing it is an error
  ([Parts of a complex array](docs/reference/array-functions.md#parts-of-a-complex-array), roadmap
  3.10.14).
- **Interpolators take an array of points**, as in SciPy: `CubicSpline(x, y)(times)`, and so
  `PchipInterpolator`, `Akima1DInterpolator`, `PPoly`, `BSpline`, `splev`, `UnivariateSpline` and
  its relatives, `interp1d`, `RegularGridInterpolator`, `interpn` and `RectBivariateSpline`. Each
  value is that of a call on the point alone. A million points take a cubic spline 14 ms on four
  cores, and a call on one point of a spline with many knots no longer walks them all ([Many points
  at once](docs/reference/interpolation.md#many-points-at-once), roadmap 3.21.9).
- **`stats.histogram2d` and `Array.logspace`**, as NumPy's
  ([`histogram2d`](docs/reference/statistics.md#histogram2d), [Evenly spaced
  numbers](docs/reference/array-ranges.md#evenly-spaced-numbers), roadmap 4.2.19.22).
- Probability distributions in `stats`, with `scipy.stats`' names and calls: `norm`, `uniform`,
  `expon`, `t`, `chi2`, `f`, `gamma`, `beta`, `lognorm`, `weibull_min`, `binom` and `poisson`, as
  `norm.cdf(1.96)`, `t.ppf(0.975, df=9)` or `norm(loc=178.0, scale=7.0).sf(190.0)`
  ([reference](docs/reference/probability-distributions.md), roadmap 3.23.1).
- The tests of `scipy.stats` in `stats`, with SciPy's names, arguments and results: `ttest_ind`,
  `f_oneway`, `linregress`, `pearsonr`, `spearmanr`, `mannwhitneyu`, `wilcoxon`, `ks_2samp`,
  `shapiro`, `chi2_contingency`, `describe` and 28 more
  ([reference](docs/reference/statistical-tests.md), roadmap 3.23.2).
- A `signal` module with the filters of `scipy.signal`, under SciPy's names: `butter`, `cheby1`,
  `ellip`, `iirdesign`, `firwin`, `lfilter`, `filtfilt`, `sosfiltfilt`, `freqz` and the rest, and
  the 23 windows of `signal.windows` ([reference](docs/reference/signal-filters.md), roadmap 3.36.1
  and 3.36.2).
- The rest of `scipy.signal` that its guide uses, in `signal`: spectra with `welch`, `spectrogram`,
  `stft` and `lombscargle`, `find_peaks`, smoothing with `savgol_filter` and `medfilt`, `resample`,
  `hilbert`, `convolve`, `correlate` and test waves ([reference](docs/reference/signal-spectra.md),
  roadmap 3.36.3).
- `optimize.minimize` without a method, by BFGS as in SciPy, and by `"CG"` and `"Newton-CG"`, with
  `jac`, `hess` and `hessp`; `root` and `fsolve` for systems of equations; `linear_sum_assignment`;
  and `rosen` with its derivatives ([reference](docs/reference/optimize-methods.md), roadmap 3.20.9
  and 3.20.10).
- `fft` gains `scipy.fft`'s `dct`, `idct`, `dst`, `idst` and their forms for a matrix, `fftshift`,
  `ifftshift`, `next_fast_len` and `prev_fast_len`; `fft` and `fft2` take real numbers, and the
  transforms of a vector take `n` and `norm` ([reference](docs/reference/fourier-transforms.md),
  roadmap 3.36.4).
- `ndimage`'s `correlate1d`, `convolve1d`, `gaussian_filter` and `gaussian_filter1d` of an image and
  an `affine_transform` with a full matrix run on every core, with the same bits ([ndimage's
  cost](docs/reference/ndimage.md#cost), roadmap 3.22.4).
- Faster: `ndimage.label` takes a third to a half of the time, with the same labels: on 4 cores a
  2048 by 2048 mask of 91,000 groups takes 16 ms, where it took 34 ms, and one of 15,000 large
  groups 42 ms, where it took 128 ms (roadmap 3.22.5).
- Faster and more accurate: `fft` and `ifft` of a power of two up to 2¹⁷ work in blocks that fit the
  processor's cache, 8 microseconds for 1,024 points where they took 12, and 1.1 ms for 65,536 on
  one core where they took 1.8. The twiddle factors at the quarters of the circle are exact and the
  rounding error of a result is about half of what it was, as small as NumPy's for a power of two,
  so the last digits of a transform can differ from 0.5.0's
  ([`fft`](docs/reference/linear-algebra.md#fft), roadmap 2.27).
- Faster: `fft`, `ifft`, `rfft` and `irfft` of 65,536 points or more run on every core and use the
  processor's cache better, a power of two from 2¹⁸. On 4 cores `fft` of 2²⁰ points takes 20 ms,
  where it took 72, and of 2²² points 0.14 s, where it took 0.48; NumPy takes 36 ms and 0.20 s
  ([`fft`](docs/reference/linear-algebra.md#fft), roadmap 3.10.12).
- Faster: `ndimage`'s `median_filter`, `rank_filter` and `percentile_filter` of a line under a wide
  window, with the same results: a median over 721 of 16,500 values takes 1.6 ms instead of 3.4,
  where SciPy takes 1.2, and one over 4,001 2.9 ms instead of 13 ([ndimage's
  cost](docs/reference/ndimage.md#cost), roadmap 3.22.6).
- `a.max(axis=k)` and `a.min(axis=k)` along the last axes take from a half to a quarter of the time
  on `f64` arrays, 1.4 ms for 2048 × 2048, and `convolve1d`, `correlate1d` and `gaussian_filter1d`
  of long lines a third, on every core, with the same bits (roadmap 3.10.18).
- **`linalg.solve`, `inv`, `det`, `lu_factor` and `cholesky` of large matrices are 3 to 7 times
  faster**, and use every core. On one core `solve` with a 1000 by 1000 matrix takes 32 ms where it
  took 104, `inv` 107 ms where it took 653, and `cholesky` 22 ms where it took 83. The last digits
  of a result can differ from before: past 160 rows, and for `inv` and a matrix of right-hand sides
  from 17. They are as close: the largest residuals, in units of `f64`'s epsilon, went from 4.9 to
  4.7 for `solve` (NumPy 4.4), 5.7 to 5.0 for `inv` (5.3) and 4.2 to 1.9 for `cholesky` (0.43), over
  matrices of 1000 rows with condition 10 and 10¹² ([Large
  matrices](docs/reference/linear-algebra.md#large-matrices), roadmap 3.10.16).
- **`linalg.qr` of a large matrix is 12 times faster, and `eigvalsh` 8 times.** On one core a 1000
  by 1000 matrix takes 106 ms in `qr` where it took 1,341, 153 ms in `eigvalsh` where it took 1,293,
  and 777 ms in `eigh` where it took 1,280 (527 on four). `eigh` and `eigvalsh` keep their bits. The
  last digits of `qr` can differ from before past 128 columns and rows, and are as close: for 1000
  rows with condition 10 and 10¹², the residual went from 6.2 to 4.8 and from 19 to 21 of `f64`'s
  epsilons (NumPy 1.7 and 6.2), and `q`'s departure from orthogonality from 19 to 14 and from 20 to
  16 (NumPy 7 and 6) ([Large matrices](docs/reference/linear-algebra.md#large-matrices), roadmap
  3.10.17).
- `optimize.minimize` with constraints, by SLSQP: `ineq=` and `eq=` are functions that return an
  array of values to keep at 0 or above, or at 0. `optimize.nnls` finds least squares with no value
  below zero ([reference](docs/reference/optimize-methods.md#constraints), roadmap 3.20.4).
- `optimize.linprog` and `optimize.milp`: the least cost under limits that are sums, and the same
  with whole numbers, with what one unit more of each limit is worth
  ([reference](docs/reference/optimize-programs.md), roadmap 3.20.13).
- `optimize.differential_evolution`, `dual_annealing`, `basinhopping` and `brute`, for the lowest of
  many valleys, with the points SciPy finds from the same seed
  ([reference](docs/reference/optimize-global.md), roadmap 3.20.14).
- `stats.bootstrap`, `permutation_test` and `monte_carlo_test` for any function of a sample,
  `gaussian_kde` for a smooth density, and `odds_ratio`
  ([reference](docs/reference/statistical-resampling.md), roadmap 3.23.3).
- `spatial.Delaunay`, `ConvexHull` and `Voronoi` for points in the plane, and `spatial.distance`
  with `cdist`, `pdist`, `squareform` and 13 measures. A million points take 0.9 s to triangulate,
  where SciPy takes 8.4 s ([reference](docs/reference/spatial-triangles.md), roadmap 3.22.9).
- `interpolate.griddata`, `LinearNDInterpolator`, `CloughTocher2DInterpolator` and
  `NearestNDInterpolator`, for values at points that lie anywhere. A picture of 1,000 by 1,000 from
  100,000 points takes 0.16 s, where SciPy takes 1.5 s
  ([reference](docs/reference/scattered-interpolation.md), roadmap 3.21.13).
- `integrate.odeint`, SciPy's older solver of differential equations, with LSODA's steps, a Jacobian
  or its bands, and `tfirst` ([reference](docs/reference/odeint.md), roadmap 3.19.12).
- `interpolate.splprep`, a smooth curve through points of a plane or of space; `roots` and `solve`
  on a `CubicSpline` or `PPoly`, which find where it takes a value; `splint`, `sproot`, `spalde`,
  `make_splrep` and `generate_knots` ([reference](docs/reference/spline-curves.md), roadmap
  3.21.10).
- `interpolate.bisplrep` with `bisplev`, `SmoothBivariateSpline` and `LSQBivariateSpline`: a smooth
  surface near readings at scattered points ([reference](docs/reference/smooth-surfaces.md), roadmap
  3.21.11).
- `stats.truncnorm`, a normal distribution cut off at two ends, and `stats.hypergeom`;
  `special.jn_zeros`, `yn_zeros`, `jnp_zeros` and `ynp_zeros`; and `ifft`, `ifft2`, `fftn` and
  `ifftn` of real arrays (roadmap 3.23.4).
- `optimize.curve_fit` with `bounds=(lower, upper)`, as in SciPy, which also lets it go without a
  first guess ([reference](docs/reference/optimize.md#with-bounds), roadmap 3.20.17).
- `optimize.curve_fit`, `optimize.least_squares` with `method="lm"` and `LevMarLSQFitter` are faster
  on many points, with the same results: three parameters fitted to 100,000 points take 15 ms
  instead of 22. `Array.diff` of a large array takes four fifths of the time (roadmap 3.20.19 and
  1.14.50).
- `stats.histogram` takes NumPy's `range=`, `density=True`, `weights=` and edges as `bins`, and
  `integrate.trapezoid` a matrix with `axis=` ([reference](docs/reference/statistics.md#histogram),
  roadmap 3.23.5).
- **`linalg.solve_banded`**, for matrices of a few diagonals, real or complex, as a step of the heat
  or the Schrödinger equation needs: three diagonals take half of SciPy's time, eleven about 1.6
  times it; **`linalg.eigh_tridiagonal`**, all states of a Hamiltonian on a grid or the lowest few
  with `select="i"`; and **`linalg.eigh(K, M)`**, the frequencies and shapes of vibrating masses
  ([reference](docs/reference/banded-matrices.md), roadmap 3.10.20).
- **`linalg.lstsq`**, the least squares fit of any sum of curves, with **`linalg.pinv`** and
  **`linalg.matrix_rank`**
  ([reference](docs/reference/linear-algebra.md#linalglstsq-linalgpinv-and-linalgmatrix_rank),
  roadmap 3.10.21).
- How a linear system answers, in `signal`: `TransferFunction` with `step`, `impulse`, `lsim`,
  `bode` and `freqresp`, as in `scipy.signal`; and `linalg.expm`, the exponential of a matrix
  ([reference](docs/reference/linear-systems.md), roadmap 3.36.7).
- **`curve_fit` takes SciPy's models**, `def decay(t, A, tau)` with one number for each parameter,
  up to six of them, with or without `bounds=`, and `p0` may be left out or a list, `p0=[10, 2, 0]`
  ([reference](docs/reference/optimize.md#fitting-curves), decision 0071, roadmaps 3.20.18 and
  3.20.20).
- **The `constants` module**: the 155 numbers of `scipy.constants` as plain `f64`s, from `h`, `c`,
  `k` and `m_e` to `eV` and `light_year`. A program's own `constants.byn` wins over it, and `baryon
  check` notes that the library has one too ([reference](docs/reference/constants.md), roadmap
  3.36.6).
- Many signals at once: `lfilter`, `filtfilt`, `sosfilt`, `sosfiltfilt`, `savgol_filter`, `detrend`,
  `hilbert`, `resample`, `resample_poly`, `decimate`, `welch` and `periodogram` take a matrix, and
  SciPy's `axis=` says whether a signal is a row or a column. `lfilter` takes a matrix of states as
  `zi=`, and `resample_poly` takes `cval=`
  ([reference](docs/reference/signal-filters.md#many-signals-at-once), roadmap 3.36.8).
- Missing values and matrices in the statistics. The t-tests, `spearmanr`, `kendalltau`,
  `linregress`, the tests for a normal sample and `describe`, `sem`, `zscore`, `skew`, `kurtosis`,
  `iqr`, `mode` and their kin take SciPy's `nan_policy="omit"` and `"raise"`. The t-tests, `sem` and
  `zscore` take a matrix and `axis=`. `gmean` and `hmean` take `weights=`, `moment` takes `center=`,
  and `chi2_contingency` takes `lambda_=`, so `"log-likelihood"` is the G-test
  ([reference](docs/reference/statistical-tests.md#missing-values-and-samples-in-a-matrix), roadmap
  3.23.8).
- `stats.fisher_exact` of large counts leaves out the tables too unlikely to change the sum, so one
  of thirty million in each place takes 4 ms ([How close to
  SciPy](docs/reference/statistical-tests.md#how-close-to-scipy), roadmap 3.23.7).
- `stats` has 17 more functions of `scipy.stats`, for samples that a mean and a standard deviation
  mislead about: `median_abs_deviation`, `sigmaclip`, `theilslopes`, `siegelslopes`,
  `binned_statistic`, `circmean`, `circstd`, `circvar`, `variation`, `gstd`, `entropy`,
  `wasserstein_distance`, `percentileofscore`, `binomtest`, `ranksums`, `combine_pvalues` and
  `false_discovery_control`, with SciPy's names and results
  ([reference](docs/reference/sample-measures.md), roadmap 3.23.9).
- `signal` has `iirnotch` and `iirpeak`, filters that take out one tone or pass it alone, `iircomb`
  for the tone and its overtones, and `group_delay`, how late a filter passes each frequency, with
  SciPy's names and results ([reference](docs/reference/signal-filters.md#one-tone), roadmap
  3.36.9).
- `ndimage` measures labelled patches: `mean`, `median`, `variance`, `standard_deviation`,
  `minimum`, `maximum`, `minimum_position`, `maximum_position` and `extrema`, of the whole image, of
  one label or of many at once. `white_tophat` and `black_tophat` keep the spots smaller than a box,
  and `morphological_gradient` and `morphological_laplace` find edges. All have SciPy's names and
  give its results to the last bit ([reference](docs/reference/ndimage.md), roadmap 3.22.11).
- `interpolate` has `CubicHermiteSpline`, the cubics through points whose slopes you know, and
  `BarycentricInterpolator` and `KroghInterpolator`, the one polynomial through every point with its
  derivatives, and `barycentric_interpolate`, `krogh_interpolate` and `pchip_interpolate`, which do
  the work in one call. The names and results are SciPy's
  ([reference](docs/reference/interpolation-polynomials.md), roadmap 3.21.14).
- `optimize` has `fixed_point`, `approx_fprime` and `check_grad`, which find a gradient by
  differences and check one written by hand, and `isotonic_regression`, the closest values that
  never go down. The names and results are SciPy's, to the last bit
  ([reference](docs/reference/optimize-tools.md), roadmap 3.20.21).
- `stats` has eleven more distributions: `cauchy`, `laplace`, `logistic`, `gumbel_r`, `rayleigh`,
  `maxwell`, `halfnorm`, `pareto`, `powerlaw`, `triang` and `loguniform`, with the methods the
  others have and SciPy's results to 12 digits
  ([reference](docs/reference/probability-distributions.md), roadmap 3.23.10).
- `linalg` has fourteen more functions of `scipy.linalg`: `solve_triangular`, `cho_factor` and
  `cho_solve`, which factor a covariance matrix once and solve with it many times, `lu`,
  `null_space`, `orth`, `polar`, and the matrices `block_diag`, `toeplitz`, `hankel`, `circulant`,
  `companion`, `hilbert` and `hadamard` ([reference](docs/reference/matrix-factors.md), roadmap
  3.10.26).
- The measures of `spatial.distance`, `cdist` and `pdist` take SciPy's weights `w=`, and
  `correlation` takes `centered=` ([reference](docs/reference/spatial-triangles.md#distances),
  roadmap 3.22.12).
- `fft` and `ifft` of a matrix transform each row, or each column with `axis=0`; `fft2`, `ifft2`,
  `rfft2` and `irfft2` take SciPy's `s=`, `axes=` and `norm=`, and `fftshift` and `ifftshift` take
  `axes=` ([reference](docs/reference/fourier-transforms.md#the-transforms-of-a-matrix), roadmap
  3.10.25).
- `signal` has `zoom_fft` and `czt`, the spectrum between two frequencies as finely as asked,
  `envelope`, `argrelextrema`, `medfilt2d`, `vectorstrength`, `unique_roots`, `max_len_seq` and
  `czt_points`, with SciPy's names and results
  ([reference](docs/reference/signal-spectra.md#close-to-one-frequency), roadmap 3.36.10).

### Special functions

- **Sixteen more functions of `special` are fitted formulas now**, all but `zetac`, `kl_div` and
  `shichi` faster than SciPy's: `erfinv`, `erfcinv` and `dawsn` are 40 times faster than in 0.5.0,
  `k0`, `k1`, `k0e`, `k1e` and `sici` 20 to 50 times, `wofz`, `kn`, `fresnel`, `spherical_yn` and
  `spherical_jn` 8 to 14 times, and `shichi`, `kl_div` and `zetac` 1.5 to 3 times. Last bits differ
  from 0.5.0's, within the same stated accuracy, and `wofz`, which strayed to 62 units in the last
  place near |x| = 7.8, now keeps to its 16 ([How each is
  computed](docs/reference/special-gamma-functions.md#the-error-functions), roadmap 3.18.47).
- **The inverse functions of `special` reach their answer in fewer steps**: `stdtrit` is 10 times
  faster, `betaincinv` 4, and `gammaincinv`, `gammainccinv`, `chdtri`, `fdtri` and `kolmogi` 3 to 4,
  and all but `stdtrit` and `kolmogi` are level with SciPy's or faster. Last bits differ from
  0.5.0's ([How each is
  computed](docs/reference/special-gamma-functions.md#incomplete-gamma-and-beta-functions), roadmap
  3.18.48 and 3.18.52).
- **The Bessel functions of real order are now ported from Boost.Math**, and with them those of a
  complex argument, the Kelvin and the Airy functions. The last digits of about a third of the
  results change, and move closer to the exact value slightly more often than away from it. On 1,613
  random arguments the worst error of the Airy functions falls from 67 to 13 units in the last
  place. `jv`, `yv`, `iv` and `airy` take up to 45% less time, and functions of a complex argument
  about half; `kv` is level, 1 to 3 ns slower at some arguments ([Bessel
  functions](docs/reference/special-bessel-functions.md), roadmap 3.18.51).
- The Gauss rules, `roots_legendre` and its relatives, take their nodes from `linalg`'s
  `eigvalsh_tridiagonal`. The last digits of a few nodes and weights change ([Gauss
  quadrature](docs/reference/special-integrals-and-polynomials.md), roadmap 3.18.51).
- **`special.zeta(x)` is 18 times faster**, and now 3 times faster than SciPy's: four fitted
  polynomials take the place of a sum of powers. Its last bits differ from 0.5.0's, and are closer
  to the true value ([How each is
  computed](docs/reference/special-integrals-and-polynomials.md#exponential-integrals-zeta-and-the-dilogarithm),
  roadmap 3.18.37).
- **`special.ndtri` is 5 times faster**, and now faster than SciPy's: its fitted formulas need no
  refining step. Its last bits differ from 0.5.0's; `ndtri(0.975)` is 1.9599639845400538, the
  nearest `f64` to the true value, where it was 1.959963984540054, as SciPy gives ([How each is
  computed](docs/reference/special-gamma-functions.md#the-error-functions), roadmap 3.18.38).
- **`special.gammaln` and `special.digamma` are twice as fast**, and now faster than SciPy's, and
  `gamma` is a third faster. Fitted formulas take the place of series and logarithms, so last bits
  differ from 0.5.0's, in every function built on them too ([How each is
  computed](docs/reference/special-gamma-functions.md), roadmap 3.18.39).
- **`special.kv` and `kve` are nearly 3 times faster**, and now more than twice as fast as SciPy's:
  K no longer waits for the continued fraction of I. `j0` and `j1` are a third faster below 100, as
  fitted polynomials below 5. Last bits differ from 0.5.0's ([Bessel
  functions](docs/reference/special-bessel-functions.md), roadmap 3.18.40).
- **`special.erf` is twice as fast**, and now faster than SciPy's, and `erfc` a fifth faster, by
  fitted formulas. Last bits differ from 0.5.0's, in `ndtr`, `erfcx` and the other functions built
  on them too ([How each is
  computed](docs/reference/special-gamma-functions.md#the-error-functions), roadmap 3.18.41).
- **`special.betainc` and `stdtr` are twice as fast, and `gammainc` 1.7 times**, all three now
  faster than SciPy's, and with them the binomial, Poisson, chi-squared and F distributions. Their
  continued fractions no longer divide at every step. Last bits differ from 0.5.0's; the worst error
  of `fdtr` at large degrees of freedom is a quarter of what it was ([How each is
  computed](docs/reference/special-gamma-functions.md#incomplete-gamma-and-beta-functions), roadmap
  3.18.42).
- **`special.eval_legendre` is 2.4 times as fast** up to degree 160 on [−1, 1], faster than SciPy's
  now, and closer to the true value near ±1. `hyp2f1` is 1.3 times faster, and `ellipk` and `ellipe`
  1.2 times. Last bits differ from 0.5.0's ([Orthogonal
  polynomials](docs/reference/special-integrals-and-polynomials.md), roadmap 3.18.43).
- **Special functions take arrays**, as SciPy's: `j1(x)`, `gammaln(x)`, `jv(2, x)` and 130 more,
  element by element and with no array in between ([reference](docs/reference/special-functions.md),
  roadmap 3.18.13).
- `betaincinv`, `betainccinv`, `fdtri` and `kolmogi` are up to 10 times as fast where a step of the
  search landed on the answer, as for shapes of 3,000 and 60,000. Such results move by up to 7 units
  in the last place, on average closer to the exact ones (roadmap 3.18.53).
- **`special.gamma`, `rgamma` and `gammaln` of a number below 0 are up to twice as fast**, 26 to 33
  ns down to −24 where they took 48 to 52, and as fast as SciPy's. A product of exact factors takes
  the place of the reflection formula, so last bits differ from 0.5.0's; `gammaln` is a third closer
  to the true value there ([How each is computed](docs/reference/special-gamma-functions.md),
  roadmap 3.18.54).
- **`special.hyp2f1` just below −1 is up to 500 times faster**: from −2 to −1 it sums the series in
  x/(x − 1), near ½ there, before the one in 1/x, which needs thousands of terms next to −1. A value
  that took 0.5 ms takes under 1 µs. Last bits there can differ from 0.5.0's (roadmap 3.18.55).
- The elliptic functions of `special` are accurate over a far wider range. `ellipj` keeps its digits
  to |u| = 1e16, where it lost one for each factor of ten in u: `ellipj(41795262.0, 0.172)` was
  6.6e-10 off and is now right to the last digit or two. `elliprf`, `elliprd` and `elliprc` take any
  arguments, where a sum near the largest float gave NaN and a value near the smallest gave 0 or
  half its digits. No call is slower ([the ranges](docs/reference/special-ranges.md), #3277).
- `beta`, `betaln` and `poch` of `special` keep their digits at large negative arguments, where up
  to nine were lost: `poch(-1000000.25, 0.75)` and `beta(-5000.5, 5002.25)` are now right to the
  last digit or two, in half to four fifths of the time. `lambertw` next to 0 gives its value on
  every branch, where all but branch 0 lost digits or gave NaN. The ranges of `binom`, Hurwitz's
  `zeta`, `expn`, `sici`, `spence` and `lambertw` that are checked against mpmath are far wider
  ([the ranges](docs/reference/special-ranges.md), #3333).

### Plots

- **Plots take matplotlib's color names**: `color="red"` and the other 147 names of CSS, `"#abc"`,
  grays such as `"0.75"`, and `"C10"` on, where only letters, `tab:` names and `"#rrggbb"` were
  known. `ax.savefig("plot.png", dpi=300)`, and `fig.savefig`, set a PNG's dots an inch
  ([Colors](docs/reference/plotting.md#colors-and-line-styles), [PNG
  files](docs/reference/plot-files.md#png-files), roadmap 3.15.10).
- **The plots of matplotlib's beginner tutorials draw**: `ax.plot(x, y, "r--")` and `ax.plot(y)`;
  `ax.bar(names, values)` over a `list[str]`, `scatter` and `plot` too; `loglog`, `semilogx` and
  `semilogy`; `axhline` and `axvline`; `axis`, `fig.suptitle` and titles of several lines;
  `legend(["model", "data"])`; `alpha` for lines, markers and bars; `hist(density=True)`; and
  `errorbar` with one number as an error, and `ecolor`
  ([Plotting](docs/reference/plotting.md#short-forms), roadmap 3.15.11).
- **`fig.tight_layout()`** moves and resizes the axes of a figure so that every label and title
  fits, as Matplotlib's does ([Grids of plots](docs/reference/plotting.md#grids-of-plots), roadmap
  3.15.12).
- A `colorbar` of an image whose values are all the same, such as a blank frame, has ticks and keeps
  its label beside it: the range is a tenth wider on each side, as Matplotlib's is
  ([Images](docs/reference/plotting.md#images), roadmap 1.9.2166).
- **Plots colored by values**: `scatter(x, y, c=values)` with `cmap`, `vmin` and `vmax`, and
  `hist2d`, which counts points on a grid; `colorbar` shows either one's values
  ([Plotting](docs/reference/plotting.md#markers-colored-by-a-value), roadmap 4.2.19.22).
- **A second x or y axis on a plot**: draw `top = plt.axes()`, then `ax.twiny(top)` puts its x axis
  along the top of `ax`, and `ax.twinx(right)` a y axis along the right, drawn as matplotlib draws
  them ([Second axes](docs/reference/plot-second-axes.md), roadmap 4.2.19.27).
- **`ax.invert_yaxis()` and `ax.invert_xaxis()`** turn a plot's axis around, as magnitudes and right
  ascension are drawn, and `ax.grid` takes `axis`, `color`, `linestyle`, `linewidth` and `alpha`
  ([Turning an axis around](docs/reference/plotting.md#turning-an-axis-around), roadmap 4.2.19.35).
- Plots of values over a plane: `quiver` draws arrows, `pcolormesh` colored cells of any sizes, and
  `contour` and `contourf` take the grids `Array.meshgrid` makes, `Z` alone and a number of levels,
  `ax.contourf(X, Y, V, 20)`. `ax.colorbar()` shows the bands of `contourf` ([Plotting values over a
  plane](docs/reference/plot-fields.md), roadmap 3.15.13).
- Laying plots out: `plt.subplots(2, 1, sharex=True, height_ratios=[3, 1])` puts a fit over its
  residuals, `ax.axis("equal")` and `ax.set_aspect` keep circles round, `step`, `axvspan`,
  `axhspan`, `hlines` and `vlines` draw steps, bands and lines, and `legend` takes `title` and
  `ncols`. Ten more colormaps, `seismic`, `jet` and `Blues` among them, and the pixel marker `","`
  ([Laying plots out](docs/reference/plot-layout.md), roadmap 3.15.14).
- A tick at the very end of an axis is drawn when rounding puts it a hair outside, and a legend
  names what `bar` and `errorbar` drew after the lines, both as matplotlib does (roadmap 3.15.14).
- **Plots take lists and whole numbers** where scripts give them most: `ax.plot([1, 2, 4], [1, 4,
  16])`, `ax.bar(names, counts)`, `ax.hist(counts)`, `ax.imshow(spins)`, `ax.set_xticks([0, 5,
  10])`; and `hist` and `stats.histogram` count between edges you give ([Lists and whole
  numbers](docs/reference/plotting.md#lists-and-whole-numbers), roadmap 3.15.15).
- **Labels of PNG and PDF plots draw the signs of formulas**: `"B (W m⁻²)"`, `"1/√N"`, `"λ (Å)"` and
  `"iħ ∂ψ/∂t"`, whose signs came out as empty boxes. A PDF file holds only the characters it uses,
  so a small plot takes 5 KB where it took 46 ([PNG files](docs/reference/plot-files.md#png-files),
  roadmap 3.15.16).
- **`ax.annotate` labels a point with an arrow**, and `bbox=` puts a text in a box, with
  matplotlib's styles: `ax.annotate("peak", (3, 2), (6, 4), arrowprops=plt.FancyArrowPatch("->"))`.
  A dict, matplotlib's form, is an error that writes its keys the new way. A `"\n"` in `ax.text`
  starts a new line, where it drew an empty box ([Text with an arrow or a
  box](docs/reference/plot-annotations.md), roadmap 3.15.17).
- pandas's short forms: `df.nlargest(3, "price")` and `nsmallest`, `df.duplicated("symbol")`,
  `df["symbol"].value_counts()`, `reset_index(drop=True)` and `reset_index(name="n")` after a
  grouping, `a.idxmax()`, `a.idxmin()`, `a.corr(b)`, `(a > 1.0).mean()`, `a.clip(lower=0.0)`,
  `to_csv(path, index=False)`, `ax.bar` with a column of names, and `concat` of a list the program
  made, `concat([read(path) for path in paths])` ([pandas's short
  forms](docs/reference/dataframe-operations.md#pandass-short-forms), roadmap 3.13.47).
- **Plots look as journals ask**: `ax.tick_params(direction="in", top=True, right=True)`,
  `ax.minorticks_on()`, `fig.subplots_adjust(hspace=0)`, `ax.legend(frameon=False, fontsize=8)`,
  `ax.hist(x, histtype="step")`, bars with an `edgecolor`, `ax.text(..., rotation=90)`, star markers
  `"*"`, and contour `levels` in a list, for `X` and `Y` from `Array.meshgrid` and for `Z` alone too
  ([Laying plots out](docs/reference/plot-layout.md#ticks), roadmap 3.15.18).
- A call in SciPy's own order, `ndimage.map_coordinates(image, places, None, 3)`, is told which
  arguments go by name, and `ax.scatter(x, y, c="crimson")` is told to write `color="crimson"`
  (roadmap 1.7.150).
- Formulas in plot labels: `ax.set_ylabel(r"$F_\lambda$ [erg s$^{-1}$]")` draws what stands between
  dollar signs as matplotlib does, in SVG, PNG and PDF files ([Formulas in
  labels](docs/reference/plot-formulas.md)).
- Text in plots at any angle: `rotation=` in `ax.text` and `ax.annotate` takes any number of
  degrees, and `ax.tick_params(axis="x", rotation=45)` and `ax.set_xticks(ticks, names, rotation=45,
  ha="right")` slant the names along an axis ([Ticks](docs/reference/plot-layout.md#ticks)).
- Insets in plots: `ax.inset_axes([0.5, 0.5, 0.45, 0.4], inset)` draws the axes `inset` in a box
  inside `ax`, and `ax.indicate_inset_zoom()` frames the part they show
  ([Insets](docs/reference/plot-layout.md#insets)).
- `ax.clabel(ax.contour(X, Y, Z), fmt="%.1f")` writes each contour line's level on it, as matplotlib
  does. `contour` returns its lines, whose `levels` are its levels ([The level on each
  line](docs/reference/plot-fields.md#the-level-on-each-line)).
- `ax.contourf(X, Y, Z, levels, extend="both")` fills what lies past the levels too, and the
  colorbar has a point at that end ([Values over a plane](docs/reference/plot-fields.md)).
- More kinds of plots: `ax.barh(names, widths)` draws level bars, `ax.bar(x, solar, bottom=wind)`
  bars on top of others, and `ax.stem(x, y)` the lines of a spectrum or the samples of a signal
  ([Bars and stems](docs/reference/plot-bars.md)).
- `ax.streamplot(X, Y, U, V)` draws the lines a flow or a field follows, in one color or colored and
  widened by values along them ([Streamlines](docs/reference/plot-fields.md#streamlines)).

### AstroBaryon

- `LinearLSQFitter` fits a surface or a line to 1,000 points or more in about half the time: a
  `Polynomial2D(2)` at a million points takes 0.21 s, where it took 0.37. **The last digits of such
  a fit change once**, for closer ones: against exact solutions the typical error is a third of what
  it was. Fits to fewer points keep every digit ([Cost](docs/reference/astrobaryon-fitting.md#cost),
  roadmap 4.2.14.16).
- **Builds of small programs are faster**, a fifth to a quarter for one that uses the library: 0.83
  s where a seven-line program with `SkyCoord` took 1.06, 0.32 s where the `find_stars` example took
  0.44. The library's functions are compiled on every core at once, and `baryon check` no longer
  looks for the lines of library files that a program does not use, 8 ms where a small program took
  20 (roadmap 2.42).
- Faster: leap seconds. `erfa.dat` takes 11 ns where it took 28 in 0.5.0, since the table is read in
  place and no longer written out by each call. Reading many UTC times from text takes 13% less time
  than in 0.5.0 on one core (roadmap 4.2.14.17).
- Faster: whatever reads the release's Earth orientation table, with the same values: it takes 0.5
  ms where it took 8. `t.ut1`, `t.sidereal_time(...)`, `AltAz(obstime=t, location=site)` and
  `get_body` read it at each use, so a script of a few altitudes runs in a third of the time ([Earth
  orientation data](docs/reference/earth-orientation.md), roadmap 4.2.18.62).
- Faster: a UTC time plus or minus many intervals, and the difference of UTC times, in a seventh of
  the time and with the same digits: a million times one second apart take 0.42 s on one core, where
  they took 2.8 ([Many times at once](docs/reference/astrobaryon-time.md#many-times-at-once),
  roadmap 4.2.18.62).
- A `DataFrame` column may have a unit, `parallax: Quantity[u.mas]`. Filtering, sorting, grouping,
  stacking and the inner join keep it, assigning converts to it, and `print` shows it in a second
  heading line ([decision 0100](docs/decisions/0100-frames-with-units-times-and-positions.md),
  roadmap 4.2.6.3).
- **[`astrobaryon.table`](docs/reference/astrobaryon-table.md)**: `Table.read` and `Table.write`
  read and write AstroPy's ECSV files, units included, and convert the file's unit to the field's.
  `columns={"color": "B-V"}` ties a field to a column of any name (roadmap 4.2.6.2 and 4.2.6.3).
- **`Table.info(path)`** lists a file's columns with their types, units, missing values and
  descriptions, and its notes. `info.struct("Star")` writes the struct and the `Table.read` call
  that read the file, to paste into a program (roadmap 4.2.6.8).
- **`Time`, `TimeDelta` and `SkyCoord` of many** answer `len(t)`, `t[i]`, `t[1:3]`, `t[mask]` and
  `t[order]`, and a `for` loop visits each. `times > start` and the other comparisons give one
  `bool` for each time (roadmap 4.2.6.9). `t.at(i)` stays.
- **A `DataFrame` column of times**, `seen: Time`: one scale, one format and one precision, kept by
  every operation, `shots[shots.seen > start]` and `sort_values("seen")` included. `Table.read` and
  `Table.write` keep the three in an ECSV file as AstroPy does, and a time that says more than a
  `Time` holds is an error ([reference](docs/reference/astrobaryon-table.md#columns-of-times),
  roadmap 4.2.6.4).
- **`TimeSeries.read(path, format="tess.fits")`**, and `"kepler.fits"`, reads a light curve into a
  `DataFrame` whose `time` column holds times, with the rows that have none dropped, as AstroPy does
  ([reference](docs/reference/astrobaryon-timeseries.md#timeseriesread), roadmap 4.2.6.10).
- **A `DataFrame` column of sky positions**, `place: SkyCoord`: one frame of reference, with
  distances, motions and times of observation kept row by row through every operation. Two frames of
  reference in one column stop the program. `Table.read` and `Table.write` keep the frame, equinox
  and time of observation in an ECSV file as AstroPy does, and positions that say more than the file
  or a `SkyCoord` holds are an error
  ([reference](docs/reference/astrobaryon-table.md#columns-of-positions), roadmap 4.2.6.5 and
  4.2.6.12).
- **`separation` and `position_angle` of many positions**, with one position, from one, or pair by
  pair, so `stars[stars.place.separation(center).degree < 1.0]` is a cone search. Each angle has
  AstroPy's bits, and 1,000,000 take 0.03 s on 4 cores against AstroPy's 0.10 s
  ([reference](docs/reference/sky-coordinate-arrays.md#comparing-many-positions), roadmap 4.2.6.13).
- `match_to_catalog_sky` and `search_around_sky` take a catalog whose stars were observed at
  different times when its frame, such as ICRS, has no time of its own. It stopped the program.
- The rest of `astropy.stats` in `astrobaryon.stats` (roadmap 4.2.9.6): the Akaike and Bayesian
  information criteria, `signal_to_noise_oir_ccd`, `binned_binom_proportion`, `SigmaClippedStats`,
  `biweight_midcovariance` and `biweight_midcorrelation`, `fold_intervals`, `cdf_from_intervals`,
  `histogram_intervals` and `interval_overlap_length`, and `RipleysKEstimator`
  ([reference](docs/reference/astrobaryon-stats-models.md)).
- **VOTable files**: `Table.read("gaia.vot")`, `Table.write` and `Table.info` take the format of the
  Gaia archive and VizieR, `.vot.gz` included, with its units. 300,000 rows of five columns read in
  0.52 s against AstroPy's 2.22, and write in 0.85 s against 5.2
  ([reference](docs/reference/votable-files.md), roadmap 4.2.6.6). `table_id=` chooses one table of
  a file that has several, by its number or its `ID` (roadmap 4.2.6.24).
- **FITS tables with units**: `Table.read("stars.fits")` converts each column from its `TUNITn` to
  the field's unit, `Table.write` writes the units as AstroPy does, and `Table.info` lists the
  columns. A unit, a time's scale or a position's frame that would be lost is an error
  ([reference](docs/reference/astrobaryon-table-fits.md), roadmap 4.2.6.7). `hdu=` of `Table.read`
  and `Table.info` chooses one table of a file that has several, by number or by name (roadmap
  4.2.6.23).
- **A column of times in a FITS table**: `Table.read` and `Table.write` keep every bit of each time
  and its scale, as AstroPy stores them, and read the dates other programs write
  ([reference](docs/reference/astrobaryon-table-fits.md#times-in-fits-files), roadmap 4.2.6.11).
  Seconds that count from a date in the header, as Chandra and NICER write them, are read as times
  too, with `MJDREFI`, `MJDREFF` and `TIMEZERO`, which AstroPy overlooks (roadmap 4.2.6.25). A row
  that counts past the calendar is a `ValueError` (roadmap 4.2.6.26).
- **A column of sky positions in a FITS table**: `Table.read` and `Table.write` keep the frame,
  equinox, distances, motions and times of observation, as AstroPy stores them
  ([reference](docs/reference/astrobaryon-table-fits.md#positions-in-fits-files), roadmap 4.2.6.14).
- `astrobaryon.convolution.convolve` of an image with NaN or masked pixels is faster, with the same
  results: 0.11 s on one core instead of 0.19 for a 5 by 5 kernel over 2048 by 2048 pixels, as fast
  as AstroPy. `deblend_sources` measures its result from the sources it split, not the whole image
  ([survey field](bench/photutils/survey/README.md), roadmap 4.7.38).
- **IPAC and fixed-width tables**: `Table.read(path, format="ascii.ipac")`, `Table.write` and
  `Table.info` take the tables of IRSA and the NASA Exoplanet Archive, with their units, and
  AstroPy's `ascii.fixed_width`, `ascii.fixed_width_two_line` and `ascii.fixed_width_no_header`. A
  character outside the columns is an error, where AstroPy drops it
  ([reference](docs/reference/fixed-width-tables.md), roadmap 4.2.6.15).
- More of `astropy.nddata` and `astropy.convolution` (roadmap 4.2.15.6): `block_reduce`,
  `block_replicate`, `reshape_as_blocks`, `add_array`, `subpixel_indices`, `interpret_bit_flags`,
  `bitfield_to_boolean_mask`, `fits_ccddata_reader` and `fits_ccddata_writer` in
  `astrobaryon.nddata` ([reference](docs/reference/astrobaryon-nddata.md#blocks-and-flags)), and
  `discretize_model` and `kernel_arithmetics` in `astrobaryon.convolution`
  ([reference](docs/reference/astrobaryon-convolution.md#what-it-holds)).
- Colour images in `astrobaryon.visualization` (roadmap 4.2.10.4): `make_lupton_rgb`, `make_rgb`,
  `LuptonAsinhStretch`, `LuptonAsinhZscaleStretch`, `LinearMapping`, `AsinhMapping` and
  `AsinhZScaleMapping`, written as PNG files with `filename=`; and `hist`, a histogram drawn with
  bins fitted to the data ([reference](docs/reference/astrobaryon-visualization.md#colour-images)).
- **`LombScargleMultiband`** in `astrobaryon.timeseries` finds the period of a star observed through
  several filters, fitting one signal the filters share and a correction for each, with AstroPy's
  `flexible` and `fast` methods ([Several
  filters](docs/reference/astrobaryon-lombscargle.md#several-filters), roadmap 4.2.9.7).
- **Time series as frames**: `start + steps * u.min` gives the times of an evenly sampled series,
  `times - start` the time since its start, and `TimeDelta` takes many intervals. The bins of
  `aggregate_downsample` keep the format of their times, so AstroPy's `TimeSeries` and
  `BinnedTimeSeries` files are read, and written so that AstroPy reads them back
  ([reference](docs/reference/astrobaryon-timeseries.md#making-and-saving-a-series), roadmap
  4.2.15.7).
- `astrobaryon.modeling.models` holds 23 more of AstroPy's models (roadmap 4.2.7.8): `Sine1D`,
  `Cosine1D`, `Tangent1D` and their inverses, `Exponential1D`, `Logarithmic1D`,
  `RedshiftScaleFactor`, `SmoothlyBrokenPowerLaw1D`, `Schechter1D`, `KingProjectedAnalytic1D`,
  `Plummer1D`, `Drude1D`, `Hermite1D`, `RickerWavelet1D`, `RickerWavelet2D`, `Lorentz2D`, `Disk2D`,
  `Ring2D`, `TrapezoidDisk2D`, `Ellipse2D` and `GeneralSersic2D`
  ([Models](docs/reference/astrobaryon-modeling.md#what-it-holds)).
- `astrobaryon.modeling.fitting` gains `SimplexLSQFitter` and `FittingWithOutlierRemoval`, which
  drops the points far from a fit and fits again
  ([Fitting](docs/reference/astrobaryon-fitting.md#dropping-outliers), roadmap 4.2.7.8).
- `fits.getval`, `fits.setval`, `fits.delval` and `fits.info` (roadmap 4.2.5.8) read or change one
  card of a FITS file and list what a file holds, as AstroPy's do
  ([reference](docs/reference/data-files.md#changing-and-listing-a-file)).
- **CDS and AAS tables**: `Table.read(path, format="ascii.cds")` and `"ascii.mrt"` take the tables
  of the CDS and the machine-readable ones of the AAS journals, with their units and missing values,
  and `Table.write` with `"ascii.mrt"` writes them so that every number reads back, which AstroPy's
  do not always. `readme="ReadMe"` reads a table that the `ReadMe` of its catalog describes, as most
  of VizieR has them ([reference](docs/reference/machine-readable-tables.md), roadmap 4.2.6.16 and
  4.2.6.17).
- A time series of a million rows, from `Time` to BJD_TDB, `AltAz` and airmass, takes 0.65 s on one
  core instead of 1.09, with the same digits: building a `Time` of many numbers is three times as
  fast, `light_travel_time` a quarter faster and `AltAz` about twice as fast (roadmap 4.2.17.1 and
  4.2.17.2).
- A `SkyCoord` of a million directions goes into `AltAz` at one time in 0.12 s on one core, where it
  took 0.28 s, and in 0.05 s on 4, with the same digits (roadmap 4.2.17.2).
- **`fits.open`** lists the HDUs of a FITS file, for reading, as AstroPy's does: `hdul[1]`,
  `hdul["SCI"]`, `hdul["SCI", 2]`, loops, `with`, and each HDU's `header`, `name`, `ver` and
  `is_image`. `image: Array[f32, 2] = hdul[1].data` reads its image, and `stars: DataFrame[Star] =
  hdul["CAT"].data` its table, from the file on each use; `baryon check` warns of one repeated in a
  loop ([reference](docs/reference/data-files.md#opening-a-file), roadmap 4.2.19.2).
- `astrobaryon.coordinates` gains AstroPy's functions of angles and points: `angular_separation`,
  `position_angle`, `offset_by`, `cartesian_to_spherical`, `spherical_to_cartesian`,
  `rotation_matrix`, `is_rotation_or_reflection`, `golden_spiral_grid`,
  `uniform_spherical_random_surface` and `get_icrs_coordinates`; the constellation a position is in,
  `get_constellation`; and matching by the distance in space, `match_coordinates_3d` and
  `search_around_3d`, with their `SkyCoord` methods. All but the random points are AstroPy 8.0.3's
  to the last bit ([reference](docs/reference/sky-functions.md), roadmap 4.2.18.1).
- `SkyOffsetFrame`, the frame of offsets from a target, and `SkyCoord`'s `skyoffset_frame`,
  `spherical_offsets_to`, `spherical_offsets_by` and `directional_offset_by`, for one position or
  many, AstroPy 8.0.3's to the last bit. An origin keeps its equinox, time and place, which AstroPy
  forgets ([reference](docs/reference/sky-offsets.md), roadmap 4.2.18.3).
- Tile-compressed FITS images read faster: the `RICE_1` decoder takes several bits at once and tiles
  are decoded on every core. A 2048 by 2048 image of dithered `f32`s takes 0.06 s instead of 0.12
  ([reference](docs/reference/fits-compressed.md), roadmap 4.2.5.9).
- **FITS files of several HDUs**, made with AstroPy's names: `fits.PrimaryHDU(image, header)`,
  `fits.ImageHDU(image, name="SCI")`, `fits.BinTableHDU(frame, name="STARS")`,
  `fits.HDUList([...])`, `hdul.append(hdu)` and `hdul.writeto(name, overwrite=True)`, which also
  writes the HDUs `fits.open` gave. The files are AstroPy's byte for byte
  ([reference](docs/reference/data-files.md#writing-a-file-of-several-hdus), roadmap 4.2.19.4).
- Nine more of AstroPy's unit equivalencies: `u.beam_angular_area`, `u.pixel_scale`,
  `u.plate_scale`, `u.zero_point_flux`, `u.thermodynamic_temperature`, `u.magnetic_flux_field`,
  `u.doppler_redshift`, `u.logarithmic` and `u.molar_mass_amu`, AstroPy 8.0.3's to the last bit
  ([reference](docs/reference/astrobaryon-units.md#scales-of-a-telescope-and-constants)); and
  `cosmology_equal` in `astrobaryon.cosmology`
  ([reference](docs/reference/astrobaryon-cosmology.md#comparing-two-cosmologies), roadmap
  4.2.18.4).
- `fit_wcs_from_points` in `astrobaryon.wcs.utils`: the world coordinate system of an image from
  stars of known position, with a SIP distortion when asked, within 4e-11 degrees of AstroPy
  8.0.3's; `pixel_to_pixel`, the pixels of one image in another; `celestial_frame_to_wcs`,
  `is_proj_plane_distorted`, `non_celestial_pixel_scales` and `local_partial_pixel_derivatives`; and
  images in FK4 give and take `SkyCoord`s
  ([reference](docs/reference/astrobaryon-wcs.md#fitting-a-system-to-stars), roadmap 4.2.18.5).
- `return_status=True` in `IERS_A`'s `ut1_utc` and `pm_xy` says whether a value is final, measured
  or predicted, with AstroPy's codes, `FROM_IERS_B` to `TIME_BEYOND_IERS_RANGE`
  ([reference](docs/reference/earth-orientation.md#how-a-value-is-found), roadmap 4.2.18.6).
- **`HADec`**, the hour angle and declination an equatorial mount points by, from and to every other
  frame, with refraction, and `SkyCoord` made from what an instrument reads, `SkyCoord(az=...,
  alt=..., frame=AltAz(...))` or `SkyCoord(ha=..., dec=..., frame=HADec(...))`, one position or a
  night's log of them, AstroPy 8.0.3's to the bit ([reference](docs/reference/sky-pointing.md),
  roadmap 4.2.18.7).
- The lines most AstroPy programs begin with, as AstroPy writes them: `SkyCoord(ra=10.684,
  dec=41.269, unit="deg")` from plain numbers or arrays, `SkyCoord("00 42 44.3 +41 16 09",
  unit="hourangle,deg")` from one text, `EarthLocation(lat=30.0 * u.deg, lon=-100.0 * u.deg,
  height=1000.0 * u.m)`, `Time.now()`, and an angle's `hms`, `dms` and `signed_dms`
  ([positions](docs/reference/sky-coordinates.md#making-a-position),
  [angles](docs/reference/angles-and-locations.md#angles), roadmap 4.2.18.10).
- **`TETE` and `TEME`**, the apparent right ascension and declination an almanac prints and the
  frame satellite orbits come in, from and to every other frame, and `SkyCoord` made in a frame of a
  time from what the program has there: `SkyCoord(ra=..., dec=..., frame=TETE(obstime=t))`, or
  `SkyCoord(x=..., y=..., z=..., frame=TEME(obstime=t))`, whose `earth_location` in `ITRS` is the
  ground below a satellite ([reference](docs/reference/sky-of-date.md), roadmap 4.2.18.8 and
  4.2.18.9).
- **`Distance`**, from a length, a parallax, a distance modulus or a redshift, one or many, and
  `SkyCoord(..., distance=Distance(parallax=p))`; and `concatenate`, which joins the positions of
  several `SkyCoord`s in one ([distances](docs/reference/angles-and-locations.md#distances),
  [joining](docs/reference/sky-coordinate-arrays.md#joining-positions), roadmap 4.2.18.11 and
  4.2.18.12).
- **`units.allclose` and `units.isclose`**: whether quantities agree within a tolerance, each in its
  own unit; units of different kinds are a compile error
  ([reference](docs/reference/astrobaryon-units.md#comparing-within-a-tolerance), roadmap
  4.2.18.13).
- **`LSRK`, `LSRD` and `LSR`**, the local standards of rest of radio astronomy
  ([reference](docs/reference/sky-frames.md#at-rest-among-the-stars), roadmap 4.2.18.15).
- **FITS files changed in place**, as AstroPy changes them: `fits.append(name, image, header)`,
  `fits.update(name, image, header, "SCI")`, `hdu.data = image`, `hdul.insert(1, hdu)`, `hdul["SCI"]
  = hdu`, `del hdul[2]`, and `header.update(other)`, which adds the cards of a cutout's WCS
  ([reference](docs/reference/data-files.md#changing-the-hdus-of-a-file), roadmap 4.2.19.5).
- **[Five AstroPy programs in Baryon](docs/reference/astropy-programs.md)**, side by side with the
  same output: an observing plan, proper motions, a catalog match, a light curve and image cutouts,
  with every line that has to change and why (roadmap 4.2.18.20).
- **A night or a light curve at once**: `get_sun(times)`, `get_body("moon", times, site)` and one
  star's `transform_to(frame)` in the frame of many times give a position for each
  ([reference](docs/reference/sky-bodies.md#at-many-times), roadmap 4.2.18.16); many times and many
  intervals add, subtract, scale and divide by a period; and `light_travel_time` takes many times
  toward one star and `"heliocentric"`
  ([reference](docs/reference/astrobaryon-time.md#arithmetic-and-comparisons), roadmap 4.2.18.18).
- **`angle.to(u.arcsec)`, `interval.to(u.min)` and `distance.to(u.Mpc)`** read an `Angle`, a
  `TimeDelta` and a `Distance` in any unit, `apart < 1.0 * u.arcsec` compares them, and
  `angles[mask]` chooses among many
  ([reference](docs/reference/angles-and-locations.md#reading-in-any-unit), roadmap 4.2.18.18).
- `SkyCoord.to_string("hmsdms", precision=2)`, motions beside angles given as text, and an equinox
  given as a `Time` ([reference](docs/reference/sky-coordinates.md#reading-a-position), roadmap
  4.2.18.19).
- **Proper motions and radial velocities go through a transform** between ICRS, FK5, FK4, Galactic,
  Supergalactic, the barycentric ecliptics, offset frames and Galactocentric,
  `star.galactic.pm_l_cosb`, with `v_x`, `v_y` and `v_z` in the last, and many positions have
  `pm_ra_cosdec`, `pm_dec` and the rest and `radial_velocity` to read. Reading one stopped the
  program before. `star.radial_velocity_correction(obstime=t, location=site)` gives what the Earth's
  motion adds to a measured velocity ([reference](docs/reference/sky-velocities.md), roadmap
  4.2.18.14 and 4.2.18.17).
- **Times and positions in VOTable files**: `Table.write` keeps the scale of a `Time` column and the
  frame of a `SkyCoord` column, which AstroPy refuses to write, and `Table.read` makes a `Time` of
  an archive's times, Gaia's `TCB` days from 2455197.5 included
  ([reference](docs/reference/votable-files.md#times-and-positions), roadmap 4.2.6.18).
- **Times from a column and in order**: `Time(log.date_obs)` takes a column of texts, a `Time` of
  many has `min`, `max`, `mean`, `sort`, `argsort`, `argmin` and `argmax`, and `agg(first=("start",
  "min"))` finds the earliest time of each group ([three whole
  programs](docs/reference/astropy-table-programs.md), roadmap 4.2.6.19).
- **Positions, angles, times, distances and places print AstroPy's text**: `print(c)` is `<SkyCoord
  (ICRS): (ra, dec) in deg` and the numbers, `print(c.ra)` `10d41m04.488s`, `print(t)` `2026-01-10
  21:00:00.000`, and `f"{c.ra:.3f}"` `10.685 deg`, one or many
  ([reference](docs/reference/printing-sky-values.md), roadmap 4.2.18.23).
- The TESS period search, a whole program to read and run: it searches a thousand real light curves
  for repeating waves and transits, beside the same program in AstroPy
  ([bench/applications/tess](bench/applications/tess/README.md)).
- **Angles and distances add, subtract, multiply and divide**: `b.ra - a.ra`, `a + 3.0 * u.arcmin`,
  `2.0 * a`, `-a` and `d1 - d2`, one or many, with AstroPy's numbers, and a `Distance`, two
  longitudes or two latitudes compare
  ([reference](docs/reference/angles-and-locations.md#arithmetic), roadmap 4.2.18.24).
- **`w.calc_footprint()`** gives the four corners of an image on the sky, and a `WCS` keeps the date
  of the observation, `w.wcs.dateobs` and `w.wcs.mjdobs`, which `to_header` writes, as in AstroPy
  ([reference](docs/reference/astrobaryon-wcs.md#writing-a-header), roadmap 4.2.18.25).
- **`Time` gives sidereal time and reads and writes patterns:** `sidereal_time`,
  `earth_rotation_angle`, `strftime`, `strptime`, `isclose` and `abs(t1 - t2)`, each as AstroPy's,
  and `Time([60310.5, 60311.5], format="mjd")` takes a list
  ([reference](docs/reference/astrobaryon-time.md#sidereal-time-and-patterns), roadmap 4.2.18.26).
- **Functions of quantities**, as in AstroPy: `math.sqrt(G * M / r)`, `math.sin(30.0 * u.deg)`,
  `math.exp(-h * nu / (k * T))`, `min`, `max`, `round`, `%` and `//` of values with a unit, and an
  array's `var`, `dot` and `clip`. `q.si`, `q.cgs` and `q.decompose()` change the system of units,
  and `f"{q:latex}"` and `unit.to_string("unicode")` write AstroPy's LaTeX and Unicode
  ([reference](docs/reference/quantity-functions.md), roadmap 3.35.1).
- **FITS tables made of columns**, with AstroPy's names: `fits.Column(name="flux", format="E",
  array=fluxes)`, `fits.ColDefs`, `fits.BinTableHDU.from_columns(columns)` and `hdul[1].columns`,
  whose names and formats can be chosen while the program runs. The files are AstroPy's byte for
  byte ([reference](docs/reference/fits-tables.md#tables-made-of-columns), roadmap 4.2.19.7).
- `header.copy(strip=True)`, `header.strip()` and `len(header)`, as AstroPy's.
- **`fits.FITSDiff`** tells what differs between two FITS files, with AstroPy's options and its
  report letter for letter, and `fits.HDUDiff`, `fits.HeaderDiff` and `fits.printdiff` with it
  ([reference](docs/reference/fits-compare.md), roadmap 4.2.19.9).
- **FITS headers edited as in AstroPy**: `header.set("GAIN", 1.5, after="EXPTIME")`,
  `header.pop("LATPOLE")`, `header.extend(cards)`, `header.clear()`, `del header["OBSERVER"]`, `for
  keyword in header:`, the wildcards of `places: fits.Header = header["CR*"]`, and `notes: list[str]
  = header["HISTORY"]` ([reference](docs/reference/fits-headers.md#methods), roadmap 4.2.19.10).
- **Stacks of images** in `sigma_clip` and `SigmaClip`, and `sigma_clipped_stats(stack, axis=0)`,
  which combines exposures without their cosmic rays, with AstroPy's bits
  ([reference](docs/reference/astrobaryon-stats.md#combining-images), roadmap 4.2.19.10).
- `from astrobaryon.modeling import models, fitting`: a module of a standard package is imported
  from the package, as in Python.
- [Five AstroPy data programs in Baryon](docs/reference/astropy-data-programs.md), each beside the
  AstroPy program that prints the same text.
- **`print(fitted_model)`** writes AstroPy's text, the expression, the models and the table of
  parameters, for every model and compound; so do `print` of a parameter, of `SigmaClip`, of a FITS
  table's `columns` and of one column, a header and a card, and `f"{header!r}"` lists a header's
  cards a line each ([reference](docs/reference/astrobaryon-modeling.md#printing-a-model), roadmap
  4.2.19.11).
- **`Tabular1D` and `Tabular2D`** make a table of values a model, such as a filter's transmission,
  with AstroPy's bits, `inverse` and choices outside the table
  ([reference](docs/reference/astrobaryon-modeling.md#tables-as-models), roadmap 4.2.19.12).
- **`hdu.section`** reads a part of a FITS image and leaves the rest in the file, as in AstroPy:
  `cutout: Array[f32, 2] = hdul[1].section[4000:4100, 4000:4100]`; and `fits.table_to_hdu` makes an
  HDU of a table ([reference](docs/reference/data-files.md#reading-a-part-of-an-image), roadmap
  4.2.19.13).
- **`DogBoxLSQFitter` and `LMLSQFitter`** fit models by SciPy's `least_squares` as AstroPy's do, and
  `FittingWithOutlierRemoval` takes them; `AstropyDeprecationWarning` is there to filter
  ([reference](docs/reference/astrobaryon-fitting.md#the-fitters), roadmap 4.2.19.14).
- **A unit can be given by itself**, as AstroPy's programs do: `Angle(1.0, u.deg)`, `Distance(8.2,
  u.kpc)`, `CCDData(image, unit=u.adu)` and `SkyCoord("00 42 44 +41 16 09", unit=(u.hourangle,
  u.deg))`. The names, `"deg"` and `"hourangle,deg"`, work as before
  ([reference](docs/reference/angles-and-locations.md), roadmap 4.2.18.28).
- **`SkyCoord` compares and moves as AstroPy's does**: `a.separation_3d(b)`, `a == b` and `a != b`,
  one or many, `star.apply_space_motion(dt=10.0 * u.yr)`, and `directional_offset_by` with the
  angles `position_angle` and `separation` give
  ([reference](docs/reference/sky-coordinates.md#comparing-two-positions), roadmap 4.2.18.30).
- **A list of numbers times or divided by a unit is an array**, `[10.0, 20.0] * u.deg`, as in
  AstroPy; `[1, 2] * 3` still repeats the list ([decision
  0112](docs/decisions/0112-a-list-beside-a-unit.md),
  [reference](docs/reference/units.md#quantities-and-their-types), roadmap 4.2.18.29).
- **FITS files changed in place** with `fits.open(name, mode="update")`, `hdul.flush()` and
  `hdul.close()`, as in AstroPy. A crash or a full disk halfway loses nothing: small header changes
  are written card by card, and anything else is a new file that takes the old one's place once it
  is whole ([reference](docs/reference/fits-updates.md), roadmap 4.2.19.16).
- **Writing over a FITS file keeps the old one until the new one is whole.** `fits.setval`,
  `delval`, `append`, `update` and every `writeto(..., overwrite=True)` left half a file when the
  disk filled up or the program was killed. `fits.setval` in a file of 256 MB now takes 0.5 ms, from
  250 ([reference](docs/reference/fits-updates.md#the-calls-that-write-in-one-step), roadmap
  4.2.19.17).
- **`ccdproc` reduces a camera's raw frames**, with the names and the numbers of ccdproc 2.5.1:
  overscan, bias, dark, flat, gain and an uncertainty for each pixel, many frames combined to one,
  cosmic rays and bad pixels. A part of a `CCDData` is `ccd[:, 2048:]`. The two reductions of
  AstroPy's CCD guide are on a page in both languages ([ccdproc](docs/reference/ccdproc.md), [the
  guide](docs/reference/ccd-reduction-guide.md), roadmap 4.2.15.8).
- **A FITS viewer** among the example programs, [`fits_viewer.byn`](docs/examples/fits_viewer.byn):
  stretch and limits, zooming, the value and the place in the sky under the mouse, and a star's flux
  on a click ([its page](docs/guide/astronomy-viewer.md), roadmap 4.6.10.3).
- **Quantities keep their unit inside a list, a tuple, a dictionary or a struct**: `print([3.0 *
  u.km])` writes `[3.0 km]`, where it wrote `[3.0]` (roadmap 3.35.4).
- **`u.Quantity(value, unit)`, `u.def_unit` inside a function, and AstroPy's imperial units**:
  `u.imperial.mile`, `lb`, `gallon`, `psi` and the other 56 names, with `u.temperature()` to and
  from degrees Fahrenheit. `u.Quantity[u.km]` in an annotation works as in AstroPy
  ([Units](docs/reference/units.md#making-one-with-quantity), [Imperial
  units](docs/reference/astrobaryon-units.md#imperial-units), roadmap 3.35.3).
- **The tutorials of learn.astropy.org in Baryon**: a page says how far each of the 28 goes and
  shows four whole programs beside AstroPy's. For them, `fits.open` accepts `memmap=`, `Linear1D`
  has its `inverse`, and `imshow` on a sky plot takes `origin="lower"`
  ([reference](docs/reference/astropy-tutorials.md), roadmap 4.2.19.21).
- `integrate.trapezoid` of quantities gives the integral in the product of their units, as NumPy's
  does with AstroPy's ([The rules](docs/reference/integration.md#the-rules), roadmap 4.2.19.24).
- **Questions of a unit**: `u.J.physical_type == "energy"` and `== "work"` both hold, as in AstroPy;
  `q.unit == u.km` compares two units; and an equivalency needs no name, `q.to(u.pc, u.parallax())`
  ([Functions of quantities](docs/reference/quantity-functions.md#the-kind-of-a-unit), roadmap
  3.35.8).
- **`SkyCoord` from lists**, `SkyCoord([1, 2, 3], [-30, 45, 8], unit="deg")`, from lists of texts,
  from galactic numbers by name, and in a frame given as an object, `frame=FK5(equinox="J1975")`;
  many positions given in order take one `obstime`
  ([reference](docs/reference/sky-coordinate-arrays.md), roadmap 4.2.18.31).
- **`Angle`, `Longitude` and `Latitude` from lists** of numbers and of texts, `Angle(["10d",
  "2h"])`, and from another angle ([reference](docs/reference/angles-and-locations.md), roadmap
  4.2.18.32).
- **Times joined, ordered and averaged**: `Time([start, end])`, `Time(t, format="mjd", scale="tt")`,
  `t.copy(format="isot")`, and `min`, `max`, `mean`, `sort`, `argmin`, `argmax`, `argsort`, `shape`
  and `size` of many ([reference](docs/reference/astrobaryon-time.md#many-times-at-once), roadmap
  4.2.18.33).
- **More arithmetic on `TimeDelta`**: from a list, times an array, `step * Array.arange(0.0, 60.0)`,
  over another interval, plus and minus a quantity, one with many, and many compared with each other
  ([reference](docs/reference/astrobaryon-time.md#many-times-at-once), roadmap 4.2.18.34).
- **A frame prints as AstroPy writes it**, `<FK5 Frame (equinox=J1975.000)>`, not as its fields, and
  has its `equinox` ([reference](docs/reference/printing-sky-values.md), roadmap 4.2.18.35).
- `wrap_at` and `to_string` of many angles, `a.wrap_at(180 * u.deg)` and `a.wrap_at("180d")`, and
  `d[1:3]`, `d[mask]`, `d[order]` and `Distance([1.0, 2.0], u.kpc)` of many distances
  ([reference](docs/reference/angles-and-locations.md#many-angles), roadmap 4.2.18.42).
- `print(w)` of a `WCS` writes AstroPy's list of its keywords
  ([reference](docs/reference/astrobaryon-wcs.md#mapping-points), roadmap 4.2.18.41).
- **Units written as text in the program**, as AstroPy code writes them: `q.to("km / s")`,
  `q.to_value("m")`, `5 * u.Unit("erg / (s cm2)")` and `u.Quantity("3 m/s")` are read while the
  program is compiled, with the types and the speed of `u.km / u.s`, and a misspelled unit is an
  error at the text ([Units written as text](docs/reference/units.md#units-written-as-text), roadmap
  3.35.9). `u.Quantity(21.1, u.cm)` may be a module-level constant.
- `fits.writeto` and `fits.getdata` of plain images turn several numbers at a time: a 2048 by 2048
  image of `f64`s is written over an old file in 14 ms, where it took 93, and read in 21, where it
  took 35; one of `i16`s is written in 3 ms, where it took 19, and read as `f64`s in 13, where it
  took 54. The files and the pixels are the same. An old file that is written over is replaced by a
  new one with its permissions, unless it is a link or has a second name ([FITS
  files](docs/reference/data-files.md#fits-files), roadmap 4.2.5.7).
- Faster: `convolve_fft` does less work twice, with the same digits. On one core a 2048 by 2048
  image takes 0.84 s, where it took 1.36 (AstroPy 0.73), and on four 0.33 s, where it took 0.59
  (0.80). A line of a million values takes 0.45 s on one core, where it took 2.5 ([Convolution by
  transforms](docs/reference/astrobaryon-convolution.md#cost), roadmap 2.24).
- `LombScargle`'s `"fast"` method is 2.7 times faster than it was: 30 ms for the same star, against
  55 ms in AstroPy. Every method keeps more digits on a long light curve, where its peaks' heights
  are now as close to the exact ones as AstroPy's ([Lomb-Scargle
  cost](docs/reference/astrobaryon-lombscargle.md#cost), roadmap 4.2.14.11).
- **A tuple of quantities written out converts item by item,** as a quantity alone does, so
  `Cutout2D(image, position, (1.0 * u.arcmin, 30.0 * u.arcsec), wcs=w)` works ([Where a unit is
  converted](docs/reference/units.md#where-a-unit-is-converted-for-you), roadmap 4.2.19.6).
- A `WCS` maps many points on every core, with the same results: a million pixels to the sky take
  0.05 s on four cores, where they took 0.19 s, and back 0.04 s, where they took 0.17; with a SIP
  distortion 0.06 s and 0.10 s, where they took 0.25 and 0.54. On one core they take 12 to 50% less
  time ([WCS cost](docs/reference/astrobaryon-wcs.md#cost), roadmap 4.2.14.13).
- `ImageNormalize` and the image stretches of `astrobaryon.visualization` run on every core: zscale
  limits with an asinh stretch take 0.03 s for a 2048 by 2048 image, where they took 0.17 s (roadmap
  4.2.9.8 and 4.2.14.15).
- `BoxLeastSquares` tries its periods on every core, with the same results: a light curve of 16,556
  points at 8,000 periods takes 0.12 s on four cores, where it took 0.44 s ([BLS
  cost](docs/reference/astrobaryon-bls.md#cost), roadmap 4.2.9.9).
- **FITS images read on every core.** `hdu.data`, `fits.getdata` and the rows of `hdu.section[...]`
  go from the file into the array in one step: on 4 cores a 256 MB image takes 40 ms, from 90, and
  2,000 of its 8,000 rows 12 ms, from 48
  ([reference](docs/reference/data-files.md#reading-a-part-of-an-image), roadmap 4.2.19.15).
- `BoxLeastSquares`' `"fast"` method is faster than AstroPy's compiled C, with the same answers to
  the bit: one star's light curve from a TESS sector takes 1.82 s on one core against 3.16 s, where
  Baryon was 1.25 times slower, and 1.93 s against 3.63 with `objective="snr"` ([BLS
  cost](docs/reference/astrobaryon-bls.md#cost), roadmap 4.2.14.9, 4.2.14.11 and 4.2.14.12).
- Pixels to sky positions and back, separations of many positions and `search_around_sky` are faster
  again, with the same results. On one core a million pixels take 0.06 s, where they took 0.17, and
  back the same; a million separations 0.05 s from 0.12; and the pairs within 0.2 degrees in two
  sets of 100,000 positions 0.12 s from 0.30 ([Cost](docs/reference/sky-matching.md#cost), roadmap
  4.2.14.14).
- **Gzipped FITS files**, `.fits.gz`, as archives give them out: `fits.open`, `getdata`,
  `getheader`, `info` and `Table.read` read one as it is, whatever its name, as AstroPy does. A
  damaged one is an error ([Gzipped files](docs/reference/data-files.md#gzipped-files), roadmap
  4.2.19.29).
- **`ccd.header` and `ccd.to_hdu()` of a `CCDData`**, as in AstroPy: `exposure: float =
  ccd.header["EXPTIME"]` reads a card, and `to_hdu` gives the HDUs that `write` writes, to change or
  to put in a file with others. `ccd.header` is to read; a change to it is an error that says to
  change `ccd.meta`. Also `ccd.size`, `ccd.ndim`, `CCDData.read(name, hdu="SCI")`,
  `key_uncertainty_type=` in `read` and `write`, and None for a mask or an uncertainty to leave out
  ([reference](docs/reference/astrobaryon-nddata.md#the-header-and-the-hdus), roadmap 4.2.19.30).
- **More of AstroPy's small methods on sky and time values**: `t.delta_ut1_utc` and
  `t.get_delta_ut1_utc()`, the time formats `galexsec` and `stardate`, `a.is_within_bounds("0d",
  "360d")`, many angles compared with many, `EarthLocation.from_geocentric`, `to_geocentric` and
  `geocentric`, `z` and `compute_z()` of many distances, `spherical_offsets_to` and
  `spherical_offsets_by` from each of many positions, and `isscalar`, `ndim`, `size` and `shape`
  ([times](docs/reference/astrobaryon-time.md#reading-a-time), [angles and
  places](docs/reference/angles-and-locations.md),
  [offsets](docs/reference/sky-offsets.md#offsets-without-naming-the-frame), roadmap 4.2.18.45).
- **`HeliocentricEclipticIAU76`**, the frame in which JPL Horizons and the Minor Planet Center give
  orbits, and **`GalacticLSR`**, `LSR` with Galactic axes
  ([reference](docs/reference/sky-frames.md), roadmap 4.2.18.46).
- **`stats.median` of a stack of images along an axis**, `median(frames, axis=0)`, several
  percentiles in one call, `percentile(a, [16.0, 50.0, 84.0])`, and NumPy's `nansum`, `nanmean`,
  `nanstd`, `nanmin`, `nanmax`, `nanmedian` and `nanpercentile`, which leave out NaNs
  ([Statistics](docs/reference/statistics.md#leaving-out-nans), roadmap 4.2.19.31).
- Small names of AstroPy that everyday scripts use: `LinearLSQFitter(calc_uncertainties=True)` finds
  the covariance of a linear fit, `fit_info.param_cov`, and the other least-squares fitters, which
  always find it, take the argument too; `WCS.footprint_contains(coord)`,
  `w.proj_plane_pixel_scales()` and `w.proj_plane_pixel_area()`; `max`, `min`, `argmax` and `argmin`
  of an `Angle`, `Latitude` or `Longitude` that holds many, so `altaz.alt.argmax()` is when a star
  stands highest; `print(cosmo)` writes AstroPy's text; and `errorbar` takes `alpha=` (roadmap
  4.2.19.33).
- **`WCS` reads spectral cubes and radio images**, headers of 3 or more axes: `w.celestial`,
  `w.sub([1, 2])` or `WCS(header, naxis=2)` gives the image's system. Solar images, whose axes are
  in arcseconds, are read too. All raised `ValueError` before
  ([reference](docs/reference/astrobaryon-wcs.md#cubes-and-radio-images), roadmap 4.2.18.48).
- **13 more map projections in `WCS`**: Mollweide `MOL`, `SFL`, `PAR` and HEALPix's `HPX` for maps
  of the whole sky, `ZPN` of the VISTA and UKIRT cameras, the slant `SIN` and `NCP` of
  interferometers, `CYP`, `PCO`, `BON` and the conics `COP`, `COE`, `COD` and `COO`. They raised
  `ValueError` before ([reference](docs/reference/astrobaryon-wcs.md#making-a-system), roadmap
  4.2.18.50).
- **`WCS` maps the points of spectra and cubes**: `w.pixel_to_world_values(channel)` for one axis,
  `(x, y, z)` for three, and arrays with a row for each point for any number; `w.spectral` takes the
  spectrum's axis out of a cube. Wavelengths, frequencies and velocities come in metres, hertz and
  metres per second whatever the header's unit, as in AstroPy
  ([reference](docs/reference/astrobaryon-wcs.md#spectra-and-the-points-of-a-cube), roadmap
  4.2.18.49).
- **`WCS` reads the TPV distortion** of DECam, PTF and other survey images solved with SCAMP, under
  its own name and in older headers as `TAN` with `PVi_5` or higher. It raised `ValueError` before,
  and `CCDData.read` left `wcs` as None
  ([reference](docs/reference/astrobaryon-wcs.md#the-distortion-of-survey-cameras), roadmap
  4.2.18.47).
- **`WCS(header, hdul)` reads the lookup-table distortions** of Hubble's images, `CPDISi` and
  `D2IMDISi`, with `minerr=` to leave out small ones; every method that goes through SIP goes
  through them, and `Cutout2D` moves them with its corner
  ([reference](docs/reference/astrobaryon-wcs.md#lookup-tables), roadmap 4.2.18.57).
- **An `Angle` holds arcminutes, arcseconds, `mas` and `uas`**, as in AstroPy: `Angle(30.0,
  "arcmin")`, `Angle(2.5 * u.arcsec)`, `Angle("5m")`, and `SkyCoord` and `Longitude` take these
  units. They raised `ValueError` or were a compile error
  ([reference](docs/reference/angles-and-locations.md), roadmap 4.2.18.58).
- `Angle(c.ra)` and `Angle(c.dec)` give the plain angle of a `Longitude` and a `Latitude`, one or
  many, so the two can be added (roadmap 4.2.18.59).
- **What an observer's first scripts write**, as in AstroPy: `sin`, `cos` and `tan` of an `Angle`, a
  `Longitude` or a `Latitude`, and `mean()` of many ([Sines and
  cosines](docs/reference/angles-and-locations.md#sines-and-cosines)); a site from texts,
  `EarthLocation(lat="52d09m16s", lon="4d29m01s")`; positions from a table of two columns,
  `SkyCoord(w.calc_footprint(), unit="deg")`; and `a.is_equivalent_frame(b)` (roadmap 4.2.18.60).
- **A `Time` made from a `datetime`**, or from a list of them, as in AstroPy: `Time(datetime(2025,
  1, 15, 8))`, with or without a `tzinfo`; and `t.to_datetime(timezone)`, the time on that zone's
  clock ([To and from `datetime`](docs/reference/astrobaryon-time.md#to-and-from-datetime), roadmap
  4.2.18.61).
- **`data, header = fits.getdata(path, header=True)`**, the image and the header of its HDU in one
  line, as in AstroPy. `getheader` read the header apart
  ([page](docs/reference/data-files.md#fits-files), roadmap 4.2.5.10).
- **Positions and angles from a table's columns of text**, as in AstroPy: `SkyCoord(stars.ra,
  stars.dec, unit=(u.hourangle, u.deg))`, and `Angle`, `Longitude` and `Latitude` of a column. They
  took lists of texts only ([Arrays of positions](docs/reference/sky-coordinate-arrays.md), roadmap
  4.2.18.63).
- `image.arc`, `image.chord`, `image.pieslice` and `image.polygon`, which cover the same pixels as
  Pillow's `ImageDraw` and take the same colours as `ellipse`. Angles are in degrees, clockwise from
  the right (roadmap 4.8.62).
- **Logarithmic colors, and markers with their own sizes and edges**: `norm="log"` in `imshow`,
  `pcolormesh`, `hist2d` and `scatter`, with the values on the colorbar; `ax.scatter(x, y, s=areas,
  edgecolors="k", facecolors="none")`. `WCSAxes.scatter_coord` takes the edges too, for a ring on a
  finder chart. The colorbar of an image drawn with `imshow_norm` shows the image's values, where it
  showed 0 to 1. A plain `scatter` marker's edge is 1 point wide, as matplotlib's is, where it was
  1.5 ([Logarithmic colors](docs/reference/plot-fields.md#logarithmic-colors), [Sizes and
  edges](docs/reference/plotting.md#sizes-and-edges), roadmap 3.15.19).
- Release builds of small programs with tables or FITS files take less time on four cores, and the
  programs run as fast as before: one that prints a CSV file builds in 0.6 s where it took 1.4, one
  that groups it in 1.5 s where it took 3.5, and one that prints a FITS header in 0.9 s where it
  took 2.6 ([`baryon build`](docs/reference/commands.md#baryon-build), roadmap 2.53).
- `Table.read` and `Table.write` of `astrobaryon.table` take plain CSV files, by the ending `.csv`
  or `format="csv"`, and `Table.info` says what is in one. A CSV file holds no units, so a column
  with a unit, times or positions is an error that names it, where AstroPy drops the unit without a
  word ([reference](docs/reference/astrobaryon-table.md#plain-csv-files), roadmap 4.2.6.22).
- `StokesCoord` and `StokesSymbol`: the Stokes parameters of a radio cube's planes by their FITS
  numbers or letters, `cube[StokesCoord([1, 2, 3, 4]) == "Q"]` ([Stokes
  parameters](docs/reference/sky-functions.md#stokes-parameters), roadmap 4.2.18.65).
- The other coordinate systems of a FITS header: `WCS(header, key="A")`, `find_all_wcs`,
  `to_header(key=)`, axis names and titles (`CNAMEi`, `WCSNAME`), `add_stokes_axis_to_wcs`, and what
  each axis is, `w.world_axis_physical_types` and its kin and `wcs_info_str(w)` ([other
  systems](docs/reference/astrobaryon-wcs.md#the-other-systems-of-a-header), roadmap 4.2.18.66).
- More of `astropy.visualization.wcsaxes`: `SphericalCircle` and `Quadrangle` draw a circle or a box
  of the sky as it lies on the image, `add_beam` and `add_scalebar` put a telescope's beam and a
  scale bar in a corner, and `ax.get_transform(frame)`, `WCSPixel2WorldTransform` and
  `WCSWorld2PixelTransform` turn many positions between sky and pixels
  ([reference](docs/reference/astrobaryon-sky-axes.md#circles-fields-the-beam-and-a-scale-bar),
  roadmap 4.2.10.5).
- **Splines and halos** in `astrobaryon.modeling`: `Spline1D` with `SplineInterpolateFitter`,
  `SplineSmoothingFitter`, `SplineExactKnotsFitter` and `SplineSplrepFitter`, to the last bit of
  AstroPy's ([Splines](docs/reference/astrobaryon-modeling.md#splines)); `NFW`, the density and the
  rotation curve of a dark matter halo
  ([Halos](docs/reference/astrobaryon-modeling.md#halos-of-dark-matter)); `SLSQPLSQFitter`; and
  `ellipse_extent` and `poly_map_domain` in `astrobaryon.modeling.utils` (roadmap 4.2.7.9).
- Maps of the whole sky in an oval frame, as Mollweide and Hammer-Aitoff maps are shown:
  `WCSAxes(wcs, frame_class=EllipticalFrame)`, with `EllipticalFrame` and `RectangularFrame` in
  `astrobaryon.visualization.wcsaxes.frame`, AstroPy's module
  ([reference](docs/reference/astrobaryon-sky-axes.md#maps-of-the-whole-sky), roadmap 4.2.10.6).
- `astrobaryon.cosmology.units`: distances, masses and spectra in units of little h, `u.Mpc /
  cu.littleh`, and `cu.with_H0(H0)` to put a Hubble constant in; `cu.redshift` with
  `redshift_temperature` and `dimensionless_redshift` ([little
  h](docs/reference/astrobaryon-cosmology.md#little-h-and-redshift-as-a-unit), roadmap 4.2.18.68).
- `TimeDelta("1d 3hr 20min")` reads an interval from text and `d.quantity_str` writes it;
  `TimeDelta` takes a `timedelta`, `d.datetime` gives one, and `t + timedelta(hours=1)` moves a time
  or many; `t.ymdhms` gives the calendar and clock as numbers
  ([Intervals](docs/reference/astrobaryon-time.md#intervals), roadmap 4.2.18.67).
- `unit.to_string("fits")` writes a unit as a FITS header holds it, `erg s-1 cm-2`, and raises
  `ValueError` for one FITS cannot write, as AstroPy does
  ([reference](docs/reference/quantity-functions.md#units-and-quantities-as-text), roadmap 3.35.11).
- `IERS_B.read(path)` reads the IERS's final Earth orientation values, `eopc04.1962-now`, so UT1
  works for dates from 1962 ([Earth orientation
  data](docs/reference/earth-orientation.md#dates-before-1973-and-final-values), roadmap 4.2.2.6).
- A `WCS` is sliced as its image is, `w[10:50, 20:80]`, `w[::2, ::2]` or `w.slice(...)`, with the
  distortion cut to match ([World coordinate
  systems](docs/reference/astrobaryon-wcs.md#part-of-an-image), roadmap 4.2.18.69).
- `cosmo.write("lcdm.ecsv")` and `Cosmology.read("lcdm.ecsv")` write a cosmology to a file and read
  it back, in AstroPy's format ([Cosmologies in
  files](docs/reference/astrobaryon-cosmology.md#cosmologies-in-files), roadmap 4.2.8.3).
- ASCII tables, the FITS tables of older catalogues: `fits.getdata`, `hdu.data`, `Table.read` and
  `Table.info` read them as they read binary ones, twice as fast as AstroPy
  ([reference](docs/reference/fits-tables.md#ascii-tables), roadmap 4.2.5.11).
- `NDDataRef`, an image with or without a unit that adds, subtracts, multiplies, divides and slices
  as `CCDData` does; `UnknownUncertainty`; and `uncertainty.represent_as(VarianceUncertainty)`
  ([reference](docs/reference/astrobaryon-nddata.md#images-without-a-unit), roadmap 4.2.15.9).
- `select_step_degree`, `select_step_hour` and `select_step_scalar` in
  `astrobaryon.visualization.wcsaxes.utils`, the round steps between the ticks of sky axes (roadmap
  4.2.10.7).
- A `WCS` gives array indices, `row, column = w.world_to_array_index(star)`, says what its axes are,
  `is_celestial`, `has_spectral` and their kin, and drops, swaps and sorts them: `dropaxis`,
  `swapaxes`, `reorient_celestial_first` ([World coordinate
  systems](docs/reference/astrobaryon-wcs.md#array-indices-and-the-order-of-the-axes), roadmap
  4.2.18.70).

### Photutils-Baryon

- Faster: photometry in circles and rings, with the same digits, since the arcs of an aperture's
  edge pixels are worked out eight at a time. On one core `aperture_photometry` of 100,000 circles
  of 4 pixels takes 0.21 s instead of 0.30, where Photutils takes 0.33. `ApertureStats` takes a
  fifth to a quarter less time and a `SourceCatalog` with its half-light radii a sixth less. A loop
  of `math.asin` runs eight iterations at once in a release build too, 4.7 nanoseconds an arcsine
  instead of 8 to 10 (roadmap 4.7.48).
- Faster: photometry in apertures of every shape, with the same digits. Against 0.5.0 on one core,
  exact sums in ellipses of 4 pixels and more take a fifth to a half less time, sums by the pixels'
  centres up to half less, and no combination of shape, size and method takes longer
  ([times](bench/photutils/README.md#every-shape-size-and-method), roadmap 4.7.68).
- Photutils-Baryon's lists of sources take an index, a slice, a list of places or a mask, as
  Photutils' do: `catalog[catalog.kron_flux > 100.0]`, `stats[0]`, `isolist[2:5]`, and
  `apertures[flux > 100.0]` for every aperture shape; `segm[10:50, 20:80]` cuts a segmentation image
  ([reference](docs/reference/photutils-catalog.md#choosing-sources), roadmap 4.7.20).
- **DS9 region files.** `regions` reads the region files of SAOImage DS9 into Photutils-Baryon's
  apertures and writes them, as AstroPy's `regions` package does: `Regions.read("stars.reg")`. A
  shape that no aperture can hold gives a warning and is listed in `regions.skipped`
  ([reference](docs/reference/regions.md), roadmap 4.7.35). `SegmentationImage.to_regions` gives the
  outlines of the detected sources, to look at in DS9.
- Photutils-Baryon's local backgrounds (`SourceCatalog(..., local_bkg_width=24)`) and
  `ApertureStats` are faster, with the same results: a catalog of 2,000 sources with local
  backgrounds takes 0.50 s on one core instead of 1.97. A new benchmark measures a realistic field
  from raw counts to fitted stars and compares every value with Photutils ([survey
  field](bench/photutils/survey/README.md), roadmap 4.7.37).
- `for source in catalog` over a `SourceCatalog` keeps the image around each source, not a copy of
  the whole one: 0.018 ms a source at any image size, where Photutils takes 0.26 ms
  ([reference](docs/reference/photutils-catalog.md#choosing-sources), roadmap 4.7.36).
- A second end-to-end benchmark of Photutils-Baryon: nine galaxies, among them one cut by the edge
  and one behind a masked star, measured by isophotes, profiles, curves of growth and Sérsic fits.
  The isophotes take 0.16 s on one core where Photutils 3.2.0 takes 3.1 ([galaxy
  field](bench/photutils/galaxies/README.md), roadmap 4.7.41).
- Photutils-Baryon's `AperturePhotometry`, `ApertureStats`, `PSFPhotometry` and
  `IterativePSFPhotometry` have `unit`, the name of the unit of the `NDData` or `CCDData` they
  measured; the numbers stay plain, and `phot.flux * u.electron` makes a quantity
  ([reference](docs/reference/photutils-aperture.md#images-that-carry-their-own-mask-and-errors),
  roadmap 4.7.32).
- `CentroidQuadratic` takes a box of other rows than columns, `fit_boxsize=(5, 7)`, as Photutils'
  does ([reference](docs/reference/photutils-centroids.md#for-photutils-users), roadmap 4.7.45).
- A table of any columns of a Photutils-Baryon catalogue, with units: `DataFrame({"label":
  catalog.label, "flux": catalog.kron_flux * u.electron})`, which `Table.write` saves for AstroPy
  ([reference](docs/reference/photutils-catalog.md#choosing-the-tables-columns), roadmap 4.7.44).
- `SegmentationImage.get_label_mapping` says which sources of one detection became which of another,
  and `get_overlap_slices` of `BoundingBox` and `ApertureMask` where they lie on an image
  ([reference](docs/reference/photutils-segmentation.md#segmentationimage), roadmap 4.7.46).
- Photutils-Baryon measures rectangles, their rings and polygons of up to six corners up to 2.5
  times as fast, with the same results (roadmap 4.7.50).
- `find_peaks` takes `wcs=`, a world coordinate system, and gives each peak's position on the sky,
  and its centroid's with a `centroid_func` ([A position beside each
  peak](docs/reference/photutils-detection.md#a-position-beside-each-peak), roadmap 4.7.49).
- **Photutils' everyday arguments as they come**: every pixel aperture and profile takes the centre
  that `centroid_2dg` gives, the profiles take whole-number radii, `Array.arange(26)`, and
  `extract_stars` takes `size=25` and the whole-pixel places of `find_peaks`
  ([profiles](docs/reference/photutils-profiles.md#what-every-profile-shares), roadmap 4.7.53).
- **Photutils' user guide runs in Baryon.** Every code example was run in both languages, and [one
  page](docs/reference/photutils-user-guide.md) says how close the numbers are, which lines read
  differently and which examples are left out. New with it: `circular_footprint` as the `structure`
  of `binary_dilation`, `binary_erosion`, `binary_opening` and `binary_closing` and as the
  `footprint` of `make_source_mask`, `SourceGrouper(...)(x, y, return_groups_object=True)`, and a
  list of `(x, y)` pairs as the `xypos` of `fit_fwhm` and `fit_2dgaussian` (roadmap 4.7.57).
- Photutils-Baryon measures polygons of more than six corners up to 4 times as fast, with the same
  results: 100,000 of 16 corners take 0.18 s on four cores, where they took 0.66 and Photutils takes
  0.51 (roadmap 4.7.60).
- The calls in the examples of Photutils' own descriptions: `fit_fwhm(data, fit_shape=7)`, a
  `border_size` of one number, `centroid_func=CentroidQuadratic(fit_boxsize=3)`, lists of flags, and
  `ShepardIDWInterpolator` along a line ([user
  guide](docs/reference/photutils-user-guide.md#the-examples-in-the-descriptions), roadmap 4.7.61).
- **`print` of Photutils' classes** writes Photutils' text: apertures on pixels and on the sky,
  `SegmentationImage`, `SourceCatalog`, `ApertureStats`, `Background2D`, the star finders, profiles,
  PSF models and photometry, where it wrote every private field, whole images included
  ([reference](docs/reference/photutils-printing.md), roadmap 4.7.62).
- Several apertures in one call: `AperturePhotometry(image, [circle, ring])` measures a list of
  apertures at the same positions, a row per position and a column per aperture. Every aperture
  takes its positions as a list, `CircularAperture([(30.0, 40.0), (50.0, 60.0)], r=3)`, and
  `to_table` gives the results as a `DataFrame`. Aperture photometry uses every core: 100,000
  circles take 0.12 s on 4 cores, where they took 0.33 s ([Several apertures at
  once](docs/reference/photutils-aperture.md#several-apertures-at-once), roadmap 4.7.24).
- `find_peaks` takes `centroid_func=` and `error=`, and gives a centroid beside each peak ([A
  centroid beside each peak](docs/reference/photutils-detection.md#a-centroid-beside-each-peak),
  roadmap 4.7.26).
- `ApertureStats` leaves out or corrects neighbouring sources' light with `segmentation_image=`,
  `labels=` and `mask_method=`, chooses apertures with `select_id` and `select_ids`, and gives
  `to_table`, `bbox` and the cutouts `data_cutout`, `data_sum_cutout` and `error_sum_cutout` with
  their masks. It runs on every core: 100,000 circles take 0.6 s on 4 cores, where Photutils takes
  1.1 s ([Crowded fields](docs/reference/photutils-aperture-stats.md#crowded-fields), roadmap
  4.7.25).
- `SourceCatalog` gives each source's own apertures, to draw or to measure another image in:
  `kron_aperture`, `make_kron_apertures`, `make_circular_apertures`, `local_background_aperture`,
  `plot_kron_apertures` and `plot_circular_apertures`. A Kron aperture is always an ellipse, where
  Photutils gives a circle for a source below the smallest circular radius ([The sources'
  apertures](docs/reference/photutils-catalog.md#the-sources-apertures), roadmap 4.7.20).
- `SigmaClip`, `sigma_clip` and `sigma_clipped_stats` take `grow=`, which clips the neighbours of a
  clipped value too ([Clipping that
  grows](docs/reference/astrobaryon-stats.md#clipping-that-grows)), in every part of
  Photutils-Baryon that takes a clipper. The background and RMS estimators take `axis=`;
  `Background2D` takes `filter_size=3` and draws its boxes with `plot_meshes`; and `LocalBackground`
  takes lists of positions and runs on every core: 20,000 rings take 0.10 s on 4 cores, where
  Photutils takes 0.20 s with 4 threads ([Background
  estimation](docs/reference/photutils-background.md), roadmap 4.7.27).
- `make_model_image` draws each source on its own bounding box, on one of `bbox_factor` widths, or
  on one from `model_shapes` ([The box of each
  source](docs/reference/photutils-datasets.md#the-box-of-each-source)). It and the kernels of
  `astrobaryon.convolution` take `"integrate"`, the model integrated over each pixel, with AstroPy's
  bits for a smooth model: 1,000 stars in boxes of 25 by 25 take 2.8 s on 4 cores. `Gaussian2D` and
  `Box2D` have `bounding_box` (roadmap 4.7.28).
- Polygon apertures from corners in an image or on the sky, `PolygonAperture.from_vertices`, and
  regular ones, `from_regular_polygon`, with their radii, side and angles; `to_polygon` of circles,
  ellipses and rectangles; `area_overlap`, the area of an aperture that lies on an image; and
  `BoundingBox.from_float` ([Photutils' polygon
  apertures](docs/reference/photutils-polygon-apertures.md), roadmap 4.7.29).
- `PSFPhotometry` and `IterativePSFPhotometry` take `fitter=LevMarLSQFitter()`, and a star finder of
  your own, a struct with the trait `PSFFinder`, as `finder=` when they are called. Their
  `results_to_init_params` can keep the stars without a fit and the stars' numbers, and
  `results_to_model_params` gives the fitted parameters by the model's names ([A fitter or a finder
  of your own
  choice](docs/reference/photutils-psf-photometry.md#a-fitter-or-a-finder-of-your-own-choice),
  roadmap 4.7.30).
- `AperturePhotometry`, `ApertureStats`, `PSFPhotometry` and `IterativePSFPhotometry` take an
  `NDData` or a `CCDData` and use its own mask, errors and world coordinate system ([Images that
  carry their own mask and
  errors](docs/reference/photutils-aperture.md#images-that-carry-their-own-mask-and-errors)). The
  `theta` of apertures, regular polygons, elliptical curves of growth and Gaussian PSF models can
  have a unit, as `theta=30.0 * u.deg` (roadmap 4.7.31).
- `Background2D` and `LocalBackground` take a function of your own as `bkg_estimator=`, and
  `Background2D` one for the noise as `bkg_rms_estimator=` ([An estimator of your
  own](docs/reference/photutils-background.md#an-estimator-of-your-own)). `make_kernel` and
  `make_wiener_kernel` take one as `window=`, and an operator of your own as `penalty=` ([A window
  or a penalty of your
  own](docs/reference/photutils-psf-matching.md#a-window-or-a-penalty-of-your-own), roadmap 4.7.34).
- `RadialProfile` and the curves of growth are 2.5 times as fast in a large image, with the same
  results: 300 profiles in a 2048 by 2048 image take 1.7 s, where they took 4.3 s
  ([Profiles](docs/reference/photutils-profiles.md), roadmap 4.7.58).
- `centroid_sources(data, 120.0, 88.0)` takes single numbers for the place of one source, as
  Photutils' does ([reference](docs/reference/photutils-centroids.md#the-centroids), roadmap
  4.7.67).
- The arguments that follow one that SciPy, matplotlib, Photutils or ccdproc has and Baryon leaves
  out are by name only in 72 more functions, so the missing one can be added without breaking a
  program (roadmap 1.14.55).
- `photutils.isophote` has what Photutils 3.2.0 added: `sigma_clip=` in every fit and sample,
  `max_center_shift=` to keep a neighbour's light from pulling the centres away,
  `Ellipse.measure_isophotes` to measure a second band along the first one's ellipses, and
  `make_model_image`, `from_table`, `properties`, `default_columns` and `to_aperture` of an
  `IsophoteList` ([Isophotes](docs/reference/photutils-isophote.md), roadmap 4.7.75).
- `SourceCatalog` has the choices of Photutils 3.2.0: `centroid=` puts its circles about the
  windowed or the quadratic centroid, and `aperture_mask_method=` of one call says what to do with
  neighbours. New are `segment_flux_area` and the covariances of the errors of each kind of
  centroid, in pixels and on the sky ([the source catalog](docs/reference/photutils-catalog.md),
  roadmap 4.7.76).
- `PSFPhotometry` and `IterativePSFPhotometry` take `wcs=` and then give each star's place on the
  sky with its errors, as Photutils 3.2.0 does, and `position_err_covariance_xy` joins the errors of
  x and y. `GriddedPSFModel.make_cutout_model` fits a star in a cutout, and
  `photutils.utils.pixel_to_sky_covariance` carries any errors to the sky ([stars on the
  sky](docs/reference/photutils-psf-photometry.md#stars-on-the-sky), roadmap 4.7.77).
- `make_morans_i_mask` of `photutils.background` masks the sources of an image before its sky or
  noise is known, from how alike neighbouring pixels are, as Photutils 3.2.0 does. 4 million pixels
  take 0.42 s on one core, where Photutils takes 0.47 s ([a mask of the
  sources](docs/reference/photutils-background.md#a-mask-of-the-sources-before-the-sky-is-known),
  roadmap 4.7.78).
- `PillAperture` and `PillAnnulus`, rectangles with round ends, and `SkyPillAperture` and
  `SkyPillAnnulus` measure the trails of satellites and asteroids, as in Photutils 3.2.0 ([apertures
  for trails](docs/reference/photutils-pill-apertures.md), roadmap 4.7.79).
- **`photutils.simulation`**, new in Photutils 3.2.0: random stars and galaxies from distributions
  of their fluxes and sizes, images of them blurred by a star's image, noise, and a coordinate
  system. A seed gives Photutils' own sources ([simulated
  images](docs/reference/photutils-simulation.md), roadmap 4.7.81).
- `decode_aperture_flags`, `decode_segmentation_flags` and `decode_psf_flags` take
  `return_bit_values=True`, which gives the bits as numbers, and `ApertureStats` has `copy()` and
  `properties` ([statistics](docs/reference/photutils-aperture-stats.md), roadmap 4.7.82).
- `find_peaks` takes a border of its own for rows and columns, `border=(5, 0)`, and `SourceCatalog`
  has `copy()` and `properties` ([peaks](docs/reference/photutils-detection.md), roadmap 4.7.83).

### Images, a preview

- **Layers, and GIMP's own files.** [`images.layers`](docs/reference/image-layers.md) keeps pictures
  apart as a list of `Layer` values with places, masks, groups and opacities. `merge_layers` puts
  them together, `open_layers` reads the XCF files of GIMP 2.8 to 3.2, and `save_layers` writes one
  that GIMP opens. Saved channels come back as selections and GIMP's paths as `Path` values, both
  ways (roadmap 4.8.12, 4.8.18).
- **Moving pictures and frames.** [`images.transforms`](docs/reference/image-transforms.md) scales,
  rotates, shears, shifts and tilts a picture or an array in one pass, with linear, cubic, Mitchell
  and Lanczos kernels: `resample(frame, move, kernel=Kernel.LANCZOS, clamp=Clamp.BELOW)`. NaN counts
  as missing, `conserve_flux=True` keeps the sums of stars, and the clamp removes the dark rings
  round them. `Transform.from_points` finds how two lists of the same places differ, and
  `match_stars` finds which stars of two frames are the same, however the frames are turned, scaled
  or mirrored, or says that they do not match. `match_frames` finds the shift between frames of the
  Moon or a planet, which have no stars ([Line up and stack a night's
  frames](docs/guide/astronomy-align.md), roadmap 4.8.9, 4.9.9.1, 4.9.9.2).
- `images.stacking.drizzle` puts shifted frames together on a finer grid without resampling them, by
  the method of Fruchter and Hook. With `color="R"` it takes raw frames of a colour camera and fills
  in no colours, which made drawn red stars a fifth narrower. The numbers are those of STScI's
  `drizzle` ([reference](docs/reference/image-drizzle.md), roadmap 4.9.12).
- `images.stacking.match_levels` works out the scale, the sky level and the weight of each frame of
  a stack from its stars, its sky and its noise
  ([reference](docs/reference/image-stacking.md#frames-that-differ), roadmap 4.9.10.6).
- `images.stacking` has three more rules for throwing out satellites and cosmic rays:
  `WinsorizedClip()`, the best choice from 8 frames on, `DriftClip()`, for a sky that brightens or
  fades through the night, and `LinearFitClip()`, a line through the sorted values
  ([reference](docs/reference/image-stacking.md#throwing-out-what-is-far-off), roadmap 4.9.10.5).
- **Stacking frames.** [`images.stacking`](docs/reference/image-stacking.md) makes one deep frame of
  many aligned ones, and leaves out satellites and cosmic rays: `stack(frames, clip=SigmaClip(3.0))`
  takes the mean or the median at each pixel, with a weight, a scale and an offset for each frame,
  and says how many frames each pixel used. Given paths of `.npy` or FITS files, compressed ones
  too, it reads some rows of each at a time, so 100 frames of 4096 by 4096 stack in 450 MB. The
  numbers are ccdproc's and AstroPy's to the last bit (roadmap 4.9.10).
- **Paths and vector layers.** [`images.paths`](docs/reference/image-paths.md) has curves through
  nodes, drawn step by step, as whole shapes or read from SVG text, that fill, stroke with caps,
  joins and dashes, or select a part of a picture; an outline of a selection comes back as a path.
  `images.vectors` keeps a path with its fill and pen to change until it is drawn. Previews, like
  every module of the image library (roadmap 4.8.14).
- **Brushes, fills and retouching.** [`images.brushes`](docs/reference/image-brushes.md) paints,
  erases and smudges along a path or as a pen moves, with round, square, diamond or picture tips
  that follow pressure, speed, tilt and chance. [`images.fills`](docs/reference/image-fills.md) has
  gradients, patterns and the bucket, [`images.resources`](docs/reference/image-resources.md) reads
  GIMP's palettes, gradients, patterns and brushes,
  [`images.retouch`](docs/reference/image-retouch.md) clones, heals, dodges and burns, and
  [`images.symmetry`](docs/reference/image-symmetry.md) repeats a path (roadmap 4.8.16, 4.8.17).
- **Text on pictures.** [`images.fonts`](docs/reference/image-text.md) turns text into a path, in
  the built-in font or any TrueType or OpenType file, with kerning, ligatures and accents, broken
  into lines or along a curve. Scripts that need shaping, such as Arabic, are an error for now
  (roadmap 4.8.15).
- **Noise, patterns and fractals.** [`images.render`](docs/reference/image-render.md) makes Perlin
  and simplex noise, cells, checkerboards, grids, ripples and the Mandelbrot and Julia sets;
  `images.flames` draws fractal flames and ferns, and `images.figures` spirograph curves and mazes
  as paths (roadmap 4.8.11).
- **Tone mapping and dithering.** Five more functions of `images.filters`, on [a page of their
  own](docs/reference/image-range.md): `tone_map` brings a wide range of brightness onto a screen,
  `stress` and `retinex` open dark and bright parts at once, `color_to_grey` keeps colours apart in
  grey, and `dither` makes do with few colours (roadmap 4.8.6).
- **Image filters, layers and selections.** Three more modules, previews too, do the work of GIMP's
  menus: [`images.filters`](docs/reference/image-filters.md) has 31 colour adjustments, 14 blurs and
  area filters and 20 filters for detail, edges and noise; `images.layers` lays pictures on each
  other through 33 blend modes; and [`images.selections`](docs/reference/image-selections.md) limits
  both to a part of a picture. [Coming from GIMP](docs/guide/coming-from-gimp.md) names the call for
  each menu entry (roadmap 4.8.5, 4.8.7, 4.8.8, 4.8.10, 4.8.12, 4.8.13).
- **Images.** The [`images`](docs/reference/images.md) module opens, converts and saves PNG, JPEG
  and TIFF files and older formats, from BMP to Radiance HDR, with Pillow's names, 16-bit colour
  included, reads GIF animations and DDS textures, keeps palettes, turns photographs upright, and
  gives their pixels as arrays: `Image.open("moon.png").to_array(f32)`. `resize`, `rotate`, `crop`,
  `paste`, `line`, `rectangle` and `ellipse` give Pillow's pixels, `getchannel` and `putalpha` take
  and give an alpha, and `Image.save_all` writes animated GIFs. A damaged file is an `OSError` that
  says what is wrong with it. A program's own `images.byn` must be renamed. The module is a preview,
  whose names and forms may still change (roadmap 4.6.3, 4.6.4, 4.6.5, 4.6.13, 4.8.2.3, 4.8.12.3,
  4.8.19, 4.8.58).
- **Pillow's tutorial in Baryon.** `images` has `ImageFilter`, `ImageOps`, `ImageEnhance` and
  `ImageChops`, [with Pillow's results exactly](docs/reference/image-pillow.md), and `Image` has
  `new`, `split`, `merge`, `blend`, `point`, `filter`, `histogram`, `getbbox`, `getpixel`,
  `putpixel` and `format`. `save` takes a format, `resize` a box and `paste` a colour. A module's
  submodule can be imported by name, `from images import filters` (roadmap 4.8.38, 4.8.39).
- The simple picture calls take a half to a fifth of the time, with the same pixels: `split`,
  `merge`, `convert`, `point`, `paste`, flips, and most of `ImageOps` and `ImageChops`. The
  watershed of `images.analysis` and `photutils.segmentation` takes two thirds (roadmap 4.8.45).
- `Image.open`, `Image.open_all`, `image.save` and `Image.save_all` take a `Path` as well as text
  ([Opening a file](docs/reference/images.md#opening-a-file), roadmap 4.8.57).
- **scikit-image's tutorials in Baryon.** The new module
  [`images.analysis`](docs/reference/image-analysis.md) finds and measures things in pictures with
  147 of scikit-image's names and its results: thresholds, Canny's edges, labels, the watershed,
  superpixels, spots, lines, circles, peaks, corners, textures, contours, skeletons and
  `regionprops`, and `resize`, `rotate`, `warp`, `denoise_tv_chambolle`, `denoise_wavelet`,
  `denoise_nl_means`, `structural_similarity`, `ransac`, `equalize_adapthist`, `match_histograms`,
  `reconstruction`, `rolling_ball`, `match_template`, `warp_polar`, `phase_cross_correlation` and
  `estimate_transform`. A guide, [Coming from scikit-image](docs/guide/coming-from-scikit-image.md),
  does its tutorials' jobs (roadmap 4.8.42 to 4.8.44, 4.8.46, 4.8.47 and 4.8.49 to 4.8.56). The
  minimum, maximum and grey morphology of `ndimage` over a footprint that is not a square use every
  core and take several pixels at a time, with the same results.
- **More of Pillow in `images`** (preview): `image.reduce(2)`, `Image.composite`,
  `Image.alpha_composite`, `getextrema`, `getcolors`, `convert("RGB", matrix)`, `rotate(30,
  fillcolor="white")` and `ImageStat.Stat(image)`, with Pillow's results exactly in 8 bits. `line`,
  `rectangle`, `ellipse` and `paste` take a colour as numbers too, `fill=255` on a grey picture and
  `fill=(255, 0, 0)` on one in colour ([Pillow's filters and
  tools](docs/reference/image-pillow.md#measures-of-a-picture)).
- `image.text((x, y), "Tycho", fill="white", font=font, anchor="mm")` writes on a picture, with
  Pillow's arguments and anchors, and `font.getbbox(text)` gives the box around such text ([Image
  text](docs/reference/image-text.md#writing-on-a-picture)).
- `from io import BytesIO`: a file in memory, with Python's names. `image.save(memory,
  format="JPEG")` writes a picture to it and `Image.open(memory)` reads one
  ([`io`](docs/reference/python-modules.md#io)).
- **FITS images coded with `HCOMPRESS_1`** read as AstroPy reads them, and `fits.CompImageHDU(data,
  compression_type="HCOMPRESS_1")` writes AstroPy's bytes. One that asks to be smoothed on reading
  is still an error ([Compressed images](docs/reference/fits-compressed.md#compressed-images),
  roadmap 4.2.5.4).
- [`image.transform(size, method, data, resample, fillcolor)`](docs/reference/images.md#turning)
  with Pillow's `Transform.AFFINE`, `EXTENT`, `PERSPECTIVE` and `QUAD`, and exactly its pixels in 8
  bits (roadmap 4.8.69).
- [`image.rounded_rectangle`](docs/reference/images.md#drawing), with Pillow's arguments and pixels
  (roadmap 4.8.72).
- **Twelve more of scikit-image's functions** in
  [`images.analysis`](docs/reference/image-analysis.md), with its results: `radon` and `iradon` make
  a CT scanner's projections and the picture back from them, `richardson_lucy` takes out a known
  blur, `profile_line` reads the brightness along a line, `perimeter`, `perimeter_crofton` and
  `euler_number` measure a whole mask, and `centroid`, `moments`, `moments_central`,
  `moments_normalized` and `moments_hu` say where a shape is and how it spreads (roadmap 4.8.67).
- **Six of scikit-image's functions that part a picture**, in the same module and with its results:
  `flood` and `flood_fill` fill an area from a point, `felzenszwalb` finds patches of like colour,
  `chan_vese` finds objects with blurred edges, and `relabel_sequential` and `join_segmentations`
  put labels in order and lay two sets of them over each other (roadmap 4.8.68).
- **Six of scikit-image's functions for thin lines**, in the same module and with its results:
  `sato`, `frangi`, `meijering` and `hessian` find blood vessels, fibres, cracks and rivers, and
  `thin` and `medial_axis` reduce an object to its middle line (roadmap 4.8.70).
- **Ten of scikit-image's functions that compare pictures**, in the same module and with its
  results: `pearson_corr_coeff`, `manders_coloc_coeff`, `manders_overlap_coeff` and
  `intersection_coeff` for two stains, `hausdorff_distance`, `adapted_rand_error` and
  `variation_of_information` for masks and segmentations, `normalized_mutual_information`,
  `shannon_entropy` and `blur_effect` (roadmap 4.8.73).
- **Six more of scikit-image's functions**, in the same module and with its results: `local_maxima`,
  `local_minima`, `h_maxima` and `h_minima` for the peaks and hollows of a picture, `integral_image`
  for fast sums over rectangles, and `downscale_local_mean` (roadmap 4.8.74).
- **An image editor without its window**: `Editor` of
  [`images.editing`](docs/reference/image-editing.md) holds a picture in layers, paints, fills and
  filters it where it is selected, takes every step back and makes it again, and opens and saves
  GIMP's `.xcf` files. It is a preview, as the image library is (roadmap 4.8.71).
- **Crop, scale, turn and mirror a picture in layers**: `Editor`'s `crop`, `resize` and `transpose`
  change every layer in one step to undo. The example photo editor has them in its Edit menu, and
  selects by colour with a click (roadmap 4.8.75).
- [`image.regular_polygon`](docs/reference/images.md#drawing), a triangle, a square, a hexagon or
  any polygon of equal sides on a circle, with Pillow's pixels (roadmap 4.8.77).

### Windows and controls, a preview

- **Windows on Linux**: `window.open` shows an `Array[u8, 3]` and gives what a person does with the
  mouse and the keyboard as a list of events ([reference](docs/reference/window.md), roadmap
  4.6.6.1). A program's own `window.byn` must be renamed. The module is a preview, which a later
  release may change.
- **Buttons, sliders, check boxes and text fields**: the `gui` module puts them in a window, and
  each call says what the person did, `if ui.button("Reset"):`, by mouse or keyboard
  ([reference](docs/reference/gui.md), roadmap 4.6.10). A program's own `gui.byn` must be renamed.
  This module is a preview too.
- **Large pictures, lists and file dialogs in a window**: `ui.canvas` scrolls and zooms a picture of
  any size and draws only what shows or changed, `ui.list_box` chooses a row, `ui.column` starts a
  new column, `gui.open_file` and `gui.save_file` ask for a file, and text shows the accented
  letters of Europe's Latin alphabets ([reference](docs/reference/gui.md#large-pictures), roadmap
  4.6.10.2). The example [`photo_editor.byn`](docs/examples/photo_editor/main.byn) uses them all, with
  layers and undo.
- **The example photo editor keeps its layers**: a name that ends in `.xcf` saves them, for the
  editor and for GIMP, and Open reads such a file. Each layer has an opacity and one of 33 blend
  modes, layers can be deleted, raised and lowered, and every step can be undone and made again
  ([reference](docs/reference/gui.md#a-small-photo-editor), roadmap 4.6.10.5).
- **Selections, an eraser and colours in the example photo editor**: drag a box or an ellipse, and
  the brush, the eraser, Fill and Clear change only what lies in it. The brush can have a soft edge,
  and its colour comes from a palette or from the picture (roadmap 4.6.10.6).
- **Spin boxes**: `ui.spin_box("Width", width, 0.0, 100.0, 0.5)` is a number to type, or to change
  in steps with its buttons or the arrow keys; given `int`s it gives an `int`
  ([reference](docs/reference/gui.md#the-controls), roadmap 4.6.10.7).
- **Menus and drop-down lists**: `ui.menu("File", ["Open", "Save"])` opens rows of things to do, and
  `ui.drop_down("Mode", names, mode)` is a list in one line
  ([reference](docs/reference/gui.md#menus), roadmap 4.6.10.8).
- **Filters in the example photo editor**: eleven of them from a menu, from Blur to Tiles, change
  the chosen layer or what is selected of it, and can be undone. A layer can be copied, and a
  selection turned round or made soft (roadmap 4.6.10.9).

### Faster loops

- A `prange` loop reads where each shared array lies once, not again for every element: copying 10
  million elements by position takes 0.061 s on one core where it took 0.097, and 0.016 s on four
  where it took 0.026. Star finding on a 4096 by 4096 image is 13% faster on one core, and aperture
  photometry 11%. The results are the same (roadmap 1.13.32).
- Faster: a loop that takes `exp`, `sin` or `cos` of `f64`s and calls only mathematical functions
  runs eight iterations at once in a release build, with the same bits and with sums still added in
  order. On x86-64 with fused multiply-add a loop that does little but `exp` takes 0.4 times as long
  as in 0.4.2, and one of sines about half. Taking a time series from UTC to TDB and folding it
  takes 0.76 times as long on one core and 0.79 times on four ([In
  loops](docs/reference/array-functions.md#in-loops), roadmap 1.13.26).
- Faster: the body of a `prange` loop gets what a `range` loop does, index checks made once and
  several iterations at once, since it runs a chunk of iterations instead of one. On one core of a
  2.3 GHz Xeon a loop of `exp` takes 1.6 nanoseconds a number instead of 5.6, and `2.0 * x[i] + 1.0`
  0.3 instead of 0.9 ([parallel loops](docs/reference/parallel-loops.md), roadmap 2.20). A body with
  a long loop in a long loop, such as a stencil's, still runs one iteration, which is faster there
  (roadmap 2.39).
- Faster: a loop that stores a function's result in an array, `out[i] = sin(x[i])`, makes its index
  checks once before it starts, as other loops do (roadmap 1.13.26).
- Faster: code that works on two or three numbers at a time, such as the state of a small system of
  equations. The Lorenz system of `docs/examples` takes 0.58 s for 40 million steps where it took
  0.70, and `special.jv` 20% less time (roadmap 2.36). `aperture_photometry` of circles takes 25%
  less on one core (roadmap 2.38).
- Faster: loops in a function that calls itself and passes its arrays on, such as a solver that
  halves its range, compute several elements at once. One that solves for 400 columns of 400 rows
  takes 5.8 ms where it took 19.3 (roadmap 2.34).
- Faster: a loop that converts floats to an integer type, or integers to a narrower one, `astype`
  included, converts several elements at once in a release build and checks them after its last one:
  `f32` to `u8`, `u16` and `i32` takes 0.15 to 0.25 times as long, `f64` to them 0.35 to 0.55 times,
  and three `f32`s to three arrays of `u8` each time round 0.2 times. A value that does not fit
  stops the program with the same message at the same line
  ([Conversions](docs/reference/types.md#conversions), roadmap 2.14).
- Faster: a loop over the pixels of an image, an array whose last dimension holds two to four
  channels, that names each channel, `out[y, x, 0]` and so on, in a release build: brightening a
  `u8` image takes 0.65 times as long, turning one to gray 0.65 times and writing `f32` colors as
  `u8` half as long (roadmap 2.16).
- Faster: `u8(int(x[i]))`, an integer conversion of a float narrowed at once, in a loop of a release
  build: 0.55 times as long for `f64`, what `u8(x[i])` takes. Short loops with several conversions
  side by side, and loops that write `out[i, first + 1]`, convert several elements at once too
  (roadmap 2.19).
- Faster: a loop that takes `exp`, `sin` or `cos` behind a test, calls nothing but mathematical
  functions and reads no array element but those it tests computes eight elements at a time where
  they pass, and still nothing where none of the eight does, with the same bits. In random order an
  `exp` takes 2.6 nanoseconds an element where half pass, 5.7 in 0.5.0, and 2.7 where nearly all do,
  4.7 in 0.5.0; where one in fifty does, 0.9 instead of 0.7. It needs `clang` 17 or newer ([In
  loops](docs/reference/array-functions.md#in-loops), roadmap 1.13.30).
- Faster: a loop that takes its `exp`, `sin` or `cos` through a small function of the program, such
  as `bell(x[i], center, width)`, computes eight elements at a time as if it held the formula
  itself, with the same bits: 1.7 nanoseconds an element where it took 5.3 ([In
  loops](docs/reference/array-functions.md#in-loops), roadmap 1.13.29).
- Faster: a sine and a cosine, with the same bits. One at a time, a sine or a cosine takes 5.0
  nanoseconds where it took 7.5, and the two of one angle 7.8 where they took 10.9. In a loop that
  computes eight at a time, the two take 3.2 where they took 5.2, and 3.4 behind a test, where they
  took 5.3 when half the elements pass and 10.8 when all do. Where only one element in fifty passes
  they take 1.3 nanoseconds an element, up from 0.8. The larger ERFA routines take 0.75 to 0.85
  times as long as before ([In loops](docs/reference/array-functions.md#in-loops), roadmap 1.13.31).
- Faster: a loop that reads another row of the table it writes, `a[i, j] = 0.3 * a[i, j] + 0.7 * a[i
  - 1, j]`, computes several elements at once, with the same bits: 0.24 nanoseconds an element where
  it took 0.43, from about 12 elements a row up ([Vector
  loops](docs/reference/parallel-loops.md#simd), roadmap 2.21).
- Faster: `a[i, :] = 0.3 * a[i, :] + 0.7 * a[i - 1, :]` and other statements that store a part of an
  array from other parts of it write straight into it, where each built its result in a new array
  first: 0.23 nanoseconds an element where it took 0.68, with rows of 24. Parts that share some
  elements still go through a new array ([Compound
  assignment](docs/reference/values-and-references.md#compound-assignment), roadmap 2.23).
- Faster: a loop that indexes with an offset, `row[c + shift]`, makes its index checks once before
  it starts too, and so can compute several elements at once: 0.07 s where a loop over 2,048 values
  took 0.20 s. An index out of range stops the program at the same element as before ([Bounds
  checks](docs/reference/arrays.md#bounds-checks), roadmap 2.15).
- Faster: the same for an index with a fixed step. Over 2,048 values, a loop that reads `grid[row *
  width + i]` takes 0.4 times as long, one that reads `a[n - 1 - i]` half, and one that reads `a[i *
  step]` two thirds (roadmap 2.17).
- Faster: the index checks of a nest of loops are made once, before the outermost loop, also for an
  index with the counter of an inner loop, `out[y, x, color]` or `flat[i * width + j]`. A loop over
  the pixels and colors of an image made them for every pixel; a Gaussian blur of 24 megapixels
  takes 0.81 times as long on one core (roadmap 2.22).
- Faster: a loop of powers, `x ** y` or `math.pow`, runs eight iterations at once in a release
  build, as one of `exp` does, with the same bits: 7.5 nanoseconds a power instead of 13 to 19 on a
  2.3 GHz Xeon ([In loops](docs/reference/array-functions.md#in-loops), roadmap 1.13.28).
- Faster: such a loop computes eight at a time too where the test reads one array and the function
  takes an element of another, `if u[i] < c: total += exp(-x[i])`. Where half the elements of 6
  million pass it takes 2.0 nanoseconds an element, where it took 6.3, with the same bits; where one
  in ten or fewer of a short array does, it can take up to half a nanosecond longer ([In
  loops](docs/reference/array-functions.md#in-loops), roadmap 2.30).
- Faster: a loop of `math.atan`, `math.atan2` or `math.hypot` runs eight iterations at once in a
  release build too, with the same bits: about 4 nanoseconds an arctangent instead of 11 to 13, and
  1.8 a hypotenuse instead of 6 ([In loops](docs/reference/array-functions.md#in-loops), roadmap
  1.13.42).
- Loops on a GPU compute with units: a quantity can be a variable, an argument, a struct's field or
  a reduction there, with the same result as on the processor ([Numbers with
  units](docs/reference/gpu.md#numbers-with-units)).
- `total += e` in a `prange` or `simd` loop works when `total` has a unit, and so do `-=`, `*=`,
  `min` and `max`. Each was a compile error that said it was not a reduction.
- `z += e` and `z -= e` in a `prange` loop work when `z` is a complex number, on the processor and
  on a GPU, where the build stopped.

### Builds and tools

- **`baryon run` starts an unchanged program at once**: it keeps the program it built in your cache
  folder and builds again only when the source, the options, the compiler or the tools it uses have
  changed. The second run of a small script takes 4 ms where it took 0.15 to 1.2 s. The folder holds
  at most 512 MB and may be deleted at any time ([The kept
  program](docs/reference/commands.md#the-kept-program), roadmap 2.40).
- `baryon run tool -- 1 2` starts the program with the arguments after `--`, which it reads in
  `sys.argv` ([Arguments for the program](docs/reference/commands.md#arguments-for-the-program),
  roadmap 1.7.86).
- Faster: a release build keeps its functions private to the program, which lets the compiler fit
  each to its calls. `zlib.compress` takes 20% less time at level 6 and 16% less at 9, and a program
  that uses much of the library is 4 to 5% smaller. Build time is the same ([`baryon
  build`](docs/reference/commands.md#baryon-build), roadmap 2.25).
- Release builds of programs that use much of the library take a third of the time on four cores,
  and run as fast: a program that opens, resizes and saves a picture builds in 8 s where it took 28,
  one with nine Photutils measurements in 13 s where it took 40, and one with AstroBaryon's
  coordinates, times and FITS tables in 8 s where it took 20. Results are the same to the bit, and
  the machine code does not depend on the machine's cores ([`baryon
  build`](docs/reference/commands.md#baryon-build), roadmap 2.32).
- **Programs that use a wide union compile faster.** An arm of a `match`, or of a method called on a
  union, for a struct that the program never makes is left out, with whatever only that arm calls. A
  program that adds two AstroBaryon models compiled every model there is and now compiles those two:
  0.21 s instead of 0.40 s, and 0.69 s instead of 2.3 s with `--release` ([Unions of
  structs](docs/reference/structs.md#unions-of-structs), roadmap 4.2.19.3).
- `baryon run main.byn` says to name the folder that holds the file, `baryon hello` says to write
  `baryon run hello`, a command called wrongly shows how to call that command, and `baryon --help`
  gives each command and option a line ([The `baryon`
  command](docs/reference/commands.md#exit-status), roadmap 1.7.88).
- Release builds of programs that use a part of the library, such as tables, take less than half the
  time on four cores: a program that reads, groups and joins tables builds in 2.0 s where it took
  4.6, and the example `find_stars.byn` in 1.9 s where it took 4.0. They run as fast as before
  ([`baryon build`](docs/reference/commands.md#baryon-build), roadmap 2.44).

### Guides and errors

- The error for a form the compiler cannot build yet says so in plain words, `the compiler cannot
  handle ... yet`, and that it is a gap in the compiler, not a mistake in the program. It named
  "lowering", "the LLVM backend" and a roadmap number (roadmap 0.8.31,
  [#2968](https://github.com/Baryon-Lang/Baryon/pull/2968)).
- The errors about who owns a value say why, and show the program's own line corrected: `a value has
  one owner, so once it is moved ...; move a copy: nights.append(stars.copy())`. So do those for a
  parameter that is only read, a list changed in its own loop, a kept slice, a sum started at `0`
  and a list filled in a parallel loop. [Coming from Python](docs/guide/coming-from-python.md) shows
  the ten that come first (roadmap 0.8.36,
  [#2995](https://github.com/Baryon-Lang/Baryon/pull/2995)).
- Quotes and dashes copied from a web page or a word processor, a program saved as rich text, and a
  file called `main.byn.txt` get an error that says what they are and what to do. `baryon run
  --help` explains `baryon run` (roadmap 0.8.38,
  [#3065](https://github.com/Baryon-Lang/Baryon/pull/3065)).
- **An error that nobody catches names the lines it came through**, as Python's traceback does, down
  to the first `raise`. Before, the program printed only `error: ValueError: ...` and left you to
  find the place. `baryon run` and `baryon test` do this; a program built with `--release` runs the
  same code as before and prints the error alone ([Errors](docs/reference/errors.md#main); roadmap
  0.8.37, [#3022](https://github.com/Baryon-Lang/Baryon/pull/3022)).
- [From a raw frame to a catalog](docs/guide/astronomy-survey.md), a guide page for astronomers who
  know Photutils: one image from its sky to its fitted stars and the shape of a galaxy, checked
  against what was drawn, with the Photutils program that prints the same lines (roadmap 4.7.40).
- A slice, `+` or `*` of a list of structs, arrays or lists is a compile error that shows the copies
  to write, such as `[stars[i].copy() for i in range(1, len(stars))]`, where the build stopped with
  "not lowered yet" ([Lists](docs/reference/collection-types.md#lists), roadmap 1.7.83).
- **A Python name Baryon does without says what to use**: `import numpy`, `pandas`, `scipy`,
  `matplotlib`, `astropy` and fourteen more modules, built-ins such as `isinstance` and
  `FileNotFoundError`, and calls such as `random.random()` and `plt.xlabel()`
  ([reference](docs/reference/differences-from-python.md#names-that-look-like-pythons-modules),
  roadmap 1.7.89).
- **Type errors show the line that works**, with the program's own names: a list where an array is
  needed (`Array(x)`), a row of a grid (`a[0, :]`), a shape (`Array.zeros((20, 30))`), a new column
  (`df.assign(snr=...)`) and text joined to a number. Every unhandled error of a function names one
  `Raises` that covers them all, and a call that none of many overloads takes says which argument is
  wrong instead of listing 8,000 characters of signatures (roadmap 1.7.90).
- [A Photutils script in Baryon](docs/guide/photutils-stars.md), two guide pages: six whole
  Photutils programs, for [stars](docs/guide/photutils-stars.md) and
  [galaxies](docs/guide/photutils-galaxies.md), each beside its Baryon version that prints the same
  lines, with a table of what has to change (roadmap 4.7.55).
- Some 150 names of NumPy and pandas that Baryon writes another way are answered with what to write:
  `Array.square(a)` with `a ** 2`, `a.tolist()` with `[x for x in a]`, `df.iloc` with `df[1:3]`, and
  `np.zeros(3)` with `Array.zeros(3)`. `df * 2.0`, `df > 1.0` and `df["a"] = 5.0` are errors that
  show the form for one column ([Coming from NumPy](docs/guide/numpy.md#5-coming), roadmap 1.7.99).
- A guide page sets [NumPy's and pandas's beginner guides](docs/guide/beginner-guides.md) beside
  Baryon, line by line, with what differs (roadmap 0.8.26).
- `"{:.2f}".format(x)` and `frozenset(names)`, which Baryon does not have, are errors that show what
  to write instead: an f-string, and a `set` (roadmap 1.7.106).
- A guide, [Coming from Pillow](docs/guide/coming-from-pillow.md), and errors that say what to write
  for some 50 names of Pillow's that `images` does another way, such as `Image.Transpose` and
  `ImageDraw`. `Image.open_all` lists every picture of an animation or a TIFF file (roadmap 4.8.40,
  4.8.41).
- [Baryon Basics](docs/guide/basics/README.md), a book for people who have never programmed: 21
  chapters from the first program to a simulation of the planets, each with recipes, and with boxes
  that compare Baryon with Python, and with Rust where a program's memory is the subject. Every
  program in it is run in CI.
- A guide page goes through [pandas's ten getting started tutorials](docs/guide/pandas-tutorials.md)
  line by line. An array with missing values given to a function of plain arrays, such as a plot, is
  an error that says how to fill it, `column.fillna(nan)`, or leave them out (roadmap 3.13.39).
- A guide page on [sharing a program you built](docs/guide/sharing-programs.md): which notices to
  put beside it. Releases up to 0.5.0 left out MINPACK's notice, which `curve_fit` and
  `least_squares` need; `THIRD-PARTY-NOTICES.md` now has it (roadmap 0.8.28).
- The errors for the lines of NumPy's quickstart that are written another way show that way: `a[:,
  j]` and `a[i, j]` with arrays of positions, `c[1, ...]`, `Array(1, 2, 3)`, `Array.fromfunction`,
  `Array.ix_`, `newaxis`, `a.resize`, `a.view`, `id` and `exp` of complex numbers
  ([Coming](docs/guide/numpy.md#5-coming), roadmap 1.14.36).
- A guide page sets each line of NumPy's quickstart beside what you write in Baryon ([NumPy's
  quickstart, line by line](docs/guide/numpy-quickstart.md), roadmap 0.8.29).
- `raise ValueError`, the class alone, raises the error built with no arguments, and the built-in
  errors that hold a message may leave it out
  ([Errors](docs/reference/errors.md#functions-that-can-fail), roadmap 1.7.121.3).
- [Choosing how to measure](docs/guide/astronomy-choices.md), a guide page: which point a coordinate
  names, one sky or a map, five ways to centre a star, widths, matching images of different
  sharpness, grouping stars, and speed, each program beside its Photutils version. A curve of growth
  can be read at one size, `growth.calc_radius_at_ee(0.5)` (roadmap 4.7.33).
- `/` on a value of a type parameter bound by `Number` is an error that names the bound to write,
  `[T: Float]`, since the quotient of two whole numbers is no `T`. A function that divides complex
  numbers names their type instead of `T`, `def ratio(a: complex, b: complex) -> complex:`, or
  multiplies by the inverse, `a * b ** -1`, whose last digits can differ ([What a bound
  allows](docs/reference/generics.md#what-a-bound-allows), roadmap 1.7.32).
- **Every unit name is on a page**, [the names of AstroPy's
  units](docs/reference/astrobaryon-units-names.md), with the prefixes each takes. The daily values
  of an `IERS_A` table, `ut1_utc_values`, `pm_x` and `pm_y`, and `MJD_ZERO` are private:
  `table.ut1_utc(...)` and `table.pm_xy(...)` give them (roadmap 4.2.19.19).
- **A frame class given a position says what to write**: `ICRS(ra=ra, dec=dec)`, which AstroPy
  takes, was refused for having no parameter `ra`. The error now writes the line that holds the
  position, `SkyCoord(ra=ra, dec=dec, frame="icrs")`, from the program's own arguments (roadmap
  4.2.18.37).
- Errors for lines that Python takes and Baryon does not, such as `if items:`, `a or b`, `[1, "a"]`,
  `zip(*rows)`, `dict(a=1)` and `@dataclass`, show what to write instead (roadmap 1.7.121.9).
- Errors that say what to write in a script moved from AstroPy and matplotlib. An error nothing
  handles names the import it needs, ``write `from astrobaryon.wcs import NoConvergence` ``, where
  it said "from the module that raises it"; `lw=`, `ls=`, `c=` and `ms=` are answered with the full
  name, and `plt.figure`, `ax.colorbar(picture)`, `t.write(...)`, `t.colnames`, `QTable`, `Time(...,
  location=...)` and an `Array[i64, 2]` given for an `Array[f64, 2]` with the line that works
  (roadmap 4.2.19.32).
- [Coming from Python](docs/guide/coming-from-python.md), a guide page in the order of Python's
  official tutorial: each program in Python and in Baryon, printing the same, and what had to change
  (roadmap 0.8.27, 1.7.121, [#2859](https://github.com/Baryon-Lang/Baryon/pull/2859)).
- An error for a NumPy name without its import says where that name lives: `np.isnan(a)` shows `from
  math import isnan`, `np.sum(a)` shows `a.sum(...)`, and `sqrt` or `stats` alone shows its import.
  `a.ravel()` shows `a.flatten()`, which takes a parameter too, and `Array.mgrid[...]` shows
  `Array.indices` (roadmap 1.14.46).
- [Ten everyday astronomy programs](docs/guide/astronomy-examples.md), a guide page of short jobs,
  each beside its AstroPy version: a night's frames calibrated and stacked, a varying star, a
  catalog match, an observing plan, a color-magnitude diagram, a color picture, a fitted line, a
  folded period, a table with units and a cutout (roadmap 4.2.19.36).
- Errors a beginner in astronomy meets first say what to do. A missing file is followed by the
  folder it was looked for in, or the folder of its path that is not there; `fits.writeto` over an
  image gives AstroPy's message, with `overwrite=True`; a column a CSV file lacks is answered with
  those it has; `separation < 5.0`, `start + 5.0`, `BlackBody(temperature=5000.0)` and a plot of
  quantities with the unit or the `.value` to write; `u.parsecs` with `u.parsec`; `Planck18.age(z)`
  with `Planck18().age(z)`; and `@dataclass` with `Struct` (roadmap 4.2.19.37).
- **A Photutils script with older names is told the newer ones**: the error for `xcentroid`,
  `npixels`, `nlabels`, `brightest`, `localbkg_width` and the like says `x_centroid` and `n_pixels`,
  on a class, in a table and in a call. `progress_bar=` and `do_photometry` have a note too
  ([page](docs/reference/photutils-coverage.md), roadmap 4.7.70).
- Some 130 names of SciPy that are not in Baryon say what to write instead: `fmin` is `minimize(f,
  x0, method="Nelder-Mead").x`, `Bounds` a tuple of two arrays, `ShortTimeFFT` is `stft`, and
  `options={...}` arguments of their own (roadmap 3.20.16).
- An error for a call that no overload takes says how to convert the argument that does not fit:
  `median([1.0, 2.0])` is told to write `Array([1.0, 2.0])`, and `ax.errorbar(counts, y)` to write
  `counts.astype(f64)`, where a long list of overloads was printed. A function of one number given
  an array says what to do as well (roadmap 4.2.19.38).
- The error for a list, tuple, `dict` or `set` at the top of a file writes the function that takes
  its place, with its type (roadmap 1.7.143).
- A guide page sets [SciPy's user guide](docs/guide/scipy-guide.md) beside Baryon, line by line:
  integration, optimization, interpolation, Fourier transforms, filters, spatial data, statistics,
  images and linear algebra, with what differs (roadmap 0.8.34).
- The errors that a program written for 0.5.0 meets show the line to write now: `stars.each()` for
  positions that were a list, `str(t.datetime)` for a time that was text, `leap_second_strict=` for
  the choice that `to_datetime` took first, `.value` for a quantity in a list of numbers, and
  `DataFrame[ApertureRow]` for `PhotometryTable` (roadmap 0.8.41,
  [#3128](https://github.com/Baryon-Lang/Baryon/pull/3128)).
- An argument passed by position that is by name only gets an error that shows the same call with
  the name put in: write `stats.sem(a, ddof=0)` (roadmap 1.14.54).

### Known issues

- An array of `f32`s whose smallest value is 0.0001 prints as `[1.e-04]` where NumPy prints
  `[0.0001]`. The value is right (#3388).
- Two forms pass `baryon check` and then stop the build: `reversed(v)`, `list(enumerate(v))` or
  `list(zip(v, v))` of a class whose `__getitem__` can raise, in a function that does not say so
  (#3389), and a line longer than 65,535 characters, as in 0.5.0 (#3381).
- Valgrind can report a jump on an unset value in a release build that is right. A debug build of the
  same program shows none (#3347).
- Loops on a GPU have been tested on Mesa's software driver only, not yet on a graphics card.
- A loop on a GPU does not build when it uses a device array that is a field of a struct with a text
  field too. Keep the array in a variable, or in a struct of arrays alone (#3398).
- `math.sin` in a loop on a GPU makes the loop take about 45 seconds of processor time to start on
  Mesa's software driver, once per run of the program. The result is right. The time on a graphics
  card has not been measured (#3400).

### Coming in future releases

Already being built for the next releases:

- The full image editor: large pictures in tiles, color management, layers and tools in one
  window.
- More of AstroPy. The goal is 75% of the names meant to be built, from 69%.
- Loops on a GPU with more mathematical functions, tried on real graphics cards.
- More of the small forms of everyday Python.
- Faster first builds of programs that use much of the library.

[What works and what is coming](docs/reference/status.md) goes through the language and the
library in 191 rows. 171 of them still name something that a later release adds, often one small
form. `baryon build` names any such feature that a program uses before its time.

## 0.5.0: AstroBaryon and Photutils-Baryon, warnings, and command-line tools

Everything merged since 0.4.2. AstroBaryon and Photutils-Baryon, previews until now, become
prototypes you can build on: a program that reduces images, matches catalogs, measures stars or
folds a time series can be written with AstroPy's and Photutils' names, and its results are checked
against theirs. [Coming from AstroPy](docs/reference/astropy-transition.md) and [what of Photutils
is built](docs/reference/photutils-coverage.md) say what is there and what differs. The release also
brings Python's warnings, `argparse`, `hashlib`, XML, mathematical functions that are correctly
rounded and the same on every platform, and a first preview of loops on a GPU. Please [open an
issue](https://github.com/Baryon-Lang/Baryon/issues) for anything wrong, unclear or missing, with
what `baryon --version` prints.

**On a Mac, move from 0.4.0, 0.4.1 or 0.4.2 to this release.** Their debug builds, which `baryon
build` and `baryon run` make unless given `--release`, can give wrong values or crash in a function
with a `prange` loop, with no error first
([#2169](https://github.com/Baryon-Lang/Baryon/issues/2169), under Fixed). Linux is not affected.

### Platforms and install

As in 0.4.2: Linux on x86_64 with glibc 2.35 or newer and `clang` 15 or newer, and macOS 13.5 or
newer on Apple silicon. Download `baryon-0.5.0-x86_64-unknown-linux-gnu.tar.gz` or
`baryon-0.5.0-aarch64-apple-darwin.tar.gz` as [Install Baryon](docs/guide/install.md) shows, or
build from source with `cargo`. The VS Code extension, `baryon-0.5.0.vsix`, is attached to the
release beside them. The Earth orientation table the release carries is made from the IERS data of
2026-12-21 ([Earth orientation data](docs/reference/earth-orientation.md)).

### What may need a change in your program

Each of these compiled or ran in 0.4.2. The entries below say more.

- A file of your own named `argparse.byn`, `bytest.byn`, `gpu.byn`, `hashlib.byn` or `warnings.byn`
  has the name of a new standard module, and importing it is a compile error. Rename the file.
- `GCRS(obstime=t)` and `get_sun(t)` can raise `ValueError`, so a function that calls one catches
  the error or declares it, as in `Raises[None, ValueError]`.
- `d[n.tag] = (n, other.tag)`, where `tag` is a property and `n` was checked for `None`, is a
  compile error when both sides read a property or a struct's operator. Read the key first, `key =
  n.tag`.
- In `xs[a.index] = b.value`, a property or a struct's operator in the target runs after the value.
  It ran before, which shows only when both print or panic.
- Two members of an `Enum` with one value, `RED = 1` and `CRIMSON = 1`, are a compile error. They
  were two members that compare unequal, where Python makes them one. Give each its own value.
- A conditional whose branch reads a part of a new value, and which goes straight to a function,
  `print(sys.argv[1] if ok else "none")`, is a compile error, since it freed the text twice. Write
  `sys.argv[1].copy()`, or an `if` statement.
- `None in xs` on a list of a union with `None`, such as `list[Cat | Dog | None]`, is a compile
  error until it is built. 0.4.2 always gave `False`.
- A class's name where a value belongs, `gate = Gate` for `gate = Gate()`, is an error of
  `baryon check`, which let it pass.
- The last digit of `sin`, `exp`, `log`, `**` and the other mathematical functions may differ from
  0.4.2's and from Python's. A test that compares every digit needs its values recorded again.
- `erfa`, AstroBaryon and Photutils-Baryon now write warnings to the standard error, where AstroPy
  and Photutils write them. `-W ignore` or `BARYON_WARNINGS=ignore` hides them.
- A program whose settings say `iers_degraded_accuracy = "warn"` gets the Earth orientation table's
  end values and a warning for a time past the table; 0.4.2 raised.
- `special.hyp2f1` gives NaN where every form of it cancels, also at a few points with a c near -170
  where 0.4.2 happened to be right.

### Fixed

Each entry ends with the issues it closes and who found them.

#### Memory safety

- A conditional expression no longer frees a value twice. When a branch read a part of a new value
  and the conditional went straight to a function, as in `print(sys.argv[1] if len(sys.argv) > 1
  else "none")` or `show(names()[0] if ok else "")`, the program stopped with `double free` or read
  freed memory, in 0.4.2 too. `baryon check` now refuses it, as it does for a variable, and says
  what to write: a copy, `sys.argv[1].copy()`, or an `if` statement. A part of a list of literals,
  `["a", "b"][0] if ok else ""`, ran before and is refused too (#2283; found by Neon).
- On Apple silicon a debug build could give a function with a `prange` loop wrong values for its
  parameters, with no error: the small ones of a tuple, a struct or an optional, such as
  `tuple[bool, bool]`, and those after them, when eight others came first. It could also crash.
  `--release` was right. 0.4.0 to 0.4.2 have it; there, build with `--release` (#2169; found by
  Claude).

#### Wrong results

- With `--release` and `clang` 15, 16 or 17, a recursive function could give the answer from before
  a change: one that counts the nodes of a tree, called again after a branch was replaced, gave the
  old count. Those versions take the calls of a function to itself to read no other memory than its
  arguments; Baryon now writes such functions so that `clang` draws no such conclusion. `clang` 18
  was right, and so was Apple's 17.0.0, the only one of Apple's tested. 0.4.2 has the fault (#2319;
  found by Neon).
- Two members of an `Enum` with one value, `RED = 1` and `CRIMSON = 1`, are a compile error that
  names both. They compared unequal with no error, where Python makes them one member (#2314; found
  by Claude).
- `None in t` on a tuple is `True` when an item is `None`; it was always `False`, and `not in`
  always `True`. `None in xs` on a list of a union with `None`, `list[Cat | Dog | None]`, gave
  `False` too, and is a compile error until it is built (#2260; found by Claude).
- `x in [0.1, 0.2]` finds an `f32` or a `complex64` that is 0.1, as `x == 0.1` does; it was always
  `False` for a literal that `f32` rounds (#2261; found by Claude).
- A position at latitude 90 or -90 keeps its longitude on a map that draws the pole as a line, such
  as an all-sky `CAR` or `CEA`. `WCS.world_to_pixel_values` gave every such position the pixel of
  longitude 0, with no error (#2236; found by Claude).
- `special.hyp2f1` with a b or c next to a negative whole number was up to 1% off, or 0 or an
  infinity for an ordinary value, at some arguments with another parameter tiny. Where every form
  cancels it now gives NaN, also at a few points near c = -170 where 0.4.2 happened to be right
  (#2105, #2123; found by Claude).
- `special.ivp` and `special.jvp` with `n` of 2 or more at an order such as 1e-10 and a small `x`
  give their value, where they were infinite, NaN or the value at order 0 (#2104; found by Neon).
- `linalg.eig` gives accurate eigenvectors again for a matrix with subnormal entries beside entries
  near 1; one could be 33% off (#2124; found by Claude).
- `linalg.eig` and `eigvals` keep an entry near 1e-298 beside one near 1e298. The eigenvalues of
  `[[2, 1e-298], [1e298, 1]]` are 2.618 and 0.382, where they were 2 and 1, as NumPy still gives
  (#2107; found by Claude).
- A `SkyCoord` whose `pm_ra_cosdec` is NaN and whose `pm_dec` is a number has a proper motion, as in
  AstroPy. It counted as having none, so `.galactic.pm_b` gave the old `pm_dec` and
  `apply_space_motion` raised, where it now gives NaN; `pm_b` stops the program, as it does for
  every motion after a change of frame (#2114; found by Neon).
- A `SkyCoord` with a distance and a radial velocity gives AstroPy's last bit after a transform
  between frames without a time (#2110; found by Claude).
- An interval made from a negative number of seconds held `0.0` where AstroPy holds `-0.0` in its
  first part, as NumPy's rounding keeps the sign of zero.
- `xs[a.index] = b.value` runs a property or a struct's operator in the target after the value when
  the value holds a call, a property or an operator too, as Python does and as a call written there
  did; it ran before the value, which showed when the two print or panic (#2096; found by Claude).
- `special.sph_harm_y` gave 0 at some large degrees, those with values near 1 from about 1,950, as
  `sph_harm_y(2400, 600, 0.25, 0.0)`, which is 0.43. It is now right to degrees in the thousands
  (#2322; found by Claude).
- `Const2D(-0.0)` called with arrays gives `-0.0` (#2238; found by Claude).
- Renaming a FITS header's card to a long lower-case keyword writes it upper case, as AstroPy does
  (#2157; found by Claude).

#### Crashes and long waits

- Inputs that stopped the program or never ended now raise a `ValueError`, or Photutils'
  `IndexError`: an isophote with a negative `sma` or an ellipticity such as -1e100, `LombScargle`'s
  fast methods with times near 1e308, `BoxLeastSquares` with an infinite period or times 9e18
  periods apart, `aggregate_downsample` with a `time_bin_size` just below zero, and
  `astrobaryon.stats.histogram` with the largest `i64` as its number of bins (#1964, #1965, #1985,
  #2027, #2028, #2039; found by Neon).
- A plot with a line or a shape that leaves the axes through the pixel at their upper left corner
  saves its picture. It could stop the program with `index -1 is out of range` (#2338; found by
  Claude).
- `special.zeta(s, q)` with `q` below 0 and an `s` that is not whole gives its NaN at once, not
  after `s` steps (#2226; found by Claude).
- Checking a `match` on a union of structs no longer takes time that multiplies with every optional
  field inside them: one on four structs of eight parameters each took 24 seconds, and one on
  AstroBaryon's 29 models nearly five minutes (#2113; found by Claude).
- `baryon check` takes one pass over calls nested in an argument beside `[]` or `None`, where each
  level doubled the time (#1960; found by Claude).

#### Programs refused

- Two parts of one value, each indexed by an array or sliced from a list, go into one call after a
  check for `None`: `S(x.a[p], x.b[p])` was refused as moving `x`, though each makes a new value
  (#2109; found by Claude).
- Storing a slice of a field back into it, `self.names = self.names[1:3]`, builds; it was refused as
  moving a value into itself (#2146; found by Claude).
- A comprehension in a parameter's default builds, `xs: list[int] = [i for i in range(3)]`, where
  the build stopped (#2215; found by Claude).
- A class's name where a value belongs, `gate = Gate` for `gate = Gate()`, is an error of `baryon
  check` that says to call it. It passed the check and stopped the build (#2217; found by Claude).

#### New code and tools

- Found and fixed in code new since 0.4.2, before any release had it: `CCDData.multiply` and
  `divide` gave a NaN uncertainty at a NaN pixel when only one image had one (#2147; found by
  Claude); a `BlackBody` at a NaN temperature stopped the program (#2167; found by Neon);
  `match_to_catalog_sky` and `search_around_sky` gave no distance in space to any pair when the
  first position had none (#2175; found by Neon); and a damaged ephemeris file could stop the
  program where it now raises an error (#2174; found by Neon).
- Found and fixed in the new modules before any release had them: `abs(0.0)` in a loop on a GPU gave
  `-0.0` (#2212); `findtext` with a path such as `.//name` found nothing, with no error (#2213);
  `catch_warnings(record=True)` missed a warning already shown (#2214), a filter added again moved
  to the end (#2216), a filter's `module` did not match the start of a name (#2218) and an entry of
  `BARYON_WARNINGS` that cannot be read was skipped in silence (#2220); an `argparse` field `flag:
  bool | None = None` stopped the program at every start (#2219); some malformed XML documents gave
  another message than Python's (#2221); and a generic struct's field with the default `None` did
  not build (#2209). `x ** -x` just below 1 (#2225), some powers with an exponent near 1e-17 (#2253)
  and `exp` of 2 to the power -53 (#2233) were one step from the nearest float, as in 0.4.2, which
  did not promise it. All found by Claude.
- Found and fixed in the new `warnings` module before any release had it: in a `prange` loop, the
  records of a `catch_warnings(record=True)` block around the loop read as nothing, or as those of a
  block inside it (#2284; found by Neon); a loop in a function that a one-step loop calls ignored
  the program's filters (#2302; found by Claude); and a negative `lineno`, or one past every file,
  matched every line (#2285; found by Neon). The XML page says what
  `ET.tostring(default_namespace=...)` accepts (#2289; found by Neon), and the GPU page names two
  more forms that can keep the minus sign of a zero (#2313; found by Claude).
- Fixed between the freeze and the release: `x in [16777217, 1]` was `True` for an `f32` of 16777216
  (#2301; found by Claude), and `Polynomial1D`, `Chebyshev1D` and `Legendre1D` had lost
  `param_names` (#2312; found by Neon). A loop that calls `exp`, `sin` or `cos` behind a test, `if r
  < cutoff:`, makes the call only for the elements that pass, as in 0.4.2; it had made it for every
  element, up to ten times slower. Where most elements pass, such a loop takes up to 1.4 times as
  long as in 0.4.2 for `exp`, and 1.8 for a sine with a cosine (#2358; found by Claude). The nightly
  race check follows the warnings that a loop holds, where it reported races that were not there
  (#2281; found by Claude).
- The reference pages now say that `TRFLSQFitter` takes a shorter step where one makes the model NaN
  and AstroPy raises (#2237), that `CCDData.read` keeps the scaling cards of a signed-byte image, as
  they are in the file (#2239), and four statements on effective PSFs, warnings and profiles are
  corrected (#2240; all found by Claude).
- A debug build of the compiler itself stopped on a view passed to a parameter that may be `None`;
  releases were right (#2092; found by Claude). The release's own test gives the example
  `moon_from_jpl` the file it reads (#2222; found by Claude). The tests no longer leave a picture in
  `crates/driver` (#2145; found by Claude).

### Bugs fixed

This release fixes 63 bugs, each named with who found it at the end of its entry under Fixed: memory
safety 2; wrong results 32; crashes, hangs and leaks 14; compile errors and messages 6;
documentation 5; tests and tools 4. Found by Claude 46, Neon 17.

### Language

- A struct field may have a default, as a Python dataclass field does: `radius: f64 = 3.0` lets the
  struct be built without it, and each struct built gets a fresh value (decision 0097). Error types,
  `Copy` structs and generic structs take defaults too; a struct that defines `__init__` cannot yet.
- A struct's `@property` may raise: declare `-> Raises[f64, ValueError]`, and the function that
  reads `star.distance` catches the error or declares it, as for a call ([Properties that
  raise](docs/reference/properties.md#properties-that-raise), [decision
  0098](docs/decisions/0098-properties-that-raise.md), roadmap 1.7.42).
- A field is read straight off a call's result, `fitted().slope`, or off a conditional expression's,
  where the build stopped before ([Structs](docs/reference/structs.md#structs), roadmap 1.7.43).
- Class patterns on generic structs: `case Pair(a=x):` on a `Pair[i64]`, and on a union a pattern
  through an alias of one instantiation, `PS = Pair[str]` then `case PS(a=x):`. On a union of two of
  them the plain name is a compile error that says to write the alias (roadmap 1.7.30).
- `match` takes a generic struct apart alone too, not only as a member of a union. A method called
  on a union with a generic member builds in every order of the members' names
  ([Unions](docs/reference/structs.md#unions-of-structs), roadmap 4.2.7.6).
- `T | None` in a generic function or class where `T` is itself an optional, as `first(xs)` with
  `xs: list[int | None]`, builds, and holds one `None` as in Python (roadmap 1.7.20).
- `T | None` in a generic where `T` is a union is the union with `None`: `opt(pet)` gives a `Cat |
  Dog | None`, and one can be passed for a `T | None`. They were two types that did not convert
  (roadmap 1.7.29, #1046; found by Claude).
- `with Gate() as g:` binds a `g` declared before with a wider type, `g: Gate | None = None` or a
  union, for context managers and files (roadmap 1.7.31).
- `Final` constants of text and of truth values, `METHOD: Final = "median"`, where the build stopped
  before ([Constants](docs/reference/types.md#constants), roadmap 1.9.3).
- `d[n.tag] = (n, other.tag)`, where `tag` is a property, `n` was checked for `None` and both sides
  read a property or a struct's operator, is a compile error: the value now runs first, and moves
  `n` before the key reads it. Read the key first, `key = n.tag` (roadmap 1.9.2102).

### Warnings

- **Warnings.** The [`warnings`](docs/reference/warnings.md) module has Python's names: `warn` with
  a category and `stacklevel=2`, `simplefilter`, `filterwarnings`, `catch_warnings(record=True)`,
  and `-W` and `BARYON_WARNINGS` when a program runs. A category is a class with the base `Warning`.
  In a `prange` loop warnings are shown after it, in iteration order. `@deprecated` makes each call
  of a function a compiler warning, an error under `baryon build -W error`, and
  [`bytest.warns`](docs/reference/tests.md#checking-a-warning) checks a warning in a test (roadmap
  1.7.22 to 1.7.25).
- **`erfa` warns as `pyerfa` does.** A routine whose status says its result is doubtful, such as
  `dat` of a year past the leap-second table, gives an `ErfaWarning` with `pyerfa`'s text, and a
  `prange` loop gives one with the number of values. `Time`'s conversions give theirs too. The
  results are the same; `-W ignore::ErfaWarning` hides them (roadmap 1.7.26).
- **AstroBaryon and Photutils-Baryon warn as AstroPy and Photutils do**, with the same text and
  values, for data with NaN, fits that may have failed, searches that find nothing, FITS cards that
  bend the standard and the rest ([Warnings of the
  libraries](docs/reference/warnings.md#warnings-of-the-libraries)). A table with
  `iers_degraded_accuracy = "warn"` now gives its end values where it raised. `PSFPhotometry` takes
  `group_warning_threshold`. (Roadmap 1.7.26.)

### Standard library

- `argparse.parse_args(Options)` reads a tool's command line into an options struct, a struct that
  names the new trait `Fields`: fields with no default are positional arguments, the rest options
  and flags, as Typer maps them, with the help screen and errors Python's `argparse` prints, word
  for word ([Command-line tools](docs/reference/command-line-tools.md), decision 0096). Such a
  struct gets the class functions `fields()`, `from_texts()` and `docstring()`.
- **[`hashlib`](docs/reference/hashlib.md)**: `sha1`, `sha256` and `sha512`, with Python's names and
  digests, on byte arrays (roadmap 1.13.22).
- **[`xml.etree.ElementTree`](docs/reference/xml.md)**: `fromstring`, `parse`, `tostring` and
  `iterparse` read and write XML with namespaces, with Python's names and messages. No document type
  declarations, so a crafted file cannot expand entities (roadmap 3.28.1).
- **[`RBFInterpolator`](docs/reference/scattered-interpolation.md)** in `interpolate`: SciPy's
  interpolation of scattered points in any number of dimensions, with its eight kernels,
  `smoothing=`, `epsilon=` and `degree=` (roadmap 3.21.8).
- `byplot`: `set_xticks` and `set_yticks` put an axis's ticks where you say and name them,
  `subplots` takes `figsize`, `text` a `color` and `set_title` a `fontsize`
  ([Plotting](docs/reference/plotting.md#ticks-you-choose), roadmap 4.7.15).

### Loops on a GPU, a preview

- **The `gpu` module** (roadmap 4.5.2), a preview for Linux with a Vulkan driver. `gpu.to_device(a)`
  copies an array to a graphics card and gives a `DeviceArray`, `d.to_host()` copies it back, and a
  `prange` loop over device arrays runs on the card. The loop follows the rules of every `prange`
  loop, reductions, bounds checks and panics at the right line included. A device that is missing,
  full or lost raises `DeviceError`. A driver that computes on the processor is used only when a
  program or the environment variable `BARYON_GPU` names it. It has been tested on Mesa's software
  driver, not yet on a card. [Arrays and loops on a GPU](docs/reference/gpu.md) has the rules, and
  [What works and what is coming](docs/reference/status.md#arrays-and-loops-on-a-gpu) says what is
  left out.
- **`//`, `%`, `math.fmod` and `math.copysign` of floats in a loop on a GPU**, with the bits the
  processor gives (roadmap 4.5.2).
- **Slices of device arrays** (roadmap 4.5.2): `d[:, 0].to_host()`, `gpu.copy_into(d[0, :], a)` and
  a slice passed to a function copy or read only that part of the array.

### AstroBaryon

- `SkyCoord(c.ra, c.dec)` and `SkyCoord(ra=c.ra, dec=c.dec)` make a position from the angles of
  another, one or many, and two arrays of `Angle` make many positions, as in AstroPy ([Making a
  position](docs/reference/sky-coordinates.md#making-a-position), roadmap 4.2.4.14).
- One `SkyCoord` holding many positions goes straight to pixels: `WCS.world_to_pixel`,
  `skycoord_to_pixel` and every sky aperture of `photutils.aperture` take it, and `at` and `each`
  take single positions out of it ([Many positions on the
  sky](docs/reference/sky-coordinate-arrays.md), roadmap 4.2.4.12).
- `match_to_catalog_sky` and `search_around_sky` on `SkyCoord` arrays, and AstroPy's
  `match_coordinates_sky` and `search_around_sky` functions: each position's nearest catalog
  position, or every pair closer than a limit, on the `spatial` module's k-d tree queried in
  parallel, every index and angle AstroPy 8.0.3's to the bit; the distance in space is in parsecs,
  NaN where a side has no distance ([Matching catalogs](docs/reference/sky-matching.md), roadmap
  4.2.4.5).
- `Time.light_travel_time(skycoord, location=site)`, the barycentric light travel time from a site
  toward one position or many, from one time or a time each, for BJD_TDB; intervals of many
  (`TimeDelta` arrays) added to one time or to as many; `apply_space_motion` and `secz` on
  `SkyCoord` arrays. Every value is AstroPy 8.0.3's to the bit when AstroPy's `Time` carries no site
  ([Light travel time](docs/reference/astrobaryon-time.md#light-travel-time), roadmap 4.2.14.2).
- `transform_to(frame, erfa_astrom=ErfaAstromInterpolator(300 * u.s))`: into and out of `GCRS`,
  `CIRS`, `ITRS` and `AltAz` about 45 times faster when every position has its own time, as
  AstroPy's interpolator is, for a largest change of 0.06 microarcseconds in a star. Leave it out
  for satellites, which can move by arcseconds ([Faster transforms at many
  times](docs/reference/sky-interpolation.md), roadmap 4.2.4.6).
- `get_body_barycentric` and `get_body_barycentric_posvel`: where the Sun, the Moon and the planets
  are from the solar system's barycentre, and how fast they move, always in au and au a day, where
  AstroPy gives km from a JPL file ([Where a body
  is](docs/reference/sky-bodies.md#where-a-body-is-from-the-barycentre), roadmap 4.2.4.10).
- JPL ephemeris files: `solar_system_ephemeris = path` in `[coordinates]` of the settings file makes
  every `SkyCoord` frame seen from the Earth or the Sun take their places from that SPK file, and
  `get_body` the Sun, the Moon and the planets, as AstroPy's `solar_system_ephemeris.set(path)`
  does; `get_body(..., ephemeris=)` names a file, or `"builtin"`, for one call. Every value is
  AstroPy 8.0.3's with `jplephem`, to the last bit, and ERFA's built-in series stays the default
  ([JPL ephemeris files](docs/reference/jpl-ephemeris.md), roadmap 4.2.4.7).
- `GCRS(obstime=t)` and `get_sun(t)` can raise `ValueError`, when the settings file names an
  ephemeris file that cannot be read or does not cover `t` (roadmap 4.2.4.7).
- `astrobaryon.modeling.models` builds compound models, as AstroPy does: `+`, `-`, `*`, `/` and `**`
  join models of one input into a `CompoundModel1D` and models of two into a `CompoundModel2D`, `|`
  calls one model on another's values, and `astrobaryon.modeling.fix_inputs` holds one input of a
  two-input model. A compound grows in a loop, names its parameters as AstroPy does (`amplitude_1`),
  reads and sets them by name, gives AstroPy 8.0.3's values and derivatives to the last bit, and is
  fitted by the fitters, stars that touch included. With it come `Shift`, `Scale` and `Multiply`
  ([Compound models](docs/reference/astrobaryon-modeling.md#compound-models), roadmap 4.2.7.5).
- A compound model holds models a program writes itself: `CompoundModel1D(MyModel(...))` puts one
  in, `CompoundModel2D` one of two inputs, and the operators join it to AstroBaryon's models on
  either side, with AstroPy's parameter names, values, derivatives and fits. A `BlackBody` joins a
  compound the same way ([Models of your
  own](docs/reference/astrobaryon-modeling.md#models-of-your-own-in-a-compound), roadmap 4.2.7.6).
- Tied parameters in `LevMarLSQFitter` and `TRFLSQFitter`: flag a parameter `tied = True` and pass
  the function that sets the tied values as `tied=`, as AstroPy's `tied`; the function runs on every
  call of the model and its derivatives, and `CompoundModel1D.value` and `set_value` read and set
  parameters by name inside it. 48 recorded AstroPy fits match, `LevMarLSQFitter`'s to the last bit
  ([Tied parameters](docs/reference/astrobaryon-fitting.md#tied-parameters), roadmap 4.2.7.2).
- `astrobaryon.modeling.models` holds AstroPy's `BlackBody`, the Planck function of a temperature in
  kelvins, per unit frequency or, given a `scale` in `erg / (cm2 AA s sr)`, per unit wavelength,
  called on frequencies, wavelengths or photon energies, with `bolometric_flux`, `lambda_max` and
  `nu_max`, and fitted by the fitters. Values are AstroPy 8.0.3's to the last bit for the units it
  converts as AstroPy does ([Black bodies](docs/reference/astrobaryon-modeling.md#black-bodies),
  roadmap 4.2.7.4).
- `CCDData` gains AstroPy's `add`, `subtract`, `multiply` and `divide`, with another image, an array
  or a number: the unit, the mask and the uncertainty, a standard deviation, a variance or an
  inverse variance, with a correlation or without, are carried with the pixels, to AstroPy 8.0.3's
  last bit ([Arithmetic](docs/reference/astrobaryon-nddata.md#arithmetic), roadmap 4.2.15.5).
- `astrobaryon.visualization.wcsaxes`: `WCSAxes` draws an image with right ascension and
  declination, or any two celestial coordinates, along its edges and their grid over it, with
  AstroPy's ticks and labels, and marks `SkyCoord` positions on it ([Plots with sky
  axes](docs/reference/astrobaryon-sky-axes.md), roadmap 4.2.10.3).
- A guide page, [Calibrated frames, crowded stars and spectra](docs/guide/astronomy-calibration.md):
  CCD arithmetic with errors, PSF photometry, compound models with tied parameters and a finding
  chart with sky axes, each program beside its AstroPy and Photutils version (roadmap 4.2.12.3).

### Photutils-Baryon

- PSF photometry in `photutils.psf`: `PSFPhotometry` fits a model to every star of an image, from
  given places or a finder, with groups of overlapping stars fitted together; it takes masks,
  errors, bounds and a local background, and draws model and residual images.
  `IterativePSFPhotometry` subtracts the stars and looks for those they hid, and `fit_2dgaussian`
  and `fit_fwhm` measure one star. Results match Photutils 3.1.1 to 1e-9 given exact slopes for its
  groups ([Photutils' PSF photometry](docs/reference/photutils-psf-photometry.md), roadmap 4.7.11).
  A star whose pixels do not measure it, as one whose fit ran off the image, has NaN errors and flag
  16, where Photutils gives errors of 0 or a number of no meaning ([Stars the pixels do not
  measure](docs/reference/photutils-psf-photometry.md#stars-the-pixels-do-not-measure), roadmap
  4.7.23).
- `photutils.psf`: Photutils' models of a star's image. `GaussianPSF`, `CircularGaussianPSF`,
  `MoffatPSF` and `AiryDiskPSF` give the light at a point, their `...PRF` forms the light in a whole
  pixel, `ImagePSF` takes its shape from an image and `GriddedPSFModel` from a grid of them across
  the detector, which `stdpsf_reader` and `webbpsf_reader` read from STScI's files for Hubble and
  Webb. AstroBaryon's fitters take every one, and values and derivatives match Photutils 3.1.1 to
  1e-13 ([Photutils' PSF models](docs/reference/photutils-psf.md), roadmap 4.7.11).
- Effective PSFs in `photutils.psf`: `extract_stars` cuts stars out of an image, or the same stars
  out of several through their world coordinates, and `EPSFBuilder` makes from them a model of a
  star's image finer than the pixels, for `PSFPhotometry` to measure with. `make_epsf_from_psf`
  makes one from a finely drawn PSF. Given the same filling of gaps, models match Photutils 3.1.1 to
  1e-8 of their peak ([Photutils' effective PSFs](docs/reference/photutils-epsf.md), roadmap
  4.7.12).
- Simulated images in `photutils.datasets`: `make_model_image` draws any 2-D model once for each row
  of a table of its parameters, at the centres of the pixels or averaged over them, and
  `make_model_params`, `make_random_models_table` and `params_table_to_models` make and use such
  tables. `photutils.psf` gains `make_psf_model_image`, an image of stars at random places with the
  truth beside it. Images match Photutils 3.1.1 to 1e-14 ([Photutils' example images and
  noise](docs/reference/photutils-datasets.md#simulated-images), roadmap 4.7.2 and 4.7.15).
- `photutils.centroids` gains Photutils' `centroid_1dg` and `centroid_2dg`, which fit Gaussians to a
  star with its errors and mask, within 1e-12 pixels of Photutils 3.1.1 on Linux; `centroid_sources`
  takes `error=`, and `centroid_com` where no `centroid_func` is given ([Photutils'
  centroids](docs/reference/photutils-centroids.md), roadmap 4.7.7).
- `RadialProfile` fits a Gaussian and a Moffat to a star's profile: `gaussian_fit`, `gaussian_fwhm`,
  `moffat_fit`, `moffat_fwhm` and the fitted values, to 1e-12 of Photutils'. Every profile and curve
  of growth has its `apertures`, `plot` and `plot_error` ([Radial
  profiles](docs/reference/photutils-profiles.md#fitting-a-stars-width), roadmap 4.7.14).
- `SourceCatalog.select_label` and `select_labels` make a catalog of some of the sources, in any
  order, with nothing measured again ([Choosing
  sources](docs/reference/photutils-catalog.md#choosing-sources), roadmap 4.7.20).
- `SegmentationImage` draws itself: `imshow`, `imshow_map` with a colorbar that names each label,
  and `reset_cmap`, with matplotlib's pixels to the byte. `byplot`'s `imshow` takes a table of
  colours as `cmap`, as matplotlib's `ListedColormap`, and `alpha`, and `colorbar` takes `ticks` and
  `ticklabels` ([Photutils' segmentation](docs/reference/photutils-segmentation.md),
  [Plotting](docs/reference/plotting.md), roadmap 4.7.19).
- Plots in `photutils.psf`: `GriddedPSFModel.plot_grid` and `STDPSFGrid`, which reads every image of
  an STScI `STDPSF` file, draw a grid of star images, `SourceGroups.plot` the groups of overlapping
  stars and `EPSFBuildResults.plot_iterations` how an effective PSF settled ([Photutils' PSF
  models](docs/reference/photutils-psf.md#looking-at-a-grid-of-models), roadmap 4.7.15).
- `photutils.isophote`'s integrator names `BILINEAR`, `MEAN`, `MEDIAN` and `NEAREST_NEIGHBOR`, and
  `IsophoteList.get_names` ([Isophotes](docs/reference/photutils-isophote.md), roadmap 4.7.17).
- [Photometry with Photutils-Baryon](docs/guide/astronomy-photometry.md), a guide page: take away an
  uneven sky and measure every source, measure stars given by their place on the sky, follow a
  star's light outward and fit ellipses to a galaxy, each program beside its Photutils version. [A
  benchmark](bench/photutils/README.md) times those steps against Photutils 3.1.1 on a large image
  (roadmap 4.7.15).

### Mathematical functions

- The last digit of some results changes: `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`,
  `exp`, `log`, `log2`, `log10`, `sinh`, `cosh`, `tanh`, `cbrt`, `hypot`, `math.pow` and `**` of
  floats are now correctly rounded, for `f64` and `f32`. Each gives the float nearest the exact
  value, the same on Linux and macOS, in a debug and a release build, on a processor with or without
  fused multiply-add. The platform's maths library, called until now, misses that float now and
  then, and so do Python and NumPy: against glibc 2.39, `log10` and `tanh` of a random number change
  in 5 to 7% of cases, `sinh` and `cosh` in 23 to 26%, `cbrt` in 46%, `hypot` in 0.6%, and the
  others in under 0.4%. A program compared digit for digit with an earlier version's output, or with
  Python's, can differ there ([Correct
  rounding](docs/reference/array-functions.md#correct-rounding),
  [study](docs/design/correctly-rounded-maths-study.md), roadmap 1.13.25).
- A loop that takes `exp`, `sin` or `cos` of `f64`s and calls only mathematical functions runs eight
  iterations at once in a release build, with the same bits and with sums still added in order. On
  x86-64 with fused multiply-add a loop that does little but `exp` takes 0.4 times as long as in
  0.4.2, and one of sines about half. Taking a time series from UTC to TDB and folding it takes 0.76
  times as long on one core and 0.79 times on four ([In
  loops](docs/reference/array-functions.md#in-loops), roadmap 1.13.26).
- A loop that stores a function's result in an array, `out[i] = sin(x[i])`, makes its index checks
  once before it starts, as other loops do (roadmap 1.13.26).
- Slower where those functions are called one at a time, for the same bits on every platform: moving
  stars between sky frames takes 1.10 to 1.18 times as long. A survey catalog's pipeline takes the
  same time, and the larger ERFA routines 0.82 to 1.04 times. On a processor without fused
  multiply-add, made before about 2013, the time series takes 1.71 times as long (roadmap 1.13.25).

### Faster programs

- A list literal of constants that its function only reads is read in place, with no allocation and
  no copy, so a table of coefficients inside a function costs nothing to make. ERFA's routines use
  it: `erfa.nut00a` takes 33 µs where it took 59, `epv00` 23 where it took 34 and `dtdb` 3.9 where
  it took 9.6, with the new functions and loops of rows 1.13.25 and 1.13.26 (row 2.10).
- `sorted` of many floats in no order takes about half the time, and `median`, `quantile` and
  `percentile` of long arrays less than half, with the same results: for a 2048 by 2048 image
  `HistEqStretch` takes 0.25 s, where it took 0.39 s, and the percentile limits 0.06 s, where they
  took 0.15 s (roadmap 4.2.10.2).
- `convolve` runs on every core and several values at a time, with the same bits: on 4 cores a 2048
  by 2048 image takes 0.07 s with 9 by 9 weights, where it took 0.53 s, and 0.28 s with 25 by 25,
  where it took 4.3 s. `sigma_clip` of such an image takes 0.29 s, where it took 0.42 s, and along
  its columns 0.05 s, where it took 0.22 s (roadmap 4.7.22).
- `fft2`, `ifft2`, `rfft2`, `irfft2` and `convolve_fft` run on every core and compute their tables
  once, with the same digits: on 4 cores `convolve_fft` of a 2048 by 2048 image takes 1.0 s, where
  it took 2.9 s, and `fft2` of 1024 by 1024 values a quarter of the time (roadmap 4.2.9.5).
- `spatial.KDTree` builds about four times faster and its nearest-neighbour queries allocate less;
  every result is the same (roadmap 4.2.4.5).
- Writing a number as text is about 4 times faster, with the same digits: `to_csv` writes a million
  rows of six `f64` columns in 1.3 s, where it took 5.4 s, and a million f-strings of one float take
  0.15 s, where they took 0.6 s (roadmap 1.13.23).
- `x in [a, b, c]` with the list written out there compares `x` with each item and makes no list,
  for numbers, `bool`s, enum members and text literals (roadmap 4.2.4.15).
- A `SkyCoord` of many positions transforms faster, with the same digits: on 4 cores a million
  positions with distances take 0.05 s into `HCRS`, where they took 0.09 s, and 100,000 with a time
  each take 0.05 s into `FK4`, where they took 0.15 s (roadmap 4.2.4.16).
- Exact transforms into `AltAz`, `CIRS` and `ITRS` are faster when every row has its own time, with
  the same digits: on one core a row takes 64 µs into `AltAz`, where it took 81, and 66 µs into
  `CIRS`, where it took 103 (roadmap 4.2.4.13).
- A `Time` of many changes scale once per run of equal times, and reading the Earth orientation
  table takes 10 ms, from 130.
- An `Angle` read from text, 300,000 in 0.19 seconds where 0.4.2 took 2.4, and a `Time`
  read from text, 0.07 seconds where it took 0.22. Both read the text's bytes once instead of
  cutting it into pieces, with the same values and messages (roadmap 4.2.4.15).
- `CCDData.write` takes about half the time and half the memory, with the same file: a 2048 by 2048
  image with an uncertainty and a mask writes in 0.11 s, where it took 0.20 s (roadmap 4.2.15.4).
- `fits.CompImageHDU` compresses its tiles on every core and `zlib.compress` finds its matches
  sooner, with the same bytes: on 4 cores a 2048 by 2048 image of `i16`s coded `GZIP_2` writes in
  0.38 s, where it took 1.3 s, and coded `GZIP_1` in 0.23 s, where it took 0.60 s (roadmap 4.2.5.6).
- Photutils-Baryon uses every core to find what is in an image: `Background2D`, the star finders,
  `find_peaks`, `detect_sources` and `deblend_sources` take a third to a fifth of the time they took
  on 4 cores, with the same results to the last bit. So do `ndimage`'s `correlate`, `convolve`,
  `maximum_filter`, `minimum_filter` and `zoom` ([ndimage's cost](docs/reference/ndimage.md#cost),
  roadmap 4.7.15).
- `SourceCatalog` measures its sources on every core, with the same digits: 18,000 sources take 0.34
  s on 4 cores and 0.8 s on one, where they took 1.2 s (roadmap 4.7.21).
- Photutils-Baryon's `SourceCatalog` and AstroBaryon's `aggregate_downsample` no longer read the
  whole input again for each source or each gap between bins: 1,600 sources on a 2000 by 2000 image
  take 0.61 s instead of 5.4 s, and 500,000 rows into 9,600 bins 0.11 s instead of 4.9 s, with the
  same results (roadmap 4.2.15.3; #1854).
- The AstroBaryon pipeline benchmark, a survey catalog, a cross-match with cosmology and a time
  series, stage by stage against AstroPy 8.0.3 on one core and four
  ([`bench/astrobaryon/pipelines/`](bench/astrobaryon/pipelines/README.md)); the performance target
  now gives its measured figures.

### Faster builds

- Faster builds: `baryon build`, `run`, `test` and `check` read only the standard-library files a
  program uses, where they checked all 160,000 lines each time. That took 0.6 seconds of every build
  (roadmap 2.12).
- Faster builds of functions with many loops: a 71-line program of array reductions builds in 1.3
  seconds instead of 6.5. The pass that moves bounds checks out of loops asks which blocks come
  before others only where it needs to know (roadmap 2.11).
- Faster builds of functions with many ways out, a `raise` or a call that can fail: the code that
  frees what a function owns is written once and shared, not repeated at each exit. `clang` takes a
  third less time over a program that reads a FITS file (roadmap 2.12).

### Known issues

None of these is a memory-safety bug, and none gives a wrong result in ordinary code.

- [#2171](https://github.com/Baryon-Lang/Baryon/issues/2171) An eigenvector of `linalg.eig` can be
  wrong, by 12% in the case found, for a matrix that mixes entries near 1 with ones near 1e-160 and
  smaller. NumPy is right for that matrix, and loses digits for others like it about as often.
  Ordinary matrices are not affected. 0.4.2 has it too (found by Neon).
- `d.get(key)` is refused for a dictionary whose values may be `None`, such as
  `dict[str, int | None]`, although those values copy. Test `if key in d:` and read `d[key]`
  ([#2287](https://github.com/Baryon-Lang/Baryon/issues/2287), found by Neon).
- Three mistakes pass `baryon check` and stop `baryon build` with a message that does not name
  them, as in 0.4.2: a `list[None]` ([#2286](https://github.com/Baryon-Lang/Baryon/issues/2286),
  found by Neon); a type or a module used as a value, `half(int)`
  ([#2295](https://github.com/Baryon-Lang/Baryon/issues/2295), found by Claude); and an attribute
  that a list or a dictionary does not have, `xs.shape`
  ([#2337](https://github.com/Baryon-Lang/Baryon/issues/2337), found by Neon).
- Two functions of a class that take no `self`, have one name and differ in their first parameter
  alone, are refused as defined twice. Give them two names, as in 0.4.2
  ([#2186](https://github.com/Baryon-Lang/Baryon/issues/2186), found by Claude).
- `special.struve(v, x)` gives 0 or NaN for some `x` below `v` from about order 700 up, past the
  orders its page says are tested. 0.4.2 does the same
  ([#2315](https://github.com/Baryon-Lang/Baryon/issues/2315), found by Claude).
- A warning that an `error` filter should raise is lost when the filter is set in the body of a
  `prange` loop, that loop is in a function called from a `prange` loop of one step, and the same
  line has given the same warning before
  ([#2350](https://github.com/Baryon-Lang/Baryon/issues/2350), found by Claude).
- Two members of an `Enum` with one value are not reported when a shift, a bit operator or a tuple
  makes it, as in `X = 4` and `Y = 1 << 2`. They compare unequal, where Python makes them one
  member. 0.4.2 does the same ([#2356](https://github.com/Baryon-Lang/Baryon/issues/2356), found by
  Claude).
- A loop that calls `exp`, `sin` or `cos` behind a test that most elements pass, such as `if r <
  cutoff:`, takes up to 1.4 times as long as in 0.4.2 for `exp`, and up to 1.8 times for a sine
  with a cosine. The results are right (#2358, found by Claude).
- `special.sph_harm_y` has the wrong sign for an odd `m` when `theta` lies outside 0 to π where its
  sine is negative. 0.4.2 does the same (#2377, found by Neon).
- A power of floats in a `Final` constant, `SCALE: Final = 1.7 ** 0.3`, is worked out by the maths
  library of the machine that builds the program, so its last digit can differ from the same power
  in a function (idea I.98).
- Loops on a GPU have been tested on Mesa's software driver only, not yet on a graphics card.

### Coming in future releases

Already being built for the next releases:

- Tables that keep units, times and sky positions in their columns, read from and written to
  AstroPy's files.
- An image library: PNG, JPEG and TIFF pictures, filters, selections, layers, brushes and text.
- Lining up and stacking a night's frames, with satellite trails and cosmic rays removed.
- More of Python's everyday forms, such as `insert`, `extend` and `reverse` on a list.
- `sin`, `exp` and the other mathematical functions in GPU loops.

[What works and what is coming](docs/reference/status.md) says, feature by feature, what the
compiler builds and what follows. `baryon build` names any feature of the reference that a program
uses before its time.

## 0.4.2: 480 fixes, and more of AstroBaryon and Photutils-Baryon

Everything merged since 0.4.1. Most of it is fixes: every real bug that 0.4.1 listed as known, and
those that Claude threads and Neon, a Gemini agent working beside them, found since. One was a
memory-safety bug, and it is fixed. What was found late and left is listed under Known issues.
Beside the fixes, 0.4.2 carries the work toward 0.5.0: `SkyCoord` and `Time` that hold arrays, more
sky frames, world coordinate systems, models and their fitters, periodograms, convolution, images
with units and uncertainties, compressed FITS images, and Photutils' detection, segmentation,
catalogs, centroids, isophotes, profiles and sky apertures. Those are previews: they work and are
tested, but they may change before 0.5.0. Please
[open an issue](https://github.com/Baryon-Lang/Baryon/issues) for anything wrong, unclear or
missing, with what `baryon --version` prints.

### Platforms and install

As in 0.4.1: Linux on x86_64 with glibc 2.35 or newer and `clang` 15 or newer, and macOS 13.5 or
newer on Apple silicon. Download `baryon-0.4.2-x86_64-unknown-linux-gnu.tar.gz` or
`baryon-0.4.2-aarch64-apple-darwin.tar.gz` as [Install Baryon](docs/guide/install.md) shows, or
build from source with `cargo`. The VS Code extension, `baryon-0.4.2.vsix`, is attached to the
release beside them. The Earth orientation table the release carries is refreshed from the IERS data
of 2026-12-21 ([Earth orientation data](docs/reference/earth-orientation.md)).

### What may need a change in your program

Each of these compiled or ran in 0.4.1. The entries below say more.

- A call may not name a keyword the built-in does not take, name one twice, or pass an argument
  past the last. `range(1, 5, foo=2)`, `min(1, 2, default=0)`, `print(x, sep="", sep=" ")` and
  `Array.zeros(3, f64, 7)` are compile errors. 0.4.1 ignored what it did not know.
- A `dtype=` that disagrees with the type written on the class or the annotation is a compile
  error, as in `a: Array[f64, 1] = Array.zeros(4, dtype=i32)`.
- `Array.loadtxt(max_rows=-1)` raises `ValueError`. Leave `max_rows` out, or pass `None`, to read
  every row.
- `fits.getdata(path, ext=-1)` and `Catalog(path, hdu=-1)` read the last HDU. In 0.4.1 a negative
  number stood for no choice.
- `fits.getdata` of an integer image into floats gives NaN for the pixels its header marks as
  `BLANK`; it gave the stored number.
- `fits.Header([])` is a compile error, because a header now takes texts or `Card`s and an empty
  list says neither. Write `fits.Header()`.
- `SkyCoord(x, dec=y)`, one angle in order and one by name, is a compile error; AstroPy raises
  there. Name both, or neither.
- `ndimage.zoom` can raise `ValueError` as well as `RuntimeError`, so a function that calls it must
  catch both or name both in its return type, as in `Raises[None, ValueError | RuntimeError]`.
- A quantity in another unit that is one of several values unpacked into fields, items or elements,
  or that a loop gives to one, is a compile error. Convert it first with `.to(u.km)`. 0.4.1 did not
  store it, or stored it without converting.
- `list(x)`, `tuple(x)`, `dict(x)` and `str(x)` of a type that no stage builds yet are compile
  errors in a generic function too, also when nothing calls it. 0.4.1 passed over the body.
- `h5by` refuses an HDF5 file that is cut short, damaged at its start or still open for writing, as
  h5py does.
- `curve_fit` panics on a NaN or infinite `xdata` or `ydata`; it gave `p0` back.
- `x ** 2`, `x ** 0.5` and `x ** -1` are computed as `x * x`, a square root and `1 / x` in every
  build, so a last digit may differ from 0.4.1's debug builds and from CPython's.
- `2.0 ** x` takes longer in a release build. `math.exp2(x)` is the fast form.
- Building takes longer: about 0.3 seconds more for every program, since the library grew by 40%,
  and 2 to 4 seconds more with `--release` for one that reads a FITS image or uses `SkyCoord`.
  Reading a `Time` or an `Angle` from text takes about 3 times as long as in 0.4.1, now 3 and 6
  microseconds each.

### Fixed

Each entry ends with the issues it closes and who found them.

#### Memory safety and leaks

- A call that `@default_types` completes checks the type arguments its arguments fix against their
  bounds, and a default against its own: `Two(words)` with a `list[str]`, on `class Two[A: Copy,
  B]`, was built, copied the list bit for bit and freed it twice. Such calls nested in one
  another's arguments are checked once each, not 2, 4, 8 times. A generic call converts a quantity
  to the unit its parameter names, as a plain call does (#1905, #1906; found by Claude).
- A value returned from inside a `with` block, or a nested list stored into a mask or position
  selection, leaked what it held when building it raised part way (#1371, #1475; found by Neon).
- A `netCDF4.Dataset` or an `h5by.File` that nothing keeps no longer leaks its description (#1848;
  found by Neon).
- A `fits.getheader` that nothing keeps no longer leaks its cards (#1828; found by Neon).
- `rows[len(rows) - 1] = row()` on a list of arrays, `stars[last()].flux = row()` and any other
  store of a whole array whose target calls a function frees the array it replaces; each one
  leaked it (#2083; found by Claude).
- A `DataFrame.assign` with several columns, a frame filled from another, and a variance along an
  axis with a computed `ddof` leaked what they had built when a later part of the expression
  raised (#1315, #1482, #1508; found by Neon).

#### Language and compiler

- A keyword that a built-in does not take is a compile error. Two kinds of call used to compile
  and are now refused: `min` or `max` of several values with a keyword, `min(1, 2, default=0)`,
  which compared the keyword's value too and gave 0; and `Array.zeros`, `Array.ones` or
  `Array.fill`, `Array[f64, 1].zeros` and its kin included, with a keyword other than `dtype=`,
  such as a misspelled `dtyp=f32`, which was dropped. `Array([1.0], dtype=f32)`, and any keyword
  of `Fixed`, `list`, `dict`, `tuple`, `str` or `Exception`, passed `baryon check` and then failed
  to build; write `Array(values).astype(f32)` (#1875; found by Claude).
- A `dtype` given to `Array.zeros`, `Array.ones` or `Array.fill` decides the element type, so
  `Array[f64, 1].zeros(4, dtype=i32)` and `a: Array[f64, 1] = Array.zeros(4, dtype=i32)` are
  errors, where the other type won without a word (#1900; found by Neon).
- An argument after the `dtype` of `Array.zeros`, `ones` and `fill` is an error; it was dropped
  without a word (#1958; found by Claude).
- `baryon check` refuses the arguments that `range`, `prange`, `zip`, loops over a `dict` and the
  methods of lists and arrays do not take. `range(1, 5, foo=2)` dropped the keyword without a
  word, and the others failed to build. So does a function that a built-in class does not have,
  such as `list.fromkeys`; `Fixed[f64, (3,)].zeros()`, without an alias, now builds (#1990, #1991,
  #1992; found by Neon).
- A keyword given twice in one call is an error in every call, as in Python. `print`, `sorted`,
  `prange`, `open` and others took the last or read both (#1998, #1999, #2000; found by Neon).
- `baryon check` refuses the functions kept as values that the build cannot compile: given to a
  plain type parameter, in a list, in an annotated container or optional, and chosen by a
  conditional expression (#1951, #1952, #1959; found by Neon and Claude).
- `Array[f64, 1].zeros(n)` and `Array[f64].zeros((n,))`, the element type written on the class,
  build the array `Array.zeros(n, dtype=f64)` builds; they passed the checker and then failed to
  build (#1668; found by Claude).
- A function whose left-out parameter is a `Callable` with a default compiles when passed as a
  shorter `Callable`; a trait method that takes a `Callable` compiles on a union receiver; and a
  call through a local that holds a function may leave out the function's defaults (#1728, #1729,
  #1731; found by Neon).
- A default function brings its own default functions along, so a left-out `Callable` parameter
  whose default itself leaves one out compiles (#1847; found by Neon).
- A function that received a function no longer runs it in place of a named one of the same
  signature: a left-out `Callable` argument runs its default, and a name, argument or tuple item
  that may be either function is reported when building; an expression whose value is a function
  is computed, so its side effects and errors happen; a function in a dict is refused; and
  `t[0](x)` calls a received function held in a tuple (#1796, #1797, #1800, #1803; found by
  Claude).
- A target of unpacking or of a `for` loop gets an assignment's checks, so an element of a text
  array, a property and a frame's `shape` are refused instead of losing the write, and a dict's
  entry stored while the dict is held, `d["b"] = len([d])`, is refused instead of leaking its
  table (#1339, #1343; found by Neon).
- Compiler forms that gave a wrong result now build right or are refused: `range`, `prange` and
  `simd` loops count without wrapping, a negative index into a tuple with an unpacked part, a
  property called through its class or a union and a call of a value that may be `None` are check
  errors, floor division over integer arrays panics at the smallest value by -1, embedded and
  promoted generic methods and trait calls with their own type arguments take the right instance,
  a chained struct comparison with `None` builds, and an `unchecked` view takes slices (#1242,
  #1253, #1272, #1273, #1311, #1319, #1329, #1330, #1341, #1342, #1351, #1353, #1354, #1388; found
  by Neon).
- `reversed`, `enumerate` and `zip` walk a long range of `i8`, `i16` or `i32` instead of
  panicking, and a step of the smallest `i64`; a range of more numbers than an `int` counts panics
  in `--release` too; `@default_types` fills only the type arguments a call leaves open, and one
  that names its own class is refused; the compiler no longer hangs on generic structs that hold
  each other with ever larger type arguments; a property promoted from an embedded generic struct
  builds; and `zeros` of `Array[str, 1]` or `Array[int | None, 1]` is refused with a clear message
  (#1727, #1730, #1732, #1774, #1794, #1795, #1798, #1799; found by Neon and Claude).
- A `range` whose next value would pass the largest `int`, as with a huge step, wrapped around and
  looped for ever; it stops (#1254; found by Neon).
- The count of `enumerate` past the largest `int` panics in a debug build instead of wrapping, and
  `interpolate.BSpline` and `stats.histogram` name the mistake when `k` or `bins` is the largest
  `int` (#2001, #2002, #2003; found by Neon).
- A type parameter's instance that Python refuses with `TypeError`, a complex value converted to a
  real type or a width on a list, stops the build with an error naming roadmap item 1.7.32 (#1211;
  found by Claude).
- Programs that clang refused, or that hung `baryon build`, now build or get a clear error: a
  generic constructor storing a `T` in a `T | None` field, a union member unpacked into a `T |
  None` of the union, an `InOut[T | None]` argument with `T` fixed to `None`, an error left
  unhandled by `main` or a test that holds an array, a generic struct holding a frame or text
  array as a union member, a method defined once per signature called through an embedded field,
  and a generic struct holding itself with a larger type argument, which is now an error (#1238,
  #1318, #1338, #1345, #1346, #1498, #1499; found by Neon).
- A struct that reaches a generic one holding ever larger instances of itself no longer hangs
  `check` and `build`, and a generic struct with more than sixteen instances of another is checked
  to the end (#1950, #1954; found by Neon).
- A method of a generic struct that builds the same struct at other type arguments, `Sum(self,
  other)` inside `Sum[A, B].plus[C]`, is a `Sum[Sum[A, B], C]`; it was refused as a `Sum[Sum[A,
  C], C]` (#1697; found by Claude).
- `x ** 2`, `x ** 0.5`, `x ** -1`, powers of 2, 4, 8 and so on, and `math.exp2` of a constant give
  the same last digit in a debug and a release build. `**` with an exponent written as 2, 0.5 or
  -1 is `x * x`, a square root or `1 / x`; every other power, and `math.pow`, is C's `pow`, so
  `2.0 ** x` takes longer in a release build than it did, and `math.exp2(x)` is the fast form.
  Library functions whose Python original squares a number with C's `pow`, such as
  `photutils.isophote`'s fits, call `math.pow`, so release builds now give the original's last
  digit too (#1946; found by Claude).
- A `math` function of an `f32` constant gives the same last digit in both builds; a release build
  worked it out in `f64` (#1957; found by Claude).
- Units convert once and everywhere: a conditional `Owned` argument, a `Final` default in another
  unit, an optional array quantity and an overloaded call's argument; `q.value += x` is refused
  like `q.value = x`; `(u.mag / u.mmag) ** 0.5` is a unit; and a note for a method of other
  receiver types names each type once (#1229, #1356, #1360, #1361, #1362, #1379, #1531; found by
  Neon).
- A `Quantity[unit] | None` that is not narrowed prints its unit, `1.5 pc`, or `None`, in `print`
  and in an f-string, as `AstroPy` prints it (#1658; found by Claude).
- A unit in degrees Celsius is named a temperature, or a heat capacity, in the message for units
  that do not convert, and a `Quantity` of `f32` numbers converted with `equivalencies=` is a
  compile error, since the conversions work in `f64` (#1770, #1782; found by Neon).
- A program reads `sys.argv` in one pass, however many arguments it is given; the time grew with
  the square of their number, 6 s for 16,000 file names and now 0.013 s (#1876; found by Claude).
- A power over an array or in a loop, such as `8.0 ** a`, gives the same digits in a release build
  as in a debug build. A power of 8 is slower for it, as fast as any other power (#2009; found by
  Claude).
- A program that uses `**` with a value known only when it runs builds with clang 15 again, the
  oldest `baryon build` takes and the one Ubuntu 22.04 installs (#2115; found by Claude).
- A generic function that calls itself with a larger type each time, as in `nested((x, k), k -
  1)`, is an error at the call; the build ran until memory was gone (#2011; found by Claude).
- `a ** N` on an array, with `N: Final = 2`, gives the digits of `a[i] ** N`; the last digit could
  differ (#2012; found by Claude).
- A module-level function in a tuple in a generic struct's field can be called from there,
  `Box((sq, 1)).value[0](2.0)`, and a `Callable` parameter in a list of tuples can too, `for h, n
  in [(f, 1)]`. One read straight out of a struct, or chosen with its tuple, `(f, 1) if c else (g,
  1)`, is an error of `baryon check`, where only the build stopped (#2014, #2015; found by Neon).
- `m[:, 0] = d["a"]`, an array in a dict stored into a slice, builds; clang refused it (#2018;
  found by Claude).
- A generic function that calls itself twice with larger types, as in `grow((x, 1), k - 1) +
  grow((x, 1.0), k - 1)`, is an error; the build ran without end (#2032; found by Claude).
- `enumerate`, `zip` and `reversed` of a `dict`, its views, a file or an iterator class,
  `reversed` of a `str`, and `list`, `min` and `max` of a `dict` are errors of `baryon check` that
  say what to write; only the build stopped (#2033; found by Claude).
- Appending or storing a tuple that holds another function names the two functions, since their
  types print alike, and the function types page says that such a tuple of two `Callable`
  parameters does not build (#2034, #2035; found by Claude).
- A `Callable` parameter unpacked straight from a struct's list or tuple and then used, as in `for
  g, n in jobs.items: g(n)`, a comprehension or a `match`, is an error of `baryon check` that says
  to put the list or tuple in a variable first; only the build stopped (#2047, #2066; found by
  Claude).
- A `prange` inside a counted loop builds; clang refused it (#2041; found by Neon).
- `int(text)` and `float(text)` refuse the separators `"\x1c"` to `"\x1f"` around a number, as
  Python does (#2044; found by Neon).
- A quantity is converted once inside a loop over text or structs, or one that moves a value; `x:
  Quantity[u.deg] = 60.0 * u.arcmin` there gave 1/60 of a degree without a word, and so did an
  argument in another unit. Programs that convert units in such a loop printed wrong numbers in
  0.4.1 (#2088; found by Claude).
- A quantity in another unit unpacked into a field, a list item, an array element or a dictionary
  value, `star.distance, star.count = 3000.0 * u.m, 7` with a field in km, is a compile error; the
  target kept its old value without a word, and a dictionary took 3000 as km. So is one a loop
  gives, `for star.distance in [...]`. Convert it first with `.to(u.km)` (#2093; found by Claude).
- A program builds to the same bytes every time. The flags that say which values are still to be
  freed were numbered in an order that changed from run to run (#2099; found by Claude).
- A quantity whose unit is the target's spelled another way, `spring.energy, spring.count = 3.0 *
  u.N * u.m, 7` with `energy: Quantity[u.J] | None`, compiles; clang refused the program (#2095;
  found by Claude).
- Built-in calls that no stage builds yet are errors of `baryon check` that say what to write:
  `list(x)`, `tuple(x)` and `dict(x)`; `str(x)` of anything but text, a path or an array of text;
  `bool(x)` of anything but a `bool`; `len` of a tuple; `min` and `max` of a file or a frame; and
  a loop over the rows of a grid. Only the build stopped (#2071; found by Neon).
- A comprehension over an iterator class inside a loop's iterator, `for x in [y for y in
  Countdown(3)]`, is an error of `baryon check`, and an iterator class whose arguments hold a list
  comprehension can be looped over (#2070; found by Claude).

#### Numerics and arrays

- `linalg`'s `svd` finishes on every ordinary matrix with many rows. It raised "SVD did not
  converge" on a few of full rank, and so did fits with `TRFLSQFitter` (#1988; found by Claude).
- `linalg.svd` keeps a singular value whose square underflows, and gives its vector unit length
  (#1944; found by Claude).
- Complex `linalg.eigh` no longer lets huge numbers in the entries it ignores turn the eigenvalues
  into zeros (#2004; found by Neon).
- `least_squares`, `svd`, `make_interp_spline` and `ndimage` at their edges, as in SciPy.
  `method="lm"` stops when `fun`'s residuals change length, where it cut a longer array short and
  reported success, and gives status -1 for no parameters; `method="trf"` fits under bounds up to
  1e308 and at singular values of 1e62; `linalg.svd` converges for columns of very different
  lengths; `gaussian_filter1d` raises for a `sigma` of 0, where it gave NaN; an image with no
  pixels reads `cval` in every mode; and a spline of points without values panics with SciPy's
  message (#1862, #1863, #1864, #1865, #1866, #1867, #1868; found by Neon).
- `least_squares(method="trf")` stalled at the start when a singular value passed about 5.6e51, as
  SciPy does; it converges (#1533; found by Neon).
- `least_squares(method="trf")` with a start on bounds near the largest `f64` answered at an
  infinity, as SciPy does; it stays finite and inside the bounds (#1532; found by Neon).
- `curve_fit` panics with SciPy's message on a NaN or infinite `xdata` or `ydata`, where it gave
  `p0` back as if it were the fit (#1938; found by Claude).
- `curve_fit`'s `pcov` is SciPy's to the bit, its sums now fused multiply-adds in OpenBLAS's
  order; it differed in the last bit or two (#1689; found by Claude).
- `special.gammainccinv`, `chdtri` and `pdtri` find their answer at a shape from 1e5 and a small
  probability, where they gave about half of it: `gammainccinv(1e8, 1e-20)` was 5.03e7 for
  1.0009e8 (#1936; found by Claude).
- `special`'s `gammaincinv`, `gammainccinv` and `chdtri` give the right tiny number, or 0, at a
  tiny shape, not about 1e-203, and NaN at an infinite one, not ∞ (#1984, #1987; found by Neon and
  Claude).
- `special` at the ends of the number range: `hyp1f1` at a large b, which stopped the program or
  gave ∞ or a wrong number; `wofz` far out below the real axis, NaN for a value near 0; `hyp2f1`
  where only a factor overflows, −∞ for −3.7e286, and polynomials past the largest `f64`, NaN for
  ±∞; and `kv`, `kve` and `yv` of a tiny order at x below 1.1e-308, 5e9 for 713.9 (#1939, #1940,
  #1941, #1942, #1943; found by Claude).
- `special.hyp2f1` is the polynomial's value for a negative whole c below a whole a, where it
  could have the wrong size or sign, 0 where the function is 0, not NaN, and past x = 1 the value
  where it is real, as `hyp2f1(1.0, -3.5, -3.5, 1.5)`, not NaN. For negative whole a, b and c it
  keeps its digits just past 1, where it and SciPy could lose them all: 0.8% at `hyp2f1(-18.0,
  -18.0, -26.0, 1.1532411012589847)`. `special.beta` is 0 or -0 when a + b is a whole number at
  most 0, not NaN, and `hyp1f1(-2.0, -2.0, 0.0)` is 1. A NaN in the imaginary part of `irfft`'s
  last entry for an even length is ignored, as in NumPy (#1877, #1878, #1879, #1880, #1881, #1882,
  #1885, #2079, #2091, #2097, #2103, #2106; found by Neon and Claude).
- `special`'s `hyp2f1` near x = 1 keeps the digits of a tiny parameter where c − a − b is near a
  whole number; it could be 4% off or worse. Nor does it lose them where a parameter lies past a
  pole of the gamma function from its pair, 0.007% off or worse, nor where a, b and c are all tiny
  (#1994, #2020, #2080; found by Neon and Claude).
- `special`'s `hyp1f1` keeps its digits at a negative x and a b next to a negative whole number,
  where it could be 0.6% off, or next to 0 with a whole a, where it could lose all of them, and
  where b − a is next to a negative whole number, as at a b just below 1, where it could be 1%
  off. With b next to 0 and a from 171 on, and at a huge negative x, it gives 0 where the value is
  below every `f64` (#1995, #2010, #2040, #2042, #2090, #2098; found by Neon and Claude).
- `special`'s `hyperu` keeps its digits at a whole a below 0 with b a whole number at most 0, or
  next to one, where it could lose all of them or give ∞ (#1986, #2100; found by Claude).
- `special`'s `yvp`, and `jvp` at a negative order, give ±∞ where the next order overflows, not
  NaN (#1968; found by Claude).
- `special.wofz` gives SciPy's infinities where it overflows below the real axis, from about Im z
  = −26.7, and SciPy's values at infinity, where it gave NaN (#1816; found by Neon).
- Library calls given arguments at the edge of their type hung or crashed on an overflow:
  `Array.round` with huge `decimals`, `zlib` with the smallest `wbits`, `a85encode` with a huge
  `wrapcol`, `perm` past 2^53, `zeta` far below zero, `quad` with an infinite or huge frequency or
  `maxp1`, and spheroidal and complex Bessel functions far out; they answer as NumPy, Python and
  SciPy do, or give NaN (#1293, #1294, #1295, #1296, #1327, #1459, #1460, #1479, #1496; found by
  Neon).
- `os.makedirs` of a path ending in `/.`, `subprocess.run` with a timeout of zero,
  `special.betainc` and `betaincinv` with large parameters, radial Mathieu functions that
  overflow, and a patch `alpha` outside 0 to 1 behave as Python, SciPy and matplotlib do (#1261,
  #1268, #1298, #1303, #1304, #1403; found by Neon).
- A number printed beside a longer one in an array is filled with its exact digits, as in NumPy:
  `Array([5e-324, 1.7976931348623157e308])` prints `[4.94065646e-324 1.79769313e+308]`, not
  `5.00000000e-324`. `f"{1e307:#.0%}"` is `inf%`, not `inf.%`. An empty array whose other axes
  multiply past memory raises `OSError` when read from a FITS, NetCDF or HDF5 file, where copying
  it never ended (#1871, #1872, #1873; found by Neon).
- `minimize` with `method="L-BFGS-B"` goes on from a point where the slope is infinite, such as a
  bound at 0 under a square root, instead of failing (#2019; found by Neon).
- A huge `radius`, `sigma` or `origin` in `ndimage`, and a huge `fwhm` or `sigma_radius` of
  `DAOStarFinder` and `IRAFStarFinder`, raise an error instead of overflowing, and a huge
  `min_separation` keeps the brightest peak (#2022, #2023, #2024, #2025; found by Neon).
- `spherical_yn` of order 0 has its finite value at an x near 6e-309, and `pro_cv` and `obl_cv`
  give 0 at m = n = c = 0, not 2e-300 (#2055, #2064; found by Neon).
- `CubicSpline`, `PchipInterpolator` and `Akima1DInterpolator` panic with SciPy's message where
  finite points have slopes that overflow, instead of giving NaN (#2036; found by Neon).
- A negative `maxfev` of `curve_fit` means the default, as in SciPy (#2037; found by Neon).
- `least_squares` with a Jacobian that is not finite raises SciPy's "array must not contain infs
  or NaNs", and `TRFLSQFitter` AstroPy's `NonFiniteValueError`; both said that the SVD did not
  converge (#2038; found by Neon).
- `solve_ivp` runs toward an infinite time again when a terminal event can stop it, as
  `solve_ivp(fall, (0.0, inf), y0, events=ground, terminal=True)` does in SciPy and did in 0.4.1.
  An infinite end without a terminal event, an infinite start and a NaN time still panic (#2089;
  found by Claude).
- `KDTree.query` raises SciPy's `ValueError` for an empty list `k` instead of panicking (#2072;
  found by Neon).
- `linalg.qr` of a matrix with a column shorter than about 2e-292 (2e-31 in `f32`), and
  `linalg.eigh` of one with entries off the diagonal below about 1e-154, give NumPy's answers;
  they gave infinities, NaN or, for a complex `eigh`, eigenvalues off by 2e-5 (#2056, #2057; found
  by Neon).
- `linalg.eig` gives finite eigenvectors for a matrix whose balancing scales are more than about
  1e154 apart; they were NaN (#2058; found by Neon).
- `linalg.eig` gives finite eigenvectors where entries below the diagonal are subnormal, and
  solves matrices with entries over a range of 1e200 or more, where it raised "Eigenvalues did not
  converge" or gave wrong eigenvalues (#2073, #2074; found by Claude).
- `linalg.eig` keeps the small entries of the eigenvectors where one entry beside the diagonal is
  tiny and the one across it is not, as in `[[2, 1e-30], [1e-3, 1]]`; they came out 0. The last
  digits of other results can change (#2087; found by Claude).
- `polygamma` is 0 near the largest x, not ±∞, and `owens_t` has its value at a huge `a`, not NaN
  (#2059, #2060; found by Neon).
- `jvp`, `yvp`, `ivp` and `kvp` have their values at tiny and subnormal x, not NaN. `jvp` and
  `yvp` of the second derivative and up have their limits below x = 1e-8 (#2061, #2075; found by
  Neon and Claude).
- `hyp1f1` has its value at a large `a` and an x far below 0, as at `hyp1f1(135.0, 137.0,
  -250.0)`, which gave 0 (#2068; found by Neon).
- The derivatives of `spherical_jn` and `spherical_in` are right at a small x, where they were up
  to 2.5 times off, infinite or NaN (#2069; found by Neon).
- `mathieu_a` of order 0 is 0 at a tiny q, not 2e-300, and `mathieu_cem` is 1/√2 there, not 0
  (#2082; found by Claude).
- `linalg.eig` gives the eigenvalues of a matrix with an entry past about 1e162, or 1e25 in `f32`,
  as `[[2, 0], [1e162, 1]]`: 2 came out 1.5, and an eigenvector could be NaN (#2102; found by
  Neon).
- `betainc`, `betaincc` and their inverses have their values where `a + b` is past the largest
  `f64`, not NaN, and the inverses are right at shapes below 3e-6, where a shape near 1e-15 or
  less gave any number from 0 to 1 (#2062, #2063; found by Neon).

#### Files, frames and plots

- A FITS header with a number near the ends of an `int`, in `BITPIX`, `NAXISn`, `PCOUNT`,
  `TFIELDS`, `TFORMn`, `TZEROn` or a compressed tile's descriptor, is refused or read instead of
  overflowing; and `fits.getdata` with `ext=-9223372036854775807` no longer reads the first image
  (#1907, #1908, #1921, #1922, #1923; found by Neon).
- Crafted FITS files raise `OSError` with the kind `INVALID_DATA` where they hung, overflowed,
  asked for terabytes or read garbage: compressed images whose sizes, columns, descriptors,
  settings or tiles do not hang together, `PLIO_1` tiles that start before their first pixel, and
  a `NAXIS` past 999; a header byte past ASCII reads as `?` and a quoted `/` stays in the checksum
  error's HDU name, as AstroPy reads them (#1733, #1734, #1735, #1736, #1737, #1738, #1739, #1740,
  #1741, #1742, #1743, #1744, #1745; found by Neon).
- Compressed FITS images at the edges of the format. Codes no coder writes, a `ZBLANK` of NaN and
  the largest `ZDITHER0` read as AstroPy reads them; a `PLIO_1` tile kept whole can be read; a
  tile that cannot be quantized is kept whole; and a long string after a HIERARCH keyword of 67
  characters or more no longer stops the program (#1790, #1791, #1792, #1793, #1830, #1838, #1839;
  found by Neon).
- `fits.getdata(path)` of a primary image with an axis of length 0 reads that image, as in AstroPy
  and 0.4.1, and no longer looks for one in HDU 1 (#1849; found by Neon).
- A stored 0 in FITS data with a negative scale and no offset reads as -0.0, and appending to a
  `fits.Header` keeps the blank card after its only other card, both as in AstroPy; the NDData
  page names the cards padded unlike AstroPy's (#1902, #1903, #1904; found by Claude).
- A FITS card keeps the whole of a comment too long for it, and writes it once a longer string
  gives it a card of its own (#1801; found by Claude).
- `in`, a new card and `comments` work on a `fits.Header` held in a struct field or a list
  element, as in `ccd.meta["EXPTIME"] = 30.0`, which did not compile (#1935; found by Claude).
- `in`, a new card and a comment work on a `fits.Header` in a dict or a tuple, and `in` on one a
  call returns (#1972; found by Claude).
- `fits.writeto` of a frame with a column name past 68 characters ran until memory ran out or
  wrote a corrupt file, and one with a name that is not ASCII wrote a corrupt file; both raise
  `ValueError` (#1529, #1530; found by Neon).
- An HDF5 file that nests groups more than 512 deep raises `OSError` instead of crashing, and a
  write to a NetCDF file whose variables overlap is refused, one that adds no record included
  (#1909, #1924; found by Neon).
- Compressed and scientific files at the edge of their formats read as Python and their libraries
  read them: `gzip.open` refuses zeros before the first member and reads headers longer than a
  block, gzip and lzma text files refuse reads once closed, Zstandard frames past the format's
  block, window, stream and content-size limits are refused, `zlib.decompress` refuses a negative
  `bufsize`, and HDF5 attribute shapes, wide number fields and shuffle sizes that overflow are
  refused or read as the HDF5 library reads them (#1241, #1243, #1244, #1245, #1259, #1260, #1270,
  #1271, #1283, #1299, #1300, #1301, #1302; found by Neon).
- Damaged or hostile files hung or ended the program instead of raising an error: HDF5 headers and
  B-trees that loop or share nodes, an HDF5 compact dataset shorter than its shape, FITS images
  larger than their file, NetCDF headers and records that claim gigabytes, Parquet footers and
  dictionary pages that cannot be true, Zstandard sequences past their bit stream, and `.npy`
  headers with a shape `NumPy` refuses or a type that starts with a letter of two bytes; each now
  raises `OSError` or `ValueError` (#1236, #1247, #1248, #1249, #1250, #1251, #1264, #1265, #1292,
  #1316, #1321, #1322, #1477, #1478; found by Neon).
- Writing to a NetCDF file whose damaged header places its variables over the header or over each
  other raises `OSError` and leaves the file as it was, where it destroyed the header; a write
  that picks no values costs nothing however long the other dimensions are; and an HDF5 or
  NetCDF-4 file whose groups are linked many times over by hard links opens at once, where it
  hung. A path below a hard link that loops back to a group above it is found, as in h5py (#1767,
  #1768, #1769; found by Neon).
- The least `i64` as the start, stop or step of a NetCDF or HDF5 slice was read as a part left
  out, so a write could replace and add records it did not name, and a very negative stop of a
  NetCDF write is no longer refused (#1966, #1967; found by Neon).
- `DataFrame.read_parquet` asks for memory in proportion to the file, and past that only for pages
  whose bytes hold the values they claim, so a small damaged file raises `ValueError` and no
  longer fills gigabytes; a text longer than its page allows no longer stops the program (#1787,
  #1856; found by Neon and Claude).
- A Zstandard frame cut short no longer asks for the memory its header claims (#1788; found by
  Neon).
- `Array.loadtxt` reads a delimiter of spaces or tabs at the ends of a line as NumPy does and
  raises `ValueError` for a negative `skiprows`; `interpolate.splrep` refuses `task=1` when knots
  are given too (#1894, #1895, #1896; found by Neon).
- `Array.loadtxt`'s error quotes a field that is not a number as NumPy's does, a tab as `\t`
  (#1973; found by Claude).
- Plots, frames, printing and formatting given inputs at the edge finish instead of hanging or
  stopping: an empty array with a long dimension prints `[]`, frame keys at plus or minus 2**62 or
  a tiny float spread sort and group, a hair-thin dashed line, a huge marker and points at 1e20 or
  NaN draw in PNG output, a mathtext-like title that is not a power of ten is drawn as written, a
  format precision past 65535 and a huge zero-padded width are written as Python writes them, and
  Nelder-Mead with an empty `x0` and a `Polygon` without two columns panic with their library's
  message (#1235, #1237, #1246, #1255, #1256, #1257, #1262, #1266, #1267, #1402, #1497; found by
  Neon).
- `Axes.errorbar` draws with its default `fmt=""`, a line through the points, where it always
  stopped the program (#1886; found by Neon).
- A `byplot` axis that reaches 1e308 draws and is labelled, where it stopped the program with "the
  value does not fit in `i64`"; matplotlib fails there too (#1890; found by Neon).
- A `byplot` marker, line, cap or outline whose size is NaN, infinite or negative draws nothing,
  as in matplotlib, where the SVG and PDF files held `inf` or `nan` and the PNG writer stopped the
  program (#1926; found by Claude).
- A `byplot` marker of NaN or infinite size is left out of a PNG, where it stopped the program
  (#1786; found by Neon).
- `Axes.contourf` panics on an `alpha` outside 0 to 1, and `Axes.text` on a NaN or infinite
  `fontsize`, where they stopped inside the PNG writer or wrote `nan` and `inf` into a PDF file; a
  `fontsize` below 1 is drawn at 1, as matplotlib draws it (#1891; found by Neon).
- `Axes.imshow` of an array with no rows or no columns draws no image, as in matplotlib, where it
  wrote an image of size 0 that no viewer can read (#1892; found by Neon).
- A `byplot` bar or text at a NaN or infinite place, or a bar of such a height or width, draws
  nothing; the SVG and PDF files held `nan` and `inf`. A logarithmic axis draws data at the least
  and largest `f64`, and `LogFormatterSciNotation` labels negative ticks and ranges from 0 as
  matplotlib does (#1975, #1976, #1977; found by Neon).
- `fits.getdata` of an unsigned 64-bit image into floats, and of a 32-bit one into `f32`s, gives
  small numbers as they are; 1 and 5 came out as 0. `CCDData.read` too (#2052; found by Claude).
- A float array of an integer FITS image has NaN where the pixel is the header's `BLANK`, as
  AstroPy's has, instead of that number. `CCDData.read` too (#2054; found by Claude).
- `h5by` reads compressed datasets of a file with a user block, as MATLAB 7.3's `.mat` files have,
  instead of raising `OSError` (#2065; found by Claude).
- `Array.load` reads a `.npy` header with spaces before its colons or names in double quotes
  (#2043; found by Neon).
- `h5by` refuses an HDF5 file whose superblock is damaged, that is shorter than its superblock
  says or that is still open for writing, and reads one whose stored base address is wrong, as
  h5py does (#2045; found by Neon).
- `netCDF4` refuses a file with a variable whose second or later dimension is unlimited (#2046;
  found by Neon).
- `read_csv` with `skiprows=` counts a line whose cell holds a quote inside it, such as `24"
  monitor`, as one line, and so does the row in the error for a quote never closed (#2050; found
  by Neon).
- `fits.getdata` refuses an image whose `BSCALE` or `BZERO` is `nan` or `inf`, as AstroPy does
  (#2048; found by Neon).
- `CCDData.write` and `fits.writeto` leave `BLANK` out of an image of floats, where the FITS
  standard forbids it (#2084; found by Neon).
- `h5by` reads files whose addresses and lengths differ in size, and text in files with lengths of
  2 or 4 bytes, as h5py can write (#2067; found by Neon).

#### AstroBaryon and Photutils-Baryon

- Arrays of `SkyCoord` positions carry their time of observation and their observer's place from
  frame to frame as one position does, by AstroPy's steps; they lost them in a chain of transforms
  and came out up to 19 arcseconds off, or stopped the program. An array refuses another frame's
  keywords, a negative distance and an `obstime` of another length, and every frame an equinox
  that is no date (#1806, #1807, #1808, #1809, #1810, #1811, #1812, #1813; found by Neon).
- `Angle` reads text by AstroPy's grammar: `"10_20"` and `"10d20h30s"` are refused with its
  messages, `"5m"` in degrees is 5′, and `"10d5mS"` is negative (#1805; found by Neon).
- A catalog's position in text is read by its marks, as AstroPy's `Angle`: `10d20s` was read as
  `10d20m` and is refused, and `10h20m` in a column of degrees is 155 degrees, where it was 10.33;
  a fixed-width column's `col_ends` may be any size; and `erfa.dtf2d` refuses a NaN second (#1887,
  #1888, #1889; found by Neon).
- A negative `hdu` of a `Catalog` counts from the last HDU, where each stood for no `hdu`, and
  with no `hdu` the first table is read, also after an image extension, as AstroPy's `Table.read`
  does (#1996; found by Neon).
- `Time` raises `ValueError`, as AstroPy does, instead of stopping the program: for text with
  letters past ASCII before its last dot, for a decimal year no date reaches, and from
  `to_scale("ut1", table)` of many times when ERFA refuses one. A scale that is not allowed is no
  longer told that `local` is (#1776, #1777, #1778, #1784; found by Neon).
- `IERS_A.read` keeps a day whose UT1-UTC flag is blank in step with its flag, so `predictive_mjd`
  gives AstroPy's day, and raises `ValueError` for a day or a measurement no table can hold
  (#1780, #1781; found by Neon).
- A unit's text is read by AstroPy's grammar in `NDData`, `CCDData` and `BUNIT`: `.5 m`, `2. m`
  and `(m) (s)` are read; `0 m`, `1e400 m`, `%%`, `(m / s)` and `1/m/s` raise `ValueError`; `%`
  sorts by its name, `d %`; and a power past 2,147,483,647 raises `ValueError` instead of leaving
  a wrong unit (#1779, #1783, #1802; found by Neon and Claude).
- The text of a unit in `NDData` and `CCDData` leaves out a product that is exactly 1, as
  AstroPy's does: `beam.s.Hz` is `beam` (#1971; found by Claude).
- `astrobaryon.wcs` reads older and unusual FITS headers as AstroPy does: `CROTAi` of either axis,
  `PC001001` and `CD001001`, a `CD` matrix without cards for one axis, `RADECSYS`, `LONPOLE` and
  `LATPOLE` in `PVi_3` and `PVi_4`, a `LONPOLE` of 999 or, on the equator, 90, a `LATPOLE` as near
  to both poles, `degrees` in `CUNITi`, solar axes (`HPLN`, `HPLT`), and `GLON` and `GLAT` with no
  projection. What it does not build now raises `ValueError` where it gave a wrong position
  without a word: SCAMP's distortion of a TAN image (`PVi_5` and higher), a projection's moved
  reference point, spectral axes such as `WAVE-LOG`, and misspelled types such as `ra---tan`.
  `to_header` writes no `EQUINOX` for ICRS (#1910, #1911, #1912, #1913, #1914, #1915, #1916,
  #1917, #1918, #1919, #1920, #1927, #1928, #1929, #1930; found by Claude).
- `astrobaryon.wcs` reads a `RADECSYS` after a blank `RADESYS`, refuses a `PVi_m` no projection
  takes (`PV1_40`), holds no `RADESYS` for galactic, solar and linear axes, names `HPLN` and
  `HPLT` helioprojective, and says that `WAVE-GRA` and `WAVE-GRI` are not built yet (#1980, #1981,
  #1982, #1983; found by Neon).
- In `astrobaryon.wcs`, the poles and the antimeridian of the ARC, ZEA, AIT, CAR, CEA and MER maps
  come back from their own pixels, not as NaN; Galactic axes give Galactic positions whatever
  `RADESYS` says; and a matrix without an inverse has a pixel area of 0 (#1831, #1832, #1833;
  found by Neon).
- `astrobaryon.wcs` maps in CAR, CEA, MER or AIT centred next to a celestial pole have the right
  longitudes, which were 180 degrees out within 1e-7 degrees of it, and a NaN pixel of an AIT map
  has a NaN declination (#1949, #1955; found by Claude).
- `astrobaryon.wcs` raises for a reference latitude past 90 or -90 under TAN, SIN, ARC, ZEA and
  STG, as AstroPy; it mapped pixels anyway (#1970; found by Claude).
- `Cutout2D` raises `ValueError` for a size that is NaN, infinite or too large and gives a
  negative side no pixels; an all-sky `WCS` keeps the right ascension of a reference pixel at 0,
  where it gave 360, and a header's huge or infinite `CRVAL` or `LONPOLE` no longer hangs or stops
  the program; `LocalBackground` with a biweight location about its own centre `M` is NaN for a
  ring with no pixels, and `biweight_location` with `M` for data with a NaN, as AstroPy 8.0.3;
  `histogram` raises when a rule's edges fall; and the `inverse` of a `LinearStretch` of slope 0
  stops the program, where it gave NaN (#1857, #1858, #1859, #1861, #1869; found by Claude).
- `CCDData.read` takes a blank `BUNIT` as a plain number and the first of two extensions with one
  name, and the NDData page names the cards that `meta` keeps (#1931, #1932, #1974, #2026, #2031,
  #2049; found by Neon and Claude).
- `CCDData.read` reads a mask stored as any type of number, not bytes alone, and counts a file's
  extensions once (#1835; found by Neon).
- AstroBaryon's fitters raise AstroPy's or SciPy's `ValueError` where they panicked or fitted the
  wrong data: with every parameter fixed, on no data, on weights or grids of the wrong shape, with
  equal or crossed bounds, a `maxiter` of 0 or a start outside the bounds; `LevMarLSQFitter` takes
  MINPACK's default count of evaluations at a `maxiter` of 0 and stops at the start for a negative
  `acc`; a NaN `rcond` keeps every singular value; the singular value decomposition converges on
  columns of extreme scale; `Ring2DKernel` refuses a negative radius or width; and `gammaincinv`
  and `gammainccinv` are NaN at a shape of 0, so a Sersic profile of index 0 is NaN (#1715, #1716,
  #1717, #1718, #1719, #1720, #1721, #1722, #1723, #1724; found by Neon).
- Preview features give the reference library's result: a Poisson mean below zero, `sigma_clip`
  clipping every value, an affine transform at NaN, an ECSV delimiter other than a space or a
  comma, `apply_space_motion` keeping the new motion and taking a distance of zero, and `SkyCoord`
  refusing a negative distance and names its frame does not use (#1358, #1359, #1363, #1364,
  #1405, #1441, #1450, #1541; found by Neon).
- Preview features stop with an error instead of crashing or hanging at the edge of their inputs:
  ERFA dates, intervals and years past an `int`, `Time` scales ERFA refuses, a NaN time in the
  Earth orientation table, Photutils apertures, boxes, datasets and star finders, convolution
  kernels, cosmology `Neff` and `z_at_value` bounds, `ndimage` radii, sizes and empty axes, FITS
  table headers whose sizes overflow, `RectBivariateSpline` degrees, catalog column bounds and
  numeric names, and interpolated frames at a bad resolution or with rows and times of different
  counts (#1382, #1383, #1398, #1399, #1400, #1404, #1439, #1440, #1442, #1447, #1448, #1451,
  #1452, #1453, #1463, #1464, #1465, #1466, #1467, #1470, #1487, #1528, #1538, #1539, #1647; found
  by Neon).
- `aggregate_downsample` sorts times that are out of order before it bins them, as AstroPy does;
  it gave wrong bins, or a `ValueError` about shapes (#1826; found by Claude).
- `aggregate_downsample` raises `ValueError` for a bin size of 0, NaN, infinity or below 0 and for
  more bins than memory can hold, with Python's message where AstroPy fails, where it stopped the
  program (#1750, #1751, #1752; found by Neon).
- `light_curve_times` raises `ValueError` for an infinite `TIME` instead of stopping the program,
  and `aggregate_downsample` for a negative `n_bins`, which it ignored (#1898, #1899; found by
  Neon).
- AstroBaryon's histograms and periodograms raise a catchable `ValueError` with NumPy's or
  AstroPy's message, or give AstroPy's answer, where crafted inputs ended the program: bins that
  overflow or collapse, all-NaN Knuth data, empty edges, negative `nterms`, fast-method `mfft` and
  `oversampling` out of range, NaN or huge times, no bootstraps, no times, and a box search
  folding onto the end of its period or too fine to count (#1746, #1747, #1748, #1749, #1753,
  #1754, #1755, #1756, #1757, #1758, #1759, #1760, #1761, #1762, #1763, #1764; found by Neon).
- Three calls of `astrobaryon` with input out of range raise `ValueError`. `LombScargle`'s
  `"fasper"` method with a huge `oversampling` ran forever, a unit such as `10**400 m` was read as
  `inf m`, and `BoxLeastSquares.power` with a NaN or infinite time stopped the program (#1961,
  #1962, #1963; found by Neon).
- `astrobaryon.stats` on empty, NaN and negative input, as in AstroPy. `vonmisesmle` gives a
  concentration of 0 for no angles or a NaN one, and `kuiper`, `kuiper_two`,
  `kuiper_false_positive_probability`, `bootstrap` and `poisson_conf_interval` raise `ValueError`
  where they stopped the program (#1842, #1843, #1844, #1845, #1846; found by Neon).
- `knuth_bin_width` and `histogram(..., "knuth")` of data with a NaN give NaN, as AstroPy; the NaN
  was left out (#1945; found by Claude).
- `maxiters=-1` of a `SigmaClip` clips along an axis until nothing changes, as in AstroPy, and a
  negative one does in `ApertureStats`, as in Photutils (#2005; found by Neon).
- A convolution kernel sampled at one oversampled point was NaN; it is `[1.]`, as in AstroPy
  (#1536; found by Neon).
- In `astrobaryon.visualization`, a `HistEqStretch` of a constant image gives NaN, and a
  percentile of NaN raises `ValueError`; both stopped the program. The inverse of a `SinhStretch`
  too steep to undo stops the program with AstroPy's message, where it gave NaN for every value
  (#1834, #1836, #1837; found by Neon).
- `photutils.isophote` returns or raises where it hung or stopped the program: an outer isophote
  with too few samples ends the way out, where Photutils fits it again for ever; a `step` that
  does not grow the ellipse, an ellipticity past 1, an empty `IsophoteList`, a centre of NaN and
  harmonic fits of arrays of two lengths raise; a semimajor axis far larger than the image costs
  nothing; and `build_ellipse_model` takes any `sma_interval` above 0 (#1817, #1818, #1819, #1820,
  #1821, #1822, #1823, #1824, #1825; found by Neon).
- `Background2D` with a huge odd `filter_size` gives Photutils' result instead of panicking out of
  memory: the median filter's footprint is cut to the mesh, past whose edges every box is left out
  anyway (#1480; found by Neon).
- `aggregate_downsample` no longer swaps the values of two bins when two rows of one time lie on
  the edge between them (#2008; found by Claude).
- `astrobaryon.wcs` raises `ValueError` for a NaN `CRVAL2` under TAN, SIN, ARC, ZEA and STG, as
  AstroPy does, instead of giving NaN (#2016; found by Neon).
- `FlatLambdaCDM` with `Om0` above 1 and `Tcmb0` 0 gives distances, and ages past the redshift
  where it stops growing, instead of NaN (#2021; found by Neon).
- `CCDData.read` keeps an `MJDREF` card other than 0 in `meta`, and `write` no longer writes an
  `MJDREF` of 0 over it or beside `MJDREFI`, `MJDREFF` or `DATEREF`; an image lost its reference
  time. An `MJDREF` of 0 beside one of those cards stays too (#2030, #2081; found by Claude).
- `SkyCoord(120.0 * u.deg, 10.0 * u.deg, frame="galactic")`, the two angles in order, works in
  every frame again, one position or many, as in 0.4.1 and AstroPy; a method's definition with
  parameters after `*` no longer competes for a call that gives them in order (#2085; found by
  Claude).
- `Longitude("10N", "deg")` and `Latitude("10E", "deg")` raise `ValueError` with AstroPy's
  message, and so does a `SkyCoord` made from such text (#2086; found by Claude).
- An array of `SkyCoord` positions with distances of which the first lacks a proper motion (NaN)
  and a later one has it keeps every place through two transforms, such as Galactic and then
  `GCRS`: the later star came out in another part of the sky (#2111; found by Claude).
- An array of `SkyCoord` positions with a time each, `ITRS(obstime=times)`, keeps every place
  through `CIRS` or `AltAz` at a time only some of them share, and on to a third frame: the others
  came out in another part of the sky (#2112; found by Claude).

### Changed

- `fits.CompImageHDU` quantizes floats with CFITSIO's quantizer, ported, so a quantized float
  image written with `RICE_1`, `PLIO_1` or `NOCOMPRESS` matches AstroPy 8.0.3's file byte for
  byte, where its steps came from Baryon's own noise estimate (the chief designer, card 205;
  [compressed images](docs/reference/fits-compressed.md#compressed-images)).
- `fits.getheader` reads a header with a long string on `CONTINUE` cards, joining the string as
  AstroPy does, where it raised `OSError`; `header[key] = value` writes a long string over
  `CONTINUE` cards and a keyword longer than 8 characters as a HIERARCH card, as AstroPy does,
  where it wrote a card the FITS standard does not allow (roadmap 4.2.5.5).
- `header[key] = value` of a float that is not a number or is infinite, of text or a comment that
  is not printable ASCII, or with a keyword that has `=` in it or is `END` stops the program with
  AstroPy's message, where it wrote a card no FITS reader accepts; `append`, `insert`,
  `add_comment`, `add_history` and `add_blank` do the same, where AstroPy raises `ValueError` (the
  chief designer, card 207; [FITS headers](docs/reference/fits-headers.md#errors)).
- `fits.getdata(path)` with no `ext` reads HDU 1 when the primary HDU holds no data, as AstroPy
  chooses, where it raised `OSError`; a compressed image always sits there. A plain image reads in
  about 60% of the time it took, converted a chunk at a time.
- `Array.loadtxt` refuses a negative `max_rows` and a line break as `delimiter` or `comments`, as
  NumPy does. `max_rows=None`, the new default, reads every row, which `-1` did (#1978, #1979;
  found by Neon).
- `CCDData.read` of an image whose world coordinate system is not built yet, such as a TPV one,
  gives a `wcs` of None and leaves the system's cards in `meta`, where it raised; AstroPy builds
  the system.
- `ext=-1` of `fits.getdata` and `fits.getheader` is the file's last HDU, as in AstroPy. `getdata`
  took any negative `ext` for one left out, and `getheader` refused it (#1771; found by Neon).
- `fits.writeto` stores an `i8 | None`, `u16 | None` or `u32 | None` column in the next wider
  signed type. AstroPy could not read an unsigned column with a missing value (#1829; found by
  Neon).
- `solve_ivp` with an infinite or NaN time, a plot whose data is wider than the largest `f64`, a
  spline of the largest degree and a derivative of the smallest or largest order panic with a
  message, where they hung, crashed or overflowed (#1258, #1263, #1468, #1469; found by Neon).
- `minimize(method="L-BFGS-B")` reports failure, status 3, where the run starts or ends on a NaN
  objective, a line-search step comes out NaN, or a trial point holds a NaN; SciPy may report
  success. The result then holds the last finite point. From any other trial point where the
  objective is NaN it steps back, as SciPy does, and an objective that falls to `-inf` ends as in
  SciPy. `least_squares(method="trf")` stops with status -3 when residuals that are not finite
  shrink its step to nothing, or when a trial point holding a NaN gives finite residuals, where
  SciPy may report success (#1526, #1534, #1937; found by Neon and Claude).
- `least_squares(method="trf")` raises `ValueError` when a robust loss overflows for finite
  residuals, where it returned a status computed from a NaN or infinite cost (#1535; found by
  Neon).
- `minimize(method="L-BFGS-B")` raises `ValueError` for an `eps` that is NaN or infinite; SciPy
  reports a false success at `x0` (#1527; found by Neon).
- `minimize(method="L-BFGS-B")` raises `ValueError` for a lower bound of `inf` or an upper bound
  of `-inf`; before, the finite-difference path moved a fixed coordinate off its bound (#1525;
  found by Neon).
- `Angle("nan", "deg")` and `Angle("inf", "deg")`, a `Time` of a NaN or infinite Julian date, and
  a catalog cell with minutes or seconds outside [0, 60] raise `ValueError`, as AstroPy does; they
  were read as NaN, infinity or carried minutes (#1540, #1542, #1543; found by Neon).
- A convolution kernel of width, standard deviation or radius 0 raises `ValueError` instead of
  giving weights of NaN or 0 (#1537; found by Neon).

### Added, as previews

New since 0.4.1. The AstroBaryon and Photutils-Baryon parts are tested and documented, and may still
change before 0.5.0.

#### Language

- A tuple may hold a module-level function, `args=(scale, tie)`, called directly through an index
  or a spread `fun(x, *args)`, and a function passed as a value may take a `Callable` itself,
  compiled once per function its call passes, so a function one call receives reaches a callback a
  solver calls with extra arguments ([A function in the extra
  arguments](docs/reference/function-types.md#a-function-in-the-extra-arguments), decision 0095,
  roadmap 1.7.39).
- A `Callable` parameter may default to a named module-level function, `func: Centroid = com`; a
  call that leaves the argument out passes that function, called directly (decision 0026 amendment
  of 2026-12-20, roadmap 1.7.36).
- A function whose parameters past a `Callable`'s all have defaults fits that shorter `Callable`,
  as in Python: a call through it passes the defaults it leaves out, called directly (decision
  0026 amendment of 2026-12-20, roadmap 1.7.36).
- The standard library may pass a generic function as a value with its type arguments written,
  `residuals[M]`, where a `Callable` is expected: one instance per set of type arguments, called
  directly, so a model fitter can take a model a program writes. A program's own file gets an
  error for the form ([decision 0092](docs/decisions/0092-generic-functions-as-values.md), roadmap
  1.7.38).
- `@default_types(f64)` on a generic class names the type argument each type parameter takes where
  nothing else says, so a bare `SkyCoord` in an annotation is `SkyCoord[f64]` and
  `SkyCoord.from_name("M31")` needs no type argument, as the chief designer chose (card 182)
  ([Generics](docs/reference/generics.md#default-type-arguments), decision 0091, roadmap 1.7.35).
- A property of an embedded struct is read through the outer struct, `outer.double` for
  `outer.inner.double`, as its fields and methods are (roadmap 1.7.37, card 202).

#### Files and numerics

- `fits.getdata` reads tile-compressed images, the binary tables with `ZIMAGE = T` that AstroPy's
  `CompImageHDU` writes, coded as `RICE_1`, `GZIP_1`, `GZIP_2`, `PLIO_1` or `NOCOMPRESS`, with
  quantized floats dithered or not, `ZBLANK` and `BLANK`, matching AstroPy 8.0.3 to the last bit
  ([compressed images](docs/reference/fits-compressed.md#compressed-images), roadmap 4.2.5.3).
  `HCOMPRESS_1` raises `OSError` for now (roadmap 4.2.5.4).
- `fits.CompImageHDU(data, compression_type, tile_shape, quantize_level, quantize_method,
  dither_seed)` and its `writeto(filename, overwrite)` write an image of one, two or three
  dimensions and any number type tile-compressed, with the same codecs; whole numbers come out
  byte for byte as AstroPy 8.0.3 writes them, and quantized floats read back within half a step
  ([compressed images](docs/reference/fits-compressed.md#compressed-images), roadmap 4.2.5.3).
- The rest of `fits.Header` (roadmap 4.2.5.5): `fits.Header()`, `append`, `insert`, `remove`,
  `rename_keyword`, `count`, `index`, `keys`, `add_comment`, `add_history`, `add_blank`,
  `tostring` and `totextfile`, with long strings over `CONTINUE` cards and HIERARCH keywords,
  every card read, placed, written and fixed as AstroPy 8.0.3 does it, to the character ([FITS
  headers](docs/reference/fits-headers.md)).
- `header[index]` and `header.comments[key]` read and set, by keyword or by index counted from the
  end when negative, `header.cards`, and `fits.Card` made of any card value, appended, inserted
  and read, its `value` typed by the context as `header[key]` is, and its `verify(option)` fixing
  a card or raising `fits.VerifyError` with AstroPy's report (the chief designer, card 206; [FITS
  headers](docs/reference/fits-headers.md#index-access-comments-and-cards)).
- `checksum=True` on `fits.writeto` and `CompImageHDU.writeto` writes AstroPy's `CHECKSUM` and
  `DATASUM` cards, placed as AstroPy places them, and on `fits.getdata` checks every HDU's sums
  first, raising `OSError` with AstroPy's words where AstroPy warns
  ([checksums](docs/reference/fits-compressed.md#checksums), roadmap 4.2.5.5).
- `special.wofz`, the Faddeeva function of a complex argument, within 16 ULP of |w(z)| of mpmath's
  values where SciPy's is within 62 ([Gamma and error
  functions](docs/reference/special-gamma-functions.md), roadmap 4.2.7.3).

#### AstroBaryon

- `SkyCoord`, `Angle`, `Longitude` and `Latitude` hold arrays as well as one value:
  `SkyCoord(ra=ras * u.deg, dec=decs * u.deg)` holds one position per element, transforms into
  every frame one position does, in parallel, and gives each element the bits one position gets;
  AstroPy's messages for out-of-range latitudes and arrays of different lengths ([Many positions
  on the sky](docs/reference/sky-coordinate-arrays.md), roadmap 4.2.16).
- `SkyCoord` has four more of AstroPy's frames: `FK4` and `FK4NoETerms` at a Besselian or Julian
  equinox and a time of observation, `Supergalactic` with `sgl` and `sgb`, and
  `BarycentricTrueEcliptic`, each by class or by name, as a property, and for many positions.
  Every transform takes AstroPy's path and attributes and gives AstroPy 8.0.3's values to the last
  bit ([More sky frames](docs/reference/sky-frames.md), roadmap 4.2.4.9).
- `SkyCoord` has six frames centred on the Sun or the Earth: `HCRS`, `HeliocentricMeanEcliptic`
  and `HeliocentricTrueEcliptic`, `GeocentricMeanEcliptic` and `GeocentricTrueEcliptic`, and
  `PrecessedGeocentric`, each with a time of observation and all but HCRS an equinox, by class or
  by name, as a property, and for many positions, AstroPy 8.0.3's values to the last bit ([More
  sky frames](docs/reference/sky-frames.md#frames-centred-on-the-sun-or-the-earth)).
- `SkyCoord` has AstroPy's `Galactocentric` frame, x, y and z from the centre of the Milky Way
  with AstroPy 8's default centre, distance and height of the Sun or ones given, by class or by
  name, as a property, and for many positions, which also gain `x`, `y` and `z` in ITRS, AstroPy
  8.0.3's values to the last bit ([More sky
  frames](docs/reference/sky-frames.md#the-galactocentric-frame)).
- `GCRS`, `CIRS`, `ITRS` and `AltAz` take a `Time` of many times, one per position of a `SkyCoord`
  array: `stars.transform_to(AltAz(obstime=times, location=site, table=table))` gives each
  position the bits a frame at its own time gives it ([Many positions on the
  sky](docs/reference/sky-coordinate-arrays.md), roadmap 4.2.16).
- A `Time` holds many times, `Time(["2025-01-01 00:00:00", ...])` or `Time(array, format="unix")`,
  in every format one time reads: every format and scale, and `to_scale`, give arrays, each
  element with one time's bits, texts with no format named are guessed over the whole array as
  AstroPy guesses, and `t.at(i)` gives one time
  ([Times](docs/reference/astrobaryon-time.md#many-times-at-once), roadmaps 4.2.2.2 and 4.2.2.3).
- `astrobaryon.time`'s `Time` reads and writes AstroPy's other formats: `unix`, `unix_tai`, `gps`,
  `cxcsec`, `decimalyear`, `jyear`, `byear`, `jyear_str`, `byear_str`, `yday`, `fits` and
  `datetime` as text, as `Time(value, format=...)` and as properties such as `t.unix` and
  `t.yday`, with each format's own default scale. Text with no format named is read by the first
  of ISO, ISOT, day-of-year, FITS and epoch-year text that reads it, as AstroPy guesses. An
  unknown format's error lists the sixteen formats `Time` reads. About 4,400 checks match AstroPy
  8.0.3 to the last bit (roadmap 4.2.2.3).
- `q.to(unit, equivalencies=e)` and `q.to_value(unit, equivalencies=e)` convert between units of
  different kinds through AstroPy's equivalencies, which `astrobaryon.units` names:
  `u.spectral()`, `u.doppler_radio(rest)`, `u.parallax()`, `u.spectral_density(wav)`,
  `u.brightness_temperature(frequency)` and the rest, joined with `+`. Any target unit compiles;
  the first pair that joins the units converts the value with AstroPy's arithmetic, and units no
  pair joins raise `u.UnitConversionError` with AstroPy's message. Single values and arrays match
  AstroPy 8.0.3 to the last bit
  ([Equivalencies](docs/reference/astrobaryon-units.md#equivalencies), decision 0094, roadmap
  4.2.3.4).
- `astrobaryon.wcs`, celestial world coordinate systems: `WCS` from a FITS header's cards or
  filled in by hand, the TAN, SIN, ARC, ZEA, STG, CAR, CEA, MER and AIT projections,
  `pixel_to_world_values` and `world_to_pixel_values` on numbers and arrays, and
  `proj_plane_pixel_scales` and `proj_plane_pixel_area` in `astrobaryon.wcs.utils`, written from
  the FITS WCS papers and within 1e-11 degrees and 1e-9 pixels of AstroPy 8.0.3 ([World coordinate
  systems](docs/reference/astrobaryon-wcs.md), roadmap 3.32.1).
- The SIP distortion in `astrobaryon.wcs`: `WCS(header)` reads the `A`, `B`, `AP` and `BP`
  polynomials into `w.sip`, `pix2foc`, `sip_pix2foc` and `sip_foc2pix` give AstroPy 8.0.3's
  results to the bit, and `all_pix2world` and `all_world2pix` map through the distortion, the
  inverse by AstroPy's iteration, raising `NoConvergence` for the same points
  ([Distortion](docs/reference/astrobaryon-wcs.md#distortion), roadmap 3.32.1).
- `SkyCoord` results in `astrobaryon.wcs`: `w.pixel_to_world` and `w.world_to_pixel` in the frame
  the header names, ICRS, FK5 or Galactic, and `pixel_to_skycoord` and `skycoord_to_pixel` in
  `astrobaryon.wcs.utils`, as AstroPy 8.0.3 gives them ([Positions on the
  sky](docs/reference/astrobaryon-wcs.md#positions-on-the-sky), roadmap 3.32.1).
- `WCS.to_header(relax=False)` writes a system's FITS cards, the ones AstroPy 8.0.3 writes, in its
  order, with values written whole and Baryon's own comments, and the SIP cards with `relax=True`
  (the chief designer, card 203; [writing a
  header](docs/reference/astrobaryon-wcs.md#writing-a-header)).
- `astrobaryon.nddata`'s `NDData` and `CCDData` with `StdDevUncertainty`, `VarianceUncertainty`
  and `InverseVariance` (roadmap 4.2.15.1, card 204): units held as text in AstroPy's spelling and
  kept as AstroPy writes them, every name of its unit registry read, an uncertainty's unit checked
  against the image's, and `CCDData.write` and `CCDData.read` writing AstroPy 8.0.3's files byte
  for byte and reading them as it does.
- `astrobaryon.nddata`'s `Cutout2D`, `extract_array` and `overlap_slices` (roadmap 4.2.15.1):
  cutouts placed by pixel or `SkyCoord` and sized in pixels or angles, in the trim, partial and
  strict modes, with the cut world coordinate system, matching AstroPy 8.0.3 exactly.
- `astrobaryon.modeling.models`, AstroPy's `Gaussian1D`, `Gaussian2D`, `Moffat2D` and `Const2D`
  with named parameters that a fitter can hold `fixed` or keep within bounds, called on a point, a
  line of points or a grid, with `evaluate` and the analytic `fit_deriv`, matching AstroPy 8.0.3
  to the last bit ([Models](docs/reference/astrobaryon-modeling.md), roadmap 4.2.7.1).
- `astrobaryon.modeling.models` holds AstroPy's functional models: `Lorentz1D`, `Moffat1D`,
  `Voigt1D`, `Const1D`, `Linear1D`, `PowerLaw1D`, `BrokenPowerLaw1D`,
  `ExponentialCutoffPowerLaw1D`, `LogParabola1D`, `Box1D`, `Trapezoid1D`, `Box2D`, `Planar2D`,
  `AiryDisk2D`, `Sersic1D`, `Sersic2D`, and `Polynomial1D`, `Chebyshev1D`, `Legendre1D`,
  `Polynomial2D`, `Chebyshev2D` and `Legendre2D`, whose coefficients are a list of parameters.
  Values and derivatives are AstroPy 8.0.3's to the last bit, but for `AiryDisk2D` and the Sersic
  profiles, within 1e-13, and `Voigt1D`, within 1e-12, since their special functions are Baryon's
  own. `astrobaryon.modeling.fitting` gains `LinearLSQFitter`, which solves the polynomials,
  `Const1D`, `Linear1D` and `Planar2D` in one step, within 1e-11 of AstroPy
  ([Models](docs/reference/astrobaryon-modeling.md), roadmap 4.2.7.3; `BlackBody` is roadmap
  4.2.7.4).
- `astrobaryon.modeling.fitting` holds AstroPy's `LevMarLSQFitter` and `TRFLSQFitter`, which fit
  `Gaussian1D`, `Gaussian2D`, `Moffat2D`, `Const2D` or a program's own model, through the new
  traits `Fittable1DModel` and `Fittable2DModel`, to data on lines of points or grids, with
  `fixed` and bounded parameters, weights, `estimate_jacobian` and `filter_non_finite`.
  `LevMarLSQFitter` gives AstroPy 8.0.3's fits to the last bit, `param_cov` included, and
  `TRFLSQFitter` agrees within 1e-12 with the model's derivatives
  ([Fitting](docs/reference/astrobaryon-fitting.md), roadmap 4.2.7.1; `tied` parameters are
  roadmap 4.2.7.2).
- `astrobaryon.convolution` gains AstroPy's `convolve_fft`, with its boundaries, NaN treatment,
  normalization, padding, `crop` and `min_wt`, within about 1e-15 of AstroPy's largest value since
  the transforms are Baryon's own; `interpolate_replace_nans`; the `Ring2DKernel`,
  `Trapezoid1DKernel`, `TrapezoidDisk2DKernel`, `RickerWavelet1DKernel`, `RickerWavelet2DKernel`,
  `AiryDisk2DKernel` and `Moffat2DKernel` kernels, AstroPy's to the last bit but for the Airy
  kernel; `Model1DKernel` and `Model2DKernel`, which sample any fittable model, a program's own
  included; and `+`, `-` and `*` of kernels
  ([Convolution](docs/reference/astrobaryon-convolution.md), roadmap 4.2.9.4).
- `astrobaryon.visualization`, AstroPy's image stretches, intervals and normalizations (roadmap
  4.2.10.1): ten stretches with their inverses, chained by `+`, the min-max, manual, percentile,
  symmetric and zscale intervals, `ImageNormalize`, `simple_norm` and `imshow_norm` drawn with
  `byplot`, with AstroPy 8.0.3's values to the bit on Linux but zscale's limits, within 1e-14.
- `astrobaryon.timeseries`'s `LombScargle` (roadmap 4.2.9.2): the periodogram by all of AstroPy's
  methods, `slow`, `cython`, `scipy`, `chi2`, `fast` and `fastchi2`, with every normalization,
  several harmonics, `autofrequency`, the best-fit model, and the false-alarm probability and
  level by the Baluev, Davies, naive, single and bootstrap methods, matching AstroPy 8.0.3 within
  1e-14 times the fit's condition number.
- `astrobaryon.timeseries`'s `BoxLeastSquares` (roadmap 4.2.9.2): the box least-squares transit
  search by the fast and slow methods and the likelihood and signal-to-noise objectives,
  `autoperiod`, `model`, `transit_mask` and `compute_stats`, matching AstroPy 8.0.3 to the bit.
- `astrobaryon.timeseries`'s `fold`, `aggregate_downsample` and `light_curve_times`, AstroPy's
  time series operations as functions on a `Time` of many times and plain arrays, each value
  AstroPy 8.0.3's to the last bit; the `TimeSeries` container waits for a later choice (card 221)
  ([Time series](docs/reference/astrobaryon-timeseries.md), roadmap 4.2.15.2).
- `astrobaryon.stats`'s `bayesian_blocks` and fitted histograms (roadmap 4.2.9.2): Bayesian blocks
  of events, regular events and point measures, and `histogram` with bins by blocks or Knuth's,
  Scott's or Freedman and Diaconis's rule, matching AstroPy 8.0.3 to the bit.
- The rest of `astropy.stats` in `astrobaryon.stats`: the circular statistics `circmean`,
  `circvar`, `circstd`, `circmoment`, `circcorrcoef`, `rayleightest`, `vtest` and `vonmisesmle`;
  `kuiper`, `kuiper_two` and `kuiper_false_positive_probability`; `bootstrap`,
  `jackknife_resampling` and `jackknife_stats`; and `binom_conf_interval` and
  `poisson_conf_interval` with every interval, AstroPy 8.0.3's results (roadmap 4.2.9.3).

#### Photutils-Baryon

- `photutils.segmentation`, Photutils' `detect_threshold`, `detect_sources`, `deblend_sources`,
  `SourceFinder`, `make_2dgaussian_kernel` and `SegmentationImage`: a detection threshold from the
  sigma-clipped background and noise, every connected group of pixels above it labelled, blended
  sources split by multi-thresholding and a watershed, both in one call, a kernel to smooth with
  first, and the labels measured and edited, matching Photutils 3.1.1 to the last bit ([Photutils'
  segmentation](docs/reference/photutils-segmentation.md), roadmap 4.7.9).
- `SourceCatalog` in `photutils.segmentation`, Photutils' catalog of the sources of a segmentation
  image: centroids, windowed and quadratic centroids, moments, the shape of the light, fluxes and
  their errors, Kron radii and fluxes, the local background, circular photometry, flux radii,
  Photutils' quality flags and `decode_segmentation_flags`, and a table of the default columns,
  matching Photutils 3.1.1 to the last bit ([Photutils' source
  catalog](docs/reference/photutils-catalog.md), roadmap 4.7.10).
- `SourceCatalog`'s `detection_catalog` in `photutils.segmentation`: an image measured at the
  centroids, shapes and Kron apertures of another catalog of the same sources, as Photutils 3.1.1
  does for photometry in one band at another band's sources ([measuring at another catalog's
  sources](docs/reference/photutils-catalog.md#measuring-at-another-catalogs-sources), roadmap
  4.7.18).
- `SourceCatalog`'s cutouts in `photutils.segmentation`: `segment_cutout`, `data_cutout`,
  `conv_data_cutout`, `error_cutout` and `background_cutout`, each source's bounding box of each
  image, `cutout_mask`, the mask of Photutils' masked cutouts, and `make_cutouts`, a `CutoutImage`
  about each centroid, all as Photutils 3.1.1 gives them
  ([cutouts](docs/reference/photutils-catalog.md#cutouts), roadmap 4.7.18).
- `Segment` and outlines in `photutils.segmentation`: `SegmentationImage.segments`, `get_segment`
  and `get_segments` give each label's region with its box, area, cutouts and mask, and
  `polygons`, `get_polygon` and `get_polygons` its outline, the rings Photutils 3.1.1 takes from
  GDAL, vertex for vertex ([segments and
  outlines](docs/reference/photutils-segmentation.md#segments-and-outlines), roadmap 4.7.16).
- Drawing segments in `photutils.segmentation`: `SegmentationImage.to_patches`, `get_patch`,
  `get_patches` and `plot_patches` give each label's outline as a `byplot` patch, vertex for
  vertex as Photutils draws it, and `cmap` and `make_cmap` give a table of random colours with the
  background colour first ([drawing
  segments](docs/reference/photutils-segmentation.md#drawing-segments), roadmap 4.7.16).
- The deblending record of `photutils.segmentation`: the image `deblend_sources` returns now
  carries Photutils' `deblended_labels`, `parent_to_deblended_labels`,
  `deblended_label_to_parent`, `flags` and `info`, kept up to date through later edits, and
  `SourceCatalog` sets the `deblended` and deblending-fallback flags from it, matching Photutils
  3.1.1 exactly ([the deblending
  record](docs/reference/photutils-segmentation.md#the-deblending-record), roadmap 4.7.16).
- `photutils.centroids`, Photutils' `centroid_com`, `centroid_quadratic`, `CentroidQuadratic`,
  `centroid_symmetry` and `centroid_sources`, the centre of a source in an image or of many
  sources at once, with masks, footprints and Photutils' errors; the centres of mass and of
  symmetry match Photutils 3.1.1 to the last bit on Linux and the quadratic centroids to 1e-13
  pixels ([Photutils' centroids](docs/reference/photutils-centroids.md), roadmap 4.7.7).
- `photutils.aperture`'s seven sky apertures from Photutils, `SkyCircularAperture`,
  `SkyCircularAnnulus`, `SkyEllipticalAperture`, `SkyEllipticalAnnulus`, `SkyRectangularAperture`,
  `SkyRectangularAnnulus` and `SkyPolygonAperture`, placed at `SkyCoord` positions and sized in
  angles, with `to_pixel(wcs)`, and `to_sky(wcs)` on the seven pixel shapes, circles and rings
  also `as_ellipse=True`, through an `astrobaryon.wcs.WCS`, within 1e-11 degrees, 1e-8 pixels,
  1e-8 of each size and 1e-6 degrees of each angle of Photutils 3.1.1 (but the meaningless angle
  of a nearly round image). `aperture_photometry`, `AperturePhotometry` and `ApertureStats` take
  them with `wcs=`, and give `sky_center`, `sky_centroid`, `sky_centroid_icrs` and
  `sky_orientation`; `SourceCatalog` takes `wcs=` and gives the sky centroids, their errors, the
  bounding-box corners and the orientation on the sky; and `photutils.utils` gains
  `compute_pixel_areas` and `compute_pixel_area_map`, and `data_properties` takes `wcs=` (roadmap
  4.7.6).
- `AperturePhotometry`'s `segmentation_image=`, `labels=` and `mask_method=`, which keep
  neighbouring sources' light out of an aperture by leaving their pixels out, keeping only the
  source's or the sky's, or reading each from its mirror across the centre, with the
  `neighbor_pixels` and `uncorrected_pixels` flags, matching Photutils 3.1.1 to the last bit
  ([masking neighbouring
  sources](docs/reference/photutils-aperture.md#masking-neighbouring-sources), roadmap 4.7.9).
- `ApertureStats` in `photutils.aperture`, Photutils' statistics of the pixels in each aperture of
  every shape: the sum, its error and area, the minimum, maximum, mean, median, mode, standard
  deviation, `mad_std`, biweight and Gini statistics, the centroid, the image moments, and the
  covariance, axes, orientation and ellipse of the light, with an error image, a mask, sigma
  clipping, `ddof`, a local background and Photutils' quality flags, matching Photutils 3.1.1 to
  the last bit ([Photutils' aperture statistics](docs/reference/photutils-aperture-stats.md),
  roadmap 4.7.5).
- `photutils.isophote`, Photutils' elliptical isophote fitting: `Ellipse.fit_image` and
  `fit_isophote` with `Isophote` and `IsophoteList` and their tables, isophotes fitted outward and
  inward with their intensities, geometry errors, harmonic deviations and fluxes;
  `build_ellipse_model`; `EllipseGeometry.find_center`; and the pieces they are built from,
  `EllipseGeometry`, `EllipseSample` with any of the four integrators, and the harmonic fits with
  `leastsq`'s covariance, all matching Photutils 3.1.1 to the last bit on Linux ([Photutils'
  isophotes](docs/reference/photutils-isophote.md), roadmap 4.7.13).
- `photutils.profiles`, Photutils' `RadialProfile`, `CurveOfGrowth`, `EllipticalCurveOfGrowth` and
  `EnsquaredCurveOfGrowth`: the mean value in annuli about a source and the flux inside circles,
  ellipses and squares of growing size, normalized, read at a size or turned into the size
  enclosing a flux, matching Photutils 3.1.1 to the last bit, the sizes from an enclosed flux to
  1e-12 ([Photutils' radial profiles and curves of growth](docs/reference/photutils-profiles.md),
  roadmap 4.7.14).
- `photutils.psf_matching`, Photutils' `make_kernel`, `make_wiener_kernel`,
  `create_matching_kernel`, `resize_psf` and the split cosine bell, Hann, Tukey, cosine bell and
  top-hat windows: the kernel that gives an image another image's point spread function, tapered
  by a window, and a PSF resampled to another pixel scale, matching Photutils 3.1.1 to the last
  bit, the kernels to about 1e-12 ([Photutils' PSF
  matching](docs/reference/photutils-psf-matching.md), roadmap 4.7.14).
- `photutils.morphology` and `photutils.utils`, Photutils' `gini`, `data_properties`,
  `calc_total_error`, `circular_footprint`, `CutoutImage` and `ShepardIDWInterpolator`: how
  unevenly a source's light is spread, an image measured as one source, each pixel's total error,
  a round footprint, a cutout of an image in any mode, and weighted inverse-distance
  interpolation, matching Photutils 3.1.1 to the last bit ([Photutils' morphology and
  utilities](docs/reference/photutils-utils.md), roadmap 4.7.14).
- Photutils' `ImageDepth` and `make_random_cmap` in `photutils.utils`: an image's limiting flux
  and magnitude from random apertures on its blank sky, and a table of random colours for labels,
  matching Photutils 3.1.1 to the last bit from the same random draws, which come from Baryon's
  `Philox` generator rather than NumPy's PCG64 ([Photutils' morphology and
  utilities](docs/reference/photutils-utils.md), roadmap 4.7.14).
- `photutils.datasets.make_wcs`, Photutils' simple celestial world coordinate system for its
  examples (roadmap 4.7.2).

#### Guides

- A guide page, [Measuring with AstroBaryon](docs/guide/astronomy-measurements.md), finds, centres
  and measures the stars in an image with Photutils-Baryon and fits one with `LevMarLSQFitter`,
  then writes many times in the new formats and a spectral line through unit equivalencies; every
  program runs in CI and prints what AstroPy 8.0.3 and Photutils 3.1.1 do (roadmap 4.2.12.2).
- [Measuring with AstroBaryon](docs/guide/astronomy-measurements.md) sees a star from the Sun, the
  Earth and the centre of the Galaxy, in HCRS, the true ecliptic of date, FK4, supergalactic
  coordinates and Galactocentric x, y and z (roadmap 4.2.12.2).
- The transition guide from AstroPy, [Moving from AstroPy](docs/reference/astropy-transition.md),
  with the ten changes every AstroPy user meets and a coverage list of AstroPy 8.0.3's 738 public
  names in the subpackages AstroBaryon has started, checked by a test (roadmap 4.2.11).

### Tests and tools

- Release notes name each fix once, from 0.4.2 on: an entry under Fixed ends with the bug issues
  it closes and who found them, and `cargo xtask bug-notes` prints "Bugs fixed" as counts by kind
  and by finder; `--list` prints the full list by kind with labels, the form up to 0.4.1 (roadmap
  0.11.8).
- The nightly race check no longer reports a thread cut off inside a file's write when another
  thread ends the program with `sys.exit` (#1651; found by Claude).
- The nightly race check no longer reports glibc passing a wake-up on from inside
  `pthread_cond_wait` without the lock, which its suppression meant to hide but named under the
  wrong kind (#1709; found by Claude).

### Bugs fixed

This release fixes 480 bugs, each named with who found it at the end of its entry under Fixed:
memory safety 1; wrong results 274; crashes, hangs and leaks 162; compile errors and messages 31;
documentation 9; tests and tools 3. Found by Claude 122, Neon 358.

### Known issues

Found after the fixes for this release closed on 2026-12-22 at 02:00 UTC, in code new since 0.4.1.
Each needs input that is absurd or crafted, none is a memory-safety bug, and each is labelled
`release: after-tag` for the next release. #2105 gives a wrong value; the others stop the program,
hang or take long.

- [#1960](https://github.com/Baryon-Lang/Baryon/issues/1960) Calls nested many levels deep in an
  argument beside an empty list make `baryon check` take twice as long for each level.
- [#1964](https://github.com/Baryon-Lang/Baryon/issues/1964) `photutils.isophote` hangs for a
  negative `sma` with a negative `step`, or for an ellipticity such as -1e100.
- [#1965](https://github.com/Baryon-Lang/Baryon/issues/1965) `LombScargle` stops the program for
  times near 1e308 with the fast methods.
- [#1985](https://github.com/Baryon-Lang/Baryon/issues/1985) `aggregate_downsample` stops the
  program for a `time_bin_size` below zero and next to it, such as -1e-20 seconds.
- [#2027](https://github.com/Baryon-Lang/Baryon/issues/2027) `BoxLeastSquares.compute_stats` stops
  the program for times that lie more than 9e18 periods apart.
- [#2028](https://github.com/Baryon-Lang/Baryon/issues/2028) `BoxLeastSquares.power` stops the
  program for an infinite period.
- [#2039](https://github.com/Baryon-Lang/Baryon/issues/2039) `astrobaryon.stats.histogram` stops
  the program when asked for the largest `i64` as its number of bins.
- [#2105](https://github.com/Baryon-Lang/Baryon/issues/2105) `special.hyp2f1` is up to 1% off
  for a b within 1e-12 of a negative whole number together with a c of 1e-10 or smaller. It can also
  be 0 or 0.1% off, with no error, for a c within 1e-7 of a negative whole number, such as
  -172.00000005, together with an a or b of 1e-18 or smaller. 0.4.1 is right for both.

These are in 0.4.1 too, and wait for the next release. A first fix of #2096 was not safe:

- [#2096](https://github.com/Baryon-Lang/Baryon/issues/2096) In `xs[a.index] = b.value`, a property
  in the target runs before the value, where Python runs the value first. It shows only when both
  print or panic; what is stored is right.
- [#2104](https://github.com/Baryon-Lang/Baryon/issues/2104) `special.ivp` and `special.jvp` with
  `n` of 2 or more are infinite or drop a term for an order such as 1e-10 that is not 0 and a small
  `x`. SciPy's are often infinite there too.
- [#2107](https://github.com/Baryon-Lang/Baryon/issues/2107) `linalg.eig` takes an entry near
  1e-298 for 0 beside one near 1e298, as NumPy does.
- [#2109](https://github.com/Baryon-Lang/Baryon/issues/2109) `S(x.a[p], x.b[p])`, with `x` checked
  for `None` and `p` an array, is refused as if `x` were moved. Write `x.a[p].copy()`.
- [#2110](https://github.com/Baryon-Lang/Baryon/issues/2110) A `SkyCoord` with a radial velocity can
  differ from AstroPy in the last digit after `.galactic`.
- [#2113](https://github.com/Baryon-Lang/Baryon/issues/2113) `baryon check` takes long for a `match`
  on a union of several structs with many optional fields: 24 seconds for four structs of eight.
- [#2114](https://github.com/Baryon-Lang/Baryon/issues/2114) A `SkyCoord` whose `pm_ra_cosdec` is
  NaN and whose `pm_dec` is a number keeps `pm_dec` as it was after a change of frame, where AstroPy
  gives NaN. Leave both out, or give both.

0.4.1's own list of known issues named seven that 0.4.1 had fixed already:
[#1357](https://github.com/Baryon-Lang/Baryon/issues/1357),
[#1408](https://github.com/Baryon-Lang/Baryon/issues/1408),
[#1409](https://github.com/Baryon-Lang/Baryon/issues/1409),
[#1410](https://github.com/Baryon-Lang/Baryon/issues/1410),
[#1411](https://github.com/Baryon-Lang/Baryon/issues/1411),
[#1412](https://github.com/Baryon-Lang/Baryon/issues/1412) and
[#1458](https://github.com/Baryon-Lang/Baryon/issues/1458).
Six more turned out to match SciPy and Photutils, as their issues show:
[#1297](https://github.com/Baryon-Lang/Baryon/issues/1297),
[#1401](https://github.com/Baryon-Lang/Baryon/issues/1401),
[#1445](https://github.com/Baryon-Lang/Baryon/issues/1445),
[#1446](https://github.com/Baryon-Lang/Baryon/issues/1446),
[#1449](https://github.com/Baryon-Lang/Baryon/issues/1449) and
[#1481](https://github.com/Baryon-Lang/Baryon/issues/1481).

### Known limits

- [What builds today](docs/reference/status.md) lists what is not built yet.

## 0.4.1: memory safety, and AstroBaryon and Photutils-Baryon as previews

Everything merged since 0.4.0. Most of it is fixes: the bug hunts by Claude threads and by Neon, a
Gemini agent working beside them, kept going after 0.4.0. Every memory-safety bug found is fixed
here, and so is every other bug in code that 0.4.0 shipped that was reported from 2026-12-15 on; the
release waited for a clean pass of every hunt (the chief designer, 2026-12-14 to 2026-12-17). The
other known bugs, none of them a memory-safety bug, are listed under Known issues and are the main
work of the next patch release (the chief designer, 2026-12-17). Many of the fixes turn a program
that built and then went wrong into a compile error that names the problem. Beside the fixes, 0.4.1
carries the work toward 0.5.0 as it stands on `main`: AstroBaryon (units, Time, coordinates, FITS,
cosmology), Photutils-Baryon, `ndimage` and `spatial`. Those are previews: they work and are tested,
but they may change before 0.5.0, and their open bugs are listed under Known issues below. Please
[open an issue](https://github.com/Baryon-Lang/Baryon/issues) for anything wrong, unclear or
missing, with what `baryon --version` prints.

### Platforms and install

As in 0.4.0: Linux on x86_64 with glibc 2.35 or newer and `clang` 15 or newer, and macOS 13.5 or
newer on Apple silicon. Download `baryon-0.4.1-x86_64-unknown-linux-gnu.tar.gz` or
`baryon-0.4.1-aarch64-apple-darwin.tar.gz` as [Install Baryon](docs/guide/install.md) shows, or
build from source with `cargo`. The VS Code extension, `baryon-0.4.1.vsix`, is attached to the
release beside them. The Earth orientation table the release carries is refreshed from the IERS data
of 2026-12-14 ([Earth orientation data](docs/reference/earth-orientation.md)).

### Fixed

Each fix, as merged. The list of bug issues closed comes after it.

- Fixed: the release's clean-machine test gives the `observing_list` example the FITS table and
  the OpenNGC extract it reads, and runs each example from its own directory; the 0.4.1 dry run
  failed without them (roadmap 1.9.482).
- Fixed: a value moved in a statement while a display made from it is held, as in
  `eat(xs, look([xs]))` or `df.assign(a=arr, b=f([arr]))`, is a compile error; both owned the
  same value and freed it twice (roadmap 1.9.1195).
- Fixed: a variable checked for `None` can be bound to its own field again, `cur = cur.next`,
  so walking a linked list with `while cur is not None:` builds; it was refused as a use of
  `cur` after the move of `cur.next` took all of it (roadmap 1.9.481).
- Fixed: `d.setdefault`, `os.getenv`, `os.environ.get` and `df.assign` check their arguments as
  one call's, so a default or a column value that moves a field of a narrowed `n` beside
  another argument reading `n`, `d.setdefault(n.tag, n.name if flag() else "x")`, is a compile
  error; the default freed `n` before the key was read (roadmap 1.9.1191).
- Fixed: a comprehension among a built-in's arguments before a later call runs its loop,
  `print([7 // x for x in xs], save(1))`; its element was computed once, before the loop, giving
  `[0, 0, 0]` in a debug build and stopping a release build (roadmap 1.9.480).
- Fixed: every operation and comparison among a built-in's arguments panics before a call
  written after it runs, as in Python and in 0.4.0: whole-array `//` and `%` by zero, arrays of
  different lengths, a negative integer exponent, and overflow in a debug build;
  `print(ia // iz, save(1))` ran `save` first. A conditional, `and`, `or` or comprehension
  there keeps its guard: `print(7 // zero if zero != 0 else 0, save(1))` panicked (roadmap
  1.9.479).
- Fixed: `-MIN` of a `Final` holding `i64`'s smallest value is computed where it stands, so a
  debug build panics with ``integer overflow in `-` ``; it was folded to `2**63` and built as
  `MIN`, so `xs[::(-MIN)]` read past an empty list, `a[2:2:(-MIN)] = 1.0` wrote past an array
  and `range(0, 10, -MIN)` never ended. A constant `MIN % -1` is `0`, as in Python, so an
  `unchecked` index written with it is checked like any other (roadmap 1.9.1189).
- Fixed: a `prange` or `simd` loop that wrote one FITS header, `hdr[f"K{i}"] = v`, or one
  HDF5 file, `hf.attrs[k] = v` or `hf["g"].create_dataset(...)`, from every iteration built,
  and the iterations corrupted it at once; it is now a compile error, as for any shared write
  (roadmap 1.9.1190).
- Fixed: a loop in a `prange` body over an element of a shared array of the program's own
  iterators, `for x in iters[i]:`, lost every change the iterators made to themselves, or made
  them through a read-only pointer; the changes are now kept (roadmap 1.9.1192).
- Fixed: a view of a shared array written whole in a `prange` or `simd` loop,
  `change(a.reshape(m, k))` or `a.reshape(m, k).fill(x)`, built, and the iterations raced or
  lost their writes; it is now a compile error, as `change(a.T)` is (roadmap 1.9.1193).
- Fixed: a field moved out of an optional narrowed inside one expression, `Pair(m.a if m is not
  None else "x", m.b if m is not None else "y")`, `take_two(...)` the same way, or a store or
  display that moves `m.a if ...` beside another read of `m`, is a compile error, as it is
  after `if m is not None:`; the move took the whole value, which the program then freed twice
  or read after freeing (roadmap 1.9.1188).
- Fixed: `d.get(key, default)` and `d.pop(key, default)` also check the dict itself beside the
  default, so `n.d.get("k", n.name)` on a narrowed `n` is a compile error; the default freed `n`
  before the lookup read `n.d` (roadmap 1.9.1187).
- Fixed: an index, a key or an integer division among a built-in's arguments panics before a
  call written after it runs, as in Python and in 0.4.0; `print(prices["b"], save(1))` ran
  `save` first (roadmap 1.9.478).
- Fixed: a negative constant index written with `//`, `%` or `**`, `a[-7 // 2]`, or a `Final`
  named through its module, `a[consts.NEG]`, counts from the end as the checker counts it; an
  unchecked one read and wrote before the array, a checked one panicked (roadmap 1.9.473).
- Fixed: `append` on an element or a dict entry finds its list before it moves the value, as
  Python computes the receiver first; `xs[n.idx].append(n.name)` on a narrowed `n` read `n.idx`
  after the move had freed `n` (roadmap 1.9.1184).
- Fixed: `d.get(key, default)` and `d.pop(key, default)` check the key and the default as one
  call's arguments, so a default that moves a field of a narrowed variable the key reads,
  `d.get(n.tag, n.name)`, is a compile error; it freed the value before the lookup read the key
  (roadmap 1.9.1181).
- Fixed: an HDF5 file whose version 2 object header gives a size near the largest address
  stopped the program with SIGABRT, even inside `try ... except OSError`; it now raises
  `OSError`, as other damaged files do (roadmap 1.9.1186).
- Fixed: an `f32` in an f-string with no presentation letter, `f"{x}"` or `f"{x:>14}"`, and
  each part of a `complex64` in `print` or an f-string, were placed by the `f64` rule, so
  `f32(2147483648.0)` wrote `2147483600.0`, with digits the value does not hold; they are now
  placed as `print` places an `f32`, `2.1474836e+09` (roadmap 1.9.477).
- Fixed: a store into an array slice or row, `a[start():stop()] = value()`, computed its bounds
  before its value; the value now comes first, as Python computes it (roadmap 1.9.468).
- Fixed: a `for` target in a `prange` body that writes an element of a shared array, `for
  f[i] in values:`, lost every write (roadmap 1.9.469).
- Fixed: an integer literal in a generic function, `value + 300` or a default `k: T = 300`,
  kept only its low bits at a narrow instance, so `value + 300` at `u8` gave `45`; it now
  converts as `T(300)` does and panics, "the value does not fit in `u8`" (roadmap 1.9.475).
- Fixed: `//=` and `%=` on a type parameter divided without the divisor check, so a zero
  divisor killed the program with SIGFPE; they are now refused, as `//` and `%` are, and so is
  `/=` under `Number` (roadmap 1.9.476).
- Fixed: a hexadecimal, octal or binary literal used as a complex number, `z + 0x10`, was `0`
  (roadmap 1.9.474).
- Fixed: the integer part of a float array expression was computed in floats, so `half + (big
  - k)` lost bits, `half + c % 2` took a float remainder and `half + 5 // zero` gave `inf`
  instead of panicking, in arrays, views, `Fixed` matrices, frame columns, in-place operators
  and arrays with missing values alike; and `math.sqrt(math.floor(values))` lost the panic on
  NaN when its reader had no elements (roadmap 1.9.471, 1.9.472).
- Fixed: a `prange` body that changed a shared value with a built-in method, `xss[i].pop()`,
  `ds[i].clear()` or `ds[i].setdefault(k, v)`, received it read-only and wrote through it,
  which optimisation may miscompile; it now receives it to change (roadmap 1.9.470).
- Fixed: a function that changes a `Copy` parameter it borrows, beside enough checks, or a
  `prange` body that changes a shared value, could stop the build with clang's "'%c1' is not a
  basic block": the parameter's copy and a block shared a name (roadmap 1.9.860, 1.9.1033).
- Fixed: after an `Owned` argument moved a field of a narrowed optional, `foo(n.name, ...)`, a
  later argument that read the variable in a key, index, slice or view argument, `d[n.name]`,
  read freed memory; and a field moved into a display, `[n.name, "x"][1]`, beside another use
  of the variable in the statement, `foo(n.tag, ...)` or `df.fillna({"b": n.tag, "a": ...})`,
  freed it before that use, also when a conditional picks the field, `xs[n.i:n.j] = [n.name if
  flag else "x"]`. Both are now compile errors (roadmap 1.9.1180, 1.9.1182, 1.9.1183, 1.9.1185).
- Fixed: `header[take(s)] = value()` on a FITS header and `f.attrs[take(s)] = value()` on an
  HDF5 file computed the key before the value, so when the value raised, the handler freed
  `s` a second time. The value is now computed first, as Python does (roadmap 1.9.1179).
- Fixed: a library's subscript that raises, such as `f["missing"]` on an HDF5 file or
  `hdr["KEY"]` on a FITS header, runs in its place among a built-in's arguments, before a
  later argument that moves a value, so the handler no longer frees that value twice (roadmap
  1.9.1178).
- Fixed: a struct's operator that raises, such as `r1 + r2` calling `__add__`, runs in its
  place among a built-in's arguments, before a later argument that moves a value, so the
  handler no longer frees that value twice (roadmap 1.9.1177).
- Fixed: arguments given by keyword to `DataFrame.read_csv` (`na_values`, `skiprows`, `nrows`)
  are computed in the order they are written, so a handler of one's error no longer frees a
  value that a later one moved (roadmap 1.9.1175).
- Fixed: arguments given by keyword to `complex`, `round`, `Array.clip`, `create_dataset`,
  `Array.savetxt`, `Array.save`, `Array.fromfile` and `Array.frombuffer` are checked in the
  order they are written, the order the call computes them, so a variable moved by one is moved
  for a handler of a later one's error (roadmap 1.9.1172, 1.9.1173).
- Fixed: moving another field of a variable narrowed from `None` inside a loop over one of its
  fields, `z = ob.ys` in `for v in ob.xs:`, is a compile error; it freed the list the loop
  walked. A move in a `while` condition now counts after the loop even when the body always
  returns (roadmap 1.9.1167, 1.9.1168).
- Fixed: a `with` block binding its value to an `InOut` parameter, `with open(path) as f:` in a
  function taking `f: InOut[File]`, freed the caller's value at the block's end when the end
  consumes it, and the caller freed it again. It is now a compile error; a manager whose
  `__exit__` leaves the value is still allowed (roadmap 1.9.1170).
- Fixed: an `InOut` parameter as the target of a loop over computed text, `for c in "a" + s:`,
  kept a character pointing into text the loop freed; it now gets a copy (roadmap 1.9.1171).
- Fixed: `var[:] = values` on a NetCDF variable passed the checks every other store gets: it
  wrote through a read-only `Variable` or `Dataset` parameter, and every iteration of a
  `prange` loop could write the same file. Both are now compile errors (roadmap 1.9.1165).
- Fixed: `f.attrs[name] = take(s)` and a FITS `header[key] = take(s)` checked the value twice
  and reported `s` as read after its own move; the value is checked once (roadmap 1.9.1166).
  So are the arguments of `header.get(key, take(s))` and `setncattr(name, take(s))`, in the
  order the call computes them (roadmap 1.9.1169).
- Fixed: an argument computed from a narrowed optional, `ob.b + "x"`, after an earlier `Owned`
  argument moved a field of it, `foo(ob.a, ob.b + "x")`, read the value the move freed. It is
  now a compile error; compute the value before the call (roadmap 1.9.1176).
- Fixed: a `case` guard may not move the `match` subject into a tuple it only indexes,
  `case 1 if (n, 1)[1] == 0:`, nor move another field of a narrowed variable the subject is
  in; both freed the subject before the later cases read it (roadmap 1.9.1163, 1.9.1164).
- Fixed: setting a field of `self` again inside `__init__` while a loop goes over it,
  `for ch in self.text: self.text = "z"`, is a compile error, as on any variable; it freed what
  the loop was reading (roadmap 1.9.1161).
- Fixed: a bare `raise` inside a loop, re-raising the error of an `except` around the loop
  that a `try` inside the loop caught, raised the freed error again on the next pass. It is now
  a compile error (roadmap 1.9.1174).
- Fixed: a tab in an HDF5 or NetCDF name or text, as `f.attrs["k\tstr\tx"] = 42`, split it
  into extra fields between the module and the runtime: the file stored the wrong attribute, a
  dataset of the wrong type, or failed to write, and a file holding such a name read wrongly.
  Every name and text now stays whole, commas and `%` included (roadmap 1.9.1162).
- Fixed: a property read, `b.key`, counts as a use of all of `b`, as a method call does, so a
  statement or a `prange` body that also moves, changes or writes a field of `b` is an error,
  and a conditional argument with a property branch is built where it stands. Before, the
  getter could read memory a move had freed, or race with the loop (roadmap 1.9.1099, 1.9.1101,
  1.9.1102).
- Fixed: an element or a field as the target of a loop over computed text, `for xs[0] in
  a + b:`, kept a character pointing into text the loop freed; it now gets a copy (roadmap
  1.9.1103).
- Fixed: built-in calls, methods, slices, comparisons and keyword arguments compute their
  arguments left to right, as written and as Python does; an assignment computes its value
  before its target. Before, lowering and the checker each kept their own order in places, so
  a value moved by a later argument could be read or freed again after an earlier one raised.
  A Valgrind sweep runs every such form (roadmap 1.9.1135 to 1.9.1143, 1.9.1145).
- Fixed: `createVariable` given `datatype=` before `varname=` swapped the two (roadmap
  1.9.1145).
- Fixed: a union met a trait bound whose required trait has a method taking or returning
  `Self`, and the program read one member as another; it is now an error (roadmap 1.9.1147).
- Fixed: `h5by.File(path, "w")` computed its path twice (roadmap 1.9.867).
- Fixed: `fillna` with a text read from a field of a narrowed optional struct freed the text
  twice (roadmap 1.9.1149).
- Fixed: `str.replace` given `new=` before `old=` computed `old` first; a value it moved was
  freed again when `new` raised (roadmap 1.9.1154).
- Fixed: `d[n.name] = n` after `if n is not None:` read the key from freed memory. A
  statement with no call reads the key first; with a call, a key or index that reads the moved
  narrowed variable is now an error (roadmap 1.9.1152).
- Fixed: a `case` guard that moved the `match` subject into a list a read-only call takes,
  `if len([u]) == 0:`, freed it before the later cases read it; it is now an error (roadmap
  1.9.1158).
- Fixed: `complex(imag=2.0, real=1.0)` built `2+1j`: the keywords of `complex(...)` and
  `round(...)` now take their parameters' places, computed in the order written, and a keyword
  a built-in has no parameter for, such as `float(x=1.0)`, is an error (roadmap 1.9.1156).
- Fixed: a damaged Parquet file whose metadata gives a length near the largest integer
  overflowed the reader's cursor, panicking in a debug build and read as a frame in a release
  build; it now raises `ValueError` (roadmap 1.9.1155). A map of `bool` keys and values in the
  metadata no longer makes the reader loop without reading (roadmap 1.9.1157).
- Fixed: `with ... as self:` inside `__del__` compiled and recursed until the stack
  overflowed; it is now the same compile error as assigning `self` there (roadmap 1.9.1056).
  A `__del__` whose parameter has another name, `def __del__(me: InOut[Self])`, is now an
  error too, so `me = ...` cannot slip past that check (roadmap 1.9.1159).
- Fixed: an HDF5 attribute too large for its object header, such as `f.attrs["big"] =
  Array.zeros(8192)`, was written with its size cut short, and the file no longer read; it now
  raises `ValueError` with h5py's message and leaves the file as it was (roadmap 1.9.1160).
- Fixed: a `for` loop over a class's iterator leaked the value `__next__` gave, or the parts of
  it not yet assigned, when its target raised, as `for xs[index()] in it:` (roadmap 1.9.855).
- Fixed: a `match` capture of a variable a `prange` body shares passed the check and stopped
  the build with a compiler bug; the capture now borrows the variable, so it cannot be moved
  (roadmap 1.9.1153).
- Fixed: a function generic in `S: VectorSpace` that indexed a state held in a `T | None`, a
  struct's field or a `dict` entry, `opt[0]` after `if opt is not None:`, stopped the build
  in clang at a `Fixed` state. Such a state is now read at its instance's type (roadmap
  1.9.1034).
- Fixed: a second bare `raise` on one path in an `except` that names no variable, after a
  `try` inside the block caught the first, raised the freed error again. It is now a compile
  error, as it is with a named error (roadmap 1.9.1129).
- Fixed: `q.unchecked[0]` or `q.value[0]` on a quantity array passed `InOut` beside `q` to one
  call gave it two `noalias` pointers to one element, which release builds miscompiled. Each
  is now the element `q[0]` to the exclusivity check (roadmap 1.9.1106).
- Fixed: a trait method or a `copy` whose first parameter was another type than its class,
  `def deref(this: list[i64])`, was called through a trait bound or as `x.copy()` on a type
  parameter and read the struct as that type. Such a method no longer implements the trait or
  serves a copy through a type parameter, and each use is a compile error (roadmap 1.9.1104 and
  1.9.1105).
- Fixed: a statement that moved a field out of a narrowed `T | None`, which takes the whole
  value, could still change or use another field of it, as in `x.xs.append(x.a)`,
  `push(x.xs, x.a)`, `take_two(x.a, take(x.b))` and `x.b = look([x.a])`, and freed a value
  twice. Each is now a compile error that suggests moving a copy (roadmap 1.9.1095 to 1.9.1098
  and 1.9.1100).
- Fixed: `ob.f.close()` on a field of a narrowed `T | None` leaked its other fields;
  `df_call().columns` skipped the call and its errors; and an in-place operator on a column
  of a frame found by a call, `dfs[take(s)].col += 2.0`, ran the call twice and freed its moved
  argument twice. Each now runs once and frees what it holds (roadmap 1.9.1151, 1.9.1146 and
  1.9.1127).
- Fixed: `gzip.open(path, "x")` on a file that exists raised `FileExistsError` but then wrote
  an empty gzip member over the file. The file now writes only once it is open (roadmap
  1.9.1150).
- Fixed: a generic function called with both `A | B | None` and a `T | None` whose `T` is
  `A | B` built two functions of one name, and clang stopped the build. Each now has its own
  name (roadmap 1.9.1148).
- Fixed: assigning to a `Callable` parameter, `f = g`, compiled, but the call `f(x)` still
  called the function passed for `f`. It is now a compile error (roadmap 1.9.1134).
- Fixed: a float array expression holding integer arithmetic, `t = math.sin(a // b)`, read by
  an expression with no elements, `t + Array.zeros(0)`, skipped the division by zero's panic.
  Such an expression is no longer fused into its reader (roadmap 1.9.1133).
- Fixed: a counted loop indexing a dimension near `i64::MAX` of an empty array could drop a
  debug build's overflow panic in the index's steps. Those checks now stay unless the
  dimension is below 2^62 (roadmap 1.9.1132).
- Fixed: padding bytes could still be uninitialized, and show in `a.tobytes()` and
  `a.tofile(path)`, after a generic `x.copy()` of an array, `pop`, a removed `dict` value, a
  list display or `append`, a parameter's own copy, a boxed `T | None` or a union member, and
  inside a tuple or `T | None` holding padded values. Every whole-value store now sets its
  padding to zero (roadmap 1.9.1126, 1.9.1128, 1.9.1130 and 1.9.1131).
- Fixed: a frame passed as an `InOut` argument of an optional frame, `InOut[DataFrame[Row] |
  None]`, or of a struct holding one compiled, and storing `None` freed the caller's frame. It
  is now the compile error any other such argument gets (roadmap 1.9.1093).
- Fixed: in `cb([xs], *(fail(),))`, a handler of `fail`'s error could move `xs` again after
  `[xs]` had freed it (roadmap 1.9.1085).
- Fixed: an element of an array of text or with missing values, or a complex number's part,
  passed to a generic `InOut[T]` parameter is the compile error it is for any other `InOut`
  parameter (roadmap 1.9.1092).
- Fixed: a tuple target in a `prange` body, `a[i], b[i] = ...`, lost every write
  (roadmap 1.9.1038).
- Fixed: `factorial`, `comb` and `perm` with `exact=True` panicked or gave negative counts past
  the range of `int`; they now form the count exactly and round it once (roadmap 1.9.1057).
- Fixed: a Parquet file whose row-group counts overflow when added is reported as damaged
  instead of panicking or being read as whole (roadmap 1.9.1061).
- Fixed: `df.tail(n)` at the smallest `int` panicked or gave every row; it gives none
  (roadmap 1.9.1071).
- Fixed: the variable of a loop over `df.itertuples()` could be moved and assigned, but a move
  freed the row's text twice and a read after an assignment saw the old row. The variable now
  owns each row (roadmap 1.9.1072).
- Fixed: the variable of a loop over a string literal, `for c in "ab":`, could be changed,
  moved and assigned, but reads after an assignment saw the old character, moving it twice
  freed it twice, and a changed value leaked. The variable now owns each character
  (roadmap 1.9.1062).
- Fixed: a `prange` body that read a `for` loop variable or `case` capture borrowing its value,
  such as `for a in xs: for i in prange(n): out[i] = a[i]`, read the variable's own local
  instead, which could hold an array freed before the loop or nothing at all. It now reads the
  element the name borrows (roadmap 1.9.1055).
- Fixed: `reshape` of a `case` capture of a parameter, `match a: case x: x.reshape(4)`, compiled
  and, for a reversed view, read past the array's memory. It is now the "not built yet" error a
  reshape of the parameter gets, which says to copy first (roadmap 1.9.1045).
- Fixed: a `prange` or `simd` loop that called through an element, `fns[1](i)`, while another
  iteration replaced `fns[i]` compiled and used freed memory. The call now reads the list and
  its indices, so the race is a compile error (roadmap 1.9.1032).
- Fixed: a trait method whose parameter names `Self`, `other: Self | None`, called through a type
  parameter passed its argument unconverted, which crashed or read past a list's element; one
  taking `self: Owned[Self]` did not build. `Self` is now the receiver's type at the call
  (roadmap 1.9.1040).
- Fixed: in a `--release` build, `a.tobytes()` and `a.tofile(path)` on an array of structs with
  padding could give uninitialized bytes, since LLVM leaves the padding of a whole-struct store
  undefined. Each store of a padded value now sets its padding to zero (roadmap 1.9.1037).
- Fixed: a method whose first parameter is not its class, `def deref(this: list[i64])`, could be
  called through a value, `s.deref()`, and read the struct's bytes as a list. Such a method is a
  function of the class, called through it, `S.deref(...)`; calling it through a value is now a
  compile error, and the first parameter of a special method or a property must be the class
  whatever its name (roadmap 1.9.1036).
- Fixed: a generic struct's `copy` returning other type arguments, `Box[U]`'s returning
  `Box[i64]`, was called through a type parameter as if it returned `Box[list[i64]]`, and the
  copy's integer was freed as a list. It is now the error for a `copy` of another shape (roadmap
  1.9.1035).
- Fixed: leaving out a default of a generic class's method that names the class's type
  parameter, `x: i64 = Holder[V]().count()`, stopped in the backend on `V`. It is now the
  listed limit for computed defaults of generic functions, reported at the call (roadmap
  1.9.894).
- Fixed: `mk = Box[f64]`, a generic class with type arguments held as a value, stopped with
  "lowering does not handle indexing strings yet". It is now a checker error that says to call
  the class or name the type at module level (roadmap 1.9.897).
- Fixed: an `InOut` argument that names a part no statement may assign compiled: `z.real` or
  `z.imag` of a complex number, which the call changed in place; an element `y[i]` of a
  `VectorSpace` state, and an element of an array of text or with missing values, whose change
  was lost, leaking the text. Each is now the compile error its assignment gets (roadmap
  1.9.1003, 1.9.1006 and 1.9.1007).
- Fixed: `words[0] += "!"` on an array of text compiled, left the element unchanged and leaked
  the new text. It is now the compile error `words[0] = ...` already was (roadmap 1.9.892).
- Fixed: a method called on a union whose members give a parameter different defaults compiled
  and used the first member's default for every member. Such members now share no method, as
  the rule for union methods always said (roadmap 1.9.891).
- Fixed: a negative constant index that is not a literal, `a[NEG]` with `NEG: Final = -1`,
  `a[-POS]` or `a[1 - 3]`, panicked at -1 in a checked index and read and wrote before the
  array in an unchecked one; it now counts from the end, as a literal does and as the checker
  already assumed (roadmap 1.9.1014).
- Fixed: memory-unsafe moves the checker missed, each freeing a value twice or reading one after
  it was freed: a conditional lent to a call whose second branch moves, `f(None if c else xs)`;
  an `Owned` field of a narrowed `T | None` passed before an argument that raises; the error of
  `except E as e:` after a bare `raise`; an `h5by` `File` or `NetCDF` `Dataset` used after
  `with f as g:` moved it; and a conditional that a loop over an iterator or a file, a file's
  method or `print(file=...)` changes, `for s in (it1 if c else it2):`, now refused as a
  conditional that lends (roadmap 1.9.456, 1.9.458, 1.9.887, 1.9.802 and 1.9.1000).
- Fixed: memory-unsafe writes: an array view or a frame's column as a target of unpacking,
  `xs[0:2], b = ...` or `df["a"], x = ...`, is now refused, as it left the array pointing at a
  freed array or a column of the wrong length; and the element count of a summed broadcast
  whose lengths multiply past `i64` now panics as too large for memory instead of wrapping to a
  small buffer (roadmap 1.9.879, 1.9.880 and 1.9.883).
- Fixed: memory-unsafe calls of the wrong definition or at the wrong place: `o.acc(8)` on a
  callable struct found through an embedded field, a method on a union with a generic member,
  and `__exit__`, `__iter__` or `__next__` written for one receiver type; `accumulate=` through
  an embedded field, which raced; and the views `q.T` and `q.reshape(...)` of a quantity array,
  which the checker did not treat as views (roadmap 1.9.890, 1.9.853, 1.9.933, 1.9.457 and
  1.9.983).
- Fixed: three more memory-unsafe programs the compiler accepted: `a.unchecked[i]` outside
  `with unsafe:`, now a compile error; a frame's column passed as `InOut` and given an array of
  another length, now a panic when the call returns, as assigning one is; and `for row in df:`,
  now a compile error pointing to `df.itertuples()` (roadmap 1.9.1002, 1.9.1004 and 1.9.1005).
- Fixed: calling a struct value whose `__call__` has more than one overload, `p(x)`, took
  the first overload whatever the arguments were; it now picks by the arguments, as
  `p.__call__(x)` already did (roadmap 1.9.466).
- Fixed: `-0` as an index, `a[-0]`, `a.unchecked[-0]`, `v[-0:]` or `a.shape[-0]`, counted back
  from the length to one past the end; it is now 0, the first element, as in Python. And
  `a.shape[k]` with a negative `Final` `k` printed uninitialised memory; it now counts from the
  end (roadmap 1.9.1012 and 1.9.1013).
- Fixed: `p.a = take(p.b)` after `if p is not None:` compiled, though moving `p.b` takes all of
  `p` and the store went into the freed value. It is now a compile error that suggests moving a
  copy (roadmap 1.9.1009).
- Fixed: memory-unsafe type confusion, each now refused at check time: a method whose `self` is
  annotated with another type; a struct's own `copy` of another shape than
  `def copy(self) -> Name`, called through a type parameter; a union passed for a trait whose
  method takes or returns `Self` past the receiver; and a generic `Copy` struct holding another
  instance of its class (roadmap 1.9.949, 1.9.864, 1.9.870 and 1.9.854). A guarded `case`
  capture no longer leaves its variable narrowed when the guard fails, and a `Fixed` value
  stored through a mask or positions is one element (roadmap 1.9.857 and 1.9.872).
- Fixed: memory-unsafe reads of uninitialised bytes: `tobytes` and `tofile` wrote struct padding
  as whatever memory held; a new array of structs with padding now starts as zeros, so its
  padding is 0, while bytes read in keep theirs, as in `NumPy`; `tofile` of an enum or a
  union, which wrote payload bytes no member set, is now refused, as `tobytes` refuses it; and
  `min` and `max` of a `Fixed` array with a dimension of length 0 read past it and now panic,
  as for an `Array` (roadmap 1.9.856, 1.9.861 and 1.9.871).
- Fixed: `Angle.wrap_at`, `Longitude`, `EarthLocation`, `SkyCoord` and `Angle.to_string`
  stopped the program for an angle no `int` can hold or an infinite one; they now wrap and
  write it as AstroPy does, `infd00m00s`. A negative `precision` raises Python's `ValueError`
  where it was taken as `None`; `SkyCoord(ra=nan * u.deg, dec=0.0 * u.deg)` keeps the NaN
  instead of raising that a longitude is missing; and `AltAz` reaches UTC from a time in UT1
  through the table it is given, raising `IERSRangeError` outside it (roadmap 1.9.1027 to
  1.9.1031).
- Fixed: memory-unsafe races in parallel loops: `del d[k]` and a call of a struct whose
  `__call__` changes it were not counted as writes, so iterations deleted from one shared dict
  or changed one struct at once; a `case` capture in a `prange` body shared one variable across
  threads when a variable of its name was assigned before the loop on one path; and a
  `Callable` with an `InOut` parameter was called as read-only, dropping its writes (roadmap
  1.9.875, 1.9.989, 1.9.859 and 1.9.990).
- Fixed: memory-unsafe moves the checker missed, each freeing a value twice or reading one after
  it was freed: `x: str = x` after `x` moved; a field deep inside a struct with `__del__`,
  `o.inner.s`; two fields of a narrowed `T | None` passed to one call, `take_two(ob.a, ob.b)`;
  `cb(t, *t)` where `cb` moves or changes `t`; and a computed operand shared by an `in` or `is`
  link of a comparison chain, now refused (roadmap 1.9.932, 1.9.924, 1.9.931, 1.9.934 and
  1.9.873).
- Fixed: a memory-unsafe lookup: `d.pop(k, default)` and `d.get(k, default)` looked `k` up before
  computing `default`, so a default that changed the dict left the lookup at a freed slot. The
  default is now computed first, as in Python (roadmap 1.9.935).
- Fixed: a memory-unsafe double free: `raise e` moved `e` into the error, but the checker did
  not count it as moved, so raising a read-only parameter, a list element or a field of a
  struct with `__del__` freed it twice, and a variable raised in a `try` could be read after
  the handler freed it. `raise e` is now a move, checked as one (roadmap 1.9.929).
- Fixed: a memory-unsafe write: a constant index past a `Fixed` array's length, such as
  `v[5] = 999.0` on a `Fixed[f64, (3,)]` or `v[-4]`, was neither refused nor checked, so it
  wrote past the array, over the stack's return address or a heap block, or read uninitialised
  memory. It is now a compile error, and lowering keeps the bounds check for any constant index
  it cannot see is in range (roadmap 1.9.878).
- Fixed: calling a struct whose `__call__` is defined more than once took the first
  definition whatever the arguments were; the arguments now pick it, as they do for
  `p.__call__(...)`.
- Fixed: a quantity given where an optional quantity is named, `distance: Quantity[u.pc] |
  None = None` called with `770.0 * u.kpc`, was refused as a parameter, an annotation or a
  struct field. It is now converted to the unit inside, as it is where the quantity is not
  optional ([Units of measure](docs/reference/units.md#where-a-unit-is-converted-for-you),
  roadmap 4.2.4.2).
- Fixed: an operator on a struct with two definitions that both take the operand ran the one
  written first: `A | B` beside `A`, `f64 | None` beside `f64`, or `T` beside `f64` on a generic
  struct. The operator now picks as an overloaded method call does, the exact type first and a
  type parameter last, and two that fit equally well are a compile error. A plain method of a
  generic struct, `put(x: i64)` beside `put(x: T)` on a `Box[i64]`, now picks the concrete one
  where it was refused as ambiguous
  ([Several operand types](docs/reference/operators.md#several-operand-types), issue #1213,
  roadmap 1.9.451).
- Fixed: units and overloads met in a few places they did not before. A quantity in another
  unit of the kind fits an overloaded method's, `__init__`'s or operator method's parameter and
  is converted, so `trip += 500.0 * u.m` runs an `__iadd__` that takes kilometres; `a +=
  a.to(u.km)` and the other `.to(...)` forms given where another unit is named build, where
  lowering stopped; `b[:] = b[::-1]` builds for an array quantity; a scalar quantity is a copy
  type; and `c.put(300)` with overloads for `u8` and `f64` takes the `f64` one
  ([Units of measure](docs/reference/units.md), issue #1214, roadmap 1.9.452).
- Fixed: a quantity passed to a generic function printed without its unit: `print(x)` with
  `x: T` wrote `2.0` for `2.0 * u.km`. It now writes `2.0 km`, in `print` and in f-strings
  ([Units of measure](docs/reference/units.md#coming), issue #1216, roadmap 1.9.453).
- Fixed: a unit written from named units, such as `u.AU / (u.km / u.s)`, could convert one
  unit in the last place away from `AstroPy`: `(100.0 * u.AU / (30.0 * u.km / u.s)).to(u.s)`
  gave `498659569.0` where `AstroPy` gives `498659569.00000006`. The scale is now computed in
  `AstroPy`'s order (issue #1218, roadmap 1.9.454).
- Fixed: a generic struct called with its type arguments written, `Box[f64](1.0)`, dropped the
  errors its `__init__` declares with `-> Raises[None, E]`, so nothing had to handle them (issue
  #1231, roadmap 1.9.455).

### Changed

- Changed: `os.getenv(name, default)` and `os.environ.get(name, default)` move their default,
  as `dict.get` does; pass `s.copy()` to keep using `s` (roadmap 1.9.1144).
- Changed: one text variable as both the key and the default of `d.get(s, s)`, `d.pop(s, s)`
  or `d.setdefault(s, s)` is a compile error, since the default moves `s` while the key still
  reads it; pass `s.copy()` as the default (roadmap 1.9.1187, 1.9.1191).
- Changed: a column given twice to `df.assign` is a compile error; it crashed or leaked
  (roadmap 1.9.1086).
- Changed: a function raises at most 256 error types; more is a compile error, where the
  257th was taken for the first (roadmap 1.9.1091).
- Changed: `minimize_scalar` panics on a NaN tolerance for every method and on `bounds` whose
  distance overflows; `least_squares(method="lm")` on a `diff_step` that is not finite; `fftfreq`
  and `rfftfreq` on a length below 1 or a spacing of 0; and `quad` on a NaN `wvar` for `"cauchy"`
  and the `"alg"` weights. Each gave a wrong answer reported as a success (roadmap 1.9.1080 to
  1.9.1083).
- Changed: reading `x`, `y` or `z` of a `SkyCoord` in `ITRS` without a distance stops the
  program with a message that names `unit_vector`, where it gave NaN parsecs, as the chief
  designer chose (card 178). A position with a distance still gives parsecs, and `unit_vector`
  gives a direction's components as plain numbers
  ([Sky coordinates](docs/reference/sky-coordinates.md), roadmap 4.2.4.8).
- Changed: ERFA's routines with large coefficient tables, `nut00a` and those that call it such
  as `pnm06a` and `apco13`, `epv00`, `moon98`, `s06`, `xy06` and `dtdb`, no longer decode their
  tables from text on every call: the tables are constant data, the same bits as ERFA's.
  `epv00` is 8 times faster and `nut00a` 4 times, and a `SkyCoord` frame and `get_body` 6 times
  ([ERFA](docs/reference/erfa.md#limits), roadmap 3.31.4).

### Added, as previews

New since 0.4.0. Each is tested and documented, and each may still change before 0.5.0.

- Added: `optimize.least_squares` now defaults to SciPy's Trust Region Reflective solver
  (`method="trf"`) with optional box `bounds=(lb, ub)` (including `-inf`/`inf` and length-1
  broadcast), `x_scale` scaling, `loss` functions (`"linear"`, `"soft_l1"`, `"huber"`,
  `"cauchy"`, `"arctan"`) with `f_scale`, bounds-aware 2-point finite differences, analytic
  `jac`, `None` individual tolerances, and `tr_solver="exact"` (roadmap 3.20.6).
- Added: [`RectBivariateSpline`](docs/reference/fitpack-splines.md#rectbivariatespline) in
  `interpolate` fits interpolating (`s = 0`) bivariate B-splines of degrees `kx, ky` in 1 to 5 on
  a rectangular grid `(x, y, z)` via FITPACK's `regrid` / `fpgrre` and evaluates values,
  partial derivatives (`dx`, `dy`), and double integrals (`integral`) via `fpbisp` / `pardtc` /
  `dblint`, with SciPy 1.18.1's bits on Linux x86_64. Calling the object directly takes scalar
  `(x, y)` while overloaded `ev` handles scalar, 1-D and 2-D coordinates with NumPy
  broadcasting; `bbox` takes a `list[f64]` without per-element `None`, `s > 0` panics,
  `partial_derivative` is deferred (`I.513`), and out-of-domain queries clamp to the spline
  boundary as SciPy's C `fpbisp` does (roadmap 3.21.7).
- Added: `optimize.minimize` now supports `bounds=(lb, ub)` on `method="Nelder-Mead"`, giving
  SciPy 1.18.1's bits, and `method="L-BFGS-B"` (both 2-point forward finite differences and
  analytic `jac=`) returning `LbfgsbResult` ([Optimization](docs/reference/optimize.md), roadmap
  3.20.7).
- Added: a generic struct declared `Copy` is a copy type for the type arguments that make all
  its fields copy types, and moves for the rest, as the chief designer chose (card 177):
  `Slot[f64]` copies and `Slot[str]` moves. A field such as `value: V` no longer needs `V`
  bounded by `Copy` ([Copy types](docs/reference/values-and-references.md#copy-types),
  decision 0090, roadmap 1.7.34).
- Added: a guide page, [Astronomy with AstroBaryon](docs/guide/astronomy.md), plans a night's
  observation of M33, writes exposure times in UTC, TT, TDB and UT1, and turns a supernova's
  redshift into distances, sizes and ages, each program run in CI beside the AstroPy program
  that prints the same numbers (roadmap 4.2.12.1).
- Added: `fits.writeto(filename, frame, overwrite=False)` writes a frame as a FITS binary
  table, every column type a frame reads, missing values included, byte for byte the file
  AstroPy 8.0.3's `Table.write` makes, except for an `i8` column, a missing `bool` and a
  missing whole number, which AstroPy writes so that they do not read back and Baryon writes as
  the FITS standard stores them. A million rows of ten columns take 0.16 s, where AstroPy takes
  0.41 s ([Writing a table](docs/reference/fits-tables.md#writing-a-table), roadmap 4.2.5.2).
- Added: AstroPy's logarithmic units in `astrobaryon.units` as plain units, as the chief
  designer chose (card 179): `dex`, `dB` and `mag` with its prefixed forms, `mmag` among them.
  A unit may now have a negative scale, so `u.mag` is `-0.4 dex` and converts as AstroPy's does.
  `distmod` returns a `Quantity` in `u.mag`, and `z_at_value("distmod", ...)` takes one.
  `u.Magnitude`, `ABmag` and `STmag` are not built yet
  ([AstroPy's units](docs/reference/astrobaryon-units.md#magnitudes), roadmap 4.2.3.2).
- Added: a plain number adds to, subtracts from and compares with a quantity whose unit
  reduces to a plain number, as AstroPy lets it: `5.0 * u.km / u.m + 3` is `5003.0`, the
  quantity made a plain number first ([Units of measure](docs/reference/units.md), roadmap
  3.35.1).
- Added: AstroPy's dimensionless units in `astrobaryon.units`: `dimensionless_unscaled`, `one`,
  `percent` and `pct`, so `2.0 * u.percent` prints `2.0 %` and `2.0 * u.percent + 1.0` is
  `1.02` ([AstroPy's units](docs/reference/astrobaryon-units.md), roadmap 4.2.3.3).
- Added: `SkyCoord.from_name(name, catalogs)`, AstroPy's `from_name` answered offline from the
  catalogs a program describes, with `frame=`, AstroPy's coordinate to the last bit for the same
  position; `SkyCoord.from_name(name)` and `Catalogs.from_config()` take the catalogs the
  settings file names ([Star catalogs](docs/reference/catalogs.md#a-skycoord-from-a-name),
  roadmap 4.2.4.3). [Column maps for the big catalogs](docs/reference/catalog-maps.md) shows
  how to map any catalog file, with the maps for Hipparcos, Tycho-2, Gaia DR3, 2MASS, SDSS, the
  Yale Bright Star Catalogue and OpenNGC.
- Added: `deg` and `rad` on `Angle`, `Longitude` and `Latitude`, AstroPy's short names for
  `degree` and `radian` ([Angles](docs/reference/angles-and-locations.md#angles), roadmap
  4.2.4.1).
- Added: `astrobaryon.stats`, AstroPy's sigma clipping and robust statistics: `sigma_clip`,
  `SigmaClip` and `sigma_clipped_stats` of lines and images, with no axis or along one,
  clipped values NaN, and `median_absolute_deviation`, `mad_std`, `biweight_location`,
  `biweight_midvariance` and `biweight_scale`, each matching AstroPy 8.0.2 to the last bit
  ([Sigma clipping and robust statistics](docs/reference/astrobaryon-stats.md), roadmap
  4.2.9.1).
- Added: `astrobaryon.convolution`, AstroPy's `convolve` of lines and images with every
  boundary, NaN values interpolated over or filled, and masks, and the `Gaussian1DKernel`,
  `Gaussian2DKernel`, `Box1DKernel`, `Box2DKernel`, `Tophat2DKernel` and `CustomKernel`
  kernels, matching AstroPy 8.0.2 to the last bit
  ([Convolution with kernels](docs/reference/astrobaryon-convolution.md), roadmap 4.2.9.1).
- Added: the `ndimage` module, SciPy's image processing for images of `f64`: `correlate`,
  `convolve`, `gaussian_filter`, `uniform_filter`, `maximum_filter`, `minimum_filter` and
  `generic_filter` and their `1d` forms, with every boundary mode; `binary_dilation` and
  `grey_dilation`; `label`, `find_objects`, `sum_labels` and `generate_binary_structure`; and
  `spline_filter`, `map_coordinates`, `zoom` and `affine_transform` of order 0 to 5, each
  matching SciPy 1.18.1 to the last bit
  ([Image filters and measurements](docs/reference/ndimage.md), roadmap 3.22.1).
- Added: the `spatial` module, SciPy's k-d tree: `KDTree` and `cKDTree` with `query`,
  `query_ball_point` and `query_pairs` by any Minkowski norm and with `eps`, matching SciPy
  1.18.1 to the last bit, except that neighbours at exactly equal distances may come in another
  order ([Nearest neighbours](docs/reference/spatial.md), roadmap 3.22.2).
- Added: the worked example `docs/examples/find_stars.byn`, which finds, measures and pairs the
  stars in an image with `ndimage` and `spatial`.
- Added: `photutils.background` of Photutils-Baryon: `Background2D`, the sky under an image's
  sources mapped box by box, sigma clipped, filled, median filtered and resampled to every
  pixel, with masks, coverage masks and every background and RMS estimator of Photutils,
  matching Photutils 3.1.1 to the last bit except where boxes tie for a filling neighbour
  ([Photutils' background estimation](docs/reference/photutils-background.md), roadmap 4.7.3).
- Added: `LocalBackground` in `photutils.background`, the sky level in a ring about each
  source by any of Photutils' estimators, matching Photutils 3.1.1 to the last bit
  ([Photutils' background estimation](docs/reference/photutils-background.md#localbackground),
  roadmap 4.7.3).
- Added: the background estimators of `photutils.background` called on their own,
  `calc_background` and `calc_background_rms` of a line or an image with no axis, matching
  Photutils 3.1.1 to the last bit
  ([Photutils' background estimation](docs/reference/photutils-background.md#estimators),
  roadmap 4.7.3).
- Added: `photutils.detection` with `find_peaks`, the local peaks of an image above a
  threshold in a box, a footprint or a circle, as a `DataFrame` with Photutils' columns,
  matching Photutils 3.1.1 peak for peak
  ([Photutils' peak and star finding](docs/reference/photutils-detection.md), roadmap 4.7.8).
- Added: `DAOStarFinder` and `IRAFStarFinder` in `photutils.detection`, Photutils' DAOFIND and
  `starfind` star finders with their kernels, filters, threshold images and given positions,
  matching Photutils 3.1.1 to the last bit
  ([Star finders](docs/reference/photutils-detection.md#star-finders), roadmap 4.7.8).
- Added: `StarFinder` in `photutils.detection`, Photutils' star finder with a kernel of your
  own, its stars measured by their image moments, matching Photutils 3.1.1 to the last bit
  ([`StarFinder`](docs/reference/photutils-detection.md#starfinder), roadmap 4.7.8).
- Added: the worked example `docs/examples/sky_map.byn`, which maps the sky under a star field
  and counts the pixels 5 sigma above it.
- Added: the AstroBaryon benchmark against AstroPy 8, `bench/astrobaryon/run.py`: twelve cases,
  from angle text and FITS tables to a million positions from ICRS to Galactic and to `AltAz`
  and a million times from UTC to TDB, each timed on one core on both sides with their
  checksums compared ([AstroBaryon against AstroPy](bench/astrobaryon/README.md), roadmap
  4.2.14.1).
- Added: `astrobaryon.cosmology`, AstroPy's FLRW cosmologies: `LambdaCDM`, `FlatLambdaCDM`,
  the `wCDM` family and the built-in sets `Planck18()` to `WMAP1()`, with distances, ages,
  look-back times, volumes, densities and temperatures as quantities, arrays of redshifts under
  `prange`, `distances(z)` for five distances from one integral, and
  `cosmo.z_at_value("age", 2 * u.Gyr)`, matching AstroPy 8 to the last bit or two; a curved
  model's comoving volume is more accurate than AstroPy's, whose closed form loses up to 1e-3
  of the volume to cancellation at small redshifts
  ([Cosmology](docs/reference/astrobaryon-cosmology.md), roadmap 4.2.8.1 and 4.2.8.2).
- Added: `SkyCoord` in `astrobaryon.coordinates`, with the frames `ICRS`, `FK5`, `Galactic`
  and `BarycentricMeanEcliptic`: a position from quantities, two `Angle`s or sexagesimal text,
  with a distance, proper motion, radial velocity and `obstime`, `transform_to` between the
  frames at any equinox, `separation`, `position_angle` and `apply_space_motion`, each matching
  AstroPy 8.0.2 to the last bit ([Positions on the sky](docs/reference/sky-coordinates.md),
  roadmap 4.2.4.2).
- Added: `get_body` and `get_sun` in `astrobaryon.coordinates`: the Sun, the Moon and the
  planets from ERFA's built-in ephemeris as a `SkyCoord` in the GCRS, seen from the Earth's
  centre or from an `EarthLocation`, with light travel time, deflection and aberration, the
  distance held in au and the observer carried into later GCRS frames, each matching AstroPy
  8.0.2 to the last bit through every frame
  ([The Sun, the Moon and the planets](docs/reference/sky-bodies.md),
  roadmap 4.2.4.2).
- Added: the `ITRS` frame in `astrobaryon.coordinates`, axes fixed to the turning Earth:
  `ITRS(obstime=t)` takes any `SkyCoord` in, read as `x`, `y` and `z` in parsecs or as a
  `unit_vector`, and out, through CIRS, and straight to and from `AltAz` with AstroPy's own
  refraction, each matching AstroPy 8.0.2 to the last bit
  ([Axes that turn with the Earth](docs/reference/sky-coordinates.md#axes-that-turn-with-the-earth-itrs),
  roadmap 4.2.4.2).
- Added: the `GCRS` and `CIRS` frames in `astrobaryon.coordinates`, the sky seen from the
  Earth's centre at a time and the same on the celestial intermediate pole: `GCRS(obstime=t)`
  and `CIRS(obstime=t)`, with `table=` for many frames, take any `SkyCoord` in and out with a
  distance and its parallax, by AstroPy's own steps between them and to `AltAz`, each matching
  AstroPy 8.0.2 to the last bit. A frame takes the place and air of the `AltAz` frame a
  coordinate came through where the program leaves them out, as AstroPy's `transform_to` does
  ([The sky from the Earth's centre](docs/reference/sky-coordinates.md#the-sky-from-the-earths-centre-gcrs-and-cirs),
  roadmap 4.2.4.2).
- Added: the `AltAz` frame in `astrobaryon.coordinates`. `AltAz(obstime=t, location=site)`,
  with refraction when `pressure=` is given and an Earth orientation `table=` for many frames,
  takes any `SkyCoord` into azimuth and altitude, its parallax included, and back, with `az`,
  `alt` and `secz`, each matching AstroPy 8.0.2 to the last bit
  ([Seeing a position from the ground](docs/reference/sky-coordinates.md#seeing-a-position-from-the-ground),
  roadmap 4.2.4.2).
- Added: `Angle`, `Longitude`, `Latitude` and `EarthLocation` in `astrobaryon.coordinates`:
  angles from sexagesimal text, a number and its unit or a quantity, written with `to_string` in
  every style AstroPy's takes, `wrap_at`, latitudes refused past the poles, places from
  geodetic coordinates or geocentric lengths with `lon`, `lat` and `height`, and `of_site` with
  ten observatories, each from its own published coordinates, all matching AstroPy 8.0.2 to
  the last digit ([Angles and places on Earth](docs/reference/angles-and-locations.md),
  roadmap 4.2.4.1).
- Added: `byplot` patches: `Circle`, `Ellipse`, `Rectangle` and `Polygon` with
  matplotlib's default colors, drawn by `Axes.add_patch`
  ([Patches](docs/reference/plot-patches.md), roadmap 4.7.4).
- Added: `photutils.aperture` of Photutils-Baryon, starting with Photutils' circular,
  elliptical and rectangular apertures and annuli, polygon apertures, `ApertureMask`,
  `BoundingBox`, `aperture_photometry`, and `AperturePhotometry` with areas and quality flags,
  exact, centre and subpixel, with error images and masks, giving Photutils' sums, errors and
  flags to the bit on Linux, and `plot` of apertures and bounding boxes
  ([Photutils' aperture photometry](docs/reference/photutils-aperture.md), roadmap 4.7.4).
- Added: `photutils.datasets`, the first module of Photutils-Baryon: Photutils'
  `make_4gaussians_image` and `make_100gaussians_image`, the same images as Photutils' without
  noise to within 1e-14, `make_noise_image` and `apply_poisson_noise`, with a list of all 197 of
  Photutils' public names and what Baryon has for each
  ([Photutils' example images and noise](docs/reference/photutils-datasets.md), roadmap 4.7.2).
- Added: `astrobaryon.constants`, AstroPy's physical and astronomical constants.
  `from astrobaryon import constants as const` gives `const.G`, `const.c`, `const.M_sun` and the
  34 others, CODATA 2022 and IAU 2015 as AstroPy 8.0.2 has them, each a quantity with AstroPy's
  value and unit to the last bit ([AstroPy's constants](docs/reference/astrobaryon-constants.md),
  roadmap 4.2.3.1).
- Added: units on `astrobaryon.time`'s intervals. `TimeDelta(5.0 * u.min)` takes a quantity in
  any unit of time, `dt.quantity` gives the interval as a quantity of days, so
  `dt.quantity.to(u.s)` is AstroPy's `dt.to(u.s)`, and `t + 90.0 * u.s` moves a time by a
  quantity ([Intervals](docs/reference/astrobaryon-time.md#intervals), roadmap 4.2.2.2).
- Added: UT1 for `astrobaryon.time`. `t.ut1`, `scale="ut1"` and intervals in UT1 read UT1 − UTC
  from the default Earth orientation table, as AstroPy does, to the last bit; past the table's
  end they panic with its message. `t.to_scale("ut1", table)` takes a table read once and
  raises `IERSRangeError` instead ([UT1](docs/reference/astrobaryon-time.md#ut1), card 168,
  roadmap 4.2.2.2).
- Added: `Array.frombuffer` takes `stride=`, the bytes from one element's start to the next,
  and `byteorder=`, `"<"`, `">"` or `"="`, so one field of fixed-size records, big-endian
  included, is read in one copy, as NumPy reads a strided view under a big-endian `dtype`; the
  FITS table reader uses it for its float columns
  ([Bytes as numbers](docs/reference/array-functions.md#bytes-as-numbers), roadmap 1.14.26).
- Added: `fits.getdata(path, ext)` reads a FITS binary table into a `DataFrame` whose type the
  context names, with every fixed-size column type, `TSCAL` and `TZERO` scaling, and missing
  values from `TNULL`, NaN, empty text and logical 0 as AstroPy's `Table.read` masks them
  ([FITS binary tables](docs/reference/fits-tables.md), decision 0079, roadmap 4.2.5.1).
- Added: offline name lookup in star catalogs: the `astrobaryon.coordinates` module's
  `Catalog` maps a catalog file's columns, in CSV, TSV, ECSV, fixed-width text, Parquet or a
  FITS binary table, and `Catalogs.lookup(name)` finds a name ignoring case, spaces and leading
  zeros, read once per file ([Star catalogs](docs/reference/catalogs.md), decision 0080,
  roadmap 4.2.4.3).
- Added: the OpenNGC catalog extract, NGC, IC and Messier objects with their other names, in
  the repository's `data/openngc` folder under OpenNGC's CC-BY-SA-4.0 licence and outside the
  release archive; `Catalogs.add_openngc(path)` searches it after every other catalog
  ([Star catalogs](docs/reference/catalogs.md#the-openngc-extract), decision 0085, roadmap
  4.2.4.4).
- Added: the `astrobaryon.utils.iers` module, the first part of AstroBaryon: UT1-UTC and polar
  motion from the IERS `finals2000A` table the release carries, or from a newer file, as AstroPy's
  `IERS_A` gives them to the last bit, and an error for a time past the table's end that the setting
  `iers_degraded_accuracy = "ignore"` turns off
  ([Earth orientation data](docs/reference/earth-orientation.md), roadmap 4.2.2.1).
- Added: AstroBaryon's settings file, `astrobaryon.cfg` in `~/.config/baryon/` or the file
  `BARYON_ASTROBARYON_CONFIG` names, in AstroPy's INI form: `iers_file` and
  `iers_degraded_accuracy` for `earth_orientation_table()` in `astrobaryon.utils.iers`, and one
  section per star catalog
  ([AstroBaryon's settings file](docs/reference/astrobaryon-settings.md), roadmap 4.2.13.1).
- Added: `astrobaryon.time`, AstroPy's `Time` and `TimeDelta` for one time. A `Time` is read
  from ISO or ISOT text or a JD or MJD number, in UTC, TAI, TT, TDB, TCG or TCB, gives
  `jd`, `mjd`, `iso`, `isot` and the same instant in every other scale, and adds, subtracts and
  compares across leap seconds; a `TimeDelta` holds days or seconds with or without a scale.
  Every result and error message is AstroPy's, checked to the last bit. Arrays of times, UT1
  and a location for TDB are not built yet
  ([Times and intervals](docs/reference/astrobaryon-time.md), roadmap 4.2.2.2).
- Added: `astrobaryon.units`, AstroPy's table of units. `from astrobaryon import units as u`
  gives every unit `astropy.units` names, 4,290 names for 1,735 units with every prefixed form
  and alias, `u.Mpc`, `u.solMass`, `u.mJy`, `u.keV`, for compile-time quantities. Each unit
  prints with AstroPy's name and converts with AstroPy's factor, checked to the last bit; the
  dimensionless and logarithmic units and AstroPy's constants are not in it yet
  ([AstroPy's units](docs/reference/astrobaryon-units.md), roadmap 4.2.3.1).
- Added: a struct's methods and `__init__` may be defined more than once, with different
  parameter types, in a program's own code too. A call picks the definition its arguments fit,
  by the rules overloaded library functions use, so `Time("J2000")` and `Time(2451545.0)` can
  both be AstroPy's spelling; a trait takes the definition with its signature
  ([Overloaded functions and methods](docs/reference/overloads.md#methods-and-__init__-defined-more-than-once),
  decision 0086, roadmap 1.7.27).
- Added: a struct's `__init__` may raise. `def __init__(self, ...) -> Raises[None, E]` makes
  calling the class raise `E`, caught or passed on as any raising call is, so `Latitude(91.0)`
  can be refused without a panic. A raise part way builds nothing: the fields already set are
  dropped and `__del__` does not run ([`__init__`](docs/reference/structs.md#__init__),
  decision 0068, amendment of 2026-12-09, roadmap 1.7.28).
- Added: units of measure checked when the program is compiled. `5.0 * u.km` is a quantity
  and `Quantity[u.km / u.s]` its type, as AstroPy writes them; units multiply and divide,
  quantities of one kind add and compare, a different kind is a compile error, and a quantity
  given where a type names another unit of its kind is converted. The compiled program holds
  plain numbers and one multiply for each conversion, and prints what AstroPy prints.
  `Quantity` and `def_unit` are provisional names until the units library exports them
  ([Units of measure](docs/reference/units.md), decision 0078, roadmap 3.35).
- Added: `@property` on a struct's method makes it a read-only computed attribute, read without
  parentheses and computed on every read, as `t.jd` on a `Time`
  ([Properties](docs/reference/properties.md), decision 0083, roadmap 3.34.2).
- Added: operators on structs. A struct answers `+`, `-`, `*`, `/`, `==`, `<`, `+=` and the rest
  by defining Python's methods, `__add__`, `__eq__`, `__iadd__` and so on, with reflected forms
  such as `__rmul__` for `2.0 * v`, `!=` from `__eq__`, and one definition of an operator method
  for each operand type. The method is picked when the program is compiled, so an operator
  costs what the call costs; `math.f64x2` has `+ - * /` and the comparisons
  ([Operators on structs](docs/reference/operators.md), decision 0081, roadmap 3.34).
- Added: the `erfa` module, ERFA 2.0.1's routines for time scales, calendars, Earth rotation,
  precession, nutation, astrometry, star motion, the Earth and Moon ephemerides and geodetic
  conversions, with `pyerfa`'s names; the 123 routines AstroPy's time and coordinate code needs
  pass ERFA's own tests ([Fundamental astronomy](docs/reference/erfa.md), roadmap 3.31.1).
- Added: 124 more routines of the `erfa` module, ported from ERFA 2.0.1 with `pyerfa`'s names and
  checked against ERFA's own tests: the gnomonic projections `tpxes`, `tpxev`, `tpsts`, `tpstv`,
  `tpors` and `tporv`, `hd2ae` and the parallactic angle `hd2pa`, the Galactic, FK4, FK5 and
  Hipparcos conversions `icrs2g`, `g2icrs`, `fk425`, `fk524`, `fk45z`, `fk54z`, `fk5hip`, `fk52h`,
  `h2fk5`, `fk5hz` and `hfk5z`, the long-term precession routines `ltpecl`, `ltpequ`, `ltp`, `ltpb`,
  `ltecm`, `lteqec` and `lteceq`, the IAU 1976 and 1980 models `prec76`, `pmat76`, `nut80`, `numat`,
  `nutm80`, `pnm80`, `eqeq94`, `gmst82` and `gst94`, the IAU 2000 models `bi00`, `pr00`, `bp00`,
  `pmat00`, `nut00b`, `pn00`, `pn00a`, `pn00b`, `pnm00a`, `pnm00b`, `num00a` and `num00b`, the IAU
  2006 routines `pn06`, `pn06a`, `num06a`, `fw2xy`, `pb06` and `p06e`, the star places `apcg13`,
  `apcs13`, `apio13`, `aper`, `aper13`, `atciq`, `atccq`, `atci13`, `atic13`, `atcc13`, `atco13`,
  `atio13`, `atoc13` and `atoi13`, light deflection by several bodies `ldn`, `atciqn` and `aticqn`
  with the body record `LdBody`, the mean longitude of Neptune `fane03`, the Earth rotation routines
  of IAU 2000 and 2006 `s00`, `s00a`, `s00b`, `s06a`, `xys00a`, `xys00b`, `xys06a`, `xy06`, `c2ixy`,
  `c2ibpn`, `c2i00a`, `c2i00b`, `eo06a`, `eect00`, `ee00`, `ee00a`, `ee00b`, `ee06a`, `gmst00`,
  `gst00a`, `gst00b`, `c2t00a`, `c2t00b`, `c2t06a`, `c2txy`, `c2teqx` and `c2tpe`, the IAU 2006
  ecliptic routines `eqec06` and `eceq06`, the sexagesimal angles `a2af`, `a2tf`, `af2a`, `tf2a` and
  `tf2d`, `jdcalf`, the approximate planets `plan94`, and the vector helpers `cpv`, `zpv`, `zr`,
  `p2pv`, `pv2p`, `p2s`, `s2p`, `pap`, `pas`, `pvdpv`, `pvxpv`, `pvm`, `pvup`, `sxpv`, `s2xpv`,
  `rv2m` and `rm2v`. A solution of `tpors` or `tporv` that ERFA marks as not useful is NaN ([More of
  ERFA](docs/reference/erfa-further-routines.md), roadmap 3.31.2).
- Added: a quantity may be a module-level constant, as `astropy.constants` gives them: `c:
  Final = 299792.458 * u.km / u.s` is computed by the compiler in the unit written, an
  annotation in another unit of its kind converts it, and a body reads it as a quantity
  ([Constants with units](docs/reference/units.md#constants-with-units), roadmap 3.35.2).
- Added: a generic struct's `__init__`, method or property may be written for one receiver
  type, `def iso(self: Time[f64]) -> str`, and exists only for it; an `__init__` written that
  way decides the struct's type arguments, so `Time("2024-01-01")` is a `Time[f64]` and
  `Time(["2024-01-01"])` a `Time[list[f64]]`, and `t.iso` reads the definition for `t`'s type
  ([Definitions for one receiver type](docs/reference/overloads.md#definitions-for-one-receiver-type),
  decision 0087, roadmap 1.7.33).

### Bugs fixed

Each fix names its issue, with its labels: the kind of bug and who found it.

#### Memory safety (123)

- [#1228](https://github.com/Baryon-Lang/Baryon/issues/1228) [1.9.983] Body::is_array_view ignores
  TypeKind::Quantity, allowing Owned use-after-free, InOut aliasing, and prange races on Quantity
  array views `memory-safety` `found-by: neon`
- [#1239](https://github.com/Baryon-Lang/Baryon/issues/1239) [1.9.989] Struct __call__(self:
  InOut[Self], ...) bypasses prange shared-write check, causing concurrent data race and heap
  corruption `memory-safety` `found-by: neon`
- [#1240](https://github.com/Baryon-Lang/Baryon/issues/1240) [1.9.990] Callable[[InOut[T]], ...]
  argument writes inside prange are marked Borrow/readonly, dropping Fixed writes and causing LLVM
  readonly UB `memory-safety` `wrong-result` `found-by: neon`
- [#1269](https://github.com/Baryon-Lang/Baryon/issues/1269) [1.9.924] Nested field move out of a
  __del__ struct (o.inner.s / Embed[Inner].s) bypasses field_of_destructor, causing UAF and double
  free `memory-safety` `found-by: neon`
- [#1282](https://github.com/Baryon-Lang/Baryon/issues/1282) [1.9.929] raise <expr> never calls
  self.consume(value, ty), causing UAF and double free on borrowed params, live locals, list
  elements, and __del__ fields `memory-safety` `found-by: neon`
- [#1287](https://github.com/Baryon-Lang/Baryon/issues/1287) [1.9.931] Double-free and heap UAF on
  disjoint field moves from narrowed Optional[Struct] (T | None) in a single call `memory-safety`
  `found-by: neon`
- [#1288](https://github.com/Baryon-Lang/Baryon/issues/1288) [1.9.932] Self-referencing
  AnnotatedAssign (x: str = x) binds target before checking RHS, causing double-free and
  uninitialized pointer free (SIGABRT/SIGSEGV) `memory-safety` `found-by: neon`
- [#1289](https://github.com/Baryon-Lang/Baryon/issues/1289) [1.9.933] #1276 specialized receiver
  type confusion in Builder::dunder (with __exit__ and for __iter__/__next__) causes SIGSEGV
  `memory-safety` `found-by: neon`
- [#1290](https://github.com/Baryon-Lang/Baryon/issues/1290) [1.9.934] Body::spread_call omits
  *starred from check_call, bypassing exclusivity and move checks (UAF and noalias aliasing UB)
  `memory-safety` `found-by: neon`
- [#1291](https://github.com/Baryon-Lang/Baryon/issues/1291) [1.9.935] dict.pop(k, default) omits
  receiver-vs-argument exclusivity checks and lowers lookup before default (SIGSEGV and double free)
  `memory-safety` `found-by: neon`
- [#1305](https://github.com/Baryon-Lang/Baryon/issues/1305) [1.9.949] Missing self receiver type
  validation across __del__, @property, __call__, operators, methods, and trait conformance causes
  arbitrary type confusion (SIGSEGV) `memory-safety` `found-by: neon`
- [#1306](https://github.com/Baryon-Lang/Baryon/issues/1306) [1.9.853] Union method dispatch ignores
  receiver specialization and type_arguments, causing type confusion (SIGSEGV and heap pointer leak)
  `memory-safety` `found-by: neon`
- [#1307](https://github.com/Baryon-Lang/Baryon/issues/1307) [1.9.854] Generic (Struct, Copy) with
  concrete self-reference bypasses Copy cycle check and allocates boxed optional on stack, causing
  stack use-after-return, invalid free(), and SIGSEGV `memory-safety` `found-by: neon`
- [#1309](https://github.com/Baryon-Lang/Baryon/issues/1309) [1.9.856] Uninitialized struct padding
  bytes read and exposed as initialized bytes in Array.tobytes() and Array.tofile() (Rust &[u8]
  slice UB and heap memory disclosure) `memory-safety` `found-by: neon`
- [#1310](https://github.com/Baryon-Lang/Baryon/issues/1310) [1.9.857] Guarded match pattern capture
  overwrites narrowed T | None local with None before guard runs, causing null-pointer dereference
  (SIGSEGV) and slice::from_raw_parts UB (SIGABRT) `memory-safety` `found-by: neon`
- [#1312](https://github.com/Baryon-Lang/Baryon/issues/1312) [1.9.859] Multi-threaded double-free,
  heap UAF, and uninitialized-memory drop via match pattern capture reusing pre-loop conditionally
  assigned variable inside prange `memory-safety` `found-by: neon`
- [#1314](https://github.com/Baryon-Lang/Baryon/issues/1314) [1.9.861] Array.tofile() omits
  is_plain_data(element) and writes uninitialized union padding and inactive variant payload bytes
  on Array[Union[...]] `memory-safety` `found-by: neon`
- [#1317](https://github.com/Baryon-Lang/Baryon/issues/1317) [1.9.864] Generic .copy()
  specialization rewrites Builtin::Copy to arbitrary Struct.copy without validating signature, self
  mode, defaults, return type, or Raises (stack Invalid free(), SIGSEGV, Borrow mutation)
  `memory-safety` `found-by: neon`
- [#1320](https://github.com/Baryon-Lang/Baryon/issues/1320) [1.9.867] h5by.File(path_expr, "w")
  (h5by_create) double-evaluates path, corrupting opened filename and leaking Box<WritingFile> and
  OS file descriptor on unwind `memory-safety` `crash-or-leak` `found-by: neon`
- [#1323](https://github.com/Baryon-Lang/Baryon/issues/1323) [1.9.870] Trait dispatch on Union
  causes ABI/layout type confusion and SIGSEGV when Protocol methods use Self in non-receiver
  parameters or return types `memory-safety` `found-by: neon`
- [#1324](https://github.com/Baryon-Lang/Baryon/issues/1324) [1.9.871] Zero-length Fixed arrays omit
  Check::NotEmpty in .min()/.max()/min()/max() and axis reductions, reading uninitialized stack
  memory past [0 x T] `memory-safety` `found-by: neon`
- [#1325](https://github.com/Baryon-Lang/Baryon/issues/1325) [1.9.872] lowering::selection
  misclassifies scalar Fixed[T, Shape] RHS in a[mask] = v and a[positions] = v as an Array, causing
  type confusion and SIGSEGV `memory-safety` `found-by: neon`
- [#1326](https://github.com/Baryon-Lang/Baryon/issues/1326) [1.9.873] Chained comparison lowering
  drops previous across is None and in/not in arms, double-evaluating middle Owned operands (heap
  UAF and SIGABRT double-free) `memory-safety` `found-by: neon`
- [#1328](https://github.com/Baryon-Lang/Baryon/issues/1328) [1.9.875] del d[k] and del h.d[k]
  inside prange and simd bypass parallel-loop write checks, causing concurrent double-free and data
  races on dict `memory-safety` `found-by: neon`
- [#1331](https://github.com/Baryon-Lang/Baryon/issues/1331) [1.9.878] Constant out-of-bounds
  indices into Fixed arrays skip both compile-time and runtime bounds checks, enabling arbitrary
  stack return-address overwrite, heap buffer overflow, and prange(accumulate=) SIGSEGV
  `memory-safety` `found-by: neon`
- [#1336](https://github.com/Baryon-Lang/Baryon/issues/1336) [1.9.879] Unpacking into Array views
  (slice or .T) drops the backing buffer, causing heap use-after-free, SIGABRT double-free, and
  memory leak `memory-safety` `found-by: neon`
- [#1337](https://github.com/Baryon-Lang/Baryon/issues/1337) [1.9.880] Unpacking into a DataFrame
  column (df["a"], x = ...) bypasses same_length validation, causing heap out-of-bounds read in
  frame_row `memory-safety` `found-by: neon`
- [#1340](https://github.com/Baryon-Lang/Baryon/issues/1340) [1.9.883] Unchecked i64 element-count
  wrap in pairwise-summed broadcasted array expressions causes heap buffer overflow write and
  SIGSEGV `memory-safety` `found-by: neon`
- [#1344](https://github.com/Baryon-Lang/Baryon/issues/1344) [1.9.887] Bare raise inside except E as
  e: omits move tracking in Body::raised_again, causing heap use-after-free and SIGABRT double-free
  `memory-safety` `found-by: neon`
- [#1348](https://github.com/Baryon-Lang/Baryon/issues/1348) [1.9.890] Calling a callable struct
  field through Embed double-projects the receiver in promoted_receiver, causing type confusion and
  controlled-address SIGSEGV `memory-safety` `found-by: neon`
- [#1365](https://github.com/Baryon-Lang/Baryon/issues/1365) [1.9.456] Lent conditional expression
  with Copy first branch and moving second branch bypasses Body::lent_conditionals, causing heap UAF
  and SIGABRT double-free `memory-safety` `found-by: neon`
- [#1366](https://github.com/Baryon-Lang/Baryon/issues/1366) [1.9.457] prange(...,
  accumulate=o.field) through Embed[T] strips the Embed projection in accumulate.rs, causing
  unsynchronized concurrent data race and LLVM readonly UB `memory-safety` `found-by: neon`
- [#1367](https://github.com/Baryon-Lang/Baryon/issues/1367) [1.9.458] Body::built_where_it_stands
  misses narrowed Optional[Struct] field moves (unwrapped_field), causing heap UAF and SIGABRT
  double-free when a later argument raises `memory-safety` `found-by: neon`
- [#1368](https://github.com/Baryon-Lang/Baryon/issues/1368) [1.9.802] Body::with_file skips
  self.consume(value, ty) for h5by.File and netCDF4.Dataset, causing heap UAF, SIGABRT double-free,
  SIGSEGV, and OwnedFd IO safety abort `memory-safety` `found-by: neon`
- [#1370](https://github.com/Baryon-Lang/Baryon/issues/1370) [1.9.1000] Body::change exempts
  SyntaxKind::Conditional from lent_conditionals while user_iterators, files, and streams lower via
  self.borrow, causing heap UAF, double-free, SIGABRT, and SIGSEGV `memory-safety` `found-by: neon`
- [#1372](https://github.com/Baryon-Lang/Baryon/issues/1372) [1.9.1002] a.unchecked[...] compiles
  and skips bounds checks outside with unsafe:, allowing out-of-bounds heap and stack reads/writes
  in safe code `memory-safety` `found-by: neon`
- [#1375](https://github.com/Baryon-Lang/Baryon/issues/1375) [1.9.1004] Passing a DataFrame column
  (df.y or df["name"]) as Mode::InOut bypasses same_length validation, causing heap OOB reads and
  SIGABRT in frame_row / itertuples `memory-safety` `found-by: neon`
- [#1376](https://github.com/Baryon-Lang/Baryon/issues/1376) [1.9.1005] for row in df skips checker
  rejection (returns unknown), causing DataFrame column double-free / UAF and cross-column type
  confusion in collection_loop `memory-safety` `found-by: neon`
- [#1381](https://github.com/Baryon-Lang/Baryon/issues/1381) [1.9.1009] Single Owned field move from
  narrowed Optional[Struct] (T | None) triggers double-free (SIGABRT) and boxed heap UAF/SIGSEGV
  with same-statement sibling field assignment or Copy read `memory-safety` `found-by: neon`
- [#1385](https://github.com/Baryon-Lang/Baryon/issues/1385) [1.9.1012] negative_literal accepts -0
  as from-the-end index dim_len - 0 == dim_len, causing OOB heap/stack corruption in .unchecked[-0],
  .shape[-0] OOB GEP / ICE, and v[-0] OOB stack read (v0.4.0) `memory-safety` `found-by: neon`
- [#1386](https://github.com/Baryon-Lang/Baryon/issues/1386) [1.9.1013] Builder::shape_entry
  silently returns without writing place on out-of-range constant dimension (v.shape[NEG]), leaving
  destination uninitialized and leaking stack addresses under --release `memory-safety`
  `found-by: neon`
- [#1397](https://github.com/Baryon-Lang/Baryon/issues/1397) [1.9.1016] baryon_rt_accumulator_finish
  moves locked pthread::Mutex out of Box onto stack under --features race-check (#1390)
  `memory-safety` `found-by: neon`
- [#1427](https://github.com/Baryon-Lang/Baryon/issues/1427) [1.9.1032] Checker Body::collect in
  body/parallel.rs skips non-Attribute Role::Function callees (`fns[k](i)`), allowing concurrent
  data races, heap UAF, and SIGSEGV in prange and simd `memory-safety` `found-by: neon`
- [#1429](https://github.com/Baryon-Lang/Baryon/issues/1429) [1.9.1034]
  monomorphize::states::projected ignores Optional/Struct/Dict projections on VectorSpace
  parameters, causing Clang invalid getelementptr ICE (EXIT=2) `memory-safety` `crash-or-leak`
  `found-by: neon`
- [#1432](https://github.com/Baryon-Lang/Baryon/issues/1432) [1.9.1035] Checker copy_shaped ignores
  generic type arguments on .copy() return type, enabling type confusion, SIGSEGV, and Invalid
  free() (#1417 bypass) `memory-safety` `found-by: neon`
- [#1433](https://github.com/Baryon-Lang/Baryon/issues/1433) [1.9.1036] Checker written_receiver
  only validates receiver type when first parameter is named self, allowing arbitrary pointer
  dereference and SIGSEGV (#1417 / #1305 bypass) `memory-safety` `found-by: neon`
- [#1434](https://github.com/Baryon-Lang/Baryon/issues/1434) [1.9.1037] Whole-aggregate LLVM store
  after zero_padded_elements exposes uninitialized struct padding bytes in Array.tobytes() /
  Array.tofile() under --release (#1417 / #1309 bypass) `memory-safety` `found-by: neon`
- [#1435](https://github.com/Baryon-Lang/Baryon/issues/1435) [1.9.1038] Lowering Builder::writes in
  parallel.rs omits tuple assignment targets in prange, silently losing all writes to shared Fixed
  arrays `memory-safety` `wrong-result` `found-by: neon`
- [#1438](https://github.com/Baryon-Lang/Baryon/issues/1438) [1.9.1040] Lowering
  Builder::type_parameters omits Protocol Self, causing SIGSEGV, heap buffer over-read, and
  Owned[Self] LLVM backend failures in generic trait calls `memory-safety` `found-by: neon`
- [#1444](https://github.com/Baryon-Lang/Baryon/issues/1444) [1.9.1045] Body::reshapes_in_place
  trusts match-captured locals by name, allowing out-of-bounds heap reads via .reshape() on
  non-contiguous / negative-stride array parameters `memory-safety` `found-by: neon`
- [#1455](https://github.com/Baryon-Lang/Baryon/issues/1455) [1.9.1055] Lowering prange capture
  collection ignores self.aliases, causing heap use-after-free, uninitialized stack reads, and
  SIGSEGV on for-loop and match-captured bindings `memory-safety` `found-by: neon`
- [#1462](https://github.com/Baryon-Lang/Baryon/issues/1462) [1.9.1062] Checker treats for c in
  "<str literal>": as owned while lowering aliases it via self.aliases without drop_later, causing
  heap UAF/double-free, memory leaks, and stale reads `memory-safety` `found-by: neon`
- [#1473](https://github.com/Baryon-Lang/Baryon/issues/1473) [1.9.1072] Checker sets owned = true
  for df.itertuples() while lowering aliases row via self.aliases, causing heap UAF, double-free
  (SIGABRT), and stale reads `memory-safety` `found-by: neon`
- [#1494](https://github.com/Baryon-Lang/Baryon/issues/1494) [1.9.1085] Body::spread_call checks
  *args before pre-star positional arguments, reversing lowering order and allowing use-after-free /
  double-free on unwind `memory-safety` `found-by: neon`
- [#1495](https://github.com/Baryon-Lang/Baryon/issues/1495) [1.9.1086] DataFrame.assign accepts
  duplicate keyword column names, causing MIR ABI/type confusion (SIGSEGV) in Builder::frame_rebuilt
  `memory-safety` `found-by: neon`
- [#1500](https://github.com/Baryon-Lang/Baryon/issues/1500) [1.9.1091] TypeKind::Fallible hardcodes
  a 1-byte i8 error tag, causing tag wraparound, exception type confusion, and SIGSEGV for >256
  errors `memory-safety` `found-by: neon`
- [#1503](https://github.com/Baryon-Lang/Baryon/issues/1503) [1.9.1093] Body::changed_exactly skips
  exact-type checks whenever relations::holds_frame(found) is true, allowing InOut[DataFrame[Row] |
  None] type confusion, heap UAF, and SIGSEGV `memory-safety` `found-by: neon`
- [#1510](https://github.com/Baryon-Lang/Baryon/issues/1510) [1.9.1095] Body::lend removes narrowed
  Optional[Struct] field moves from claimed so store_after_whole_move and changed_while_held miss
  takes_whole, causing double-free and definite heap leak `memory-safety` `found-by: neon`
- [#1511](https://github.com/Baryon-Lang/Baryon/issues/1511) [1.9.1096] Body::early_moves skips
  report_uses for narrowed Optional[Struct] fields and plain-branch conditionals while
  exclusive::overlap ignores nested calls, causing double-free on take_two(p.a, take(p.b))
  `memory-safety` `found-by: neon`
- [#1512](https://github.com/Baryon-Lang/Baryon/issues/1512) [1.9.1097] Body::overlapping only
  checks narrowed takes-whole on claimed.mode == Mode::Owned, allowing InOut-before-Owned sibling
  args on Optional[Struct] to cause SIGABRT double-free and SIGSEGV `memory-safety` `found-by: neon`
- [#1513](https://github.com/Baryon-Lang/Baryon/issues/1513) [1.9.1098]
  Body::changed_and_moved_unpassed omits takes_whole for list/dict receiver methods on narrowed
  Optional[Struct], causing SIGSEGV and double-free on p.xs.append(p.a) `memory-safety`
  `found-by: neon`
- [#1514](https://github.com/Baryon-Lang/Baryon/issues/1514) [1.9.1099] Body::place_path omits
  is_property_read for @property accesses inside prange and simd, bypassing the race checker and
  causing multi-threaded heap UAF `memory-safety` `found-by: neon`
- [#1515](https://github.com/Baryon-Lang/Baryon/issues/1515) [1.9.1100] Body::exclusive_statement
  omits takes_whole for narrowed Optional[Struct] move claims, allowing InOut-before-nested-move
  (io_nested(p.a, take_b(p.b))) to cause SIGABRT double-free and heap leak `memory-safety`
  `found-by: neon`
- [#1516](https://github.com/Baryon-Lang/Baryon/issues/1516) [1.9.1101] Body::place and
  Body::statement_parts omit is_property_read, allowing RHS-before-LHS dict/list/assignment lowering
  (d[b.key] = take_str(b.s)) to cause UAF inside @property `memory-safety` `found-by: neon`
- [#1517](https://github.com/Baryon-Lang/Baryon/issues/1517) [1.9.1102] Body::plain_branch and
  Builder::plain_branch omit is_property_read, deferring @property conditional Owned args (b.prop if
  flag else "fallback") past later moves and causing UAF `memory-safety` `found-by: neon`
- [#1519](https://github.com/Baryon-Lang/Baryon/issues/1519) [1.9.1103] Body::borrowed_parts ignores
  place loop targets (for xs[0] in a + b:), storing a dangling STATIC CharacterStr slice into xs[0]
  and causing UAF `memory-safety` `found-by: neon`
- [#1520](https://github.com/Baryon-Lang/Baryon/issues/1520) [1.9.1104]
  conformance::signature_matches ignores parameter 0's type, allowing non-self trait methods (def
  deref(this: list[i64])) to bypass #1433/#1506 and cause controlled-address SIGSEGV `memory-safety`
  `found-by: neon`
- [#1521](https://github.com/Baryon-Lang/Baryon/issues/1521) [1.9.1105] checker::copy_shaped ignores
  parameter 0's type, allowing def copy(this: list[i64]) -> BadCopy to bypass #1432/#1433/#1506 in
  generic T.copy() and cause controlled-address SIGSEGV `memory-safety` `found-by: neon`
- [#1524](https://github.com/Baryon-Lang/Baryon/issues/1524) [1.9.1106] Body::is_unchecked omits
  TypeKind::Quantity, allowing q.unchecked[0] to alias q[0] and q[0:2] as LLVM noalias pointers and
  silently miscompile in --release `memory-safety` `wrong-result` `found-by: neon`
- [#1544](https://github.com/Baryon-Lang/Baryon/issues/1544) [1.9.1126] llvm_backend
  copies::copy_array omits zero_padded_elements and zero_padding, exposing uninitialized heap
  padding bytes on generic Array.copy() (#1309/#1434 bypass) `memory-safety` `found-by: neon`
- [#1545](https://github.com/Baryon-Lang/Baryon/issues/1545) [1.9.1127] Builder::optional_augmented
  double-evaluates subscripted DataFrame column target, causing heap UAF and SIGABRT double-free
  `memory-safety` `crash-or-leak` `found-by: neon`
- [#1546](https://github.com/Baryon-Lang/Baryon/issues/1546) [1.9.1128] llvm_backend
  Function::list_pop omits zero_padding on destination store, leaking uninitialized heap bytes /
  ASLR pointers in Array.tobytes() under --release (#1309/#1434 bypass) `memory-safety`
  `found-by: neon`
- [#1547](https://github.com/Baryon-Lang/Baryon/issues/1547) [1.9.1129] Body::raise omits move
  tracking for unnamed except E: / except (E1, E2): bare raise, bypassing #1344 and causing heap UAF
  and SIGABRT double-free `memory-safety` `crash-or-leak` `found-by: neon`
- [#1548](https://github.com/Baryon-Lang/Baryon/issues/1548) [1.9.1130] llvm_backend
  Function::padding_ranges ignores TypeKind::Optional, TypeKind::Tuple, and TypeKind::Union,
  exposing uninitialized padding bytes in tobytes()/tofile() (#1309/#1434 bypass) `memory-safety`
  `found-by: neon`
- [#1549](https://github.com/Baryon-Lang/Baryon/issues/1549) [1.9.1131] llvm_backend raw aggregate
  stores in passing.rs, list.rs (store_elements/list_append), rvalue.rs (boxed), and unions.rs
  (store_union) omit zero_padding, exposing uninitialized heap and stack bytes in Debug and
  --release (#1309/#1434 bypass) `memory-safety` `found-by: neon`
- [#1553](https://github.com/Baryon-Lang/Baryon/issues/1553) [1.9.1135] Built-in method lowerings
  (list.append, array.fill/clip/round, DataFrame head/tail/sort_values/fillna) evaluate arguments
  before the receiver, causing heap UAF and SIGABRT double-free `memory-safety` `crash-or-leak`
  `found-by: neon`
- [#1554](https://github.com/Baryon-Lang/Baryon/issues/1554) [1.9.1136] Builder::dict_contains
  evaluates RHS dict before LHS key, inverting evaluation order and causing heap UAF and SIGABRT
  double-free `memory-safety` `crash-or-leak` `found-by: neon`
- [#1555](https://github.com/Baryon-Lang/Baryon/issues/1555) [1.9.1137] Builder::frame_fillna
  evaluates dict-literal entries in DataFrame schema column order (and skips earlier duplicate
  keys), causing heap UAF and SIGABRT double-free `memory-safety` `crash-or-leak` `found-by: neon`
- [#1556](https://github.com/Baryon-Lang/Baryon/issues/1556) [1.9.1138] Builder::range_within lowers
  slice step before start/stop across list, Array, and str slices, causing heap UAF and SIGABRT
  double-free `memory-safety` `crash-or-leak` `found-by: neon`
- [#1557](https://github.com/Baryon-Lang/Baryon/issues/1557) [1.9.1139]
  Builder::text_array_comparison and Builder::optional_text_comparison swap RHS before LHS on
  scalar-left comparisons, causing heap UAF and SIGABRT double-free `memory-safety` `crash-or-leak`
  `found-by: neon`
- [#1558](https://github.com/Baryon-Lang/Baryon/issues/1558) [1.9.1140] Builder::print / print_to
  defers evaluating flush= past later keyword arguments and Print, causing heap UAF, SIGABRT
  double-free, and spurious output `memory-safety` `crash-or-leak` `found-by: neon`
- [#1559](https://github.com/Baryon-Lang/Baryon/issues/1559) [1.9.1141] Builder::array_function_tree
  evaluates @elementwise arguments in parameter declaration order instead of keyword source order,
  causing heap UAF and SIGABRT double-free `memory-safety` `crash-or-leak` `found-by: neon`
- [#1560](https://github.com/Baryon-Lang/Baryon/issues/1560) [1.9.1142] Builder::frame_schema
  evaluates DataFrame.assign keyword column arguments before receiver frame, causing heap UAF and
  SIGABRT double-free `memory-safety` `crash-or-leak` `found-by: neon`
- [#1561](https://github.com/Baryon-Lang/Baryon/issues/1561) [1.9.1143] Checker/lowering
  argument-order inversions across 10 stdlib I/O sites (subprocess.run, os.makedirs,
  read_csv/to_csv, fits.getdata/writeto, h5by create_dataset/attrs) cause heap UAF and SIGABRT
  double-free `memory-safety` `crash-or-leak` `found-by: neon`
- [#1562](https://github.com/Baryon-Lang/Baryon/issues/1562) [1.9.1144] Body::getenv (os.getenv and
  os.environ.get) omits self.consume(default) while Builder::getenv moves default, causing
  straight-line heap UAF, borrowed str escape, and SIGABRT double-free `memory-safety`
  `crash-or-leak` `found-by: neon`
- [#1563](https://github.com/Baryon-Lang/Baryon/issues/1563) [1.9.1145] Checker-vs-lowering
  eval-order inversions in Array.savetxt, netCDF4.Dataset.createVariable, and h5by membership (in /
  not in) cause heap UAF and SIGABRT double-free `memory-safety` `crash-or-leak` `found-by: neon`
- [#1565](https://github.com/Baryon-Lang/Baryon/issues/1565) [1.9.1147] checker::traits::names_self
  checks only user.own_methods (omitting supertraits), letting Union satisfy [T: Sub] for inherited
  Self methods and causing ABI type confusion and SIGSEGV (#1323 bypass) `memory-safety`
  `crash-or-leak` `found-by: neon`
- [#1567](https://github.com/Baryon-Lang/Baryon/issues/1567) [1.9.1149] Builder::frame_fillna /
  optional_array_filled lower borrowed fill value via self.operand -> unwrapped_field +
  Builder::held, causing straight-line heap UAF and SIGABRT double-free on narrowed Optional[Struct]
  fields `memory-safety` `crash-or-leak` `found-by: neon`
- [#1571](https://github.com/Baryon-Lang/Baryon/issues/1571) [1.9.1152] Body::exclusive_statement
  skips target keys/indices for RHS moves while dict_store and store_value_first evaluate RHS before
  target, causing heap UAF, SIGABRT, and SIGSEGV `memory-safety` `crash-or-leak` `found-by: neon`
- [#1575](https://github.com/Baryon-Lang/Baryon/issues/1575) [1.9.1154] Builder::text_method lowers
  str.replace keyword arguments in parameter order instead of source order, causing heap UAF and
  SIGABRT double-free on unwind `memory-safety` `crash-or-leak` `found-by: neon`
- [#1583](https://github.com/Baryon-Lang/Baryon/issues/1583) [1.9.1158] match guard moving subject
  into read-only display (len([u])) bypasses statement_exclusive and frees subject before next case
  pattern, causing heap UAF `memory-safety` `crash-or-leak` `found-by: neon`
- [#1588](https://github.com/Baryon-Lang/Baryon/issues/1588) [1.9.1161] Body::initializer_store
  omits borrow/exclusivity checks on self.field = ... inside __init__, causing heap UAF, OOB read,
  SIGSEGV, and SIGABRT during for loops `memory-safety` `crash-or-leak` `found-by: neon`
- [#1591](https://github.com/Baryon-Lang/Baryon/issues/1591) [1.9.1163] Body::guard_lends_subject
  checks overlaps instead of reaches/takes_whole (regression from #1586), causing heap UAF on
  narrowed struct fields `memory-safety` `wrong-result` `found-by: neon`
- [#1592](https://github.com/Baryon-Lang/Baryon/issues/1592) [1.9.1164] Non-call move in match guard
  ((n, 1)[1] == 0) bypasses statement_exclusive and guard_lends_subject, causing heap UAF on later
  case arms `memory-safety` `wrong-result` `found-by: neon`
- [#1596](https://github.com/Baryon-Lang/Baryon/issues/1596) [1.9.1167] Body::borrowed_by_loop
  checks overlaps instead of takes_whole on narrowed Optional[Struct], causing heap UAF and SIGSEGV
  `memory-safety` `crash-or-leak` `found-by: neon`
- [#1597](https://github.com/Baryon-Lang/Baryon/issues/1597) [1.9.1168] Body::while_statement /
  Body::repeated discards moves in while condition when body does not fall through, causing heap UAF
  `memory-safety` `wrong-result` `found-by: neon`
- [#1599](https://github.com/Baryon-Lang/Baryon/issues/1599) [1.9.1170] with ... as <InOut param>
  binds and consumes Mode::InOut parameter at block exit, causing heap UAF and SIGABRT double-free
  `memory-safety` `crash-or-leak` `found-by: neon`
- [#1600](https://github.com/Baryon-Lang/Baryon/issues/1600) [1.9.1171] for c in <heap_str> with c:
  InOut[str] writes dangling CharacterStr slice into caller InOut slot without copying, causing heap
  UAF `memory-safety` `wrong-result` `found-by: neon`
- [#1601](https://github.com/Baryon-Lang/Baryon/issues/1601) [1.9.1172] Body::keyword_builtin
  (complex, round) type-checks arguments in parameter order instead of source order (regression from
  #1582), causing heap UAF and SIGABRT double-free `memory-safety` `crash-or-leak` `found-by: neon`
- [#1602](https://github.com/Baryon-Lang/Baryon/issues/1602) [1.9.1173] Checker-vs-lowering keyword
  eval-order inversions across 6 stdlib/array built-ins (Array.clip, h5by.create_dataset,
  Array.savetxt, Array.save, Array.fromfile, Array.frombuffer) cause heap UAF and SIGABRT
  double-free `memory-safety` `crash-or-leak` `found-by: neon`
- [#1605](https://github.com/Baryon-Lang/Baryon/issues/1605) [1.9.1174] Bare raise inside a loop
  moves the caught exception on every iteration (loop_moves::pass_use returns Use::Exits), causing
  heap UAF and SIGABRT double-free `memory-safety` `crash-or-leak` `found-by: neon`
- [#1606](https://github.com/Baryon-Lang/Baryon/issues/1606) [1.9.1175] DataFrame.read_csv omits
  keyword arguments from Call.arguments so lowering evaluates na_values/skiprows/nrows in fixed
  parameter order, causing heap UAF and SIGABRT double-free `memory-safety` `crash-or-leak`
  `found-by: neon`
- [#1609](https://github.com/Baryon-Lang/Baryon/issues/1609) [1.9.1176] Body::early_moves skips
  report_uses for narrowed Optional[Struct] fields while exclusive::overlap ignores non-place
  composite sibling arguments, causing heap UAF `memory-safety` `wrong-result` `found-by: neon`
- [#1610](https://github.com/Baryon-Lang/Baryon/issues/1610) [1.9.1177] lowering
  evaluation_order::runs_code and code_parts skip struct operators (__add__, __neg__, etc.), causing
  heap UAF and SIGABRT double-free `memory-safety` `crash-or-leak` `found-by: neon`
- [#1612](https://github.com/Baryon-Lang/Baryon/issues/1612) [1.9.1178] lowering
  evaluation_order::runs_code skips is_library_access subscripts (h5by, fits.Header, netCDF4),
  causing heap UAF and SIGSEGV/SIGABRT double-free (regression from #1584) `memory-safety`
  `crash-or-leak` `found-by: neon`
- [#1613](https://github.com/Baryon-Lang/Baryon/issues/1613) [1.9.1179] Body::header_store and
  Body::h5by_store check_early RHS before LHS target while lowering::calls evaluates LHS first,
  causing heap UAF and SIGABRT double-free (regression from #1595) `memory-safety` `crash-or-leak`
  `found-by: neon`
- [#1615](https://github.com/Baryon-Lang/Baryon/issues/1615) [1.9.1180] Body::early_moves skips
  report_uses for Subscript/view arguments because self.place(later.node).is_some(), causing heap
  UAF and SIGSEGV on narrowed Optional[Struct] (incomplete #1609 fix) `memory-safety`
  `crash-or-leak` `found-by: neon`
- [#1616](https://github.com/Baryon-Lang/Baryon/issues/1616) [1.9.1181] Body::dict_method omits
  self.pass exclusivity checks for dict.get and dict.pop, causing heap UAF when default moves a
  narrowed Optional[Struct] field before key lookup `memory-safety` `wrong-result` `found-by: neon`
- [#1617](https://github.com/Baryon-Lang/Baryon/issues/1617) [1.9.1182] Builder::frame_fillna
  evaluates dict-literal fill entries in schema column order for non-call expressions (incomplete
  #1555 fix), causing heap UAF `memory-safety` `wrong-result` `found-by: neon`
- [#1618](https://github.com/Baryon-Lang/Baryon/issues/1618) [1.9.1183] Non-call display moves of
  narrowed Optional[Struct] fields bypass Body::lend and statement_exclusive, freeing sibling
  borrows mid-expression and causing heap UAF and silent corruption `memory-safety` `wrong-result`
  `found-by: neon`
- [#1622](https://github.com/Baryon-Lang/Baryon/issues/1622) [1.9.1184] list.append moves narrowed
  Optional[Struct] value before subscripted receiver index/key (xs[n.idx].append(n.name)), bypassing
  statement exclusivity and causing heap UAF `memory-safety` `wrong-result` `found-by: neon`
- [#1623](https://github.com/Baryon-Lang/Baryon/issues/1623) [1.9.1185] List slice store with
  conditional display element (xs[n.i:n.j] = [n.name if flag else "x"]) frees narrowed
  Optional[Struct] before computing bounds, bypassing key_after_narrowed_move and PR #1614
  display_takes_whole `memory-safety` `wrong-result` `found-by: neon`
- [#1624](https://github.com/Baryon-Lang/Baryon/issues/1624) [1.9.470] Mutating built-in calls (pop,
  clear, setdefault) in a prange body pass the shared receiver read-only in LLVM IR `memory-safety`
  `found-by: claude`
- [#1627](https://github.com/Baryon-Lang/Baryon/issues/1627) [1.9.473] Negative constant index
  written with //, % or ** or through a module Final is not counted from the end (unchecked:
  out-of-bounds access) `memory-safety` `found-by: claude`
- [#1636](https://github.com/Baryon-Lang/Baryon/issues/1636) [1.9.1187] Body::dict_method omits
  receiver from self.pass exclusivity on 2-arg dict.get (n.d.get("k", n.name)), bypassing PR #1633
  and causing heap UAF `memory-safety` `wrong-result` `found-by: neon`
- [#1637](https://github.com/Baryon-Lang/Baryon/issues/1637) [1.9.1188] Inline Optional[Struct]
  narrowing in Body::conditional and Body::boolean restores self.state.narrowed before whole-value
  move gates, causing SIGABRT double-free and heap UAF `memory-safety` `wrong-result`
  `found-by: neon`
- [#1639](https://github.com/Baryon-Lang/Baryon/issues/1639) [1.9.1189] Builder::constant_integer
  folds out-of-i64 -i64::MIN (+2^63) and i64::MIN % -1 (0) past checker::constant, causing safe
  empty-slice SIGSEGV/heap OOB write, Fixed.unchecked OOB bypass, and range infinite loop
  `memory-safety` `crash-or-leak` `found-by: neon`
- [#1640](https://github.com/Baryon-Lang/Baryon/issues/1640) [1.9.1190] fits.Header and h5by writes
  (header_store, h5by_store, h5by_create) record root Name instead of Subscript in parallel.writes,
  bypassing prange/simd safety and causing multi-threaded heap UAF, SIGABRT, SIGILL, and SIGSEGV
  `memory-safety` `crash-or-leak` `found-by: neon`
- [#1643](https://github.com/Baryon-Lang/Baryon/issues/1643) [1.9.1191] Built-ins consuming
  arguments without self.pass (dict.setdefault, os.getenv, os.environ.get, DataFrame.assign) cause
  heap UAF and SIGSEGV on narrowed Optional[Struct] with call-bearing conditional (0.4.1 regression)
  `memory-safety` `crash-or-leak` `found-by: neon`
- [#1644](https://github.com/Baryon-Lang/Baryon/issues/1644) [1.9.1192] Lowering Builder::writes in
  parallel_writes.rs omits Role::Iterator on for loops over user iterators/iterables in prange,
  silently losing Fixed writes and passing readonly LLVM IR on mutated list elements `memory-safety`
  `wrong-result` `found-by: neon`
- [#1645](https://github.com/Baryon-Lang/Baryon/issues/1645) [1.9.1193] Body::collect ignores
  parallel.writes on Call (.reshape) and parallel_writes::root drops Call views, bypassing
  prange/simd safety with multi-threaded Array data races and lost Fixed writes (incomplete #747)
  `memory-safety` `wrong-result` `found-by: neon`
- [#1646](https://github.com/Baryon-Lang/Baryon/issues/1646) [1.9.480] Comprehension before a call
  in a built-in's arguments reads its loop variable before the loop sets it `memory-safety`
  `found-by: claude`
- [#1652](https://github.com/Baryon-Lang/Baryon/issues/1652) [1.9.1195] Deferred Owned call
  argument + later read-only display move bypasses changed_while_held, causing double-free, double
  __del__, and dict heap UAF/SIGSEGV `memory-safety` `found-by: neon`

#### Wrong results (41)

- [#1213](https://github.com/Baryon-Lang/Baryon/issues/1213) [1.9.451] S51: an operator with two
  definitions that both take the operand runs the first one written `wrong-result`
  `found-by: claude`
- [#1214](https://github.com/Baryon-Lang/Baryon/issues/1214) [1.9.452] #991 hunt low notes: overload
  ranking, units through overloads, f32 quantities, array `.to()` positions `wrong-result`
  `found-by: claude`
- [#1216](https://github.com/Baryon-Lang/Baryon/issues/1216) [1.9.453] A quantity printed through a
  type parameter drops its unit `wrong-result` `found-by: claude`
- [#1218](https://github.com/Baryon-Lang/Baryon/issues/1218) [1.9.454] A composite unit's scale is 1
  ULP off AstroPy: scales are divided where AstroPy multiplies by a negative power `wrong-result`
  `found-by: claude`
- [#1231](https://github.com/Baryon-Lang/Baryon/issues/1231) [1.9.455] `Box[f64](1.0)` drops the
  errors its raising __init__ declares `wrong-result` `found-by: claude`
- [#1349](https://github.com/Baryon-Lang/Baryon/issues/1349) [1.9.891] Union method call with
  omitted default argument evaluates the first union member's default expression instead of the
  runtime variant's default `wrong-result` `found-by: neon`
- [#1350](https://github.com/Baryon-Lang/Baryon/issues/1350) [1.9.892] Augmented assignment on
  TextArray element (arr[0] += "!") silently discards update and leaks concatenated str
  `wrong-result` `found-by: neon`
- [#1352](https://github.com/Baryon-Lang/Baryon/issues/1352) [1.9.894] Default argument referencing
  a class type parameter (e.g. x: i64 = Holder[V]().count()) bypasses lowering::constants generic
  check and fails in LLVM backend `wrong-result` `found-by: neon`
- [#1355](https://github.com/Baryon-Lang/Baryon/issues/1355) [1.9.897] Subscripting a generic class
  in value position (mk = Box[f64]) skips checker diagnostics and fails with bogus "lowering does
  not handle indexing strings yet" `wrong-result` `found-by: neon`
- [#1373](https://github.com/Baryon-Lang/Baryon/issues/1373) [1.9.1003] Mode::InOut arguments on
  TextArray (arr[0]) and OptionalArray (osa[0], oia[0]) elements silently discard mutations and leak
  str writes `wrong-result` `found-by: neon`
- [#1377](https://github.com/Baryon-Lang/Baryon/issues/1377) [1.9.1006] Passing z.real or z.imag as
  Mode::InOut omits assigned_complex_part and mutates complex numbers in place `wrong-result`
  `found-by: neon`
- [#1378](https://github.com/Baryon-Lang/Baryon/issues/1378) [1.9.1007] Passing a VectorSpace state
  element y[i] as Mode::InOut omits assigned_state_element and silently discards mutations
  `wrong-result` `found-by: neon`
- [#1436](https://github.com/Baryon-Lang/Baryon/issues/1436) [1.9.1039] statement_exclusive accepts
  move plus nested InOut mutation on the same variable (two(s, mutate(s))), violating Decision 0075
  point 4 `wrong-result` `found-by: neon`
- [#1457](https://github.com/Baryon-Lang/Baryon/issues/1457) [1.9.1057] special.factorial, comb, and
  perm with exact=True overflow signed i64 (panicking in Debug and silently wrapping mod 2^64 in
  --release for n >= 21) `wrong-result` `found-by: neon`
- [#1461](https://github.com/Baryon-Lang/Baryon/issues/1461) [1.9.1061] DataFrame.read_parquet
  parquet_plan row-group sum wraps signed i64 in --release, bypassing num_rows mismatch ValueError
  (panics in Debug) `wrong-result` `found-by: neon`
- [#1471](https://github.com/Baryon-Lang/Baryon/issues/1471) [1.9.1071] DataFrame.tail(i64::MIN)
  wraps -rows in tail_positions under --release, silently returning all rows instead of empty
  (panics in Debug) `wrong-result` `found-by: neon`
- [#1483](https://github.com/Baryon-Lang/Baryon/issues/1483) [1.9.1080] optimize.minimize_scalar
  accepts tol=nan and negative tol in bounded/golden methods and falsely reports success=True on nan
  tol or overflowing bounds `wrong-result` `found-by: neon`
- [#1484](https://github.com/Baryon-Lang/Baryon/issues/1484) [1.9.1081] optimize.least_squares
  accepts diff_step=nan, poisoning Jacobian with NaN and falsely returning status=1, success=True at
  non-solution x0 `wrong-result` `found-by: neon`
- [#1485](https://github.com/Baryon-Lang/Baryon/issues/1485) [1.9.1082] fft.fftfreq and fft.rfftfreq
  fail to validate n and d: rfftfreq(0) and d=0.0 return NaN/Inf, and rfftfreq(-3) panics with
  negative array length `wrong-result` `found-by: neon`
- [#1486](https://github.com/Baryon-Lang/Baryon/issues/1486) [1.9.1083] integrate.quad with
  weight="alg" or "cauchy" accepts NaN wvar, bypassing validation asserts and silently returning
  (nan, nan) `wrong-result` `found-by: neon`
- [#1501](https://github.com/Baryon-Lang/Baryon/issues/1501) [1.9.1092] Body::generic_argument calls
  changed_exactly instead of in_out_argument, bypassing #1476 unchangeable_part checks for
  TextArray, OptionalArray, and complex parts `wrong-result` `found-by: neon`
- [#1522](https://github.com/Baryon-Lang/Baryon/issues/1522) [1.9.466] Calling a struct value with
  an overloaded `__call__` took the first overload `wrong-result` `found-by: claude`
- [#1550](https://github.com/Baryon-Lang/Baryon/issues/1550) [1.9.1132] bounds_hoisting deletes
  Debug Assert(NoOverflow) when paired with huge zero-element array dimensions, silently wrapping
  signed integer overflow in Debug builds `wrong-result` `found-by: neon`
- [#1551](https://github.com/Baryon-Lang/Baryon/issues/1551) [1.9.1133] array_fusion gates fusion
  solely on outer float dtype (has_float_elements), eliding mandatory integer panics (div-by-zero,
  negative exponent, overflow) in Debug and --release `wrong-result` `found-by: neon`
- [#1552](https://github.com/Baryon-Lang/Baryon/issues/1552) [1.9.1134]
  monomorphize::callable_parameters pins Callable parameter types to TypeKind::Function, causing
  callables::copied to silently ignore reassignment and call the wrong function `wrong-result`
  `found-by: neon`
- [#1564](https://github.com/Baryon-Lang/Baryon/issues/1564) [1.9.1146] Builder::frame_attribute
  skips evaluating the receiver expression on DataFrame.columns, silently dropping side effects and
  declared Raises exceptions `wrong-result` `found-by: neon`
- [#1568](https://github.com/Baryon-Lang/Baryon/issues/1568) [1.9.1150] gzip.open(..., "x" / "xb" /
  "xt") initializes GzipFile with _writing=True before checking Path.exists(), so __del__ -> close()
  silently overwrites the existing file after raising FILE_EXISTS `wrong-result` `crash-or-leak`
  `found-by: neon`
- [#1576](https://github.com/Baryon-Lang/Baryon/issues/1576) [1.9.1155] Parquet thrift_skip
  unchecked cur[0] += length overflows i64 in Debug (panic) and wraps cursor negative in --release,
  silently accepting corrupt metadata `wrong-result` `crash-or-leak` `found-by: neon`
- [#1577](https://github.com/Baryon-Lang/Baryon/issues/1577) [1.9.1156] Body::builtin and
  Body::record_builtin discard keyword names on built-in calls and conversions, silently swapping
  complex(imag=2.0, real=1.0) to 2.0+1.0j `wrong-result` `found-by: neon`
- [#1587](https://github.com/Baryon-Lang/Baryon/issues/1587) [1.9.1160] HDF5 writer silently clamps
  >65,535-byte object-header message and attribute sizes to u16::MAX, writing corrupt .h5 files
  `wrong-result` `found-by: neon`
- [#1589](https://github.com/Baryon-Lang/Baryon/issues/1589) [1.9.1162] Unescaped \t protocol
  delimiter in h5by and netCDF4 read/write paths allows field injection and silent
  metadata/dtype/shape corruption `wrong-result` `found-by: neon`
- [#1593](https://github.com/Baryon-Lang/Baryon/issues/1593) [1.9.1165] Body::netcdf_store omits
  self.change(variable) and returns early from place_assignment, bypassing Borrow,
  statement_exclusive, and prange write safety `wrong-result` `found-by: neon`
- [#1620](https://github.com/Baryon-Lang/Baryon/issues/1620) [1.9.468] Array slice store computes
  target bounds before its value (a[i():j()] = v()) `wrong-result` `found-by: claude`
- [#1621](https://github.com/Baryon-Lang/Baryon/issues/1621) [1.9.469] for target writing an element
  of a shared Fixed array in a prange body loses every write `wrong-result` `found-by: claude`
- [#1625](https://github.com/Baryon-Lang/Baryon/issues/1625) [1.9.471] Array fusion drops the panic
  of math.floor/ceil/trunc nested in a float call `wrong-result` `found-by: claude`
- [#1626](https://github.com/Baryon-Lang/Baryon/issues/1626) [1.9.472] Integer part of a float array
  expression is computed as floats (half + (big - k)) `wrong-result` `found-by: claude`
- [#1628](https://github.com/Baryon-Lang/Baryon/issues/1628) [1.9.474] Hex, octal or binary literal
  used as a complex number is 0 (z + 0x10) `wrong-result` `found-by: claude`
- [#1629](https://github.com/Baryon-Lang/Baryon/issues/1629) [1.9.475] Number literal in generic
  code is cut to the instance's integer type without a check (u8: value + 300 gives 45)
  `wrong-result` `found-by: claude`
- [#1631](https://github.com/Baryon-Lang/Baryon/issues/1631) [1.9.477] An f32 in an f-string, and
  the parts of a complex64, are not written as print writes an f32 `wrong-result` `found-by: claude`
- [#1632](https://github.com/Baryon-Lang/Baryon/issues/1632) [1.9.478] In a built-in's call, a later
  argument's call runs before an earlier argument panics `wrong-result` `found-by: claude`
- [#1641](https://github.com/Baryon-Lang/Baryon/issues/1641) [1.9.479] A later argument's call still
  runs before an earlier argument's overflow, negative exponent or array panic in a built-in's call
  `wrong-result` `found-by: claude`

#### Crashes, hangs and leaks (14)

- [#1308](https://github.com/Baryon-Lang/Baryon/issues/1308) [1.9.855] User iterator for loop leaks
  yielded owned values when target assignment or tuple unpacking raises `crash-or-leak`
  `found-by: neon`
- [#1313](https://github.com/Baryon-Lang/Baryon/issues/1313) [1.9.860] LLVM IR %c{index} register vs
  c{next_block} basic-block label collision aborts clang on valid prange and match programs
  `crash-or-leak` `found-by: neon`
- [#1387](https://github.com/Baryon-Lang/Baryon/issues/1387) [1.9.1014] Checker
  fixed_constant_indices and lowering negative_literal disagree on negative
  Final/constant-expression indices (v[NEG], v[1-2]), panicking at runtime on safe code (post-#1347)
  and corrupting memory on .unchecked[NEG] `crash-or-leak` `found-by: neon`
- [#1406](https://github.com/Baryon-Lang/Baryon/issues/1406) [1.9.1025] prange(n) with n <= 0
  triggers Valgrind DRD invalid mutex/condvar destroy errors under --features race-check
  `crash-or-leak` `found-by: neon`
- [#1407](https://github.com/Baryon-Lang/Baryon/issues/1407) [1.9.1026] print and
  sys.stdout/sys.stderr inside prange fail Helgrind and DRD with race errors under --features
  race-check `crash-or-leak` `found-by: neon`
- [#1428](https://github.com/Baryon-Lang/Baryon/issues/1428) [1.9.1033] LLVM backend SSA %c{index}
  collides with fresh_block() basic block label c{next_block} ('%c1'/'%c2' is not a basic block
  clang ICE) `crash-or-leak` `found-by: neon`
- [#1456](https://github.com/Baryon-Lang/Baryon/issues/1456) [1.9.1056] Checker assigns_self in
  destructors.rs omits SyntaxKind::With, allowing with ... as self: inside __del__ to cause
  unbounded recursion and stack-overflow SIGSEGV (#822 bypass) `crash-or-leak` `found-by: neon`
- [#1566](https://github.com/Baryon-Lang/Baryon/issues/1566) [1.9.1148]
  driver::compile::queries::shown formats Optional(Union) without parentheses, colliding with flat
  Union([..., None]) as the same LLVM symbol and crashing Clang with invalid redefinition
  `crash-or-leak` `found-by: neon`
- [#1569](https://github.com/Baryon-Lang/Baryon/issues/1569) [1.9.1151] Builder::file_method wraps
  self.borrow in Operand::Move for File.close() instead of calling self.operand, bypassing
  unwrapped_field and leaking sibling fields on narrowed Optional[Struct] `crash-or-leak`
  `found-by: neon`
- [#1572](https://github.com/Baryon-Lang/Baryon/issues/1572) [1.9.1153] Body::borrowed_subject
  ignores prange read-only outer locals, causing match captures inside prange to pass baryon check
  and abort baryon build with internal compiler bug `crash-or-leak` `found-by: neon`
- [#1581](https://github.com/Baryon-Lang/Baryon/issues/1581) [1.9.1157] Parquet thrift_skip MAP
  branch (kind == 11) fails to advance cursor on boolean key/value kinds (1 or 2), causing infinite
  CPU hang on 23-byte files `crash-or-leak` `found-by: neon`
- [#1585](https://github.com/Baryon-Lang/Baryon/issues/1585) [1.9.1159] destructors.rs shape() and
  assigns_self() hardcode "self", letting def __del__(me: InOut[Self]): me = ... bypass #822/#1456
  and stack-overflow (SIGSEGV) `crash-or-leak` `found-by: neon`
- [#1630](https://github.com/Baryon-Lang/Baryon/issues/1630) [1.9.476] In generic code, //= and %=
  by zero kill the process (SIGFPE) instead of panicking `crash-or-leak` `found-by: claude`
- [#1634](https://github.com/Baryon-Lang/Baryon/issues/1634) [1.9.1186] HDF5 v2 OHDR object header
  parser unchecked u64 addition wraps in release and panics at slice bounds across FFI (uncatchable
  SIGABRT in debug and release; leftover of #805) `crash-or-leak` `found-by: neon`

#### Compile errors and messages (3)

- [#1594](https://github.com/Baryon-Lang/Baryon/issues/1594) [1.9.1166] Body::h5by_store and
  Body::header_store type-check RHS value twice, falsely rejecting valid moves with self-referential
  "read after the move" errors `found-by: neon` `compile-error`
- [#1598](https://github.com/Baryon-Lang/Baryon/issues/1598) [1.9.1169] Body::header_get
  (fits.Header.get) and Body::attribute_function (netCDF4.setncattr) check argument twice and out of
  order (missed sibling sites of #1594 / PR #1595) `found-by: neon` `compile-error`
- [#1650](https://github.com/Baryon-Lang/Baryon/issues/1650) [1.9.481] Walking a list by reassigning
  a narrowed variable from its own field (cur = cur.next) is refused `found-by: claude`
  `compile-error`

#### Tests and tools (2)

- [#1570](https://github.com/Baryon-Lang/Baryon/issues/1570) Nightly race check found races
  `found-by: claude` `tooling`
- [#1656](https://github.com/Baryon-Lang/Baryon/issues/1656) [1.9.482] Release dry run fails: the
  clean-machine test runs observing_list without its data files `found-by: claude` `tooling`

### Known issues

Bugs known when 0.4.1 was cut and left for the next release (the chief designer, 2026-12-16 and
2026-12-17). None of them is a memory-safety bug: each is a wrong result, a crash or a compile error
that should not be one. Each is open, labelled `release: after-tag`, and is the main work of the
next patch release.

#### In code that 0.4.0 shipped (89)

Reported before 2026-12-15, and left for the next release by the chief designer's call of
2026-12-17.

- [#1211](https://github.com/Baryon-Lang/Baryon/issues/1211) [1.9.450] Type-parameter conversions to
  complex and width-only format specs on non-scalar instances stop in the backend `compile-error`
- [#1235](https://github.com/Baryon-Lang/Baryon/issues/1235) [1.9.985] print() on a 0-element Array
  with a huge non-zero axis aborts with a 32 GiB OOM `crash-or-leak`
- [#1236](https://github.com/Baryon-Lang/Baryon/issues/1236) [1.9.986] .npy 0-element huge-axis
  shapes: false INVALID_DATA rejection on (..., 0) and panic on (0, ...) copy/Array.zeros
  `crash-or-leak`
- [#1237](https://github.com/Baryon-Lang/Baryon/issues/1237) [1.9.987] DataFrame ordered_integers
  overflows high - low at [-2^62, 2^62], panicking in sort_values, groupby, drop_duplicates, and
  value_counts `crash-or-leak`
- [#1238](https://github.com/Baryon-Lang/Baryon/issues/1238) [1.9.988] Overloaded methods promoted
  through Embed[T] fail compilation with bogus ambiguity and arity errors `crash-or-leak`
- [#1241](https://github.com/Baryon-Lang/Baryon/issues/1241) [1.9.991] Zstd 8-byte
  Frame_Content_Size overflows signed i64 in zstd_tables.word / zstd_decoder.unzstd (debug panic,
  release silently accepts corrupt frames) `wrong-result`
- [#1242](https://github.com/Baryon-Lang/Baryon/issues/1242) [1.9.992] optional_containment skips
  evaluating RHS container expression when LHS is None `wrong-result`
- [#1243](https://github.com/Baryon-Lang/Baryon/issues/1243) [1.9.993] HDF5 and NetCDF-4 multi-D
  attribute shape product overflows (SIGABRT across extern "C" in debug, silent 0-element acceptance
  in --release) `wrong-result`
- [#1244](https://github.com/Baryon-Lang/Baryon/issues/1244) [1.9.994] Parquet dictionary entries *
  width overflows i64 in debug and wraps to 0 in --release (silent corrupt read or OOB panic)
  `wrong-result`
- [#1245](https://github.com/Baryon-Lang/Baryon/issues/1245) [1.9.995] HDF5 OHDR v2 size wraparound
  panics across extern "C" (SIGABRT + 56B leak in debug and --release) `crash-or-leak`
- [#1246](https://github.com/Baryon-Lang/Baryon/issues/1246) [1.9.996] DataFrame ordered_floats
  overflows scale to +inf on tiny positive spread (>4096 rows), panicking sort_values,
  drop_duplicates, groupby, value_counts, and merge `crash-or-leak`
- [#1247](https://github.com/Baryon-Lang/Baryon/issues/1247) [1.9.997] HDF5 OHDR/OCHK continuation
  (0x10) cycle causes infinite hang `crash-or-leak`
- [#1248](https://github.com/Baryon-Lang/Baryon/issues/1248) [1.9.998] HDF5 v1 B-tree TREE DAG
  causes exponential (2^32) hang from a <3 KB file `crash-or-leak`
- [#1249](https://github.com/Baryon-Lang/Baryon/issues/1249) [1.9.999] FITS image reader allocates
  directly from unvalidated NAXISk (even with GCOUNT=0/PCOUNT<0), triggering 800 GB OOM from a
  2880-byte file `crash-or-leak`
- [#1250](https://github.com/Baryon-Lang/Baryon/issues/1250) [1.9.906] NetCDF classic unvalidated
  dimension/record allocations OOM on 0-element [0, 2_000_000_000] reads and 1-row appends
  `crash-or-leak`
- [#1251](https://github.com/Baryon-Lang/Baryon/issues/1251) [1.9.907] Parquet reader allocates
  PB-scale buffers from unvalidated num_rows and dictionary entries before bounds checks
  `crash-or-leak`
- [#1253](https://github.com/Baryon-Lang/Baryon/issues/1253) [1.9.908] simd/prange Builder::count
  and laned_for i64 wraparound hangs empty ranges near i64::MIN, runs empty ranges OOB, and skips
  valid wide ranges `wrong-result`
- [#1254](https://github.com/Baryon-Lang/Baryon/issues/1254) [1.9.909] range and simd(range(...,
  step)) loop counter counter + step wraps i64 into an infinite loop `crash-or-leak`
- [#1255](https://github.com/Baryon-Lang/Baryon/issues/1255) [1.9.910] byplot raster._dash infinite
  loop and unbounded heap churn on tiny positive linewidth with dashed/dotted linestyle
  `crash-or-leak`
- [#1256](https://github.com/Baryon-Lang/Baryon/issues/1256) [1.9.911] byplot raster.circle
  unbounded polygon tessellation hangs/OOMs on huge markersize `crash-or-leak`
- [#1257](https://github.com/Baryon-Lang/Baryon/issues/1257) [1.9.912] byplot backend_agg unchecked
  floor float-to-i64 conversions panic on off-viewport (1e20) or NaN inputs `crash-or-leak`
- [#1258](https://github.com/Baryon-Lang/Baryon/issues/1258) [1.9.913] byplot ticker._floor panics
  (the value does not fit in i64) on wide data spans ([-1e308, 1e308]) `crash-or-leak`
- [#1259](https://github.com/Baryon-Lang/Baryon/issues/1259) [1.9.914] HDF5/NetCDF-4 unshuffle
  filter hangs in debug on u32::MAX parameter and silently skips unshuffling in --release
  `wrong-result`
- [#1260](https://github.com/Baryon-Lang/Baryon/issues/1260) [1.9.915] HDF5 Cursor::sized silently
  discards upper bytes when size > 8 `wrong-result`
- [#1261](https://github.com/Baryon-Lang/Baryon/issues/1261) [1.9.916] os.makedirs raises spurious
  FILE_NOT_FOUND on paths with trailing '/.' `wrong-result`
- [#1262](https://github.com/Baryon-Lang/Baryon/issues/1262) [1.9.917] optimize.minimize(...,
  method="Nelder-Mead") panics with OOB index -1 on empty x0 `crash-or-leak`
- [#1263](https://github.com/Baryon-Lang/Baryon/issues/1263) [1.9.918] integrate.solve_ivp (RK45 and
  DOP853) hangs infinitely on +-inf or NaN in t_span `crash-or-leak`
- [#1264](https://github.com/Baryon-Lang/Baryon/issues/1264) [1.9.919] HDF5 v2 BTHD/BTIN/BTLF
  exponential DAG traversal hangs from a 5.6 KB file `crash-or-leak`
- [#1265](https://github.com/Baryon-Lang/Baryon/issues/1265) [1.9.920] Parquet RLE_DICTIONARY
  bit_width == 32 panics in i32(...) when bit 31 is set `crash-or-leak`
- [#1266](https://github.com/Baryon-Lang/Baryon/issues/1266) [1.9.921] Float and complex format
  precision > u16::MAX (or <= 65535 with negative exponent in :g) panics in nounwind runtime ABI
  (SIGABRT) `crash-or-leak`
- [#1267](https://github.com/Baryon-Lang/Baryon/issues/1267) [1.9.922] Zero-padded formatting in
  format::number is O(W^2) in CPU time and transient heap allocations `crash-or-leak`
- [#1268](https://github.com/Baryon-Lang/Baryon/issues/1268) [1.9.923] subprocess.run(...,
  timeout=t) with t <= 0.0 races child.try_wait() instead of timing out deterministically
  `wrong-result`
- [#1270](https://github.com/Baryon-Lang/Baryon/issues/1270) [1.9.925] gzip.open silently skips
  leading NUL bytes before the first gzip member `wrong-result`
- [#1271](https://github.com/Baryon-Lang/Baryon/issues/1271) [1.9.926] gzip.open corrupts or rejects
  valid gzip files with FNAME, FCOMMENT, or FEXTRA headers larger than 64 KiB `wrong-result`
- [#1272](https://github.com/Baryon-Lang/Baryon/issues/1272) [1.9.927] Calling a non-scalar
  non-callable value (e.g. OdeSolution | None) skips checker diagnostics in value_calls.rs and fails
  in lowering `wrong-result`
- [#1273](https://github.com/Baryon-Lang/Baryon/issues/1273) [1.9.928] Whole-array, in-place (//=),
  and optional-array signed integer MIN // -1 silently wraps in debug builds instead of panicking
  `wrong-result`
- [#1283](https://github.com/Baryon-Lang/Baryon/issues/1283) [1.9.930] GzipTextFile and LZMATextFile
  readline()/read() return buffered lines or "" after close() instead of raising ValueError
  `wrong-result`
- [#1292](https://github.com/Baryon-Lang/Baryon/issues/1292) [1.9.936] compression.zstd: unbounded
  sequence-count/match-length loop causes OOM panic and timeout before stream bounds check
  `crash-or-leak`
- [#1293](https://github.com/Baryon-Lang/Baryon/issues/1293) [1.9.937] special (pro_cv, ob_cv): i64
  overflow panic and multi-GB array OOM/hang in spheroidal matrix sizing `crash-or-leak`
- [#1294](https://github.com/Baryon-Lang/Baryon/issues/1294) [1.9.938] special (kv, hankel1,
  hankel2): i64 overflow panic and O(nu) hang in complex Bessel scaled_ik `crash-or-leak`
- [#1295](https://github.com/Baryon-Lang/Baryon/issues/1295) [1.9.939] special.perm: infinite loop
  hang for finite integer n >= 2^53 when k < 1000 `crash-or-leak`
- [#1296](https://github.com/Baryon-Lang/Baryon/issues/1296) [1.9.940] special.zeta(s, q): unbounded
  shift loop hang for large negative non-integer q `crash-or-leak`
- [#1297](https://github.com/Baryon-Lang/Baryon/issues/1297) [1.9.941] interpolate (splev,
  make_interp_spline, UnivariateSpline, LSQUnivariateSpline): raw out-of-bounds index panics before
  documented input validation `crash-or-leak`
- [#1298](https://github.com/Baryon-Lang/Baryon/issues/1298) [1.9.942] special.betainc and
  special.betaincinv: a * b overflow produces NaN, 1M-iteration Lentz stalls, and wrong
  betaincinv(1e300, 1e300, 0.5) `wrong-result`
- [#1299](https://github.com/Baryon-Lang/Baryon/issues/1299) [1.9.943] compression.zstd: missing 128
  KiB single-block cap for sequences, RLE literals, and Huffman literals `wrong-result`
- [#1300](https://github.com/Baryon-Lang/Baryon/issues/1300) [1.9.944] compression.zstd: window size
  > 128 MiB accepted when exponent == 17 and fraction bits > 0 `wrong-result`
- [#1301](https://github.com/Baryon-Lang/Baryon/issues/1301) [1.9.945] compression.zstd: 4-stream
  Huffman literals accepts Regenerated_Size < 6 `wrong-result`
- [#1302](https://github.com/Baryon-Lang/Baryon/issues/1302) [1.9.946] zlib.decompress: negative
  bufsize silently clamped instead of rejected `wrong-result`
- [#1303](https://github.com/Baryon-Lang/Baryon/issues/1303) [1.9.947] special.mathieu_modcem2 and
  mathieu_modcem1: _second_ladder overflow returns (0.0, 0.0) and inf * 0.0 yields nan slope
  `wrong-result`
- [#1304](https://github.com/Baryon-Lang/Baryon/issues/1304) [1.9.948]
  interpolate.UnivariateSpline.derivatives (spalde): accepts x = NaN and returns finite k-th
  derivative `wrong-result`
- [#1311](https://github.com/Baryon-Lang/Baryon/issues/1311) [1.9.858] Cross-file
  Embed[GenericInner[T]] promoted method call passes nominal.file instead of item.file(self.db) to
  substitute_signature, leaving T unsubstituted `wrong-result`
- [#1315](https://github.com/Baryon-Lang/Baryon/issues/1315) [1.9.862] Unwind memory leak of
  evaluated keyword column temporaries in DataFrame.assign(...) `crash-or-leak`
- [#1316](https://github.com/Baryon-Lang/Baryon/issues/1316) [1.9.863] Array.load() panics and
  aborts (SIGABRT) on .npy headers whose 3-byte descr starts with a multi-byte UTF-8 character
  `crash-or-leak`
- [#1318](https://github.com/Baryon-Lang/Baryon/issues/1318) [1.9.865] Generic struct constructor
  inside generic function skips T -> T | None wrapping (!self.is_generic(field)), causing clang
  insertvalue type-mismatch ICE `crash-or-leak`
- [#1319](https://github.com/Baryon-Lang/Baryon/issues/1319) [1.9.866] monomorphize::trait_calls
  matches only single-element [receiver_type], dropping trait method calls that carry extra type
  arguments (e.g. Callable) `wrong-result`
- [#1321](https://github.com/Baryon-Lang/Baryon/issues/1321) [1.9.868] netcdf::reading::within_file
  unconditionally skips NetCDF-4 files, causing unbounded Vec<u64> OOM aborts (SIGABRT) even on
  0-element 2D datasets `crash-or-leak`
- [#1322](https://github.com/Baryon-Lang/Baryon/issues/1322) [1.9.869] hdf5::whole() omits
  validation for Layout::Compact, UNDEFINED contiguous, and Chunked dataset sizes (800 GB OOM panic
  and silent zero-filled reads on truncated Compact datasets) `crash-or-leak`
- [#1327](https://github.com/Baryon-Lang/Baryon/issues/1327) [1.9.874] Array.round(decimals) hangs
  indefinitely on large |decimals| (O(|decimals|) multiplication loop), overflows i64::MIN negation,
  and silently produces NaN for |decimals| > 308 `crash-or-leak`
- [#1329](https://github.com/Baryon-Lang/Baryon/issues/1329) [1.9.876] Builder::is_none
  constant-folds non-Optional expressions without evaluating them, skipping moves, __del__, side
  effects, and raise (checker-vs-lowering move desync) `wrong-result`
- [#1330](https://github.com/Baryon-Lang/Baryon/issues/1330) [1.9.877] Comparison chain starting
  with is/is not None on a struct (a is not None == b) bypasses struct-chain rejection and silently
  skips __eq__ `wrong-result`
- [#1338](https://github.com/Baryon-Lang/Baryon/issues/1338) [1.9.881] Unpacking a union member into
  Optional(Union) (T | None field, list, or dict) omits through_union and triggers clang LLVM IR
  type-mismatch ICE `crash-or-leak`
- [#1339](https://github.com/Baryon-Lang/Baryon/issues/1339) [1.9.882] Body::bind and
  Builder::assign_part omit TextArray, selection, OptionalArray, property, and frame-attribute
  target checks/stores, causing str leaks, clang ICEs, and silently discarded writes `crash-or-leak`
- [#1341](https://github.com/Baryon-Lang/Baryon/issues/1341) [1.9.884] Negative constant indexing on
  variadic pack tuples tuple[T0, *Ts] resolves against pre-monomorphization length and reads wrong
  element `wrong-result`
- [#1342](https://github.com/Baryon-Lang/Baryon/issues/1342) [1.9.885] Builder::range_walk wraps
  integer arithmetic on reversed(range(...)), running 56 spurious iterations on empty i8 ranges and
  0 on wide/u8 ranges `wrong-result`
- [#1343](https://github.com/Baryon-Lang/Baryon/issues/1343) [1.9.886] copy_element_store exempts
  dict subscript assignment d[k] = ... from changed_while_held, leaking Table (and owned key) when d
  starts empty `crash-or-leak`
- [#1345](https://github.com/Baryon-Lang/Baryon/issues/1345) [1.9.888] Non-uniform recursive generic
  struct (Node[list[T]] | None) hangs baryon build infinitely in types::recursion::holds_itself
  `crash-or-leak`
- [#1346](https://github.com/Baryon-Lang/Baryon/issues/1346) [1.9.889] InOut[T | None] specialized
  to T = None skips alloca in passing.rs but emits ptr argument in call.rs, causing clang
  undefined-value ICE `crash-or-leak`
- [#1351](https://github.com/Baryon-Lang/Baryon/issues/1351) [1.9.893] Embedding two instantiations
  of the same generic struct (Embed[Box[f64]] and Embed[Box[str]]) skips the second field in
  embed::lookup and reports false ambiguity on Record 0087 methods `wrong-result`
- [#1353](https://github.com/Baryon-Lang/Baryon/issues/1353) [1.9.895] @property methods (plain and
  Record 0087 specialized) can be called with parentheses through their class (Plain.size(p),
  Box[f64].size(b)) `wrong-result`
- [#1354](https://github.com/Baryon-Lang/Baryon/issues/1354) [1.9.896] @property on union members
  can be called as a method (u.f()) even though property access (u.f) is rejected `wrong-result`
- [#1371](https://github.com/Baryon-Lang/Baryon/issues/1371) [1.9.1001]
  Builder::return_through_exits writes return expression into held temporary before
  drop_later(held), leaking partially built containers when returning from inside a with block
  raises `crash-or-leak`
- [#1388](https://github.com/Baryon-Lang/Baryon/issues/1388) [1.9.1015] Slice or None-axis subscript
  on .unchecked (v.unchecked[0:2].copy()) fails with bogus lowering attribute error because
  subscript dispatches view() before unwrapping unchecked_base() `wrong-result`
- [#1402](https://github.com/Baryon-Lang/Baryon/issues/1402) [1.9.1021] byplot.Polygon omits
  xy.shape[1] == 2 check, panicking OOB and leaking xs buffer on --release Valgrind `crash-or-leak`
- [#1403](https://github.com/Baryon-Lang/Baryon/issues/1403) [1.9.1022] patches accepts alpha=nan
  (bypassing backend_pdf opacity >= 1.0 check) and emits invalid '/ca nan /CA nan' in PDF output
  `wrong-result`
- [#1458](https://github.com/Baryon-Lang/Baryon/issues/1458) [1.9.1058] special.factorial, comb, and
  perm with exact=True panic (the value does not fit in i64) on n >= 2^63 or inf `crash-or-leak`
- [#1459](https://github.com/Baryon-Lang/Baryon/issues/1459) [1.9.1059] integrate.quad Fourier tail
  (weight="cos"/"sin") panics (the value does not fit in i64) on |wvar| >= 2^63, inf, or NaN
  `crash-or-leak`
- [#1460](https://github.com/Baryon-Lang/Baryon/issues/1460) [1.9.1060] integrate.quad allocates
  moments(maxp1) before validating maxp1 >= 1, causing 25 * maxp1 wraparound OOB panic in --release
  and negative-length panic on maxp1 < 0 `crash-or-leak`
- [#1468](https://github.com/Baryon-Lang/Baryon/issues/1468) [1.9.1068] interpolate PPoly, BSpline,
  and UnivariateSpline derivative/antiderivative wrap -i64::MIN in --release, causing stack-overflow
  SIGSEGV or returning undifferentiated spline `crash-or-leak`
- [#1469](https://github.com/Baryon-Lang/Baryon/issues/1469) [1.9.1069] interpolate BSpline and
  make_interp_spline wrap k=i64::MAX in --release (k + 1 / n + k + 1), bypassing validation
  assertions and panicking out of bounds `crash-or-leak`
- [#1475](https://github.com/Baryon-Lang/Baryon/issues/1475) [1.9.1073] Builder::stored_values
  registers drop_later after array_from_list, leaking allocated array buffers when a nested list
  element raises in selection assignment `crash-or-leak`
- [#1477](https://github.com/Baryon-Lang/Baryon/issues/1477) [1.9.1074] Unchecked at + size integer
  overflow in netcdf::writing::add_records panics across extern "C" (SIGABRT and unwind leak in
  Debug) `crash-or-leak`
- [#1478](https://github.com/Baryon-Lang/Baryon/issues/1478) [1.9.1075] netcdf::header::Reader::take
  pre-allocates up to LARGEST_HEADER (1 GiB) from a 28-byte file before reading or checking EOF
  (SIGABRT OOM) `crash-or-leak`
- [#1479](https://github.com/Baryon-Lang/Baryon/issues/1479) [1.9.1076] zlib.decompress,
  zlib.compress, and zlib.decompressobj panic in Debug on wbits = i64::MIN (-9223372036854775808)
  due to unchecked -wbits `crash-or-leak`
- [#1482](https://github.com/Baryon-Lang/Baryon/issues/1482) [1.9.1079] Builder::axis_statistic
  allocates variances via reduce_along before evaluating ddof without drop_later, leaking heap
  buffer when ddof raises `crash-or-leak`
- [#1496](https://github.com/Baryon-Lang/Baryon/issues/1496) [1.9.1087] base64.a85encode overflows
  signed i64 in (len(text) + width - 1) // width when wrapcol is near i64::MAX `crash-or-leak`
- [#1497](https://github.com/Baryon-Lang/Baryon/issues/1497) [1.9.1088] byplot font.math_layout
  panics out of bounds on mathtext starting with $\mathdefault{ without ^{...} (e.g.
  $\mathdefault{}$) `crash-or-leak`
- [#1498](https://github.com/Baryon-Lang/Baryon/issues/1498) [1.9.1089] Function::entry and
  Function::tests omit self.slots, self.failures, and self.helpers, causing Clang undefined-value
  ICEs on unhandled errors `crash-or-leak`
- [#1499](https://github.com/Baryon-Lang/Baryon/issues/1499) [1.9.1090] lowering::frames::erase
  skips TypeKind::Union(_), leaving generic DataFrame/TextArray/OptionalArray/Quantity union members
  unerased and triggering Clang IR type-mismatch ICE `crash-or-leak`
- [#1508](https://github.com/Baryon-Lang/Baryon/issues/1508) [1.9.1094] Builder::frame_filled pushes
  copied and filled DataFrame columns into filled without drop_later, leaking column buffers when a
  dict fillna value raises `crash-or-leak`

#### In the preview features (66)

- [#1229](https://github.com/Baryon-Lang/Baryon/issues/1229) [1.9.984] overloads::given leaks
  self.typed.units across trial passes, squaring unit conversion factors inside overloaded calls
  `wrong-result`
- [#1356](https://github.com/Baryon-Lang/Baryon/issues/1356) [1.9.898] Decision 0087 missing-method
  note duplicates the same receiver type when overloaded ("defined only for Box[f64] and Box[f64]")
  `wrong-result`
- [#1357](https://github.com/Baryon-Lang/Baryon/issues/1357) [1.9.899] AltAz separation,
  position_angle, and transform_to unconditionally round-trip AltAz -> ICRS -> AltAz on the same or
  equivalent AltAz frame `wrong-result`
- [#1358](https://github.com/Baryon-Lang/Baryon/issues/1358) [1.9.459] SkyCoord.apply_space_motion
  leaves pm_ra_cosdec, pm_dec, and radial_velocity stale at the old obstime `wrong-result`
- [#1359](https://github.com/Baryon-Lang/Baryon/issues/1359) [1.9.460] SkyCoord.apply_space_motion
  treats distance = 0.0 * u.pc as no distance (0.0 sentinel collision), flipping position ~180 deg
  `wrong-result`
- [#1360](https://github.com/Baryon-Lang/Baryon/issues/1360) [1.9.461] Owned conditional argument
  with plain branches (a if cond else b) silently drops unit conversion (1000x error) `wrong-result`
- [#1361](https://github.com/Baryon-Lang/Baryon/issues/1361) [1.9.462] Final quantity constant as
  parameter default silently drops unit conversion (1000x error) `wrong-result`
- [#1362](https://github.com/Baryon-Lang/Baryon/issues/1362) [1.9.463] Quantity[Array[f64, 1], u.pc]
  | None conversion fails codegen in unit_write (whole-array operations not lowered) `crash-or-leak`
- [#1363](https://github.com/Baryon-Lang/Baryon/issues/1363) [1.9.464] SkyCoord accepts negative
  distance without raising ValueError and flips transformed positions to the antipode `wrong-result`
- [#1364](https://github.com/Baryon-Lang/Baryon/issues/1364) [1.9.465] SkyCoord silently accepts
  conflicting coordinate keywords (ra= + l=) and wrong-frame keywords, discarding earlier inputs
  `wrong-result`
- [#1379](https://github.com/Baryon-Lang/Baryon/issues/1379) [1.9.1008] Augmented assignment on a
  Quantity's .value (q.value += ... and qa.value += ...) omits unit_part_changed in Body::augmented
  and lowers to a silent no-op `wrong-result`
- [#1382](https://github.com/Baryon-Lang/Baryon/issues/1382) [1.9.1010] erfa.jd2cal panics (the
  value does not fit in i64) on NaN Julian dates instead of raising ErfaError `crash-or-leak`
- [#1383](https://github.com/Baryon-Lang/Baryon/issues/1383) [1.9.1011] Time.to_scale panics via
  assert False in astrobaryon_time_rules.with_table on ErfaError when iers_degraded_accuracy =
  "ignore" suppresses IERSRangeError `crash-or-leak`
- [#1398](https://github.com/Baryon-Lang/Baryon/issues/1398) [1.9.1017] photutils.aperture
  constructors accept +inf sizes, NaN/inf theta, and huge finite positions (1e19), panicking with
  'the value does not fit in i64' in _grid `crash-or-leak`
- [#1399](https://github.com/Baryon-Lang/Baryon/issues/1399) [1.9.1018] photutils.aperture hangs or
  overflows i64 on large aperture radius (method='center') and unbounded subpixels (O(subpixels^2))
  `crash-or-leak`
- [#1400](https://github.com/Baryon-Lang/Baryon/issues/1400) [1.9.1019] photutils.aperture
  BoundingBox.shape overflows signed i64 subtraction (Debug panic, --release negative wraparound)
  `crash-or-leak`
- [#1401](https://github.com/Baryon-Lang/Baryon/issues/1401) [1.9.1020] photutils.aperture
  BoundingBox._overlaps ignores empty images and zero-extent boxes, returning non-None masks on 0x0
  images `wrong-result`
- [#1404](https://github.com/Baryon-Lang/Baryon/issues/1404) [1.9.1023] photutils.datasets panics on
  negative shape, negative seed, and non-finite or large (1e20) Poisson mean instead of raising
  ValueError / handling PTRS `crash-or-leak`
- [#1405](https://github.com/Baryon-Lang/Baryon/issues/1405) [1.9.1024]
  photutils.datasets.make_noise_image silently accepts negative Poisson mean (-5.0 -> 0.0) and
  negative or NaN Gaussian stddev instead of raising ValueError `wrong-result`
- [#1408](https://github.com/Baryon-Lang/Baryon/issues/1408) [1.9.1027] Angle.wrap_at /
  angle_floor_division panics (the value does not fit in i64) on huge/infinite angles and NaN/inf
  wrap_angle `crash-or-leak`
- [#1409](https://github.com/Baryon-Lang/Baryon/issues/1409) [1.9.1028] Angle.to_string()
  sexagesimal formatter panics (the value does not fit in i64) on huge (>= 2^63) or infinite angles
  `crash-or-leak`
- [#1410](https://github.com/Baryon-Lang/Baryon/issues/1410) [1.9.1029] AltAz(obstime=...,
  table=...) ignores custom table on UT1 obstime and panics via assert False in at_geocentre on
  out-of-range dates `crash-or-leak`
- [#1411](https://github.com/Baryon-Lang/Baryon/issues/1411) [1.9.1030]
  Angle/Longitude/Latitude.to_string(precision=<negative>) silently acts like precision=None instead
  of raising ValueError `wrong-result`
- [#1412](https://github.com/Baryon-Lang/Baryon/issues/1412) [1.9.1031] SkyCoord keyword constructor
  conflates explicit NaN with omitted arguments (angle_given/motion_given NaN sentinel collision)
  `wrong-result`
- [#1439](https://github.com/Baryon-Lang/Baryon/issues/1439) [1.9.1041] astrobaryon.convolution
  oversample mode panics (index OOB / negative length) or silently returns all-NaN when factor <= 0
  `crash-or-leak`
- [#1440](https://github.com/Baryon-Lang/Baryon/issues/1440) [1.9.1042] astrobaryon.convolution
  kernel constructors panic on NaN/inf/huge widths (i64 overflow), negative widths, and zero
  x_size/y_size `crash-or-leak`
- [#1441](https://github.com/Baryon-Lang/Baryon/issues/1441) [1.9.1043] astrobaryon.stats.sigma_clip
  (axis=None) returns unclipped input instead of all-NaN when pass 1 clips all elements and maxiters
  != 1 `wrong-result`
- [#1442](https://github.com/Baryon-Lang/Baryon/issues/1442) [1.9.1044] astrobaryon.cosmology FLRW
  constructors panic on NaN/inf/huge Neff (i64 overflow) and hang/OOM on large finite Neff
  (range(n_nu) loop) `crash-or-leak`
- [#1445](https://github.com/Baryon-Lang/Baryon/issues/1445) [1.9.1046] spatial.KDTree negative
  radius returns matches for even Minkowski p (2.0, 4.0) instead of empty results `wrong-result`
- [#1446](https://github.com/Baryon-Lang/Baryon/issues/1446) [1.9.1047] spatial.KDTree.query
  overflows power_of(distance, p) to inf for large finite coordinates, silently dropping valid
  neighbors `wrong-result`
- [#1447](https://github.com/Baryon-Lang/Baryon/issues/1447) [1.9.1048] ndimage empty-array boundary
  padding panics out of range under mode="nearest" and mode="mirror" across filters and
  interpolation `crash-or-leak`
- [#1448](https://github.com/Baryon-Lang/Baryon/issues/1448) [1.9.1049] ndimage unchecked
  float-to-i64 conversions panic on inf/NaN/large values across gaussian_filter, map_coordinates,
  and zoom (and zoom(-1.0) silently returns empty) `crash-or-leak`
- [#1449](https://github.com/Baryon-Lang/Baryon/issues/1449) [1.9.1050] ndimage 2D uniform_filter,
  maximum_filter, minimum_filter, and grey_dilation silently return unmodified input for size <= 0
  instead of raising RuntimeError `wrong-result`
- [#1450](https://github.com/Baryon-Lang/Baryon/issues/1450) [1.9.1051] ndimage.affine_transform 1D
  diagonal shortcut divides offset by 0.0 on zero diagonal entries, silently returning cval=0.0 even
  under mode="nearest" `wrong-result`
- [#1451](https://github.com/Baryon-Lang/Baryon/issues/1451) [1.9.1052] FITS binary table reader
  unchecked i64 overflow in _data_bytes and _columns (NAXIS1 * NAXIS2 and start + row * rows)
  bypasses truncation check in --release and triggers OOM panic `crash-or-leak`
- [#1452](https://github.com/Baryon-Lang/Baryon/issues/1452) [1.9.1053] FITS binary table reader
  hangs unboundedly on tiny files with NAXIS1=0, NAXIS2=i64::MAX (_chunk_rows step=1) or huge
  NAXIS=2000000000 (_data_bytes loop) `crash-or-leak`
- [#1453](https://github.com/Baryon-Lang/Baryon/issues/1453) [1.9.1054] FITS binary table reader
  _width unchecked TFORM repeat multiply wraps to 0 in --release, silently reading wrong column data
  at offset 0 (panics in Debug) `wrong-result`
- [#1463](https://github.com/Baryon-Lang/Baryon/issues/1463) [1.9.1063]
  coordinates_dated_interpolated (#1431) fails to validate resolution, panicking (i64 overflow) on
  0.0/1e-15/inf and emitting descending support times with ~4.5" GCRS error on negative resolution
  `crash-or-leak`
- [#1464](https://github.com/Baryon-Lang/Baryon/issues/1464) [1.9.1064] coordinates_dated_times and
  coordinates_dated_interpolated (#1431) omit array length checks, silently truncating shorter
  inputs and panicking out of bounds on longer inputs `crash-or-leak`
- [#1465](https://github.com/Baryon-Lang/Baryon/issues/1465) [1.9.1065] erfa.d2tf (and
  d2dtf/a2af/a2tf) unchecked nrs multiplication overflows i64 for ndp >= 19 / <= -20 (panicking in
  Debug and wrapping silently to negative/zero in --release) `wrong-result`
- [#1466](https://github.com/Baryon-Lang/Baryon/issues/1466) [1.9.1066] erfa.d2tf (and a2af/a2tf)
  panics (the value does not fit in i64) on large, infinite, or NaN days/angle inputs
  `crash-or-leak`
- [#1467](https://github.com/Baryon-Lang/Baryon/issues/1467) [1.9.1067] erfa.cal2jd and erfa.dat
  fail to bound large positive years, panicking on i64 overflow in Debug and silently wrapping to
  bogus MJD / 37.0 in --release `wrong-result`
- [#1470](https://github.com/Baryon-Lang/Baryon/issues/1470) [1.9.1070] astrobaryon.utils.iers
  IERS_A.ut1_utc(nan, 0.0) falls through _floor into floor(nan) and panics (the value does not fit
  in i64) instead of raising IERSRangeError / returning NaN `crash-or-leak`
- [#1480](https://github.com/Baryon-Lang/Baryon/issues/1480) [1.9.1077]
  photutils.background.Background2D allocates dense (filter_size[0], filter_size[1]) float footprint
  in photutils_mesh.filtered_mesh, panicking OOM on large odd filter_size `crash-or-leak`
- [#1481](https://github.com/Baryon-Lang/Baryon/issues/1481) [1.9.1078]
  photutils.background.Background2D accepts exclude_percentile=nan, bypassing [0, 100] ValueError
  guard and keeping heavily-masked boxes `wrong-result`
- [#1487](https://github.com/Baryon-Lang/Baryon/issues/1487) [1.9.1084] astrobaryon.cosmology
  FLRW.z_at_value omits finiteness/order validation on zmin and zmax, silently returning NaN or
  ignoring zmin=nan `wrong-result`
- [#1525](https://github.com/Baryon-Lang/Baryon/issues/1525) [1.9.1107]
  optimize.minimize(method="L-BFGS-B") finite-difference packing corrupts fixed coordinate 0 when
  finite lb == ub coexists with (-inf, -inf) or (+inf, +inf) bounds `wrong-result`
- [#1526](https://github.com/Baryon-Lang/Baryon/issues/1526) [1.9.1108]
  optimize.minimize(method="L-BFGS-B") falsely reports status=0, success=True on NaN, -Inf, and +Inf
  objectives `wrong-result`
- [#1527](https://github.com/Baryon-Lang/Baryon/issues/1527) [1.9.1109]
  optimize.minimize(method="L-BFGS-B") with eps=nan and finite bounds silently substitutes ub - x as
  finite-difference step and falsely converges at x0 `wrong-result`
- [#1528](https://github.com/Baryon-Lang/Baryon/issues/1528) [1.9.1110]
  interpolate.RectBivariateSpline._validate_fit_inputs panics out of bounds on x[0] when len(bbox)
  == 4, len(x) == 0, and kx < 0 `crash-or-leak`
- [#1529](https://github.com/Baryon-Lang/Baryon/issues/1529) [1.9.1111] fits.writeto hangs
  infinitely until OOM or emits malformed TTYPE cards for column names exceeding 68 escaped bytes
  `wrong-result` `crash-or-leak`
- [#1530](https://github.com/Baryon-Lang/Baryon/issues/1530) [1.9.1112] fits.writeto omits ASCII
  validation on column names, writing non-2880-aligned corrupt FITS files rejected by AstroPy
  `wrong-result`
- [#1531](https://github.com/Baryon-Lang/Baryon/issues/1531) [1.9.1113] Unit::rebuilt rejects
  fractional powers of positive-scale composite units built from negative-scale units ((1.0 * u.mag
  / u.mmag) ** 0.5) `compile-error`
- [#1532](https://github.com/Baryon-Lang/Baryon/issues/1532) [1.9.1114] optimize.least_squares(...,
  method="trf", bounds=...) shifts initial guess outside bounds to +/-inf via make_strictly_feasible
  overflow `wrong-result`
- [#1533](https://github.com/Baryon-Lang/Baryon/issues/1533) [1.9.1115] optimize.least_squares(...,
  method="trf") _phi_and_deriv overflows denom^3 for s >= 5.65e51, stalling on well-conditioned
  finite linear problems `wrong-result`
- [#1534](https://github.com/Baryon-Lang/Baryon/issues/1534) [1.9.1116] optimize.least_squares(...,
  method="trf") unbounded delta shrinkage on mid-iteration NaN residuals injects [nan, nan] into fun
  and can falsely return success=True `wrong-result`
- [#1535](https://github.com/Baryon-Lang/Baryon/issues/1535) [1.9.1117] optimize.least_squares(...,
  method="trf") robust losses overflow/underflow f_scale^2 and z = (f/f_scale)^2 to NaN/inf, causing
  redundant SVDs, spurious SVD errors, or false success=True with cost=inf `wrong-result`
- [#1536](https://github.com/Baryon-Lang/Baryon/issues/1536) [1.9.1118] astrobaryon.convolution
  _linspace divides by zero when count == 1, returning [nan] for single-point oversampled kernels
  (x_size=1, factor=1) `wrong-result`
- [#1537](https://github.com/Baryon-Lang/Baryon/issues/1537) [1.9.1119] astrobaryon.convolution
  kernel constructors silently return NaN or zero arrays for zero stddev/width/radius (0.0) instead
  of raising `wrong-result`
- [#1538](https://github.com/Baryon-Lang/Baryon/issues/1538) [1.9.1120] astrobaryon.coordinates
  fixed-width Catalog with negative col_starts panics on slice bounds instead of raising ValueError
  `crash-or-leak`
- [#1539](https://github.com/Baryon-Lang/Baryon/issues/1539) [1.9.1121] astrobaryon.coordinates
  Catalog._cell panics (i64 overflow) on f64 name columns containing >= 2^63 or inf `crash-or-leak`
- [#1540](https://github.com/Baryon-Lang/Baryon/issues/1540) [1.9.1122] astrobaryon.coordinates
  Catalog sexagesimal parser silently carries out-of-range minutes/seconds (>=60 or <0),
  contradicting Angle and docs `wrong-result`
- [#1541](https://github.com/Baryon-Lang/Baryon/issues/1541) [1.9.1123] astrobaryon.coordinates ECSV
  catalog parser silently coerces unsupported # delimiter: values (e.g. tab) to space instead of
  raising ECSV delimiter ValueError `wrong-result`
- [#1542](https://github.com/Baryon-Lang/Baryon/issues/1542) [1.9.1124] astrobaryon.time
  Time(nan/inf, format="jd") silently accepted instead of raising ValueError, and Time(inf,
  format="jd").jd becomes nan `wrong-result`
- [#1543](https://github.com/Baryon-Lang/Baryon/issues/1543) [1.9.1125] astrobaryon.coordinates
  Angle("nan", "deg") and Angle("inf", "deg") succeed silently instead of raising ValueError
  `wrong-result`
- [#1647](https://github.com/Baryon-Lang/Baryon/issues/1647) [1.9.1194] photutils.detection
  constructors panic on empty StarFinder kernel and non-finite or out-of-i64
  DAOStarFinder/IRAFStarFinder xycoords instead of raising ValueError `crash-or-leak`

### Known limits

- [What builds today](docs/reference/status.md) lists what is not built yet.

## 0.4.0: memory safety, `optimize`, `interpolate`, Parquet and writing HDF5

Everything merged since 0.3.0, about 210 changes. The largest piece of work is not a feature: bug
hunts by Claude threads and by Neon, a Gemini agent working beside them, and differential oracle
suites against NumPy, SciPy, pandas, h5py and netCDF4 found more than a hundred bugs. Every one
known when the release was cut is fixed in it, every way to reach memory a program does not own
first, and the release waited for them (the chief designer, 2026-12-07). Beside the fixes: SciPy's
`optimize` and `interpolate`, `solve_ivp`, NumPy's names on arrays of any rank, Parquet files,
writing HDF5, and a website for the documentation. [What builds today](docs/reference/status.md)
lists what the compiler does not build yet. Please [open an
issue](https://github.com/Baryon-Lang/Baryon/issues) for anything wrong, unclear or missing, with
what `baryon --version` prints.

### Platforms and install

As in 0.3.0: Linux on x86_64 with glibc 2.35 or newer and `clang` 15 or newer, and macOS 13.5 or
newer on Apple silicon. Download `baryon-0.4.0-x86_64-unknown-linux-gnu.tar.gz` or
`baryon-0.4.0-aarch64-apple-darwin.tar.gz` as [Install Baryon](docs/guide/install.md) shows, or
build from source with `cargo`. The VS Code extension, `baryon-0.4.0.vsix`, is attached to the
release beside them.

### Memory safety

A program that passes `baryon check` must not read memory it does not own, free memory twice or
leak. These fixes close every way to break that promise the 0.4.0 hunts found. Most turn a program
that built and went wrong into a compile error that names the problem.

- Fixed: a `prange` sum or product into a variable of a type parameter gave a wrong total, since
  every thread added into the one variable at once; it now reduces as a number variable does
  (roadmap 1.9.443).
- Fixed: a memory-unsafe `match` on a value whose type holds a type parameter, such as
  `match x:` with `x: T` or `match self.top:` on a `T | None` field, was not checked to handle
  every value, and a value no case matched ran past the last case; it now needs `case _:` or a
  capture for the type parameter's part, as a number does, and a `match` that no case matches
  panics instead of running on (roadmap 1.9.437).
- Fixed: a memory-unsafe read in an error handler: an error raised inside a `with` block runs
  the block's end on its way out, and an error from that end reached the handler as if the
  block had moved nothing; also for a later `with` item that fails to enter and for the blocks
  around an end that fails (roadmap 1.9.401).
- Fixed: a memory-unsafe read in an error handler: in `xs[risky(k)] = keep(cat)` the value runs
  first, as in Python, so when the index or key fails `cat` is already moved; the checker took
  the place first and let the handler read `cat` (roadmap 1.9.402).
- Fixed: an `Owned` argument converted to a wider type, `Cat` into `Cat | None`, or chosen by a
  conditional moved where it stood among the arguments: a later argument that failed freed the
  caller's variable, and one that changed it changed a value the call no longer held. It now
  moves when the call starts, as in Python; constructors compute keyword fields in written
  order (roadmap 1.9.403).
- Fixed: a call in an index on the way to a field or another index, `hs[shrink(hs)].count`, was
  missed by the one-statement rule, so a use of the same list beside it could read freed memory
  (roadmap 1.9.404).
- Fixed: a variable moved into a list, tuple or dict display, `eat([xs])`, was missed by both
  exclusivity rules, so a use of it beside the call, `xs[0] = eat([xs])`, read freed memory; a
  field passed `Owned` beside a call that changes its owner is now refused, where it gave the
  changed value (roadmap 1.9.413 and 1.9.414).
- Fixed: a struct called through a `__call__` that changes or consumes it, `acc(7)`, was missed
  by the one-statement rule, so `acc.items[2] = acc(7)` wrote freed memory; the rule now takes
  every place the checker records as changed or moved, and `n.kids = [n]` is refused (roadmap
  1.9.415).
- Fixed: a value moved into a list passed read-only, `len_of([xs])`, could be changed by the
  call around it, `xs.append(len_of([xs]))`, and freed twice; any change to it in the same
  statement is now refused (roadmap 1.9.417).
- Fixed: a built-in method that changes its receiver, `xs.append([xs][0][1])`, could take a
  value moved out of a display of that receiver and free it twice, and `n.kids.append(n)` leaked;
  both are now refused, like `n.kids = [n]` (roadmap 1.9.418).
- Fixed: a call inside a view's arguments in an indexed place, `m.reshape(eat_text(s), 2)[0, 0]`,
  was missed by the one-statement rule, so `join(s, ...)` beside it read freed text (roadmap
  1.9.419).
- Fixed: two memory-unsafe reads in an error handler: an error from the end of a `with` block,
  an `__exit__` that raises or a file's close, was checked as if it left before the block ran,
  and an error inside a loop, or from its next value, as if only the first pass had run, so the
  handler could read a value the body had moved or freed (roadmap 1.9.391 and 1.9.392).
- Fixed: a union with `None` that a check has narrowed is refused as an `InOut` argument, as a
  narrowed `T | None` is, since the function may store `None` in it; it was accepted, and the
  next read of the variable crashed
  ([Collection types](docs/reference/collection-types.md#optional-values), roadmap 1.9.313).
- Fixed: an `InOut[T]` argument of a generic function has exactly the type `T` is fixed to, as
  any `InOut` argument has its parameter's type; a `Cat` passed where another argument fixed `T`
  to `Cat | Dog` was accepted, and the call wrote a `Dog` into it
  ([Generics](docs/reference/generics.md), roadmap 1.9.317).
- Fixed: a capture of a part that is not a copy type, from a borrowed subject, is refused
  wherever its name is used outside its `case`, as not built yet; read after the `match` it
  read a variable nothing had assigned, which crashed
  ([Structs](docs/reference/structs.md#unions-of-structs), roadmap 1.9.329).
- Fixed: a variable narrowed past `None` stays narrowed after an `InOut` call that takes the
  narrowed type, so a later call that could store `None` is refused inside loops and `try`
  blocks too; there it was allowed, and the next pass read `None` as a value, which crashed
  ([Collection types](docs/reference/collection-types.md#optional-values), roadmap 1.9.337).
- Fixed: a call through a `Callable` local or parameter converts each read-only argument to
  the parameter's type, a member to its union and a value or `None` to an optional, as a
  direct call does; it passed the argument as written, which crashed or read a value as `None`
  ([Function types](docs/reference/function-types.md#functions-as-arguments), roadmap 1.9.340).
- Fixed: a member passed where a generic function or method takes `T | None`, with `T` a union,
  goes into the union first; the callee read a wrong tag or freed memory
  ([Generics](docs/reference/generics.md), roadmap 1.9.341).
- Fixed: a `match` capture whose subject is a loop variable that borrows its element, or
  another capture, borrows its part, so moving or changing it is refused; it was moved, which
  freed the caller's memory twice. The checker now decides which captures borrow and lowering
  reads that decision ([Structs](docs/reference/structs.md#unions-of-structs), roadmap 1.9.357).
- Fixed: a borrowing capture bound to a variable of a wider type, `last: Cat | None`, is
  refused outside its case; a read after the `match` read `None` as a `Cat`, and a capture
  name with two types is reported once
  ([Structs](docs/reference/structs.md#unions-of-structs), roadmap 1.9.358 and 1.9.354).
- Fixed: a loop variable or `match` capture bound to a variable of a wider union type,
  `who: Cat | Dog` then `for who in cats:`, reads its value as that type; it was read with no
  conversion and crashed. A copy struct captured into a mixed union is stored, and the
  `T | None` forms build
  ([Values and references](docs/reference/values-and-references.md#loops-over-collections),
  roadmap 1.9.367 and 1.9.384).
- Fixed: a loop variable that borrows its element, or a `with` target whose `__exit__` takes
  it, cannot be read in a handler after an error left its block, or after a `break` or
  `continue` left a `with` block; it read a stale value or freed memory
  ([Values and references](docs/reference/values-and-references.md#loops-over-collections),
  roadmap 1.9.368).
- Changed: a `Callable` writes its parameters' modes as a `def` does,
  `Callable[[InOut[list[i64]], i64], i64]` or `Callable[[Owned[str]], i64]`, and a function fits
  only a `Callable` whose modes match. A call through it moves an `Owned` argument and checks an
  `InOut` one as a direct call does. Before, a function with an `InOut` or `Owned` parameter
  passed as a `Callable` was called as if every argument were borrowed, which could free memory
  twice or change a value through a read-only borrow; such a program is now a compile error that
  shows the mode to write ([decision 0077](docs/decisions/0077-callable-modes.md), roadmap
  1.9.158).
- A slice passed as an `InOut` argument no longer leaks its copy when a later argument
  of the same call raises, as in `bump(x[1:20], fail(1))`. Found by the 0.4.0 bug scan
  ([Slices](docs/reference/values-and-references.md#slices), roadmap 1.9.142).
- An error that ends `main` is freed after it is printed. Its heap payload, such as an
  `OSError`'s text, was lost at the exit. Found by Neon's bug scan
  ([Errors](docs/reference/errors.md), roadmap 1.9.194).
- `__del__` runs for a value whose field was stored in the same function and which is
  dropped where it is only maybe alive, such as a `log` renamed with `log.name = ...` and then
  handed off on one branch only. Its fields were freed but `__del__` was skipped
  ([Values and references](docs/reference/values-and-references.md), roadmap 1.9.172).
- A function that changes a read-only parameter of a `Copy` struct type, such as
  `p.x -= 1` on `p: Pt`, changes its own copy. It changed the caller's value in a debug build,
  and a release build could read a loop's condition once and never end. The parameter is now
  copied on entry when the function changes it; one only read is still passed by pointer
  ([Values and references](docs/reference/values-and-references.md), roadmap 1.9.161).
- A `prange` loop that reuses a name an earlier `prange` loop assigned, such as a
  second `for i in prange(n):`, runs its body. The second loop's body was left unreachable:
  it crashed in a debug build and did nothing in a release build. Assigning such a name in
  the later loop, `x = 2` then `x = 3`, no longer stops the build as a write to a shared
  variable. Found by Neon's bug scan
  ([Parallel loops](docs/reference/parallel-loops.md), roadmap 1.9.138).
- A value moved inside a `while` body, `while i < 2: eat(s)`, is moved for the next
  pass, the loop's condition and the code after the loop, as in a `for` body, so reading it
  again is a compile error instead of a use of freed memory or a second `__del__`. Found by
  the 0.4.0 bug scan
  ([Moves](docs/reference/values-and-references.md#moves), roadmap 1.9.120).
- A value half built when a call inside it raises is dropped, `__del__` included. A
  dict or list display, a comprehension, a tuple, a nested array literal, a `return` of one,
  and a value bound for a variable, element or default argument leaked what was already built
  and skipped its `__del__`. Found by Neon's bug scan
  ([`__del__`](docs/reference/values-and-references.md#code-that-runs-when-a-value-is-dropped-__del__),
  roadmap 1.9.108).
- Fixed two ways a view could reach memory it does not own, both found by Neon's bug scan:
  `a.reshape(4, 2**62 + 1)`, whose lengths' product wraps round to 4, now panics instead of
  reading past the array, in a release build too; and a view now overlaps its array in the
  exclusivity check, so `f(a, a.reshape(4))` with an `InOut` first parameter, or a loop over
  `a.reshape(4)` that replaces `a`, is a compile error instead of a read of freed memory
  ([The exclusivity check](docs/reference/values-and-references.md#the-exclusivity-check),
  roadmap 1.9.92).
- A loop over `enumerate(xs)`, `zip(xs, ys)` or `reversed(xs)` borrows `xs` as
  `for x in xs:` does, so a body that replaces `xs` is the same compile error instead of a
  loop that reads a freed or shorter buffer. Found by the 0.4.0 bug scan
  ([Loops over collections](docs/reference/values-and-references.md#loops-over-collections),
  roadmap 1.9.98).
- `Array.zeros`, `Array.ones` and `Array.fill` with two negative lengths, such as
  `(-2, -4)`, whose product is positive, built an array with negative lengths over memory that
  was never written; they now panic with `array length -2 is negative`, as one negative length
  does. Found by the 0.4.0 bug scan ([Creating arrays](docs/reference/arrays.md#creating-arrays),
  roadmap 1.9.99).
- `df.price` and `df["price"]` are one place in the exclusivity check and a loop's
  borrow, so passing both to a call that changes one, or replacing a column through one
  spelling while a loop goes over the other, is a compile error instead of a read of freed
  memory. Found by Neon's bug scan
  ([The exclusivity check](docs/reference/values-and-references.md#the-exclusivity-check),
  roadmap 1.9.109).
- Fixed three ways a moved value could be read, all found by Neon's bug scan, now compile
  errors: in an `except`, or after the `try`, when the body moved it before the call that
  failed; in a loop's next pass when an assignment under an `if`, or one a `continue` skips,
  left it moved (and after a loop, when a `break` left it moved); and in a later `case` when a
  false `match` guard moved it ([Moves](docs/reference/values-and-references.md#moves),
  roadmap 1.9.110 and 1.9.115).
- Fixed five ways a `prange` body could race, all found by the 0.4.0 bug scan, now compile
  errors: writing a shared dict, even at `d[i]`; writing through a view such as `a.T[i, :]`;
  `+=` into text, a whole array or a struct field, which is not a reduction (reduce into a local
  number and assign it after the loop); `f[[j, k]] += x` into an `accumulate=` array; and
  assigning the loop variable in the body
  ([Parallel loops](docs/reference/parallel-loops.md#what-a-prange-body-may-do), roadmap 1.9.100
  to 1.9.104).
- A generic function bounded by `VectorSpace` no longer frees an `Array` twice when it adds,
  scales or negates one, and no longer frees the caller's array that it only read.
- A statement may no longer use a variable next to a call in it that changes or moves that
  variable, as in `a[5] + f64(shrink(a))`, `xs[0] = push(xs)` or `xs[2] = xs.pop()`: the use
  could read or write past the end of a value the call replaced, so it is a compile error
  that asks for one part in a statement of its own. Two calls that each change the variable,
  such as `generator.uniform() + generator.uniform()`, stay legal and run left to right
  ([One statement, one change](docs/reference/values-and-references.md#one-statement-one-change),
  decision 0075, roadmap 1.9.96 and 1.9.97).
- A conditional argument, `a if c else b`, is checked branch by branch against the call's
  other arguments, so `take_two(a, a if c else b)` is the compile error `take_two(a, a)` is;
  before, it freed `a` twice (roadmap 1.9.111).
- A value a call moves cannot be moved again by a call in a later argument of the same call:
  `two(s, eats(s))` is a compile error; before, it freed `s` twice (roadmap 1.9.121).
- Moving one field out of an optional variable narrowed to its value, as in
  `if ob is not None: lb = ob.label`, frees the struct's other fields; before, they leaked
  (roadmap 1.9.105).
- `fillna` with text, `names.fillna(f"?{n}")` or `df.fillna(s)`, no longer leaks the text,
  and a variable passed to it can still be read after (roadmap 1.9.135).
- `a.unchecked[i]` is the element `a[i]` to the exclusivity and parallel-loop checks:
  `f(v[0], v.unchecked[0])` with an `InOut` parameter is now a compile error, where release
  builds miscompiled it; `.unchecked` on a list is a compile error naming the type, where it
  freed a string twice or failed with an internal message (roadmap 1.9.143 and 1.9.144).
- The file of `with open(...) as f:` is held by its block: closing, moving or assigning `f`
  in the block, or using it after, is a compile error; before, it freed the file twice or wrote
  through freed memory (roadmap 1.9.190).
- A bare `raise` after the `except` block moved its error, or a field of it, is the compile
  error `raise e` gets; before, the caller's handler read freed memory. A bare `raise` after the
  block assigns its error's name a new value is a compile error too, where it raised the new
  value (roadmap 1.9.147).
- A field reached through an embedded struct, `o.items` with `inner: Embed[Inner]`, is the same
  place as `o.inner.items` to every check, so `grow(o.inner, o.items[4])` is a compile error
  where it read freed memory (roadmap 1.9.148).
- A class declared `Copy` may hold only copy types: a `str`, list or array field is a compile
  error at the field, where it was freed twice. A type parameter is a copy type only when bounded
  by `Copy`, `Number` or `Float`, so `[T: Copy]` is needed for an `Array[T, 1]` (roadmap 1.9.149
  and 1.9.150).
- A `with` block whose manager has no `as` name and a borrowed `__exit__` that can raise runs
  once and calls `__exit__`; before, it ran the block and overflowed the stack, and two such
  managers read uninitialised memory. The manager is dropped when `__exit__` raises too
  (roadmap 1.9.160).
- `break` or `continue` out of an `except E:` clause with no name frees the error it
  caught; each such exit leaked it (roadmap 1.9.170).
- Changed: `self = ...` inside `__del__` is a compile error, "`__del__` cannot assign `self` a
  new value". Dropping the old value ran `__del__` again until the stack overflowed (card 104,
  [decision 0063](docs/decisions/0063-drop-hooks.md), roadmap 1.9.153).
- A value of `tuple[*Ts]`, such as the `args` of a generic callback runner, moves as
  an unbounded `T` does. It counted as a copy, so a function that returned, kept or passed on
  its `args` twice built and freed the same string twice (roadmap 1.9.247).

### New in the language

- A struct can define `__init__`, as a Python class does: `Line(x0, y0, x1, y1)` runs it, and it
  sets each field through `self`. Every field must be set on every path, and `self` is used only
  through its fields until `__init__` ends, so a half-built struct is never seen
  ([`__init__`](docs/reference/structs.md#__init__), decision 0068). A generic struct's
  `__init__` finds the class's type arguments from its arguments, `Grid(xs)`, or takes them
  written, `Grid[f64]([])`.
- `math.isnan`, `isinf` and `isfinite` of a value whose type is a `T: Float` parameter build at
  `f32`; the `f32` instance failed to compile.
- A function generic over a `VectorSpace` state reads it by position: `len(y)` is its number of
  elements and `y[i]` element `i`, an `f64`, so one function weighs every element of an `f64`,
  a `Fixed` vector or an `Array`. An `f64` has length 1. Elements are only read
  ([Generics](docs/reference/generics.md#traits)).
- A generic function can call `.copy()` on a value of its type parameter: `xs[-1].copy()` in
  `def last[T](xs: list[T]) -> T`. It copies numbers, `bool`s, `str`s, lists and arrays of
  those, and structs with their own `copy`. A call that makes `T` a type with no copy, such as
  a tuple, is an error at that call naming the type
  ([Generics](docs/reference/generics.md#generics)).
- A standard-library module that defines two generic overloads of one name is an error where
  the second is defined, as decision 0067 says; before, each call of the name failed instead.
- A call of an overloaded function whose argument has an error of its own, such as an
  undefined name, reports that error alone, with no "ambiguous call" error after it.
- Leaving out a defaulted argument of a type parameter's type, `scaled(2.0)` for
  `def scaled[T: Number](x: T, k: T = T(1))`, no longer makes `T` the empty tuple and reports
  `x` as the wrong type.
- A generic function or generic `__init__` builds a call that leaves out a default of a type
  parameter's type, when the default is a number literal or `T(literal)`: `scaled(2.0)` for
  `def scaled[T: Number](x: T, k: T = T(1))` passes `k` as `1.0`.
- `s += v`, `-=` and `*=` work on a value whose type is a `Number` type parameter, as they did
  for `Float`; they stopped in the compiler before.
- A loop keeps a `None` check that nothing in it undoes: after `if x is not None:`,
  `for i in range(len(x)): x[i]` checks clean. Before, reading `x` as a call's argument or a
  list's item anywhere in the loop counted as assigning it.
- The note on a moved tuple or `T | None` value suggests a copy that compiles, such as
  `(t[0].copy(), t[1])` or `o.copy() if o is not None else None`. It suggested `t.copy()`,
  which tuples do not have yet.
- Options written as a literal now pick an overload of the library function, the same way for
  every function: `solve_ivp`'s `method=`, `quad`'s `weight=` and the text modes of
  `gzip.open` and `lzma.open`. An unknown literal, such as `method="RK54"`, is an error that
  lists the values. `quad`'s `weight=`, `wvar=`, `maxp1=` and `limlst=` are keyword-only, as
  every call so far wrote them
  ([Overloaded library functions](docs/reference/overloads.md),
  decision 0067, roadmap 1.7.19).
- Changed: `==` and `!=` on a value that may be `None` mean what Python's do: equal when both
  hold equal values or both are `None` (card 103). The build failed on them before
  ([Optional values](docs/reference/collection-types.md), roadmap 1.9.151).

### Arrays and NumBaryon

- The array and numerics layer has a name, NumBaryon: built-in arrays plus the `math`, `random`,
  `stats`, `linalg` and `fft` modules. It is a name for the documentation, not a package, so no
  program changes ([Arrays](docs/reference/arrays.md#numbaryon)).
- `a.T` and `a.reshape(n, m)` are views of the array, as in NumPy: they copy nothing, and
  writing through one changes `a`, so `a.T @ a` and `flat.reshape(2, 3)[1, :] = 0.0` work as
  NumPy's do. Like a slice, a view is kept in a name only as a copy, `a.T.copy()`. Lengths that
  do not hold the array's elements panic. `reshape` of a slice or a parameter, and a length of
  `-1`, are not built yet
  ([Transpose and reshape](docs/reference/arrays.md#transpose-and-reshape), decision 0074,
  roadmap 1.14.8).
- Array reductions take NumPy's `keepdims=True`: `a.sum(axis=1, keepdims=True)` keeps the
  reduced axis with length 1, so the result broadcasts against the array it came from, as in
  `counts / counts.sum(axis=1, keepdims=True)`. `sum`, `min`, `max`, `mean`, `var` and `std` of
  an `Array` take it, along an axis or over the whole array, with NumPy's bits. `keepdims` is
  written `True` or `False`; on a `Fixed` array `True` is not built yet
  ([Keeping the reduced axis](docs/reference/array-methods.md#keeping-the-reduced-axis),
  roadmap 1.14.19).
- Array reductions take NumPy's tuple of axes: `images.mean(axis=(0, 1))` reduces along both
  axes together. `sum`, `min`, `max`, `mean`, `var` and `std` take one, on an `Array` or a
  `Fixed` array, and a float sum adds in NumPy's order, so it has NumPy's bits. The tuple is
  written out in the call
  ([Several axes at once](docs/reference/array-methods.md#several-axes-at-once), roadmap
  1.14.19).
- The `math` functions take arrays under their own names, as NumPy's do: `sin(a)`,
  `sqrt(a)`, `floor(a)` and `isnan(a)` apply to each element of an array of any rank,
  `hypot(a, b)`, `atan2`, `pow`, `copysign`, `fmod` and `log(x, base)` broadcast their
  arguments as `+` does, and `abs(a)` works on arrays of floats. A call is part of the
  expression it is in, so `2.0 * sin(a) + 1.0` runs as one loop with no array built for
  `sin(a)`. `fma` of arrays and `abs` of integer arrays are not built yet
  ([On arrays](docs/reference/array-functions.md#on-arrays), decision 0073, roadmap 1.14.13).
- The elements a mask or positions choose can be given an array, `a[mask] = values`, and
  changed in place, `a[mask] += 1.0` and `a[positions] *= b`, on rank-1 arrays, as in NumPy:
  a position that repeats is changed once
  ([Choosing elements](docs/reference/array-arithmetic.md#choosing-elements), roadmap
  1.14.11).
- `Array.concatenate([a, b, …])` joins rank-1 arrays end to end and `Array.stack([a, b, …])`
  makes them the rows of a matrix, as NumPy's `concatenate` and `stack` do. The arrays are
  only read, so each can be used afterwards
  ([Joining arrays](docs/reference/array-ranges.md#joining-arrays), roadmap 1.14.9).
- Rank-1 arrays gain `a.argmax()`, `a.argmin()`, `a.cumsum()`, `a.cumprod()` and
  `Array.diff(a)`, NumPy's names with NumPy's results: the first position on ties, a NaN
  taken as NumPy takes it, and running sums added from the left
  ([Positions and running totals](docs/reference/array-methods.md#positions-and-running-totals),
  roadmap 1.14.9).
- Arrays gain three of NumPy's most used names: `Array.arange(start, stop, step)` and
  `Array.linspace(start, stop, num, endpoint=)`, with NumPy's results bit for bit, and
  `a.astype(dtype)`, which converts every element to another number type. A value the new
  type cannot hold panics, where NumPy wraps it
  ([Evenly spaced numbers](docs/reference/array-ranges.md#evenly-spaced-numbers),
  [Converting elements](docs/reference/array-ranges.md#converting-elements), roadmap 1.14.7).
- `Array.frombuffer(data, dtype, count=, offset=)` reads bytes held in an `Array[u8, 1]` as an
  array of numbers, and `a.tobytes()` gives an array's elements as bytes, with NumPy's names.
  Both copy, where NumPy's `frombuffer` gives a view
  ([Bytes as numbers](docs/reference/array-functions.md#bytes-as-numbers)).
- `Array([[1.0, 2.0], [3.0, 4.0]])` builds an array of rank 2 or more from nested lists
  written out, as `np.array` does: the rank is the depth of the nesting and the shape is read
  from the lists. A ragged literal is a compile error.
- `Array(rows)` builds an array of rank 2 or more from a list of lists held in a variable, and
  a held list may sit inside a literal, `Array([row, [3.0, 4.0]])`. A ragged held list panics
  where NumPy raises `ValueError`; an empty `rows` gives shape `(0, 0)` where NumPy gives
  `(0,)`.
- Arrays have NumPy's `a.clip(lo, hi)` and `a.round(decimals)`, of any rank, and
  `a.nonzero()` of rank-1 arrays, with NumPy's results bit for bit.
- `Array.concatenate` and `Array.stack` join arrays of any rank, along NumPy's `axis=`:
  `Array.concatenate([a, b], axis=1)` puts matrices side by side and
  `Array.stack([a, b], axis=1)` makes rank-1 arrays the columns of a matrix.
- A mask or positions choose from arrays of rank 2 and more, as in NumPy: `m[m > 0.0]` is the
  elements where the mask is `True`, in row-major order, and `m[[2, 0]]` or a rank-1 mask
  chooses whole rows.
- `abs(a)` takes arrays of whole numbers too, as NumPy's `np.abs` does. The most negative value
  of a signed type panics with `integer overflow`, as `abs` of that one number does.
- Assigning through a mask or positions works on arrays of rank 2 and more too, by the rank-1
  rules: `m[m < 0.0] = 0.0`, `m[mask] = values`, `m[rows] = rows_values` and `m[mask] += x`.
- An array assigned to rows chosen from a matrix broadcasts over them, as in NumPy:
  `m[[0, 2]] = row` writes one rank-1 `row` into both rows.
- `a.prod()` and `a.prod(axis=k)`, with `keepdims=True`, multiply an array's elements as
  NumPy's `prod` does, with its bits for floats.
- A `list` can be stored into the elements or rows a mask or positions choose,
  `a[mask] = [1.0, 2.0]`, and `a[mask] **= 2.0` raises each chosen element, as in NumPy.
- `a.clip(None, hi)`, `a.clip(lo)` and `a.clip(min=lo, max=hi)` clip on one side or by name,
  as NumPy's `clip` does.
- `a.nonzero()` takes arrays of any rank and gives one array of positions for each dimension,
  as NumPy's does.
- `x in a` and `x not in a` ask whether any element of an array equals `x`, as in NumPy.
- A mask or positions taken from the array they store into, `idx[idx] = 2` or `a[a] += 10`,
  are read before anything is written, as in NumPy; before, the store overwrote them.
- `clip` with one bound gives the bound on a tie between `0.0` and `-0.0`, as NumPy does.
- Documented: a float sum has `numpy.sum`'s bits for an array in its own memory order and
  along one axis; a sum along several axes with a kept axis of length 1, the whole sum of a
  transposed view and a large reversed view match NumPy to rounding only
  ([Array methods](docs/reference/array-methods.md#the-order-sum-adds-in), roadmap 1.9.216).

### Numerical libraries

- Added: [Where the special functions are accurate](docs/reference/special-ranges.md), each
  `special` function's stated range of orders and arguments and what it gives outside, the
  0.4.0 gate for the module (roadmap 3.18.30).
- A new `optimize` module starts SciPy's `scipy.optimize`: the root finders `brentq`, `brenth`,
  `ridder` and `bisect`, with SciPy's calls, `full_output=True` and `RootResults`, giving
  SciPy's root to the last bit after the same number of steps. A bracket whose ends have the
  same sign raises `ValueError`, and running out of iterations raises the new built-in
  `RuntimeError`, with SciPy's messages
  ([Root finding](docs/reference/optimize.md), decision 0071, roadmap 3.20.1).
- `optimize.curve_fit` fits a model to data by Levenberg-Marquardt, MINPACK's `lmdif` as SciPy
  runs it, giving SciPy's parameters to the last bit and their covariance. The model takes its
  parameters as one array, `f(x, p)`, so `p0` is required
  ([Root finding and curve fitting](docs/reference/optimize.md#fitting-curves), decision 0071,
  roadmap 3.20.2).
- `optimize.newton` finds a root from a starting point by the secant method, Newton's method
  with `fprime=`, or Halley's method with `fprime=` and `fprime2=`, giving SciPy's root to the
  last bit. The three are overloads told apart by those required keywords, a new rule for
  library overloads, and a call no overload fits now lists each overload's whole signature on
  one line ([Root finding and curve fitting](docs/reference/optimize.md), decision 0067
  amended for card 86, roadmap 3.20.1).
- `optimize.least_squares` with `method="lm"` fits residuals by MINPACK's `lmder` with SciPy's
  two-point Jacobian, giving SciPy's parameters, cost and call count to the last bit, in a
  `LeastSquaresResult` with SciPy's fields. SciPy's default `"trf"` is not built, so the method
  must be written out. A literal that a library function without overloads does not list, such
  as `curve_fit(..., method="trf")`, is now a compile error too, as it is for overloaded names
  ([Least squares](docs/reference/optimize.md#least-squares), decision 0071, roadmap 3.20.2).
- `optimize.minimize` with `method="Nelder-Mead"` finds the minimum of a function of several
  variables by the simplex method, with SciPy's options as keyword arguments, giving SciPy's
  result to the last bit in a `MinimizeResult`
  ([Minimizing a function of several variables](docs/reference/optimize.md#minimizing-a-function-of-several-variables),
  decision 0071, roadmap 3.20.3).
- `optimize.minimize_scalar` finds the minimum of a function of one variable by Brent's
  method, the golden-section search or the bounded method, from SciPy's bracket walk, two or
  three points, or `bounds`, giving SciPy's result to the last bit in a `MinimizeScalarResult`.
  A positional argument no longer fits an overload's keyword-only parameter, which made
  `minimize_scalar(f, [0.0, 1.0])` ambiguous
  ([Minimizing a function of one variable](docs/reference/optimize.md#minimizing-a-function-of-one-variable),
  decision 0071, roadmap 3.20.1).
- `optimize.root_scalar` reaches every built root finder through one name, with the method
  written as a literal: `"bisect"`, `"brentq"`, `"brenth"` and `"ridder"` with `bracket=`, and
  `"secant"`, `"newton"` and `"halley"` with `x0=`. `"newton"` without `fprime` finds the
  derivative by SciPy's two-point differences. Each gives SciPy's `RootResults` to the last bit
  ([Root finding and curve fitting](docs/reference/optimize.md#one-entry-for-every-method),
  decision 0071, roadmap 3.20.1).
- The `special` helpers `expit`, `log_expit`, `logit`, `xlogy`, `xlog1py`, `entr`, `rel_entr`,
  `kl_div` and `binom` take `f64` arrays and broadcast, as SciPy's do, through the library's new
  `@elementwise` mark ([Everyday
  helpers](docs/reference/special-integrals-and-polynomials.md#everyday-helpers), roadmap 3.18.13).
- `special`'s Bessel functions take a complex argument, as SciPy's do: `jv`, `yv`, `iv`, `kv` and
  the scaled `jve`, `yve`, `ive` and `kve` of a `complex128` are overloads of the real ones
  (decision 0067), and `hankel1`, `hankel2`, `hankel1e` and `hankel2e` are new. Against mpmath the
  worst error is 4 ULP, where SciPy's is 21 ([Bessel functions of complex
  argument](docs/reference/special-bessel-functions.md#bessel-functions-of-complex-argument),
  roadmap 3.18.6).
- The `interpolate` module starts, with SciPy's names: `CubicSpline(x, y, bc_type=...)` with
  `"not-a-knot"`, `"clamped"`, `"natural"` and `"periodic"`, `PchipInterpolator`,
  `Akima1DInterpolator` with `"akima"` and `"makima"`, and `PPoly(c, x)`, each called on
  one number, with `derivative`, `antiderivative` and `integrate`, all with SciPy's bits
  ([Interpolation](docs/reference/interpolation.md), decision 0069)
- `interpolate` gains `BSpline(t, c, k)`, a spline held as B-spline coefficients and evaluated
  by de Boor's recursion, and `make_interp_spline(x, y, k)`, the B-spline of any degree through
  given points, with `bc_type` `"not-a-knot"`, `"clamped"`, `"natural"` and `"periodic"` or
  given knots. Calls, derivatives, antiderivatives, integrals and coefficients have SciPy's
  bits, except a periodic spline's last bit or two
  ([`BSpline`](docs/reference/interpolation.md#bspline))
- `interpolate` fits splines to noisy data: `make_lsq_spline(x, y, t, k)`, the least-squares
  B-spline on given knots, by QR rotations or the normal equations, and
  `make_smoothing_spline(x, y)`, the cubic smoothing spline with `lam` chosen by generalized
  cross-validation, both with SciPy's bits
  ([`make_smoothing_spline`](docs/reference/interpolation.md#make_smoothing_spline))
- `interpolate` gains FITPACK's `splrep(x, y, w, s=..., t=...)`, Dierckx's `curfit` smoothing
  spline with as few knots as the smoothing factor `s` allows, returned as a tuple `(t, c, k)`,
  and `splev(x, tck, der, ext)`, its value or a derivative at one point. Knots, coefficients
  and values have SciPy's bits
  ([`splrep` and `splev`](docs/reference/fitpack-splines.md#splrep-and-splev))
- `quad` takes SciPy's weight functions: `weight="cos"` and `"sin"` for f(x) cos(ωx) and
  f(x) sin(ωx), to infinity too, `"cauchy"` for a principal value, and `"alg"`, `"alg-loga"`,
  `"alg-logb"` and `"alg-log"` for algebraic and logarithmic end singularities, by QUADPACK's
  QAWO, QAWF, QAWC and QAWS with SciPy's bits. The weight is a literal, so only its routine is
  compiled and `wvar` is type-checked
  ([Weight functions](docs/reference/integration.md#weight-functions), card 59)
- `interpolate` gains `UnivariateSpline(x, y, w, bbox, k, s, ext)`, the FITPACK smoothing spline
  as an object, with `InterpolatedUnivariateSpline` and `LSQUnivariateSpline`: calls with a
  derivative order and `ext`, `get_knots`, `get_coeffs`, `get_residual`, `integral` and
  `set_smoothing_factor`, all with SciPy's bits
  ([`UnivariateSpline`](docs/reference/fitpack-splines.md#univariatespline))
- The univariate spline classes gain `derivatives(x)`, every derivative at a point by FITPACK's
  `spalde`, and `roots()`, a cubic spline's zeros by `sproot`, with SciPy's bits
  ([`UnivariateSpline`](docs/reference/fitpack-splines.md#univariatespline))
- The univariate spline classes gain `derivative(n)` and `antiderivative(n)`, each a new
  `UnivariateSpline` by FITPACK's `splder` and `splantider`, with SciPy's bits; its
  `get_residual` is NaN, where SciPy gives `None`
  ([`UnivariateSpline`](docs/reference/fitpack-splines.md#univariatespline))
- `interpolate` gains `RegularGridInterpolator((x, y), values)` and `interpn`, which
  interpolate data on a 2-D grid, linearly or by the nearest point, with `bounds_error=` and
  `fill_value=`, at one point `(x, y)` a call, with SciPy's bits
  ([`RegularGridInterpolator`](docs/reference/grid-interpolation.md))
- `solve_ivp` finds events: `events=` takes one function returning each event's value, and
  `terminal=` and `direction=` lists on the call say which events stop the run and which
  crossings count. Times and states come back in `t_events` and `y_events`, located by SciPy's
  Brent's method on each step's interpolant, with RK45 and DOP853
  ([Events](docs/reference/differential-equations.md#events), card 73)
- `linalg.solve(a, b)` and `lu_solve` take a matrix `b` of several right-hand sides, as NumPy and
  SciPy do, factoring `a` once for all its columns
  ([`linalg.solve`](docs/reference/linear-algebra.md#linalgsolve)).
- `fft.fftn` and `fft.ifftn` transform an array of one to four dimensions along every axis, as
  NumPy's do ([`fft.fftn`](docs/reference/linear-algebra.md#fftfftn-and-fftifftn)).
- `linalg.eig` and `eigvals` take an `f32` matrix and give `complex64` eigenvalues and vectors,
  computed in `f32` as NumPy does for `float32`
  ([`linalg.eig`](docs/reference/linear-algebra.md#linalgeig-and-linalgeigvals)).
- `linalg.solve`, `lu_factor`, `lu_solve`, `det`, `inv`, `cholesky`, `qr`, `eigh` and
  `eigvalsh` take `complex128` matrices, with NumPy's results ([`linalg.solve`](docs/reference/linear-algebra.md#linalgsolve)).
- `integrate.solve_ivp` solves an ordinary differential equation with SciPy's default method,
  RK45, on an `f64`, `Fixed` or `Array[f64, 1]` state, with `args=`, `rtol=`, `atol=`,
  `first_step=` and `max_step=`, and with `t_eval=` for the state at chosen times. `method=` is
  chosen when compiling: an unknown name written as a literal is a compile error. It takes
  SciPy's steps and returns an `OdeResult` with SciPy's fields. `method="DOP853"` runs SciPy's
  eighth-order method for tight tolerances, with SciPy's steps too. `dense_output=True` keeps
  each step's interpolant, so `result.sol(t)` gives the state at any time. Events come later
  ([`solve_ivp`](docs/reference/differential-equations.md#solve_ivp-solving-an-ode)).

### DataFrame, files and the standard library

- `groupby` takes more of the forms pandas has: `as_index=False` and `sort=False`, `size()` and
  the other reductions as methods, a choice of columns as `df.groupby(k)[["a", "b"]].sum()`,
  `agg` with a dict or with one reduction's name, and a loop over the groups,
  `for key, group in df.groupby(k):`
  ([Sorting, grouping and joining DataFrames](docs/reference/dataframe-operations.md)).
- `DataFrame.read_csv` and `to_csv` take `sep=`, one character written out, such as `";"` or
  `"\t"`. `read_csv` takes `na_values=`, more cells to read as missing, `skiprows=`, lines to
  pass over before the header, and `nrows=`, the most rows to read, and `to_csv` takes `na_rep=`,
  the text written for a missing value, `header=False`, to write the rows alone, and `columns=`,
  the columns to write and their order
  ([CSV files](docs/reference/csv-files.md#keywords)).
- `DataFrame.read_parquet(path)` reads a Parquet file into a DataFrame, with the schema written in
  the program as for `read_csv`: columns of floats, whole numbers, `bool` and `str`, with missing
  values, from files compressed with Snappy, gzip, Zstandard or LZ4 or not at all. The reader is
  written in Baryon, so a program needs no other library. A date, a timestamp and a
  decimal stored as a whole number come back as raw numbers until Baryon has types for them: days
  since 1970-01-01 in an `i32`, the file's own count in an `i64`, and the closest `f64`. Times
  and nested columns are not read yet. The
  encodings writers choose for the format's version 2 are read too: packed
  differences, text as lengths or shared prefixes, and split byte streams
  ([Parquet files](docs/reference/parquet-files.md)).
- `df.to_parquet(path)` writes a DataFrame as a Parquet file that pandas, polars and other
  readers open with the same columns and types, compressed with Snappy. Text is written
  through a dictionary, as those libraries write it, and so are numbers that repeat. Each
  column of each row group carries its statistics, the count of missing values and the
  smallest and largest value, so a reader that filters can pass over row groups
  ([Parquet files](docs/reference/parquet-files.md#writing-a-file)).
- `read_parquet` reads a decimal stored as bytes into an `f64` field, rounded, as it reads one
  stored as a whole number. pyarrow, and pandas through it, write every decimal that way, so
  their files with decimals are now read
  ([Parquet files](docs/reference/parquet-files.md#reading-a-file)).
- `h5by` writes HDF5 files: `h5by.File(path, "w")`, `create_group`, `create_dataset` with
  `chunks=`, `shuffle=`, `fletcher32=` and `compression="gzip"`, and `attrs` set to a `str`, an
  `int`, a `float` or an array of numbers. The file matches h5py's byte for byte, but for gzip
  chunks, which Baryon's zlib deflates; it is complete after every change, and reads as it is
  written. Every write goes through the `File`, as `f["run1"].create_dataset(...)`
  ([Writing an HDF5 file](docs/reference/hdf5-files.md#writing-an-hdf5-file), decision 0052).
- `lzma.compress` writes xz data that Python's `lzma.decompress` reads. Presets 4 to 9 compress
  like preset 3 with their larger dictionary for now, so their output runs about 4% to 28% larger
  than Python's; an optimal parser to close the gap is row 3.27.12
  ([`lzma.compress`](docs/reference/lzma.md#lzmacompress)).
- `lzma.open` writes xz files: `"wb"`, `"ab"` and `"xb"`, the text modes `"wt"`, `"at"` and
  `"xt"`, and `preset=`, compressing as `lzma.compress` does; a file dropped without `close()`
  is written, as in CPython ([`lzma.open`](docs/reference/lzma.md#lzmaopen)).
- A new `base64` module has Python's `b64encode` and `b64decode`, with `altchars` and
  `validate`, and the `urlsafe_` and `standard_` pairs, on byte arrays, giving Python 3.13's
  bytes. Text that is not base64 raises `ValueError` with Python's `binascii.Error` message,
  such as `Incorrect padding` ([Base64](docs/reference/base64.md), roadmap 3.29.1). Base32,
  base32hex and base16 follow: `b32encode`, `b32decode` with `casefold` and `map01`,
  `b32hexencode`, `b32hexdecode`, `b16encode` and `b16decode` (roadmap 3.29.2), and the
  base85 family: `a85encode` and `a85decode` with their keywords, `b85encode`, `b85decode`,
  and Python 3.13's `z85encode` and `z85decode` (roadmap 3.29.3).
- `os.path.getsize(path)` gives the size of a file in bytes, as Python's does, from a `str` or a
  `Path`; a path that names nothing raises `OSError`
  ([Paths and directories](docs/reference/files-and-processes.md#paths-and-directories)).
- A `time` module for timing a program's phases: `time.perf_counter()`, `time.monotonic()` and
  `time.time()`, each an `f64` of seconds with Python's meaning ([Clocks](docs/reference/time.md)).

### Faster programs and faster builds

- `groupby` with a sum and a mean of 10 million rows takes 0.24 s, down from 0.87 s, with the same
  results bit for bit.
- Parquet files move their numbers with those two calls: reading a million rows of fifteen
  columns is 4 to 8% faster and writing them about 10%, and a NaN keeps its sign and the rest
  of its bits through `to_parquet` and back
  ([Parquet files](docs/reference/parquet-files.md#cost)).
- `read_parquet` is about 15% faster again: a million rows of fifteen columns read in 0.23 s
  with no compression and 0.26 s with Snappy, down from 0.27 s and 0.31 s. Whole numbers are
  read straight into the field's type, and a column of text is allocated once
  ([Parquet files](docs/reference/parquet-files.md#cost)).
- `read_parquet` reads only the columns the schema names, not the whole file: one `f32` column
  of a 64 MB file of fifteen columns reads in 0.011 s, down from 0.069 s, and all fifteen in
  0.21 s, down from 0.24 s ([Parquet files](docs/reference/parquet-files.md#cost)).
- gzip decoding is about 1.8 times as fast: `zlib.decompress` of a 24.7 MB gzip member takes
  0.24 s, down from 0.42 s, and `zlib.crc32` 2.4 times as fast, so a million rows of fifteen
  columns read from a gzip Parquet file in 0.47 s, down from 0.67 s
  ([compression](docs/reference/compression.md#zlibdecompress)).
- Zstandard decoding is twice as fast: `zstd.decompress` of a 24.3 MB frame takes 0.19 s,
  down from 0.38 s, so a million rows of fifteen columns read from a Zstandard Parquet file in
  0.38 s, down from 0.55 s ([compression](docs/reference/compression.md#compressionzstd)).
- `read_csv` reads a cell of a plain decimal, such as `-12.345`, with no copy. The benchmark's
  10 million rows read in 3.96 s, down from 4.74 s, with the same values bit for bit
  ([the DataFrame benchmark](bench/dataframe/README.md)).
- Reading and writing Parquet files is about a fifth faster: a million rows of fifteen columns
  read in 0.32 s where they took 0.39 s, and are written in about 0.7 s where they took
  about 0.9 s ([Parquet files](docs/reference/parquet-files.md#cost)).
- A long list literal of numbers or `bool`s builds in a fraction of the time with `--release`:
  its elements are copied from one table, not stored one by one. A literal of 100,000 floats
  took 110 s and now takes 0.13 s. A program holding a literal of 10,000 short lists went from
  260 s to 49 s, and is still slower than it should be.

### Learning Baryon and editor support

- The documentation has a website, the [Learn site](https://baryon-lang.github.io/Baryon/): every
  page of `docs/`, with a sidebar and search, opening on
  [Learn Baryon](docs/guide/learn.md), which says where each kind of reader should start. It is
  published from `main`, so it always describes the compiler `main` builds.
- Installing has its own page, [Install Baryon](docs/guide/install.md): numbered steps to copy
  and paste for macOS and for Linux, a build from source, a first program that proves the
  install, updating, removing and troubleshooting. [Coding Baryon in VS Code](docs/guide/vscode.md)
  now starts from a downloaded `baryon`: where to find the full path for **Baryon: Path**, how
  to run a program from the editor's own terminal with `baryon run .`, and what to check when
  the terminal still shows an error you have fixed (roadmap 0.8.19).
- The guide gains [Coming from NumPy](docs/guide/numpy.md): one analysis written in NumPy and
  again in Baryon with the same output, tables of NumPy's everyday calls beside Baryon's, and
  what NumPy does that Baryon does not do yet, with what to write instead. CI runs every
  program on the page (roadmap 0.8.10)
- A guide page, [Integration](docs/guide/integration.md), works through `quad`, the fixed rules
  and `solve_ivp` in physics programs, lists what changes from SciPy and times them against it:
  100 runs of `solve_ivp` take 0.019 s where SciPy takes 4.7 s, and 100,000 `quad` calls 0.15 s
  where SciPy takes 2.8 s. A test checks `quad` and `solve_ivp` against mpmath's true values.
- Each release now comes with the VS Code extension, `baryon-<version>.vsix`, attached beside the
  archives, so trying the extension no longer needs Node.js
  ([Coding Baryon in VS Code](docs/guide/vscode.md#3-install-the-extension)).
- `baryon watch --run <dir> program` runs the program it built when the output is a bare name.
- A missing runtime library is explained for a prebuilt download as well as a source build.

### Fixed

Wrong results, crashes, misleading messages and gaps against Python and its libraries, most found
by the 0.4.0 bug hunts and Neon's oracle suites.

- Fixed: `T(y)` with `y` of an unbounded type parameter passed the check and stopped in the
  backend; it is now an error unless `y`'s parameter is bound by `Number` or `Float`. A loop
  over a tuple holding a type parameter's value beside another type, `for v in (x, 1)`, said
  "bug in baryon"; it is now the mixed-types error (roadmap 1.9.448).
- Fixed: a constant tuple index past either end, `t[3]` on a tuple of three, gave backend
  messages; it is now the check error `tuple index out of range` (roadmap 1.9.442).
- Changed: fill, alignment and width, such as `f"{x:>6}"`, apply to a value of any type
  parameter, as they pad text and numbers alike; other specifications still need a numeric
  bound (roadmap 1.9.449).
- Fixed: a shift by a negative count, `x << n` or `x >> n` with `n` below zero, gave `0`; it now
  panics with `negative shift count` in every build, as Python raises `ValueError`
  (roadmap 1.9.440).
- Changed: a form not built yet for a type parameter's value, such as `abs(v)` with
  `v: T`, says in its error that it waits for checking per instance (roadmap 1.7.32), where it
  pointed at the general lowering row before.
- Fixed: unary `+` on an array, `+a`, overflowed the compiler's stack; it is `a` itself, as in
  NumPy (roadmap 1.9.447).
- Fixed: binding a plain name again from a value made from a display of it,
  `best = longest([best, name])`, `xs = merge([xs, ys])` or `a, b = swap([a, b])`, was refused
  after 1.9.417 though it is right; `best += ...`, a field or an element target stay refused
  (roadmap 1.9.422).
- Fixed: `x in xs` on a list now compares in the type both sides convert to, as `==` does, so
  `2.5 in [1, 2, 3]` is `False` where it was `True`, and `300 in` a `list[u8]` is `False` where
  it panicked; a value that can never equal an element, `"1" in [1, 2]`, is a compile error
  (roadmap 1.9.423).
- Changed: an enum member compared with a value of another type, `red == 0`, `red != None` or
  `red < Color.GREEN`, is a compile error; Python answers `False` for `==`, which hides the
  mistake (roadmap 1.9.424).
- Fixed: wrong-type uses of built-ins and operators, such as `abs("text")`, `round([1])`,
  `len(red)`, `int(p)` of a struct, `p + 1`, a loop over a number or a format specification on
  a list, are compile errors with plain words; before, they passed the checker and stopped the
  build with a message about the compiler (roadmap 1.9.425).
- Fixed: an enum member, a struct, a tuple or a dict as an index or slice bound is a compile
  error; before, it stopped the build later (roadmap 1.9.426).
- Fixed: `xs.pop(0)` on a list says that `pop` with an index is not built yet, where it stopped
  the build with a message about the compiler (roadmap 1.9.427).
- Fixed: forms not built yet stop at the check with an error that names them, where they
  stopped the build with a message about the compiler: a `range` or `zip` used as a value,
  unpacking a list into names, `in` on a tuple, `min` or `max` of a tuple, `<` on lists or
  tuples and `%` formatting of text; `copy` of a struct that is not `Copy` names itself when
  built. `<` on lists of different element kinds and `bool` of an array of numbers are errors,
  as in Python and NumPy (roadmap 1.9.425 and 1.9.428).
- Fixed: a number literal on the left of `in` on a list takes the elements' type, as with `==`:
  `0.1 in ys` for a `list[f32]` is `True`, and `3 in us` for a `list[u64]` no longer panics
  past the `i64` range (roadmap 1.9.434).
- Fixed: `in` on a list or an array compares numbers of any two types by value, as Python and
  NumPy do: a value no element's type can hold is not found, so `-1 in us` for a `list[u64]`
  and `300 in xs` for a `list[u8]` are `False`, and an `i64` sought in a `u64` array no longer
  panics (roadmap 1.9.435).
- Fixed: an index or slice bound that may be `None` is reported as a dict key is; before, it
  gave invalid IR (roadmap 1.9.438).
- Fixed: a type parameter's value used as an index, slice bound, `range` or `enumerate` count,
  shape length, `round` digits, `sep=`, `reverse=`, or looked for in a list of another type, is
  a compile error with the hint to give it the needed type; before, a `u64` past the `i64`
  range gave a wrong answer (roadmap 1.9.432).
- Fixed: `-x` of an unsigned integer, `x // -1` of a signed type's minimum and `<<` that
  shifts set bits out of a signed integer panic in a debug build and wrap in a release build,
  as `+` does; before, they wrapped in both. An unsigned `<<` still drops the bits shifted out,
  as in C, Rust and `NumPy` (roadmap 1.9.429 and 1.9.440).
- Fixed: wrong-type uses of a `Number` or `Float` type parameter's value, or of a list or tuple
  of type parameters, are compile errors as for concrete types; `round(True)` and `round(x)` of
  a `Float` type parameter build; a loop over a tuple of mixed types and `min` or `max` of a
  `str` are compile errors that say so (roadmap 1.9.430, 1.9.431 and 1.9.436).
- Fixed: `n *= xs` with a number `n` and a list `xs` is a compile error that suggests `xs * n`;
  before, it gave invalid IR (roadmap 1.9.439). `with gate([name, g.label]) as g:` checks clean,
  as an assignment does (roadmap 1.9.433).
- Fixed: a format specification on a type parameter's value is checked against the numbers its
  bound allows (roadmap 1.9.441); `t[-1]` on a tuple is its last item; a format specification
  on an enum member, and `list` of or `in` on an iterator class, say "not built yet" at the
  check (roadmap 1.9.442).
- Fixed: a type parameter's value as a `clip` bound, as the value of `a[mask] = v`, as a data
  frame's index `df[i]`, as an item of `Array.concatenate`, or as `head(n)`, `tail(n)` or
  `sort_values(ascending=)`, is a compile error with the hint to give it the needed type;
  before, a `u64` past the `i64` range clipped wrongly, other instances failed in clang or
  stopped the compiler, and the frame methods named a backend limit (roadmap 1.9.444 to
  1.9.446).
- Fixed: what the check after the eighth re-scan's fixes found worse than before them:
  `eval_gegenbauer` up to 1e-8 off near ±1 at an α from −0.5 to 0, where it now keeps 1e-14
  again; `hyp1f1` ∞ for 0 far past x − b of 2²⁴ at a b below 0, NaN again
  there as the ranges page says; `hyp2f1`
  at x = ±∞ past degree 300 with the sign of its ∞ turned over; `betainc` −1e-323 at a
  subnormal shape (roadmap 1.9.421).
- Fixed: a display given to a built-in that only reads it, `print(len(xs), len([xs, ys]))`,
  was refused beside a read of its variable, where a user function's read-only parameter was not;
  the two now follow one rule (roadmap 1.9.420).
- Fixed: `special` results the eighth pre-tag re-scan found: `eval_gegenbauer` near ±1 at an
  α from −0.5 to 0, up to 1e17 times off at degree 2,000; `hyperu` NaN or 1e-4 off at a tiny x
  with b just above 1, and up to 100% off at a tiny a with a whole b; `hyp2f1` 0 or digits lost
  at a tiny c, and +∞ for −∞ at x = 1; `betainc` and `betaincc` 2e-16 over a shape below 1e-8
  off, negative at 1e-15; `hyp1f1` up to 1e88 times off at a whole a with b below 0, and
  1.3e-9 off below x = −40 where its large-x lead is subnormal; `hyperu` 1 for 3.5e54 at a tiny
  a with a large whole b (roadmap 1.9.405 to 1.9.410, 1.9.412 and 1.9.416). The ranges page
  states the figures the re-scan measured past its own (roadmap 1.9.411).
- Fixed: `len` of a number, `bool`, `None`, struct, enum member or function is a `check` error,
  "has no length", where `build` said it was not handled yet; `case PS() as w:` with
  `PS = Pair[str]` gives `w` the type `Pair[str]` (roadmap 1.9.393 and 1.9.394).
- Fixed: `special` results the seventh pre-tag re-scan found inside their stated ranges:
  `hyperu` NaN or ∞ with b − a − 1 whole where the sum passes the `f64` range, `hyp1f1` up to
  1e94 times off at a negative whole a and 27.4 for 6e-18 at a large negative x, the odd
  Hermite polynomials 0 or 10 times off at a tiny x, and `berp` and `keip` 0 at a tiny x
  (roadmap 1.9.396 to 1.9.400). `histogram` panics with NumPy's "Too many bins for data range"
  where two edges would be equal (roadmap 1.9.395). The ranges page states the figures the
  re-scan measured past its own for `struve`, `modstruve`, `beta`, `betaln`, `hyp1f1`,
  `elliprj`, `spherical_in`, `lpmv` and `eval_gegenbauer` (roadmap 1.9.399).
- Fixed: a `range` count or a file's line bound to a loop variable declared wider, such as
  `i64 | None`, passed `check` and stopped at `build`; a `with` target declared wider is now a
  clear "not built yet" error (roadmap 1.9.390).
- Fixed: a chain of aliases in one file, `A1 = A0` and so on, is followed however long it is;
  from 17 aliases a constructor, an `except` or a class pattern through it was refused as not a
  class (roadmap 1.9.384).
- Fixed: a capture that stores its value, such as a copy type, may take a name an earlier
  `match` bound as a borrowing capture, where it was refused (roadmap 1.9.388).
- Fixed: four `match` errors that named a borrow already over or advised code that does not
  build: a capture's name reused after its `match` now names the limit, a capture used outside
  its `case`; a missed instantiation of a generic struct advises `case _:`, not
  `case Pair[str]():`; a capture of a union or an optional is not advised to `.copy()` (roadmap
  1.9.384, 1.9.387 and 1.9.389).
- Fixed: `special` at tiny arguments and near overflow: `jv`, `yv`, `iv` and `ive` NaN at a
  negative order with a tiny x, `jn` NaN at a tiny x, `kl_div` ±∞ where x / y leaves the range,
  `hyperu` NaN where the value overflows at a negative a, and the Laguerre polynomials' digits
  near x = 0 at high degree (roadmap 1.9.370, 1.9.371, 1.9.374, 1.9.376 and 1.9.377); past
  their ranges, `eval_chebyt` at the least `int` and the Bessel derivatives past order 10,000
  give NaN at once (roadmap 1.9.381 and 1.9.382); `zeta` keeps its digits near 0 (roadmap
  1.9.385). The ranges page states what `beta`, `betaln`, `stdtr`, `betainc` and `hyp2f1`
  keep where the re-scan found rows past the table, and that `binom` at a whole n below 0 is
  NaN, as SciPy (roadmap 1.9.373, 1.9.375 and 1.9.386).
- Fixed: three `special` results inside their stated ranges: `ive` ∞, NaN or far off at a
  negative order that is not whole from −300; `hyp0f1` ∞ or up to 76% off at b below about −500
  with x above 0; `hyperu` NaN or digits lost with b − a − 1 whole where x⁻ᵃ underflows (roadmap
  1.9.372, 1.9.378 and 1.9.383).
- Fixed: two regressions from the stated-ranges fixes: `hyp0f1` stopped the program for b above
  0 at an x below −9.2e18, and `polygamma(1, x)` gave 0 where the value is subnormal (roadmap
  1.9.379 and 1.9.380).
- Fixed: five `special` results the corner check of the stated ranges found off: `binom` next
  to a pole of Γ(n − k + 1) past n − k = −170, 33% off as in SciPy, and for k below 0;
  `hyp0f1` 0 for a large b at x below 0; `hyperu` NaN for b at or below 0 at a tiny x;
  `polygamma` past order 100 and `poch` for z and z + m from 10, which lost up to 28,000 and
  101 ULP (roadmap 1.9.361 to 1.9.365).
- Fixed: nine wrong results of `special` at large orders, degrees and parameters, where 1/Γ, a
  factorial ratio or a power left the `f64` range before the value did: `rgamma` ±∞ next to
  −172, `struve` 0 from order 178, `hyperu(1.0, 150.0, 120.0)` ∞, `hyp1f1` NaN next to
  b = −753, `elliprg` 2e-7 off near 1e-149, `poch(-0.5, 1e16)` +∞ for −∞, `lpmv` 0.0 at a
  negative order from 178, and `lpmv` and the Hermite and Laguerre polynomials NaN where the
  value is ±∞ ([Special functions](docs/reference/special-functions.md), roadmap 1.9.342 to
  1.9.350).
- Fixed: `poch` and `binom` lost up to 1e-2 of the value within a few ULP of a pole of Γ, as
  `poch(-1.0979325258947497, -32.90206747410524)`, 1% off; both now take the sine of the
  exact sum there ([Gamma functions](docs/reference/special-gamma-functions.md), roadmap
  1.9.353).
- Fixed: `hyp0f1`, `hyp1f1` and `hyp2f1` took up to 5 seconds a call to give NaN at a subnormal
  or huge argument, as `hyp1f1(0.5, -1.5, 1e20)`, and the orthogonal polynomials and
  `sph_harm_y` never returned at the largest degrees, as `eval_legendre(2**63 - 1, 0.5)`; they
  are NaN past degree 1e9, as `lpmv` is. A test now calls every scalar function of `special` at
  extreme arguments under a time limit
  ([Special functions](docs/reference/special-functions.md), roadmap 1.9.352).
- Fixed: `pbdv` and `pbvv` never returned at a huge x, as `pbdv(0.0, 1.4e154)`; `pbdv` was NaN
  where it is 0, as `pbdv(160.0, 120.0)`; and `pbvv(3.0, 1e20)` was −∞ for +∞
  ([Parabolic cylinder functions](docs/reference/special-wave-functions.md), roadmap 1.9.332 to
  1.9.334).
- Fixed: `poch` at a pole with an odd whole m below −64 was −∞, where SciPy gives +∞, as
  `poch(22.0, -81.0)`, or 0 past z = 2^53; and `poch(1000.0, -985.5)` was NaN for 0
  ([Gamma and beta functions](docs/reference/special-gamma-functions.md), roadmap 1.9.335 and
  1.9.336).
- Fixed: `kv`, `kn`, `kvp` and `spherical_kn` past x = 1e6 at an order from about 1.5 times x
  were e^(x − 1e6) times too large, or ∞ where the value is 0, as `kv(1700000.0, 1300000.0)`
  ([Bessel functions](docs/reference/special-bessel-functions.md), roadmap 1.9.318).
- Fixed: `pbdv` and `pbvv` at an order below about −19 with x from 33 to 37 in size gave ∞ or
  NaN where the value fits, as `pbdv(-22.5, -36.75)`, ∞ for 2.4e160; the derivative from
  `pbvv` was NaN where V has overflowed, now ±∞. D at a whole order from about 130 past the
  turning point was up to 10% off, as `pbdv(158.0, -28.6)`, and past x of 54 it was 0 where it
  is a normal number, as `pbdv(100.0, 60.8)`
  ([Parabolic cylinder functions](docs/reference/special-wave-functions.md), roadmap 1.9.319
  and 1.9.324).
- Documented: `pbdv` and `pbvv` give NaN at an order below −170 or above 160, where they gave
  ∞, NaN or wrong numbers; SciPy gives numbers there, about a third of them wrong. Uniform
  expansions for large orders are planned after 0.4.0
  ([Parabolic cylinder functions](docs/reference/special-wave-functions.md), roadmap 1.9.319
  and 3.18.21).
- Fixed: `struve` at an order above 1 and a huge x was ∞, as `struve(1.5, 1e300)`, ∞ for
  4.0e149 ([Bessel functions](docs/reference/special-bessel-functions.md), roadmap 1.9.320).
- Fixed: `poch(z, m)` with a whole m below −64 and z + m next to a pole was ∞ or lost digits,
  as `poch(1e-15, -136.0)`, ∞ for 1/136!; where z^m alone underflows it was 0, as
  `poch(170.0, -150.0)`, 0 for 2.8e-288; at a pole with a whole m from −64 to −1 it is +∞ as in
  SciPy, where it was −∞ for some
  ([Gamma and beta functions](docs/reference/special-gamma-functions.md), roadmap 1.9.321,
  1.9.322 and 1.9.325).
- Fixed: `binom(n, k)` was NaN where n − k rounds to a negative whole number without being one,
  as `binom(0.1, 5.1)`, 5.8e-17
  ([Helpers](docs/reference/special-integrals-and-polynomials.md), roadmap 1.9.323).
- Fixed: `None if c else 3`, `None` first, builds where an `f64 | None` is expected, as the
  reverse order did, and so does `None` in a list comprehension's value where a list of
  optionals is expected ([Collection types](docs/reference/collection-types.md#optional-values),
  roadmap 1.9.309).
- Fixed: on a union with a `None` member, assigning a member narrows the variable, and after
  `case None:` a capture and the subject itself hold no `None`; a class pattern matches the `T`
  of a `T | None` before `case None:` too
  ([Structs](docs/reference/structs.md#unions-of-structs), roadmap 1.9.310 and 1.9.311).
- Fixed: `x == None` and `x != None` narrow `x` as `is None` and `is not None` do, with `None` on
  either side, and a list comprehension's filter narrows its value
  ([Collection types](docs/reference/collection-types.md#optional-values), roadmap 1.9.312).
- Fixed: a `Cat | Dog` goes where a `Cat | Dog | None` is expected, in every position, as the
  reference said ([Structs](docs/reference/structs.md#unions-of-structs), roadmap 1.9.316).
- Fixed: a member stored in a generic's `T | None` with `T` a union, as `b.v = Cat("x")` for a
  `Box[Cat | Dog]`, builds; it failed in clang. That type is shown as `(Cat | Dog) | None` and
  does not yet convert to `Cat | Dog | None` ([Generics](docs/reference/generics.md), roadmap
  1.9.314).
- Fixed: `except (A, B) as e:` builds, with a bare `raise` in the block; it failed at build
  ([Errors](docs/reference/errors.md), roadmap 1.9.315).
- Fixed: `x is None` on a value whose type is a type parameter is decided by the type each call
  fixes; it was always `False`, so `missing(None)` said `False`
  ([Generics](docs/reference/generics.md), roadmap 1.9.326).
- Fixed: a union of 256 or more members and `None` is not narrowed by a `None` check, since the
  narrowed union has a narrower tag; one-byte fields read wrong after the check
  ([Structs](docs/reference/structs.md#unions-of-structs), roadmap 1.9.327).
- Fixed: a later `case` may bind a capture name again, `case Cat(name=n):` then
  `case Dog(name=n):`, for a field that is not a copy type; it was refused
  ([Structs](docs/reference/structs.md#unions-of-structs), roadmap 1.9.328).
- Fixed: a copy capture stored in an existing variable of a wider type, `case x:` on an `f64`
  with `x: f64 | None`, is wrapped; the build failed in clang
  ([Structs](docs/reference/structs.md#unions-of-structs), roadmap 1.9.330).
- Fixed: a later `match` may bind a capture name again; it was refused. A nested `match` that
  captures its case's name is not built yet
  ([Structs](docs/reference/structs.md#unions-of-structs), roadmap 1.9.338).
- Fixed: `except (Big, Big) as e:` catches `Big` once, so `e` can be read; an `InOut`
  argument whose variable has type `None` is refused as not built yet, where the build
  stopped in clang ([Errors](docs/reference/errors.md), roadmap 1.9.351).
- Fixed: an alias of a class is the class wherever it is written, as a constructor, an enum
  member, a class pattern, a `raise` and an `except`, also through an import; an alias of a
  generic struct with its type arguments builds that type; an `except` may name an error
  through its module. Each passed the checker and stopped the build
  ([Types](docs/reference/types.md#type-aliases), roadmap 1.9.355 and 1.9.356).
- Fixed: `None` given to a wider `InOut` parameter is reported once, as the type mismatch
  ([Values and references](docs/reference/values-and-references.md#parameters), roadmap
  1.9.359).
- Fixed: a list, dict or conditional of two functions of one signature names them, "found the
  functions `sq` and `cube`", instead of printing one `Callable` type twice
  ([Function types](docs/reference/function-types.md), roadmap 1.9.360).
- Fixed: a `with` file is closed when its block is left by `break`, `continue`, `return` or
  a caught error, so it reads back whole; it stayed open until the function ended
  ([Files and processes](docs/reference/files-and-processes.md), roadmap 1.9.369).
- Fixed: a class pattern may name a generic struct through an alias that writes its type
  arguments, `case PI(a=x):` after `PI = Pair[i64]`, and picks the union member with those
  arguments; it was refused as not a struct
  ([Structs](docs/reference/structs.md#unions-of-structs), roadmap 1.9.366).
- Fixed: a capture name read in another `case` is reported once, and the advice for a struct
  capture no longer suggests `.copy()`, which is not built for a struct
  ([Structs](docs/reference/structs.md#unions-of-structs), roadmap 1.9.366).
- Fixed: `binom(n, k)` at a whole k below 1,000 with n far below k gave ±∞ where the value
  fits, such as `binom(-112.5, 914.0)`, ∞ for 5.5e151
  ([Helpers](docs/reference/special-integrals-and-polynomials.md), roadmap 1.9.304).
- Fixed: `betainc`, `betaincc` and the functions built on them lost digits near the mean
  with both shapes large, 3.7e-8 at shapes of 2.1e12 and 1e15; they keep every digit there
  from shapes of 100 up
  ([Gamma and beta functions](docs/reference/special-gamma-functions.md), roadmap 1.9.287).
- Fixed: the derivative from `pbdv` at an order next to 0 and a negative x was up to 0.6% off,
  and `jvp` and `ivp` at an order next to a whole number lost digits from a derivative order
  of about 15, all of them at `jvp(1e-15, 2.85, 31)`
  ([Parabolic cylinder functions](docs/reference/special-wave-functions.md),
  [Bessel functions](docs/reference/special-bessel-functions.md), roadmap 1.9.294 and
  1.9.298).
- Documented: `quantile` and `percentile` of data that hold both `0.0` and `-0.0` can return
  a zero of the other sign from NumPy's, as `min` and `max` can
  ([Statistics](docs/reference/statistics.md), roadmap 1.9.186).
- A value that may be `None` given to `len`, `min`, `abs`, a number conversion, a `for`
  loop, the container of `in` or a format specification is the checker's "may be `None`" error,
  not a lowering message. On the left of `in` it follows Python (card 111): `code in [0, 1]` is
  `False` for a missing `code` ([Optional values](docs/reference/collection-types.md), roadmap
  1.9.152).
- `case A(...) as a:` on a union binds `a` as an `A`, and reading a field from a union no
  `match` narrowed is a compile error. Found by Neon's bug scan
  ([Unions](docs/reference/structs.md#unions-of-structs), roadmap 1.9.195).
- A struct that holds itself through a `list`, a `dict` or a `T | None`, such as a tree
  or a linked list, now builds, prints and is freed; `baryon build` overflowed the compiler's
  stack on one. A struct that holds itself by value is now an error at the class
  (decision 0076).
- The hint for a moved struct, or an optional of one, no longer offers `.copy()`,
  which does not build for a struct yet; it says so instead.
- One generic function called with two classes of the same name from two modules,
  such as `a.Point` and `b.Point`, builds; clang refused the second instance as a
  redefinition.
- A `prange` reduction on a complex number stops the build with "does not compile a
  `prange` reduction on `complex128` yet", where the error read as if complex numbers were not
  compiled at all.
- A text printed inside a list, or named in an error, escapes every character
  Python's `str.isprintable` calls not printable, such as U+2028, a no-break space or a
  zero-width joiner, as `\u2028`, `\xa0` or `\u200d`, where it wrote them raw.
- `u64(-0.5)`, and any float between -1 and 0 converted to `u64`, gives 0 as it does
  for the other unsigned types, where it panicked.
- Fixed three sizes at the ends of `int`: a slice whose step is `int`'s largest or smallest,
  `a[::2**63 - 1]`, takes one element instead of none; `Array.arange` over most of the `int`
  range holds the numbers NumPy gives instead of none in a release build, and panics when
  the count does not fit; and `Array.concatenate` of arrays whose lengths sum past an `int`
  panics in a release build too instead of wrapping (roadmap 1.9.122, 1.9.123 and 1.9.191).
- `d.get(k, default)` and `d.pop(k, default)` compute `default` when `k` is present too,
  as Python does, so a default that prints or draws a random number always does
  (roadmap 1.9.171).
- Keyword arguments are computed in the order they are written, and an element store
  computes its value before its index, left to right as the reference says and Python does
  (roadmap 1.9.169).
- `z = complex(z.imag, z.real)` swaps the parts as Python does; the real part was
  stored before the imaginary part read it (roadmap 1.9.168).
- `b = x or b`, `b = x and b` and a comparison chain that reads its own target give
  Python's result; they read the target after writing the first operand into it. Spline
  `roots()` no longer lists a zero that lies on a knot twice (roadmap 1.9.167).
- A run of signs on a number literal, `--1.5` or `3.0 - --1.5`, builds and gives what
  Python gives, and `-9223372036854775808`, `i64`'s smallest value, is a literal (roadmap
  1.9.155, 1.9.156).
- Reading the variable of an `except` that names several error types,
  `except (ValueError, Negative) as error:`, is a checker error that says it is not built yet,
  instead of a stop in the backend; a variable holding one function given another names both
  functions and decision 0026 (roadmap 1.9.154, 1.9.157).
- Four rare f-string format specifications write what Python writes. The `0` flag beside
  an alignment pads with zeros, `f"{7:>012f}"` is `00007.000000`; a precision with no type
  letter switches to scientific notation as Python's does, `f"{2.5:.1}"` is `2e+00`; `#` with no
  type letter keeps a point, `1.e+16`; and `=` pads after a prefix, `f"{1:=+#12x}"` is
  `+0x        1` (roadmap 1.9.106).
- A loop body that moves a value and then always leaves the loop, `eat(s)` then `break`
  or `return`, compiles again. It was refused as "moved in one pass of the loop and read in the
  next", though there is no next pass. A read after the loop is still the move error (roadmap
  1.9.127).
- Documented: integer `/` and comparing an integer with a float above 2\*\*53 differ from
  Python ([Differences from Python](docs/reference/differences-from-python.md), roadmap
  1.9.187), and which zero `min()` and `max()` return when `0.0` and `-0.0` tie
  ([Array methods](docs/reference/array-methods.md#methods), roadmap 1.9.186).
- An `f32` of 1e6 or more, or below 1e-4, prints in exponent form, `1e+06`, where
  NumPy does, instead of in positional form (roadmap 1.9.188).
- An integer array in `prange(..., accumulate=a)` totals exactly. Subtracting from an
  unsigned array, `a[i] -= 1`, wrapped each chunk's change below zero and panicked with an
  integer overflow in both builds, and a signed array's running change could not pass its
  type's range. Each chunk now keeps its changes in the signed type one width wider, so only a
  total outside the element's type is an overflow, reported at the loop. Found by Neon's bug
  scan
  ([Parallel loops](docs/reference/parallel-loops.md#adding-into-shared-arrays), roadmap 1.9.193).
- A compound assignment that reads one element of the array it changes, such as
  `a /= a[0]` to normalise a vector, reads it before the array changes. It read the element
  again after changing it, so `a /= a[0]` on `[2.0, 4.0, 6.0]` gave `[1. 4. 6.]`. Found by
  the 0.4.0 bug hunt
  ([Compound assignment](docs/reference/values-and-references.md#compound-assignment),
  roadmap 1.9.177).
- `a.mean()` of integers narrower than 64 bits sums them exactly. It added them in the
  element type, so the mean of `[200, 100, 50]` as `u8` was 31.333333333333332 in a release
  build and an overflow panic in a debug build. `a.sum()` keeps the element type. Found by
  the 0.4.0 bug hunt (roadmap 1.9.178).
- A float sum along one axis of a transposed array, `m.T.sum(axis=0)`, or of an `n × 1`
  array has NumPy's bits. NumPy sums along the axis that is innermost in memory pairwise and
  along the others one element at a time; Baryon chose by the axis's position, so the last bit
  could differ. `mean` and `var` along an axis follow (roadmap 1.9.184).
- A number added into a `Fixed` element of an array listed in `accumulate=`, such as
  `v[j] += 1.0` for a `Vec3`, adds into every lane. The build stopped with a clang error on
  invalid LLVM IR. Found by Neon's bug scan
  ([Parallel loops](docs/reference/parallel-loops.md), roadmap 1.9.140).
- `fft2` and `ifft2` of a `(0, 0)` array, and `fftn` and `ifftn` of an array with two
  or more axes of length 0, panic as the reference says an empty array does, where NumPy
  raises `ValueError`; they returned an empty result. `stats.median` gives `0.0` where the
  middle is `-0.0`, as `numpy.median` does. Found by Neon's oracle suites (roadmap 1.9.218 to
  1.9.220).
- Nine cases in `integrate`, `interpolate` and `optimize` now do what SciPy does.
  `quad` with `weight=` and `limit=0` panics with "The input is invalid." where it indexed an
  empty table or returned a value. `PPoly.antiderivative` is continuous across a repeated
  breakpoint. `make_interp_spline` reports a singular collocation matrix where it indexed past
  the band. `make_lsq_spline(..., method="qr")` with more coefficients than points, and
  `make_smoothing_spline` with weights of the wrong length or a NaN or an infinity in its
  input, panic with SciPy's messages where they read out of bounds or returned NaN. `newton`
  stops at a fixed point under a negative `rtol`, and a Halley search that ends at `x0`
  reports `"newton"`, as SciPy's does. Found by Neon's oracle suites (roadmap 1.9.206 to
  1.9.209 and 1.9.211 to 1.9.215).
- Ten special functions give their digits where the 0.4.0 bug hunt's sweep against
  mpmath found them lost. `gammainc` (and `chdtr`, `gdtr` and the inverses built on it) for
  a below 1 with a small xᵃ; `zeta` and `zetac` just below 0; `hyperu` where a − b + 1 is a
  negative whole number; complex `loggamma` at real parts of half an odd number; `binom` with
  a whole k at a large k or a tiny n; `rel_entr` where x / y leaves the range of `f64`;
  `eval_gegenbauer` for α near 0; `smirnovi` as p nears 1; `hyp1f1` for b near 0; and the
  weights of `roots_gegenbauer` and `roots_jacobi` at large parameters, which were 0, NaN or
  ∞. Found by the 0.4.0 bug hunt
  ([Special functions](docs/reference/special-functions.md), roadmap 1.9.196 to 1.9.205).
- `special` returns at once for a huge argument. `hyp0f1`, `hyp1f1`, `hyp2f1`, `hyperu`,
  the Mathieu functions and the Bessel functions of real order panicked past 2⁶³ or ran for
  hours; `fdtri`, `bdtri` and the incomplete beta inverses with an infinite or zero shape searched
  until they gave up. Each now gives NaN, or the limit where the function has under- or
  overflowed; where that differs from SciPy is listed under
  [Accuracy](docs/reference/special-functions.md#accuracy) (roadmap 1.9.180 and 1.9.181).
- `linalg.det` of a matrix whose diagonal product passes through `inf` or 0 on the way,
  such as `diag([1e200, 1e200, 1e-200, 1e-200])`, gives its true value, 1.0, as NumPy's does.
  `linalg.qr` of a column whose entries are below about 1e-162 or above 1e154 (1e-23 and 1e19
  in `f32`) factors it instead of skipping it or giving NaN: its length is summed scaled by a
  power of two, as LAPACK's is. `linalg.svd` and `svdvals` of a matrix above about 1e72 or
  below 1e-72 (3e7 and 3e-8 in `f32`) scale it first, so their rotations no longer overflow or
  lose digits. `linalg.eigh` and `eigvalsh`, real and complex, scale a matrix above 2⁴⁵⁸ or
  below 2⁻⁴⁵⁸ (2³⁹ and 2⁻³⁹ in `f32`) the same way. Found by Neon's `linalg` oracle suite
  (roadmap 1.9.192).
- Fixed six `linalg` edge cases found by Neon's `linalg` oracle suite: `eig` and `eigvals` of a
  matrix with an entry near the largest float no longer loop forever, and scale it first as
  LAPACK does, so its eigenvalues are right; `eig` of a zero matrix
  gives zero eigenvalues and the identity; `svd` of an empty matrix returns empty factors
  instead of panicking, and its full `U` is orthonormal for every input; `svd` of a matrix
  with an infinite or NaN entry raises `LinAlgError`; and `lu_solve` checks `lu` and `piv`
  when `b` has no columns ([Linear algebra](docs/reference/linear-algebra.md), roadmap
  1.9.141).
- `special.beta`, `binom` and `poch` at large negative non-whole arguments give the
  value instead of −∞, 0 or NaN, and `eval_gegenbauer` at a negative α near ±1 keeps its
  digits. Found by the 0.4.0 bug hunt
  ([Orthogonal polynomials](docs/reference/special-integrals-and-polynomials.md#orthogonal-polynomials-and-spherical-harmonics),
  roadmap 1.9.179 and 1.9.182).
- `fft`, `rfft` and the other transforms give a finite result for values near the largest
  `f64` at a length with a prime factor above 23, such as 97 or 4099. Bluestein's algorithm
  overflowed and gave NaN; it now scales such an input by a power of two (roadmap 1.9.183).
- A spline evaluated at `inf` or `-inf` gives its polynomial's limit instead of NaN.
  `CubicSpline`, `PPoly`, `PchipInterpolator` and `Akima1DInterpolator` computed `inf - inf`
  inside the piece. SciPy 1.18 returns NaN there; Baryon returns the limit, which is `inf` or
  `-inf` by the sign of the highest non-zero coefficient, or that piece's constant
  (roadmap 1.9.185).
- `make_lsq_spline` and `make_interp_spline` panic with `Out of bounds w/ x` for a point
  past the end of the spline, `t[n]`, for every degree, where a degree of 0 gave an infinite
  coefficient and a point one knot too far panicked inside the evaluation
  ([Interpolation](docs/reference/interpolation.md), roadmap 1.9.112). `h5by` writes a gzip
  dataset of no values, which it refused ([HDF5 files](docs/reference/hdf5-files.md),
  roadmap 1.9.113).
- Thirteen edge cases of `special` now give SciPy's values, all found by the SciPy oracle
  suite: `comb(0, 0, repetition=True)` is 1, `comb` with `exact` and `repetition` rounds `n`
  and `k` down first, and `comb(66, 33, exact=True)` no longer overflows on the way to an
  answer that fits; `lambertw` takes an imaginary part of −0.0 as the lower side of its cut;
  `psi`, `y0`, `y1`, `jn`, `jv`, `iv`, `zeta`, `zetac` and `kolmogorov` give the right value,
  not NaN, 0 or ∞, at subnormal arguments such as 5e-324; `spherical_in`'s derivative has the
  right sign at −∞; and `eval_genlaguerre(0, a, nan)` is NaN (roadmap 1.9.85).
- `print(frame)` lays out a column that may hold `None` as pandas 3.0 does. Each
  integer gets a space in front even when it has a minus sign, so `-264` takes five places
  and the row of dots is `...` where it was `..`, and a float cell longer than 50 characters,
  such as 1e300 written out, is cut to its first 47 and `...`. The sign a zero key prints
  with in `groupby`, `value_counts` and `describe` is documented (roadmap 1.9.189).
- `subprocess.run` panics with Python's message for `timeout=nan`, which timed out at
  once, and for an `env` name holding `=`, which reached the program as another name.
- `fits.writeto` places `BSCALE` and `BZERO`, and `header[key] = value` a new card,
  before the commentary cards (`COMMENT`, `HISTORY`, cards with no keyword) at the header's
  end, and drops blank cards for the cards it adds, so the file matches AstroPy's byte for
  byte. An `f32` image read into an `Array[f32]` keeps a signalling NaN's bits.
- `DataFrame.read_parquet` reads a decimal column stored as bytes in
  `DELTA_BYTE_ARRAY`, which pyarrow writes when asked, where it said the encoding was not
  read yet.
- `DataFrame.read_csv` skips a line of only spaces and tabs, as pandas does, where it
  read one as a row whose first cell was the spaces.
- `DataFrame.read_csv` raises `ValueError` for a quote never closed, with pandas'
  `EOF inside string starting at row N`, where it read the rest of the file as one cell.
- A packed NetCDF variable whose `scale_factor` is an `f4` and whose `add_offset` is an
  `f8` unpacks to `netCDF4`'s numbers. The product is rounded to `float32` before the offset is
  added in `float64`, as NumPy computes it; the whole sum was in one precision.
- Reading a NetCDF variable whose values picked number more than an array can hold,
  such as four dimensions of 65536, raises `OSError` instead of reading past an empty buffer
  in a release build ([Data files](docs/reference/data-files.md), roadmap 1.9.114).
- `h5by` reads a `fletcher32` chunk whose checksum is `0xffffffff`, such as one holding
  the bytes `[255, 255]`, which it refused as damaged, though h5py and `h5by` itself write
  it. An unsigned 64-bit attribute too large for an `int` raises `KeyError` where it read as 0
  ([HDF5 files](docs/reference/hdf5-files.md), roadmap 1.9.89).
- `h5by` reads a fixed-length text attribute padded with spaces without its trailing
  spaces, as h5py does ([HDF5 files](docs/reference/hdf5-files.md), roadmap 1.9.90), and a
  NetCDF-4 file with a group below the root raises `OSError` naming the group, where it opened
  as if the group were not there ([Data files](docs/reference/data-files.md), roadmap 1.9.95).
- Fixed four panics on unusual input, all found by Neon's bug scan: a file of only the HDF5
  signature raises `OSError` (roadmap 1.9.116); a damaged Zstandard frame listing 255 Huffman
  weights raises `OSError` (1.9.117); and `GzipFile.read(size)` and `LZMAFile.read(size)` with
  a `size` near the largest `int` read to the end (1.9.118, 1.9.119).
- FITS reading refuses what it cannot read yet instead of giving a wrong result, both
  found by Neon's FITS oracle suite. `getdata` of a binary or ASCII table raises `OSError`
  naming it, where it read the table's bytes as pixels (roadmap 1.9.126), and `getheader` of
  a header that continues a string on `CONTINUE` cards raises `OSError`, where it gave the
  string cut short ([Data files](docs/reference/data-files.md), roadmap 1.9.125).
- Fixed six file reading and writing bugs, four found by Neon's oracle suites. An HDF5
  dataset of `libver="latest"` that was never written, or has no values, reads as its fill
  values instead of raising `OSError` (roadmap 1.9.129), and an index into an axis of length 0
  says `empty dimension` as h5py does (1.9.130). A damaged HDF5 dataspace or NetCDF dimension
  that claims billions of values raises `OSError` instead of running out of memory (1.9.107,
  1.9.128). An empty text attribute is written to a classic NetCDF file as `netCDF4` writes
  it (1.9.131), and `lzma.decompress` ignores a short tail after a stream that starts no other
  stream, as Python does (1.9.124).
- `h5by` follows links and takes `...` as h5py does, all found by Neon's HDF5 oracle suite: an
  object linked under two names opens by either, a soft link opens what it names, and one to
  nothing, or an external link, is in `keys()` and `in` but raises h5py's `KeyError` (roadmap
  1.9.132, 1.9.133); and a `...` beside other items, such as `dset[1, ..., 0]`, reads what
  h5py reads, where only `dset[...]` built ([HDF5 files](docs/reference/hdf5-files.md),
  1.9.134).
- An HDF5 file whose dataset or chunk sizes do not fit in 64 bits, or count more
  values than an `int`, raises `OSError` when it is opened, where a release build read the
  wrong values or `dset.size` wrapped to 0, both found by Neon's bug scan (roadmap 1.9.136,
  1.9.137). The rest of the HDF5 reader's arithmetic on sizes from the file is checked too, so a
  damaged file raises `OSError` where it could wrap (1.9.146).
- `DataFrame.read_parquet` reads a file of no rows written by PyArrow, which it
  refused as "the metadata of the file is damaged", and refuses a text column in which a
  character is cut in two by the end of a value, which it read as if the two values were
  joined ([Parquet files](docs/reference/parquet-files.md), roadmap 1.9.84).
- `h5by` follows a soft link that leads to another soft link, or through one, as h5py
  does, up to 16 links; it raised `KeyError`. A path with an empty or a `.` part, such as
  `"g//x"`, `"g/./x"` or `"g/"`, opens what h5py opens, and the empty path `""` is not in a
  file, where it named the root (roadmap 1.9.222 and 1.9.223).
- `==` and `<` on a tuple, such as `(1, 2) == (1, 3)`, or on a `Copy` struct, stopped
  `build` with a message about the type at the function; like comparisons of lists, dicts and
  other structs, which are not built yet, it is now an error at the comparison that names the
  operator and the type (roadmap 1.9.224).
- `a.mean()` of an `i64` or `u64` array adds the elements as `f64`s, as NumPy does;
  it added them in 64 bits, which wrapped in a release build and panicked in a debug one for
  nanosecond timestamps ([Array methods](docs/reference/array-methods.md#means-and-variances),
  roadmap 1.9.229).
- `obl_rad2` below ξ = 1 at c from about 50 to 400 was off by up to 1e115; its Bessel
  series now counts only where it meets the Wronskian, and a second kind that misses it is NaN
  ([Spheroidal wave functions](docs/reference/special-wave-functions.md#radial-functions),
  roadmap 1.9.233).
- `smirnov` and `smirnovi` take milliseconds at any n up to 10¹⁵, where they took
  seconds from n = 10⁸ and gave NaN past 10¹⁰
  ([Gamma and error functions](docs/reference/special-gamma-functions.md), roadmap 1.9.243).
- `elliprj` with an argument past 1e205, or a principal value past 1e100, gave NaN or ∞
  ([Special integrals](docs/reference/special-integrals-and-polynomials.md), roadmap 1.9.244).
- `hyp0f1(b, x)` grew past its size at x below −1e15, to 9e133 for a cosine at −1e300
  ([Hypergeometric functions](docs/reference/special-wave-functions.md), roadmap 1.9.245).
- `polygamma` at a negative x lost its digits, up to every one at a half number for an
  even order, as SciPy's does ([Gamma functions](docs/reference/special-gamma-functions.md),
  roadmap 1.9.246).
- Special functions keep their digits where the pre-tag re-scan against mpmath found
  them lost. `betainc` and the distribution functions built on it with one shape past 1e6 and
  the other below 10; `gammainc` and its followers from a = 1e7; `beta`, `betaln` and
  `binom` with one huge argument and one negative; `hyp0f1`, `hyp1f1` and `hyp2f1` at a
  large negative lower parameter, and `hyp0f1` near a tiny one; `rgamma` above 709.78 and
  `zeta` below −405, which were NaN, 0 or −1; the weights of `roots_gegenbauer` past α = 171;
  `polygamma` and Hurwitz `zeta` at a huge argument; the Bessel functions at a tiny argument
  or a subnormal order; and NaN, ∞ or 0 at the far ends of the `f64` range in about twenty
  more. `jn`, `kn`, `struve`, `modstruve`, `hyperu` and `smirnov` no longer panic or take
  minutes at huge arguments. Found by the pre-tag re-scan
  ([Special functions](docs/reference/special-functions.md), roadmap 1.9.226 to 1.9.232 and
  1.9.234 to 1.9.242).
- A long chain of structs that hold each other, `A.b: B | None` and `B.a: A | None`, or
  that goes through a struct held by value or a tuple, such as `rest: tuple[int, Tup | None]`,
  is freed in a loop as a chain through a struct's own field is; it overflowed the stack when
  dropped, from 100,000 links in a debug build (roadmap 1.9.221).
- An unpacking assignment whose target's index or key raises, as
  `first, names[slot()] = a, b`, frees the values not yet stored; they leaked (roadmap 1.9.248).
- A dict argument fixes the type parameters in its parameter's type, so
  `size(counts)` for `def size[V](d: dict[str, V]) -> i64` builds; it was "`size` does not say
  what `V` is from its arguments" (roadmap 1.9.278).
- A tree of `T | None` links of any shape is freed in a loop; one whose long branch was
  not its last link field, such as a left spine with a leaf on every right, overflowed the stack
  from 200,000 nodes ([Structs](docs/reference/structs.md), roadmap 1.9.279).
- `T | None` where a call fixes `T` to an optional, as `some(n)` with `n: i64 | None`
  for `def some[T](x: Owned[T]) -> T | None`, is reported as not built yet. It held two levels
  of `None`, so a `None` inside failed `is None`, `== None` and `case None` while printing as
  `None`, and comparing two such values was an internal compiler error (roadmap 1.9.275).
- A `for` loop whose own target stores into the collection it goes over, as
  `for key, counts[key + 1] in counts.items()`, is refused as the same store in the body is; it
  built and saw its own additions, so the loop never ended (roadmap 1.9.274).
- A chain of `T | None` links that switches field or cycle at every link, such as a
  binary search tree filled low, high, low, high, or that cycles through five or more struct
  types, is freed in a loop; it overflowed the stack from 100,000 to 300,000 links
  ([Structs](docs/reference/structs.md)).
- `match` on a `str` is an error that names `match` on `str` and points at the case;
  the build stopped with a backend message that named neither
  ([What builds today](docs/reference/status.md)).
- `hyp1f1(a, b, x)` with b below 0 and not whole and x past −b gave NaN where its value
  is past the `f64` range, such as `hyp1f1(2.95, -700.3, 1126.0)`, −∞ as −3.1e945 overflows
  ([Hypergeometric functions](docs/reference/special-wave-functions.md), roadmap 1.9.273).
- `iv` and `ive` at a large order with x well below it gave 0 or lost most of their
  digits, such as `iv(636.2, 190.0)`, 0 where it is 1.46e-245
  ([Bessel functions](docs/reference/special-bessel-functions.md), roadmap 1.9.272).
- `chdtri` of an infinite shape gives ∞ at 0 and 0 at 1, as SciPy does, where it gave
  NaN ([Distribution functions](docs/reference/special-gamma-functions.md), roadmap 1.9.271).
- NaN where the value is 0, 1 or an infinity: `struve` at a subnormal or the largest x,
  `struve` and `modstruve` at a tiny x and a negative order, `modstruve` from x = 1e16, `stdtr`
  past |t| = 1e154, `eval_hermite` and `eval_chebyt` where they overflow, the derivative of
  `spherical_yn` where yₙ overflows, and `hyp1f1` where its value overflows; `struve(0.5, x)` at
  the largest x was half its value
  ([Struve functions](docs/reference/special-bessel-functions.md#struve-functions), roadmap
  1.9.270).
- `elliprg` with two or three arguments past 1e154, or all below 1e-154, gave ∞, NaN or
  a wrong value ([Special integrals](docs/reference/special-integrals-and-polynomials.md),
  roadmap 1.9.268).
- `jvp`, `yvp`, `ivp` and `kvp` gave 0 or NaN from derivative order 1,029, and ±∞ or NaN
  from about 180 where the binomial weights overflowed before the 2⁻ⁿ scale
  ([Bessel functions](docs/reference/special-bessel-functions.md), roadmap 1.9.266).
- `lpmv`, `yn`, `sph_harm_y`, the `eval_*` polynomials, the spherical Bessel derivatives,
  `jvp` and its siblings, and `polygamma` panicked or hung at an order at the least or largest
  `int` (roadmap 1.9.265).
- `polygamma` from order 160 gave NaN, ±∞ or 0 where its value is finite, ran out of
  memory at order 2³¹ below 0, and never returned at order 2⁶²
  ([Gamma functions](docs/reference/special-gamma-functions.md), roadmap 1.9.264).
- `jv`, `jve`, `iv`, `ive`, `spherical_jn` and `spherical_in` gave NaN or 0 at a small x
  where Y and K overflow, such as `jv(50.0, 1e-30)` and `spherical_jn(1, 3.25e-289)`
  ([Bessel functions](docs/reference/special-bessel-functions.md), roadmap 1.9.263).
- `binom(n, k)` at a non-whole k was NaN where n − k is a negative whole number (true
  0), lost digits from k = 1e4 with |n| below 100, was 4.5 times off at k = 2³¹ + ½, and NaN
  for a negative n at k past 1e14
  ([Helpers](docs/reference/special-integrals-and-polynomials.md), roadmap 1.9.262).
- `betainc`, `betaincc`, `fdtr`, `bdtr`, `nbdtr` and their complements with one shape
  past 1e6 and the other from 10 to 2e-3 times it were off by up to 0.2 at 1e16
  ([Gamma and beta functions](docs/reference/special-gamma-functions.md), roadmap 1.9.261).
- `hyperu(a, b, x)` with a and b from 1 lost digits from x = 1e-12, gave ∞ from 1e-16
  where the value is finite, and panicked at a subnormal x
  ([Hypergeometric functions](docs/reference/special-wave-functions.md), roadmap 1.9.260).
- `hyp2f1` with c non-whole below about −700 and x above ½ returned about 1 where the
  value is 1e50 to ±∞, and NaN at some c near −10⁶ where it is finite
  ([Hypergeometric functions](docs/reference/special-wave-functions.md), roadmap 1.9.259).
- `ber`, `bei`, `berp` and `beip` overflowed to an infinity of the wrong sign at some x
  from about 7e15, such as `ber(1e18)`, which was +∞ where it is −∞
  ([Kelvin functions](docs/reference/special-bessel-functions.md#kelvin-functions), roadmap
  1.9.269).
- `elliprj` at arguments of mixed scale, such as `elliprj(1.0, 2.0, 3.0, -1e300)` or
  arguments 1e-291 and 8e255 in one call, gave NaN or ∞, and some calls with one argument near
  1e300 never returned ([Special integrals](docs/reference/special-integrals-and-polynomials.md),
  roadmap 1.9.267).
- An HDF5 dataset of more than 1,024 chunks written with `libver="latest"` reads; its
  paged chunk index was refused as not read yet ([HDF5 files](docs/reference/hdf5-files.md),
  roadmap 1.9.256).
- An HDF5 soft link is followed when a path through it is looked up, as HDF5 follows
  it, not copied when the file opens. A soft link to a group now reaches the soft links inside
  it whatever the names sort as, a path may pass through one soft link many times, a lookup
  follows at most 16 soft links as HDF5 does, and a file of many soft links opens at once
  where one of 38 was refused ([HDF5 files](docs/reference/hdf5-files.md#differences-from-h5py),
  roadmap 1.9.253 and 1.9.255).
- Showing a function, `print(f)`, `str(f)` or `f"{f}"`, and comparing two with `==` or
  `!=` are errors that say they are not built yet; `print(f)` printed `None`, and `f == sq` failed
  in the backend (roadmap 1.9.249).
- A list, a conditional expression or an argument that would hold two different
  functions of one signature names them in a note, as `sq` and `cube`; the message showed the
  same `Callable` type twice (roadmap 1.9.250).
- An unpacking assignment or a `for` loop that stores into a dict entry, as
  `first, table["b"] = a, b`, adds a new key as `table["b"] = b` does; it panicked with "key
  'b' is not in the dict" (roadmap 1.9.252).
- A `Copy` bound takes a tuple of copy types and an optional of one, such as
  `dup((1, 2.5))` or `dup(maybe)` with `maybe: i64 | None`, as the reference lists them; it
  refused both (roadmap 1.9.251).
- `x is None`, `x is not None`, `x == None` and `x != None` on a union with a `None`
  member, as `p: Cat | Dog | None`, test the member it holds; they were always `False` or always
  `True`. The test narrows `p` to `Cat | Dog`, as it narrows a `T | None`
  ([Structs](docs/reference/structs.md#unions-of-structs), roadmap 1.9.305).
- A list, dict or tuple written where a `T | None` is expected is typed as a `T`, so
  `t: tuple[i64, f64] | None = (1, 2)` and `tags: list[str] | None = []` build
  ([Collection types](docs/reference/collection-types.md#optional-values), roadmap 1.9.306).
- A debug build drops 160,000 levels of nesting through a `list` and 250,000 through a
  `dict` again; since the new drop loop it overflowed the stack at about 13,000 (roadmap
  1.9.308).
- An error caught by `except E as e:` is dropped at the end of its block, where Python
  deletes `e`, so its `__del__` runs there; it was dropped at the end of the function. A list's
  and a tuple's items are dropped first to last, which the reference now says
  ([Values and references](docs/reference/values-and-references.md), roadmap 1.9.307).
- A `.` part in a path that `h5by` writes, as in `create_dataset("./temp")`, names the
  group it is in, as HDF5 reads it; it made a group named `.`, so h5py could not reach the data
  ([HDF5 files](docs/reference/hdf5-files.md), roadmap 1.9.280).
- `T | None` where a call fixes `T` to a union with `None` among its members, as
  `some(hit)` with `hit: Wall | Side | None`, is reported as not built yet, as an optional of
  an optional is; a `None` inside failed `is None` and `== None` (roadmap 1.9.302).
- An `Array[T, 1]` made in a function bounded `[T: Copy]` when a call fixes `T` to a
  tuple or an optional, as `filled((1, 2.5), 3)`, is reported as not built yet. Written, an
  array of either is refused, and the optional one was not the array with missing values, so
  passing or printing it failed with messages naming the same type twice (roadmap 1.9.277).
- `hyp2f1` near x = 0.5 with c not whole and far below 0 gave about 1 where its late
  terms cancel its first ones, such as `hyp2f1(1.0, 1.0, -2326.25, 0.499)`, 0.99979 for
  −0.87011 ([Hypergeometric functions](docs/reference/special-wave-functions.md), roadmap
  1.9.288).
- `hyp1f1` whose value is past the `f64` range gave the wrong infinity or NaN for a
  below 0 with b far below 0, such as `hyp1f1(-0.5, -1390.5, 620.0)`, −∞ for 1.6e381, and NaN
  at a b within 1e-294 of 0; at a negative x with b far below 0 it gave 0, such as
  `hyp1f1(-5.5, -599.25, -1498.125)`, 0 for 9.847
  ([Hypergeometric functions](docs/reference/special-wave-functions.md), roadmap 1.9.289 and
  1.9.297).
- `iv`, `ive`, `jv`, `jve`, their derivatives and the spherical forms at a large order
  far above x gave a value 1e500 too large where the true one underflows, such as
  `iv(1200.0, 378.0)`, 5.2e68 for 0, and `iv` was ∞ at an x past 745 with a larger order
  ([Bessel functions](docs/reference/special-bessel-functions.md), roadmap 1.9.285).
- `kv`, `kvp` and `spherical_kn` at a large order lost digits from x = 708 and gave 0
  from 745, and `kn` gave ∞, where K fits an `f64`: `kv(2200.0, 1450.5618125954138)` is
  18775.796840586 ([Bessel functions](docs/reference/special-bessel-functions.md), roadmap
  1.9.292).
- `betainc`, `betaincc`, `betaincinv`, `fdtr`, `bdtr` and `nbdtr` with both
  shapes huge were wrong by up to 100%, such as `betainc(1e9, 1e12, x)` at the mean, 0.987
  for 0.5000042 ([Gamma and beta functions](docs/reference/special-gamma-functions.md),
  roadmap 1.9.286).
- `binom(n, k)` is 0 where k + 1 or n − k + 1 is 0 or a negative whole number; it was
  NaN at `binom(5.0, 7.0)` and `binom(5.5, -2.0)` and 6.5e85 at `binom(-61.75, 1061.25)`.
  `binom(99.5, 5000.0)` is 1.46e-215, where it was 0, and `binom(0.0, 2.0)` is +0.0
  ([Helpers](docs/reference/special-integrals-and-polynomials.md), roadmap 1.9.290, 1.9.291
  and 1.9.299).
- `poch(z, m)` at a whole z of 0 or less and a whole m past 64 in size gave NaN, such
  as `poch(-96.0, 85.0)`, −2.48e142; `polygamma(n, x)` at a negative subnormal x gave NaN for
  ∞ ([Gamma and beta functions](docs/reference/special-gamma-functions.md), roadmap 1.9.295
  and 1.9.296).
- `eval_chebyu` and `eval_hermitenorm` gave NaN where their value is past the `f64`
  range, such as `eval_chebyu(28, 1.0e80)`, ∞
  ([Orthogonal polynomials](docs/reference/special-integrals-and-polynomials.md), roadmap
  1.9.293).
- Two fields, methods or enum members of one name in a class are an error naming the
  name twice, as two top-level definitions of one name are; two methods of one name stopped in
  clang with a message calling it a bug in baryon (roadmap 1.9.300).
- A comprehension whose target stores into the dict its clause goes over, as
  `[key for key, counts[key + 1] in counts.items()]`, is refused as the same `for` statement is;
  it built and grew the dict on every pass, so it never ended (roadmap 1.9.301).
- A struct that holds itself drops in Python's order again: its `__del__` on the whole
  value, then its fields in declared order, a link's whole chain where the link is declared. The
  looped drop had dropped every other field first, and a struct held by value inside it ran its
  `__del__` with its links already `None` ([Structs](docs/reference/structs.md), roadmap 1.9.281
  and 1.9.283).
- A chain whose link sits in a union member or a `T | None` held by value, such as an
  expression tree, is freed in a loop; it overflowed the stack from 20,000 links
  ([Structs](docs/reference/structs.md), roadmap 1.9.282).

### Security

- Security: serde_json moves to 1.0.157 for advisory RUSTSEC-2026-0650, a stack overflow
  when parsing crafted JSON, and pin-project-lite moves off a yanked 0.2.17 to 0.2.19. Baryon
  uses serde_json in its language server and build tools, not in compiled programs (roadmap
  0.6.1).
- Security: serde, serde_core and serde_derive move off the yanked 1.0.229 to 1.0.230. Baryon
  uses serde in its language server and build tools, not in compiled programs (roadmap 1.9.303).

### Decisions made for this release

Decisions [0063](docs/decisions/0063-drop-hooks.md),
[0067](docs/decisions/0067-library-overloading.md),
[0068](docs/decisions/0068-struct-init.md),
[0070](docs/decisions/0070-baryon-logo.md),
[0071](docs/decisions/0071-optimize-api.md),
[0072](docs/decisions/0072-builtin-declarations.md),
[0073](docs/decisions/0073-elementwise-functions.md),
[0074](docs/decisions/0074-transpose-and-reshape-views.md),
[0075](docs/decisions/0075-statement-level-exclusivity.md),
[0076](docs/decisions/0076-structs-that-hold-themselves.md),
[0077](docs/decisions/0077-callable-modes.md) and
[0082](docs/decisions/0082-warnings.md) were accepted since 0.3.0; the
[decision index](docs/decisions/README.md) lists each with its status.

- Decision 0072 accepts `@builtin` declarations in standard-library files (idea I.501, card
  80): a function the runtime implements will be declared with its signature and checked as
  any call is, built after 0.4.0 as row 1.13.21. Nothing a program writes changes. Compile-time
  loops over a struct's fields (idea I.508) will be decided when JSON (row 3.29) is planned
  (card 81).

### Known limits

- [What builds today](docs/reference/status.md) lists what is not built yet.
- A few `special` functions part from SciPy at extreme parameters, each documented under
  [Accuracy](docs/reference/special-functions.md#accuracy): the hypergeometric functions give NaN
  past about 1.7e7, Bessel functions of order past 2²⁴ give Debye's limit where SciPy gives NaN,
  Mathieu functions raise `ValueError` for `q` above 2⁴⁶, and `fdtri` with an infinite or
  non-positive shape gives NaN or ∞. Formulas for large parameters are planned (roadmap 3.18.18).
  `hyp1f1` with b above 0 and a − b of 2 or 3 gives ±∞ where the value is 0 at x below about
  −1e250, where SciPy gives NaN (roadmap 3.18.36).
- [Where the special functions are accurate](docs/reference/special-ranges.md) states, for every
  function of `special`, the range where it meets its tolerance and what it gives outside it;
  widening those ranges is planned after 0.4.0 (roadmap 3.18.21 to 3.18.36).
- Built-ins and operators on a value of a type parameter that is unbounded or bound by a
  protocol, such as `abs(v)` or `for x in v`, and `abs`, `str`, `//`, `divmod` and `**` on a
  `Number` or `Float` one, stop the build with an error that names the form and roadmap 1.7.32,
  which plans checking them for each type a call fixes.
- `xs.pop(i)` with an index (roadmap 1.9.427), `in` on a tuple, `min` and `max` of one,
  ordering tuples with `<`, and `.copy()` on a struct that is not `Copy` (roadmap 1.9.428) are
  compile errors that name them as not built yet.
- `groupby`, `merge` and `read_csv` are slower than pandas on large tables, and every DataFrame
  operation runs on one core.
- No packages outside the standard library, no interop with Python or C++, and no REPL yet.

## 0.3.0: missing values, CSV files and SciPy's special functions

The first release since 0.1.0 to be published: 0.2.0 was prepared but never published, and the chief
designer folded it into this one on 2026-11-21, so 0.3.0 holds everything in the 0.2.0 notes below
and the 143 changes merged since, among them missing values in arrays and tables, CSV files, the
rest of SciPy's special functions, numerical integration, and the fixes from two bug sweeps. [What
builds today](docs/reference/status.md) lists, chapter by chapter, what the compiler does not build
yet. Please [open an issue](https://github.com/Baryon-Lang/Baryon/issues) for anything wrong,
unclear or missing, with what `baryon --version` prints.

### Platforms and install

As in the 0.2.0 notes below: Linux on x86_64 with glibc 2.35 or newer and `clang` 15 or newer, and
macOS 13.5 or newer on Apple silicon. Download `baryon-0.3.0-x86_64-unknown-linux-gnu.tar.gz` or
`baryon-0.3.0-aarch64-apple-darwin.tar.gz` as the [beginner's
guide](docs/guide/README.md#1-install-baryon) shows, or build from source with `cargo`. Each archive
holds both licenses, `THIRD-PARTY-NOTICES.md` and `CRATE-LICENSES.md`.

### Missing values

A value that is absent is `None`, kept apart from the float `NaN`, as pandas keeps them apart
([missing values](docs/reference/missing-values.md)).

- **Arrays with gaps**, `Array[T | None, 1]` of numbers, `bool`s or text: built from a
  `list[T | None]`, read and assigned by position, mask or list of positions, looped over, with
  `isna`, `notna`, `dropna` and `fillna`; sums, means, `min`, `max`, `var` and `std` that skip
  `None`; arithmetic, `**`, bitwise operators on whole numbers and in-place operators, where
  `None` on either side gives `None`; [comparisons](docs/reference/missing-comparisons.md) and
  masks combined with `&`, `|`, `^` and `~`; `any`, `all`, `argsort`, `unique` and `nunique`; and
  `print` in pandas's form, also inside tuples, lists, dicts and unions.
- **Columns with gaps** in a `DataFrame`, a field `bid: f64 | None`
  ([missing values in a DataFrame](docs/reference/missing-values-in-frames.md)): built, chosen,
  sorted with `na_position=`, grouped, joined, stacked, compared, described and printed;
  `df.dropna()` with `how=` and `subset=`, and `df.fillna()`.

### DataFrame

- **[CSV files](docs/reference/csv-files.md)**: `DataFrame.read_csv(path)` into a frame whose
  columns the type names, of `f64`, `f32`, every whole number type, `bool` and text, with gaps
  where a cell is empty, and `df.to_csv(path)`.
- **Joins**: `merge` with `how="left"`, `"right"` and `"outer"`, whose rows without a partner hold
  `None`, and with `left_on=`, `right_on=` and `suffixes=`.
- **Grouping**: `size` and `nunique` in `groupby(...).agg(...)`.
- **pandas's arguments** on summaries and `sort_values`, `assign` of one value for every row, and
  `drop` and `rename` with `axis=1` or `axis="columns"`.
- **Speed**: sorting float and integer keys in about n steps, and `read_csv` reading number cells
  where they lie instead of copying each one, 7.7 s to 4.0 s for 10 million rows (#556). The
  [DataFrame guide](docs/guide/dataframes.md#how-fast-is-it) compares nine operations on 10
  million rows with pandas and Polars: Baryon is ahead of pandas in five and behind in
  `groupby`, `merge`, missing values and `read_csv`.

### Numerical libraries

- **[Special functions](docs/reference/special-functions.md)**: SciPy's special functions beyond
  the gamma family and the error functions: Bessel functions of whole, real and spherical order,
  Airy, Kelvin and Struve functions; incomplete gamma and beta functions; distribution functions,
  Kolmogorov's and Owen's T; exponential integrals, zeta, the dilogarithm and Lambert W; elliptic
  integrals and Jacobi's elliptic functions; orthogonal polynomials and spherical harmonics; the
  nodes and weights of Gauss quadrature; the confluent and Gauss hypergeometric functions;
  parabolic cylinder, Mathieu and spheroidal wave functions; and the everyday helpers and
  counting functions. Each is tested against high-precision values. A new
  [guide](docs/guide/special-functions.md) works through four physics problems with them and
  compares their speed with SciPy's.
- **[Numerical integration](docs/reference/integration.md)**
  ([decision 0065](docs/decisions/0065-integrate-api.md)): `integrate.quad` on finite and infinite
  intervals, QUADPACK's QAGS, QAGI and, with `points=`, QAGP; and the fixed rules `trapezoid`,
  `cumulative_trapezoid`, `simpson` and `romb`, with SciPy's bits.
- **[Interpolation](docs/reference/array-functions.md#interpolation)**: `Array.interp`, NumPy's
  one-dimensional linear interpolation, with NumPy's bits. The rest of `scipy.interpolate` is
  planned ([decision 0069](docs/decisions/0069-interpolate-api.md)).
- **Matrix products through BLAS**: with
  [`--blas`](docs/reference/commands.md#matrix-products-through-blas), `@` of two `f32` or `f64`
  matrices calls the system's BLAS, such as OpenBLAS or Accelerate.
- **FFT** of any length whose prime factors are small, through a mixed-radix transform.
- **`f64x2.of(x)`** builds a double-double float from an `f64`.

### Files and compression

- `gzip.open` in the binary and text modes, and `lzma.open` to read xz and `.lzma` files as bytes
  or text.
- `text.encode()` into an `Array[u8, 1]` of UTF-8 bytes, and `data.decode()` back
  ([decision 0064](docs/decisions/0064-utf-8-text-from-bytes.md)).
- NetCDF files stream their definitions instead of loading the whole file, and write values in
  place.
- `byplot` compresses the images inside SVG files with `zlib`.

### New in the language

- **Variadic generics** ([extra arguments for a
  callback](docs/reference/function-types.md#extra-arguments-for-a-callback)): a type parameter
  `*Ts` that stands for a list of types, and `f(*args)` on a tuple, so a library can pass a caller's
  extra arguments on to a callback, as `quad(f, a, b, args=(k,))` does.
- **Converting to a type parameter**, `T(x)`, and type arguments written on a struct's
  constructor, `Box[f64]([])`
  ([decision 0066](docs/decisions/0066-converting-to-and-naming-type-parameters.md)).
- **A struct called like a function** through its `__call__` method.
- **A list written with `None`** and no annotation takes its type from the other elements.
- **A local that holds a function** can be annotated and called.
- **`match` captures** that borrow a read-only subject.
- **Standard-library modules split into files** re-export their names
  ([decision 0062](docs/decisions/0062-standard-library-reexports.md)).

### Fixed

- The two known bugs of 0.2.0: a false "moved" error on `entry.name` in a `for` loop over paths,
  and a `try` that reuses one name in two `except ... as` clauses (#439).
- Array arithmetic: integer and true division, and `min` and `max` of `bool` arrays (#443).
- A `Callable` called inside a `prange` loop (#485), a local that holds a function outside
  generic code (#471), and an optional frame read after it was checked (#509).
- `**` on a value whose type is a parameter bound by `Float`, which passed the checker and then
  stopped the build (#555).
- Shortest float text breaks ties to the even digit, as Python does (#524), and an f-string
  writes any value as `print` does (#513).
- Mistakes that reached the backend and failed there are now compile errors that say what is
  wrong: `Array.zeros` of a union, callbacks decision 0026 leaves out, calls on type parameters
  the checker cannot type, members a standard module lacks, a non-integer index, `None` in an
  in-place operator, shifts and bitwise operators on arrays that are not whole numbers, type
  arguments that break their bounds or are written on built-in constructors, and values or
  number conversions a type parameter cannot show, `=`, `!r` and `!a` in f-strings, and tuples
  and dicts that hold the bare type `None` (#559).

### Decisions made for this release

Decisions [0062](docs/decisions/0062-standard-library-reexports.md),
[0064](docs/decisions/0064-utf-8-text-from-bytes.md),
[0065](docs/decisions/0065-integrate-api.md),
[0066](docs/decisions/0066-converting-to-and-naming-type-parameters.md) and
[0069](docs/decisions/0069-interpolate-api.md) were accepted since 0.2.0; the
[decision index](docs/decisions/README.md) lists each with its status.

### Known limits

- [What builds today](docs/reference/status.md) lists what is not built yet, among them Parquet
  files, writing HDF5 files, `df[mask] = ...`, `concat` of frames with different columns, `quad`
  with `weight=`, `solve_ivp` and the rest of `scipy.interpolate`.
- A list of only `None` with no type written, `[None, None]`, passes `baryon check` but fails when
  building (roadmap idea I.74). Write its type, such as `list[f64 | None]`.
- `groupby`, `merge` and `read_csv` are slower than pandas on large tables, and every DataFrame
  operation runs on one core.
- No packages outside the standard library, no interop with Python or C++, and no REPL yet.

## 0.2.0: Linux and macOS, real data and the first libraries

Never published: its notes are kept here because 0.3.0 is the first release to carry these
changes.

Cut early, on the chief designer's call of 2026-11-13, as the first run of the full release process;
the two-week schedule continues from it (roadmap R.5 and R.6). It holds everything merged to `main`
since 0.1.0: the Linux and macOS checkpoint (R.2), the real-data checkpoint (R.3), the native
numeric and data libraries that followed, and every fix since, among them the double frees closed
by #175 and #176.

The second release, and the first to download and use without building the compiler: prebuilt
`baryon` archives for Linux and macOS, programs written the way the reference describes them
without the 0.1.0 workarounds, files and other programs, and libraries for arrays, linear algebra,
statistics, data files, tables, plots and compression, written in Baryon. `baryon check` knows the
whole of version 0 of the language, and the compiler builds most of it.
[What builds today](docs/reference/status.md) lists, chapter by chapter, what it does not build
yet. Please [open an issue](https://github.com/Baryon-Lang/Baryon/issues) for anything wrong,
unclear or missing, with what `baryon --version` prints.

### License

Baryon is now dual-licensed: Apache-2.0 OR MIT, at your choice, as most Rust projects are
([decision 0055](docs/decisions/0055-dual-license.md)). 0.1.0 was Apache-2.0 only. Third-party
content the compiler carries, such as the font `byplot` draws text in, is listed with its license
in [`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md). Each archive holds both licenses, those
notices, and `CRATE-LICENSES.md`, the licenses of the Rust crates compiled into `baryon` and
`libruntime.a`.

### Platforms

| Platform | Needs |
| --- | --- |
| Linux on x86_64 with glibc 2.35 or newer: Ubuntu 22.04, Debian 12, Fedora 36 and later | `clang` 15 or newer (`sudo apt install clang-15` on Ubuntu 22.04, whose default is 14) |
| macOS 13.5 or newer on Apple silicon | The Command Line Tools 15 or newer, from `xcode-select --install` |

`clang` 15 is the floor because the LLVM backend writes opaque pointers
([decision 0020](docs/decisions/0020-llvm-backend-emits-text.md)). Both platforms are tested in CI
on every change. The release is tested on Ubuntu 22.04 and macOS 15; macOS 13.5 is the oldest
version whose `clang` is new enough, but no older Mac has run this release yet. Intel Macs and
musl Linux such as Alpine have no download and build from source. Windows is the next platform
(roadmap R.4).

### Install

The [beginner's guide](docs/guide/README.md#1-install-baryon) shows both ways:

- **Download** `baryon-0.2.0-x86_64-unknown-linux-gnu.tar.gz` or
  `baryon-0.2.0-aarch64-apple-darwin.tar.gz` from the release, with `curl` so macOS does not
  quarantine it, check it against its `.sha256` file, unpack it and put the directory on your
  `PATH`. `baryon` and the runtime library `libruntime.a` travel together in it. Before the
  archives are attached, the release workflow unpacks each on a fresh machine without Rust and
  builds, runs and tests the example programs and the guide's first program with it, in debug and
  `--release`, and checks that a missing `clang` gives the message that says how to install it.
- **Build from source** with `cargo`, as in 0.1.0.

### New in the language

- **Traits** ([decision 0031](docs/decisions/0031-traits-are-protocols.md)): declare one as a
  `Protocol` class, implement it by naming it as a base, and bound a type parameter with it,
  `[T: Body]`; calls resolve when compiling, with no run-time cost. `Embed[T]` fields reach an
  embedded struct's fields and methods through the outer one.
- **Sum types** ([decision 0032](docs/decisions/0032-sum-types-are-unions-of-structs.md)): unions
  of structs, `Circle | Square`, with class patterns in `match`, and methods and trait bounds on
  them.
- **A struct's methods called through its class**, `Point.origin()`, generic structs included,
  `Pair.both(1.5)` or `Pair[i64].both(2)`.
- **`with` and `for` on your own classes**
  ([decision 0053](docs/decisions/0053-with-and-for-on-user-classes.md)): `with` works on any class
  with `__enter__` and `__exit__`, and `for` on any class with `__iter__` and `__next__`.
- **Optional arguments of any type**: an `Array` or a `str` passes where a read-only parameter
  takes `T | None`, as `yerr=errors` does.
- **Array slices**: `a[i:j]`, `a[i:j:k]` and `a[:, k]` are views that copy nothing. Read them,
  pass them to read-only and `InOut` parameters, use them in whole-array arithmetic, and assign
  into them with `=` and `+=`, including `forces[a:b] += v` in a `prange` loop with
  `accumulate=`.
- **Arrays as NumPy has them**: [broadcasting](docs/reference/array-arithmetic.md#broadcasting)
  between arrays of different ranks, new axes with `None`, comparisons that give arrays of `bool`s,
  `a[mask]` and `a[positions]`, `sum`, `min` and `max` along an axis, `mean`, `var` and `std` with
  NumPy's bits, `argsort`, `unique` and `nunique`, the matrix product `@`, and `print(a)` in
  [NumPy's form](docs/decisions/0033-printing-arrays.md).
- **Arrays of text**, `Array[str, 1]` ([text arrays](docs/reference/text-arrays.md)): built from a
  list, sliced, masked, compared, sorted, searched with `in` and printed as NumPy prints them.
- **Complex numbers**: `complex128` (`complex`) and `complex64`, `2j` literals, arithmetic,
  `z.real`, `z.imag`, `z.conjugate()`, `abs(z)`, `complex(re, im)`, `print` and f-strings, with
  CPython's results bit for bit. Division by zero gives IEEE infinities and NaNs, as NumPy does,
  where Python raises.
- **Statements**: `for` over arrays, tuples, lists, `enumerate`, `zip` and `reversed`, a `range`
  step known only at run time, `**` and `**=` on integers, and nested unpacking `a, (b, c) = e`.
  `raise ... from` is rejected with a clear error
  ([decision 0034](docs/decisions/0034-no-error-chaining.md)).
- **Generics**: methods of generic structs, a `Callable` parameter passed on to another call or
  kept in a local, default parameter values computed at each call
  ([decision 0027](docs/decisions/0027-default-parameter-evaluation.md)), and `[T: Float]`
  functions that call `math` and divide.
- **`print` of every value**: `None`, optional values, tuples, enum members as `Phase.GAS`,
  structs as `Type(field=value, ...)`, lists and dicts as Python writes them, arrays as NumPy
  writes them, with the `sep=`, `end=`, `file=` and `flush=` keywords.
- **Reproducible floating point**: float sums and products in a `simd` loop add in 8 fixed lanes,
  `a.sum()` adds in NumPy's pairwise order, and scalar float loops are vectorized only in their
  written order, so a program gives the same bits on every machine.
- **Integer overflow** panics in debug builds, generic code, whole-array arithmetic and integer
  `sum`, `dot` and `@` included, and wraps with `--release`
  ([decision 0030](docs/decisions/0030-integer-overflow.md)).

### New in the standard library

Every library below is written in Baryon or the runtime from its specification, with no outside
library at run time, and keeps the Python or NumPy names its users already know.

- **Core**: the rest of Python's `math` for real numbers, `math.fsum`, and
  [`f64x2`](docs/decisions/0051-double-double-floats.md), a double-double float of about 32
  digits; `str` methods, indexing and slicing, `int(text)` and `float(text)` raising
  `ValueError`; lists of any type with slices and comprehensions; `dict`
  ([decision 0035](docs/decisions/0035-dict.md)); `sorted`, `round(x, digits)`, `min`, `max` and
  `sum` of lists.
- **[Files and processes](docs/reference/files-and-processes.md)**
  ([decision 0036](docs/decisions/0036-files-and-processes.md)): `sys.argv`, `sys.exit`, the
  environment, read only; text files with `open`, `with` and `for line in f`; the standard streams
  and `input`; `pathlib.Path` and the directory functions of `os`; `subprocess.run` with no shell;
  one `OSError` with `os.ErrorKind`.
- **[Linear algebra and FFT](docs/reference/linear-algebra.md)**
  ([decision 0040](docs/decisions/0040-linear-algebra-and-fft.md)): `linalg.solve`, `lu_factor`,
  `lu_solve`, `det`, `inv`, `cholesky`, `qr`, `eigh`, `eigvalsh`, `svd`, `svdvals`, `eig` and
  `eigvals`, at `f64` and most at `f32`, raising `LinAlgError`; `fft`, `ifft`, `rfft`, `irfft`,
  `fftfreq`, `rfftfreq` and the two-dimensional transforms.
- **[Statistics](docs/reference/statistics.md)** ([decision
  0042](docs/decisions/0042-statistics.md)): `stats.median`, `quantile`, `percentile`, `average`,
  `histogram`, `cov` and `corrcoef`, with NumPy's bits.
- **[Special functions](docs/reference/special-functions.md)**
  ([decision 0054](docs/decisions/0054-scipy-module-names.md)): a top-level `special` module with
  SciPy's gamma family (`gamma`, `gammaln`, `loggamma`, `digamma`, `polygamma`, `beta`, `poch` and
  more) and error functions (`erf`, `erfc`, `erfcx`, `erfinv`, `ndtr`, `ndtri`, `dawsn` and more),
  tested against high-precision values. The rest of SciPy's special functions follow (roadmap
  3.18).
- **[Data files](docs/reference/data-files.md)**: text tables with `Array.loadtxt` and `savetxt`,
  raw arrays with `Array.fromfile` and `a.tofile`, NumPy's `.npy` with `Array.load` and `save`
  ([decision 0043](docs/decisions/0043-array-data-files.md)); FITS images and headers with
  `fits.getdata`, `getheader` and `writeto` ([decision
  0044](docs/decisions/0044-fits-images-and-headers.md)); NetCDF classic files read and written
  through `netCDF4.Dataset`, and NetCDF-4 files read, compressed variables included, ([decision
  0047](docs/decisions/0047-netcdf-classic-files.md)); HDF5 files read through `h5by.File`
  ([decision 0052](docs/decisions/0052-hdf5-files.md)).
- **[DataFrame](docs/reference/dataframes.md)** ([decision 0045](docs/decisions/0045-dataframe.md)):
  a table whose schema is part of its type, `DataFrame[S]`, built from arrays or rows, with
  number, `bool` and text columns; rows chosen by mask, slice, `head` and `tail`; columns chosen,
  assigned, dropped and renamed; `sort_values`, `groupby(...).agg(...)`, the inner `merge`,
  `concat`, `drop_duplicates`, `value_counts` and `describe`; printed as pandas prints it.
- **[Plotting](docs/reference/plotting.md)** ([decision 0046](docs/decisions/0046-plotting.md)):
  `import byplot as plt` with matplotlib's names: line and scatter plots, bars, histograms, error
  bars, filled areas, images with colormaps and colorbars, contours, logarithmic axes, grids of
  plots, legends and text, saved as SVG, PNG or PDF.
- **[Compression](docs/reference/compression.md)**
  ([decision 0049](docs/decisions/0049-compression.md)): `zlib` and `gzip` in both directions,
  `zlib.decompressobj`, `compression.zstd` and `bz2` in both directions, and `lzma.decompress`.

### Faster programs and faster builds

- **Faster compiled code**: whole-array temporaries fused into the statement that reads them,
  arrays updated in place, bounds checks made once per loop, unit-stride inner loops, number locals
  kept in registers, and `@` run row by row. The [benchmark suite](bench/README.md) compares each
  kernel with its C++ and Fortran twin; the slowest is now within about 1.5 times of
  `gfortran -O3`.
- **Faster builds** ([decision 0048](docs/decisions/0048-debug-builds-compile-fast.md)): debug
  builds compile at `-O0`, in parallel modules, linked with `lld` where it is installed;
  `--timings` prints each stage's time. [`baryon watch`](docs/reference/commands.md#baryon-watch)
  keeps the package loaded and rebuilds it on each save, reusing the machine code of what did not
  change ([decision 0050](docs/decisions/0050-incremental-builds.md)).

### Learning Baryon

The [beginner's guide](docs/guide/README.md) is now the first of four pages of "How to code in
Baryon": a [language tour](docs/guide/language-tour.md),
[arrays and numbers](docs/guide/arrays-and-numbers.md), and
[data, files and plots](docs/guide/data-files-and-plots.md). CI builds and runs every example in
them and checks what it prints, so they cannot drift from the compiler.

### Editor support

`baryon lsp` shows a name's type and documentation on hover, goes to a definition across a
package's modules, completes names, members, fields and methods, shows inlay hints for inferred
types, and renames a name everywhere it is used. The [VS Code extension](editors/vscode/README.md),
now version 0.3.0, runs one test from the editor with `baryon test -k`, and the
[setup guide](docs/guide/vscode.md#10-debug-it) shows how to debug a program from VS Code.

### Fixed

- Double frees of a dict key read from a variable and of tuple parts (#175, #176), and the other
  memory-safety bugs found by the new ownership sweep, which builds every kind of owned value
  through every place a program can own, borrow, move or drop one and runs it under Valgrind on
  Linux in CI (#306, #311, #315, #352, #368, #375).
- An `InOut` argument must now have exactly its parameter's type: a `str` no longer passes as an
  `InOut[str | None]`, which the function could set to `None`
  ([values and references](docs/reference/values-and-references.md)). This closes a memory-layout
  bug (#411).
- A conditional expression that is only lent, such as `f(a if c else b)` where one branch names a
  variable whose value moves, is now a compile error instead of a use-after-free (#368).

### Decisions made for this release

Decisions 0031 to 0061 were accepted between the two releases; the
[decision index](docs/decisions/README.md) lists each with its status. Those that shape what comes
next, not built yet: operators on your own types through Python's dunder methods
([0058](docs/decisions/0058-operators-are-dunder-methods.md)), physical units checked at compile
time first ([0059](docs/decisions/0059-units-compile-time-first.md)), C++ interop as a C-shaped
subset ([0056](docs/decisions/0056-cpp-interop-is-a-c-shaped-subset.md)), TLS from the operating
system ([0060](docs/decisions/0060-tls-from-the-operating-system.md)), and AstroBaryon shipped with
Baryon ([0061](docs/decisions/0061-astrobaryon-ships-with-baryon.md)). The VS Code extension stays
a `.vsix` attached to each release, not on the Marketplace
([0057](docs/decisions/0057-vscode-extension-stays-a-vsix.md)).

### Known limits

- [What builds today](docs/reference/status.md) lists what `baryon check` accepts that the compiler
  does not build yet, such as CSV and Parquet files, missing values in tables, writing HDF5, and
  most of the libraries SciPy users expect beyond `special`. Each is reported as an error that names
  it, never miscompiled.
- Two bugs found while checking the documentation stay open: in a `for` loop over a list of paths,
  reading `entry.name` gives a false "moved" error (roadmap 1.9.31), and a `try` cannot reuse one
  name in two `except ... as error` clauses, which Python allows (1.9.32).
- No packages outside the standard library, no interop with Python or C++, and no REPL yet.
- Speed: the benchmark kernels run within about 1.5 times of `gfortran -O3`; within 5% is the
  Phase 1 gate, still ahead.

## 0.1.0: review release, 2026-11-09

The first release, made so that people outside the project can try the language and review its
documentation, code and design. It is a prototype: `baryon check` knows the whole of version 0 of
the language, but the compiler builds only part of it into programs. Reports of anything wrong,
unclear or missing are the point of this release: please
[open an issue](https://github.com/Baryon-Lang/Baryon/issues), and paste what
`baryon --version` prints into it.

### Where to start

- [Beginner's guide](docs/guide/README.md): install `baryon`, run a first program, let the
  compiler catch a mistake, write tests, and simulate a mass on a spring.
- [Coding Baryon in VS Code](docs/guide/vscode.md): set up the editor and write, run and test a
  first program in it.
- [What builds today](docs/reference/status.md): exactly which parts of the language this release
  compiles.
- [Language reference](docs/reference/README.md) and
  [differences from Python](docs/reference/differences-from-python.md): the language itself.
- [Decision records](docs/decisions/README.md): why it is designed this way.

CI builds and runs every program in both guides exactly as written, on macOS (Apple silicon) and
Linux.

### The `baryon` command

[The `baryon` command](docs/reference/commands.md) documents each one.

| Command | What it does |
| --- | --- |
| `baryon check <directory>` | Reports every syntax, module, name, type, ownership and parallel-loop error in a package, with Rust-style messages |
| `baryon build [--release] <directory> <output>` | Compiles a package through LLVM and `clang` into a native executable that starts at `main` in `main.byn` |
| `baryon run [--release] <directory>` | Builds and runs a package in one step |
| `baryon test [--release] <directory>` | Runs every `@test` function and reports which passed, cargo-style |
| `baryon doc <directory> <output>` | Writes the package's documentation strings as Markdown pages |
| `baryon lsp` | A language server that publishes `baryon check`'s diagnostics as the user types |
| `baryon --version`, `baryon --help` | Print the release, `baryon 0.1.0`, and the usage line |

### What compiles

[What builds today](docs/reference/status.md) is the full list. In short:

- Numbers of every width with Python's mixing rules, `bool`, `str` with f-strings and Python's
  escapes, tuples, optional values `T | None`, structs, enums, `match`, `Final` constants, and
  constants and functions read through their module.
- Generic functions, compiled once per type they are called at, and functions passed as
  arguments to a `Callable` parameter, compiled once per function passed so calls inline.
- Lists of numbers and other copy types: `[a, b]`, `append`, `len` and bounds-checked indexing.
- The `math` functions and constants (`sqrt`, `exp`, `log`, `sin`, `cos`, `pow`, `pi`, `e`,
  `tau`, `inf`, `nan`), `abs`, `round`, and the reproducible random number generator
  `random.Philox` with `uniform()`.
- Ownership as the reference describes it: moves, copies, read-only borrows, `InOut` and `Owned`
  parameters, and every value destroyed on every path out of a function.
- Errors: `Raises`, `raise`, `try` and `except`, and panics that report their location and a
  backtrace of `.byn` lines.
- Arrays: `Array` on the heap and `Fixed` inline, `Array(values)` from a list, bounds-checked
  indexing, `shape` and `size`, whole-array arithmetic, and a pairwise floating-point `sum` that
  matches NumPy.
- Parallel and vector loops: `prange` over a thread pool, with inferred reductions that combine
  in a fixed order, so results are reproducible; `accumulate=` for loops that add into shared
  arrays, including struct fields such as `atoms.forces`; and `simd` loops, which ask LLVM to
  vectorize.
- All five [example programs](docs/examples/README.md) build and run: a heat equation solver,
  Lennard-Jones molecular dynamics, the Lorenz system with Runge-Kutta, conjugate gradient, and
  Monte Carlo estimation of pi. A test checks what each prints against an independent NumPy run
  of the same steps, and they agree to every printed digit.

### Fixed during review testing

Testing the release before the tag turned up these, all fixed (roadmap 1.9.15):

- `baryon --version` (or `-V`) and `baryon --help` (or `-h`, `help`) print the release and the
  usage line, with exit status 0 (#116).
- Clearer checker errors: a method or member that does not exist on `str`, a number or a tuple
  is reported by `baryon check` instead of failing at build, and `y = None` followed by `y = 3`
  suggests declaring `y` optional (#116).
- A module-level `N = 10` gets the module-level variable error with a note to write `Final`
  (#114).
- `abs` builds, with Python's results for `-0.0` and `nan`; `a.size` and `a.shape[k]` build
  (#114).
- Methods of a generic struct and `float("nan")` are reported as not built yet instead of failing
  inside the backend or `clang` (#114).
- `Array.zeros` of a `Copy` struct zeroes every field; `zeros` and `ones` of an enum, whose
  members are not numbers, are reported instead of picking a member (#112).
- String literals and f-string text take Python's backslash escapes and raw strings (#115).
- A literal assigned to a field or element takes that place's type, so `p.w = 1.5` works on an
  `f32` field (#115).
- Constants and enum members read through their module, `units.G` and `units.Phase.GAS`, build
  (#115).

### Editor support

The [VS Code extension](editors/vscode/README.md) (version 0.2.0) opens `.byn` files as Baryon,
highlights them with VS Code's Python grammar plus Baryon's own types and loop functions, and
runs `baryon lsp` so errors are underlined as you type. It installs from a `.vsix` file; it is not
on the Visual Studio Marketplace (roadmap decision D.16). Any other editor with a Language Server
Protocol client can run `baryon lsp` directly.

### Known limits

- Not built yet, though `baryon check` accepts them: complex numbers, array and list slices,
  `for` over an array or list, the matrix product `@`, `==`, `in` and `len` on `str`, `**` on
  integers, lists of non-copy types such as `list[str]`, methods of generic structs, and
  `print` of tuples, arrays and structs. [What builds today](docs/reference/status.md) has the
  full list. Each is reported as an error that says it is not built yet, never miscompiled.
- Integer overflow panics in a debug build, the default, and wraps around with `--release`
  ([decision 0030](docs/decisions/0030-integer-overflow.md)). Some operations are not checked
  yet and wrap in both, such as arithmetic in generic functions and integer `a.sum()`; the panic
  names the operator but not its operands. [What builds today](docs/reference/status.md) lists
  them.
- The language server reports diagnostics only: no go to definition, hover or completion yet
  (roadmap 1.16).
- Speed is not yet compared with the C++ and Fortran baselines in [`bench/`](bench/README.md).
  Running within 5% of Fortran is the Phase 1 gate, still ahead.
- Tested on macOS (Apple silicon) and Linux. Windows is untested.
- Open design questions that may change the language are listed under
  [Decisions needed](ROADMAP.md#decisions-needed) in the roadmap.
