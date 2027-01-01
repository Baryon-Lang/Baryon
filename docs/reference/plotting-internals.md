# The files under `byplot`

[`byplot`](plotting.md) draws through these internal files of the standard library. A program
cannot import them; this table is for those working on the library, and on the PNG and PDF
backends to come.

| Item | Does | matplotlib |
| --- | --- | --- |
| `XAxis(vmin, vmax, left, right, bottom, ticks, log, bare)` | The axis along the bottom of an axes, laid from `left` to `right` points at `bottom`, by the logarithm of the value when `log` is set, with the `Ticks` a program fixed or `None`, and without numbers when `bare` is set | `axis.XAxis` |
| `axes_base()`, `AxesBase` | An empty `AxesBase`: the artists, titles, ranges, scales, ticks and named categories, and the methods that set them. `Axes` embeds one | `axes._base._AxesBase` |
| `plot_format(fmt)`, `find_color(c)` | The line style, marker and color of a short form such as `"r--"`; a color's `#rrggbb`, or `""` for no color | `axes._base._process_plot_format`, `colors.is_color_like` |
| `view.points(artist)` | Where an artist's points fall on the page, those of `axhline` and `axvline` by fractions of the axes | `Artist.get_transform` |
| `YAxis(vmin, vmax, bottom, top, left, ticks, log, bare)` | The axis along the left of an axes | `axis.YAxis` |
| `axis.get_majorticklocs()`, `axis.get_minorticklocs()` | The tick positions, with as many intervals as fit the axis's length; minor ticks only on a logarithmic axis | `Axis.get_majorticklocs`, `Axis.get_minorticklocs` |
| `axis.draw(renderer)` | Draws the ticks, minor ticks shorter and thinner, their labels and the offset text; returns where the axis label goes | `Axis.draw` |
| `xaxis.draw_top(renderer)`, `yaxis.draw_right(renderer)` | The same along the top or the right edge, for attached axes | `XAxis.tick_top`, `YAxis.tick_right` |
| `RendererBase` | The trait every renderer has: the drawing calls below and `get_text_width_height_descent`. The drawing functions are generic over it, `[R: RendererBase]`, so `byplot` lays a figure out once for every format | `backend_bases.RendererBase` |
| `renderer_svg(width, height)` | An empty SVG drawing, sizes in points, with no clip rectangle yet; `renderer.set_clip(x, y, width, height)` sets the next, one for each axes | `backend_svg.RendererSVG` |
| `renderer.draw_path`, `draw_markers`, `draw_rectangle`, `draw_polygon`, `draw_text` | Draw lines, markers, in one color or each in its own, filled or not, rectangles, filled polygons and text, in points from the top left corner; `draw_text` draws a formula between dollar signs as `mathtext` lays it out | The renderer methods of the same names, `draw_path_collection` for polygons |
| `renderer.get_text_width_height_descent(text, size)` | About how wide a text is, and the height and depth of its line | `RendererBase.get_text_width_height_descent` |
| `renderer.tostring()` | The SVG file's text | What `savefig` writes |
| `Artist(kind, x, y, widths, color, linewidth, dashes, marker, markersize, label, alpha)` | One line, set of markers, set of bars, set of error bars, filled area or patch edge, as an axes keeps it; `kind` is `Kind.LINE`, `Kind.MARKERS`, `Kind.BARS`, `Kind.ERRORS`, `Kind.FILL`, `Kind.CONTOUR`, `Kind.FILLED`, `Kind.PATCH`, `Kind.ACROSS`, `Kind.UPRIGHT`, `Kind.COLUMN`, `Kind.ROW`, `Kind.BASED`, `Kind.LEVEL` or `Kind.UNSEEN` | `Line2D`, `PathCollection`, `BarContainer`, `LineCollection`, `FillBetweenPolyCollection` |
| `filled(x, y1, y2, color, alpha)`, `dashes(style, linewidth)` | Build `fill_between`'s artist; a line style's dash lengths | `Axes.fill_between`, `Line2D.set_linestyle` |
| `Patch(x, y, facecolor, edgecolor, linewidth, alpha)`, `outline_patch(x, y, fill, color, edgecolor, facecolor, linewidth, alpha)`, `add_patch_artists(artists, patch)` | A patch as its outline, closed loops with NaN between them; the patch of any outline, with matplotlib's default colors; the fill and edge artists `add_patch` draws | `patches.Patch`, `patches.PathPatch` |
| `Text(x, y, text, size, ha, va)` | A piece of text as an axes keeps it | `text.Text` |
| `axes_fields()`, `AxesFields` | An empty `AxesFields`, which embeds an `AxesBase` and holds the images and colorbars, with the methods that draw values over a plane | `axes._axes.Axes` |
| `axes_streams()`, `AxesStreams` | An empty `AxesStreams`, between `AxesPoints` and `AxesArrows`, with the methods that draw streamlines | `axes._axes.Axes` |
| `axes_arrows()`, `AxesArrows` | An empty `AxesArrows`, between `AxesStreams` and `AxesHexagons`, with the methods that draw arrows and their key | `axes._axes.Axes` |
| `axes_hexagons()`, `AxesHexagons` | An empty `AxesHexagons`, between `AxesArrows` and `AxesFields`, with `hexbin` | `axes._axes.Axes` |
| `make_honeycomb(x, y, gridsize, extent)`, `count_cells(comb, x, y, least)`, `reduce_cells(comb, x, y, c, made_of, least)`, `draw_hexagons(cells, image, view, renderer)` | Of `hexagons`: the two grids over the points, how many points or what of their values each cell has, and the cells on the page | `Axes.hexbin`, `collections.PolyCollection` |
| `ColorNorm`, `spread(norm, image)` | The trait of `PowerNorm`, `BoundaryNorm` and the other scales, which a new one implements; for those whose colors change little by little, turns the values of an `Image` into parts of such a scale, with the values its colorbar shows | `colors.Normalize` |
| `symlog_ticks(vmin, vmax, linthresh)`, `symlog_labels(ticks, vmin, vmax, linthresh)` | The ticks of a colorbar of `SymLogNorm`; their labels | `ticker.SymmetricalLogLocator`, `ticker.LogFormatterSciNotation` |
| `axes_boxes()`, `AxesBoxes` | An empty `AxesBoxes`, between `Axes` and `AxesPoints`, with the method that draws boxes and whiskers | `axes._axes.Axes` |
| `axes_points()`, `AxesPoints` | An empty `AxesPoints`, between `AxesBoxes` and `AxesErrors`, with the methods that draw markers | `axes._axes.Axes` |
| `make_spines()`, `draw_spines(spines, view, renderer)`, `Spine.at(view)` | Of `spines`: the four lines of the box of a new axes; draw them; where on the page one of them is | `spines.Spine` |
| `axes_errors()`, `AxesErrors` | An empty `AxesErrors`, between `AxesPoints` and `AxesStreams`, with the methods that draw error bars | `axes._axes.Axes` |
| `error_bars(x, y, low, high, across, color, capsize, alpha)`, `limits_of(count, lower, upper)`, `draw_limits(artist, view, renderer)` | Of `error_limits`: build `errorbar`'s bars, number which of them are limits, and draw the arrows of those | `Axes.errorbar` |
| `axes_contours()`, `AxesContours`, `ContourSet(levels, _first)` | An empty `AxesContours`, between `AxesFields` and `AxesMarks`, with the methods that draw contour lines and write on them; the lines of one `contour` | `axes._axes.Axes`, `contour.ContourSet` |
| `axes_groups()`, `AxesGroups`, `GroupedBars(bar_containers)` | An empty `AxesGroups`, between `AxesContours` and `AxesBars`, with the method that draws bars in groups; what it returns | `axes._axes.Axes`, `_GroupedBarReturn` |
| `axes_bars()`, `AxesBars` | An empty `AxesBars`, between `AxesGroups` and `AxesLevels`, with the methods that draw upright bars and stems | `axes._axes.Axes` |
| `axes_bar_parts()`, `AxesBarParts`, `BarContainer(datavalues, orientation, _middle, _start, _ends)`, `check_names(colors, labels, count)` | An empty `AxesBarParts`, between `AxesLevels` and `AxesHist`, which adds bars and writes on them; the bars of one `bar` or `barh`; the check of a list of colors and names | `axes._axes.Axes`, `container.BarContainer` |
| `draw_bars(artist, view, renderer)`, `bar_sides(artist, view)`, `is_based(kind)`, `is_bars(kind)` | Draws bars that each have a corner of their own; where their sides are on the page; whether an artist is such bars, or any bars | `patches.Rectangle` |
| `LevelLabels(lines, texts, size, color, spacing)`, `format_levels(levels)`, `percent_levels(format, levels)`, `draw_broken_lines(labels, view, renderer)`, `draw_level_labels(labels, view, renderer)` | What one `clabel` writes and on which lines; the text of each level; draws the lines with a break for each label, then the labels | `contour.ContourLabeler` |
| `zoom_frame(inset, outer)` | The frame around what an inset shows and its two lines | `inset.InsetIndicator` |
| `axes_levels()`, `AxesLevels`, `part(values, i, count, name)` | An empty `AxesLevels`, between `AxesBars` and `AxesBarParts`, with the method that draws level bars; the number of one bar among those given for all | `axes._axes.Axes` |
| `axes_hist()`, `AxesHist`, `given(some)`, `given_list(some)` | An empty `AxesHist`, between `AxesBarParts` and `AxesMarks`, with the methods that draw histograms; the array or the list a call gave for an argument, or an empty array | `axes._axes.Axes` |
| `axes_marks()`, `AxesMarks` | An empty `AxesMarks`, between `AxesHist` and `AxesTicks`, with the methods that draw steps, bands, lines and text | `axes._axes.Axes` |
| `axes_lines()`, `AxesLines` | An empty `AxesLines`, between `AxesTicks` and `AxesBase`, with `plot`, `loglog`, `semilogx` and `semilogy` | `axes._axes.Axes` |
| `axes_ticks()`, `AxesTicks` | An empty `AxesTicks`, between `AxesMarks` and `AxesLines`, with the methods that place, name and style ticks, and `grid` | `axes._axes.Axes` |
| `AxisInk(label, label_size, label_pad, major, minor)`, `TickInk(mark, name, size, length, width, pad)` | The colors and sizes of an axis's label, of its ticks and of their numbers | `Axis.set_tick_params`, `Axis.label` |
| `draw_layers(ax, span, view, xaxis, yaxis, renderer)` | Of `axes_layers`: draws the images, the marks and the grid of an axes whose place in the order of drawing is within `span` | `Axes.draw` |
| `draw_grid(lines, ticks, along_x, view, renderer)`, `draw_minor_grid(ticks, wanted, xaxis, yaxis, view, renderer)` | Draws the grid lines at one axis's ticks; those at the minor ticks of both | `Axis.grid` |
| `widened(ax, shown, ratio)` | The range shown, with one direction widened for `axis("equal")` | `Axes.apply_aspect` |
| `Layout`, `Linked`, `make_linked(grid, sharex, sharey, heights, widths)`, `linked_axes(grid, ncols, layout)` | Whether a figure's axes share anything; the axes of a grid as they share it | `sharex`, `GridSpec` |
| `linear_table(name, reverse)` | The colors of a colormap that runs evenly between a few | `LinearSegmentedColormap` |
| `Extra` | The union of what only some programs draw, so that others do not carry its code: `Arrows`, `Text`, `Annotation`, `StyledTicks`, `Steps`, `Points`, `LevelLabels`, `Streams`, `QuiverKey` | — |
| `TickStyle(major, minor, divided)`, `Marks(outside, inside, near, far)`, `restyled(marks, direction, near, far)`, `draw_tick_marks(styles, xaxis, yaxis, view, renderer)`, `minor_places(style, majors, minors, low, high, log)`, `between(majors, low, high)` | How the ticks of an axis stand; a change by `tick_params`; the ticks `axis` does not draw; an even axis's minor ticks | `Axis.set_tick_params`, `AutoMinorLocator` |
| `corners(marker, half)`, `draw_steps(bars, level, view, renderer)` | The corners of a star or a sideways triangle; the outline of a histogram | `MarkerStyle`, `Axes.hist` |
| `count_of(artists, kind)`, `place_of(artists, kind, which)`, `Points(which, sizes, plain)`, `point_sizes(s, count)`, `middle_size(sizes)`, `edge_color(edgecolors)`, `draw_points(points, artist, images, view, renderer)`, `scatter_edge(marker)` | How an `Extra` names its artist; the markers of a `scatter` with sizes or edges of their own; their sizes from areas, a legend's among them, their edges' color, and drawing them; an edge's usual width | `PathCollection` |

| `Annotation(text, xy, xycoords, textcoords, arrow, box, clipped)`, `check_annotation(note)`, `draw_annotation(note, view, renderer)` | One text of `annotate`, or of `text` with a box; panics on a style it lacks; draws it | `text.Annotation` |
| `round_box(left, top, right, bottom, corner)` | The points around a box with round corners, for a legend and for the box of a text | `patches.BoxStyle.Round` |
| `Curve(x0, y0, x1, y1, x2, y2)`, `connect(...)`, `cut_start(path, inside)`, `without_ends(path, a, b)`, `draw_line_arrow(...)`, `draw_simple_arrow(...)` | An arrow's path, a quadratic Bézier curve; the path between two points, without its part over the text and the gaps at its ends; the arrow with open, filled or bar heads; the arrow that is one shape | `patches.ConnectionStyle`, `patches.ArrowStyle` |
| `text_box(text, x, y, renderer)`, `draw_lines(text, box, renderer)` | The rectangle of a text of one or more lines, and its drawing | `Text._get_layout` |
| `Slanted`, `is_straight(x, y)`, `corners_of(x, y, rows, columns)`, `box_of(x, y)`, `draw_slanted(cells, image, view, renderer)` | Of `slanted`: the four-sided cells of a `pcolormesh` whose grid is not straight; tells such a grid; finds the corners and the range of the cells; paints them | `collections.QuadMesh` |
| `mesh_image(x, y, c, cmap, vmin, vmax, alpha, norm)`, `draw_mesh(mesh, view, renderer)`, `draw_warped(image, view, renderer)` | The `Image` of `pcolormesh`'s cells, with their edges; draws them through the axes' scale, their edges sharp; draws an `imshow` image that way on a logarithmic axis | `QuadMesh` |
| `Arrows`, `draw_arrows(arrows, images, view, renderer)`, `arrow_outlines(arrows, view)` | One `quiver`; draws it; each arrow's outline on the page, the width of their shafts and their scale | `quiver.Quiver`, `Quiver._make_verts` |
| `Quiver`, `QuiverKey`, `make_key(...)`, `draw_key(key, arrows, view, renderer)` | What `quiver` returns; the arrow and label of one `quiverkey`; builds it; draws it | `quiver.Quiver`, `quiver.QuiverKey` |
| `Tracing(density, minlength, maxlength, direction, broken, arrows)`, `Flow`, `stream_paths(x, y, u, v, starts, asked)`, `between_points(a, x, y)`, `even_steps(x, name)`, `across_of(x)`, `up_of(y)` | How `streamplot` was asked to follow lines; the velocity and the cells lines passed through; the lines, in grid coordinates; a grid's value between its elements; the checks of a grid | `streamplot.StreamMask`, `streamplot._integrate_rk12`, `streamplot.interpgrid` |
| `Streams`, `make_streams(x, y, paths, widths, width, color, asked, style, scale)`, `value_image(a, paths, cmap)`, `no_grid()`, `draw_streams(streams, images, view, renderer)` | One `streamplot`'s lines and arrows; builds them; the colors along them; an empty grid; draws them | `streamplot.StreamplotSet` |
| `plane(x, y, z)`, `counted(z)`, `band_image(levels, cmap, alpha)`, `band_colorbar(image, label, ticks, ticklabels, place)`, `curve_colorbar(image, label, ticks, ticklabels, place)` | The grid of 1-D axes; the axes of `Z` alone; `contourf`'s bands as a colorbar shows them, and that colorbar; the colorbar of an image that a stretch or a scale of colors made | `numpy.meshgrid`, `Colorbar` |
| `contour_set(x, y, z, levels, filled, colors, cmap, linewidth, alpha, artists)`, `contour_levels(z, intervals)`, `contour_lines(x, y, z, level)`, `contour_bands(x, y, z, lower, upper, lowest)` | Build `contour`'s and `contourf`'s artists; matplotlib's levels; one level's lines; one band's polygons | `ContourSet`, `ContourSet._autolev`, `contourpy`'s `mpl2014` |
| `cmap.to_hex(x)` | The color of `x` as `#rrggbb`, each channel rounded to the nearest byte | `colors.to_hex(cmap(x))` |
| `View(left, top, right, bottom, x0, x1, y0, y1, log_x, log_y)` | Where an axes sits, in points, the data range it shows and which axes are logarithmic; `view.to_x(x)` and `view.to_y(y)` map data to points, and `view.end_x(x)` and `view.end_y(y)` those of lines, areas and bars, where a value at or below 0 on a logarithmic axis lies past its low end | `Axes.transData` |
| `Figure(axes, nrows, ncols, figsize, title, title_size, subplotpars, layout)`, `fig.savefig(fname)` | A grid of axes, as `subplots` makes it, and its file | `figure.Figure` |
| `subplot_box(place, grid, params, across, down)` | The box, in points, of the cell at the row and column `place` of a `grid` in a figure `across` by `down` points | `GridSpec.get_grid_positions` |
| `SubplotParams(left, right, bottom, top, wspace, hspace)`, `default_params()` | Where the grid of axes lies in the figure | `gridspec.SubplotParams` |
| `extent(names)`, `Extent` | A renderer that draws nothing and keeps the box around what is not clipped, so labels are measured as they are drawn; the length of the titles and axis labels `names` is left out | `Artist.get_tightbbox` |
| `tight_edges(overhangs, grid, figure, heading, pads)` | The `SubplotParams` that leave room for every axes' `Overhang`, or `None` with a warning | `_tight_layout._auto_adjust_subplotpars` |
| `draw_axes(ax, cell, renderer)` | Finds an axes' ranges, places its box in its cell and draws all of it, then the axes attached to it over it | `Figure.draw`, `Axes.draw` |
| `joint_range(grid, members, along_x, log)` | The range that holds the data of several axes of a grid | `Axes.autoscale_view` of shared axes |
| `date_ticks(low, high, ahead)`, `days_since_1970(moment)` | The ticks of an axis of dates and their names, on a clock `ahead` of UTC; where a moment is on it | `dates.AutoDateLocator`, `dates.AutoDateFormatter`, `dates.date2num` |
| `Dated(along_x, ahead)`, `is_dated(ax, along_x)` | Marks an axis as one of dates, among an axes's extras; whether one is | `Axis.axis_date` |
| `shown_range(ax, along_x)` | The range an axes shows, which holds the data of the attached axes that share it | `Axes.get_xlim`, `Axes.get_ylim` |
| `check_format(fname)` | The format the file's extension names, `"svg"`, `"png"` or `"pdf"`; raises `savefig`'s `ValueError` for any other | `FigureCanvasBase.savefig`'s check |
| `save_axes(ax, fname)` | Writes a figure of one axes in the format the name picks | `Axes.savefig` |
| `renderer_pdf(width, height)` | An empty page `width` by `height` points, which takes the same calls as `RendererSVG`; `renderer.print_pdf()` gives its PDF file | `backend_pdf.RendererPdf` |
| `write_pdf(width, height, operators, images, smooth, opacities, font, used, math, signs)`, `code(place)`, `text_string(letter, value)`, `number(value)` | A one-page PDF file of drawing operators, images and the fonts; a character's code in the font; a character inside a PDF string; a number as PDF writes it | `backend_pdf.PdfFile` |
| `curves(glyph)` | A glyph's outline as lines and quadratic curves, for the PNG and PDF renderers | `ft2font`'s outline decomposition |
| `to_rgb(c)` | A color's red, green and blue, each from 0 to 1 | `colors.to_rgb` |
| `css_color(name)` | The `rrggbb` of a CSS color name, or `""`; `images` reads its names here too | `colors.CSS4_COLORS` |
| `draw_legend(artists, loc, layout, view, renderer)` | Draws a legend of the labelled artists at `loc`, `"best"` included | `legend.Legend` |
| `location_code(loc)` | matplotlib's number for a legend place: 0 for `"best"`, 1 to 10, or -1 | `Legend.codes` |
| `make_picture(X, origin, extent, alpha)`, `picture_bytes(X)`, `cell_color(image, i, j)`, `check_interpolation(interpolation)` | The `Image` of a picture with its own colors; colors from 0 to 1 as bytes; the color of one cell; the kind of blending `imshow` was asked for | `image.AxesImage`, `ScalarMappable.to_rgba` |
| `Image(data, cmap, vmin, vmax, extent, upper, log, alpha)`, `Colorbar(label, ticks, ticklabels, image)` | An image, and a colorbar, as an axes keeps it | `image.AxesImage`, `colorbar.Colorbar` |
| `make_point_values(x, y, c, cmap, vmin, vmax, alpha, norm)`, `point_colors(image)`, `first_color(image)` | The values that color a `scatter`, kept as an image of one row with no place on the axes, which an artist's `mapped` names; each point's color; the color of the first drawn | `Collection.set_array`, `ScalarMappable.to_rgba` |
| `draw_image(image, view, renderer)`, `normalize(value, vmin, vmax)` | Draws an image where a view puts it; maps a value to 0 to 1 | `AxesImage.draw`, `colors.Normalize` |
| `draw_colorbar(image, left, top, width, height, colorbar, renderer)` | Draws an image's colorbar in a rectangle | `colorbar.Colorbar` |
| `get_cmap(name)`, `listed(table)`, `cmap.to_rgba_bytes(x)` | A colormap by name, or of a table of colors; the color of `x` as four bytes | `colormaps[name]`, `ListedColormap(table)`, `cmap(x, bytes=True)` |
| `renderer.page_size()` | The width and the height of the drawing, or NaN for one that only measures | `Figure.get_size_inches` |
| `renderer.dots_a_point()` | How many pixels of the finished picture a point is | `RendererBase.points_to_pixels` |
| `renderer.draw_image(x, y, width, height, pixels, smooth, clip)` | Draws an `Array[u8, 3]` of RGBA pixels stretched over a rectangle | `RendererSVG.draw_image` |
| `encode(pixels)` | The bytes of a PNG file of an `Array[u8, 3]` of RGBA pixels, its data uncompressed, as an SVG file embeds it | `_png.write_png` |
| `write_png(pixels)` | The same PNG, its data compressed with `zlib`, as `savefig` writes it | `_png.write_png` |
| `renderer_agg(width, height, dpi)` | A white image `width` by `height` points at `dpi` dots an inch, which takes the same calls as `RendererSVG`; `renderer.print_png()` gives its PNG file | `backend_agg.RendererAgg` |
| `coverage(x, y, left, top, width, height)`, `stroke(x, y, width, dashes, projecting)`, `circle(cx, cy, radius, xs, ys)`, `bounds(x, y)`, `snap(value, line)` | How much of each pixel of a box polygons cover, exactly; the pieces that cover a line; a circle as a polygon; the box around points; a place moved onto the pixel grid | The Anti-Grain Geometry rasterizer and its `vcgen_stroke` |
| `load()`, `font.width(text)`, `font.outline(text, size, x, y, rotate)` | DejaVu Sans read from `dejavu_sans`; how wide a text is, with kerning; its outline as polygons | `ft2font.FT2Font`, `set_text`, `draw_glyphs_to_bitmap` |
| `load_math()`, `font.letter_outline(place, size, tall, x, y, rotate)` | The font of formulas, read from `dejavu_sans_math`: slanted letters and more signs; the outline of one character, `tall` times its own height | `mathtext`'s fonts |
| `approximate_width(text)` | A text's width without reading the font, as the SVG renderer lays plain text out | — |
| `reader()`, `reader.lay_out(text, size, font)`, `reader.check()` | What a renderer keeps to draw formulas; a line with its formulas, laid out; raises `savefig`'s `ValueError` for one that could not be read | `mathtext.MathTextParser` |
| `is_math(text)`, `parse(text, size, font, math)`, `line_box(formula, size)` | Whether a label holds a formula; the `Formula` of a line; its width, height and depth, at least a plain line's | `cbook.is_math_text`, `MathTextParser.parse` |
| `Formula` | A line laid out: the place, font, size and stretch of each letter, and each rule; its methods place letters, scripts, limits, brackets and roots | `_mathtext.Output`, `_mathtext.Hlist` |
| `symbol(name)`, `is_function(name)`, `is_relation(sign)`, `is_spaced(sign)` | The sign a command names; which commands and signs stand apart | `_mathtext_data.tex2uni` |
| `letter_style(name)`, `space_width(name)`, `accent_mark(name)`, `is_digit(letter)` | The style, the space in quads and the accent a command stands for; whether a letter is a digit | `_mathtext.Parser` |
| `nonsingular(low, high, expander, tiny)`, `fixed_limits(first, second)`, `autoscale(artists, images, along_x, log, dated)` | Widen a range too narrow to show; keep limits as `set_xlim` does; the range data needs | `transforms.nonsingular`, `Axes.set_xlim`, `Axes.autoscale_view` |

Coordinates are in points from the figure's top left corner, y growing downwards, as SVG has
them, and every renderer takes the same calls.
