//! Changing one item of a tuple is an error, as in Python (roadmap 1.7.121.10). Each error is
//! tested by its full text, which shows the form that builds.

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines. An empty
/// string means the program is clean. The program's first newline, which only lets a test start
/// it on its own line, is dropped.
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

/// `=`, `+=`, an unpacking and an `InOut` argument each report the item they would change.
#[test]
fn an_item_of_a_tuple_cannot_be_changed() {
    let program = r#"
def double(x: InOut[int]):
    x *= 2


def main():
    t = (1, 2)
    t[0] = 8
    t[-1] += 1
    t[0], n = 5, 6
    double(t[1])
    named = ("a", 1)
    named[0] = "b"
    rows = [(1, 2)]
    rows[0][1] = 3
    one = (1,)
    one[0] = 2
"#;
    let expected = r#"
error: an item of a tuple cannot be changed
 --> main.byn:7:5
  |
7 |     t[0] = 8
  |     ^^^^ a tuple never changes
  = note: write a new tuple: `t = (value, t[1])`; or use a `Struct`, whose fields can change

error: an item of a tuple cannot be changed
 --> main.byn:8:5
  |
8 |     t[-1] += 1
  |     ^^^^^ a tuple never changes
  = note: write a new tuple: `t = (t[0], value)`; or use a `Struct`, whose fields can change

error: an item of a tuple cannot be changed
 --> main.byn:9:5
  |
9 |     t[0], n = 5, 6
  |     ^^^^ a tuple never changes
  = note: write a new tuple: `t = (value, t[1])`; or use a `Struct`, whose fields can change

error: an item of a tuple cannot be changed
  --> main.byn:10:12
   |
10 |     double(t[1])
   |            ^^^^ a tuple never changes
   = note: write a new tuple: `t = (t[0], value)`; or use a `Struct`, whose fields can change

error: an item of a tuple cannot be changed
  --> main.byn:12:5
   |
12 |     named[0] = "b"
   |     ^^^^^^^^ a tuple never changes
   = note: write a new tuple: `first, second = pair`, then `pair = (value, second)`; or use a `Struct`, whose fields can change

error: an item of a tuple cannot be changed
  --> main.byn:14:5
   |
14 |     rows[0][1] = 3
   |     ^^^^^^^^^^ a tuple never changes
   = note: write a new tuple: `first, second = pair`, then `pair = (value, second)`; or use a `Struct`, whose fields can change

error: an item of a tuple cannot be changed
  --> main.byn:16:5
   |
16 |     one[0] = 2
   |     ^^^^^^ a tuple never changes
   = note: write a new tuple: `one = (value,)`; or use a `Struct`, whose fields can change"#;
    assert_eq!(check_one(program), expected.trim_start());
}

/// What an item holds may change, and so may a whole tuple.
#[test]
fn what_a_tuple_holds_can_change() {
    let program = r#"
class Star(Struct):
    mass: f64


def grow(xs: InOut[list[int]]):
    xs.append(4)


def main():
    t = ("a", [1, 2], Star(1.0))
    t[1].append(3)
    t[1][0] = 9
    t[2].mass = 2.0
    grow(t[1])
    print(t)
    pair = (1, 2)
    pair = (8, pair[1])
    name, count = ("a", 1)
    named = (name, count + 1)
    rows = [pair]
    rows[0] = (3, 4)
    print(pair, named, rows)
"#;
    assert_eq!(check_one(program), "");
}
