//! Loops whose iterations touch no array element another one changes, which run several
//! iterations at once without a test when the program runs: which loops these are, that `clang`
//! acts on what the backend says of them, and that they compute the same (roadmap 2.21).

use super::{BARYON, build_runtime, package, stderr};
use std::io;
use std::process::Command;

/// The LLVM text of a release build of a program with a function `step`, whose loop over `j`
/// holds `body`.
///
/// It has `a` and `b`, two tables it may change, `c`, one it reads, and the numbers `i` and `k`.
fn compiled(body: &str) -> Option<String> {
    let program = format!(
        "def step(\n    a: InOut[Array[f64, 2]],\n    b: InOut[Array[f64, 2]],\n    \
         c: Array[f64, 2],\n    i: int,\n    k: int,\n) -> None:\n    \
         for j in range(a.shape[1]):\n        {body}\n\n\n\
         def main() -> None:\n    a = Array.zeros((3, 9), f64)\n    b = a.copy()\n    \
         c = a.copy()\n    step(a, b, c, 1, 1)\n    print(a[1, 1])\n"
    );
    compiled_program(&program)
}

/// The LLVM text of a release build of `program`.
fn compiled_program(program: &str) -> Option<String> {
    let mut session = driver::Session::new();
    session.add_file("main.byn", program).ok()?;
    session.compile(None, driver::Profile::Release).ok()
}

/// The text of the function `step` in `module`.
fn step(module: &str) -> &str {
    let after = module.split_once("@main.step(").map_or("", |(_, it)| it);
    after.split_once("\n}").map_or("", |(function, _)| function)
}

/// A loop is marked when each element it writes is one that no other iteration touches, as the
/// indices show, and that nothing later in its own iteration may touch.
#[test]
fn only_loops_with_provably_different_elements_are_marked() {
    let cases = [
        ("a[i, j] = 0.3 * a[i, j] + 0.7 * a[i - 1, j]", true),
        ("a[i, j] = 0.3 * a[i, j] + 0.7 * a[k, j]", true),
        ("a[i, j] = b[i, j - 1] + c[i, j - 1]", true),
        ("a[i + 1, j] = a[i, j - 1]", true),
        ("a[j, i] = a[j, i - 1] + a[j, i + 1]", true),
        ("a[i, 2 * j + 1] = 2.0 * a[i, 1 + j * 2]", true),
        ("a[i // 2, j] = a[i // 2 + 1, j - 1]", true),
        ("a[i, j] = a[i, j - 1]", false),
        ("a[i, j] = a[k, j - 1]", false),
        ("a[i, 2 * j] = a[i, 3 * j]", false),
        ("a[i, j // 2] = 1.0", false),
        ("a[i, k] += c[i, j]", false),
        // The element stored may be the one read next.
        ("a[i, j] = 1.0\n        b[i, j] = a[k, j]", false),
        ("a[i, j] = 1.0\n        b[i, j] = a[i + 1, j]", true),
    ];
    for (body, marked) in cases {
        let module = compiled(body).unwrap();
        assert!(!step(&module).is_empty(), "{module}");
        let text = step(&module);
        assert_eq!(text.contains("!llvm.access.group"), marked, "{body}");
        assert_eq!(text.contains("!llvm.loop"), marked, "{body}");
    }
}

/// An element read through a transpose is the array's own, by the order of its axes: of three
/// dimensions, `c.transpose(1, 2, 0)[3, 2, i]` is `c[i, 3, 2]` (roadmap 1.14.40). Read the other
/// way round, as `c[i, 2, 3]`, the loop would seem to touch different elements.
#[test]
fn a_transposed_element_is_found_by_its_order() {
    for (read, marked) in [("3, 2, i - 1", false), ("2, 2, i - 1", true)] {
        let program = format!(
            "def step(c: InOut[Array[f64, 3]], n: int) -> None:\n    for i in range(1, n):\n        \
             c[i, 3, 2] = c.transpose(1, 2, 0)[{read}]\n\n\n\
             def main() -> None:\n    c = Array.zeros((9, 5, 4), f64)\n    step(c, 9)\n    \
             print(c[1, 1, 1])\n"
        );
        let mut session = driver::Session::new();
        session.add_file("main.byn", &program).unwrap();
        let module = session.compile(None, driver::Profile::Release).unwrap();
        assert!(!step(&module).is_empty(), "{module}");
        assert_eq!(
            step(&module).contains("!llvm.access.group"),
            marked,
            "{read}"
        );
    }
}

/// `clang` computes two iterations at once of a loop that reads the row above the one it writes,
/// and compares no addresses first. The same loop without the marks makes the comparison.
#[test]
fn clang_trusts_the_marks() -> io::Result<()> {
    let module = compiled("a[i, j] = 0.3 * a[i, j] + 0.7 * a[i - 1, j]").unwrap();
    // `clang` would move a private `step` into `main`, where this test could not find it.
    let module = module.replace("define internal", "define");
    let code = optimized("independent-marked", &module)?;
    assert!(step(&code).contains("<2 x double>"), "{code}");
    assert!(!step(&code).contains("vector.memcheck"), "{code}");
    let unmarked = module.replace("llvm.loop.parallel_accesses", "other");
    let code = optimized("independent-unmarked", &unmarked)?;
    assert!(step(&code).contains("vector.memcheck"), "{code}");
    Ok(())
}

/// A solver that calls itself for each half of the rows and passes its arrays on.
const HALVES: &str = "\
def step(lower: Array[f64, 2], x: InOut[Array[f64, 2]], start: int, stop: int) -> None:
    if stop - start == 1:
        return
    half = (start + stop) // 2
    step(lower, x, start, half)
    for i in range(half, stop):
        for k in range(start, half):
            factor = lower[i, k]
            for j in range(x.shape[1]):
                x[i, j] -= factor * x[k, j]
    step(lower, x, half, stop)


def main() -> None:
    x = Array.fill((40, 9), 1.0)
    step(Array.fill((40, 40), 0.01), x, 0, 40)
    print(x[39, 8])
";

/// A loop in a function that calls itself computes several elements at once, as it does in any
/// other function, though `clang` cannot tell alone that such a function keeps no address of the
/// arrays it was lent (roadmap 2.34).
#[test]
fn a_function_that_calls_itself_computes_several_elements_at_once() -> io::Result<()> {
    let module = compiled_program(HALVES).unwrap();
    let code = optimized("independent-recursive", &module)?;
    assert!(step(&code).contains("fmul <2 x double>"), "{code}");
    let unmarked = module.replace(" nocapture", "");
    let code = optimized("independent-captured", &unmarked)?;
    assert!(!step(&code).contains("fmul <2 x double>"), "{code}");
    Ok(())
}

/// The LLVM text `clang` makes of `module` at the level of a release build, in the package `name`.
///
/// # Errors
///
/// When the module cannot be written or `clang` started.
fn optimized(name: &str, module: &str) -> io::Result<String> {
    let directory = package(name, &[("module.ll", module)])?;
    let output = Command::new("clang")
        .args(["-O2", "-Wno-override-module", "-S", "-emit-llvm", "-o", "-"])
        .arg(directory.join("package/module.ll"))
        .output()?;
    assert!(output.status.success(), "{}", stderr(&output));
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Loops over rows, columns and pairs of elements that depend on one another in each of the ways
/// the backend tells apart, with rows that are the same in some calls and not in others.
const DEPENDENT: &str = r#""""Loops whose iterations depend on each other, or do not."""


def smooth(a: InOut[Array[f64, 2]], row: int, other: int) -> None:
    """Mixes row `other` into `row`."""
    for j in range(a.shape[1]):
        a[row, j] = 0.5 * a[row, j] + 0.25 * a[other, j]


def shift(a: InOut[Array[f64, 2]], row: int, other: int) -> None:
    """Adds to each element of `row` the one before in `other`."""
    for j in range(1, a.shape[1]):
        a[row, j] = a[row, j] + 0.5 * a[other, j - 1]


def pairs(a: InOut[Array[f64, 2]], b: InOut[Array[f64, 2]], row: int, other: int) -> None:
    """Stores elements two apart, and reads what may be the same ones between the stores."""
    for j in range(a.shape[1] // 2):
        y = a[other, 2 * j + 1]
        a[row, 2 * j] = b[row, 2 * j] + 1.0
        a[row, 2 * j + 1] = y + 2.0
        x = a[other, 2 * j]
        b[row, 2 * j] = x * 0.5
        b[row, 2 * j + 1] = y * 0.25


def down(a: InOut[Array[f64, 2]], column: int) -> None:
    """Adds the column before to `column`, from the last row up."""
    for i in range(a.shape[0] - 1, -1, -1):
        a[i, column] = a[i, column] + 0.125 * a[i, column - 1]


def main() -> None:
    for columns in [1, 2, 3, 8, 17, 64]:
        a = Array.zeros((9, columns), f64)
        for i in range(9):
            for j in range(columns):
                a[i, j] = f64((7 * i + 3 * j) % 11)
        b = a.copy()
        for row in range(1, 9):
            smooth(a, row, row - 1)
            shift(a, row, row)
            shift(a, row, row - 1)
            pairs(a, b, row, row)
            pairs(a, b, row, row - 1)
        smooth(a[:, ::-1], 2, 2)
        for column in range(1, columns):
            down(a, column)
        print(columns, a.sum(), b.sum(), a[8, columns - 1], b[8, columns // 2])
"#;

/// Those loops print the same in a debug build, which runs one iteration after the other.
#[test]
fn dependent_loops_give_the_same_results_in_both_builds() -> io::Result<()> {
    build_runtime();
    let directory = package("independent-loops", &[("main.byn", DEPENDENT)])?;
    let mut printed = Vec::new();
    for (mode, name) in [(&[][..], "debug"), (&["--release"][..], "release")] {
        let executable = directory.join(name);
        let output = Command::new(BARYON)
            .arg("build")
            .args(mode)
            .arg(directory.join("package"))
            .arg(&executable)
            .output()?;
        assert!(output.status.success(), "{}", stderr(&output));
        let ran = Command::new(&executable).output()?;
        assert!(ran.status.success(), "{}", stderr(&ran));
        printed.push(String::from_utf8_lossy(&ran.stdout).into_owned());
    }
    assert_eq!(printed[0], printed[1]);
    assert_eq!(printed[0].lines().count(), 6, "{}", printed[0]);
    Ok(())
}
