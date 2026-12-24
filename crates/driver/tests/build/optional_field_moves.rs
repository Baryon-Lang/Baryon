//! Moving one field out of a `T | None` variable narrowed to `T` (roadmap 1.9.105): the move
//! consumes the whole optional, and the fields left behind are freed when the statement ends.
//! Before, `if ob is not None: lb = ob.label` leaked `ob.tag`. The program runs under Valgrind,
//! where there is one, with nothing read after it is freed and nothing lost. A key read from the
//! narrowed value a statement stores, `d[n.name] = n`, is computed before the move (roadmap
//! 1.9.1152).
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// Builds `program` as the package `name` and runs it, under Valgrind where there is one, which
/// must find nothing read after it is freed, freed twice or lost. Returns what it printed.
///
/// # Errors
///
/// Fails when the package cannot be written or a program cannot be run.
///
/// # Panics
///
/// When the program does not build, does not exit with status 0 or prints an error.
fn printed_with_no_memory_error(name: &str, program: &str) -> io::Result<String> {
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

/// Two selections by an array, a mask or a list, or two slices of lists or text, of the fields
/// of a narrowed optional go into one call: each makes a new value and moves nothing (roadmap
/// 1.9.2110). So do two selections of one array.
#[test]
fn two_selections_of_a_narrowed_optional_go_into_one_call() -> io::Result<()> {
    let program = include_str!("../fixtures/narrowed_selections/main.byn");
    assert_eq!(
        printed_with_no_memory_error("narrowed-selections", program)?,
        "[2. 1.] [4. 3.] [2.] [2. 1.] ['yy'] ['z'] w ord\n[2. 1.] [2. 1.] [1. 2.]\n"
    );
    Ok(())
}

/// A field moved into a variable, into a call, out of a return, from a nested struct and in
/// a loop, from optionals that hold a value and ones that do not. Under Valgrind, where there
/// is one, nothing is read after it is freed, freed twice or lost.
#[test]
fn moving_a_field_of_a_narrowed_optional_frees_the_rest() -> io::Result<()> {
    assert_eq!(
        printed_with_no_memory_error("optional-field-moves", PROGRAM)?,
        "a3\nn4\ne1\na5\nnone\nT6\n"
    );
    Ok(())
}

/// The program of [`moving_a_field_of_a_narrowed_optional_frees_the_rest`].
const PROGRAM: &str = "\
class Inner(Struct):
    note: str
    extra: str


class Box(Struct):
    label: str
    tag: str
    inner: Inner


def make(n: int) -> Box | None:
    if n > 0:
        return Box(label=f\"a{n}\", tag=f\"t{n}\", inner=Inner(note=f\"n{n}\", extra=f\"e{n}\"))
    return None


def keep(s: Owned[str]) -> str:
    return s


def label_of(n: int) -> str:
    ob = make(n)
    if ob is not None:
        return ob.label
    return \"none\"


def main():
    ob = make(3)
    if ob is not None:
        lb = ob.label
        print(lb)
    oc = make(4)
    if oc is not None:
        print(keep(oc.inner.note))
    od = make(0)
    if od is not None:
        print(od.tag)
    for i in range(2):
        oe = make(i)
        if oe is not None:
            x = oe.inner
            print(x.extra)
    print(label_of(5))
    print(label_of(0))
    of = make(6)
    if of is not None:
        print(of.tag.upper())
";

/// `d[n.name] = n` after `if n is not None:` reads its key before the move frees the narrowed
/// box (roadmap 1.9.1152, Neon's issue #1571), for a value moved whole, inside a list, in a
/// loop and from a variable that is not narrowed. Under Valgrind, where there is one, nothing
/// is read after it is freed, freed twice or lost.
#[test]
fn a_key_read_from_the_stored_narrowed_value_comes_first() -> io::Result<()> {
    assert_eq!(
        printed_with_no_memory_error("narrowed-dict-keys", KEYED)?,
        "node_1 node_1\nnode_3 node_3\nnode_4 node_4\nplain_5 plain_5\nnode_2 1\n"
    );
    Ok(())
}

/// The program of [`a_key_read_from_the_stored_narrowed_value_comes_first`].
const KEYED: &str = r#"class Node(Struct):
    name: str
    next: Node | None


def node(k: int) -> Node | None:
    return Node(f"node_{k}", None)


def main():
    by_name: dict[str, Node] = {}
    first = node(1)
    if first is not None:
        by_name[first.name] = first
    lists: dict[str, list[Node]] = {}
    second = node(2)
    if second is not None:
        lists[second.name] = [second]
    for k in range(3, 5):
        each = node(k)
        if each is not None:
            by_name[each.name] = each
    plain = Node(f"plain_{5}", None)
    by_name[plain.name] = plain
    for name in by_name:
        print(name, by_name[name].name)
    for name in lists:
        print(name, len(lists[name]))
"#;

/// A slice of a field stored back into the same field: a new list or `str`, not the field moved
/// into itself, so the statement's rule has nothing to refuse (roadmap 1.9.2119).
#[test]
fn a_slice_of_a_field_replaces_the_field() {
    let printed = printed_with_no_memory_error(
        "slice-into-its-field",
        r#"class A(Struct):
    names: list[str]
    text: str

    def keep(self: InOut[Self]):
        self.names = self.names[1:3]
        self.text = self.text[1:3]


def main():
    a = A(["a", "b", "c", "d"], "abcd")
    a.keep()
    print(a.names, a.text)
    rows = [a.names[0:1], a.names[:]]
    rows[1] = rows[1][1:]
    print(rows)
"#,
    )
    .unwrap();
    assert_eq!(printed, "['b', 'c'] bc\n[['b'], ['c']]\n");
}

/// The `match` that the checker's notes suggest for a `T | None` that owns memory (issue #2784)
/// builds for every place that holds one: a field, a field of a list's element, a text
/// array's element, a dict's value and a tuple's item. Each copy leaves the original whole.
#[test]
fn a_match_reads_an_optional_where_it_is() {
    let printed = printed_with_no_memory_error(
        "optional-read-in-place",
        r#"class Scale(Struct):
    k: float

    def __call__(self, x: float) -> float:
        return self.k * x


class Star(Struct):
    name: str | None
    f: Scale | None


def field(star: Star) -> str:
    match star.name:
        case None:
            return "none"
        case value:
            return value.copy()


def called(star: Star) -> float:
    match star.f:
        case None:
            return 0.0
        case value:
            return value(0.5)


def element(stars: list[Star]) -> str:
    match stars[0].name:
        case None:
            return "none"
        case value:
            return value.copy()


def text(names: Array[str | None, 1], i: int) -> str:
    match names[i]:
        case None:
            return "none"
        case value:
            return value.copy()


def held(d: dict[str, list[int] | None], k: str) -> list[int]:
    match d[k]:
        case None:
            return []
        case value:
            return value.copy()


def item(t: tuple[str | None, int]) -> str:
    match t[0]:
        case None:
            return "none"
        case value:
            return value.copy()


def main():
    star = Star("vega", Scale(2.0))
    print(field(star), called(star))
    stars = [Star("deneb", None)]
    print(element(stars), called(stars[0]))
    names: Array[str | None, 1] = Array(["a", None])
    print(text(names, 0), text(names, 1))
    d: dict[str, list[int] | None] = {"a": [1, 2], "b": None}
    print(held(d, "a"), held(d, "b"))
    print(item(("x", 1)))
"#,
    )
    .unwrap();
    assert_eq!(printed, "vega 1.0\ndeneb 0.0\na none\n[1, 2] []\nx\n");
}
