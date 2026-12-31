//! Loops that make arrays of `bool`, which a release build computes several elements at a time:
//! that `clang` does so, which loops read their masks as bytes, and that every length, stride and
//! order gives the same as a debug build, which takes one element after the other (roadmap 2.75).

use super::{BARYON, build_runtime, package, stderr};
use std::io;
use std::process::Command;

/// A program with the function `step`, whose loop over `i` holds `body`.
///
/// The function has the masks `r`, which it may change, `p` and `q`, and arrays of three types of
/// number.
fn step(body: &str) -> String {
    format!(
        "def step(\n    r: InOut[Array[bool, 1]],\n    p: Array[bool, 1],\n    \
         q: Array[bool, 1],\n    x: Array[f64, 1],\n    b: Array[u8, 1],\n    \
         k: Array[i64, 1],\n) -> int:\n    count = 0\n    for i in range(r.shape[0]):\n        \
         {body}\n    return count\n\n\n\
         def main() -> None:\n    r = Array.zeros(9, bool)\n    p = r.copy()\n    \
         x = Array.zeros(9, f64)\n    b = Array.zeros(9, u8)\n    k = Array.zeros(9, i64)\n    \
         count = step(r, p, p, x, b, k)\n    print(count, r[1])\n"
    )
}

/// A loop that stores into a mask loads and stores bytes. One that only reads masks keeps the
/// `i1`, and so does one that compares integers of 64 bits, which SSE2 cannot do two at a time.
#[test]
fn only_loops_that_make_a_mask_use_bytes() {
    for (body, bytes) in [
        ("r[i] = p[i] and q[i]", true),
        ("r[i] = p[i]", true),
        ("r[i] = x[i] > 0.5", true),
        ("r[i] = b[i] == u8(3)", true),
        ("count += int(p[i])", false),
        ("if p[i]:\n            count += 1", false),
        ("r[i] = k[i] > 3", false),
        ("r[i] = (k[i] & 4) != 0", false),
    ] {
        let mut session = driver::Session::new();
        session.add_file("main.byn", step(body)).unwrap();
        let module = session.compile(None, driver::Profile::Release).unwrap();
        let after = module.split_once("@main.step(").map_or("", |(_, it)| it);
        let text = after.split_once("\n}").map_or("", |(function, _)| function);
        assert!(!text.is_empty(), "{module}");
        assert_eq!(text.contains("store i8 "), bytes, "{body}\n{text}");
    }
}

/// A loop that marks each row by what an inner loop counts in it leaves the inner loop its `i1`s:
/// bytes would make the count take more than twice as long.
#[test]
fn a_loop_around_another_one_uses_no_bytes() {
    let program = "\
def step(r: InOut[Array[bool, 1]], p: Array[bool, 2]) -> None:
    for i in range(r.shape[0]):
        count = 0
        for j in range(p.shape[1]):
            count += int(p[i, j])
        r[i] = count > 3


def main() -> None:
    r = Array.zeros(9, bool)
    step(r, Array.zeros((9, 9), bool))
    print(r[1])
";
    let mut session = driver::Session::new();
    session.add_file("main.byn", program).unwrap();
    let module = session.compile(None, driver::Profile::Release).unwrap();
    let after = module.split_once("@main.step(").map_or("", |(_, it)| it);
    let text = after.split_once("\n}").map_or("", |(function, _)| function);
    assert!(text.contains("store i1 "), "{module}");
    assert!(!text.contains("i8 "), "{text}");
}

/// `clang` computes sixteen elements at once of the masks made from masks and from bytes, and two
/// of one made from `f64`s.
#[test]
fn clang_computes_many_elements_at_a_time() -> io::Result<()> {
    for (name, body, vector) in [
        ("both", "r[i] = p[i] & q[i]", "<16 x i8>"),
        ("bytes", "r[i] = b[i] > u8(3)", "<16 x i8>"),
        ("numbers", "r[i] = x[i] > 0.5", "<2 x double>"),
    ] {
        let program = format!(
            "def step(\n    r: InOut[Array[bool, 1]],\n    p: Array[bool, 1],\n    \
             q: Array[bool, 1],\n    x: Array[f64, 1],\n    b: Array[u8, 1],\n) -> None:\n    \
             for i in range(r.shape[0]):\n        {body}\n\n\n\
             def main() -> None:\n    r = Array.zeros(99, bool)\n    p = r.copy()\n    \
             step(r, p, p, Array.zeros(99, f64), Array.zeros(99, u8))\n    print(r[1])\n"
        );
        let mut session = driver::Session::new();
        session.add_file("main.byn", &program).unwrap();
        let module = session.compile(None, driver::Profile::Release).unwrap();
        let directory = package(&format!("flags-{name}"), &[("module.ll", &module)])?;
        let output = Command::new("clang")
            .args(["-O2", "-Wno-override-module", "-S", "-emit-llvm", "-o", "-"])
            .arg(directory.join("package/module.ll"))
            .output()?;
        assert!(output.status.success(), "{}", stderr(&output));
        let code = String::from_utf8_lossy(&output.stdout);
        assert!(code.contains(vector), "{body}\n{code}");
    }
    Ok(())
}

/// Masks made in each way, of lengths about a register's, from parts that skip or turn round
/// elements, and in place.
const MASKS: &str = r#""""Masks made in loops, of many lengths and strides."""


def both(r: InOut[Array[bool, 1]], p: Array[bool, 1], q: Array[bool, 1]) -> None:
    """Whether each element of `p` and `q` is true, or neither is at an odd place."""
    for i in range(r.shape[0]):
        r[i] = (p[i] and q[i]) or (i % 2 == 1 and not p[i])


def spread(r: InOut[Array[bool, 1]]) -> None:
    """Marks each element after a marked one, which the next one sees."""
    for i in range(1, r.shape[0]):
        r[i] = r[i] or r[i - 1]


def shown(mask: Array[bool, 1]) -> str:
    """The mask as zeros and ones."""
    return "".join("1" if flag else "0" for flag in mask)


def main() -> None:
    for n in [0, 1, 2, 7, 15, 16, 17, 33, 70]:
        x = Array([f64((7 * i + 3) % 11) for i in range(n)])
        k = Array([(5 * i + 1) % 9 for i in range(n)])
        b = Array([u8((13 * i) % 251) for i in range(n)])
        p = x > 4.0
        q = b < u8(120)
        r = Array.zeros(n, bool)
        both(r, p, q)
        print(n, shown(r), shown(p & ~q), shown(p | q), shown(p != q), shown(k == 3))
        both(r[::-1], p, q[::-1])
        both(r[::2], p[: (n + 1) // 2], q[::2])
        print(shown(r), r.sum(), r.any(), r.all(), x[r].sum())
        r[n // 2:] = p[n // 2:]
        spread(r[n // 3:])
        print(shown(r), shown(r.copy()), shown((b >= u8(9)) & (x == 3.0)))
"#;

/// Those masks are the same in both builds.
#[test]
fn masks_are_the_same_in_both_builds() -> io::Result<()> {
    build_runtime();
    let directory = package("flag-loops", &[("main.byn", MASKS)])?;
    let mut printed = Vec::new();
    for (mode, name) in [(&[][..], "debug"), (&["--release"][..], "release")] {
        let executable = directory.join(name);
        let output = Command::new(BARYON)
            .arg("build")
            .args(mode)
            .arg(directory.join("package"))
            .arg(&executable)
            .output()?;
        assert!(output.status.success(), "{}", stderr(&output));
        let ran = Command::new(&executable).output()?;
        assert!(ran.status.success(), "{}", stderr(&ran));
        printed.push(String::from_utf8_lossy(&ran.stdout).into_owned());
    }
    assert_eq!(printed[0], printed[1]);
    assert_eq!(printed[0].lines().count(), 27, "{}", printed[0]);
    // Seven elements: x is 3 10 6 2 9 5 1, b is 0 13 26 39 52 65 78, k is 1 6 2 7 3 8 4.
    assert!(
        printed[0].contains("\n7 0111110 0000000 1111111 1001001 0000100\n"),
        "{}",
        printed[0]
    );
    Ok(())
}
