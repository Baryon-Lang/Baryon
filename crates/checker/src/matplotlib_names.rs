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
        ("text", "transform") => {
            "`ax.annotate(\"M31\", (0.05, 0.9), xycoords=\"axes fraction\")` writes at a place in the \
             axes, 0 to 1 each way"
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
        ("Axes" | "WCSAxes", "transAxes") => {
            "write at a place in the axes, 0 to 1 each way, with `ax.annotate(\"M31\", (0.05, 0.9), \
             xycoords=\"axes fraction\")`"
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
        ("Axis", "set_ticklabels" | "set_ticks") => {
            "give the names with the ticks: `ax.set_xticks(places, names)`, or `ax.set_yticks`"
        }
        ("Axis", "set_visible") => {
            "leave out the ticks and the numbers: `ax.tick_params(axis=\"x\", bottom=False, \
             labelbottom=False)`"
        }
        ("Axis", "tick_top" | "tick_right" | "set_ticks_position" | "set_label_position") => {
            "`ax.tick_params(top=True, bottom=False)` moves the ticks, but the numbers stay where \
             they are"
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
        "close" | "clf" | "cla" | "ion" | "ioff" | "draw" | "pause" => {
            "leave it out: a figure is a value, drawn when it is saved and freed when its \
             variable ends"
        }
        _ => return None,
    };
    Some(note.to_owned())
}
