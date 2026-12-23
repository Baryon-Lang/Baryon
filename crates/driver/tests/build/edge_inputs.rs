//! Frames, plots, printing and optimizers given inputs at the edge of what they take finish
//! with a result or a named panic, never a hang, an overflow, a crash or memory no machine has
//! (Neon's issues #1235, #1237, #1246, #1255, #1256, #1257, #1262, #1402 and #1497).
use super::{baryon_build, package, panic_report, stderr};
use std::process::Command;

/// Frames sort, group, deduplicate and count keys at the ends of the range a counting sort
/// takes (roadmap 1.9.987) and float keys whose spread is among the smallest numbers (roadmap
/// 1.9.996), and an empty array with a dimension of 2**32 prints `[]` (roadmap 1.9.985).
#[test]
fn frames_and_arrays_at_the_edge_print_their_result() {
    let directory = package("edge-frames", &[("main.byn", FRAMES)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output().unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "                     k    v\n\
         0 -4611686018427387904  2.0\n\
         1  4611686018427387904  1.0\n\
         2  4611686018427387904  3.0\n\
         \x20                    k    s\n\
         0 -4611686018427387904  2.0\n\
         1  4611686018427387904  4.0\n\
         (3, 2)\n\
         \x20                    k  count\n\
         0  4611686018427387904      2\n\
         1 -4611686018427387904      1\n\
         0.0 (2, 2)\n(8405000, 3)\n[]\n"
    );
}

/// The program of [`frames_and_arrays_at_the_edge_print_their_result`].
const FRAMES: &str = r#"class Row(Struct):
    k: i64
    v: f64


class SubRow(Struct):
    k: f64
    v: i64


def main():
    df: DataFrame[Row] = DataFrame({
        "k": Array([4611686018427387904, -4611686018427387904, 4611686018427387904]),
        "v": Array([1.0, 2.0, 3.0]),
    })
    print(df.sort_values("k"))
    print(df.groupby("k").agg(s=("v", "sum")))
    print(df.drop_duplicates().shape)
    print(df.value_counts("k"))
    n = 4100
    xs = Array.zeros(n)
    vs = Array.fill((n,), 0)
    for i in range(n):
        vs[i] = i
        xs[i] = 1.0e-320 if i % 2 == 1 else 0.0
    a: DataFrame[SubRow] = DataFrame({"k": xs.copy(), "v": vs.copy()})
    b: DataFrame[SubRow] = DataFrame({"k": xs, "v": vs})
    print(a.sort_values("k").k[2049], a.value_counts("k").shape)
    print(a.merge(b, on="k", how="inner").shape)
    print(Array.zeros((0, 4294967296)))
"#;

/// Plots whose lines, markers, bars, images and labels reach past what a pixel position holds
/// are drawn and saved as PNG, SVG and PDF: a dashed line a hair wide (roadmap 1.9.910), a
/// marker 1e12 points across (1.9.911), a line, a scatter and an image reaching 1e20 and a bar
/// of NaN height (1.9.912), markers of NaN and infinite size (1.9.1260), and a title
/// `$\mathdefault{}$` (1.9.1088).
#[test]
fn plots_at_the_edge_are_saved() {
    let directory = package("edge-plots", &[("main.byn", PLOTS)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable)
        .current_dir(&*directory)
        .output()
        .unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "edge.png\nedge.svg\nedge.pdf\n"
    );
}

/// The program of [`plots_at_the_edge_are_saved`].
const PLOTS: &str = r#"import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    for name in ["edge.png", "edge.svg", "edge.pdf"]:
        ax = plt.axes()
        ax.plot(Array([0.0, 1.0]), Array([0.0, 1.0]), linestyle="--", linewidth=1e-20)
        ax.plot(Array([0.0, 1.0]), Array([1.0, 0.0]), marker="o", markersize=1e12)
        ax.plot(Array([0.0, 1e20]), Array([0.0, 1e20]))
        ax.scatter(Array([0.5, 1e20]), Array([0.5, 1e20]))
        ax.scatter(Array([0.5]), Array([0.5]), s=0.0 / 0.0)
        ax.scatter(Array([0.5]), Array([0.5]), s=1.0 / 0.0)
        ax.bar(Array([0.2, 0.8]), Array([0.5, 0.0 / 0.0]))
        ax.imshow(Array.ones((4, 4)), extent=(0.0, 1e20, 0.0, 1.0), aspect="auto")
        ax.set_xlim(0.0, 1.0)
        ax.set_ylim(0.0, 1.0)
        ax.set_title("$\\mathdefault{}$")
        ax.savefig(name)
        print(name)
"#;

/// Calls `SciPy` or matplotlib refuse with a `ValueError` panic with its message: Nelder-Mead
/// with an empty `x0` past its first test (roadmap 1.9.917), and a `Polygon` whose vertices do
/// not have two columns (roadmap 1.9.1021), which also leaked in a release build.
#[test]
fn refused_inputs_panic_with_a_message() {
    for (name, program, expected) in REFUSED {
        let directory = package(name, &[("main.byn", program)]).unwrap();
        let (output, executable) = baryon_build(&directory).unwrap();
        assert!(output.status.success(), "{}", stderr(&output));
        let ran = Command::new(&executable).output().unwrap();
        assert_eq!(ran.status.code(), Some(101), "{name}");
        let report = panic_report(&ran);
        assert_eq!(report.lines().next(), Some(expected), "{name}");
    }
}

/// Each program that panics: its package name, its text and the first line of its report.
const REFUSED: [(&str, &str, &str); 2] = [
    (
        "edge-nelder-mead",
        "\
import math
import optimize


def f(x: Array[f64, 1]) -> f64:
    return 1.0


def main():
    r = optimize.minimize(f, Array.zeros(0), method=\"Nelder-Mead\", tol=math.nan, maxiter=5)
    print(r.fun)
",
        "panic: assertion failed: n > 0, \"zero-size array to reduction operation maximum which \
         has no identity\"",
    ),
    (
        "edge-polygon",
        "\
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    ax = plt.axes()
    pts: Array[f64, 2] = Array.zeros((3, 1))
    ax.add_patch(plt.Polygon(pts))
    print(\"ok\")
",
        "panic: assertion failed: xy.shape[1] == 2, \"'vertices' must be 2D with shape (N, 2)\"",
    ),
];
