//! Built-in calls whose arguments move beside a narrowed optional's other fields
//! (roadmap 1.9.1191, Neon's issue #1643): `d.setdefault`, `os.getenv`, `os.environ.get` and
//! `df.assign` checked their arguments one by one, so a default that moved `n.name` out of a
//! narrowed `n`, freeing it, was built before the key `n.tag` was read. They are now one
//! call's arguments, as a function's are.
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

/// The program of [`a_built_in_default_that_frees_what_another_argument_reads_is_refused`].
const PROGRAM: &str = r#"import os


class Node(Struct):
    tag: str
    name: str
    x: f64
    next: Node | None


def flag() -> bool:
    return True


def fresh() -> Node | None:
    return Node("BARYON_UNSET_KEY", "v1", 3.0, None)


def set_default(d: InOut[dict[str, str]]):
    n = fresh()
    if n is not None:
        print(d.setdefault(n.tag, n.name if flag() else "x"))
    m = fresh()
    if m is not None:
        print(d.setdefault(m.tag, m.name))


def environment():
    n = fresh()
    if n is not None:
        print(os.getenv(n.tag, n.name if flag() else "x"))
    m = fresh()
    if m is not None:
        print(os.environ.get(m.tag, m.name if flag() else "x"))


def assigned():
    df = DataFrame({"a": Array([1.0, 2.0])})
    n = fresh()
    if n is not None:
        print(len(df.assign(b=n.x, c=n.name if flag() else "x")))


def still_built(d: InOut[dict[str, str]]):
    k = "k"
    print(d.setdefault(k, "v"), os.getenv(k, "x"))
    n = fresh()
    if n is not None:
        print(d.setdefault(n.tag.copy(), n.name))
"#;

/// What the check reports for [`PROGRAM`].
const EXPECTED: &str = r#"error: `n.name` is moved by this call and also passed to it
  --> main.byn:22:28
   |
22 |         print(d.setdefault(n.tag, n.name if flag() else "x"))
   |                            ^^^^^ `n.tag` is in `n`, which moving `n.name` takes whole
  ::: main.byn:22:35
   |
22 |         print(d.setdefault(n.tag, n.name if flag() else "x"))
   |                                   ------ `n.name` is passed as `Owned`
   = note: a value this call moves cannot also be read through another argument; pass a copy: `n.tag.copy()`

error: `m.name` is moved by this call and also passed to it
  --> main.byn:25:28
   |
25 |         print(d.setdefault(m.tag, m.name))
   |                            ^^^^^ `m.tag` is in `m`, which moving `m.name` takes whole
  ::: main.byn:25:35
   |
25 |         print(d.setdefault(m.tag, m.name))
   |                                   ------ `m.name` is passed as `Owned`
   = note: a value this call moves cannot also be read through another argument; pass a copy: `m.tag.copy()`

error: `n.name` is moved by this call and also passed to it
  --> main.byn:31:25
   |
31 |         print(os.getenv(n.tag, n.name if flag() else "x"))
   |                         ^^^^^ `n.tag` is in `n`, which moving `n.name` takes whole
  ::: main.byn:31:32
   |
31 |         print(os.getenv(n.tag, n.name if flag() else "x"))
   |                                ------ `n.name` is passed as `Owned`
   = note: a value this call moves cannot also be read through another argument; pass a copy: `n.tag.copy()`

error: `m.name` is moved by this call and also passed to it
  --> main.byn:34:30
   |
34 |         print(os.environ.get(m.tag, m.name if flag() else "x"))
   |                              ^^^^^ `m.tag` is in `m`, which moving `m.name` takes whole
  ::: main.byn:34:37
   |
34 |         print(os.environ.get(m.tag, m.name if flag() else "x"))
   |                                     ------ `m.name` is passed as `Owned`
   = note: a value this call moves cannot also be read through another argument; pass a copy: `m.tag.copy()`

error: `n.name` is moved by this call and also passed to it
  --> main.byn:41:31
   |
41 |         print(len(df.assign(b=n.x, c=n.name if flag() else "x")))
   |                               ^^^ `n.x` is in `n`, which moving `n.name` takes whole
  ::: main.byn:41:38
   |
41 |         print(len(df.assign(b=n.x, c=n.name if flag() else "x")))
   |                                      ------ `n.name` is passed as `Owned`
   = note: a value this call moves cannot also be read through another argument; read it into a variable first: `value = n.x`"#;

/// A default or a column value that moves a field of a narrowed optional cannot sit beside an
/// argument that reads another field of it. A copy of the key, and plain values, still build.
#[test]
fn a_built_in_default_that_frees_what_another_argument_reads_is_refused() {
    assert_eq!(check_one(PROGRAM), EXPECTED);
}
