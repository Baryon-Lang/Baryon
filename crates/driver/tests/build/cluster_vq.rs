//! `cluster.vq`: points grouped round centres (roadmap 3.22.23).

use super::scipy::{matches_scipy, page_example_runs};
use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::Command;

/// Every start and every function on points at random places and on a grid, where many are equally
/// far from two centres, with `SciPy`'s centres for the same seed.
#[test]
fn centres_match_scipy() -> io::Result<()> {
    matches_scipy(
        "cluster-centres",
        include_str!("../fixtures/scipy/cluster_centres.byn"),
        include_str!("../fixtures/scipy/cluster_centres.txt"),
        1e-13,
    )
}

/// Large calls find near centres by a matrix product, use every core, and skip points whose centre
/// can't have changed. None may change a label or a digit of a distance: the program measures every
/// distance itself, also where the points lie far from 0, where the product says little. One of its
/// centres loses its points, which `kmeans2` warns of.
#[test]
fn skipped_work_changes_no_centre() -> io::Result<()> {
    super::library_warnings::prints_and_warns(
        "centres-ways",
        r#"
from cluster.vq import kmeans2, vq
from math import inf, sqrt
from random import default_rng


def wrong(
    x: Array[f64, 2], book: Array[f64, 2], codes: Array[int, 1], apart: Array[f64, 1]
) -> int:
    """How many points have another centre or distance than the plain search finds."""
    count = 0
    for i in range(x.shape[0]):
        least = inf
        best = 0
        for j in range(book.shape[0]):
            total = 0.0
            for f in range(x.shape[1]):
                total += (x[i, f] - book[j, f]) * (x[i, f] - book[j, f])
            if total < least:
                least = total
                best = j
        count += 1 if codes[i] != best or apart[i] != sqrt(least) else 0
    return count


def steps(x: Array[f64, 2], start: Array[f64, 2], iter: int) -> Array[f64, 2]:
    """`kmeans2` a step at a time, which has nothing to skip."""
    book = start.copy()
    for _ in range(iter):
        following, _ = kmeans2(x, book, iter=1)
        book = following.copy()
    return book


def main() -> Raises[None, ValueError]:
    for n, k, d in [(5000, 7, 2), (3000, 30, 12), (1000, 9, 40)]:
        for far in [0.0, 1e7]:
            x = default_rng(3).random((n, d)) + far
            for i in range(n // 2):
                for f in range(d):
                    x[i, f] = f64(int((x[i, f] - far) * 3.0)) + far
            book = x[:k, :].copy()
            codes, apart = vq(x, book)
            found, labels = kmeans2(x, book, iter=8)
            plain = steps(x, book, 8)
            before, _ = vq(x, steps(x, book, 7))
            print(wrong(x, book, codes, apart), (found == plain).all(), (labels == before).all())
"#,
        &"0 True True\n".repeat(6),
        "UserWarning: One of the clusters is empty. Re-run kmeans with a different \
         initialization.\n",
    )
}

/// The examples of the reference page print what the page says, and what `SciPy` prints.
#[test]
fn the_page_examples_run() -> io::Result<()> {
    page_example_runs(
        "page-centres",
        include_str!("../../../../docs/reference/cluster-vq.md"),
    )
}

/// What can't be grouped stops the program with `SciPy`'s message.
#[test]
fn impossible_arguments_panic() -> io::Result<()> {
    for (name, call, message) in [
        (
            "centres-columns",
            "vq(x, Array([[1.0]]))[0]",
            "same number of features",
        ),
        (
            "centres-infinite",
            "vq(x * inf, x)[0]",
            "must not contain infs or NaNs",
        ),
        (
            "centres-many",
            "kmeans(x, 9)[1]",
            "Cannot take a larger sample than population",
        ),
        ("centres-none", "kmeans(x, 0)[1]", "Asked for 0 clusters."),
        (
            "centres-start",
            "kmeans2(x, 2, minit=\"far\")[1]",
            "Unknown init method 'far'",
        ),
        (
            "centres-flat",
            "kmeans2(x, 2)[1]",
            "start from minit='points' or '++'",
        ),
        (
            "centres-empty",
            "kmeans2(x, Array([[0.0, 0.0], [99.0, 99.0]]), missing=\"raise\")[1]",
            "One of the clusters is empty.",
        ),
        (
            "centres-steps",
            "kmeans2(x, 2, iter=0)[1]",
            "Invalid iter (0)",
        ),
    ] {
        let program = format!(
            "from cluster.vq import kmeans, kmeans2, vq\nfrom math import inf\n\n\n\
             def main():\n    x = Array([[1.0, 1.0], [2.0, 2.0], [4.0, 4.0]])\n    \
             print({call}, kmeans(x, 1)[1], kmeans2(x, x)[1], vq(x, x)[1], inf)\n"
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
