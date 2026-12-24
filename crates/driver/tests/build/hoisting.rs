//! Bounds-check hoisting (roadmap 3.2), built and run: a loop whose index checks are made
//! before it gives the same results, and a loop with an index out of range panics at the same
//! element, with the same message and line, as without hoisting.

use super::{baryon_build, package, panic_report, stderr};
use driver::{Profile, Session};
use std::io;
use std::process::Command;

/// Builds `program` as the package `name`, runs it, and returns its exit code, standard output
/// and panic report.
fn run(name: &str, program: &str) -> io::Result<(Option<i32>, String, String)> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&executable).output()?;
    Ok((
        run.status.code(),
        String::from_utf8_lossy(&run.stdout).into_owned(),
        panic_report(&run),
    ))
}

/// A stencil over the counter, a 2D loop over an invariant row, and a constant index all run
/// in the copy without checks, and compute what they compute with them.
#[test]
fn hoisted_loops_compute_the_same_results() {
    let program = "\
def smooth(u: Array[f64, 1], out: InOut[Array[f64, 1]]):
    for i in range(1, len(u) - 1):
        out[i] = u[i] + 0.25 * (u[i - 1] + u[i + 1] - 2.0 * u[i]) + u[0]


def scale(a: Array[f64, 2], b: InOut[Array[f64, 2]]):
    for i in range(a.shape[0]):
        for j in range(a.shape[1]):
            b[i, j] = 0.5 * b[i, j] + a[i, j]


def main():
    u = Array.zeros((9,))
    u[4] = 16.0
    out = u.copy()
    for _ in range(3):
        smooth(u, out)
        u, out = out, u
    a = Array.fill((3, 4), 1.0)
    b = Array.zeros((3, 4))
    for _ in range(2):
        scale(a, b)
    print(u)
    print(b.sum())
";
    let (code, stdout, report) = run("hoisting-results", program).unwrap();
    assert_eq!((code, report.as_str()), (Some(0), ""));
    assert_eq!(
        stdout,
        "[0.   0.25 1.5  3.75 5.   3.75 1.5  0.25 0.  ]\n18.0\n"
    );
}

/// A loop whose last pass reads past the end fails the checks before it, so it runs as written
/// and panics at that pass; so does a loop whose first pass reads before the start.
#[test]
fn an_index_out_of_range_panics_at_the_same_pass() {
    let past_end = "\
def main():
    a = Array.fill((5,), 1.0)
    total = 0.0
    for i in range(0, 6):
        total += a[i]
        print(total)
";
    let (code, stdout, report) = run("hoisting-past-end", past_end).unwrap();
    assert_eq!(code, Some(101));
    assert_eq!(stdout, "1.0\n2.0\n3.0\n4.0\n5.0\n");
    assert_eq!(
        report,
        "panic: index 5 is out of range for dimension 0 of length 5\n  --> main.byn:5:20\n"
    );

    let before_start = "\
def main():
    a = Array.fill((5,), 1.0)
    for i in range(1, 5):
        print(a[i - 2])
";
    let (code, stdout, report) = run("hoisting-before-start", before_start).unwrap();
    assert_eq!(code, Some(101));
    assert_eq!(stdout, "");
    assert_eq!(
        report,
        "panic: index -1 is out of range for dimension 0 of length 5\n  --> main.byn:4:17\n"
    );
}

/// A loop that runs no pass reads nothing, so an index out of range in it never panics, as it
/// never does without hoisting.
#[test]
fn a_loop_with_no_passes_never_panics() {
    let program = "\
def main():
    a = Array.fill((5,), 1.0)
    k = 10
    n = 0
    for i in range(n):
        print(a[k] + a[i])
    print(\"done\")
";
    let (code, stdout, report) = run("hoisting-no-passes", program).unwrap();
    assert_eq!((code, report.as_str()), (Some(0), ""));
    assert_eq!(stdout, "done\n");
}

/// Unit-stride loop versions (roadmap 3.3.1): one loop reads whole arrays, whose last stride
/// is 1, a view that skips elements, one that walks backwards and a column of a matrix, and
/// writes through a struct's field. The copy without the multiplications runs only for the
/// first; every call computes what it would without it.
#[test]
fn unit_stride_versions_compute_the_same_results() {
    let program = "\
class Pair(Struct):
    xs: Array[f64, 1]
    ys: Array[f64, 1]


def weighted(a: Array[f64, 1], w: Array[f64, 1]) -> f64:
    total = 0.0
    for i in range(len(a)):
        total += a[i] * w[i]
    return total


def shift(p: InOut[Pair]):
    for i in range(len(p.xs)):
        p.ys[i] = p.xs[i] + 1.0


def main():
    a = Array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0])
    w = Array([1.0, 10.0, 100.0, 1000.0, 10000.0, 100000.0])
    grid = Array.zeros((3, 2))
    for i in range(3):
        for j in range(2):
            grid[i, j] = float(2 * i + j + 1)
    print(weighted(a, w))
    print(weighted(a[::2], w[1::2]))
    print(weighted(a[::-1], w))
    print(weighted(grid[:, 1], w[:3]))
    p = Pair(xs=a[::2].copy(), ys=Array.zeros((3,)))
    shift(p)
    print(p.ys)
";
    let (code, stdout, report) = run("unit-strides", program).unwrap();
    assert_eq!((code, report.as_str()), (Some(0), ""));
    assert_eq!(stdout, "654321.0\n503010.0\n123456.0\n642.0\n[2. 4. 6.]\n");
}

/// Loop versions for pixels (roadmap 2.16): a color image as it is made, one with an opacity,
/// whose pixels lie 4 apart, one that skips pixels, a mirrored one, one with its channels reversed
/// and one without its first column. Each gives what a loop over single elements gives.
#[test]
fn pixel_versions_compute_the_same_results() {
    let program = "\
def halve(image: Array[f64, 3], out: InOut[Array[f64, 3]]):
    for y in range(image.shape[0]):
        for x in range(image.shape[1]):
            out[y, x, 0] = image[y, x, 0] * 0.5
            out[y, x, 1] = image[y, x, 1] * 0.5 + image[y, x, 0]
            out[y, x, 2] = image[y, x, 2] * 0.5 - image[y, x, 1]


def expected(image: Array[f64, 3]) -> f64:
    total = 0.0
    for y in range(image.shape[0]):
        for x in range(image.shape[1]):
            for c in range(3):
                value = image[y, x, c] * 0.5
                if c == 1:
                    value += image[y, x, 0]
                if c == 2:
                    value -= image[y, x, 1]
                total = total * 0.75 + value
    return total


def found(image: Array[f64, 3]) -> f64:
    out = Array.zeros((image.shape[0], image.shape[1], 3))
    halve(image, out)
    total = 0.0
    for y in range(out.shape[0]):
        for x in range(out.shape[1]):
            for c in range(3):
                total = total * 0.75 + out[y, x, c]
    return total


def show(image: Array[f64, 3]):
    print(found(image) == expected(image), found(image) != 0.0)


def main():
    image = Array.zeros((5, 23, 4))
    for y in range(5):
        for x in range(23):
            for c in range(4):
                image[y, x, c] = float((y * 31 + x * 7 + c * 3) % 17) + 0.25
    colors = image[:, :, :3].copy()
    show(colors)
    show(image)
    show(colors[:, ::2, :])
    show(colors[::-1, ::-1, :])
    show(colors[:, :, ::-1])
    show(colors[:, 1:, :])
";
    let (code, stdout, report) = run("pixel-versions", program).unwrap();
    assert_eq!((code, report.as_str()), (Some(0), ""));
    assert_eq!(stdout, "True True\n".repeat(6));
}

/// An empty array may have a dimension near `i64::MAX`, so the checks before the loop pass
/// for an index whose steps overflow; those steps keep their overflow checks unless the
/// dimension is far below the limit (roadmap 1.9.1132, Neon's issue #1550). Before, the debug
/// build dropped the panic of `i + 100` and printed wrapped numbers.
#[test]
fn a_huge_dimension_keeps_the_overflow_checks_of_index_steps() {
    let program = "\
def main():
    a = Array.zeros((0, 9223372036854775800))
    flag = False
    start = 9223372036854775750
    for i in range(start, start + 3):
        k = i + 100
        j = k - 100
        if flag:
            print(len(a[:, j]))
        print(k)
";
    let (code, stdout, report) = run("hoisting-huge-dimension", program).unwrap();
    assert_eq!((code, stdout.as_str()), (Some(101), ""));
    assert_eq!(
        report,
        "panic: integer overflow in `+`\n  --> main.byn:6:13\n"
    );
}

/// A `prange` inside a counted loop is in both copies of the loop that hoisting makes, and
/// each wrote the same chunk function, which clang refused (roadmap 1.9.1398, Neon's issue
/// #2041).
#[test]
fn a_parallel_loop_inside_a_copied_loop_builds() {
    let program = "\
def main():
    a = Array([1.0, 2.0, 3.0, 4.0])
    s: Array[f64, 1] = Array.zeros(4)
    for size in range(1, 5):
        r: Array[f64, 1] = Array.zeros(size)
        total = 0.0
        for i in prange(size):
            r[i] = 2.0 * a[i]
            total += a[i]
        s[size - 1] = r[size - 1] + total
    print(s)
";
    let (code, stdout, report) = run("hoisting-parallel-inside", program).unwrap();
    assert_eq!((code, report.as_str()), (Some(0), ""));
    assert_eq!(stdout, "[ 3.  7. 12. 18.]\n");
}

/// An index that adds or takes away values the loop does not change (roadmap 2.15) reads what it
/// reads with its checks, and one out of range panics at the same pass, after the same prints.
#[test]
fn a_shifted_index_computes_and_panics_as_written() {
    let program = "\
from sys import argv


def shifted(row: Array[f64, 1], count: int, u: int, v: int) -> f64:
    total = 0.0
    for c in range(count):
        total += row[c + u - v] * row[1 + (u + c)]
        if count > 4:
            print(total)
    return total


def main() -> Raises[None, ValueError]:
    row = Array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0])
    print(shifted(row, 3, 2, 1), shifted(row, 4, 1, 1), shifted(row, 0, 99, -99))
    print(shifted(row, 5, int(argv[1]), int(argv[2])))
";
    let directory = package("hoisting-shifted", &[("main.byn", program)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let before = "47.0 50.0 0.0\n";
    let cases = [
        (["0", "0"], "2.0\n8.0\n20.0\n40.0\n70.0\n70.0\n", ""),
        // Past the end on the fourth pass.
        (["2", "2"], "4.0\n14.0\n32.0\n", "index 6 is"),
        // Before the start on the first pass.
        (["0", "1"], "", "index -1 is"),
    ];
    for (arguments, printed, problem) in cases {
        let run = Command::new(&executable).args(arguments).output().unwrap();
        let stdout = String::from_utf8_lossy(&run.stdout).into_owned();
        assert_eq!(stdout, format!("{before}{printed}"), "{arguments:?}");
        let report = panic_report(&run);
        assert_eq!(report.is_empty(), problem.is_empty(), "{report}");
        assert!(report.contains(problem), "{report}");
    }
}

/// An index that moves by a fixed step (roadmap 2.17), up, down or by a row of a flat grid, reads
/// what it reads with its checks, and one out of range panics at the same pass.
#[test]
fn a_strided_index_computes_and_panics_as_written() {
    let program = "\
from sys import argv


def strided(row: Array[f64, 1], start: int, stop: int, step: int, first: int) -> f64:
    total = 0.0
    for c in range(start, stop):
        total += row[first + c * step]
        if first > 0:
            print(total)
    return total


def main() -> Raises[None, ValueError]:
    row = Array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0])
    print(strided(row, 0, 3, 2, 0), strided(row, 5, 5, 99, 0))
    total = 0.0
    n = len(row)
    for c in range(n):
        total += row[n - 1 - c] * float(c)
    for i in range(2):
        for j in range(3):
            total += 100.0 * row[i * 3 + j]
    print(total)
    print(strided(row, int(argv[1]), int(argv[2]), int(argv[3]), int(argv[4])))
";
    let directory = package("hoisting-strided", &[("main.byn", program)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let before = "9.0 0.0\n2135.0\n";
    let cases = [
        (["0", "3", "-2", "5"], "6.0\n10.0\n12.0\n12.0\n", ""),
        // Past the end on the third pass, and before the start on the second.
        (["0", "4", "2", "2"], "3.0\n8.0\n", "index 6 is"),
        (["0", "4", "-3", "2"], "3.0\n", "index -1 is"),
        // The product wraps round to 0 unless it is checked.
        (
            ["4294967296", "4294967297", "4294967296", "1"],
            "",
            "integer overflow in `*`",
        ),
    ];
    for (arguments, printed, problem) in cases {
        let run = Command::new(&executable).args(arguments).output().unwrap();
        let stdout = String::from_utf8_lossy(&run.stdout).into_owned();
        assert_eq!(stdout, format!("{before}{printed}"), "{arguments:?}");
        let report = panic_report(&run);
        assert_eq!(report.is_empty(), problem.is_empty(), "{report}");
        assert!(report.contains(problem), "{report}");
    }
}

/// A shift near the ends of `i64`: the sums made before the loop would wrap round and seem to
/// pass, so such a loop runs as written, and stops at the step that overflows.
#[test]
fn a_huge_shift_keeps_the_overflow_check_of_the_index() {
    let program = "\
from sys import argv


def first(row: Array[f64, 1], start: int, u: int, v: int) -> f64:
    total = 0.0
    for c in range(start, start + 2):
        half = c + u
        total += row[half + v]
    return total


def main() -> Raises[None, ValueError]:
    row = Array([1.0, 2.0, 3.0])
    print(first(row, 1, 4611686018427387904, -4611686018427387904))
    print(first(row, 1, int(argv[1]), int(argv[2])))
";
    let directory = package("hoisting-huge-shift", &[("main.byn", program)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let cases = [
        (
            ["9223372036854775807", "-9223372036854775807"],
            "panic: integer overflow in `+`\n  --> main.byn:7:16\n",
        ),
        (
            ["-9223372036854775808", "-9223372036854775808"],
            "panic: integer overflow in `+`\n  --> main.byn:8:22\n",
        ),
    ];
    for (arguments, expected) in cases {
        let run = Command::new(&executable).args(arguments).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&run.stdout), "5.0\n");
        assert_eq!(panic_report(&run), expected, "{arguments:?}");
    }
}

/// Indices made of the counters of two loops, with checks behind tests that go the same way on
/// every pass (roadmap 2.22): a loop over the pixels and colors of an image reads what it reads
/// with its checks, whether or not the image has a fourth channel, and an index out of range
/// panics at the same pass.
#[test]
fn nested_loops_compute_and_panic_as_written() {
    let program = "\
def flatten(image: Array[f64, 3], colors: int, first: int, out: InOut[Array[f64, 1]]):
    rows, columns, channels = image.shape
    width = columns * colors
    for row in range(rows):
        for column in range(columns):
            alpha = 1.0
            if colors < channels:
                alpha = image[row, column, colors]
            place = row * width + column * colors + first
            for color in range(colors):
                out[place + color] = image[row, column, color] * alpha
        print(row, out.sum())


def main():
    image = Array.zeros((3, 4, 4))
    for row in range(3):
        for column in range(4):
            for channel in range(4):
                image[row, column, channel] = f64(1 + (row + 2 * column + 3 * channel) % 5)
    out = Array.zeros((36,))
    flatten(image, 3, 0, out)
    print(out[30:36])
    flatten(image[:, :, 0:3], 3, 0, out)
    print(out[30:36])
    flatten(image, 3, -12, out)
";
    let (code, stdout, report) = run("hoisting-nested", program).unwrap();
    assert_eq!(code, Some(101));
    assert_eq!(
        stdout,
        "0 97.0\n\
         1 191.0\n\
         2 286.0\n\
         [ 2.  5.  3. 12.  6. 15.]\n\
         0 223.0\n\
         1 165.0\n\
         2 108.0\n\
         [2. 5. 3. 4. 2. 5.]\n"
    );
    assert_eq!(
        report,
        "panic: index -12 is out of range for dimension 0 of length 36\n  --> main.byn:11:21\n"
    );
}

/// How many branches the function `name` has in the LLVM IR `module`.
fn branches(module: &str, name: &str) -> usize {
    let start = format!("@{name}(");
    module
        .lines()
        .skip_while(|line| !(line.starts_with("define ") && line.contains(&start)))
        .take_while(|line| *line != "}")
        .filter(|line| line.starts_with("  br "))
        .count()
}

/// A debug build copies the loops of a program's own function for strides of 1, and not those of
/// the library's function for tables with the same body, so that it compiles faster. A release
/// build writes both alike.
#[test]
fn table_loops_have_no_stride_copies_in_a_debug_build() {
    let program = "\
def chosen(column: Array[f64, 1], mask: Array[bool, 1]) -> Array[f64, 1]:
    return column[mask]


def main():
    x = Array([1.0, 2.0, 3.0])
    frame = DataFrame({\"x\": x.copy()})
    print(chosen(x, x > 1.5))
    print(frame[frame[\"x\"] > 1.5])
";
    let mut session = Session::new();
    session.add_file("main.byn", program.to_owned()).unwrap();
    let count = |profile| {
        let module = session.compile(None, profile).unwrap();
        let library = branches(&module, "\"<std>.frames.masked[f64]\"");
        (branches(&module, "main.chosen"), library)
    };
    let (own, library) = count(Profile::Debug);
    assert!(library > 0 && own > library, "{own} {library}");
    let (own, library) = count(Profile::Release);
    assert!(library > 0 && own == library, "{own} {library}");
}
