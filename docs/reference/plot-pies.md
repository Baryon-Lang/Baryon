# Pies and violins

Shares of a whole, and the spread of samples as curves, as matplotlib's `pie` and `violinplot` draw
them. This page continues [Plotting](plotting.md), which covers the `byplot` module
([decision 0046](../decisions/0046-plotting.md)).

| Call | Does | matplotlib |
| --- | --- | --- |
| `ax.pie(x, *, explode=[], labels=[], colors=[], autopct="", pctdistance=0.6, labeldistance=1.1, startangle=0.0, radius=1.0, counterclock=True, width=None, edgecolor="none", linewidth=1.0, alpha=1.0, fontsize=10.0, center=(0.0, 0.0), normalize=True, hatch=[])` | Draws [a circle cut into shares](#pies) of a list or an array of numbers | `Axes.pie` |
| `ax.violinplot(dataset, positions=[], *, orientation="vertical", widths=0.5, showmeans=False, showextrema=True, showmedians=False, quantiles=[], points=100, bw_method=None, side="both", facecolor="", linecolor="")` | Draws [a violin](#violins) for each array of `dataset`, for each column of an array of two dimensions, or for one array | `Axes.violinplot` |

## Pies

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    fig = plt.subplots(1, 2, figsize=(9.0, 4.0))
    parts = ["dark energy", "dark matter", "atoms"]
    share = [68.0, 27.0, 5.0]
    fig.axes[0].pie(share, labels=parts, autopct="%.0f%%", startangle=90.0)
    fig.axes[0].set_title("energy today")
    fig.axes[1].pie(share, labels=parts, width=0.4, edgecolor="w", explode=[0.0, 0.0, 0.1])
    fig.axes[1].set_title("the same as a ring")
    fig.savefig("universe.svg")
```

Each number takes as large a part of the circle as it is of their sum, from `startangle` on, in
degrees from the right and against the clock. `autopct` writes the shares, with the letters of
Python's `%` formatting. `explode` moves wedges out, by parts of the radius.
`hatch=["//", "", "x"]` lays [patterns](plot-patches.md#patterns) over the wedges in turn, in the
color of their edges, which tells them apart in black and white.

`labels` stand beside the wedges. `labeldistance=None` leaves them to `ax.legend()` alone, which
suits many small wedges. `normalize=False` takes numbers that sum to less than 1 as they are and
leaves the rest of the circle open.

The eye compares lengths more exactly than angles. Where small differences matter, draw
[bars](plot-bars.md).

## Violins

A box of [`boxplot`](plot-bars.md#boxes-and-whiskers) shows five numbers of a sample. A violin shows
its shape: it is as wide at each value as the sample is dense there, so two peaks show as two.

```python
import byplot as plt
from random import default_rng


def main() -> Raises[None, OSError | ValueError]:
    rng = default_rng(3)
    slow = rng.normal(2.0, 0.4, 200)
    fast = rng.normal(5.0, 0.8, 200)
    both = Array([slow[i] if i % 2 == 0 else fast[i] for i in range(200)])
    ax = plt.axes()
    ax.violinplot([slow.copy(), fast.copy(), both.copy()], showmedians=True)
    ax.set_xticks([1, 2, 3], ["slow", "fast", "both"])
    ax.set_ylabel("speed (km/s)")
    ax.savefig("speeds.svg")
```

The density is a sum of a Gaussian on each element, as [`gaussian_kde`](statistical-resampling.md)
computes it. `bw_method` is the width of each as a part of the sample's standard deviation: 0.1
shows narrow peaks, and their noise; left out, it is the number of elements to the power -1/5,
Scott's rule.

`side="low"` and `side="high"` draw one half, so two samples can share a place. `quantiles` marks
parts of each sample, in a list for each: `quantiles=[[0.25, 0.75], [], [0.5]]`. NaN and infinite
elements are left out. A violin of 100,000 elements takes 10 million steps.

## What differs from matplotlib

- matplotlib's `wedgeprops=dict(width=0.4, edgecolor="w", linewidth=2)` is `width=0.4,
  edgecolor="w", linewidth=2.0`, and its `textprops=dict(fontsize=14)` is `fontsize=14.0`.
- `hatch` is always a list, `hatch=["//"]` for one pattern.
- `pie` has no `shadow`, `rotatelabels` or `frame`, `autopct` takes no function, and a pie
  that reaches more than 1.25 from its `center` is cut off there.
- `pie` and `violinplot` return nothing, so colors are given in the call.
- `violinplot` takes one width and one color for all the violins of a call, and `bw_method` as a
  number.
