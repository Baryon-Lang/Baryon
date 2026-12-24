//! Subscripts with fewer indices than the array has dimensions, `m[0]` and `c[0]` (decision 0074,
//! roadmap 1.14.39), built and run: they read and write what `NumPy`'s do, and `m[i][j]` compiles
//! to the code of `m[i, j]`.

use super::{baryon_build, package, panic_report, stderr};
use driver::{Profile, Session};
use std::io;
use std::process::Command;

/// Builds `program` as the package `name`, runs it, under Valgrind where there is one, and
/// returns its exit code, standard output and standard error.
///
/// # Errors
///
/// When the package cannot be written or a program cannot be started.
fn run(name: &str, program: &str) -> io::Result<(Option<i32>, String, String)> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let there = Command::new("valgrind")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success());
    let ran = if there {
        Command::new("valgrind")
            .args(["--quiet", "--error-exitcode=99"])
            .arg(&executable)
            .output()?
    } else {
        Command::new(&executable).output()?
    };
    let out = String::from_utf8_lossy(&ran.stdout).into_owned();
    Ok((ran.status.code(), out, panic_report(&ran)))
}

/// Rows and layers read, passed, changed by a call, assigned, added to and taken of other views,
/// of an `Array`, a `Fixed` array, one with a unit, a struct's field and in a parallel loop; every
/// line is what `NumPy` 2.5.5 prints for the same program.
#[test]
fn rows_and_layers_are_what_numpy_gives() {
    let program = include_str!("../fixtures/partial_index/numpy.byn");
    let (code, stdout, report) = run("partial-index", program).unwrap();
    assert_eq!((code, report.as_str()), (Some(0), ""));
    assert_eq!(stdout, include_str!("../fixtures/partial_index/numpy.txt"));
}

/// Rows of arrays that a call has just made or that a list, a tuple or a dict holds, rows a
/// `prange` loop adds to, and a row past the end, which panics as `m[3, :]` does.
#[test]
fn rows_of_held_arrays_and_past_the_end() {
    let program = include_str!("../fixtures/partial_index/holders.byn");
    let (code, stdout, report) = run("partial-index-holders", program).unwrap();
    assert_eq!(code, Some(101), "{report}");
    assert!(
        report.starts_with("panic: index 3 is out of range for dimension 0 of length 3"),
        "{report}"
    );
    assert_eq!(
        stdout,
        "\
[0. 1. 2. 3.] 12.0 [ 9. 10. 11. 12.] 4
[12. 15. 18. 21.] [[ 5.  5.  5.  5.]
 [16. 20. 24. 28.]
 [16. 18. 20. 22.]] [ 8. -3. 10. 11.]
[4. 5. 6. 7.]
[4. 5. 6. 7.] 5.0
[[ 0.  1.  2.  3.]
 [ 3.  3.  3.  3.]
 [ 8.  9. 10. 11.]]
[[50. 50. 50.]
 [50. 50. 50.]]
[[243. 281. 319. 357.]
 [243. 283. 323. 363.]]
20.0 20.0
[16. 20. 24. 28.] 24.0 24.0
5.0
"
    );
}

/// The LLVM text of a release build of a program whose loops read and write the elements of a
/// matrix and of a stack of images, each written `matrix` and `stack`.
fn compiled(matrix: &str, stack: &str) -> Option<String> {
    let program = format!(
        "def step(m: InOut[Array[f64, 2]], c: Array[f64, 3]) -> None:\n    \
         for i in range(1, m.shape[0]):\n        for j in range(m.shape[1]):\n            \
         m{matrix} = 0.5 * m{matrix} + c{stack}\n\n\n\
         def main() -> None:\n    m = Array.zeros((3, 9), f64)\n    \
         step(m, Array.ones((2, 3, 9), f64))\n    print(m.sum())\n"
    );
    let mut session = Session::new();
    session.add_file("main.byn", &program).ok()?;
    session.compile(None, Profile::Release).ok()
}

/// `m[i][j]` is as fast as `m[i, j]`, and `c[1][i][j]` as `c[1, i, j]`, because the compiler
/// writes the same code for both, the marks that let a loop run several iterations at once
/// included.
#[test]
fn one_index_at_a_time_costs_nothing() {
    let together = compiled("[i, j]", "[1, i, j]").unwrap();
    assert!(together.contains("!llvm.access.group"), "{together}");
    let code = |text: &str| -> Vec<String> {
        let step = text.split_once("@main.step(").map_or("", |(_, it)| it);
        let step = step.split_once("\n}").map_or("", |(function, _)| function);
        step.lines().map(str::to_owned).collect()
    };
    assert!(code(&together).len() > 20, "{together}");
    for (matrix, stack) in [("[i][j]", "[1][i][j]"), ("[i][j]", "[1, i][j]")] {
        assert_eq!(
            code(&compiled(matrix, stack).unwrap()),
            code(&together),
            "{stack}"
        );
    }
}
