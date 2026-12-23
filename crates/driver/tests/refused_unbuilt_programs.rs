//! Programs Neon found that crashed clang, lost a write, leaked or hung the compiler, now
//! refused by the checker with the full rendered error. Each test is the issue's own reproducer,
//! cut down, and fails without its fix.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;
use std::fmt::Write as _;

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

/// Two instances of one struct are both followed when checking that a generic struct does not
/// hold itself with a larger type argument (roadmap 1.9.1208, Neon's issue #1727): `A[T]` holds
/// `B[i64]` and `B[list[T]]`, and following `B` once, by its class alone, missed that the
/// second holds `A[list[T]]`, so `baryon check` and `baryon build` hung laying out `A`.
#[test]
fn a_struct_holding_itself_through_a_second_instance_is_refused() {
    let program = r"class B[U](Struct):
    a: A[U] | None

class A[T](Struct):
    first: B[i64] | None
    second: B[list[T]] | None
";
    assert_eq!(
        check_one(program),
        "\
error: `B` holds itself with a larger type argument, which would make a new type at every step
 --> main.byn:1:7
  |
1 | class B[U](Struct):
  |       ^
  = note: through the field `a`; hold `B[U]` there instead

error: `A` holds itself with a larger type argument, which would make a new type at every step
 --> main.byn:4:7
  |
4 | class A[T](Struct):
  |       ^
  = note: through the field `second`; hold `A[T]` there instead"
    );
}

/// A struct that is not generic, or is generic in something else, and reaches one that holds ever
/// larger instances of itself is checked and ends (roadmap 1.9.1349, issue #1954): the padding
/// check laid out `B[i64]`, `B[list[i64]]` and so on for ever, directly, through another struct
/// and in a tuple.
#[test]
fn a_struct_reaching_ever_larger_ones_is_checked() {
    let program = r"class B[U](Struct):
    next: B[list[U]] | None

class C[V](Struct):
    b: B[V] | None

class Direct(Struct):
    x: B[i64] | None

class Through(Struct):
    small: i8
    c: C[i64] | None

class Tupled[T](Struct):
    t: T
    pair: tuple[B[i64] | None, i64]
";
    assert_eq!(
        check_one(program),
        "\
error: `B` holds itself with a larger type argument, which would make a new type at every step
 --> main.byn:1:7
  |
1 | class B[U](Struct):
  |       ^
  = note: through the field `next`; hold `B[U]` there instead"
    );
}

/// A generic struct's checks follow every instance it holds, however many (roadmap 1.9.1346,
/// issue #1950): past sixteen of one struct they ended without a word, so a struct that contains
/// itself, or is `Copy` and holds itself, passed. An instance that holds the struct is found
/// behind one that does not, `B[i64]` before `B[Late[T]]`.
#[test]
fn a_struct_holding_many_instances_is_checked_to_the_end() {
    let mut fields = String::new();
    for size in 2..22 {
        let items = vec!["T"; size].join(", ");
        let _ = writeln!(fields, "    c{size}: B[tuple[{items}]]");
    }
    let program = format!(
        "\
class B[U](Struct, Copy):
    u: U

class Late[T](Struct):
    first: B[i64]
    second: B[Late[T]]

class Value[T](Struct):
{fields}    nxt: Value[T]

class Copied[T: Copy](Struct, Copy):
{fields}    nxt: Copied[T] | None

class Growing[T](Struct):
{fields}    nxt: list[Growing[list[T]]]

class Fine[T](Struct):
{fields}    nxt: Fine[T] | None
"
    );
    assert_eq!(check_one(&program),
        "\
error: `Late` contains itself, so it would be infinitely large
 --> main.byn:4:7
  |
4 | class Late[T](Struct):
  |       ^^^^
  = note: through the field `second`; hold it through a `list`, a `dict` or `Late | None` instead

error: `Value` contains itself, so it would be infinitely large
 --> main.byn:8:7
  |
8 | class Value[T](Struct):
  |       ^^^^^
  = note: through the field `nxt`; hold it through a `list`, a `dict` or `Value | None` instead

error: `Copied` is declared `Copy`, but it holds itself, so it is not a copy type
  --> main.byn:31:7
   |
31 | class Copied[T: Copy](Struct, Copy):
   |       ^^^^^^
   = note: a struct that holds itself keeps it on the heap, which a copy by its bits would free twice; remove `Copy`, and write `.copy()` where a second one is wanted

error: `Growing` holds itself with a larger type argument, which would make a new type at every step
  --> main.byn:54:7
   |
54 | class Growing[T](Struct):
   |       ^^^^^^^
   = note: through the field `nxt`; hold `Growing[T]` there instead"
    );
}

/// `zeros` on the class of a text array or an array of `T | None` is refused as
/// `Array.zeros(n, dtype=...)` refuses it (roadmap 1.9.1213, Neon's issue #1732); the checker
/// passed it, and lowering said it did not handle an array of the storage's inner tuple.
#[test]
fn zeros_of_a_text_or_optional_array_class_is_refused() {
    let program = "def main() -> None:
    a = Array[str, 1].zeros(3)
    b = Array[int | None, 1].zeros(3)
    print(len(a), len(b))
";
    assert_eq!(
        check_one(program),
        "\
error: `Array.zeros` cannot make an array of `str` yet
 --> main.byn:2:9
  |
2 |     a = Array[str, 1].zeros(3)
  |         ^^^^^^^^^^^^^^^^^^^^^^ an array of `str`
  = note: make one from a list of strings: `Array(words)`

error: an array's elements must be a copy type, found `i64 | None`
 --> main.byn:3:9
  |
3 |     b = Array[int | None, 1].zeros(3)
  |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not a copy type
  = note: a copy type is a number, `bool`, a `Fixed` array, an enum, or a struct declared \
`Copy`; use a `list` for other values"
    );
}

/// A struct that holds one with a growing type argument is checked without hanging, and only
/// the growing one is reported; and any number of instances at plain types, here 17, do not
/// hide the one that grows (roadmap 1.9.1208, Neon's issue #1727).
#[test]
fn the_check_of_growing_type_arguments_ends_and_misses_none() {
    let holder = r"class B[U](Struct):
    b: B[tuple[U, U]] | None

class A[T](Struct):
    b: B[T] | None
";
    let reported = |program: &str| {
        check_one(program)
            .lines()
            .filter(|line| line.starts_with("error"))
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    let grows = |name: &str| {
        format!(
            "error: `{name}` holds itself with a larger type argument, which would make a new \
             type at every step"
        )
    };
    assert_eq!(reported(holder), [grows("B")]);
    let mut many = String::from("class B[U](Struct):\n    a: A[U] | None\n\nclass A[T](Struct):\n");
    let mut plain = String::from("i64");
    for field in 0..17 {
        for part in ["    f", &field.to_string(), ": B[", &plain, "] | None\n"] {
            many.push_str(part);
        }
        plain = format!("list[{plain}]");
    }
    many.push_str("    last: B[list[T]] | None\n");
    assert_eq!(reported(&many), [grows("B"), grows("A")]);
}

/// `enumerate`, `zip` and `reversed` read a sequence by position, and `list` copies one, so a
/// `dict`, a file or an iterator class is refused with what to write; the check passed and the
/// build stopped (roadmap 1.9.2074, issue #2033).
#[test]
fn what_has_no_positions_is_refused_where_a_sequence_is_walked() {
    let program = r#"class Down(Struct):
    n: int

    def __next__(self: InOut[Self]) -> Raises[int, StopIteration]:
        if self.n == 0:
            raise StopIteration()
        self.n -= 1
        return self.n


def main() -> Raises[None, OSError]:
    d = {"a": 1, "b": 2}
    for i, (k, v) in enumerate(d.items()):
        print(i, k, v)
    for k, n in zip(d, [1, 2]):
        print(k, n)
    for v in reversed(d.values()):
        print(v)
    print(list(d))
    for i, n in enumerate(Down(3)):
        print(i, n)
    for letter in reversed("abc"):
        print(letter)
    with open("notes.txt") as file:
        for i, line in enumerate(file):
            print(i, line)
    names = [key.copy() for key in d]
    for i, name in enumerate(names):
        print(i, name)
"#;
    assert_eq!(check_one(program),
        "\
error: `enumerate` of a `dict` is not built yet
  --> main.byn:13:32
   |
13 |     for i, (k, v) in enumerate(d.items()):
   |                                ^^^^^^^^^ not built yet
   = note: put its keys in a list first: `[key.copy() for key in d]`, or `[key for key in d]` where the keys are numbers

error: `zip` of a `dict` is not built yet
  --> main.byn:15:21
   |
15 |     for k, n in zip(d, [1, 2]):
   |                     ^ not built yet
   = note: put its keys in a list first: `[key.copy() for key in d]`, or `[key for key in d]` where the keys are numbers

error: `reversed` of a `dict` is not built yet
  --> main.byn:17:23
   |
17 |     for v in reversed(d.values()):
   |                       ^^^^^^^^^^ not built yet
   = note: put its keys in a list first: `[key.copy() for key in d]`, or `[key for key in d]` where the keys are numbers

error: `list` of a `dict` is not built yet
  --> main.byn:19:16
   |
19 |     print(list(d))
   |                ^ not built yet
   = note: put its keys in a list first: `[key.copy() for key in d]`, or `[key for key in d]` where the keys are numbers

error: `enumerate` of an iterator class is not built yet
  --> main.byn:20:27
   |
20 |     for i, n in enumerate(Down(3)):
   |                           ^^^^^^^ not built yet
   = note: loop over it alone, and count in a variable: `i += 1`

error: `reversed` of a `str` is not built yet
  --> main.byn:22:28
   |
22 |     for letter in reversed(\"abc\"):
   |                            ^^^^^ not built yet
   = note: reverse the text: `text[::-1]`

error: `enumerate` of a file is not built yet
  --> main.byn:25:34
   |
25 |         for i, line in enumerate(file):
   |                                  ^^^^ not built yet
   = note: loop over it alone, and count in a variable: `i += 1`"
    );
}
