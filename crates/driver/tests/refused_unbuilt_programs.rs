//! Programs Neon found that crashed clang, lost a write, leaked or hung the compiler, now
//! refused by the checker with the full rendered error. Each test is the issue's own reproducer,
//! cut down, and fails without its fix.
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

/// A target of unpacking gets the checks an assignment's target gets (roadmap 1.9.882, Neon's
/// issue #1339). An element of a text array, a property and a frame's shape are refused as an
/// assignment refuses them: unpacking lost the write, and leaked the text. The elements an
/// array chooses and an element of an array with missing values are not targets of unpacking
/// yet: clang refused the first, and the second lost the write.
#[test]
fn unpacking_checks_its_targets_as_an_assignment_does() {
    let program = r#"class Row(Struct):
    a: i64

class P(Struct):
    x: i64

    @property
    def y(self) -> i64:
        return self.x

def main():
    b = 0
    texts = Array(["hello", "world"])
    texts[0], b = ("abc" + "def", 1)
    xs = Array([1.0, -2.0, 3.0, -4.0])
    xs[xs < 0.0], b = (Array([10.0, 20.0]), 1)
    values: Array[f64 | None, 1] = Array([1.0, None])
    values[1], b = (42.5, 1)
    p = P(1)
    p.y, b = (3, 1)
    df = DataFrame([Row(1)])
    df.shape, b = ((1, 1), 1)
"#;
    assert_eq!(
        check_one(program),
        "\
error: an element of an array of `str` cannot be assigned yet
  --> main.byn:14:5
   |
14 |     texts[0], b = (\"abc\" + \"def\", 1)
   |     ^^^^^^^^ assigned here
   = note: the elements are stored end to end, so one cannot change length in place; build a new array from a list, `Array(words)`

error: `xs[xs < 0.0]` cannot be a target of unpacking or of a loop yet
  --> main.byn:16:5
   |
16 |     xs[xs < 0.0], b = (Array([10.0, 20.0]), 1)
   |     ^^^^^^^^^^^^ written through its array
   = note: assign it in a statement of its own: `xs[xs < 0.0] = value`

error: `values[1]` cannot be a target of unpacking or of a loop yet
  --> main.byn:18:5
   |
18 |     values[1], b = (42.5, 1)
   |     ^^^^^^^^^ written through its array
   = note: assign it in a statement of its own: `values[1] = value`

error: a property cannot be assigned
  --> main.byn:20:5
   |
20 |     p.y, b = (3, 1)
   |     ^^^ computed on every read
   = note: assign the fields it is computed from; a property has no setter

error: `shape` of a `DataFrame` cannot be assigned
  --> main.byn:22:5
   |
22 |     df.shape, b = ((1, 1), 1)
   |     ^^^^^^^^ computed from the frame
   = note: a frame's column names and their number are part of its type; `rename`, `assign` and `drop` give a new frame (roadmap 3.13.4)"
    );
}

/// A dict's entry stored while a value made from the dict is held is refused (roadmap 1.9.886,
/// Neon's issue #1343): the store made the empty dict's table, which the held list then lost.
#[test]
fn a_dict_entry_is_not_stored_while_the_dict_is_held() {
    let program = r#"def main() -> None:
    d: dict[str, i64] = {}
    d["b"] = len([d])
"#;
    assert_eq!(
        check_one(program),
        "\
error: `d[\"b\"]` is changed in this statement while a value made from it is held
 --> main.byn:3:5
  |
3 |     d[\"b\"] = len([d])
  |     ^^^^^^ `d[\"b\"]` is changed here
 ::: main.byn:3:19
  |
3 |     d[\"b\"] = len([d])
  |                   - `d` is moved into a value held to the end of the statement
  = note: the change would replace what that value still holds; compute it in a statement of its own: `value = len([d])`"
    );
}

/// A generic struct that holds itself with a type argument built from its parameters is refused
/// (roadmap 1.9.888, Neon's issue #1345): `baryon build` laid out `Node[list[i64]]`,
/// `Node[list[list[i64]]]` and so on for ever. Through another struct it is refused too; a
/// concrete instance, or the parameters in another order, are a finite set of types and build.
#[test]
fn a_struct_holding_itself_with_a_larger_type_argument_is_refused() {
    let program = r"class Node[T](Struct):
    val: T
    next: Node[list[T]] | None

class A[T](Struct):
    val: T
    b: B[T] | None

class B[U](Struct):
    a: A[list[U]] | None

class Mixed[T](Struct):
    val: T
    fixed: Mixed[i64] | None

class Swap[T, U](Struct):
    a: T
    b: U
    other: Swap[U, T] | None
";
    assert_eq!(
        check_one(program),
        "\
error: `Node` holds itself with a larger type argument, which would make a new type at every step
 --> main.byn:1:7
  |
1 | class Node[T](Struct):
  |       ^^^^
  = note: through the field `next`; hold `Node[T]` there instead

error: `A` holds itself with a larger type argument, which would make a new type at every step
 --> main.byn:5:7
  |
5 | class A[T](Struct):
  |       ^
  = note: through the field `b`; hold `A[T]` there instead

error: `B` holds itself with a larger type argument, which would make a new type at every step
 --> main.byn:9:7
  |
9 | class B[U](Struct):
  |       ^
  = note: through the field `a`; hold `B[U]` there instead"
    );
}
