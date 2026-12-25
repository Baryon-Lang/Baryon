//! What the checker says about arrays and loops on a GPU (roadmap 4.5.2, decisions 0093 and
//! 0099): which uses of a `DeviceArray` stay on the device, what a loop there may hold, and that
//! such a loop can raise. None of it needs a GPU; `build/gpu.rs` runs programs on one.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;
use std::fmt::Write as _;

/// Checks one program with a function per case, whose body is the case's first text and whose
/// parameters are a device array `d`, a host array `a` and a list `names`, and compares the first
/// line of every diagnostic with the cases' second texts, an empty one meaning no error. One
/// program holds them all because each check reads the whole standard library.
fn check_messages(cases: &[(&str, &str)]) {
    let mut program = "import gpu\nfrom gpu import DeviceArray, DeviceError\n".to_owned();
    for (number, (body, _)) in cases.iter().enumerate() {
        let _ = writeln!(
            program,
            "\n\ndef case_{number}(d: InOut[DeviceArray[f64, 1]], a: Array[f64, 1], \
             names: list[str]) -> Raises[None, DeviceError]:"
        );
        for line in body.lines() {
            let _ = writeln!(program, "    {line}");
        }
    }
    let text = rendered(&program);
    let found: Vec<&str> = text
        .split("\n\n")
        .filter_map(|text| text.lines().next())
        .collect();
    let expected: Vec<String> = cases
        .iter()
        .filter(|(_, message)| !message.is_empty())
        .map(|(_, message)| format!("error: {message}"))
        .collect();
    assert_eq!(found, expected, "{text}");
}

/// Checks `text` as `main.byn` and returns every diagnostic, rendered and joined by blank lines.
fn rendered(text: &str) -> String {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", text) {
        return error.to_string();
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// A device array's elements, and any work on the whole of it, are out of the host's reach.
#[test]
fn the_host_cannot_read_a_device_array() {
    let element = "an element of a `DeviceArray` is only in reach of a `prange` loop";
    let shown = "a `DeviceArray` is on a GPU, so it cannot be shown from here";
    check_messages(&[
        ("print(d[0])", element),
        ("d[0] = 1.0", element),
        ("for i in range(len(d)):\n    d[i] = 1.0", element),
        ("for i in simd(range(len(d))):\n    d[i] = 1.0", element),
        (
            "e = d * 2.0",
            "a `DeviceArray` is on a GPU, so `*` cannot read it here",
        ),
        (
            "e = -d",
            "a `DeviceArray` is on a GPU, so `-` cannot read it here",
        ),
        (
            "print(d == d)",
            "a `DeviceArray` is on a GPU, so `==` cannot read it here",
        ),
        (
            "for x in d:\n    print(x)",
            "a `DeviceArray` is on a GPU, so a `for` loop over it cannot read it here",
        ),
        (
            "d[1:] = 0.0",
            "a slice of a `DeviceArray` cannot be assigned to",
        ),
        (
            "case_0(d[1:], a, names)",
            "a slice of a `DeviceArray` cannot be passed as `InOut`",
        ),
        ("e = d[1:]", "a slice of an array cannot be kept"),
        (
            "e = d[slice(1, 3)]",
            "a `slice` value cannot index `DeviceArray[f64, 1]`",
        ),
        (
            "gpu.copy_into(d[1:3], d[:2])",
            "`d[1:3]` is changed by this call and also passed to it",
        ),
        ("print(d[1:])", shown),
        ("print(d)", shown),
        ("text = f'{d}'", shown),
        ("text = str(d)", shown),
        (
            "print(d.sum())",
            "`DeviceArray[f64, 1]` has no method `sum`",
        ),
    ]);
}

/// What a loop on the GPU cannot hold is an error at its place.
#[test]
fn a_loop_on_a_gpu_refuses_what_stays_on_the_host() {
    let cases = [
        ("d[i] = 1.0", ""),
        (
            "d[i] = a[i]",
            "`a` is an array of the host, and this loop runs on a GPU",
        ),
        (
            "d[i] = f64(len(names[i]))",
            "a loop on a GPU cannot use a value of type `str`: text stays on the host",
        ),
        ("print(d[i])", "a loop on a GPU cannot print"),
        (
            "b = Array.zeros(3)\nd[i] = 1.0",
            "a loop on a GPU cannot make an array",
        ),
        (
            "try:\n    d[i] = 1.0\nexcept DeviceError:\n    pass",
            "a loop on a GPU cannot catch errors",
        ),
        (
            "b = len(d[0:2])",
            "a loop on a GPU cannot take a slice of a `DeviceArray`",
        ),
        (
            "d[0] = 1.0",
            "iterations of this parallel loop may write the same element of `d`",
        ),
    ];
    let bodies: Vec<String> = cases
        .iter()
        .map(|(body, _)| {
            format!(
                "for i in prange(len(d)):\n    {}",
                body.replace('\n', "\n    ")
            )
        })
        .collect();
    let mut all: Vec<(&str, &str)> = bodies
        .iter()
        .zip(&cases)
        .map(|(body, &(_, message))| (body.as_str(), message))
        .collect();
    all.push((
        "for i in prange(len(d), accumulate=d):\n    d[i] += 1.0",
        "`accumulate=` is not built for a loop on a GPU",
    ));
    check_messages(&all);
}

/// The error for a host array in a loop on the GPU, in full: both places, and what to write.
#[test]
fn a_host_array_in_a_device_loop_is_explained() {
    let program = "\
import gpu
from gpu import DeviceArray, DeviceError


def f(d: InOut[DeviceArray[f64, 1]], a: Array[f64, 1]) -> Raises[None, DeviceError]:
    for i in prange(len(d)):
        d[i] = a[i]
";
    assert_eq!(
        rendered(program),
        "\
error: `a` is an array of the host, and this loop runs on a GPU
 --> main.byn:7:16
  |
7 |         d[i] = a[i]
  |                ^ not on the GPU
 ::: main.byn:7:9
  |
7 |         d[i] = a[i]
  |         - `d` is on a GPU, so the loop runs there
  = note: copy it before the loop with `gpu.to_device(a)`, and use the copy here"
    );
}

/// An array with a unit stays on the host as a plain one does, and the errors say to copy its
/// numbers and give them the unit in the loop.
#[test]
fn an_array_with_a_unit_is_copied_as_its_numbers() {
    let program = "\
import gpu
from astrobaryon import units as u
from gpu import DeviceArray, DeviceError


def f(d: InOut[DeviceArray[f64, 1]], a: Quantity[Array[f64, 1], u.km]) -> Raises[None, DeviceError]:
    for i in prange(len(d)):
        d[i] = a[i].value
    b = gpu.to_device(a)
";
    assert_eq!(
        rendered(program),
        "\
error: `a` is an array of the host, and this loop runs on a GPU
 --> main.byn:8:16
  |
8 |         d[i] = a[i].value
  |                ^ not on the GPU
 ::: main.byn:8:9
  |
8 |         d[i] = a[i].value
  |         - `d` is on a GPU, so the loop runs there
  = note: copy its numbers before the loop with `gpu.to_device(a.value)`, and give each \
         one its unit here, `d[i] * u.km`

error: `gpu.to_device` takes an `Array`, found `Quantity[Array[f64, 1], km]`
 --> main.byn:9:23
  |
9 |     b = gpu.to_device(a)
  |                       ^ not an `Array`
  = note: copy its numbers, `gpu.to_device(a.value)`, and give each one \
         its unit in the loop, `d[i] * u.km`"
    );
}

/// A loop over device arrays can raise `DeviceError`, so its function says so or catches it.
#[test]
fn a_device_loop_can_raise() {
    let program = "\
import gpu
from gpu import DeviceArray, DeviceError


def quiet(d: InOut[DeviceArray[f64, 1]]) -> None:
    for i in prange(len(d)):
        d[i] = 1.0


def caught(d: InOut[DeviceArray[f64, 1]]) -> None:
    try:
        for i in prange(len(d)):
            d[i] = 1.0
    except DeviceError as error:
        print(error.message)
";
    assert_eq!(
        rendered(program),
        "\
error: this loop runs on a GPU, so it can fail with `DeviceError`, which is not handled here
 --> main.byn:6:14
  |
6 |     for i in prange(len(d)):
  |              ^^^^^^^^^^^^^^ can fail with `DeviceError`
  = note: catch it with `try:` and `except DeviceError:`, or let it pass on by \
         declaring `-> Raises[None, DeviceError]`"
    );
}

/// The calls of the `gpu` module take what they say, and nothing else.
#[test]
fn the_calls_check_their_arguments() {
    check_messages(&[
        (
            "x = gpu.to_device(['a'])",
            "`gpu.to_device` takes an `Array`, found `list[str]`",
        ),
        (
            "x = gpu.zeros(3, dtype=str)",
            "a `DeviceArray` cannot hold `str`: text stays on the host",
        ),
        (
            "x = gpu.zeros()",
            "`gpu.zeros` takes `shape`, `dtype=`, `device=`",
        ),
        (
            "x = gpu.zeros(3, device='card')",
            "expected `Device`, found `str`",
        ),
        ("x = gpu.nothing(3)", "`gpu.nothing` is not in Baryon yet"),
        (
            "b = a.copy()\ngpu.copy_into(b, a)",
            "neither array of this `gpu.copy_into` is on a GPU",
        ),
        (
            "gpu.copy_into(a, d)",
            "`a` is a read-only parameter, so it cannot be changed",
        ),
        (
            "gpu.copy_into(d, d)",
            "`d` is changed by this call and also passed to it",
        ),
    ]);
}

/// The types the calls give: written annotations that say otherwise are errors.
#[test]
fn the_calls_give_these_types() {
    check_messages(&[
        (
            "\
one: DeviceArray[f64, 1] = gpu.to_device(a)
two: DeviceArray[i32, 2] = gpu.zeros((3, 4), dtype=i32)
like: DeviceArray[i32, 2] = gpu.zeros_like(two)
back: Array[i32, 2] = two.to_host()
again: DeviceArray[f64, 1] = d.copy()
rows, columns = two.shape
count: i64 = rows + columns + two.size + len(two)
name: str = gpu.device().name",
            "",
        ),
        (
            "x: DeviceArray[f32, 1] = gpu.to_device(a)",
            "expected `DeviceArray[f32, 1]`, found `DeviceArray[f64, 1]`",
        ),
    ]);
}

/// `d[i]` of a table on a GPU is no view of its row, as it is on the host (decision 0074): a loop
/// there takes no slice, so every index is written (roadmap 1.14.39).
#[test]
fn a_device_array_needs_every_index() {
    let program = "\
from gpu import DeviceArray, DeviceError


def clear(d: InOut[DeviceArray[f64, 2]]) -> Raises[None, DeviceError]:
    for i in prange(d.shape[0]):
        d[i] = 0.0
";
    assert_eq!(
        rendered(program),
        "error: `DeviceArray[f64, 2]` takes 2 indices, found 1
 --> main.byn:6:9
  |
6 |         d[i] = 0.0
  |         ^^^^ one index per dimension
  = note: a loop on a GPU reads and writes one element at a time: write all 2 indices"
    );
}

/// The library's own operations on the bits of a float stay out of a program's reach, as decision
/// 0103 promises, and so does the file that uses them.
#[test]
fn a_program_cannot_use_the_internal_maths_operations() {
    let text = rendered(
        "from gpu_math import exp\n\n\ndef main() -> None:\n    x = 1.0\n    print(x._bits())\n",
    );
    assert!(text.contains("no module named `gpu_math`"), "{text}");
    assert!(text.contains("`f64` has no method `_bits`"), "{text}");
}
