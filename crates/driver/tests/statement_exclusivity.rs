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

/// A value an outer call moves, moved again by a call in a later argument (roadmap 1.9.121):
/// the nested call runs first and frees it, and the outer call frees it again. A plain call,
/// a method, struct constructors by position and by keyword, a struct with `__del__`, a
/// conditional argument, keyword and default arguments, and a dict key stored with a value that
/// moves it first: each one report. A call that only changes the value next to the move
/// stays legal.
#[test]
fn a_value_moved_twice_in_one_call_is_reported() {
    let program = r#"
def eats(s: Owned[str]) -> i64:
    return len(s)


def two(s: Owned[str], n: i64) -> i64:
    return len(s) + n


def main():
    s = "heap string long enough to be on the heap for sure yes"
    print(two(s, eats(s)))
"#;
    assert_eq!(
        check_one(program),
        "error: `s` is moved by a call in this statement and is also used in it
  --> main.byn:11:15
   |
11 |     print(two(s, eats(s)))
   |               ^ `s` is used here
  ::: main.byn:11:18
   |
11 |     print(two(s, eats(s)))
   |                  ------- this call moves `s`
   = note: the rest of the statement may see `s` before or after the call; compute one of them in a statement of its own: `value = eats(s)`"
    );
    let forms = r#"
class Res(Struct):
    tag: str
    n: i64


class Token(Struct):
    name: str

    def __del__(self: InOut[Self]):
        print("closed", self.name)


class Pair(Struct):
    k: Token
    n: i64


def eats(s: Owned[str]) -> i64:
    return len(s)


def eat_token(k: Owned[Token]) -> i64:
    return 1


def both(s: Owned[str], t: Owned[str]) -> i64:
    return 1


def mk(i: i64) -> str:
    return f"heap string number {i} long enough to be on the heap for sure yes"


def back(s: InOut[str]) -> i64:
    s = mk(9)
    return 1


def take_back(s: Owned[str], n: i64) -> i64:
    return n


class Runner(Struct):
    k: i64

    def take(self: InOut[Self], s: Owned[str], n: i64) -> i64:
        return n


def main(n: i64):
    s = mk(1)
    t = mk(2)
    x = Res(s if n == 0 else t, eats(s))
    u = mk(3)
    y = Res(tag=u, n=eats(u))
    v = mk(5)
    r = Runner(1)
    print(r.take(v, eats(v)))
    w = mk(6)
    print(take_back(w, back(w)))
    k = Token(mk(4))
    p = Pair(k, eat_token(k))
    print(x.n, y.n, p.n)
"#;
    let report = check_one(forms);
    for variable in ["s", "u", "v", "k"] {
        let header = format!(
            "error: `{variable}` is moved by a call in this statement and is also used in it"
        );
        assert_eq!(report.matches(&header).count(), 1, "{variable}: {report}");
    }
    assert_eq!(report.matches("error:").count(), 4, "{report}");
    let keywords_and_stores = r#"
def eats(s: Owned[str]) -> i64:
    return len(s)


def pick(s: Owned[str], flag: bool = False, n: i64 = 0) -> i64:
    return n


def mk(i: i64) -> str:
    return f"heap string number {i} long enough to be on the heap for sure yes"


def main():
    a = mk(1)
    print(pick(a, n=eats(a)))
    b = mk(2)
    print(pick(b, eats(b) > 0))
    c = mk(3)
    print(pick(c, False, pick(c)))
    s = mk(4)
    d: dict[str, i64] = {}
    d[s] = eats(s)
    print(d)
"#;
    let report = check_one(keywords_and_stores);
    for variable in ["a", "b", "c", "s"] {
        let header = format!(
            "error: `{variable}` is moved by a call in this statement and is also used in it"
        );
        assert_eq!(report.matches(&header).count(), 1, "{variable}: {report}");
    }
    assert_eq!(report.matches("error:").count(), 4, "{report}");
}

/// A call in an index under a field access, `hs[rename(cat)].count`, or under another index,
/// `grid[rename(cat)][0]`, runs in the statement like any other call, so a use of what it
/// changes beside it is reported (roadmap 1.9.404, issue #1157, re-scan S40). Before, only a
/// place that ended in an index had its indices walked: the first read printed the new name,
/// where Python prints the old one, and storing `cat` read freed memory.
#[test]
fn a_call_in_an_index_under_a_field_is_part_of_the_statement() {
    let program = |statement: &str| {
        format!(
            "\nclass Cat(Struct):\n    name: str\n\n\nclass Hut(Struct):\n    count: i64\n    \
             pet: Cat\n\n\ndef rename(c: InOut[Cat]) -> i64:\n    c.name = f\"New{{2}}\"\n    \
             return 0\n\n\ndef main() -> None:\n    cat = Cat(f\"Tom{{1}}\")\n    \
             hs = [Hut(5, Cat(f\"Rex{{1}}\"))]\n    grid = [[5]]\n    {statement}\n"
        )
    };
    for (statement, used) in [
        ("print(cat.name, hs[rename(cat)].count)", "cat.name"),
        ("print(cat.name, grid[rename(cat)][0])", "cat.name"),
        ("hs[rename(cat)].pet = cat", "cat"),
    ] {
        let report = check_one(&program(statement));
        assert_eq!(report.matches("error:").count(), 1, "{statement}: {report}");
        assert!(
            report.starts_with(
                "error: `cat` is changed by a call in this statement and is also used in it"
            ),
            "{statement}: {report}"
        );
        assert!(
            report.contains(&format!("`{used}` is used here")),
            "{statement}: {report}"
        );
    }
}
