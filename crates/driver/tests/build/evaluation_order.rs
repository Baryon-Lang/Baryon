//! Left to right, as the reference promises and Python computes (roadmap 1.9.169, issue #838):
//! keyword arguments in the order they are written, not the parameters' order, and the value
//! of an element store before the element's index, and of a store a library function writes
//! before its key.

use super::examples::prints;
use std::process::Command;

/// Each `take` returns one more than the last, so the order of the calls shows in the values.
const PROGRAM: &str = "\
class Counter(Struct):
    n: i64

    def take(self: InOut[Self]) -> i64:
        self.n += 1
        return self.n


def sub(a: i64, b: i64, c: i64 = 100) -> i64:
    return 100 * a + 10 * b + c


def main():
    c = Counter(0)
    print(sub(b=c.take(), a=c.take()))
    print(sub(c=c.take(), a=c.take(), b=c.take()))
    xs = [0, 0, 0, 0]
    d = Counter(0)
    xs[d.take()] = d.take()
    print(xs)
    names = [\"\", \"\", \"\"]
    e = Counter(0)
    names[e.take()] = f\"v{e.take()}\"
    print(names)
    values = Array.zeros(4)
    g = Counter(0)
    values[g.take()] = f64(g.take())
    print(values)
";

#[test]
fn arguments_and_element_stores_run_left_to_right() {
    let expected = "\
310
453
[0, 0, 1, 0]
['', '', 'v1']
[0. 0. 1. 0.]
";
    prints("evaluation_order", PROGRAM, expected).unwrap();
}

/// `d.get(k, default)` and `d.pop(k, default)` compute `default` whether or not `k` is there,
/// as Python computes every argument before the call (roadmap 1.9.171, issue #840); an owning
/// default that is not used is freed, which the program shows under Valgrind where there is
/// one.
const DEFAULTS: &str = "\
def noisy(n: i64) -> i64:
    print(\"evaluated\", n)
    return n


def label(n: i64) -> str:
    print(\"label\", n)
    return f\"none {n}\"


def main():
    d = {\"a\": 1}
    print(d.get(\"a\", noisy(4)))
    print(d.pop(\"a\", noisy(2)))
    print(d.get(\"a\", noisy(3)))
    names = {\"x\": \"kept\", \"y\": \"gone\"}
    spare = f\"spare {len(names)}\"
    print(names.get(\"x\", spare))
    print(names.pop(\"y\", label(5)))
    print(names.pop(\"z\", label(6)))
";

#[test]
fn dict_defaults_are_always_computed() {
    let directory = super::package("dict_defaults", &[("main.byn", DEFAULTS)]).unwrap();
    let (output, program) = super::baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", super::stderr(&output));
    let there = Command::new("valgrind")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success());
    let mut command = if there {
        let mut command = Command::new("valgrind");
        command.args([
            "--quiet",
            "--error-exitcode=99",
            "--leak-check=full",
            "--errors-for-leak-kinds=definite",
        ]);
        command.arg(&program);
        command
    } else {
        Command::new(&program)
    };
    let ran = command.output().unwrap();
    assert_eq!(super::stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "evaluated 4\n1\nevaluated 2\n1\nevaluated 3\n3\nkept\nlabel 5\ngone\nlabel 6\nnone 6\n"
    );
}

/// A struct's operator that raises, written before an argument that moves `s`, in each form
/// a built-in reads out of order (roadmap 1.9.1177, Neon's issue #1610). Each handler moves `s`
/// again, so a move that ran too early frees it twice.
const OPERATORS: &str = "\
class Boom(Exception):
    pass


class Raiser(Struct):
    value: i64

    def __add__(self, other: Raiser) -> Raises[i64, Boom]:
        raise Boom()

    def __sub__(self, other: Raiser) -> Raises[list[i64], Boom]:
        raise Boom()

    def __neg__(self) -> Raises[i64, Boom]:
        raise Boom()


def fresh() -> str:
    return \"hello_\" + \"world_heap_string\"


def take(s: Owned[str]) -> i64:
    return len(s)


def take_text(s: Owned[str]) -> str:
    return s


def eat(name: str, s: Owned[str]):
    print(name, len(s))


def main():
    r1 = Raiser(1)
    r2 = Raiser(2)
    xs = [1, 2, 3]
    s = fresh()
    try:
        print(r1 + r2, take(s))
    except Boom:
        eat(\"binary\", s)
    s = fresh()
    try:
        print(-r1, take(s))
    except Boom:
        eat(\"unary\", s)
    s = fresh()
    try:
        print((r1 + r2) in [take(s)])
    except Boom:
        eat(\"compare\", s)
    s = fresh()
    try:
        print(xs[r1 + r2 : take(s)])
    except Boom:
        eat(\"slice\", s)
    s = fresh()
    try:
        (r1 - r2).append(take(s))
    except Boom:
        eat(\"receiver\", s)
    s = fresh()
    try:
        print(r1 + r2, sep=take_text(s))
    except Boom:
        eat(\"keyword\", s)
";

#[test]
fn a_raising_struct_operator_runs_before_a_later_move() {
    assert_eq!(
        run_checked("struct_operator_order", OPERATORS).unwrap(),
        "binary 23\nunary 23\ncompare 23\nslice 23\nreceiver 23\nkeyword 23\n"
    );
}

/// A library's subscript that raises, an HDF5 file's, an attribute's or a dataset's, a FITS
/// header's or a `NetCDF` dataset's variables', written before an argument that moves `s`
/// (roadmap 1.9.1178, Neon's issue #1612). Each handler moves `s` again.
const LIBRARIES: &str = "\
import fits
import h5by
from netCDF4 import Dataset


def fresh() -> str:
    return \"hello_\" + \"world_heap_string\"


def take(s: Owned[str]) -> int:
    return len(s)


def take_text(s: Owned[str]) -> str:
    return s


def main() -> Raises[None, OSError | ValueError | KeyError]:
    xs = [1, 2, 3]
    f = h5by.File(\"out.h5\", \"w\")
    f.create_dataset(\"d\", data=Array([1.0, 2.0, 3.0]))
    s = fresh()
    try:
        print(f[\"missing\"], take(s))
    except KeyError:
        print(\"file\", take(s))
    s = fresh()
    try:
        print(\"units\" in f[\"missing\"].attrs, take(s))
    except KeyError:
        print(\"field\", take(s))
    s = fresh()
    try:
        print(xs[f.attrs[\"missing\"] : take(s)])
    except KeyError:
        print(\"attrs\", take(s))
    d = f[\"d\"]
    s = fresh()
    try:
        print(d[999], take(s))
    except IndexError:
        print(\"dataset\", take(s))
    s = fresh()
    try:
        print([f[\"missing\"] for _ in [0]], take(s))
    except KeyError:
        print(\"comprehension\", take(s))
    fits.writeto(\"image.fits\", Array([1.0]), overwrite=True)
    hdr = fits.getheader(\"image.fits\")
    s = fresh()
    try:
        print(xs[hdr[\"MISSING\"] : take(s)])
    except KeyError:
        print(\"header\", take(s))
    ds = Dataset(\"out.nc\", \"w\", format=\"NETCDF3_CLASSIC\")
    s = fresh()
    try:
        print(ds.variables[\"missing\"].name, take_text(s))
    except KeyError:
        print(\"netcdf\", take(s))
";

#[test]
fn a_raising_library_subscript_runs_before_a_later_move() {
    assert_eq!(
        run_checked("library_subscript_order", LIBRARIES).unwrap(),
        "file 23\nfield 23\nattrs 23\ndataset 23\ncomprehension 23\nheader 23\nnetcdf 23\n"
    );
}

/// `append` on an element or a dict entry finds its list before it moves the value: moving
/// `n.name` frees a narrowed `n`, whose `n.idx` or `n.tag` picks the list (roadmap 1.9.1184,
/// Neon's issue #1622). `Node` refers to itself, so a `Node | None` is boxed and the move frees
/// the box.
const APPENDS: &str = "\
class Node(Struct):
    name: str
    idx: i64
    tag: str
    next: Node | None


def fresh() -> Node | None:
    return Node(\"head_\" + \"heap1\", 0, \"t_\" + \"key\", None)


def main():
    xs: list[list[str]] = [[\"init\"]]
    n = fresh()
    if n is not None:
        xs[n.idx].append(n.name)
    print(xs[0][1])
    d: dict[str, list[str]] = {\"t_key\": []}
    m = fresh()
    if m is not None:
        d[m.tag].append(m.name)
    print(d[\"t_key\"][0])
    k = fresh()
    if k is not None:
        xs[k.idx if True else 0].append(k.name)
    print(len(xs[0]))
";

#[test]
fn append_finds_its_list_before_it_moves_the_value() {
    assert_eq!(
        run_checked("append_order", APPENDS).unwrap(),
        "head_heap1\nhead_heap1\n3\n"
    );
}

/// A part of a built-in's arguments that may panic, an index, a key or an integer division,
/// panics before a call written after it runs, as in Python (roadmap 1.9.478, the hunt's issue
/// #1632): it ran the call first, and the program printed `saved step` before it panicked. The
/// program takes its case from the number of its arguments.
const PANICS: &str = r#"import sys


def save(step: i64) -> i64:
    print("saved step", step)
    return step


def main():
    prices = {"a": 1}
    counts = [1, 2, 3]
    zero = len("")
    words = ["a"]
    which = len(sys.argv)
    if which == 1:
        print(prices["b"], save(1))
    if which == 2:
        print(counts[7], save(2))
    if which == 3:
        print(7 // zero, save(3))
    if which == 4:
        print(max(counts[7], save(4)))
    if which == 5:
        print(counts[7] < save(5))
    if which == 6:
        print(counts[counts[7]:save(6)])
    if which == 7:
        print(sum([7 // zero, save(7)]))
    if which == 8:
        total = counts[7] + save(8)
        print(total)
    if which == 9:
        pair = [counts[7], save(9)]
        print(pair)
    if which == 10:
        print("abc".replace(words[7], f"{save(10)}"))
    if which == 11:
        print(Array([float(7 // zero), float(save(11))]))
    if which == 12:
        print(counts[7] == save(12))
    if which == 13:
        print(prices.get(words[7], save(13)))
"#;

#[test]
fn a_part_that_panics_runs_before_a_later_call() {
    let directory = super::package("panics_before_calls", &[("main.byn", PANICS)]).unwrap();
    let (output, executable) = super::baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", super::stderr(&output));
    for (case, report) in REPORTS {
        let ran = Command::new(&executable)
            .args(std::iter::repeat_n("x", case - 1))
            .output()
            .unwrap();
        assert_eq!(String::from_utf8_lossy(&ran.stdout), "", "case {case}");
        assert_eq!(super::panic_report(&ran), report, "case {case}");
    }
}

/// Each case of [`PANICS`] and the panic it reports.
const REPORTS: [(usize, &str); 13] = [
    (
        1,
        "panic: key 'b' is not in the dict\n  --> main.byn:16:15\n",
    ),
    (
        2,
        "panic: index 7 is out of range for dimension 0 of length 3\n  --> main.byn:18:22\n",
    ),
    (3, "panic: integer division by zero\n  --> main.byn:20:15\n"),
    (
        4,
        "panic: index 7 is out of range for dimension 0 of length 3\n  --> main.byn:22:26\n",
    ),
    (
        5,
        "panic: index 7 is out of range for dimension 0 of length 3\n  --> main.byn:24:22\n",
    ),
    (
        6,
        "panic: index 7 is out of range for dimension 0 of length 3\n  --> main.byn:26:29\n",
    ),
    (7, "panic: integer division by zero\n  --> main.byn:28:20\n"),
    (
        8,
        "panic: index 7 is out of range for dimension 0 of length 3\n  --> main.byn:30:24\n",
    ),
    (
        9,
        "panic: index 7 is out of range for dimension 0 of length 3\n  --> main.byn:33:24\n",
    ),
    (
        10,
        "panic: index 7 is out of range for dimension 0 of length 1\n  --> main.byn:36:35\n",
    ),
    (
        11,
        "panic: integer division by zero\n  --> main.byn:38:28\n",
    ),
    (
        12,
        "panic: index 7 is out of range for dimension 0 of length 3\n  --> main.byn:40:22\n",
    ),
    (
        13,
        "panic: index 7 is out of range for dimension 0 of length 1\n  --> main.byn:42:32\n",
    ),
];

/// Builds `program` as the package `name` and runs it in its directory, under Valgrind where
/// there is one, and gives what it printed once it ran clean.
///
/// # Errors
///
/// Any error writing the package, building it or starting the program.
fn run_checked(name: &str, program: &str) -> std::io::Result<String> {
    let directory = super::package(name, &[("main.byn", program)])?;
    let (output, executable) = super::baryon_build(&directory)?;
    assert!(output.status.success(), "{}", super::stderr(&output));
    let there = Command::new("valgrind")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success());
    let mut command = if there {
        let mut command = Command::new("valgrind");
        command.args(["--quiet", "--error-exitcode=99", "--leak-check=full"]);
        command.arg(&executable);
        command
    } else {
        Command::new(&executable)
    };
    let ran = command.current_dir(&directory).output()?;
    assert_eq!(super::stderr(&ran), "");
    assert_eq!(ran.status.code(), Some(0));
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// A FITS header card or an HDF5 attribute written with an assignment computes the value
/// before the key, the name or the path, as Python does and the checker follows (roadmap
/// 1.9.1179, Neon's issue #1613). These stores call a library function, which computed its
/// arguments in source order, key first: a key that moved `s` ran before a value that raised,
/// so the handler freed `s` a second time. The program writes `out.h5` in its directory.
const STORES: &str = r#"import fits
import h5by


class Boom(Exception):
    pass


def take(s: Owned[str]) -> str:
    return s + "_k"


def fail() -> Raises[str, Boom]:
    raise Boom()


def header() -> None:
    hdr = fits.Header([])
    s = "card_" + "heap_payload_12345"
    try:
        hdr[take(s)] = fail()
    except Boom:
        print("card", len(take(s)))
    s = "comment_" + "heap_payload_12345"
    try:
        hdr[take(s)] = (fail(), "comment")
    except Boom:
        print("comment", len(take(s)))


def attributes(f: InOut[h5by.File]) -> Raises[None, OSError | ValueError | KeyError]:
    s = "attr_" + "heap_payload_12345"
    try:
        f.attrs[take(s)] = fail()
    except Boom:
        print("attrs", len(take(s)))
    s = "name_" + "heap_payload_12345"
    try:
        f["grp"].attrs[take(s)] = fail()
    except Boom:
        print("object attrs", len(take(s)))
    s = "grp"
    try:
        f[f"{take(s)}"].attrs["k"] = fail()
    except Boom:
        print("path", len(take(s)))


def main() -> Raises[None, OSError | ValueError | KeyError]:
    header()
    with h5by.File("out.h5", "w") as f:
        f.create_group("grp")
        attributes(f)
"#;

#[test]
fn a_store_computes_its_value_before_its_key() {
    let directory = super::package("store_order", &[("main.byn", STORES)]).unwrap();
    let (output, program) = super::baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", super::stderr(&output));
    let there = Command::new("valgrind")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success());
    let mut command = if there {
        let mut command = Command::new("valgrind");
        command.args([
            "--quiet",
            "--error-exitcode=99",
            "--leak-check=full",
            "--errors-for-leak-kinds=definite",
        ]);
        command.arg(&program);
        command
    } else {
        Command::new(&program)
    };
    let ran = command.current_dir(&directory).output().unwrap();
    assert_eq!(super::stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "card 25\ncomment 28\nattrs 25\nobject attrs 25\npath 5\n"
    );
}

/// A store into an array slice or a row computes its value before its bounds or indices, as
/// Python does (roadmap 1.9.468, issue #1620): the bounds ran first, so a bound that raised
/// left the value uncomputed, and a value that raised followed calls Python never makes.
const VIEWS: &str = "\
class Bad(Exception):
    what: str


def start(k: i64) -> Raises[i64, Bad]:
    print(\"start\")
    if k > 5:
        raise Bad(f\"start {k}\")
    return k


def stop(k: i64) -> i64:
    print(\"stop\")
    return k


def value(v: f64) -> Raises[f64, Bad]:
    print(\"value\")
    if v < 0.0:
        raise Bad(f\"value {v}\")
    return v


def main():
    a = Array.zeros(6)
    g = Array.zeros((2, 3))
    try:
        a[start(1):stop(3)] = value(7.0)
        g[stop(1), :] = value(2.0)
        a[start(9):stop(3)] = value(-1.0)
    except Bad as e:
        print(\"caught\", e.what)
    print(a)
    print(g)
";

#[test]
fn a_view_store_computes_its_value_before_its_bounds() {
    let expected = "\
value
start
stop
value
stop
value
caught value -1.0
[0. 7. 7. 0. 0. 0.]
[[0. 0. 0.]
 [2. 2. 2.]]
";
    prints("view_store_order", VIEWS, expected).unwrap();
}
