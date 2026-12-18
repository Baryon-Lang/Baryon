//! A place moved in a statement while a display made from it is held (roadmap 1.9.1195,
//! Neon's issue #1652). A display passed to a call that only reads it, `look([xs])`, holds
//! `xs` to the end of the statement. Moving `xs` to an `Owned` parameter of the same call,
//! `eat(xs, look([xs]))`, gave the value two owners, which freed it twice: a double free, a
//! dict read after it was freed, or a `__del__` run twice. The rule that refuses a change
//! beside a held display (roadmap 1.9.417) now refuses a move there too.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines.
fn check_one(text: &str) -> String {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", text) {
        return error.to_string();
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// The functions and classes every case calls.
const PRELUDE: &str = r#"class Res(Struct):
    xs: list[i64]

    def __del__(self: InOut[Self]):
        print("del", len(self.xs))

    def eat(self: Owned[Self], n: i64) -> i64:
        return n


class Holder(Struct):
    xs: list[i64]
    n: i64


def eat(xs: Owned[list[i64]], n: i64) -> i64:
    return len(xs) + n


def eat_ret(xs: Owned[list[i64]], n: i64) -> list[i64]:
    return [len(xs) + n]


def eat_s(s: Owned[str], n: i64) -> i64:
    return n


def eat_d(d: Owned[dict[str, i64]], n: i64) -> i64:
    return n


def eat_r(r: Owned[Res], n: i64) -> i64:
    return n


def look(xss: list[list[i64]]) -> i64:
    return len(xss)


def look_d(ds: list[dict[str, i64]]) -> i64:
    return len(ds)


def look_r(rs: list[Res]) -> i64:
    return len(rs)


def look_h(hs: list[Holder]) -> i64:
    return len(hs)


def eat_h(h: Owned[Holder], n: i64) -> i64:
    return n


def look_t(t: tuple[str, i64]) -> i64:
    return t[1]


def id_i64(n: i64) -> i64:
    return n


def make_col(xs: list[Array[f64, 1]]) -> Array[f64, 1]:
    return Array([float(len(xs))])


def longest(xss: list[list[i64]]) -> list[i64]:
    return xss[0].copy()


"#;

/// Neon's forms, each a body for `main` and the place it moves beside the held display.
const REFUSED: [(&str, &str); 15] = [
    ("xs = [1]\n    print(eat(xs, look([xs])))", "xs"),
    ("xs = [1]\n    print(eat(xs, len([xs])))", "xs"),
    ("d = {\"a\": 1}\n    print(eat_d(d, look_d([d])))", "d"),
    ("r = Res([1])\n    print(eat_r(r, look_r([r])))", "r"),
    ("xs = [1]\n    xs = eat_ret(xs, look([xs]))", "xs"),
    (
        "df = DataFrame({\"x\": Array([1.0])})\n    a = Array([1.0])\n    \
      df2 = df.assign(a=a, b=make_col([a]))",
        "a",
    ),
    ("s = f\"a{1}\"\n    print(eat_s(s, len({s: 1})))", "s"),
    ("s = f\"a{1}\"\n    print(eat_s(s, look_t((s, 1))))", "s"),
    (
        "xs = [1]\n    ys = [2]\n    print(eat(xs, look([xs] if len(ys) > 0 else [ys])))",
        "xs",
    ),
    ("xs = [1]\n    print(eat(xs, id_i64([xs][0][0])))", "xs"),
    ("r = Res([1])\n    print(r.eat(look_r([r])))", "r"),
    ("xs = [1]\n    h = Holder(xs, look([xs]))", "xs"),
    ("xs = [1]\n    print(eat(xs=xs, n=look([xs])))", "xs"),
    ("h = Holder([1], 2)\n    print(eat_h(h, look([h.xs])))", "h"),
    (
        "h = Holder([1], 2)\n    print(eat(h.xs, look_h([h])))",
        "h.xs",
    ),
];

/// Every form Neon found is refused, the whole and a field of it either way round.
#[test]
fn a_place_moved_beside_a_held_display_is_refused() {
    for (body, moved) in REFUSED {
        let report = check_one(&format!("{PRELUDE}def main():\n    {body}\n"));
        let first = report.lines().next().unwrap_or_default();
        assert_eq!(
            first,
            format!(
                "error: `{moved}` is moved in this statement while a value made from it is held"
            ),
            "{body}\n{report}"
        );
    }
}

/// The report for the plainest form, in full.
#[test]
fn the_report_offers_a_copy() {
    let report = check_one(&format!(
        "{PRELUDE}def main():\n    xs = [1]\n    print(eat(xs, look([xs])))\n"
    ));
    assert_eq!(
        report,
        "error: `xs` is moved in this statement while a value made from it is held
  --> main.byn:74:15
   |
74 |     print(eat(xs, look([xs])))
   |               ^^ `xs` is moved here
  ::: main.byn:74:25
   |
74 |     print(eat(xs, look([xs])))
   |                         -- `xs` is moved into a value held to the end of the statement
   = note: both would own the same value and free it twice; move a copy into one of them: `xs.copy()`"
    );
}

/// Copies, reads, a display alone, an element store and a binding of a value made from a
/// display still check clean.
#[test]
fn copies_and_reads_beside_a_held_display_still_check() {
    let body = r#"a = [1, 2]
    print(eat(a.copy(), look([a.copy()])))
    b = [3]
    print(eat(b.copy(), look([b])))
    s = f"s{1}"
    print(eat_s(s, len(f"{s}")))
    c = [4]
    print(len(c), look([c]))
    d = [5]
    print(eat(d, len(d)))
    e = [6]
    e[0] = len([e])
    f = [7]
    g = [8]
    f = longest([f, g])
    print(f)
"#;
    assert_eq!(check_one(&format!("{PRELUDE}def main():\n    {body}")), "");
}
