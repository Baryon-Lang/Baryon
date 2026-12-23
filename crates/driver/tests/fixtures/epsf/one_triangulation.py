"""Photutils 3.1.1's `_interpolate_missing_data` with one stated choice between triangles that
tie, for `record.py`.

Known pixels lie on a grid, so four or more often share a circle, and then several triangulations
are Delaunay's. SciPy's takes the one Qhull happens on, which depends on the order of the pixels.
Baryon takes the one whose triangles all meet at the first pixel of the circle in reading order.
Of missing pixels outside every triangle, which take the nearest value, one with several as near
takes the first in reading order.
"""

import numpy as np
from scipy import interpolate
from scipy.spatial import Delaunay, QhullError


def one_triangulation(points):
    """SciPy's Delaunay triangulation, but where triangles share a circle those that meet at the
    first of its points."""
    mesh = Delaunay(points)
    corners = points[mesh.simplices]
    count = len(mesh.simplices)
    group = np.arange(count)

    def root(t):
        while group[t] != t:
            t = group[t]
        return t

    whole = np.rint(corners - corners[:, :1]).astype(np.int64)
    b, c = whole[:, 1], whole[:, 2]
    cross = 2 * (b[:, 0] * c[:, 1] - b[:, 1] * c[:, 0])
    b2, c2 = (b * b).sum(1), (c * c).sum(1)
    centre = np.stack([c[:, 1] * b2 - b[:, 1] * c2, b[:, 0] * c2 - c[:, 0] * b2], 1)
    for t in range(count):
        for k, u in enumerate(mesh.neighbors[t]):
            if u > t:
                far = np.setdiff1d(mesh.simplices[u], mesh.simplices[t])[0]
                d = np.rint(points[far] - corners[t, 0]).astype(np.int64)
                # on the circle: |d - centre / cross| is its radius, in whole numbers
                if int(d @ d) * int(cross[t]) == 2 * int(d @ centre[t]):
                    group[root(u)] = root(t)
    simplices, equations = [], []
    members = {}
    for t in range(count):
        members.setdefault(root(t), []).append(t)
    for first, triangles in members.items():
        ring = np.unique(mesh.simplices[triangles])
        middle = points[ring].mean(0)
        away = points[ring] - middle
        ring = ring[np.argsort(np.arctan2(away[:, 1], away[:, 0]), kind="stable")]
        ring = np.roll(ring, -int(np.argmin(ring)))
        for k in range(1, len(ring) - 1):
            simplices.append((ring[0], ring[k], ring[k + 1]))
            equations.append(mesh.equations[first])
    simplices = np.array(simplices, mesh.simplices.dtype)
    assert len(simplices) == count
    across = {}
    neighbors = np.full(simplices.shape, -1, mesh.neighbors.dtype)
    for t, triangle in enumerate(simplices):
        for k in range(3):
            side = tuple(sorted((int(triangle[k - 1]), int(triangle[k - 2]))))
            if side in across:
                u, j = across[side]
                neighbors[t, k], neighbors[u, j] = u, t
            across[side] = (t, k)
    mesh.simplices, mesh.neighbors, mesh.equations = simplices, neighbors, np.array(equations)
    return mesh


def interpolate_missing(data, mask, *, method="cubic"):
    """`data` with the pixels of `mask` filled."""
    out = np.array(data, dtype=float)
    if not mask.any():
        return out
    if mask.all():
        return np.full(out.shape, np.nan)
    y, x = np.indices(out.shape)
    known = np.column_stack([x[~mask], y[~mask]]).astype(float)
    out[mask] = np.nan
    try:
        surface = interpolate.CloughTocher2DInterpolator(one_triangulation(known), out[~mask])
        out[mask] = surface(np.column_stack([x[mask], y[mask]]))
    except (QhullError, ValueError):
        pass  # too few pixels, or all on one line
    left = ~np.isfinite(out)
    filled = np.argwhere(~left)
    values = out[~left]
    for i, j in np.argwhere(left):  # the nearest, and of those as near the first
        out[i, j] = values[np.argmin(((filled - (i, j)) ** 2).sum(1))]
    return out
