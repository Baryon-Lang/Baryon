//! `SciPy`'s k-d tree, the `spatial` module (roadmap 3.22.2), against the queries `SciPy` 1.18.1
//! recorded in `tests/fixtures/spatial/`, and `SciPy`'s errors. The tree is split as `SciPy`
//! splits it and searched in `SciPy`'s order, so every index is `SciPy`'s and every distance
//! `SciPy`'s to the last bit; for the norm 3.5 the distances go through `pow`, which Baryon rounds
//! correctly on every platform.

use super::examples::prints;
use super::instructions::{Limit, compare};
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// How far, relative to it, a distance that went through `pow` may stray from `SciPy`'s: 0, every
/// bit, on every platform, since Baryon's maths functions are correctly rounded (roadmap 3.31.3).
const TOLERANCE: &str = "0";

/// `query`, `query_ball_point` and `query_pairs` give `SciPy`'s results in 180 cases: random
/// points in 1 to 5 dimensions, every norm, `eps` 0 and above, and every way of splitting, and
/// 30 queries on whole-number points, where tied neighbours may come in another order.
#[test]
fn kdtree_matches_scipy() -> io::Result<()> {
    let program = include_str!("../fixtures/spatial/kdtree.byn");
    let directory = package("spatial-kdtree", &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/spatial");
    fs::copy(fixtures.join("kdtree.txt"), directory.join("kdtree.txt"))?;
    fs::write(directory.join("tolerance.txt"), TOLERANCE)?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// A tree of 20,000 points, many of which share a coordinate, is split on every core into as many
/// nodes as `SciPy`'s, in every way of splitting, and gives `SciPy`'s neighbours (roadmap
/// 3.22.16).
#[test]
fn a_large_tree_is_split_as_scipy_splits_it() -> io::Result<()> {
    prints(
        "spatial-large-tree",
        "\
from spatial import KDTree


def main() -> Raises[None, ValueError]:
    points = Array.zeros((20000, 3))
    for j in range(20000):
        points[j, 0] = f64(j * 7919 % 20011) / 20011.0
        points[j, 1] = f64(j * 104729 % 1009) / 1009.0
        points[j, 2] = f64(j % 7) * 0.5
    for balanced in [True, False]:
        for compact in [True, False]:
            tree = KDTree(points, 10, compact, balanced)
            distances, indices = tree.query(points[:200, :] * 0.97 + 0.01, k=2)
            print(len(tree.tree.axes), indices.sum(), distances.sum())
",
        "\
6953 3314099 15.886974649182179
6967 3314099 15.886974649182179
6499 3314099 15.886974649182179
6469 3314099 15.886974649182179
",
    )
}

/// Points whose coordinates rise and fall again, as those of a scan out and back do, leave a
/// middle one that is hard to guess from three: finding it must not take a round for each point.
/// With such rounds a tree of 20,000 was 130 times the work of one of scattered points; it is as
/// much now.
#[test]
fn points_out_and_back_are_split_in_time() -> io::Result<()> {
    let program = "\
import sys

from spatial import KDTree


def main() -> Raises[None, ValueError]:
    part = sys.argv[1].copy()
    count = 20000
    points = Array.zeros((count, 3))
    for i in range(count):
        points[i, :] = f64(min(i, count - i) if part == \"scan\" else i * 7919 % count)
    if part != \"nothing\":
        tree = KDTree(points)
        distances, indices = tree.query(Array([[7.0, 7.0, 7.4]]), k=2)
        assert part != \"scan\" or (indices.sum() == count and distances.max() < 0.5)
";
    compare(
        "spatial-out-and-back",
        program,
        &[Limit {
            usual: "scattered",
            tested: "scan",
            times: 10.0,
        }],
    )
}

/// Bad points and settings raise `SciPy`'s errors with its messages, a query past the last
/// point gives `SciPy`'s infinite distance and index `n`, and the tree's fields are `SciPy`'s. An
/// empty list of neighbours panicked (roadmap 1.9.1421, issue #2072).
#[test]
fn bad_trees_and_queries_raise_scipys_errors() {
    let program = "\
from math import inf, nan
from spatial import KDTree, cKDTree


def main() -> Raises[None, ValueError]:
    points = Array([[0.0, 0.0], [1.0, 0.0], [0.0, 2.0]])
    try:
        KDTree(Array([[0.0, 1.0], [nan, 0.0]]))
    except ValueError as error:
        print(error.message)
    try:
        KDTree(points, leafsize=0)
    except ValueError as error:
        print(error.message)
    tree = cKDTree(points)
    try:
        tree.query(Array([1.0, 2.0, 3.0]))
    except ValueError as error:
        print(error.message)
    try:
        tree.query(Array([[1.0, 2.0, 3.0]]))
    except ValueError as error:
        print(error.message)
    try:
        tree.query(Array([1.0, 2.0]), p=0.5)
    except ValueError as error:
        print(error.message)
    try:
        tree.query(Array([1.0, 2.0]), k=0)
    except ValueError as error:
        print(error.message)
    none: list[int] = []
    try:
        tree.query(Array([1.0, 2.0]), k=none)
    except ValueError as error:
        print(error.message)
    try:
        tree.query(Array([[1.0, 2.0]]), k=none)
    except ValueError as error:
        print(error.message)
    try:
        tree.query_ball_point(Array([1.0, inf]), 1.0)
    except ValueError as error:
        print(error.message)
    try:
        KDTree(Array([[1e300, 0.0], [-1e300, 1.0]])).query_pairs(1.0, p=1e10)
    except ValueError as error:
        print(error.message)
    distances, indices = tree.query(Array([0.9, 0.1]), k=5)
    print(distances, indices)
    print(tree.query_ball_point(Array([[0.0, 0.0], [5.0, 5.0]]), 1.0))
    print(tree.query_pairs(2.0))
    print(tree.n, tree.m, tree.leafsize, tree.maxes, tree.mins)

";
    prints(
        "spatial-errors",
        program,
        "data must be finite, check for nan or inf values\n\
         leafsize must be at least 1\n\
         x must consist of vectors of length 2 but has shape (3,)\n\
         x must consist of vectors of length 2 but has shape (1, 3)\n\
         Only p-norms with 1<=p<=infinity permitted\n\
         zero-size array to reduction operation maximum which has no identity\n\
         zero-size array to reduction operation maximum which has no identity\n\
         zero-size array to reduction operation maximum which has no identity\n\
         'x' must be finite, check for nan or inf values\n\
         Encountering floating point overflow. The value of p too large for this dataset; \
         For such large p, consider using the special case p=np.inf . \n\
         [0.14142136 0.90553851 2.1023796         inf        inf] [1 0 2 3 3]\n\
         [[0, 1], []]\n\
         [(0, 1), (0, 2)]\n\
         3 2 16 [1. 2.] [0. 0.]\n",
    )
    .unwrap();
}

/// The rows of a matrix are searched in blocks that share the memory of a search (roadmap 3.22.18):
/// each gives what its point gives alone, on a grid full of ties too, for numbers of rows around
/// the size from which cores share them and in one to four dimensions; and Shepard's interpolation
/// of them gives each position's value alone.
#[test]
fn many_points_are_searched_as_one_is() {
    let program = "\
from math import inf
from photutils.utils import ShepardIDWInterpolator
from random import Philox
from spatial import KDTree


def spread(draws: InOut[Philox], rows: int, m: int, steps: f64) -> Array[f64, 2]:
    points = Array.zeros((rows, m))
    for i in range(rows):
        for j in range(m):
            points[i, j] = f64(int(draws.uniform() * steps)) * 5.0 / steps
    return points


def main() -> Raises[None, ValueError]:
    draws = Philox(7)
    for m in range(1, 5):
        wrong = 0
        for steps in [5.0, 1.0e6]:
            known = spread(draws, 300, m, steps)
            tree = KDTree(known, leafsize=3)
            made = ShepardIDWInterpolator(known, known[:, 0].copy())
            for rows in [1, 63, 64, 65, 400]:
                wanted = spread(draws, rows, m, steps)
                values = made(wanted)
                for p in [1.0, 2.0, 3.0, inf]:
                    for reach in [0.4, inf]:
                        far, near = tree.query(wanted, k=5, p=p, distance_upper_bound=reach)
                        for i in range(rows):
                            point = wanted[i, :].copy()
                            one, at = tree.query(point, k=5, p=p, distance_upper_bound=reach)
                            is_same = (one == far[i, :]).all() and (at == near[i, :]).all()
                            wrong += int(not is_same)
                for i in range(rows):
                    wrong += int(made(wanted[i : i + 1, :].copy())[0] != values[i])
        print(m, wrong)
";
    prints("spatial-rows", program, "1 0\n2 0\n3 0\n4 0\n").unwrap();
}

/// The worked example `docs/examples/find_stars.byn` prints what its twin in `SciPy` printed:
/// the peaks of a smoothed star field, the flux of each star's patch and its nearest
/// neighbour from the k-d tree.
#[test]
fn find_stars_example_prints_scipys_numbers() {
    prints(
        "example-find-stars",
        include_str!("../../../../docs/examples/find_stars.byn"),
        "peaks: 6\n\
         star 1 at (70, 8) in patch 1: flux 7019.8, nearest 3 at 33.1 pixels\n\
         star 2 at (12, 15) in patch 2: flux 11283.6, nearest 3 at 28.9 pixels\n\
         star 3 at (40, 22) in patch 3: flux 4183.7, nearest 2 at 28.9 pixels\n\
         star 4 at (73, 42) in patch 4: flux 22546.3, nearest 5 at 10.0 pixels\n\
         star 5 at (65, 48) in patch 4: flux 22546.3, nearest 4 at 10.0 pixels\n\
         star 6 at (30, 50) in patch 5: flux 1973.0, nearest 3 at 29.7 pixels\n\
         patches: 5\n",
    )
    .unwrap();
}
