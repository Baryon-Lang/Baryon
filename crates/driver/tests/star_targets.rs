//! What star targets, `first, *rest = items`, refuse (roadmap 1.9.2251), each with its full
//! message. `tests/build/star_targets.rs` runs what they do.

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines.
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

/// Text moves out of the value, so a borrowed list needs a copy and a list is gone afterwards; one
/// star stands in the outer names of an assignment, beside others; and the value is a list, an
/// array of rank 1 or a tuple with items of one type for the star.
#[test]
fn what_a_star_target_refuses_says_what_to_write() {
    let program = r#"
def keeps(names: list[str]):
    first, *rest = names
    print(first, rest)


def main():
    xs = [1, 2, 3]
    *a, *b = xs
    *c = [1]
    for d, *e in [[1, 2]]:
        print(d)
    f, (g, *h) = 1, [1, 2]
    i, *j = 5
    k, *l = (1, 2, "a")
    m, *n = (1,)
    o, *p = Array([[1.0]])
    names = ["a", "b"]
    q, *r = names
    print(names)
    s: list[f64] = [0.0]
    t, *s = xs
    for u in prange(4):
        v, *xs = [u, u]
"#;
    assert_eq!(check_one(program), REFUSED);
}

/// What the check says of the program of [`what_a_star_target_refuses_says_what_to_write`].
const REFUSED: &str = r#"error: `names` is borrowed from the caller, so it cannot be moved
 --> main.byn:2:20
  |
2 |     first, *rest = names
  |                    ^^^^^ moved here
  = note: a call only lends its values, so the function cannot store or return one; move a copy instead: `first, *rest = names.copy()`, or take it over with `names: Owned[list[str]]`

error: only one name of an assignment may have a star
 --> main.byn:8:9
  |
8 |     *a, *b = xs
  |         ^^ a second star

error: a star target stands beside other names
 --> main.byn:9:5
  |
9 |     *c = [1]
  |     ^^ nothing to divide the value with
  = note: `first, *rest = items` takes the first item apart; `rest = items` takes all

error: a star target works only in the outer names of an assignment
  --> main.byn:10:12
   |
10 |     for d, *e in [[1, 2]]:
   |            ^^ not built yet
   = note: name the whole item, and unpack it on a line of its own: `first, *rest = item`

error: a star target works only in the outer names of an assignment
  --> main.byn:12:12
   |
12 |     f, (g, *h) = 1, [1, 2]
   |            ^^ not built yet
   = note: name the whole item, and unpack it on a line of its own: `first, *rest = item`

error: a value of type `i64` cannot be unpacked into names with a star
  --> main.byn:13:5
   |
13 |     i, *j = 5
   |     ^^^^^ does not match the value
   = note: a star takes the items of a list or of an `Array` of rank 1, or at least one item of a tuple, all of one type

error: a value of type `tuple[i64, i64, str]` cannot be unpacked into names with a star
  --> main.byn:14:5
   |
14 |     k, *l = (1, 2, "a")
   |     ^^^^^ does not match the value
   = note: a star takes the items of a list or of an `Array` of rank 1, or at least one item of a tuple, all of one type

error: a value of type `tuple[i64]` cannot be unpacked into names with a star
  --> main.byn:15:5
   |
15 |     m, *n = (1,)
   |     ^^^^^ does not match the value
   = note: a star takes the items of a list or of an `Array` of rank 1, or at least one item of a tuple, all of one type

error: a value of type `Array[f64, 2]` cannot be unpacked into names with a star
  --> main.byn:16:5
   |
16 |     o, *p = Array([[1.0]])
   |     ^^^^^ does not match the value
   = note: a star takes the items of a list or of an `Array` of rank 1, or at least one item of a tuple, all of one type

error: `names` was moved
  --> main.byn:19:11
   |
19 |     print(names)
   |           ^^^^^ read after the move
  ::: main.byn:18:13
   |
18 |     q, *r = names
   |             ----- `names` moved here
   = note: a value has one owner, so once it is moved `names` no longer holds it; to keep both, move a copy: `q, *r = names.copy()`

error: `s` has type `list[f64]`, so it cannot hold `list[i64]`
  --> main.byn:21:9
   |
21 |     t, *s = xs
   |         ^ type `list[i64]`
   = note: a variable keeps one type for its whole scope; give this value a new name

error: iterations of this parallel loop all write `xs`
  --> main.byn:23:13
   |
23 |         v, *xs = [u, u]
   |             ^^ not a reduction
  ::: main.byn:22:14
   |
22 |     for u in prange(4):
   |              --------- iterations run in parallel
   = note: a shared variable is written in a parallel loop only as a reduction: `x += e`, `x -= e`, `x *= e`, `x = min(x, e)` or `x = max(x, e)`
   = note: to keep a value for one iteration, assign a new variable inside the loop"#;

/// Names in brackets, `[name, count]`, borrow and move as names without them do (issue #3279): what
/// a loop lends cannot be moved or changed, and a parallel loop cannot write what it shares.
#[test]
fn names_in_brackets_keep_the_ownership_rules() {
    let program = r#"
def eat(text: Owned[str]):
    print(text)


def change(text: InOut[str]):
    text += "a"


def main():
    pairs = [("a", 1), ("b", 2)]
    kept: list[str] = []
    for OPENname, countCLOSE in pairs:
        eat(name)
        change(name)
    for OPENindex, OPENkey, sizeCLOSECLOSE in enumerate(pairs):
        kept.append(key)
    print([text for OPENtext, numberCLOSE in pairs])
    total = 0
    for i in prange(3):
        OPENtotal, lastCLOSE = i, 2
    rows = [["a"], ["b"]]
    OPENrows[0], otherCLOSE = rows[1], 2
    OPENfirst, secondCLOSE = rows
    print(rows)
"#;
    let messages = |open: &str, close: &str| -> Vec<String> {
        check_one(&program.replace("OPEN", open).replace("CLOSE", close))
            .lines()
            .filter(|line| line.starts_with("error"))
            .map(str::to_owned)
            .collect()
    };
    let brackets = messages("[", "]");
    assert_eq!(brackets, messages("(", ")"));
    assert_eq!(brackets.len(), 8, "{brackets:#?}");
}
