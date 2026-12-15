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
    let directory = package("zeroed-padding", &[("main.byn", PROGRAM)]).unwrap();
    let (output, debug) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let release = directory.join("release");
    let output = Command::new(BARYON)
        .arg("build")
        .arg("--release")
        .arg(directory.join("package"))
        .arg(&release)
        .output()
        .unwrap();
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
                .output()
                .unwrap()
        } else {
            Command::new(&executable)
                .current_dir(&directory)
                .output()
                .unwrap()
        };
        assert_eq!(stderr(&ran), "");
        assert_eq!(ran.status.code(), Some(0));
        assert_eq!(String::from_utf8_lossy(&ran.stdout), PRINTED);
    }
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
