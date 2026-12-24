//! Changing calls on temporaries, built and run (roadmap 1.9.24): `numbers(3).pop()` changes
//! the new list and discards it, as Python does. A field read straight off a call,
//! `fitted().slope` (roadmap 1.7.43), reads the call's temporary.

use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// Builds the program `text` as the `main.byn` of the package `name`, runs it, and returns what
/// it printed, after checking that the build succeeded and the program exited cleanly with
/// nothing on standard error.
///
/// # Errors
///
/// When writing the package or starting `baryon` or the program fails.
fn output(name: &str, text: &str) -> io::Result<String> {
    let directory = package(name, &[("main.byn", text)])?;
    let (built, program) = baryon_build(&directory)?;
    assert!(built.status.success(), "{}", stderr(&built));
    let ran = Command::new(&program).output()?;
    assert_eq!(stderr(&ran), "");
    assert!(ran.status.success(), "{:?}", ran.status);
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// A call that changes its receiver or an `InOut` argument works on a temporary: `pop` of a
/// list or a dict a function returned, an `InOut[Self]` method of a struct just built, a user
/// function's `InOut` parameter given a call's result, `append` and `d[k] = v` on a temporary,
/// and `append` on a list slice, which is a new list in Python too, so `xs` keeps its values.
/// Before, lowering skipped each call without an error: `numbers(3).pop()` printed whatever
/// its destination held, such as `1180512`, in place of `20`.
#[test]
fn changing_calls_work_on_temporaries() {
    let program = "\
class Counter(Struct):
    counts: list[int]

    def bump(self: InOut[Self]) -> int:
        self.counts.append(1)
        return len(self.counts)


def numbers(n: int) -> list[int]:
    result: list[int] = []
    for i in range(n):
        result.append(i * 10)
    return result


def table(n: int) -> dict[int, str]:
    d: dict[int, str] = {}
    for i in range(n):
        d[i] = f\"v{i}\"
    return d


def grow(xs: InOut[list[int]]) -> int:
    xs.append(7)
    return len(xs)


def main():
    print(numbers(3).pop())
    print(table(3).pop(1))
    print(Counter([5]).bump())
    print(grow(numbers(3)))
    numbers(2).append(4)
    table(2)[5] = \"x\"
    a = Array.zeros(3)
    print(a[0:2].sum())
    xs = [1, 2, 3]
    xs[0:2].append(9)
    print(xs)
";
    assert_eq!(
        output("changing-temporaries", program).unwrap(),
        "20\nv1\n2\n4\n0.0\n[1, 2, 3]\n"
    );
}

/// A field read straight off a call's result is what it is after the result has a name: lent to
/// a call, moved into a variable, a field of a field, an element, a loop's list, a method's
/// receiver, a field of a conditional expression, and one in a condition that runs again on each
/// pass. A store into one changes a value nothing keeps, the value computed before the target,
/// as in Python; an error out of the call leaves nothing behind. Python prints the same lines.
#[test]
fn a_field_reads_straight_off_a_call() {
    let program = "\
class Line(Struct):
    slope: f64
    names: list[str]


class Fit(Struct):
    line: Line
    steps: int


def fitted(k: int) -> Fit:
    print(\"fit\", k)
    return Fit(Line(f64(k) / 2.0, [f\"a{k}\", f\"b{k}\"]), k)


def checked(k: int) -> Raises[Fit, ValueError]:
    if k > 1:
        raise ValueError(\"too many\")
    return fitted(k)


def main():
    print(fitted(1).steps, fitted(2).line.slope)
    names = fitted(3).line.names
    names.append(\"kept\")
    print(names)
    print(fitted(4).line.names[1].upper())
    for name in fitted(5).line.names:
        print(name)
    print((fitted(6) if len(names) > 2 else fitted(7)).steps)
    count = 0
    while fitted(count).steps < 2:
        count += 1
    fitted(8).steps = fitted(9).steps
    fitted(10).line.names.append(\"lost\")
    for k in range(1, 3):
        try:
            print(checked(k).line.names)
        except ValueError as error:
            print(error.message)
";
    let printed = "\
fit 1
fit 2
1 1.0
fit 3
['a3', 'b3', 'kept']
fit 4
B4
fit 5
a5
b5
fit 6
6
fit 0
fit 1
fit 2
fit 9
fit 8
fit 10
fit 1
['a1', 'b1']
too many
";
    assert_eq!(output("call-fields", program).unwrap(), printed);
}

/// Changing a conditional expression would change the variable its branch names, which
/// lowering does not build yet. It reports so, for a list and for an `int`, rather than change
/// a temporary: before, `bump(a if a > 0 else b)` left `a` at 1 without a word.
#[test]
fn changing_a_conditional_is_reported() {
    let program = "\
def bump(x: InOut[int]) -> None:
    x += 1


def main():
    a = [1, 2]
    b = [3]
    print((a if len(a) > 5 else b).pop())
    c = 1
    d = 2
    bump(c if c > 0 else d)
    print(c, d)
";
    let directory = package("changing-conditional", &[("main.byn", program)]).unwrap();
    let (built, _) = baryon_build(&directory).unwrap();
    assert!(!built.status.success());
    assert_eq!(
        stderr(&built),
        "error: the compiler cannot handle changing the value of a conditional expression yet\n --> main.byn:8:12\n  |\n8 |     print((a if len(a) > 5 else b).pop())\n  |            ^^^^^^^^^^^^^^^^^^^^^^ not built yet\n  = note: this is a gap in the compiler, not a mistake in the program: write this part another way for now\n\nerror: the compiler cannot handle changing the value of a conditional expression yet\n  --> main.byn:11:10\n   |\n11 |     bump(c if c > 0 else d)\n   |          ^^^^^^^^^^^^^^^^^ not built yet\n   = note: this is a gap in the compiler, not a mistake in the program: write this part another way for now\n\n"
    );
}
