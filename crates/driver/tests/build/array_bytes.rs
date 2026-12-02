//! `Array.frombuffer` and `a.tobytes()` (decision 0036 as amended, roadmap 1.14.6), built and
//! run: numbers go to bytes and back unchanged, a view gives only its own elements, and a
//! count or an offset out of range panics.

use super::{baryon_build, package};
use std::io;
use std::process::Command;

/// Builds `program` as the package `name` and runs it, giving its exit status, what it printed
/// and what it wrote to standard error.
fn run(name: &str, program: &str) -> io::Result<(Option<i32>, String, String)> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{output:?}");
    let ran = Command::new(&executable).output()?;
    Ok((
        ran.status.code(),
        String::from_utf8_lossy(&ran.stdout).into_owned(),
        String::from_utf8_lossy(&ran.stderr).into_owned(),
    ))
}

/// Floats, whole numbers, `bool`s and records go to bytes and back; a count and an offset
/// pick a part; views with a step, of either kind of array, give and read only their own
/// elements; a byte read as a `bool` is `True` unless it is 0; a result may replace a value a
/// variable or a field already holds.
#[test]
fn numbers_go_to_bytes_and_back() {
    let program = "\
@layout(\"C\")
class Pair(Struct, Copy):
    left: i32
    flag: bool
    right: f32


class Holder(Struct):
    raw: Array[u8, 1]
    values: Array[f32, 1]


def last(data: Array[u8, 1]) -> f64:
    values = Array.zeros(1)
    for start in range(0, len(data) - 7, 8):
        values = Array.frombuffer(data, f64, count=1, offset=start)
    return values[0] + Array.frombuffer(data[8:24], f64).sum()


def main() -> None:
    values = Array([1.5, -2.25, 3.0e300, 0.0])
    raw = values.tobytes()
    print(len(raw), raw[0], raw[6], raw[7])
    print(Array.frombuffer(raw, f64))
    print(Array.frombuffer(raw, f64, count=2, offset=8))
    whole: Array[i32, 1] = Array.frombuffer(raw, offset=24)
    print(whole)
    print(Array.frombuffer(raw[::2], u16))
    grid = Array.zeros((2, 3), dtype=i16)
    for i in range(2):
        for j in range(3):
            grid[i, j] = i16(10 * i + j)
    print(grid.tobytes())
    print(grid[:, ::2].tobytes())
    print(grid[::-1, :].tobytes())
    print(Array.frombuffer(Array([u8(0), u8(1), u8(7), u8(255)]), bool))
    pairs = Array.frombuffer(Array.fill(24, u8(3)), Pair)
    print(len(pairs), pairs[1].left, pairs[1].flag)
    print(pairs.tobytes())
    empty = Array.frombuffer(raw, f64, count=0, offset=32)
    print(len(empty), len(empty.tobytes()))
    print(last(raw))
    holder = Holder(raw=raw.copy(), values=Array.zeros(2, dtype=f32))
    holder.values = Array.frombuffer(holder.raw, f32)
    holder.raw = holder.values[::2].tobytes()
    print(len(holder.raw), holder.values[1], len(values[1:3].tobytes()))
";
    let (status, printed, errors) = run("array-bytes", program).unwrap();
    assert_eq!(errors, "");
    assert_eq!(status, Some(0));
    assert_eq!(
        printed,
        "32 0 248 63\n\
         [ 1.50e+000 -2.25e+000  3.00e+300  0.00e+000]\n\
         [-2.25e+000  3.00e+300]\n\
         [0 0]\n\
         [    0 63488     0   512    53 20781     0     0]\n\
         [ 0  0  1  0  2  0 10  0 11  0 12  0]\n\
         [ 0  0  2  0 10  0 12  0]\n\
         [10  0 11  0 12  0  0  0  1  0  2  0]\n\
         [False  True  True  True]\n\
         2 50529027 True\n\
         [3 3 3 3 1 3 3 3 3 3 3 3 3 3 3 3 1 3 3 3 3 3 3 3]\n\
         0 0\n\
         3e+300\n\
         16 1.9375 16\n"
    );
}

/// An offset outside the bytes, a count past their end and, with no count, bytes that are not
/// a whole number of elements each panic with a message that names the call.
#[test]
fn a_count_or_an_offset_out_of_range_panics() {
    for (name, arguments, message) in [
        ("past", "offset=33", "offset out of range"),
        ("negative", "offset=-1", "offset out of range"),
        ("many", "count=5", "count out of range"),
        ("late", "count=4, offset=8", "count out of range"),
        (
            "ragged",
            "offset=1",
            "of bytes that are not a whole number of elements",
        ),
    ] {
        let program = format!(
            "def main() -> None:\n    raw = Array.zeros(32, dtype=u8)\n    \
             got = Array.frombuffer(raw, f64, {arguments})\n    print(len(got))\n"
        );
        let (status, printed, errors) = run(&format!("array-bytes-{name}"), &program).unwrap();
        assert_eq!(status, Some(101), "{arguments}");
        assert_eq!(printed, "", "{arguments}");
        assert_eq!(
            errors.lines().next(),
            Some(format!("panic: `Array.frombuffer` {message}").as_str()),
            "{arguments}"
        );
    }
}

/// The example of the reference's "Bytes as numbers" prints what its comments say.
#[test]
fn the_reference_example_prints_what_it_says() {
    let program = "\
def main() -> None:
    readings = Array([1.5, -2.25, 1.0e300])
    raw = readings.tobytes()
    print(len(raw))
    print(Array.frombuffer(raw, f64))
    print(Array.frombuffer(raw, f64, count=1, offset=8))
    halves: Array[u32, 1] = Array.frombuffer(raw, count=2)
    print(halves)
";
    let (status, printed, errors) = run("array-bytes-reference", program).unwrap();
    assert_eq!(errors, "");
    assert_eq!(status, Some(0));
    assert_eq!(
        printed,
        "24\n[ 1.50e+000 -2.25e+000  1.00e+300]\n[-2.25]\n[         0 1073217536]\n"
    );
}
