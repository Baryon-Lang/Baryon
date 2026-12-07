//! The statement-level exclusivity rule (decision 0075), end to end, through every stage up
//! to the type checker: a use of a variable next to a call in the same statement that changes
//! or moves it is a compile error; two calls that each change it are not.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines. An empty
/// string means the program is clean. The program's first newline is dropped.
fn check_one(text: &str) -> String {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", text.strip_prefix('\n').unwrap_or(text)) {
        return error.to_string();
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// The declarations the programs below share: functions that replace their argument with a
/// shorter or longer value, and a struct whose field one of them replaces.
const SHARED: &str = r#"
class Box(Struct):
    data: Array[f64, 1]


def grow(a: InOut[Array[f64, 1]]) -> f64:
    a = Array.zeros(100)
    return 1.0


def shrink(a: InOut[Array[f64, 1]]) -> i64:
    a = Array.zeros(1)
    return 3


def push(xs: InOut[list[i64]]) -> i64:
    xs.append(1)
    return 5


def cut(xs: InOut[list[i64]]) -> i64:
    xs = [1]
    return 2


def rebox(box: InOut[Box]) -> f64:
    box.data = Array.zeros(50)
    return 2.0


def wipe(d: InOut[dict[str, list[i64]]]) -> i64:
    d["a"] = [1]
    return 2


def addf(x: InOut[f64], y: f64) -> f64:
    return y


def shrink_grid(m: InOut[Array[f64, 2]]) -> i64:
    m = Array.zeros((1, 1))
    return 0


def eat_grid(m: Owned[Array[f64, 2]]) -> i64:
    return 0


def total(a: Array[f64, 1], b: f64) -> f64:
    return b


def main() -> None:
    a = Array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0])
    xs = [1, 2, 3]
    box = Box(Array([1.0, 2.0, 3.0, 4.0]))
    d = {"a": [1, 2, 3]}
    counts = {"a": 1}
    m = Array.ones((5, 5))
"#;

/// A read next to a call that replaces the array, a store into the list a call grows, and a
/// store into the list a method pops from: one report each, at the use, with the call and the
/// fix.
#[test]
fn a_use_next_to_a_changing_call_is_reported_in_full() {
    assert_eq!(
        check_one(&format!("{SHARED}    print(a[5] + f64(shrink(a)))\n")),
        "error: `a` is changed by a call in this statement and is also used in it
  --> main.byn:59:11
   |
59 |     print(a[5] + f64(shrink(a)))
   |           ^^^^ `a[5]` is used here
  ::: main.byn:59:22
   |
59 |     print(a[5] + f64(shrink(a)))
   |                      --------- this call changes `a`
   = note: the rest of the statement may see `a` before or after the call; compute one of them in a statement of its own: `value = shrink(a)`"
    );
    assert_eq!(
        check_one(&format!("{SHARED}    xs[0] = push(xs)\n")),
        "error: `xs` is changed by a call in this statement and is also used in it
  --> main.byn:59:5
   |
59 |     xs[0] = push(xs)
   |     ^^^^^ `xs[0]` is used here
  ::: main.byn:59:13
   |
59 |     xs[0] = push(xs)
   |             -------- this call changes `xs`
   = note: the rest of the statement may see `xs` before or after the call; compute one of them in a statement of its own: `value = push(xs)`"
    );
    assert_eq!(
        check_one(&format!("{SHARED}    xs[2] = xs.pop()\n")),
        "error: `xs` is changed by a call in this statement and is also used in it
  --> main.byn:59:5
   |
59 |     xs[2] = xs.pop()
   |     ^^^^^ `xs[2]` is used here
  ::: main.byn:59:13
   |
59 |     xs[2] = xs.pop()
   |             -------- this call changes `xs`
   = note: the rest of the statement may see `xs` before or after the call; compute one of them in a statement of its own: `value = xs.pop()`"
    );
}

/// Every form the bug scan before 0.4.0 found reading or writing past the end of a value a
/// call replaced, the idioms that pop next to a use, and the forms six earlier test programs
/// used before they were split (card 93), and a call in a subscript's own index that
/// replaces or moves the array (Neon's 1.9.973): one report each, naming the variable and the
/// use.
#[test]
fn every_scanned_form_is_one_report() {
    let cases = [
        ("print(a[-1] + f64(shrink(a)))", "a", "a[-1]"),
        ("print(xs[-1] + cut(xs))", "xs", "xs[-1]"),
        ("t = (xs[2], cut(xs))", "xs", "xs[2]"),
        ("ys = [xs[2], cut(xs)]", "xs", "xs[2]"),
        ("print(box.data[3] + rebox(box))", "box", "box.data[3]"),
        ("print(d[\"a\"][2] + wipe(d))", "d", "d[\"a\"][2]"),
        ("print(total(a[2:], f64(shrink(a))))", "a", "a[2:]"),
        ("print((a[2:] + f64(shrink(a))).sum())", "a", "a[2:]"),
        ("print(a[0:shrink(a)])", "a", "a[0:shrink(a)]"),
        ("print(a[shrink(a):])", "a", "a[shrink(a):]"),
        ("a[shrink(a):] = 9.0", "a", "a[shrink(a):]"),
        (
            "print(a.reshape(2, 3)[1, shrink(a) - 1])",
            "a",
            "a.reshape(2, 3)[1, shrink(a) - 1]",
        ),
        ("print(f\"{a[shrink(a)]}\")", "a", "a[shrink(a)]"),
        ("assert a[shrink(a)] > 0.0", "a", "a[shrink(a)]"),
        ("a[shrink(a)] += 4.0", "a", "a[shrink(a)]"),
        ("xs[cut(xs)] += 4", "xs", "xs[cut(xs)]"),
        ("xs[cut(xs)] = 4", "xs", "xs[cut(xs)]"),
        ("addf(a[5], f64(shrink(a)))", "a", "a[5]"),
        ("d[\"a\"][2] = wipe(d)", "d", "d[\"a\"][2]"),
        ("box.data[3] = rebox(box)", "box", "box.data[3]"),
        ("a[0] = grow(a)", "a", "a[0]"),
        ("print(a[shrink(a)])", "a", "a[shrink(a)]"),
        ("d[\"a\"] += d.pop(\"a\")", "d", "d[\"a\"]"),
        ("print(len(xs), xs.pop())", "xs", "xs"),
        ("box.data = Array.zeros(3) + rebox(box)", "box", "box.data"),
        (
            "counts[\"a\"] = counts.setdefault(\"a\", 0) + 1",
            "counts",
            "counts[\"a\"]",
        ),
        (
            "print(counts.setdefault(\"b\", 2), len(counts))",
            "counts",
            "counts",
        ),
        ("print(push(xs), xs[0], xs[1])", "xs", "xs[0]"),
        ("print(rebox(box), box.data)", "box", "box.data"),
        ("m[4, shrink_grid(m)] = 99.0", "m", "m[4, shrink_grid(m)]"),
        ("print(m[4, shrink_grid(m)])", "m", "m[4, shrink_grid(m)]"),
        (
            "print(m[2:5, shrink_grid(m)].sum())",
            "m",
            "m[2:5, shrink_grid(m)]",
        ),
        ("print(m[4, eat_grid(m)])", "m", "m[4, eat_grid(m)]"),
    ];
    for (statement, variable, used) in cases {
        let report = check_one(&format!("{SHARED}    {statement}\n"));
        let verb = if statement.contains("eat_grid") {
            "moved"
        } else {
            "changed"
        };
        let header = format!(
            "error: `{variable}` is {verb} by a call in this statement and is also used in it"
        );
        assert_eq!(report.matches("error:").count(), 1, "{statement}: {report}");
        assert!(report.starts_with(&header), "{statement}: {report}");
        assert!(
            report.contains(&format!("`{used}` is used here")),
            "{statement}: {report}"
        );
    }
}

/// Reads inside the changing call's own arguments, a plain variable assigned the result,
/// another call that changes the same variable or field, a moved argument next to a call that
/// changes it, short-circuit conditions and `get`, which changes nothing: all clean.
#[test]
fn calls_side_by_side_and_rebinding_check_clean() {
    let program = r#"
from random import Philox


class Box(Struct):
    data: Array[f64, 1]
    items: list[i64]


def step(x: InOut[list[i64]]) -> i64:
    x.append(1)
    return 1


def keep(xs: Owned[list[i64]], n: i64) -> list[i64]:
    return xs


def rebox(box: InOut[Box]) -> i64:
    box.items = [9]
    return 2


def main() -> None:
    xs = [1, 2, 3]
    xs.append(xs[0])
    xs.append(len(xs))
    n = step(xs)
    n = n + step(xs)
    xs = keep(xs, step(xs))
    a, b = step(xs), 2
    ys = xs.copy()
    ys[0] = step(xs)
    xs.append(step(xs))
    box = Box(Array([1.0]), [1, 2])
    print(box.items.pop() + rebox(box))
    g = Philox(1)
    print(g.uniform() + g.uniform())
    if step(xs) > 0 and step(xs) > 0:
        xs.append(3)
    d = {"a": 1}
    d["b"] = d.get("a", 0) + 1
    print(xs, ys, n, a, b, d)
"#;
    assert_eq!(check_one(program), "");
}
