//! The range that the axes of a plot show, read back with `get_xlim` and `get_ylim` of `byplot`
//! (roadmap 3.15.66, decision 0046), built and run: matplotlib 3.11.2 gives the same numbers.

use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// Empty axes, lines, an axis turned round, limits set by the program, logarithmic axes, an image,
/// bars on their base, and axes that share the x of others each show matplotlib's range.
#[test]
fn ranges_read_back_are_matplotlibs() -> io::Result<()> {
    let program = r#"
import byplot as plt


def show(ax: plt.Axes) -> None:
    left, right = ax.get_xlim()
    bottom, top = ax.get_ylim()
    print(f"{left:.6f} {right:.6f} {bottom:.6f} {top:.6f}")


def main() -> None:
    x = Array([1.0, 2.0, 4.0])
    y = Array([-3.0, 5.0, 1.0])
    ax = plt.axes()
    show(ax)
    ax.plot(x, y)
    show(ax)
    ax.invert_yaxis()
    show(ax)
    ax.set_xlim(5, 0)
    show(ax)
    ax = plt.axes()
    ax.loglog(x, x * 100.0)
    show(ax)
    ax = plt.axes()
    ax.imshow(Array.zeros((3, 4)))
    show(ax)
    ax = plt.axes()
    ax.bar(x, x)
    show(ax)
    ax.set_ylim(0, 9)
    show(ax)
    right = plt.axes()
    right.plot(x + 3.0, y)
    ax.twinx(right)
    show(ax)
"#;
    let directory = package("plot-ranges", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let expected = "\
0.000000 1.000000 0.000000 1.000000
0.850000 4.150000 -3.400000 5.400000
0.850000 4.150000 5.400000 -3.400000
5.000000 0.000000 5.400000 -3.400000
0.933033 4.287094 93.303299 428.709385
-0.500000 3.500000 2.500000 -0.500000
0.410000 4.590000 0.000000 4.200000
0.410000 4.590000 0.000000 9.000000
0.280000 7.320000 0.000000 9.000000
";
    assert_eq!(String::from_utf8_lossy(&ran.stdout), expected);
    Ok(())
}
