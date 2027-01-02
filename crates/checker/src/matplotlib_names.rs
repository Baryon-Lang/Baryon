//! What to write instead of a name of matplotlib's that `byplot` does another way (roadmap
//! 4.2.19.32).
//!
//! `byplot` has matplotlib's names (decision 0046), without its current axes, its short keywords
//! and its pictures as values. Most programs that draw meet one of the three first, so the
//! compiler's error says what to write. A name is listed only while `byplot` lacks it.

/// `byplot`'s form of a keyword of matplotlib's that has two, `linewidth` for `lw`.
fn other_form(wanted: &str, has: impl Fn(&str) -> bool) -> Option<&'static str> {
    Some(match wanted {
        "fc" if has("facecolor") => "facecolor",
        "fc" | "facecolor" if has("facecolors") => "facecolors",
        "ec" | "edgecolor" if has("edgecolors") => "edgecolors",
        "lw" | "linewidth" if has("linewidths") => "linewidths",
        "ec" => "edgecolor",
        "horizontalalignment" => "ha",
        "verticalalignment" => "va",
        "size" => "fontsize",
        "lw" | "linewidths" => "linewidth",
        "ls" | "linestyles" => "linestyle",
        "ms" => "markersize",
        "mfc" => "markerfacecolor",
        "mec" => "markeredgecolor",
        "mew" => "markeredgewidth",
        "c" | "colors" | "facecolor" | "fc" => "color",
        _ => return None,
    })
}

/// The note for `callee`, a function or method of `byplot`, that has no parameter `wanted`, when
/// matplotlib's has one. `has` says whether it has a parameter of a name.
pub(crate) fn parameter_note(
    callee: &str,
    wanted: &str,
    has: impl Fn(&str) -> bool,
) -> Option<String> {
    if let Some(form) = other_form(wanted, &has).filter(|form| has(form)) {
        return Some(if form.len() < wanted.len() {
            format!("write the short name: `{form}=`")
        } else {
            format!("write the name in full: `{form}=`")
        });
    }
    let note = match (callee, wanted) {
        ("axes", "figsize") => {
            "`fig = plt.subplots(1, 1, figsize=(8.0, 6.0))` sets the size; then draw on \
             `fig.axes[0]`"
        }
        ("axes" | "subplots", "projection" | "subplot_kw") => {
            "an image with sky coordinates has its own axes: `from \
             astrobaryon.visualization.wcsaxes import WCSAxes`, then `ax = WCSAxes(wcs)`"
        }
        ("subplots", "gridspec_kw") => {
            "write the ratios on their own, `plt.subplots(2, 1, height_ratios=[3, 1])`, and the \
             gaps after it, `fig.subplots_adjust(hspace=0)`"
        }
        ("set_xscale" | "set_yscale", "base") => {
            "a logarithmic axis goes by powers of ten; its ticks can stand at any values: \
             `ax.set_xticks([1, 2, 4, 8])`"
        }
        ("figure" | "subplots" | "subplot_mosaic", "constrained_layout") => {
            "write it as `layout=\"constrained\"`"
        }
        ("figure" | "subplots" | "subplot_mosaic", "tight_layout") => {
            "write it as `layout=\"tight\"`"
        }
        ("legend", "ncol") => "write the name in full: `ncols=`",
        ("savefig", "facecolor" | "edgecolor") => {
            "leave it out: the page is white, or has no color with `transparent=True`"
        }
        ("colorbar", "ax" | "cax" | "mappable") => {
            "leave it out: `ax.colorbar(label=\"counts\")` belongs to the axes it is called on and \
             `fig.colorbar(label=\"counts\")` to all the axes of a figure, and each shows the \
             last image drawn there"
        }
        ("legend", "handles" | "labels") => {
            "give each thing its `label=` as it is drawn, then `ax.legend()` lists them; \
             `ax.plot(Array.zeros(0), Array.zeros(0), \"k--\", label=\"model\")` adds a sample \
             of a line that is not there"
        }
        ("set_title", "loc" | "y" | "x" | "pad") => {
            "the title is centred above the axes; `ax.text(0.0, 1.02, \"left\", fontsize=12, \
             transform=ax.transAxes)` writes one at any place beside them"
        }
        ("set_xlabel" | "set_ylabel", "loc" | "x" | "y") => {
            "the label is at the middle of its axis; `ax.text(1.0, -0.12, \"time\", \
             ha=\"right\", va=\"top\", transform=ax.transAxes)` writes one at any place"
        }
        ("tick_params", "grid_color" | "grid_alpha" | "grid_linestyle" | "grid_linewidth") => {
            "`grid` takes them: `ax.grid(color=\"0.8\", linestyle=\":\", alpha=0.5)`"
        }
        ("pie", "shadow") => "leave it out: `byplot` draws no shadows",
        ("bar" | "barh", "align") => {
            "leave out `align=\"center\"`, which is what it does; for `align=\"edge\"` move the \
             places by half a width: `ax.bar(x + 0.5 * width, height, width)`"
        }
        ("hist", "align") => {
            "move the edges of the bins: `bins=edges - 0.5` has its bars centred on whole \
             numbers"
        }
        ("errorbar", "errorevery") => {
            "draw the bars on their own: `ax.plot(x, y)`, then `ax.errorbar(x[::5], y[::5], \
             error[::5], fmt=\"none\")`"
        }
        ("pcolormesh", "shading") => {
            "leave it out: with as many x and y as cells they are the middles of the cells, with \
             one more the edges"
        }
        (_, "path_effects") => {
            "leave it out: draw a wider line in white first, then the line over it"
        }
        (_, "family" | "fontfamily" | "fontname" | "font" | "labelfontfamily" | "fontstyle") => {
            "leave it out: every text is in DejaVu Sans, matplotlib's default"
        }
        (_, "transform") => {
            "`text`, `plot` and `fill_between` take a `transform`, such as `ax.transAxes`; \
             other things are drawn at places on the two axes"
        }
        (
            _,
            "edgecolor" | "edgecolors" | "ec" | "lw" | "linewidth" | "linewidths" | "ls"
            | "linestyle" | "fontsize" | "histtype" | "zorder" | "alpha" | "rasterized" | "clip_on"
            | "frameon" | "framealpha" | "interpolation" | "labelpad" | "elinewidth" | "capthick"
            | "facecolors" | "facecolor" | "hatch",
        ) => "leave it out: `byplot` does not change that yet",
        _ => return None,
    };
    Some(note.to_owned())
}

/// The note for the class `class` of `byplot`, `Axes` or `Figure`, that has no field or method
/// `wanted`, when matplotlib's has one.
pub(crate) fn member_note(class: &str, wanted: &str) -> Option<&'static str> {
    let note = match (class, wanted) {
        ("Axes" | "WCSAxes", "figure" | "get_figure") => {
            "the axes save themselves, `ax.savefig(\"plot.png\")`, and draw their own colour bar, \
             `ax.colorbar(label=\"counts\")`"
        }
        ("Axes" | "WCSAxes", "add_artist") => "a shape is drawn with `ax.add_patch(...)`",
        ("Axes" | "WCSAxes", "pcolor") => "`ax.pcolormesh(X, Y, C)` draws the same cells",
        ("Axes" | "WCSAxes", "matshow") => "`ax.imshow(matrix)` draws the same picture",
        ("Axes" | "WCSAxes", "clear" | "cla") => "start again with new axes: `ax = plt.axes()`",
        ("Figure", "gca" | "sca") => {
            "there are no current axes: the last ones added are `fig.axes[-1]`"
        }
        ("Figure", "add_gridspec") => {
            "the grid is made with its axes: `fig = plt.subplot_mosaic(\"AAB;CCB\")`, where a \
             letter covers the cells it fills, or `fig.add_subplot(2, 3, (1, 2))`"
        }
        ("Figure", "subplots" | "subplot_mosaic") => {
            "the figure is made with its grid of axes: `fig = plt.subplots(2, 1)`, then \
             `fig.axes[0].plot(x, y)`"
        }
        ("Axes" | "WCSAxes", "show") => "save it and look at the file: `ax.savefig(\"plot.png\")`",
        ("Figure", "show") => "save it and look at the file: `fig.savefig(\"plot.png\")`",
        ("Figure", "set_tight_layout") => {
            "`fig.set_layout_engine(\"tight\")` makes room for the labels"
        }
        ("Axes" | "WCSAxes", "set_xticklabels" | "set_yticklabels") => {
            "give the labels with the ticks, `ax.set_xticks(places, names)`, or leave the numbers \
             out with `ax.tick_params(labelbottom=False, labelleft=False)`"
        }
        ("Figure", "legend") => {
            "each axes has its own, which can lie outside it: \
             `fig.axes[0].legend(bbox_to_anchor=(1.02, 1.0), loc=\"upper left\")`"
        }
        ("Figure", "subfigures" | "add_subfigure") => {
            "axes of several sizes come from `fig = plt.subplot_mosaic(\"AAB;CCB\")`, or stand \
             anywhere with `fig.add_axes((left, bottom, width, height))`"
        }
        ("Figure", "canvas") => "leave it out: `fig.savefig(\"plot.png\")` draws the figure",
        ("Figure", "align_labels" | "align_xlabels" | "align_ylabels") => {
            "give the labels one distance from the numbers by hand: \
             `fig.axes[0].set_ylabel(\"flux\", labelpad=12)`"
        }
        ("Figure", "set_size_inches" | "set_figwidth" | "set_figheight") => {
            "give the size as the figure is made: `plt.subplots(1, 2, figsize=(8.0, 4.0))`"
        }
        ("Figure", "add_artist") => {
            "draw on an axes, `fig.axes[0].add_patch(...)`; `fig.text(x, y, words)` writes \
             anywhere"
        }
        ("Figure", "get_axes") => "they are a list: `fig.axes`",
        ("Figure", "delaxes") => "hide the axes that stay empty: `fig.axes[3].axis(\"off\")`",
        ("Figure", "dpi" | "set_dpi") => "`fig.savefig(\"plot.png\", dpi=200)` sets it",
        ("Axis", "set_ticklabels" | "set_ticks") => {
            "give the names with the ticks: `ax.set_xticks(places, names)`, or `ax.set_yticks`"
        }
        ("Axis", "set_tick_params") => "the axes have it: `ax.tick_params(axis=\"x\", ...)`",
        ("Axis", "grid") => "the axes have it: `ax.grid(axis=\"x\")`",
        ("Axis", "set_inverted") => {
            "`ax.invert_xaxis()` and `ax.invert_yaxis()` turn an axis around"
        }
        ("Axes" | "WCSAxes", _) => return plot_note(wanted),
        _ => return None,
    };
    Some(note)
}

/// The note for `ax.<wanted>`, a plot of matplotlib's that `byplot` draws by another method or does
/// not draw.
fn plot_note(wanted: &str) -> Option<&'static str> {
    Some(match wanted {
        "spy" => {
            "draw where the matrix is not 0: `ax.imshow(Array.where(matrix != 0.0, 1.0, 0.0), \
             cmap=\"Greys\")`"
        }
        "secondary_xaxis" => {
            "when one unit is the other times a number, or plus one, give second axes the same \
             range in the other unit: `top = plt.axes()`, `top.set_xlim(low, high)`, then \
             `ax.twiny(top)`; any other second scale needs its ticks placed by hand"
        }
        "secondary_yaxis" => {
            "when one unit is the other times a number, or plus one, give second axes the same \
             range in the other unit: `right = plt.axes()`, `right.set_ylim(low, high)`, then \
             `ax.twinx(right)`; any other second scale needs its ticks placed by hand"
        }
        "broken_barh" => {
            "level bars begin where `left` says: `ax.barh([1.0, 1.0], widths, left=starts)`"
        }
        "get_xaxis" | "get_yaxis" => "the axes have them as `ax.xaxis` and `ax.yaxis`",
        "arrow" => {
            "`ax.annotate(\"\", (x + dx, y + dy), (x, y), \
             arrowprops=plt.FancyArrowPatch(arrowstyle=\"->\"))` draws an arrow from `(x, y)`"
        }
        "get_xticklabels" | "get_yticklabels" => {
            "style them all at once: `ax.tick_params(axis=\"x\", labelrotation=45, \
             labelsize=8)`"
        }
        "set_facecolor" | "patch" => {
            "fill the axes beneath everything: `ax.fill_between(Array([0.0, 1.0]), 0, 1, \
             color=\"0.9\", zorder=-1, transform=ax.transAxes)`"
        }
        "set_box_aspect" => {
            "the size of the figure decides it, `plt.subplots(1, 1, figsize=(6.0, 6.0))`; \
             `ax.set_aspect(\"equal\")` gives x and y units of one length"
        }
        "set_prop_cycle" => "give each line its color: `ax.plot(x, y, color=\"C1\")`",
        "magnitude_spectrum" | "angle_spectrum" | "phase_spectrum" => {
            "find the spectrum first: `from fft import rfft, rfftfreq`, then \
             `ax.plot(rfftfreq(len(x), 1.0 / rate), abs(rfft(x)))`"
        }
        "xcorr" | "acorr" => {
            "find it first: `from signal import correlate`, then `ax.plot(correlate(x, y))`"
        }
        "add_collection" | "add_line" | "add_image" | "add_container" => {
            "the axes draw things themselves: `ax.plot(...)` a line, `ax.scatter(...)` markers, \
             `ax.imshow(...)` an image and `ax.add_patch(...)` a shape"
        }
        "set_xbound" | "set_ybound" => {
            "`ax.set_xlim(low, high)` and `ax.set_ylim(low, high)` set the range shown"
        }
        "autoscale" | "autoscale_view" | "relim" => {
            "leave it out: the range shown follows all that is drawn until `ax.set_xlim` fixes \
             it"
        }
        "locator_params" => {
            "`ax.xaxis.set_major_locator(plt.MaxNLocator(4))` sets how many ticks there are"
        }
        "ticklabel_format" => {
            "give the numbers a form: `ax.xaxis.set_major_formatter(\"{x:.1e}\")`"
        }
        "sharex" | "sharey" => {
            "axes share a range from the start: `plt.subplots(2, 1, sharex=True)`"
        }
        "get_legend_handles_labels" | "get_legend" => {
            "`ax.legend()` finds every `label=` itself, and takes the looks: \
             `ax.legend(title=\"models\", fontsize=8)`"
        }
        "get_position" | "set_position" => {
            "give the place as the axes are made: `fig.add_axes((left, bottom, width, \
             height))`, in parts of the figure"
        }
        "bxp" => "`ax.boxplot(data)` works out the boxes from the data and draws them",
        "barbs" => "`ax.quiver(x, y, u, v)` draws the wind as arrows",
        "psd" => {
            "find the spectrum first: `from signal import welch`, `freq, power = \
             welch(x, fs=rate)`, then `ax.semilogy(freq, power)`"
        }
        "specgram" => {
            "find the spectra first: `from signal import spectrogram`, `freq, time, power = \
             spectrogram(x, rate, window=\"hann\")`, then `ax.pcolormesh(time, freq, power)`"
        }
        "tricontour" | "tricontourf" | "tripcolor" => {
            "put the values on a grid first, with `griddata` of `interpolate`, then \
             `ax.contourf(x, y, z)`"
        }
        "table" => {
            "`byplot` draws no tables: write each entry with `ax.text(x, y, words)`, or print a \
             `DataFrame`"
        }
        _ => return None,
    })
}

/// The note for a call of the method `callee` of `byplot` with `count` arguments by position, more
/// than it has a meaning for, when matplotlib's takes them.
pub(crate) fn position_note(callee: &str, count: usize) -> Option<&'static str> {
    Some(match callee {
        "plot" if count > 3 => {
            "a call draws one line: write `ax.plot(...)` once for each pair of x and y"
        }
        "stackplot" if count > 2 => {
            "give the heights as one list: `ax.stackplot(x, [first.copy(), second.copy()])`"
        }
        _ => return None,
    })
}

/// The note for a call of the method `callee` of `byplot` with `[]` as its first argument, which
/// does not say which of the method's forms is meant.
pub(crate) fn empty_note(callee: &str) -> Option<String> {
    matches!(callee, "set_xticks" | "set_yticks")
        .then(|| format!("an empty array leaves the ticks out: `ax.{callee}(Array.zeros(0))`"))
}

/// What to write for several edges of the box at once.
pub(crate) const SPINES_NOTE: &str = "take the edges one at a time: `for edge in [\"top\", \
     \"right\"]:`, and in the loop `ax.spines[edge].set_visible(False)`";

/// What to write instead of a function that names the ticks.
const FUNCTION_NOTE: &str = "give the names with the ticks: `ax.set_xticks(places, \
     [f\"{place:.0f} km\" for place in places])`; a pattern such as `\"{x:.0f} km\"` writes \
     every number the same way";

/// The note for a call of the method `callee` of `byplot` with a `lambda` as its first argument,
/// when matplotlib's takes a function there.
pub(crate) fn function_note(callee: &str) -> Option<&'static str> {
    matches!(callee, "set_major_formatter" | "set_minor_formatter").then_some(FUNCTION_NOTE)
}

/// The note for `plt.<member>`, a function of pyplot's that `byplot` does not have.
pub(crate) fn module_note(member: &str) -> Option<String> {
    let note = match member {
        "xlabel" | "ylabel" | "title" | "xlim" | "ylim" | "xscale" | "yscale" | "xticks"
        | "yticks" => {
            return Some(format!(
                "write it on the axes: `ax = plt.axes()`, then `ax.set_{member}(...)`"
            ));
        }
        "plot" | "scatter" | "hist" | "imshow" | "errorbar" | "legend" | "grid" | "axhline"
        | "axvline" | "bar" | "pcolormesh" | "quiver" | "contour" | "contourf" | "fill_between"
        | "hist2d" | "hexbin" | "loglog" | "semilogx" | "semilogy" | "text" | "axis" | "step"
        | "hlines" | "vlines" | "axhspan" | "axvspan" | "axline" | "stairs" | "stackplot"
        | "fill_betweenx" | "ecdf" => {
            return Some(format!(
                "write it on the axes: `ax = plt.axes()`, then `ax.{member}(...)`"
            ));
        }
        "savefig" | "show" => {
            "write it on the axes, and look at the file: `ax = plt.axes()`, then \
             `ax.savefig(\"plot.png\")`"
        }
        "subplot" => {
            "add it to a figure: `fig = plt.figure()`, `fig.add_subplot(2, 1, 1)`, then \
             `fig.axes[-1].plot(x, y)`; for an image with sky coordinates, `ax = WCSAxes(wcs)`, \
             from `astrobaryon.visualization.wcsaxes`"
        }
        "GridSpec" | "subplot2grid" => {
            "a letter covers the cells it fills in `fig = plt.subplot_mosaic(\"AAB;CCB\")`, which \
             takes `height_ratios` and `width_ratios`"
        }
        "gca" | "gcf" => {
            "there are no current axes: keep the ones you make, `ax = plt.axes()`, and draw on them"
        }
        "colorbar" => {
            "the axes draw it, for their last image: `ax.imshow(data)`, then \
             `ax.colorbar(label=\"counts\")`"
        }
        "tight_layout" | "suptitle" => {
            return Some(format!(
                "the figure has it: `fig = plt.subplots(1, 2)`, then `fig.{member}(...)`"
            ));
        }
        "get_cmap" | "cm" | "colormaps" => {
            "name the colormap where it is used: `ax.imshow(z, cmap=\"viridis\")`, or \
             `ax.scatter(x, y, c=values, cmap=\"viridis\")` for a color for each point"
        }
        "rcParams" | "rc" | "rcdefaults" => {
            "there are no settings for every plot: give a size or a color where it is used, as in \
             `ax.set_xlabel(\"time\", fontsize=14)` and `plt.subplots(1, 1, figsize=(8.0, 6.0))`"
        }
        "style" => {
            "`byplot` has one style, matplotlib's default: give colors and sizes where they are \
             used"
        }
        "AutoMinorLocator" => {
            "`ticker` has it, as in matplotlib: `from ticker import AutoMinorLocator`"
        }
        "StrMethodFormatter" | "PercentFormatter" | "EngFormatter" => {
            return Some(format!(
                "`ticker` has it, as in matplotlib: `from ticker import {member}`"
            ));
        }
        "FuncFormatter" => FUNCTION_NOTE,
        "YearLocator"
        | "MonthLocator"
        | "WeekdayLocator"
        | "DayLocator"
        | "HourLocator"
        | "MinuteLocator"
        | "SecondLocator"
        | "AutoDateLocator"
        | "DateFormatter"
        | "ConciseDateFormatter" => {
            return Some(format!(
                "`byplot.dates` has it: `from byplot.dates import {member}`"
            ));
        }
        "LogNorm" => {
            "name it: `ax.imshow(data, norm=\"log\", vmin=1, vmax=1000)` spreads the colors as \
             `LogNorm(1, 1000)` does"
        }
        "setp" => "each method sets its own, as in `ax.tick_params(axis=\"x\", labelrotation=45)`",
        "Normalize" => "give the two ends where it is used: `ax.imshow(data, vmin=0.0, vmax=1.0)`",
        "Line2D" => {
            "`ax.plot(x, y)` draws a line; with two empty arrays and a `label=` it only adds a \
             sample to the legend"
        }
        "figtext" => {
            "the figure has it: `fig = plt.subplots(1, 2)`, then `fig.text(0.5, 0.02, \"May \
             2026\")`"
        }
        "close" | "clf" | "cla" | "ion" | "ioff" | "draw" | "pause" => {
            "leave it out: a figure is a value, drawn when it is saved and freed when its \
             variable ends"
        }
        _ => return None,
    };
    Some(note.to_owned())
}
