# Clusters in a tree: `cluster.hierarchy`

`cluster.hierarchy` groups points that lie close together, without being told how many groups there
are. It starts with each point alone and joins the two nearest clusters until one is left (roadmap
3.22.22). The joins make a tree: cut it low for many small clusters, high for a few large ones. The
names, arguments and results are those of `scipy.cluster.hierarchy`, and the joins are SciPy
1.18.1's to the last bit, also where distances are equal.

Here are eight stars with their positions and how they move across the sky. Five belong to one open
cluster. Each column is divided by its standard deviation first, since degrees and
milliarcseconds per year can't be compared.

```python
from cluster.hierarchy import fcluster, linkage


def main():
    # Right ascension, declination (degrees), and proper motion along each (mas / yr).
    stars = Array(
        [
            [56.75, 24.12, 20.1, -45.3],
            [56.30, 24.47, 19.6, -44.8],
            [57.29, 24.05, 20.4, -45.9],
            [56.87, 23.95, 2.3, -8.1],
            [56.58, 24.37, 19.9, -45.5],
            [57.05, 24.60, -11.8, 4.2],
            [56.45, 23.90, 20.3, -44.9],
            [56.10, 24.20, 1.1, -7.4],
        ]
    )
    joins = linkage(stars / stars.std(axis=0), method="average")
    print(fcluster(joins, t=3, criterion="maxclust"))
    print(joins[:, 2].round(2))
```

It prints:

```text
[2 2 2 1 2 3 2 1]
[0.87 1.24 1.89 2.34 2.36 3.02 4.03]
```

The stars of cluster 2 move together. Two more share another motion, and one goes its own way. The
second line holds the distances of the seven joins, nearest first.

A change to import the module: `from scipy.cluster.hierarchy import linkage` becomes
`from cluster.hierarchy import linkage`. A program that has its own `cluster.byn`, or a folder
`cluster`, goes on importing that.

## What it holds

| Name | What it does |
| --- | --- |
| `linkage(y, method="single", metric="euclidean")` | The joins, a row for each: the two clusters, how far apart they were, and how many points the new one has. `y` is the points, one per row, or the list of distances from `spatial.distance.pdist`. `metric` is a name that `pdist` knows, or a function of two points |
| `fcluster(Z, t, criterion="inconsistent", depth=2, R=None, monocrit=None)` | The cluster of each point, numbered from 1. `criterion="distance"` cuts at the distance `t`, `"maxclust"` into at most `t` clusters |
| `fclusterdata(X, t, criterion="inconsistent", metric="euclidean", depth=2, method="single")` | The same from the points, in one call |
| `dendrogram(Z, ...)` | The tree laid out for drawing, and drawn on `ax=` where it is given |
| `cophenet(Z)`, `cophenet(Z, Y)` | The distance at which every two points came into one cluster, and with the distances `Y` first how well the two agree |
| `inconsistent(Z, d=2)` | How much each join stands out from those just below it: mean, standard deviation, count, and how many deviations it is above the mean |
| `leaves_list(Z)` | The points in the order they stand under the tree. Rows of a table in this order show clusters as blocks |
| `maxdists(Z)` | The largest distance of each join and those below it |

Points are numbered from 0 to n - 1, and the cluster that row i of `linkage` makes is n + i. An
argument that SciPy answers with `ValueError` stops the program with SciPy's message, as elsewhere
in these modules.

## Which method

`method` says how far apart two clusters are:

| `method` | The distance of two clusters | Suits |
| --- | --- | --- |
| `"single"` | of their nearest two points | Chains and filaments; the friends-of-friends of astronomy. One bridge of points joins two groups |
| `"complete"` | of their furthest two points | Compact groups of like size |
| `"average"` | the mean over every pair | A good first choice with any metric |
| `"weighted"` | the mean of the two parts a cluster was joined from | The same where large groups should not count more |
| `"ward"` | how much the spread inside the clusters grows | Round groups, measured by straight distances |
| `"centroid"`, `"median"` | of their centres | Straight distances; a join can be nearer than the one before it |

`cophenet(Z, Y)` helps to choose: nearer to 1 means that the tree keeps the distances better.

## Groups by shape

The distance need not be one in space. `"correlation"` compares the shape of two rows and not their
size, which is what spectra of bright and faint stars need:

```python
from cluster.hierarchy import cophenet, dendrogram, fcluster, linkage
from math import exp, pi, sin
from spatial.distance import pdist


def spectrum(kind: int, brightness: f64, noise: f64) -> Array[f64, 1]:
    """A continuum with an absorption line, an emission line, or a slope."""
    flux = Array.zeros(200)
    for i in range(200):
        x = f64(i) / 199.0
        line = exp(-((x - 0.4) ** 2) / 0.002)
        shape = 1.0 - 0.6 * line if kind == 0 else 1.0 + 2.0 * line if kind == 1 else 0.5 + x
        flux[i] = brightness * (shape + noise * sin(2.0 * pi * 37.0 * x))
    return flux


def main():
    spectra = Array.zeros((7, 200))
    for i in range(7):
        spectra[i, :] = spectrum(i % 3, 10.0 ** f64(i % 4), 0.01 * f64(i))
    distances = pdist(spectra, "correlation")
    joins = linkage(distances, method="average")
    print(fcluster(joins, t=0.2, criterion="distance"))
    print(f"{cophenet(joins, distances)[0]:.3f}")
    tree = dendrogram(joins, labels=["A0", "em", "K", "A1", "em", "K", "A2"])
    print(tree.ivl)
```

It prints:

```text
[3 1 2 3 1 2 3]
0.914
['em', 'em', 'K', 'K', 'A0', 'A1', 'A2']
```

The seven spectra, a thousand times apart in brightness, fall into the three shapes they were made
from.

## Drawing the tree

```python
import byplot as plt

from cluster.hierarchy import dendrogram, linkage


def main() -> Raises[None, OSError | ValueError]:
    points = Array([[0.0, 0.0], [0.2, 0.1], [4.0, 4.1], [4.2, 3.9], [9.0, 0.5]])
    fig = plt.subplots(1, 1, figsize=(6.0, 4.0))
    dendrogram(linkage(points, "ward"), labels=["a", "b", "c", "d", "e"], ax=fig.axes[0])
    fig.axes[0].set_ylabel("distance")
    fig.savefig("tree.png")
```

Without `ax=`, `dendrogram` draws nothing and gives the layout alone, and a program that never draws
carries no plotting code. The result is SciPy's dict as a struct, `Dendrogram`, with its keys as
fields: `icoord`, `dcoord`, `ivl`, `leaves`, `color_list` and `leaves_color_list`.

- `truncate_mode="lastp"` with `p=12` shows the last 12 joins of a large tree, `"level"` those up to
  `p` steps below the last. `(37)` is a leaf that stands for 37 points.
- `color_threshold` is the distance below which each cluster has a colour of its own, 0.7 of the
  last join's unless given.
- `labels` names the points. `count_sort` and `distance_sort`, `"ascending"` or `"descending"`, put
  the smaller or the larger part first.
- `orientation` is the side of the last join, `"top"`, `"bottom"`, `"left"` or `"right"`.

## Time and memory

Measured on one core with points in three dimensions, in milliseconds, SciPy 1.18.1 beside it:

| Points | `"single"` | `"complete"` | `"average"` | `"ward"` | `"centroid"` |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 10 | 0.0007 (SciPy 0.038) | 0.0011 (SciPy 0.041) | 0.0011 (SciPy 0.042) | 0.0012 (SciPy 0.042) | 0.0010 (SciPy 0.038) |
| 100 | 0.022 (SciPy 0.080) | 0.040 (SciPy 0.12) | 0.041 (SciPy 0.13) | 0.052 (SciPy 0.13) | 0.067 (SciPy 0.14) |
| 1,000 | 2.2 (SciPy 4.7) | 4.3 (SciPy 8.7) | 4.2 (SciPy 8.8) | 5.7 (SciPy 9.3) | 8.3 (SciPy 11.5) |
| 10,000 | 231 (SciPy 1,011) | 1,138 (SciPy 2,328) | 1,087 (SciPy 2,329) | 1,216 (SciPy 2,338) | 1,735 (SciPy 2,825) |
| 20,000 | 744 (SciPy 4,114) | 5,637 (SciPy 11,354) | 5,442 (SciPy 11,269) | 6,233 (SciPy 11,941) | 7,972 (SciPy 12,877) |

Every method but `"single"` keeps the distance of every two points: 20,000 points take 1.6 GB, where
SciPy takes 3.2, and 44,000 take 8 GB. Given a list of distances instead of the points, `linkage`
copies it and needs twice that. `"single"` of points and straight distances makes each distance when
it is needed: 14 MB for 20,000 points, and a million points fit, though their time grows with the
square of their number. For such numbers group with [`KDTree.query_pairs`](spatial.md) where only
near points matter, or round [a number of centres](cluster-vq.md).

## What differs from SciPy

- `dendrogram` draws on `ax=` alone, since Baryon keeps no current plot. Its names stand below the
  tree or left of it, also for `orientation="bottom"` and `"left"`, where SciPy puts them on the
  other side.
- `count_sort=True` is written `count_sort="ascending"`.
- `fcluster` refuses fewer than 1 cluster.
- Not here yet: `optimal_ordering=` and `optimal_leaf_ordering`, `cut_tree` (`fcluster` with
  `"maxclust"` makes each of its columns), `to_tree`, `leaders`, `maxinconsts`, `maxRstat`,
  `DisjointSet`, the checks `is_valid_linkage`, `is_monotonic` and the like, MATLAB's formats, the
  shortcuts `ward(y)` to `single(y)` (write `linkage(y, "ward")`), and of `dendrogram`
  `leaf_label_func`, `link_color_func`, `show_contracted` and `leaf_font_size`.

The method is the nearest-neighbour chain of D. Müllner, [Modern hierarchical, agglomerative
clustering algorithms](https://arxiv.org/abs/1109.2378), and for `"single"` Prim's tree.
