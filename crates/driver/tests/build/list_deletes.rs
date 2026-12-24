//! `del xs[i]` and `del xs[i:j]`, built and run (roadmap 1.7.121.2). Each program prints what
//! `CPython` prints for the same program.

use super::examples::prints;
use super::{baryon_build, package, panic_report, stderr};
use std::process::Command;

/// One element, ranges, none and every one, of numbers, text and lists, in a variable, in a
/// loop that keeps some, and inside a dict and a parameter that may be changed.
#[test]
fn elements_leave_a_list() {
    let program = r#"
def halve(xs: InOut[list[str]]):
    del xs[len(xs) // 2:]


def main():
    a = [-1.0, 1.0, 66.25, 333.0, 333.0, 1234.5]
    del a[0]
    print(a)
    del a[2:4]
    print(a)
    del a[-1]
    del a[1:1]
    print(a)
    a += [1.0, 2.0, 3.0, 4.0]
    del a[:2]
    del a[-2:-1]
    print(a)
    del a[:]
    print(a, len(a))
    n = 3
    words = [str(i) * 30 for i in range(9)]
    del words[n]
    del words[n:n + 2]
    halve(words)
    print(words)
    grid = [[str(i), "x"] for i in range(5)]
    del grid[1:3]
    del grid[0][1]
    print(grid)
    lists = {"a": [1, 2, 3]}
    del lists["a"][1]
    print(lists)
    xs = [i for i in range(10)]
    i = 0
    while i < len(xs):
        if xs[i] % 3 == 0:
            del xs[i]
        else:
            i += 1
    print(xs)
"#;
    prints(
        "list-deletes",
        program,
        "[1.0, 66.25, 333.0, 333.0, 1234.5]\n\
         [1.0, 66.25, 1234.5]\n\
         [1.0, 66.25]\n\
         [1.0, 2.0, 4.0]\n\
         [] 0\n\
         ['000000000000000000000000000000', '111111111111111111111111111111', \
         '222222222222222222222222222222']\n\
         [['0'], ['3', 'x'], ['4', 'x']]\n\
         {'a': [1, 3]}\n\
         [1, 2, 4, 5, 7, 8]\n",
    )
    .unwrap();
}

/// A position or a range past the end panics, as reading it does.
#[test]
fn deletes_past_the_end_panic() {
    let cases = [
        (
            "del xs[n]",
            "panic: index 2 is out of range for dimension 0 of length 2",
        ),
        (
            "del xs[1:n + 1]",
            "panic: slice 1:3 is out of range for dimension 0 of length 2",
        ),
    ];
    for (number, (statement, report)) in cases.into_iter().enumerate() {
        let program =
            format!("def main():\n    xs = [\"a\", \"b\"]\n    n = len(xs)\n    {statement}\n");
        let name = format!("list-delete-range-{number}");
        let directory = package(&name, &[("main.byn", &program)]).unwrap();
        let (output, program) = baryon_build(&directory).unwrap();
        assert!(output.status.success(), "{}", stderr(&output));
        let ran = Command::new(&program).output().unwrap();
        assert_eq!(ran.status.code(), Some(101), "{ran:?}");
        assert!(panic_report(&ran).starts_with(report), "{ran:?}");
    }
}
