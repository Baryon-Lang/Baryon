//! `print` and an f-string of a tuple, a list, a dict or a `T | None` that holds an array
//! with missing values, a frame or a quantity (roadmap 3.24.4, 3.24.5 and 3.35.4, decision
//! 0045), built and run.

use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::Command;

/// Builds `program` as the package `name`, runs it, and returns its exit code, standard output
/// and panic report.
fn run(name: &str, program: &str) -> io::Result<(Option<i32>, String, String)> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&executable).output()?;
    Ok((
        run.status.code(),
        String::from_utf8_lossy(&run.stdout).into_owned(),
        panic_report(&run),
    ))
}

/// Tuples and lists that hold arrays with missing values, of numbers, text and `bool`s. Each
/// array is written as it prints alone, and the rest as Python writes a tuple or a list: a
/// comma after the one item of a tuple, a `str` and a `str | None` in quotes as `repr`
/// writes them, a plain array, a nested tuple and a list as they print elsewhere. A list of
/// tuples that hold lists goes through every level, an f-string gives the same text, and
/// an empty list is `[]`.
const PROGRAM: &str = r#"
def main():
    bids: Array[f64 | None, 1] = Array([1.5, None, 2.25])
    names: Array[str | None, 1] = Array(["a", None])
    flags: Array[bool | None, 1] = Array([True, None])
    plain = Array([1.0, 2.0])
    word: str | None = "it's"
    gone: str | None = None
    print((bids.copy(), 1))
    print((bids.copy(),))
    print([bids.copy(), bids.copy()])
    print((plain, names.copy(), "x\ty", word, gone, 2.5, True, (1, "q"), [1.5]))
    print(f"{(bids.copy(), 2)} and {[names.copy()]}")
    nested = [(bids.copy(), [flags.copy(), flags.copy()]), (bids.copy(), [flags.copy()])]
    print(nested)
    print(nested, bids, sep=" | ")
    empty: list[Array[f64 | None, 1]] = []
    print(empty, (empty, 0))
"#;

/// What [`PROGRAM`] prints.
const EXPECTED: [&str; 8] = [
    "([1.5 None 2.25], 1)\n",
    "([1.5 None 2.25],)\n",
    "[[1.5 None 2.25], [1.5 None 2.25]]\n",
    "([1. 2.], ['a' None], 'x\\ty', \"it's\", None, 2.5, True, (1, 'q'), [1.5])\n",
    "([1.5 None 2.25], 2) and [['a' None]]\n",
    "[([1.5 None 2.25], [[True None], [True None]]), ([1.5 None 2.25], [[True None]])]\n",
    "[([1.5 None 2.25], [[True None], [True None]]), ([1.5 None 2.25], [[True None]])] | [1.5 None 2.25]\n",
    "[] ([], 0)\n",
];

#[test]
fn tuples_and_lists_show_the_arrays_they_hold() {
    let (code, stdout, report) = run("holders-of-gap-arrays-shown", PROGRAM).unwrap();
    assert_eq!((code, report.as_str()), (Some(0), ""));
    assert_eq!(stdout, EXPECTED.concat());
}

/// A dict writes each entry as `key: value` with the array as it prints alone, a `T | None`
/// writes the array or `None`, and a frame inside a tuple, a list or a dict writes its
/// table where Python writes it, with or without missing values (roadmap 3.24.5). An empty
/// dict is `{}`.
#[test]
fn dicts_optionals_and_held_frames_are_shown() {
    let program = r#"
def pick(flag: bool) -> Array[f64 | None, 1] | None:
    if flag:
        return Array([1.5, None])
    return None


def main():
    bids: Array[f64 | None, 1] = Array([1.0, None])
    names: Array[str | None, 1] = Array(["a", None])
    df = DataFrame({"a": Array([1, 2]), "s": Array(["x", "y"])})
    gaps = DataFrame({"bids": bids.copy(), "names": names.copy()})
    print({1: bids.copy(), 2: bids.copy()})
    print({"k": (names.copy(), "t"), "j": (names.copy(), "u")})
    print({(1, "a"): [bids.copy()], (2, "b"): []})
    print(pick(True), pick(False))
    print((pick(True), 1, pick(False)))
    print([pick(False), pick(True)])
    print(f"{pick(True)} and {pick(False)}")
    print((df.copy(), 1))
    print([gaps.copy(), gaps.copy()])
    print({"f": gaps.copy()})
    print({True: {"in": bids.copy()}})
    empty: dict[str, Array[f64 | None, 1]] = {}
    print(empty, f"{empty}")
"#;
    let expected = [
        "{1: [1.0 None], 2: [1.0 None]}\n",
        "{'k': (['a' None], 't'), 'j': (['a' None], 'u')}\n",
        "{(1, 'a'): [[1.0 None]], (2, 'b'): []}\n",
        "[1.5 None] None\n",
        "([1.5 None], 1, None)\n",
        "[None, [1.5 None]]\n",
        "[1.5 None] and None\n",
        "(   a  s\n",
        "0  1  x\n",
        "1  2  y, 1)\n",
        "[   bids names\n",
        "0   1.0     a\n",
        "1  <NA>  <NA>,    bids names\n",
        "0   1.0     a\n",
        "1  <NA>  <NA>]\n",
        "{'f':    bids names\n",
        "0   1.0     a\n",
        "1  <NA>  <NA>}\n",
        "{True: {'in': [1.0 None]}}\n",
        "{} {}\n",
    ];
    let (code, stdout, report) = run("shown-entries", program).unwrap();
    assert_eq!((code, report.as_str()), (Some(0), ""));
    assert_eq!(stdout, expected.concat());
}

/// The same texts for a dict and a frame that may be `None` borrowed as parameters, in
/// `print` and in an f-string, and for a list built again in each turn of a loop, where
/// every turn frees the texts it made.
#[test]
fn held_values_are_shown_from_parameters_and_in_loops() {
    let program = r#"
class Quote(Struct):
    bid: f64 | None
    size: i64


def load(flag: bool) -> DataFrame[Quote] | None:
    if flag:
        bids: Array[f64 | None, 1] = Array([1.0, None])
        return DataFrame({"bid": bids, "size": Array([3, 4])})
    return None


def show(held: dict[str, Array[i64 | None, 1]], maybe: DataFrame[Quote] | None) -> str:
    print(held, maybe)
    return f"{held}|{maybe}"


def main():
    sizes: Array[i64 | None, 1] = Array([None, 7])
    held = {"sizes": sizes}
    print(load(True))
    print(load(False))
    print(show(held, load(True)))
    print(show(held, None))
    for turn in range(2):
        print([(load(turn == 0), turn)])
"#;
    let expected = [
        "    bid  size\n",
        "0   1.0     3\n",
        "1  <NA>     4\n",
        "None\n",
        "{'sizes': [None 7]}     bid  size\n",
        "0   1.0     3\n",
        "1  <NA>     4\n",
        "{'sizes': [None 7]}|    bid  size\n",
        "0   1.0     3\n",
        "1  <NA>     4\n",
        "{'sizes': [None 7]} None\n",
        "{'sizes': [None 7]}|None\n",
        "[(    bid  size\n",
        "0   1.0     3\n",
        "1  <NA>     4, 0)]\n",
        "[(None, 1)]\n",
    ];
    let (code, stdout, report) = run("shown-entries-borrowed", program).unwrap();
    assert_eq!((code, report.as_str()), (Some(0), ""));
    assert_eq!(stdout, expected.concat());
}

/// A quantity keeps its unit wherever it is held: in a list, a tuple, a dict, a struct's field,
/// the field of a generic struct, and any of these inside another, with a `None` beside it and a
/// `str` in quotes. A quantity whose unit is the plain number one has none to write. A struct
/// that holds itself, which the backend writes, keeps them too (issue #3435).
#[test]
fn held_quantities_keep_their_units() {
    let program = r#"
from astrobaryon import units as u


class Star(Struct):
    name: str
    away: Quantity[u.pc]
    speed: Quantity[u.km / u.s] | None
    steps: list[Quantity[u.km]]


class Pair[T](Struct):
    first: T
    second: Array[f64, 1]


class Tree(Struct):
    size: Quantity[u.m]
    parts: list[Tree]


def main():
    q = 3.0 * u.km
    print([q, 1.5 * u.km], (q,), (q, "a", 1), {"a": q})
    print([Array([1.0, 2.5]) * u.m], [[q]], [(q, [q])], {1: [q]})
    gone: Quantity[u.km] | None = None
    here: Quantity[u.km] | None = q
    empty: list[Quantity[u.km]] = []
    print([here, gone], (gone, here), empty, [q / q])
    star = Star("M 31's", 780.0 * u.pc, None, [q])
    print(star)
    print(f"{star!r} {[star.copy()]}", str({"star": star.copy()}))
    print(Star("b", 1.0 * u.kpc, 2.0 * u.km / u.s, []))
    print(Pair(q, Array([1.0])), Pair("s", Array([1.0])))
    print(Tree(1.0 * u.m, [Tree(2.0 * u.m, [])]))
"#;
    let (code, stdout, report) = run("holders-of-quantities-shown", program).unwrap();
    assert_eq!((code, report.as_str()), (Some(0), ""));
    let star = "Star(name=\"M 31's\", away=780.0 pc, speed=None, steps=[3.0 km])";
    let expected = [
        "[3.0 km, 1.5 km] (3.0 km,) (3.0 km, 'a', 1) {'a': 3.0 km}",
        "[[1.  2.5] m] [[3.0 km]] [(3.0 km, [3.0 km])] {1: [3.0 km]}",
        "[3.0 km, None] (None, 3.0 km) [] [1.0]",
        star,
        &format!("{star} [{star}] {{'star': {star}}}"),
        "Star(name='b', away=1000.0 pc, speed=2.0 km / s, steps=[])",
        "Pair(first=3.0 km, second=[1.]) Pair(first='s', second=[1.])",
        "Tree(size=1.0 m, parts=[Tree(size=2.0 m, parts=[])])",
        "",
    ];
    assert_eq!(stdout, expected.join("\n"));
}

/// A class that says how it is written, with `__str__` or `__repr__` (decision 0108), is written so
/// when it holds a quantity too: `__str__` for the value itself, `__repr__` for `!r` and inside a
/// list, a tuple, a dict or another class, and its fields with their units where it has neither.
#[test]
fn a_class_with_a_quantity_is_written_as_it_says() {
    let program = r#"
from astrobaryon import units as u


class Named(Struct):
    q: Quantity[u.m]

    def __repr__(self) -> str:
        return "a named one"


class Said(Struct):
    q: Quantity[u.m]

    def __str__(self) -> str:
        return f"said {self.q}"


class Both(Struct):
    q: Quantity[u.m]

    def __str__(self) -> str:
        return "str"

    def __repr__(self) -> str:
        return "repr"


class Outer(Struct):
    named: Named
    said: Said
    both: Both
    far: Quantity[u.km]


def main():
    q = 1.0 * u.m
    n = Named(q)
    s = Said(q)
    b = Both(q)
    print(n, s, b)
    print(f"{n} {s} {b}", str(n), str(s), str(b))
    print(f"{n!r} {s!r} {b!r}")
    print([n.copy()], [s.copy()], [b.copy()])
    print((n.copy(), q), (s.copy(), q), (b.copy(), q), {"a": s.copy(), "b": s.copy()})
    print(Outer(n.copy(), s.copy(), b.copy(), 2.0 * u.km))
    m: Said | None = s.copy()
    print(m, f"{m!r}")
    w: Named | None = n.copy()
    print(w, f"{w!r}")
"#;
    let (code, stdout, report) = run("holders-of-described-classes", program).unwrap();
    assert_eq!((code, report.as_str()), (Some(0), ""));
    let expected = "\
a named one said 1.0 m str
a named one said 1.0 m str a named one said 1.0 m str
a named one Said(q=1.0 m) repr
[a named one] [Said(q=1.0 m)] [repr]
(a named one, 1.0 m) (Said(q=1.0 m), 1.0 m) (repr, 1.0 m) {'a': Said(q=1.0 m), 'b': Said(q=1.0 m)}
Outer(named=a named one, said=Said(q=1.0 m), both=repr, far=2.0 km)
said 1.0 m Said(q=1.0 m)
a named one a named one
";
    assert_eq!(stdout, expected);
}

/// A struct that holds quantities is written with their units wherever only the instance of a
/// generic function knows its type, with `print`, an f-string and `str`, alone and in a list, as it
/// is written outside one; and so is a struct that holds structs of its own class (issue #3435).
const FIELDS_IN_GENERICS: &str = r#"
from astrobaryon import units as u


class Star(Struct):
    away: Quantity[u.pc]
    fluxes: list[Quantity[u.Jy]]
    shift: Quantity[u.mas] | None
    parts: dict[str, Quantity[u.km / u.s]]
    pair: tuple[Quantity[u.s], int]
    track: Quantity[Array[f64, 1], u.m]
    ratio: Quantity[u.dimensionless_unscaled]


class Tree(Struct):
    mass: Quantity[u.kg]
    kids: list[Tree]


def show[T](value: T):
    print(value)
    print(f"{value}", str(value) == f"{value!r}")


def main():
    parts = {"radial": 2.0 * u.km / u.s}
    track = Array([1.0, 2.0]) * u.m
    one = Star(
        3.0 * u.pc, [1.0 * u.Jy, 2.5 * u.Jy], None, parts, (1.5 * u.s, 2), track, 0.5 * u.one
    )
    print(one)
    show(one)
    one.shift = 4.0 * u.mas
    show([one])
    tree = Tree(2.0 * u.kg, [Tree(1.0 * u.kg, [])])
    print(tree)
    show(tree)
"#;

#[test]
fn fields_keep_their_units_in_generic_functions() {
    let (code, printed, report) = run("shown-fields-in-generics", FIELDS_IN_GENERICS).unwrap();
    let star = |shift: &str| {
        format!(
            "Star(away=3.0 pc, fluxes=[1.0 Jy, 2.5 Jy], shift={shift}, \
             parts={{'radial': 2.0 km / s}}, pair=(1.5 s, 2), track=[1. 2.] m, ratio=0.5)"
        )
    };
    let (one, moved) = (star("None"), star("4.0 mas"));
    let tree = "Tree(mass=2.0 kg, kids=[Tree(mass=1.0 kg, kids=[])])";
    let expected = [
        one.clone(),
        one.clone(),
        format!("{one} True"),
        format!("[{moved}]"),
        format!("[{moved}] True"),
        tree.to_owned(),
        tree.to_owned(),
        format!("{tree} True"),
    ];
    assert_eq!(printed.lines().collect::<Vec<_>>(), expected);
    assert_eq!((code, report.as_str()), (Some(0), ""));
}
