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
