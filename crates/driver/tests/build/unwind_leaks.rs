//! Values built part way when an error unwinds out of them are dropped (Neon's issues #1371,
//! #1475, #1315, #1482 and #1508). A temporary that is marked to be dropped only once it is
//! built leaks what it holds when building it raises: `return [make(i) for i in ...]` inside a
//! `with` block (roadmap 1.9.1001) and `a[mask] = [[fail()]]` (roadmap 1.9.1073) leaked their
//! list and their array. Each program runs clean under Valgrind, where there is one.
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// A comprehension, a dict comprehension and a dict display returned from inside a `with`
/// block, each raising part way, and one that does not (roadmap 1.9.1001).
#[test]
fn a_value_returned_through_a_with_block_is_dropped_when_it_raises() {
    assert_eq!(
        memchecked("unwind-return-with", RETURNED).unwrap(),
        "caught\ncaught\ncaught\n['item-0-0123456789abcdef', 'item-1-0123456789abcdef']\n"
    );
}

/// A nested list stored into a mask or position selection, raising part way, at ranks 2
/// and 3 and through a mask that chooses nothing (roadmap 1.9.1073).
#[test]
fn a_list_stored_into_a_selection_is_dropped_when_it_raises() {
    assert_eq!(
        memchecked("unwind-selection-store", SELECTED).unwrap(),
        "caught\ncaught\ncaught\n[[7. 8.]\n [3. 4.]]\n"
    );
}

/// Forms Neon found leaking that computing arguments in order already fixed: `df.assign`
/// with a raising receiver or keyword (roadmap 1.9.862), `var` and `std` with a raising
/// `ddof` (roadmap 1.9.1079), and `fillna` with a raising column value (roadmap 1.9.1094).
#[test]
fn library_calls_drop_their_arguments_when_a_later_one_raises() {
    assert_eq!(
        memchecked("unwind-library-calls", LIBRARY).unwrap(),
        "caught\ncaught\ncaught\ncaught\ncaught\ncaught\n"
    );
}

/// A list, a `dict`, a sorted list and an extreme made from a class's iterator whose `__next__`
/// raises after two items (roadmap 1.7.129): what was made of them so far is dropped.
#[test]
fn a_collection_made_from_an_iterator_is_dropped_when_it_raises() {
    assert_eq!(
        memchecked("unwind-iterators", ITERATED).unwrap(),
        "bad pair\nbad pair\nbad word\nbad word\nbad word\nbad word\n"
    );
}

/// Builds `program` as package `name`, runs it under Valgrind where there is one, checks that
/// it ran cleanly and returns what it printed.
///
/// # Errors
///
/// When the package cannot be written or a program cannot be started.
pub(super) fn memchecked(name: &str, program: &str) -> io::Result<String> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let there = Command::new("valgrind")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success());
    let ran = if there {
        Command::new("valgrind")
            .args([
                "--quiet",
                "--error-exitcode=99",
                "--leak-check=full",
                "--errors-for-leak-kinds=definite",
                "--show-leak-kinds=definite",
            ])
            .arg(&executable)
            .output()?
    } else {
        Command::new(&executable).output()?
    };
    assert_eq!(stderr(&ran), "");
    assert_eq!(ran.status.code(), Some(0));
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// The program of [`a_value_returned_through_a_with_block_is_dropped_when_it_raises`].
const RETURNED: &str = r#"
class Gate(Struct):
    def __enter__(self: Owned[Self]) -> Self:
        return self

    def __exit__(self: InOut[Self]) -> None:
        pass


def make(i: int) -> Raises[str, ValueError]:
    if i == 2:
        raise ValueError("boom")
    return f"item-{i}-0123456789abcdef"


def as_list(n: int) -> Raises[list[str], ValueError]:
    with Gate() as g:
        return [make(i) for i in range(n)]


def as_dict(n: int) -> Raises[dict[str, str], ValueError]:
    with Gate() as g:
        return {f"k{i}": make(i) for i in range(n)}


def as_display() -> Raises[dict[str, str], ValueError]:
    with Gate() as g:
        return {"a": make(0), "b": make(2)}


def main():
    try:
        print(len(as_list(4)))
    except ValueError:
        print("caught")
    try:
        print(len(as_dict(4)))
    except ValueError:
        print("caught")
    try:
        print(len(as_display()))
    except ValueError:
        print("caught")
    try:
        print(as_list(2))
    except ValueError:
        print("not caught")
"#;

/// The program of [`a_list_stored_into_a_selection_is_dropped_when_it_raises`].
const SELECTED: &str = r#"
class Boom(Exception):
    pass


def fail() -> Raises[f64, Boom]:
    raise Boom()


def main():
    a = Array([[1.0, 2.0], [3.0, 4.0]])
    m = Array([True, False])
    p = Array([1])
    try:
        a[m] = [[10.0, fail()]]
    except Boom:
        print("caught")
    try:
        a[p] = [[10.0, fail()]]
    except Boom:
        print("caught")
    b = Array([[[1.0, 2.0], [3.0, 4.0]]])
    k = Array([False])
    try:
        b[k] = [[[10.0, fail()], [30.0, 40.0]]]
    except Boom:
        print("caught")
    a[m] = [[7.0, 8.0]]
    print(a)
"#;

/// The program of [`library_calls_drop_their_arguments_when_a_later_one_raises`].
const LIBRARY: &str = r#"
class Boom(Exception):
    pass


class Row(Struct):
    k: i64


class Gap(Struct):
    a: str
    b: int | None
    c: str | None


def made(fail: bool) -> Raises[DataFrame[Row], Boom]:
    if fail:
        raise Boom()
    return DataFrame({"k": Array([1, 2, 3])})


def column() -> Raises[Array[i64, 1], Boom]:
    raise Boom()


def ddof() -> Raises[i64, Boom]:
    raise Boom()


def filler() -> Raises[str, Boom]:
    raise Boom()


def main():
    try:
        _ = made(True).assign(a=Array([10, 20, 30]), b=f"tag-{1}")
    except Boom:
        print("caught")
    try:
        _second = made(False).assign(a=f"hello-{1}", b=column())
    except Boom:
        print("caught")
    a = Array([[1.0, 2.0], [3.0, 4.0]])
    try:
        print(a.var(axis=0, ddof=ddof()))
    except Boom:
        print("caught")
    try:
        print(a.std(axis=0, ddof=ddof(), keepdims=True))
    except Boom:
        print("caught")
    try:
        print(Array.zeros((2, 2, 2)).var(axis=(0, 1), ddof=ddof()))
    except Boom:
        print("caught")
    gaps: DataFrame[Gap] = DataFrame([Gap("alpha", None, None), Gap("beta", 10, None)])
    try:
        _filled = gaps.fillna({"b": 42, "c": filler()})
    except Boom:
        print("caught")
"#;

/// The program of [`a_collection_made_from_an_iterator_is_dropped_when_it_raises`].
const ITERATED: &str = r#"
class Pairs(Struct):
    left: int

    def __next__(self: InOut[Self]) -> Raises[tuple[str, list[str]], StopIteration | ValueError]:
        if self.left == 0:
            raise ValueError("bad pair")
        self.left -= 1
        return (f"key-{self.left}-0123456789abcdef", [f"item-{self.left}-0123456789abcdef"])


class Words(Struct):
    left: int

    def __next__(self: InOut[Self]) -> Raises[str, StopIteration | ValueError]:
        if self.left == 0:
            raise ValueError("bad word")
        self.left -= 1
        return f"word-{self.left}-0123456789abcdef"


def length(form: int) -> Raises[int, ValueError]:
    match form:
        case 0:
            return len(list(Pairs(2)))
        case 1:
            return len(dict(Pairs(2)))
        case 2:
            return len(sorted(Words(2)))
        case 3:
            return len(max(Words(2)))
        case 4:
            return len(min(Words(2), key=lambda word: len(word)))
        case _:
            return len([list(Words(2)), list(Words(2))])


def main():
    for form in range(6):
        try:
            print(length(form))
        except ValueError as error:
            print(error.message)
"#;
