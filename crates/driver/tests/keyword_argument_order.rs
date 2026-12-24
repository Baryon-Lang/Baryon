//! Keyword arguments of built-ins checked in the order they are written, end to end through
//! the type checker. A call computes its arguments left to right as written (the lowering
//! crate's `evaluation_order` module), so the checker follows a move and an error through them
//! in that order too. Each call below moved `b` in an argument written before one that raises,
//! and the checker, which checked them by parameter, sent the handler a `b` it took to be live:
//! the handler read and freed it again (roadmap 1.9.1172 and 1.9.1173, Neon's issues #1601 and
//! #1602).
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines. An empty
/// string means the program is clean.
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

/// Eight calls, each given a keyword that moves `b` before one that raises.
const PROGRAM: &str = r#"import h5by


class Bad(Exception):
    pass


class Box(Struct):
    xs: list[i64]


def take_f(b: Owned[Box]) -> f64:
    return f64(len(b.xs))


def take_i(b: Owned[Box]) -> i64:
    return len(b.xs)


def take_bool(b: Owned[Box]) -> bool:
    return len(b.xs) > 0


def take_str(b: Owned[Box]) -> str:
    return ","


def take_arr(b: Owned[Box]) -> Array[f64, 1]:
    return Array([1.0])


def fail_f() -> Raises[f64, Bad]:
    raise Bad()


def fail_i() -> Raises[i64, Bad]:
    raise Bad()


def fail_str() -> Raises[str, Bad]:
    raise Bad()


def fail_arr() -> Raises[Array[f64, 1], Bad]:
    raise Bad()


def main() -> Raises[None, OSError | ValueError]:
    a = Array([1.0, 2.0, 3.0])
    buf = a.tobytes()
    f = h5by.File("out.h5", "w")
    b = Box([1, 2])
    try:
        print(complex(imag=take_f(b), real=fail_f()))
    except Bad:
        print(len(b.xs))
    b = Box([1, 2])
    try:
        print(round(ndigits=take_i(b), number=fail_f()))
    except Bad:
        print(len(b.xs))
    b = Box([1, 2])
    try:
        print(a.clip(max=take_f(b), min=fail_f()))
    except Bad:
        print(len(b.xs))
    b = Box([1, 2])
    try:
        f.create_dataset("d", shuffle=take_bool(b), data=fail_arr())
    except Bad:
        print(len(b.xs))
    b = Box([1, 2])
    try:
        Array.savetxt("out.txt", delimiter=take_str(b), X=fail_arr())
    except Bad:
        print(len(b.xs))
    b = Box([1, 2])
    try:
        Array.save(arr=take_arr(b), file=fail_str())
    except Bad:
        print(len(b.xs))
    b = Box([1, 2])
    try:
        print(Array.fromfile("in.bin", offset=take_i(b), count=fail_i()))
    except Bad:
        print(len(b.xs))
    b = Box([1, 2])
    try:
        print(Array.frombuffer(buf, f64, offset=take_i(b), count=fail_i()))
    except Bad:
        print(len(b.xs))
"#;

/// The handler's read of `b` after each call, reported as a read after the move.
const EXPECTED: &str = "\
error: `b` was moved
  --> main.byn:56:19
   |
56 |         print(len(b.xs))
   |                   ^ read after the move
  ::: main.byn:54:35
   |
54 |         print(complex(imag=take_f(b), real=fail_f()))
   |                                   - `b` moved here
   = note: a value has one owner, so once it is moved `b` no longer holds it; to keep both, move a copy: `print(complex(imag=take_f(b.copy()), real=fail_f()))`

error: `b` was moved
  --> main.byn:61:19
   |
61 |         print(len(b.xs))
   |                   ^ read after the move
  ::: main.byn:59:36
   |
59 |         print(round(ndigits=take_i(b), number=fail_f()))
   |                                    - `b` moved here
   = note: a value has one owner, so once it is moved `b` no longer holds it; to keep both, move a copy: `print(round(ndigits=take_i(b.copy()), number=fail_f()))`

error: `b` was moved
  --> main.byn:66:19
   |
66 |         print(len(b.xs))
   |                   ^ read after the move
  ::: main.byn:64:33
   |
64 |         print(a.clip(max=take_f(b), min=fail_f()))
   |                                 - `b` moved here
   = note: a value has one owner, so once it is moved `b` no longer holds it; to keep both, move a copy: `print(a.clip(max=take_f(b.copy()), min=fail_f()))`

error: `b` was moved
  --> main.byn:71:19
   |
71 |         print(len(b.xs))
   |                   ^ read after the move
  ::: main.byn:69:49
   |
69 |         f.create_dataset(\"d\", shuffle=take_bool(b), data=fail_arr())
   |                                                 - `b` moved here
   = note: a value has one owner, so once it is moved `b` no longer holds it; to keep both, move a copy: `f.create_dataset(\"d\", shuffle=take_bool(b.copy()), data=fail_arr())`

error: `b` was moved
  --> main.byn:76:19
   |
76 |         print(len(b.xs))
   |                   ^ read after the move
  ::: main.byn:74:53
   |
74 |         Array.savetxt(\"out.txt\", delimiter=take_str(b), X=fail_arr())
   |                                                     - `b` moved here
   = note: a value has one owner, so once it is moved `b` no longer holds it; to keep both, move a copy: `Array.savetxt(\"out.txt\", delimiter=take_str(b.copy()), X=fail_arr())`

error: `b` was moved
  --> main.byn:81:19
   |
81 |         print(len(b.xs))
   |                   ^ read after the move
  ::: main.byn:79:33
   |
79 |         Array.save(arr=take_arr(b), file=fail_str())
   |                                 - `b` moved here
   = note: a value has one owner, so once it is moved `b` no longer holds it; to keep both, move a copy: `Array.save(arr=take_arr(b.copy()), file=fail_str())`

error: `b` was moved
  --> main.byn:86:19
   |
86 |         print(len(b.xs))
   |                   ^ read after the move
  ::: main.byn:84:54
   |
84 |         print(Array.fromfile(\"in.bin\", offset=take_i(b), count=fail_i()))
   |                                                      - `b` moved here
   = note: a value has one owner, so once it is moved `b` no longer holds it; to keep both, move a copy: `print(Array.fromfile(\"in.bin\", offset=take_i(b.copy()), count=fail_i()))`

error: `b` was moved
  --> main.byn:91:19
   |
91 |         print(len(b.xs))
   |                   ^ read after the move
  ::: main.byn:89:56
   |
89 |         print(Array.frombuffer(buf, f64, offset=take_i(b), count=fail_i()))
   |                                                        - `b` moved here
   = note: a value has one owner, so once it is moved `b` no longer holds it; to keep both, move a copy: `b.copy()`";

/// `complex`, `round`, `clip`, `create_dataset`, `Array.savetxt`, `Array.save`,
/// `Array.fromfile` and `Array.frombuffer`, each given a keyword that moves `b` before one that
/// raises: the handler's read of `b` is a read after the move.
#[test]
fn a_keyword_written_first_is_checked_first() {
    assert_eq!(check_one(PROGRAM), EXPECTED);
}
