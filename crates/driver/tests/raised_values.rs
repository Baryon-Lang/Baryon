//! `raise e` moves the error it raises, as a `return` moves its value (roadmap 1.9.929, Neon's
//! issue #1282). Lowering always moved the value into the error's way out, but the checker
//! never consumed it, so the four programs here built and freed the raised value twice or read
//! it after it was freed.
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

/// A read-only parameter raised: the callee moved the caller's value into the error, and both
/// freed it.
#[test]
fn a_borrowed_parameter_cannot_be_raised() {
    let program = r#"class MyErr(Exception):
    msg: str


def boom(e: MyErr) -> Raises[int, MyErr]:
    raise e


def main():
    e = MyErr("secret_" + "payload")
    try:
        x = boom(e)
        print("ok", x)
    except MyErr as caught:
        print("caught:", caught.msg)
    print("caller still has:", e.msg)
"#;
    assert_eq!(
        check_one(program),
        "\
error: `e` is borrowed from the caller, so it cannot be moved
 --> main.byn:6:11
  |
6 |     raise e
  |           ^ moved here
  = note: a call only lends its values, so the function cannot store or return one; move a copy instead: `raise e.copy()`, or take it over with `e: Owned[MyErr]`"
    );
}

/// A local raised inside `try`: the handler caught the value, and code after the `try` read it
/// after the handler freed it.
#[test]
fn a_raised_local_is_moved() {
    let program = r#"class MyErr(Exception):
    msg: str


def main():
    e = MyErr("secret_" + "payload")
    flag = True
    try:
        if flag:
            raise e
    except MyErr as caught:
        print("caught:", caught.msg)
    print("after try:", e.msg)
"#;
    assert_eq!(
        check_one(program),
        "\
error: `e` was moved
  --> main.byn:13:25
   |
13 |     print(\"after try:\", e.msg)
   |                         ^ read after the move
  ::: main.byn:10:19
   |
10 |             raise e
   |                   - `e` moved here
   = note: a value has one owner, so once it is moved `e` no longer holds it; to keep both, move a copy: `raise e.copy()`"
    );
}

/// A list element raised: the list and the error both freed it.
#[test]
fn a_list_element_cannot_be_raised() {
    let program = r#"class MyErr(Exception):
    msg: str


def boom() -> Raises[int, MyErr]:
    xs = [MyErr("secret_" + "payload")]
    raise xs[0]


def main():
    try:
        x = boom()
        print("ok", x)
    except MyErr as e:
        print("caught:", e.msg)
"#;
    assert_eq!(
        check_one(program),
        "\
error: `xs[0]` belongs to `xs`, so it cannot be moved out
 --> main.byn:7:11
  |
7 |     raise xs[0]
  |           ^^^^^ moved out of an element
  = note: move a copy instead: `raise xs[0].copy()`; changing the copy leaves `xs` as it is"
    );
}

/// A field of a struct with `__del__` raised: `__del__` read it after the handler freed it, and
/// both freed it.
#[test]
fn a_field_of_a_del_struct_cannot_be_raised() {
    let program = r#"class MyErr(Exception):
    msg: str


class Holder(Struct):
    err: MyErr
    tag: str

    def __del__(self: InOut[Self]):
        print("del:", self.err.msg, self.tag)


def boom() -> Raises[int, MyErr]:
    h = Holder(MyErr("secret_" + "payload"), "holder_" + "tag")
    raise h.err


def main():
    try:
        x = boom()
        print("ok", x)
    except MyErr as e:
        print("caught:", e.msg)
"#;
    assert_eq!(
        check_one(program),
        "\
error: a field cannot be moved out of a value whose class has `__del__`
  --> main.byn:15:11
   |
15 |     raise h.err
   |           ^^^^^ moved out here
   = note: `__del__` runs on the whole value when it is dropped (decision 0063); move a copy instead: `raise h.err.copy()`"
    );
}

/// An `Owned` parameter and a local no later code reads raise cleanly.
#[test]
fn an_owned_value_raises_cleanly() {
    let program = r#"class MyErr(Exception):
    msg: str


def boom(e: Owned[MyErr]) -> Raises[int, MyErr]:
    raise e


def local(flag: bool) -> Raises[int, MyErr]:
    e = MyErr("local_" + "one")
    if flag:
        raise e
    return len(e.msg)


def main():
    try:
        x = boom(MyErr("owned_" + "one"))
        print("ok", x)
    except MyErr as caught:
        print("caught:", caught.msg)
    try:
        print(local(False))
        print(local(True))
    except MyErr as caught:
        print("caught:", caught.msg)
"#;
    assert_eq!(check_one(program), "");
}

/// A bare `raise` inside a loop, re-raising the error of an `except` around the loop that a
/// `try` inside the loop catches, would raise the moved error again on the next pass (roadmap
/// 1.9.1174, Neon's issue #1605): with a named and an unnamed `except`, in `for` and `while`.
/// A `break` after it, a `raise` that leaves the loop, and an `except` inside the loop, which
/// catches a new error on each pass, stay fine.
#[test]
fn a_bare_raise_caught_inside_a_loop_is_refused() {
    let program = r"class MyErr(Exception):
    xs: list[i64]

def fail() -> Raises[None, MyErr]:
    raise MyErr([10, 20, 30])

def unnamed() -> None:
    try:
        fail()
    except MyErr:
        for i in range(2):
            try:
                raise
            except MyErr as inner:
                print(i, len(inner.xs))

def named() -> None:
    try:
        fail()
    except MyErr as e:
        n = 0
        while n < 2:
            try:
                raise
            except MyErr as inner:
                print(n, len(inner.xs))
            n += 1

def fine() -> Raises[None, MyErr]:
    try:
        fail()
    except MyErr as e:
        for i in range(2):
            try:
                raise
            except MyErr as inner:
                print(i, len(inner.xs))
            break
    for i in range(3):
        try:
            fail()
        except MyErr:
            try:
                raise
            except MyErr as again:
                print(len(again.xs))
    try:
        fail()
    except MyErr:
        for i in range(2):
            if i == 1:
                raise
";
    assert_eq!(
        check_one(program),
        "\
error: a bare `raise` in a loop raises the error this `except` caught again on the next pass
  --> main.byn:13:17
   |
13 |                 raise
   |                 ^^^^^ moved here, and a `try` inside the loop catches it
   = note: a bare `raise` moves the error caught, so it can run once; raise a new error

error: a bare `raise` in a loop raises the error `e` holds again on the next pass
  --> main.byn:24:17
   |
24 |                 raise
   |                 ^^^^^ moved here, and a `try` inside the loop catches it
   = note: a bare `raise` moves the error caught, so it can run once; raise a new error"
    );
}

/// `raise E` builds `E` with no arguments, so a field with no default is missing, and a struct
/// is still no error (roadmap 1.7.121.3).
#[test]
fn a_class_raised_alone_needs_its_defaults() {
    let program = r"class Coded(Exception):
    code: int


class Point(Struct):
    x: int


def f(n: int) -> Raises[int, Coded]:
    if n > 0:
        raise Coded
    raise Point
";
    assert_eq!(
        check_one(program),
        r"error: `Coded` is missing the argument `code`
  --> main.byn:11:15
   |
11 |         raise Coded
   |               ^^^^^ missing arguments

error: the class `Point` cannot be used as a value yet
  --> main.byn:12:11
   |
12 |     raise Point
   |           ^^^^^ a class, not called
   = note: call it to build a value: `Point(...)`"
    );
}
