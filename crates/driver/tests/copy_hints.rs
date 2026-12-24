//! The copy a move hint offers (roadmap 1.9.217): a hint that suggests moving a copy offers
//! only code that builds. A struct gets its `.copy()`, whether or not it defines one, and a
//! value that holds a file, which has no copy, gets a sentence saying so. A conditional copy of a `T | None` says to annotate
//! the target, which a conditional of `T` and `None` needs where it is assigned.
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

/// Five values, each moved into an `Owned` parameter and read after the move.
const PROGRAM: &str = r#"
class Link(Struct):
    name: str


class Pair(Struct):
    name: str

    def copy(self) -> Pair:
        return Pair(self.name.copy())


def keep(l: Owned[Link]) -> i64:
    return 1


def keep_some(l: Owned[Link | None]) -> i64:
    return 1


def keep_text(s: Owned[str | None]) -> i64:
    return 1


def keep_pair(p: Owned[Pair]) -> i64:
    return 1


def main():
    link = Link("a")
    print(keep(link))
    print(link.name)
    some: Link | None = Link("b")
    print(keep_some(some))
    print(some is None)
    s: str | None = "c"
    print(keep_text(s))
    print(s)
    p = Pair("d")
    print(keep_pair(p))
    print(p.name)


class Log(Struct):
    file: File


def keep_log(l: Owned[Log]) -> i64:
    return 1


def keep_twice(log: Owned[Log]):
    print(keep_log(log))
    print(keep_log(log))
"#;

/// Each move gets a note that offers only code that builds: no `.copy()` of a struct that
/// holds a file, and an annotation for the conditional copy of a `str | None`.
#[test]
fn a_move_hint_offers_only_a_copy_that_builds() {
    assert_eq!(
        check_one(PROGRAM),
        "\
error: `link` was moved
  --> main.byn:31:11
   |
31 |     print(link.name)
   |           ^^^^ read after the move
  ::: main.byn:30:16
   |
30 |     print(keep(link))
   |                ---- `link` moved here
   = note: a value has one owner, so once it is moved `link` no longer holds it; to keep both, move a copy: `print(keep(link.copy()))`

error: `some` was moved
  --> main.byn:34:11
   |
34 |     print(some is None)
   |           ^^^^ read after the move
  ::: main.byn:33:21
   |
33 |     print(keep_some(some))
   |                     ---- `some` moved here
   = note: a value has one owner, so once it is moved `some` no longer holds it; to keep both, move a copy: `some.copy() if some is not None else None`, and annotate the target as `Link | None` if you assign it

error: `s` was moved
  --> main.byn:37:11
   |
37 |     print(s)
   |           ^ read after the move
  ::: main.byn:36:21
   |
36 |     print(keep_text(s))
   |                     - `s` moved here
   = note: a value has one owner, so once it is moved `s` no longer holds it; to keep both, move a copy: `s.copy() if s is not None else None`, and annotate the target as `str | None` if you assign it

error: `p` was moved
  --> main.byn:40:11
   |
40 |     print(p.name)
   |           ^ read after the move
  ::: main.byn:39:21
   |
39 |     print(keep_pair(p))
   |                     - `p` moved here
   = note: a value has one owner, so once it is moved `p` no longer holds it; to keep both, move a copy: `print(keep_pair(p.copy()))`

error: `log` was moved
  --> main.byn:53:20
   |
53 |     print(keep_log(log))
   |                    ^^^ read after the move
  ::: main.byn:52:20
   |
52 |     print(keep_log(log))
   |                    --- `log` moved here
   = note: a value has one owner, so once it is moved `log` no longer holds it; a copy of `Log` cannot be made; restructure so the value has one owner"
    );
}
