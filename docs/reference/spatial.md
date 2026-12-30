# Nearest neighbours: `spatial`

`spatial` is SciPy's k-d tree: a set of points sorted once into nested boxes, so that the
nearest neighbours of a point, every point within a distance of it, or every pair of points
closer than a distance are found without measuring every distance (roadmap 3.22.2). Matching a
list of detected stars to a catalog, finding a star's nearest neighbour to flag crowding, and
grouping close sources all start from one. It keeps the names of `scipy.spatial`, and every
index and distance is SciPy 1.18.1's, to the last bit.

```python
from spatial import KDTree


def main() -> Raises[None, ValueError]:
    stars = Array([[0.0, 0.0], [1.0, 0.0], [0.0, 2.0], [3.0, 3.0]])
    tree = KDTree(stars)
    distances, indices = tree.query(Array([0.9, 0.1]), k=2)
    print(distances)
    print(indices)
    print(tree.query_ball_point(Array([0.0, 0.0]), 2.0))
    print(tree.query_pairs(1.5))
```

It prints:

```text
[0.14142136 0.90553851]
[1 0]
[0, 1, 2]
[(0, 1)]
```

SciPy prints the same, but for the last line, which it gives as the set `{(0, 1)}`. The worked
example [`find_stars.byn`](../examples/find_stars.byn) finds each star's nearest neighbour in
an image; its twin in SciPy is in
[Image filters and measurements](ndimage.md#side-by-side-with-scipy).

## What it holds

| Name | What it does |
| --- | --- |
| `KDTree(data, leafsize=10, compact_nodes=True, balanced_tree=True)` | The tree of `data`, an `Array[f64, 2]` of one point per row, in any number of dimensions |
| `cKDTree(data, leafsize=16, compact_nodes=True, balanced_tree=True)` | The same tree; SciPy's older name, with its larger default `leafsize` |
| `tree.query(x, k=1, eps=0.0, p=2.0, distance_upper_bound=inf)` | The distances to and indices of the `k` nearest points to `x`, nearest first, or for `k` a list such as `[1, 3]`, the first and third nearest; for an image of points, one row per point. The answer for one point is two arrays too, of one value each for `k=1`: `distance, place = tree.query(x)`, then `distance[0]` |
| `tree.query_ball_point(x, r, p=2.0, eps=0.0)` | The indices of the points within `r` of `x`, in rising order; for an image of points, one list per point |
| `tree.query_pairs(r, p=2.0, eps=0.0)` | Every pair `(i, j)`, `i < j`, of points at most `r` apart, in rising order |
| `tree.data`, `n`, `m`, `leafsize`, `maxes`, `mins` | The points, how many there are, their dimension, the leaf size, and the largest and smallest coordinate along each axis |

`p` picks the distance: 2 is the straight-line distance, 1 the sum of the differences along
each axis, `inf` the largest of them, and any other `p` at least 1 the Minkowski norm. With
`eps` above 0 the searches may stop early: a neighbour may be up to `1 + eps` times further than
the true one, and a point or pair up to `r * (1 + eps)` away may be taken in. A neighbour that
`query` does not find within `distance_upper_bound`, or past the number of points, is at
infinity with index `n`.

`balanced_tree=True` splits each box at the median point along its widest axis; False splits it
in the middle, sliding the split to the nearest point when one side would be empty.
`compact_nodes=True` shrinks each box to the points it holds. Neither changes a result, only how
fast it is found.

### Errors

`KDTree` raises `ValueError` with SciPy's message for a NaN or infinite coordinate or a
`leafsize` below 1. A query raises it for a point of the wrong length or not finite, a `p`
below 1, a `k` below 1, an empty list `k`, or, in `query_pairs`, a `p` so large that a distance
overflows.

## Cost

A tree of 200,000 points in three dimensions, built with `--release` on a 2.3 GHz Xeon, takes 66 ms
on one core and 30 on four; SciPy, which builds on one, takes 63. A tree of more than 4,096 points is
built on every core, and the points are kept once more in the order of the nodes, so a search reads
neighbours that lie together (roadmap 3.22.16).

Building the tree sorts the points into boxes: about `n log n` steps, and a copy of the points
and their order. A query visits about `log n` boxes and measures the points of the few leaves
nearest it, against `n` distances for a search through every point: for 100,000 stars, about 17
levels of boxes and a few dozen distances. The cost grows with the dimension, and past about 20
dimensions a tree is little better than measuring every distance. `query_ball_point` and
`query_pairs` also visit every box wholly inside the distance and take its points without
measuring them, so their cost grows with how many they find. `query` shares the rows of a matrix of
points among the cores, 64 of them at a time with one memory for their searches: 100,000 points
among 10,000 in the plane take 37 ms on one core for the nearest and 90 for the nearest eight, where
SciPy takes 40 and 90, and 13 and 27 on four (roadmap 3.22.18).

## For SciPy users

| SciPy | Baryon | Differences |
| --- | --- | --- |
| `from scipy.spatial import KDTree` | `from spatial import KDTree` | A top-level module, as the standard library names SciPy's subpackages ([decision 0054](../decisions/0054-scipy-module-names.md)) |
| `tree.query(x, k=3, p=1.0, eps=0.5)` | The same | None, to the last bit |
| `d, i = tree.query(x)` giving a number and an index | An array of one distance and one of one index | `k=1` keeps its axis: `d[0]` and `i[0]` are SciPy's |
| `tree.query(x, k=[1, 0])` | `ValueError`, "k must be at least 1" | SciPy 1.18.1 returns a NaN distance and a stray index for a 0 in the list, and crashes for `k=[0]`; `k=0` and an empty list raise NumPy's message in both |
| `tree.query_ball_point(x, r)` | Always sorted | SciPy leaves a single point's list unsorted unless `return_sorted=True` |
| `tree.query_pairs(r)` giving a set | A sorted list of tuples | `output_type="ndarray"` is not needed: the list is in rising order |
| Equal distances | The same distances | Points at exactly the same distance may come in another order: inside a leaf SciPy keeps the order its C++ library's partition left, which Baryon does not copy (the chief designer, 2026-12-14) |
| `query_ball_point(..., return_length=True)`, `workers=` | Coming | `len()` of each list; one thread |
| `KDTree(data, boxsize=...)`, `count_neighbors`, `query_ball_tree`, `sparse_distance_matrix` | Coming | Roadmap 3.22 |
| `scipy.spatial.distance`, `Delaunay`, `ConvexHull`, `Voronoi` | The same | [Triangles, hulls and distances](spatial-triangles.md) |

## Validation

[`record.py`](../../crates/driver/tests/fixtures/spatial/record.py) runs SciPy 1.18.1 and writes 180
cases. 150 are on random points in 1 to 5 dimensions: 50 of `query`, with `k` a number or a list, 50
of `query_ball_point` and 50 of `query_pairs`, each with `p` 1, 2, 3.5 or infinity, `eps` 0 or
above, a random `leafsize` from 1 to 19 and every choice of `balanced_tree` and `compact_nodes`. The
other 30 are `query` on points and query points of whole numbers, where many distances tie.
`crates/driver/tests/build/spatial.rs` builds the same trees, runs the same queries and compares
every index and distance bit for bit, then checks SciPy's error messages word for word. Of points
at the same distance, an index that differs from SciPy's passes when its point lies at that
distance and no point is named twice.

The tree is split where SciPy's is, its boxes are searched in SciPy's order and each distance is
summed in SciPy's order, so the distances are SciPy's on every processor, and so is every neighbour
but the order of tied ones. For `p` 3.5 the distances go through `pow`, so SciPy's were recorded
with Baryon's [correctly rounded functions](array-functions.md#correct-rounding), and they match to
the last bit.
