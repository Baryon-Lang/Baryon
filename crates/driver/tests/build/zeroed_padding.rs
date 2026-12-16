//! Struct padding in a new array is zero (roadmap 1.9.856, Neon's issue #1309): `a.tobytes()`
//! and `a.tofile(path)` give every byte of every element, and the bytes alignment leaves between
//! a struct's fields, which no store sets, come out as 0, as in a new `NumPy` structured array.
//! Before, they carried whatever memory held, and Valgrind reported the program branching on
//! them and writing them to a file.
use super::{BARYON, baryon_build, package, stderr};
use std::process::Command;

/// Padding inside a struct, after its last field, inside a field and inside a `Fixed` array's
/// elements, through `tobytes`, `tofile` of a whole array and of a view with a step, in a
/// debug and a `--release` build. A whole-struct store leaves its padding undefined in LLVM, so
/// an optimized build let it clobber the zeros (roadmap 1.9.1037, Neon's issue #1434); each
/// store of a padded value now sets its padding to zero again. Under Valgrind, where there is
/// one, no byte written or tested is uninitialised.
#[test]
fn padding_is_written_as_zeros() {
    runs_clean("zeroed-padding", PROGRAM, PRINTED).unwrap();
}

/// Padding stays zero through every other whole-value store (Neon's issues #1544, #1546,
/// #1548 and #1549, roadmap 1.9.1126, 1.9.1128, 1.9.1130 and 1.9.1131): a generic copy of an
/// array, `pop` into an array element directly and through an `InOut` parameter, a `T | None`
/// and a tuple holding padded values, a parameter stored in its slot on entry, owned and
/// copied, a list display and `append`, a boxed `T | None`, a union member and a `dict`
/// value removed. Each count is the non-zero bytes the fields alone hold. Before, Valgrind
/// reported uninitialised bytes in both builds and the debug build printed larger counts.
#[test]
fn padding_is_zero_after_every_store() {
    runs_clean("zeroed-padding-stores", STORES, STORED).unwrap();
}

/// Builds `program` in debug and `--release`, runs each under Valgrind where there is one,
/// and checks it prints `printed` with no error.
///
/// # Errors
///
/// Returns the error of writing the package or of starting a build or a run.
fn runs_clean(name: &str, program: &str, printed: &str) -> std::io::Result<()> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, debug) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let release = directory.join("release");
    let output = Command::new(BARYON)
        .arg("build")
        .arg("--release")
        .arg(directory.join("package"))
        .arg(&release)
        .output()?;
    assert!(output.status.success(), "{}", stderr(&output));
    let there = Command::new("valgrind")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success());
    for executable in [debug, release] {
        let ran = if there {
            Command::new("valgrind")
                .args(["--quiet", "--error-exitcode=99"])
                .arg(&executable)
                .current_dir(&directory)
                .output()?
        } else {
            Command::new(&executable).current_dir(&directory).output()?
        };
        assert_eq!(stderr(&ran), "");
        assert_eq!(ran.status.code(), Some(0));
        assert_eq!(String::from_utf8_lossy(&ran.stdout), printed);
    }
    Ok(())
}

/// The program of [`padding_is_written_as_zeros`].
const PROGRAM: &str = r#"
class Padded(Struct, Copy):
    tag: u8
    val: i64


class Tail(Struct, Copy):
    val: i64
    tag: u8


Pair = Fixed[Tail, (2,)]


class Outer(Struct, Copy):
    inner: Padded
    flag: bool
    pair: Pair


def main() -> Raises[None, OSError]:
    arr = Array.fill(3, Padded(u8(7), 42))
    bs = arr.tobytes()
    print(bs[:16])
    if bs[1] != u8(0):
        print("nonzero")
    else:
        print("zero")
    t = Array.fill(2, Tail(5, u8(1)))
    print(t.tobytes()[8:16])
    o = Array.fill(2, Outer(Padded(u8(1), 2), True, Pair(Tail(3, u8(4)), Tail(5, u8(6)))))
    ob = o.tobytes()
    print(len(ob), ob.sum())
    arr[::2].tofile("view.bin")
    arr.tofile("out.bin")
    o.tofile("o.bin")
    back = Array.fromfile("out.bin", u8)
    print(back[:16], back.sum())
    print(Array.fromfile("view.bin", u8).sum(), Array.fromfile("o.bin", u8).sum())
    arr[1] = Padded(u8(9), 10)
    print(arr.tobytes().sum())
"#;

/// What [`PROGRAM`] prints: every padding byte is 0, so each sum is the fields' bytes alone.
const PRINTED: &str = "\
[ 7  0  0  0  0  0  0  0 42  0  0  0  0  0  0  0]
zero
[1 0 0 0 0 0 0 0]
112 44
[ 7  0  0  0  0  0  0  0 42  0  0  0  0  0  0  0] 147
98 44
117
";

/// The program of [`padding_is_zero_after_every_store`].
const STORES: &str = r#"
@layout("C")
class Padded(Struct, Copy):
    tag: u8
    val: i64


Pair = Fixed[Padded, (2,)]


class Node(Struct):
    p: Pair
    next: Node | None


class WrapOwned(Struct):
    p: Pair
    name: str


class OtherOwned(Struct):
    name: str


def count_nonzero(raw: Array[u8, 1]) -> i64:
    total: i64 = 0
    for i in range(len(raw)):
        if raw[i] != 0:
            total += 1
    return total


def dup[T](x: T) -> T:
    return x.copy()


def pop_into(out: InOut[Padded], xs: InOut[list[Padded]]) -> None:
    out = xs.pop()


def take_owned(p: Owned[Pair]) -> i64:
    return count_nonzero(p[:].tobytes())


def take_copied(
    a1: i64, a2: i64, a3: i64, a4: i64, a5: i64, a6: i64, a7: i64, a8: i64, a9: i64, f: Pair
) -> i64:
    f[0].tag = 1
    return count_nonzero(f[:].tobytes())


def check_union(u: WrapOwned | OtherOwned) -> i64:
    match u:
        case WrapOwned() as w:
            return count_nonzero(w.p[:].tobytes())
        case OtherOwned():
            return 0


def main() -> None:
    a = Array([Padded(u8(1), 42), Padded(u8(0), 7)])
    print("copy:", count_nonzero(dup(a).tobytes()))
    arr = Array.fill(2, Padded(u8(1), 10))
    xs: list[Padded] = [Padded(u8(7), 42)]
    arr[0] = xs.pop()
    ys: list[Padded] = [Padded(u8(7), 42)]
    pop_into(arr[1], ys)
    print("pop:", count_nonzero(arr.tobytes()))
    u: Pair | None = Pair.fill(Padded(u8(7), 9))
    if u is not None:
        print("optional:", count_nonzero(u[:].tobytes()))
    t = (Pair.fill(Padded(u8(7), 9)), 1)
    print("tuple:", count_nonzero(t[0][:].tobytes()))
    print("owned:", take_owned(Pair.fill(Padded(u8(7), 9))))
    print("copied:", take_copied(0, 0, 0, 0, 0, 0, 0, 0, 0, Pair.fill(Padded(u8(7), 9))))
    zs = [Pair.fill(Padded(u8(7), 9))]
    print("display:", count_nonzero(zs[0][:].tobytes()))
    ws: list[Pair] = []
    ws.append(Pair.fill(Padded(u8(7), 9)))
    print("append:", count_nonzero(ws[0][:].tobytes()))
    n = Node(Pair.fill(Padded(u8(7), 9)), Node(Pair.fill(Padded(u8(7), 9)), None))
    following = n.next
    if following is not None:
        print("boxed:", count_nonzero(following.p[:].tobytes()))
    v: WrapOwned | OtherOwned = WrapOwned(Pair.fill(Padded(u8(7), 9)), f"hi_{1}")
    print("union:", check_union(v))
    d: dict[i64, Pair] = {1: Pair.fill(Padded(u8(7), 9))}
    removed = Array.fill(1, Pair.fill(Padded(u8(0), 0)))
    removed[0] = d.pop(1)
    print("dict:", count_nonzero(removed.tobytes()))
"#;

/// What [`STORES`] prints: four non-zero field bytes in each padded pair, three in the copy.
const STORED: &str = "\
copy: 3
pop: 4
optional: 4
tuple: 4
owned: 4
copied: 4
display: 4
append: 4
boxed: 4
union: 4
dict: 4
";
