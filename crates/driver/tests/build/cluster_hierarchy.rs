//! `cluster.hierarchy`: points grouped into a tree of clusters (roadmap 3.22.22).

use super::scipy::{matches_scipy, page_example_runs};
use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::Command;

/// Every method of `linkage` on points at random places and on a grid, where many distances are
/// equal, and what the other functions make of the joins.
#[test]
fn trees_match_scipy() -> io::Result<()> {
    matches_scipy(
        "cluster-trees",
        include_str!("../fixtures/scipy/cluster_trees.byn"),
        include_str!("../fixtures/scipy/cluster_trees.txt"),
        1e-13,
    )
}

/// The list of distances is closed up as clusters go, and "single" makes its distances as it needs
/// them. Neither may change a join: many points give what a list, a function of two points and the
/// largest of the joins below give, and `single` of points what it gives of their list.
#[test]
fn many_points_give_the_same_joins_by_every_way() -> io::Result<()> {
    super::examples::prints(
        "cluster-ways",
        r#"
from cluster.hierarchy import cophenet, fcluster, linkage
from math import sqrt
from random import default_rng
from spatial.distance import pdist


def apart(u: Array[f64, 1], v: Array[f64, 1]) -> f64:
    total = 0.0
    for i in range(len(u)):
        total += (u[i] - v[i]) * (u[i] - v[i])
    return sqrt(total)


def same(a: Array[f64, 2], b: Array[f64, 2]) -> bool:
    for i in range(a.shape[0]):
        for j in range(4):
            if a[i, j] != b[i, j]:
                return False
    return True


def main() -> Raises[None, ValueError]:
    points = default_rng(5).random((400, 3))
    for i in range(400):
        points[i, 0] = f64(int(points[i, 0] * 3.0))
        points[i, 1] = f64(int(points[i, 1] * 3.0))
    pairs = pdist(points)
    for method in ["single", "complete", "average", "weighted"]:
        joins = linkage(points, method)
        print(same(joins, linkage(pairs, method)), same(joins, linkage(points, method, apart)))
    # "complete" joins two clusters at the distance of their furthest points, so no two points are
    # further apart than the join that brought them together.
    joined = cophenet(linkage(pairs, "complete"))
    nearer = 0
    for i in range(len(pairs)):
        nearer += 1 if joined[i] < pairs[i] else 0
    print(nearer)
    # The shortest tree: no two clusters of "single" are nearer than the distance of the cut.
    groups = fcluster(linkage(points), 0.1, "distance")
    wrong = 0
    place = 0
    for i in range(400):
        for j in range(i + 1, 400):
            wrong += 1 if pairs[place] <= 0.1 and groups[i] != groups[j] else 0
            place += 1
    print(wrong, groups.max() > 9)
"#,
        "True True\nTrue True\nTrue True\nTrue True\n0\n0 True\n",
    )
}

/// The tree drawn on axes, its root at each side, and cut short: the range shown, the names of the
/// ticks, and a line for each colour.
#[test]
fn a_tree_is_drawn_on_axes() -> io::Result<()> {
    super::examples::prints(
        "cluster-drawn",
        r#"
import byplot as plt

from cluster.hierarchy import dendrogram, linkage


def main():
    joins = linkage(Array([[0.0], [1.0], [3.0], [7.0], [15.0]]))
    for orientation in ["top", "bottom", "left", "right"]:
        ax = plt.axes()
        tree = dendrogram(joins, orientation=orientation, labels=["a", "b", "c", "d", "e"], ax=ax)
        print(ax.xlim, ax.ylim, len(ax.artists), tree.ivl, tree.color_list)
    ax = plt.axes()
    dendrogram(joins, p=2, truncate_mode="lastp", no_labels=True, ax=ax)
    print(ax.xlim, len(ax.artists))
"#,
        "(0.0, 50.0) (0.0, 8.4) 2 ['e', 'd', 'c', 'a', 'b'] ['C1', 'C1', 'C1', 'C0']\n\
         (0.0, 50.0) (8.4, 0.0) 2 ['e', 'd', 'c', 'a', 'b'] ['C1', 'C1', 'C1', 'C0']\n\
         (8.4, 0.0) (0.0, 50.0) 2 ['e', 'd', 'c', 'a', 'b'] ['C1', 'C1', 'C1', 'C0']\n\
         (0.0, 8.4) (0.0, 50.0) 2 ['e', 'd', 'c', 'a', 'b'] ['C1', 'C1', 'C1', 'C0']\n\
         (0.0, 20.0) 1\n",
    )
}

/// The examples of the reference page print what the page says, and what `SciPy` prints.
#[test]
fn the_page_examples_run() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/cluster-hierarchy.md");
    let (printing, drawing) = page.split_once("## Drawing the tree\n").unwrap_or_default();
    assert!(drawing.contains("dendrogram("), "the page draws a tree");
    page_example_runs("page-cluster", printing)
}

/// What is no list of distances, no tree or no method stops the program.
#[test]
fn impossible_arguments_panic() -> io::Result<()> {
    for (name, call, message) in [
        (
            "cluster-length",
            "linkage(Array([1.0, 2.0]))[0, 0]",
            "must be a binomial coefficient",
        ),
        (
            "cluster-empty",
            "linkage(Array.zeros((1, 2)))[0, 0]",
            "cannot be determined on an empty distance matrix",
        ),
        (
            "cluster-infinite",
            "linkage(Array([1.0, nan, 2.0]), \"ward\")[0, 0]",
            "must contain only finite values",
        ),
        (
            "cluster-method",
            "linkage(Array([1.0]), \"nearest\")[0, 0]",
            "Invalid method: nearest",
        ),
        (
            "cluster-metric",
            "linkage(Array([[1.0], [2.0]]), \"ward\", \"cityblock\")[0, 0]",
            "require the distance metric to be Euclidean",
        ),
        (
            "cluster-negative",
            "linkage(Array([-9.0, 1.0, 1.0]), \"median\")[1, 2]",
            "contain negative entries",
        ),
        (
            "cluster-twice",
            "leaves_list(Array([[0.0, 1.0, 1.0, 2.0], [1.0, 2.0, 2.0, 3.0]]))[0]",
            "uses the same cluster more than once",
        ),
        (
            "cluster-none",
            "fcluster(linkage(Array([1.0])), 0, \"maxclust\")[0]",
            "`t` must be at least 1 cluster",
        ),
    ] {
        let program = format!(
            "from cluster.hierarchy import fcluster, leaves_list, linkage\nfrom math import nan\n\n\n\
             def main():\n    print({call}, nan)\n"
        );
        let directory = package(name, &[("main.byn", &program)])?;
        let (output, executable) = baryon_build(&directory)?;
        assert!(output.status.success(), "{}", stderr(&output));
        let run = Command::new(&executable).output()?;
        assert!(!run.status.success(), "{name}");
        assert!(panic_report(&run).contains(message), "{}", stderr(&run));
    }
    Ok(())
}
