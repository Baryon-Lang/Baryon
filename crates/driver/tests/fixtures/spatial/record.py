"""Record SciPy 1.18.1's `scipy.spatial` k-d tree for the tests of Baryon's `spatial` module
(roadmap 3.22.2).

Usage: python3 -I record.py

Run it with SciPy 1.18.1 and NumPy 2.5.5 installed. It writes `kdtree.txt` beside itself: 180
cases on random points in 1 to 5 dimensions, the last 30 on whole numbers, with random leaf
sizes, balanced or sliding-midpoint splits, compact nodes or not, the norms p = 1, 2, 3.5 and
infinity, and eps 0 or above. A third of the cases are `query` (a point or several, `k` a
number, written `k=`, or a list, written `ks=`, with and without `distance_upper_bound`), a
third `query_ball_point` (a point or several), and a third `query_pairs`. Per case four lines: a
header `kind n m key=value...`, the points in C order, the query points in C order or `-`, and
the result: for `query` the distances, then `|`, then the indices; for `query_ball_point` each
point's sorted indices, the points separated by `;`; for `query_pairs` the sorted pairs, each `i
j`. In the first 150 cases the points are unrounded random floats, so no two distances tie; in
the last 30, `query` on whole-number points and query points, many distances tie, and which tied
neighbour comes first is the order SciPy's build leaves the points in; the test accepts them in
any order.

Every float is written with `repr`, so it reads back to the same bits.
"""

import pathlib

import numpy as np
import scipy
from scipy.spatial import KDTree

SEED = 3222  # the random cases, for row 3.22.2
NORMS = [1.0, 2.0, 2.0, 3.5, np.inf]
HERE = pathlib.Path(__file__).parent


def text(values):
    """Values in C order, one line."""
    flat = np.asarray(values, dtype=np.float64).ravel()
    if flat.size == 0:
        return "-"
    return " ".join(repr(float(value)) for value in flat)


def integers(values):
    """Whole numbers in C order, one line."""
    return " ".join(str(int(value)) for value in np.asarray(values).ravel())


def main():
    """Checks the versions, then writes `kdtree.txt`."""
    assert scipy.__version__ == "1.18.1", scipy.__version__
    assert np.__version__ == "2.5.5", np.__version__
    rng = np.random.default_rng(SEED)
    lines = []
    for case in range(180):
        kind = ["query", "ball", "pairs"][case % 3] if case < 150 else "query"
        n = int(rng.integers(0 if kind == "query" else 1, 120))
        m = int(rng.integers(1, 6))
        data = rng.normal(0.0, 1.0, (n, m)) * rng.uniform(0.5, 3.0, m)
        if case >= 150:
            data = rng.integers(0, 6, (n, m)).astype(float)
        leafsize = int(rng.integers(1, 20))
        compact = bool(rng.random() < 0.7)
        balanced = bool(rng.random() < 0.7)
        p = float(NORMS[rng.integers(len(NORMS))])
        eps = float(rng.choice([0.0, 0.0, 0.1, 0.5, 2.0]))
        tree = KDTree(data, leafsize=leafsize, compact_nodes=compact, balanced_tree=balanced)
        keys = (f"leafsize={leafsize} compact={int(compact)} balanced={int(balanced)} "
                f"p={p!r} eps={eps!r}")
        many = bool(rng.random() < 0.5)
        queries = rng.normal(0.0, 1.5, (int(rng.integers(1, 6)) if many else 1, m))
        if case >= 150:
            queries = rng.integers(0, 6, queries.shape).astype(float)
        if kind == "query":
            if rng.random() < 0.5:
                k = int(rng.integers(1, 8))
                keys += f" k={k}"
            else:
                k = sorted({int(value) for value in rng.integers(1, 10, 3)})
                keys += " ks=" + ",".join(str(value) for value in k)
            bound = np.inf
            if rng.random() < 0.3:
                bound = float(np.round(rng.uniform(0.3, 3.0), 2))
            keys += f" bound={bound!r} many={int(many)}"
            point = queries if many else queries[0]
            wanted = k if isinstance(k, list) else list(range(1, k + 1))
            distances, indices = tree.query(point, k=wanted, eps=eps, p=p,
                                            distance_upper_bound=bound)
            result = text(distances) + " | " + integers(indices)
        elif kind == "ball":
            r = float(np.round(rng.uniform(0.2, 2.5), 2))
            keys += f" r={r!r} many={int(many)}"
            point = queries if many else queries[0]
            found = tree.query_ball_point(point, r, p=p, eps=eps, return_sorted=True)
            groups = list(found) if many else [found]
            result = ";".join(integers(sorted(group)) or "-" for group in groups)
        else:
            r = float(np.round(rng.uniform(0.1, 1.5), 2))
            keys += f" r={r!r}"
            queries = np.zeros((0, m))
            found = sorted(tree.query_pairs(r, p=p, eps=eps))
            result = integers(np.array(found).ravel()) or "-"
        lines += [f"{kind} {n} {m} {keys}", text(data), text(queries), result]
    (HERE / "kdtree.txt").write_text("\n".join(lines) + "\n")


main()
