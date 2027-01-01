# Bars, stems and boxes

Level bars, bars on top of others, stems, and boxes with whiskers, as matplotlib's `barh`, `bar`,
`stem` and `boxplot` draw them.
This page continues [Plotting](plotting.md), which covers the `byplot` module and plain upright bars
([decision 0046](../decisions/0046-plotting.md)).

| Call | Does | matplotlib |
| --- | --- | --- |
| `ax.barh(y, width, height=0.8, color="", label="", alpha=1.0, *, left=..., edgecolor="", linewidth=1.0)` | Draws a level bar from 0, or from `left[i]`, over `width[i]`, centred on each `y[i]`; `y` may be names | `Axes.barh` |
| `ax.bar(x, height, width=0.8, color="", label="", alpha=1.0, *, bottom=..., align="center", yerr=..., capsize=0.0, ecolor="black", edgecolor="", linewidth=1.0)` | Draws an upright bar from 0, or from `bottom[i]`, over `height[i]`, with an error bar of `yerr[i]`, or of [two sizes](#error-bars) with `yerr=[low, high]` | `Axes.bar` |
| `ax.bar(x, height, ..., color=["r", "g"], label=["a", "b"])`, `ax.barh(y, width, ..., color=[...])` | [A color and a name for each bar](#a-color-for-each-bar) | The same names |
| `ax.grouped_bar(heights, *, positions=..., group_spacing=1.5, bar_spacing=0.0, tick_labels=[], labels=[], orientation="vertical", colors=[], alpha=1.0, edgecolor="", linewidth=1.0)` | [Several sets of bars, side by side in groups](#bars-in-groups) | `Axes.grouped_bar` |
| `ax.bar_label(container, labels=[], *, fmt="%g", label_type="edge", padding=0.0, fontsize=10.0, color="k", rotation=0.0)` | [Writes on each bar](#numbers-on-the-bars) of what `bar` or `barh` returned how long it is | `Axes.bar_label` |
| `ax.stem(x, y, linefmt="C0-", *, markerfmt="o", basefmt="C3-", bottom=0.0, label="")`, `ax.stem(y)` | Draws a line from `bottom` to each point, a marker there and a base line | `Axes.stem` |
| `ax.boxplot(x, notch=False, sym=None, *, orientation="vertical", whis=1.5, positions=[], widths=None, patch_artist=False, showmeans=False, showcaps=True, showfliers=True, tick_labels=[], label="")` | Draws [a box and whiskers](#boxes-and-whiskers) for each list or array of `x`, for each column of an array of two dimensions, or for one array | `Axes.boxplot` |

## Level bars

Long names read best beside level bars. The first name is lowest, as in matplotlib;
`invert_yaxis` puts it on top:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    moons = ["Io", "Europa", "Ganymede", "Callisto"]
    ax = plt.axes()
    ax.barh(moons, [1821.6, 1560.8, 2634.1, 2410.3])
    ax.invert_yaxis()
    ax.set_xlabel("mean radius (km)")
    ax.savefig("moons.svg")
```

`y` is an `Array` or a list of numbers, or names in a list or a column of `str`. A name given again
in a later call keeps its place, so two sets of bars line up. A negative width reaches to the left.

## Bars on top of others

Give the heights already drawn as `bottom`, and the next bars stand on them. For a third set,
`bottom` is the sum of the first two:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    years = Array([2023.0, 2024.0, 2025.0])
    wind = Array([4.1, 5.0, 6.2])
    solar = Array([2.0, 3.1, 4.9])
    water = Array([1.5, 1.4, 1.6])
    ax = plt.axes()
    ax.bar(years, wind, label="wind")
    ax.bar(years, solar, bottom=wind, label="solar")
    ax.bar(years, water, bottom=wind + solar, label="water")
    ax.set_xticks(years)
    ax.legend()
    ax.savefig("power.svg")
```

`bottom` has one number for each bar, and `left` does the same for `barh`.

## Where a bar stands

A bar is centred on its `x`. `align="edge"` puts its left edge there instead, or its right edge when
`width` is negative, so two sets stand side by side. `color="none"` leaves the bars open, with the
edge that `edgecolor` asks for:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    night = [1, 2, 3, 4]
    ax = plt.axes()
    ax.bar(night, [12, 9, 15, 11], width=-0.4, align="edge", label="planned")
    ax.bar(
        night, [10, 9, 12, 4], width=0.4, align="edge", color="none", edgecolor="k", label="taken"
    )
    ax.set_xticks(night)
    ax.legend()
    ax.savefig("nights.svg")
```

## Bars in groups

`grouped_bar` places several sets side by side and works out the widths. A dictionary names the sets
in the legend, and `tick_labels` names the groups:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    found = {"2024": [13, 77, 3], "2025": [21, 102, 8], "2026": [18, 95, 11]}
    ax = plt.axes()
    drawn = ax.grouped_bar(found, tick_labels=["elliptical", "spiral", "irregular"])
    for bars in drawn.bar_containers:
        ax.bar_label(bars)
    ax.set_ylabel("galaxies")
    ax.legend()
    ax.savefig("surveys.svg")
```

`heights` may also be a list with an array or a list for each set, or a table with a row for each
group and a column for each set; `labels` then names the sets. The gap between two groups is
`group_spacing` bars wide, and the one between the bars of a group `bar_spacing`. `positions` moves
the groups, which must stay equally far apart, and `orientation="horizontal"` lays the bars down.

## Numbers on the bars

`bar` and `barh` return their bars, and `bar_label` writes how long each one is: past its end, or
with `label_type="center"` in its middle. `padding` keeps the number a few points away. `fmt` is a
format of Python's `%`, or a function from the number to its text:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    regions = ["North", "South", "West"]
    first = Array([12500.0, 9800.0, 15250.0])
    second = Array([14100.0, 11250.0, 9900.0])
    ax = plt.axes()
    below = ax.bar(regions, first, label="first half")
    above = ax.bar(regions, second, bottom=first, label="second half")
    ax.bar_label(below, label_type="center", fmt="%.0f", color="w")
    ax.bar_label(above, fmt=lambda sold: f"{sold:,.0f}", padding=3.0)
    ax.set_ylim(0.0, 32000.0)
    ax.legend()
    ax.savefig("sales.svg")
```

A list of texts, one a bar, is written instead: `ax.bar_label(bars, ["low", "high"])`. The text
stands past the error bar of a bar that has one, and a bar that is NaN has none. The range shown
does not grow for it, so give the highest bar room with `set_ylim`.

## A color for each bar

`color` may be a list of colors, used in turn when there are more bars than colors, and `label` a
name for each bar in the legend. A name that begins with `_` stays out of the legend, as matplotlib
has it, so a color is named once:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    fruits = ["apple", "blueberry", "cherry", "orange"]
    ax = plt.axes()
    ax.bar(
        fruits, [40, 100, 30, 55], color=["tab:red", "tab:blue", "tab:red", "tab:orange"],
        label=["red", "blue", "_red", "orange"],
    )
    ax.legend(title="Fruit color")
    ax.savefig("fruits.svg")
```

## Error bars

`yerr` holds one error for each bar and draws a line from `height - yerr` to `height + yerr` at its
middle, on top of `bottom` when there is one. `ecolor` colors the lines, black unless you say, and
`capsize` gives them caps of that many points to each side:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    ax = plt.axes()
    ax.bar(["B", "V", "R"], [14.2, 13.6, 13.1], yerr=[0.3, 0.2, 0.4], capsize=4.0)
    ax.set_ylabel("magnitude")
    ax.savefig("bands.svg")
```

Errors that differ below and above go in as a list of two arrays, or the two rows of one, as in
`errorbar`: `ax.bar(x, height, yerr=[low, high])`. `barh` takes one error for each bar as `xerr`:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    ax = plt.axes()
    ax.barh(["hydrogen", "helium", "oxygen"], [7.4, 2.5, 1.1], xerr=[0.3, 0.2, 0.1], capsize=3.0)
    ax.set_xlabel("share of the mass, scaled")
    ax.savefig("elements.svg")
```

## Stems

A stem plot shows values that exist at some places only, such as the lines of a spectrum or the
samples of a signal:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    mass = Array([12.0, 13.0, 28.0, 32.0, 44.0])
    share = Array([9.0, 0.3, 12.0, 8.0, 100.0])
    ax = plt.axes()
    ax.stem(mass, share, "C2-", markerfmt="s", basefmt="k-")
    ax.set_xlabel("mass over charge")
    ax.set_ylabel("share of the highest (%)")
    ax.savefig("spectrum.svg")
```

Each format is one of `plot`'s [short forms](plotting.md#short-forms): `linefmt` for the lines,
`markerfmt` for the markers, which take the lines' color unless they name one, and `basefmt` for the
base line; `basefmt=" "` leaves that out.

## Boxes and whiskers

A box plot sets samples side by side: each box reaches from the first quartile to the third, the
line in it is the median, the whiskers end at the furthest values within 1.5 times the box's length,
and every value beyond them has a circle:

```python
import byplot as plt
from random import default_rng


def main() -> Raises[None, OSError | ValueError]:
    rng = default_rng(7)
    weights = [rng.normal(mean, 25.0, 80) for mean in [150.0, 210.0, 130.0]]
    ax = plt.axes()
    ax.boxplot(weights, tick_labels=["peaches", "oranges", "tomatoes"], patch_artist=True)
    ax.set_ylabel("fruit weight (g)")
    ax.savefig("weights.svg")
```

`tick_labels` takes a list, or an array of text such as `df["fruit"].unique()`.
`whis` changes the 1.5. A pair of percentiles ends the whiskers at the furthest values between them:
`whis=(5, 95)`, or `whis=(0, 100)` for the least and the greatest value.
`notch=True` narrows each box about its median: where the notches of two boxes do not overlap, the
medians differ. `orientation="horizontal"` lays the boxes on their side, `positions` puts them at
other places than 1, 2 and 3, and a second call stands its boxes beside the first one's. A list
literal of arrays takes them over, so write `[a.copy(), b.copy()]` to use them again.

## What differs from matplotlib

- `left` and `bottom` are named, and hold one number a bar: `Array.fill(len(x), 2.0)` for the same
  under each.
- `yerr` and `xerr` hold one number a bar as well, not one for all. Errors below and above take
  `Array`s for the heights, and `barh` takes one error for both sides.
- `grouped_bar` takes no `DataFrame`: give it `df.price.to_numpy()` and the other columns in a list.
- `barh` has no `align`, and `tick_label` and `log` are not built.
- With a list of colors, `label` is a list too, and names stand beside a list of numbers or an
  `Array`: `ax.bar(x, height, color=[...])` with `x` of numbers takes `Array`s of `f64` for both.
- `bar_label`'s `fmt` has no braces: for `"{:,.0f}"` write `lambda v: f"{v:,.0f}"`. Its text in the
  middle of a bar stands halfway between the bar's ends in the data, where matplotlib takes the
  middle of the part shown, which differs on a log axis or when the range cuts the bar.
- `stem` stands upright only, and its legend shows the marker without the base line.
- `boxplot` returns nothing, so the boxes cannot be colored one by one afterwards. The settings
  `boxprops`, `medianprops` and their like, `bootstrap`, `meanline` and `showbox` are not built. A
  box at `1.0` is named `1`, filled boxes lie under the grid, and a legend shows them without their
  edge.
- `bar` and `barh` return what `bar_label` needs, and no patches to change afterwards; `stem` and
  `bar_label` return nothing.
