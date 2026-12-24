//! `Fixed` arrays of thousands of numbers (issue #2708, roadmap 1.9.2167). The compiler keeps a
//! value of more than 256 numbers in memory and a smaller one in registers, since `clang` took
//! minutes to take a long one apart. Both ways give the same program.

use super::{BARYON, build_runtime, package, stderr};
use std::io;
use std::process::Command;

/// Uses values that hold a `Fixed` array of `NN` numbers in the ways a program can: as a
/// parameter that is read or changed, a returned value, an error, an optional, a union, a tuple
/// and a struct; in a list, a dict and a `prange` loop; copied, moved, replaced and dropped.
const PROGRAM: &str = r#"class Grid(Struct):
    a: Fixed[f64, (NN,)]
    n: int
    name: str

    def total(self) -> f64:
        s = 0.0
        for i in range(NN):
            s += self.a[i]
        return s


class Lone(Struct, Copy):
    b: bool
    a: Fixed[i32, (NN,)]


class Bad(Exception):
    a: Fixed[f64, (NN,)]
    why: str


def made(x: f64) -> Fixed[f64, (NN,)]:
    v = Fixed[f64, (NN,)].zeros()
    v[1] = x
    return v


def twice(v: Fixed[f64, (NN,)]) -> Fixed[f64, (NN,)]:
    w = v
    for i in range(NN):
        w[i] = 2.0 * w[i]
    return w


def changed(mut_v: InOut[Fixed[f64, (NN,)]], x: f64):
    mut_v[2] = x


def risky(x: f64) -> Raises[Fixed[f64, (NN,)], ValueError]:
    if x < 0.0:
        raise ValueError("negative")
    return made(x)


def worse(x: f64) -> Raises[Grid, Bad | ValueError]:
    if x < 0.0:
        raise Bad(made(x), "bad")
    if x > 100.0:
        raise ValueError("far")
    return Grid(risky(x), 3, f"grid {x}")


def maybe(x: f64) -> Fixed[f64, (NN,)] | None:
    if x < 0.0:
        return None
    return made(x)


class Word(Struct):
    text: str


def either(x: f64) -> Lone | Grid | Word:
    if x < 0.0:
        return Word("negative")
    if x > 100.0:
        z = Fixed[i32, (NN,)].zeros()
        z[NN - 1] = 7
        return Lone(True, z)
    return Grid(made(x), 4, "union")


def pair(x: f64) -> tuple[Fixed[f64, (NN,)], str, Fixed[f64, (NN,)]]:
    return made(x), f"p{x}", made(x + 1.0)


def main():
    v = made(3.0)
    w = twice(v)
    changed(w, 9.0)
    print(v[1], v[2], w[1], w[2], w[NN - 1])
    w = twice(w)
    v = v
    print(w[1], w[2])
    for x in [1.0, -1.0, 101.0]:
        try:
            g = worse(x)
            print(g.a[1], g.n, g.name, g.total())
            h = g.copy()
            h.a[1] = 50.0
            print(g.a[1], h.a[1], h.name)
        except Bad as e:
            print("bad", e.a[1], e.why)
        except ValueError as e:
            print("value", e.message)
        m = maybe(x)
        if m is not None:
            print("some", m[1])
        else:
            print("none")
        match either(x):
            case Word(text=word):
                print(word)
            case Lone(a=cells):
                print(cells[NN - 1])
            case Grid(a=f, name=q):
                print(f[1], q)
    a, s, b = pair(4.0)
    print(a[1], s, b[1])
    vs = [v, w, made(5.0)]
    for k in range(20):
        vs.append(vs[k])
        vs.append(made(f64(k)))
    print(len(vs), vs[3][1], vs[4][1], vs[22][1], vs[42][1])
    last = vs.pop()
    print(last[1], len(vs))
    vs[0] = vs[42 - 1]
    ws = vs.copy()
    ws[0][1] = -8.0
    print(vs[0][1], ws[0][1])
    gs = [Grid(made(1.0), 1, "one")]
    for k in range(9):
        gs.append(gs[k].copy())
        gs[k].a[1] = f64(k) + 0.5
        gs[k + 1].name = gs[k].name + "+"
    hs = gs.copy()
    hs[3].name = "x"
    print([g.a[1] for g in gs], gs[9].name, hs[3].name)
    d: dict[str, Fixed[f64, (NN,)]] = {}
    for k in range(12):
        d[f"k{k}"] = made(f64(k))
    d["k3"][1] += 10.0
    e = d.pop("k3")
    print(e[1], len(d), d["k4"][1], d.get("k5", v)[1], "k3" in d)
    ls = [Lone(k % 2 == 0, Fixed[i32, (NN,)].zeros()) for k in range(3)]
    ls[2].a[4] = 6
    l = ls[2]
    l.a[4] += 1
    print(ls[2].a[4], l.a[4], l.b)
    total = 0.0
    tallies = Fixed[f64, (NN,)].zeros()
    out = Array.zeros(64)
    for i in prange(64):
        z = made(f64(i))
        z[2] = v[1] + w[1]
        out[i] = twice(z)[1] + z[2]
        total += z[1]
    print(out[0], out[63], total, tallies[0])
    t = (v, 1, "t")
    u = t[0]
    u[1] = 77.0
    print(t[0][1], u[1], t[2])
    o: Fixed[f64, (NN,)] | None = v
    if o is not None:
        o[1] = 8.0
        print(o[1], v[1])
    o = None
    print(o is None)
    big = Fixed[f64, (NN,)].zeros() + 1.0
    print(big[0], (big * 2.0 + v)[1])
"#;

/// What [`PROGRAM`] prints, whatever the length.
const PRINTED: &str = "\
3.0 0.0 6.0 9.0 0.0
12.0 18.0
1.0 3 grid 1.0 1.0
1.0 50.0 grid 1.0
some 1.0
1.0 union
bad -1.0 bad
none
negative
value far
some 101.0
7
4.0 p4.0 5.0
43 3.0 0.0 9.0 19.0
19.0 42
2.0 -8.0
[0.5, 1.5, 2.5, 3.5, 4.5, 5.5, 6.5, 7.5, 8.5, 1.0] one+++++++++ x
13.0 11 4.0 5.0 False
6 7 True
15.0 141.0 2016.0 0.0
3.0 77.0 t
8.0 3.0
True
1.0 5.0
";

/// Prints values that hold a `Fixed` array, whole.
const SHOWN: &str = "\
class Row(Struct, Copy):
    name: int
    cells: Fixed[int, (300,)]


class Other(Struct):
    n: int


def chosen(x: int) -> Row | Other:
    cells = Fixed[int, (300,)].zeros()
    cells[0] = x
    return Row(x, cells) if x > 0 else Other(x)


def main():
    cells = Fixed[int, (300,)].zeros()
    cells[299] = 5
    maybe: Row | None = Row(1, cells)
    print(cells)
    print((cells, 2), [cells])
    print(maybe, chosen(3), chosen(0))
    maybe = None
    print(maybe)
";

/// What `baryon` builds `program` to print, in a debug or a release build.
///
/// # Errors
///
/// Fails when a file cannot be written or a program cannot be started.
fn printed(name: &str, program: &str, release: bool) -> io::Result<String> {
    build_runtime();
    let directory = package(name, &[("main.byn", program)])?;
    let executable = directory.join("program");
    let built = Command::new(BARYON)
        .arg("build")
        .args(release.then_some("--release"))
        .arg(directory.join("package"))
        .arg(&executable)
        .output()?;
    assert!(built.status.success(), "{}", stderr(&built));
    let output = Command::new(&executable).output()?;
    assert!(output.status.success(), "{}", stderr(&output));
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// The program prints the same with the longest array kept in registers, the shortest kept in
/// memory, and one whose build took minutes.
#[test]
fn a_fixed_array_of_any_length_gives_the_same_program() {
    for (length, release) in [
        ("256", false),
        ("257", false),
        ("257", true),
        ("8000", false),
        ("8000", true),
    ] {
        let program = PROGRAM.replace("NN", length);
        let name = format!("large_fixed_{length}_{release}");
        let output = printed(&name, &program, release).unwrap();
        assert_eq!(output, PRINTED, "{length} numbers, release: {release}");
    }
}

/// What `print` writes for an array of 300 zeros but for its `first` and its `last` element, 37 to
/// a line.
fn cells(first: u8, last: u8) -> String {
    let zeros = vec!["0"; 298].join(" ");
    let numbers = format!("{first} {zeros} {last}");
    let numbers: Vec<&str> = numbers.split(' ').collect();
    let lines: Vec<String> = numbers.chunks(37).map(|line| line.join(" ")).collect();
    format!("[{}]", lines.join("\n "))
}

/// `print` writes a long array, and each kind of value that holds one, as it writes a short one.
#[test]
fn values_that_hold_a_long_fixed_array_print() {
    let (one, three) = (cells(0, 5), cells(3, 0));
    let expected = format!(
        "{one}\n({one}, 2) [{one}]\n\
         Row(name=1, cells={one}) Row(name=3, cells={three}) Other(n=0)\nNone\n"
    );
    assert_eq!(
        printed("large_fixed_shown", SHOWN, false).unwrap(),
        expected
    );
}

/// `copy()` of a `Fixed` array gives an array of its own, from a variable, a field, an element of
/// a list or an array, and a value just computed, whether it is kept in registers or in memory.
#[test]
fn copies_of_a_fixed_array_are_its_own() {
    let program = "\
class Body(Struct):
    at: Fixed[f64, (NN,)]


def main():
    a = Fixed[f64, (NN,)].zeros()
    b = a.copy()
    b[1] = 3.0
    body = Body(b.copy())
    c = body.at.copy()
    c[1] = 4.0
    rows = [a, b]
    d = rows[1].copy()
    d[1] = 5.0
    grid = Array.zeros(2, Fixed[f64, (NN,)])
    e = grid[1].copy()
    e[1] = 6.0
    print(a[1], b[1], body.at[1], c[1], rows[1][1], d[1], grid[1][1], e[1], (a + b).copy()[1])
";
    for (length, release) in [("3", false), ("3", true), ("300", false), ("300", true)] {
        let name = format!("copied_fixed_{length}_{release}");
        let output = printed(&name, &program.replace("NN", length), release).unwrap();
        assert_eq!(
            output, "0.0 3.0 3.0 4.0 3.0 5.0 0.0 6.0 3.0\n",
            "{length} numbers, release: {release}"
        );
    }
}
