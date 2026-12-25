# Bars and stems

Level bars, bars on top of others, and stems, as matplotlib's `barh`, `bar` and `stem` draw them.
This page continues [Plotting](plotting.md), which covers the `byplot` module and plain upright bars
([decision 0046](../decisions/0046-plotting.md)).

| Call | Does | matplotlib |
| --- | --- | --- |
| `ax.barh(y, width, height=0.8, color="", label="", alpha=1.0, *, left=..., edgecolor="", linewidth=1.0)` | Draws a level bar from 0, or from `left[i]`, over `width[i]`, centred on each `y[i]`; `y` may be names | `Axes.barh` |
| `ax.bar(x, height, width=0.8, color="", label="", alpha=1.0, *, bottom, edgecolor="", linewidth=1.0)` | Draws an upright bar from `bottom[i]` up to `bottom[i] + height[i]` | `Axes.bar` |
| `ax.stem(x, y, linefmt="C0-", *, markerfmt="o", basefmt="C3-", bottom=0.0, label="")`, `ax.stem(y)` | Draws a line from `bottom` to each point, a marker there and a base line | `Axes.stem` |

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

## What differs from matplotlib

- `left` and `bottom` are named, and hold one number a bar: `Array.fill(len(x), 2.0)` for the same
  under each.
- `align="edge"`, `xerr`, `yerr`, `tick_label`, `log` and a list of colors are not built. Draw error
  bars with `errorbar`.
- `stem` stands upright only, and its legend shows the marker without the base line.
- Nothing is returned.
