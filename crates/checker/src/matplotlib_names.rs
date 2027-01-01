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
            "axes of another kind are classes of their own: `ax = plt.PolarAxes()` for an angle \
             and a radius, or `from astrobaryon.visualization.wcsaxes import WCSAxes`, then \
             `ax = WCSAxes(wcs)`, for an image with sky coordinates"
        }
        ("subplots", "gridspec_kw") => {
            "write the ratios on their own, `plt.subplots(2, 1, height_ratios=[3, 1])`, and the \
             gaps after it, `fig.subplots_adjust(hspace=0)`"
        }
        ("text", "transform") => {
            "`ax.annotate(\"M31\", (0.05, 0.9), xycoords=\"axes fraction\")` writes at a place in the \
             axes, 0 to 1 each way"
        }
        ("legend", "ncol") => "write the name in full: `ncols=`",
        ("savefig", "bbox_inches" | "pad_inches") => {
            "leave it out: `fig.tight_layout()`, on a figure from `plt.subplots`, makes room for \
             the labels"
        }
        ("colorbar", "ax" | "cax" | "mappable") => {
            "leave it out: `ax.colorbar(label=\"counts\")` belongs to the axes it is called on, \
             and shows the last image drawn there"
        }
        (
            _,
            "edgecolor" | "edgecolors" | "ec" | "lw" | "linewidth" | "linewidths" | "ls"
            | "linestyle" | "fontsize" | "histtype" | "zorder" | "alpha" | "rasterized" | "clip_on"
            | "frameon" | "framealpha" | "interpolation" | "labelpad" | "elinewidth" | "capthick"
            | "facecolors" | "facecolor" | "constrained_layout",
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
        ("Figure", "add_subplot" | "add_axes" | "add_gridspec" | "gca") => {
            "the figure is made with its grid of axes: `fig = plt.subplots(2, 1)`, then \
             `fig.axes[0].plot(x, y)`"
        }
        ("Figure", "colorbar") => {
            "the axes draw it, for their last image: `fig.axes[0].colorbar(label=\"counts\")`"
        }
        ("Axes" | "WCSAxes", "show") => "save it and look at the file: `ax.savefig(\"plot.png\")`",
        ("Figure", "show") => "save it and look at the file: `fig.savefig(\"plot.png\")`",
        ("Figure", "set_tight_layout") => "`fig.tight_layout()` makes room for the labels",
        ("Axes" | "WCSAxes", "set_xticklabels" | "set_yticklabels") => {
            "give the labels with the ticks, `ax.set_xticks(places, names)`, or leave the numbers \
             out with `ax.tick_params(labelbottom=False, labelleft=False)`"
        }
        _ => return None,
    };
    Some(note)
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
        | "hist2d" | "loglog" | "semilogx" | "semilogy" | "text" | "axis" | "step" | "hlines"
        | "vlines" | "axhspan" | "axvspan" => {
            return Some(format!(
                "write it on the axes: `ax = plt.axes()`, then `ax.{member}(...)`"
            ));
        }
        "savefig" | "show" => {
            "write it on the axes, and look at the file: `ax = plt.axes()`, then \
             `ax.savefig(\"plot.png\")`"
        }
        "figure" => {
            "`ax = plt.axes()` is a figure with one set of axes, and \
             `fig = plt.subplots(1, 1, figsize=(8.0, 6.0))` one of another size, drawn on with \
             `fig.axes[0].plot(x, y)`"
        }
        "subplot" | "subplot_mosaic" => {
            "the figure is made with its grid of axes: `fig = plt.subplots(2, 1)`, then \
             `fig.axes[0].plot(x, y)`; for an image with sky coordinates, `ax = WCSAxes(wcs)`, \
             from `astrobaryon.visualization.wcsaxes`"
        }
        "polar" => {
            "make the axes, which keep what is drawn: `ax = plt.PolarAxes()`, then \
             `ax.plot(theta, r)`"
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
