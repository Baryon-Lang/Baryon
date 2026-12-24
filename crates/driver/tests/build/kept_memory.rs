//! The memory of freed arrays (roadmap 2.51): on Linux with glibc a new array of up to 2.5 MiB
//! gets the pages of one freed before it, and what no array uses goes back to the system.

use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// Prints, for arrays of four sizes, how many new pages 20 passes of a loop asked for once the
/// first pass had filled its own, then the megabytes the program holds after it freed 200
/// arrays of 1.5 MB with a small one left between each two.
const PROGRAM: &str = r#"
def pages() -> Raises[i64, OSError | ValueError]:
    """How many pages Linux has handed this program so far."""
    with open("/proc/self/stat") as file:
        text = file.read()
    return int(text.split(") ")[-1].split(" ")[7])


def held() -> Raises[i64, OSError | ValueError]:
    """How many megabytes of memory this program holds."""
    with open("/proc/self/status") as file:
        text = file.read()
    return int(text.split("VmRSS:")[1].split("kB")[0].strip()) // 1000


def work(side: i64) -> f64:
    """Makes and frees three arrays of `side` by `side` elements."""
    a = Array.ones((side, side))
    b = a + 1.0
    c = Array.zeros((side, side))
    for i in range(side):
        c[i, i] = b[i, i]
    return c[side - 1, side - 1]


def main() -> Raises[None, OSError | ValueError]:
    for side in [110, 160, 250, 300]:
        total = work(side)
        before = pages()
        for _ in range(20):
            total += work(side)
        print(pages() - before)
    small: list[Array[f64, 1]] = []
    large: list[Array[f64, 1]] = []
    for i in range(200):
        large.append(Array.ones(187_500))
        small.append(Array.ones(100))
    large.clear()
    print(held())
    print(len(small))
"#;

/// Filling new pages took two thirds of the time of such a loop, and keeping every page would hold
/// memory other programs need.
#[test]
fn arrays_use_the_memory_of_freed_ones() -> io::Result<()> {
    let directory = package("kept-memory", &[("main.byn", PROGRAM)])?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout);
    let numbers: Vec<u64> = printed.lines().flat_map(str::parse).collect();
    let [pages @ .., held, 200] = numbers.as_slice() else {
        panic!("{printed}");
    };
    // Without the kept memory: about 310, 490, 1,200 and 1,700 pages.
    assert!(pages.iter().all(|&new| new < 250), "{printed}");
    // Without giving memory back: 300 megabytes.
    assert!(*held < 150, "{printed}");
    Ok(())
}
