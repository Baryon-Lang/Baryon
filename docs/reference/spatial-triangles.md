# Triangles, hulls and distances

`spatial` cuts the plane up by a set of points: `Delaunay` into triangles between them,
`ConvexHull` by the outline round them, and `Voronoi` into cells, one for each point with every
place that is nearer to it than to the others. `spatial.distance` measures how far apart points
are. The names, arguments and results are SciPy's; [`KDTree`](spatial.md) finds the nearest of many
points.

```python
from spatial import ConvexHull, Delaunay, Voronoi
from spatial.distance import cdist, pdist, squareform


def main() -> Raises[None, ValueError]:
    points = Array([[0.0, 0.0], [0.0, 1.1], [1.0, 0.0], [1.0, 1.0], [0.4, 0.5]])

    mesh = Delaunay(points)
    print(f"{len(mesh.simplices)} triangles")
    inside = mesh.find_simplex(Array([[0.9, 0.5], [3.0, 3.0]]))
    corners = mesh.simplices[inside[0], :].copy()
    a, b, c = corners[0], corners[1], corners[2]
    print(f"(0.9, 0.5) is between points {sorted([a, b, c])}, (3, 3) in triangle {inside[1]}")

    hull = ConvexHull(points)
    print(f"outline {hull.vertices}, {hull.area:.4f} long round {hull.volume:.4f}")

    cells = Voronoi(points)
    middle = cells.regions[cells.point_region[4]].copy()
    for corner in middle:
        print(f"({cells.vertices[corner, 0]:.4f}, {cells.vertices[corner, 1]:.4f})")

    print(cdist(points[0:2, :], points[2:5, :]))
    print(squareform(pdist(points[0:3, :], "cityblock")))
```

```text
4 triangles
(0.9, 0.5) is between points [2, 3, 4], (3, 3) in triangle -1
outline [0 2 3 1], 4.1050 long round 1.0500
(0.9083, 0.5000)
(0.4946, 0.9964)
(-0.1750, 0.5500)
(0.5000, 0.0100)
[[1.         1.41421356 0.64031242]
 [1.48660687 1.00498756 0.72111026]]
[[0.  1.1 1. ]
 [1.1 0.  2.1]
 [1.  2.1 0. ]]
```

## Triangles

`Delaunay(points)` takes one point to a row and gives triangles whose circles, through their three
corners, hold no other point. They are as far from thin as triangles between these points can be.

| Field or call | What it is |
| --- | --- |
| `simplices` | The three points of each triangle, turning left |
| `neighbors` | The triangle that faces each corner of each, -1 for none |
| `convex_hull` | The two points of each side of the outline |
| `coplanar` | The points left out because another has the same place: the point, a triangle beside it, the other point |
| `find_simplex(xi)` | The triangle that holds each row of `xi`, -1 outside them all |
| `vertex_neighbor_vertices()` | The points that share a side with point `k`: `indices[indptr[k] : indptr[k + 1]]` of the pair `(indptr, indices)` |

To draw the triangles, go round each with [`byplot`](plotting.md), where `ax = plt.axes()`:

```py
for t in range(len(mesh.simplices)):
    corners = [mesh.simplices[t, k] for k in [0, 1, 2, 0]]
    ax.plot(
        Array([points[i, 0] for i in corners]), Array([points[i, 1] for i in corners]), color="C0"
    )
```

## Outlines

`ConvexHull(points)` is the outline a rubber band takes round the points.

| Field | What it is |
| --- | --- |
| `vertices` | The points at its corners, turning left from the leftmost |
| `simplices`, `neighbors` | The two points of each side, and the two sides next to it |
| `equations` | For each side `a`, `b`, `c`: `a * x + b * y + c` is below 0 inside and 0 on the side |
| `area`, `volume` | The length of the outline and the area inside, by SciPy's names for a solid |
| `min_bound`, `max_bound` | The least and the greatest of each coordinate |

## Cells

`Voronoi(points)` gives each point its cell.

| Field | What it is |
| --- | --- |
| `vertices` | The corners of the cells |
| `regions[point_region[i]]` | The corners of the cell of point `i` in turn, with -1 where the cell is open to infinity |
| `ridge_points` | The two points that each side between cells lies halfway between |
| `ridge_vertices` | The two corners at its ends, -1 for a side that goes on for ever |

## Distances

`cdist(XA, XB, metric)` measures every row of one array against every row of another, on every core.
`pdist(X, metric)` measures every pair of rows of one and gives a list, which `squareform` turns
into a table and back. `directed_hausdorff(u, v)` gives how far the row of `u` furthest from all of
`v` is from it, with both rows.

| `metric`, and the function of two points | What it measures |
| --- | --- |
| `"euclidean"`, `"sqeuclidean"` | The straight distance, and its square |
| `"cityblock"`, `"chebyshev"` | The sum of the differences, and the largest |
| `"minkowski"`, with `p=` | The differences to the power `p`, summed, to the power `1 / p` |
| `"seuclidean"`, with `V=` | The straight distance in units of each column's spread; `V` is the variances, the data's own unless given |
| `"mahalanobis"`, with `VI=` | The same along each direction, from the inverse of the covariance |
| `"cosine"`, `"correlation"` | 1 less the cosine of the angle, and 1 less Pearson's correlation |
| `"canberra"`, `"braycurtis"` | Differences over sizes, one by one, and as sums |
| `"hamming"` | The part of the coordinates that differ |
| `"jensenshannon"` | How far apart two lists of chances are, NaN where one sums to 0. `scipy.spatial.distance.cdist` and `pdist` give infinity there, its own `jensenshannon` NaN |

`w=`, a weight for each coordinate, says how many times it counts, and 0 leaves it out. Every
measure takes it but `"seuclidean"`, `"mahalanobis"` and `"jensenshannon"`. `correlation(u, v,
centered=False)` leaves the means where they are, which is `cosine`.

```python
from spatial.distance import cdist, euclidean


def main():
    here = Array([0.0, 0.0, 9.0])
    there = Array([3.0, 4.0, 0.0])
    print(euclidean(here, there, w=Array([1.0, 1.0, 0.0])))
    places = Array([[0.0, 0.0], [1.0, 2.0]])
    print(cdist(places, places, "cityblock", w=Array([1.0, 10.0])))
```

```text
5.0
[[ 0. 21.]
 [21.  0.]]
```

`metric` can be a function of your own of two `Array[f64, 1]`. An array of booleans or whole
numbers goes in as `f64`: `1.0 * a`.

## Accuracy and speed

Which side of a line a point is on, and whether it is inside a circle, are answered without rounding
errors, so points on one line, on a grid or nearly in one place do no harm. Coordinates must be 0 or
between about 1e-70 and 1e70 in size.

The tests compare triangles, outlines and cells with SciPy 1.18.1 on random points, grids and a
cloud far from 0, and the measures to 12 decimals. For a million random points on one core,
`Delaunay` takes 0.9 s and SciPy 8.4 s, and `Voronoi` 1.8 s and 11.5 s.

## Differences from SciPy

- Points are in the plane. In three dimensions or more, `Delaunay`, `ConvexHull` and `Voronoi` raise
  `ValueError`; [`RBFInterpolator`](scattered-interpolation.md) works there without triangles.
- Triangles, sides and corners come in another order. Where four points or more are on one circle,
  such as those of a grid, there are several right sets of triangles, and Baryon may take another.
- For points close together and far from 0, by a millionth of that or less, SciPy's triangles can
  miss some points; Baryon's hold them all.
- `Voronoi.regions` has a cell for each point and no empty one. A point with the place of another
  has `point_region` -1.
- A mistake SciPy calls `QhullError` is a `ValueError`: fewer than three points, or all on one line.
- `vertex_neighbor_vertices` is a call, and `mahalanobis` needs `VI=`.
- `correlation` with `w=` is NaN where the values that count are all equal. SciPy gives NaN, 0 or 1
  there, by the rounding of their mean.
- Not built: `add_points`, `furthest_site`, `qhull_options`, `HalfspaceIntersection`,
  `SphericalVoronoi`, `geometric_slerp`, `spatial.transform`, the plots such as `voronoi_plot_2d`,
  and the measures of booleans, such as `"jaccard"`.
