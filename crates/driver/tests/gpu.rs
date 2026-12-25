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

/// Checks one program with a function per case, as [`check_messages`] does, whose parameters are a
/// device array `q` and a host array `h` in kilometres, and a device array `d` of plain numbers.
fn check_unit_messages(cases: &[(&str, String)]) {
    let mut program = "import gpu
from astrobaryon import units as u
from gpu import DeviceArray, DeviceError


def metres(d: Quantity[DeviceArray[f64, 1], u.m]) -> None:
    print(len(d))
"
    .to_owned();
    for (number, (body, _)) in cases.iter().enumerate() {
        let _ = write!(
            program,
            "

def case_{number}(
    q: InOut[Quantity[DeviceArray[f64, 1], u.km]], h: Quantity[Array[f64, 1], u.km],
    d: InOut[DeviceArray[f64, 1]],
) -> Raises[None, DeviceError]:
    {}
",
            body.replace('\n', "\n    ")
        );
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

/// An array with a unit is copied to the GPU as a plain one is, keeps its unit there, and stays
/// out of the host's reach. What would make a new array on the GPU, its numbers or another unit,
/// is refused, since that can fail with nothing in the source to say so (roadmap 4.5.10).
#[test]
fn a_device_array_keeps_its_unit() {
    let read = |what: &str| format!("a `DeviceArray` is on a GPU, so {what} cannot read it here");
    let other_unit = "a `DeviceArray` cannot be converted to another unit as a whole";
    let numbers = "the numbers of a `DeviceArray` with a unit cannot be read as a whole";
    let cases = [
        ("gpu.copy_into(q, h)", String::new()),
        ("gpu.copy_into(q[1:], h[1:])", String::new()),
        ("e = q.copy()", String::new()),
        ("e = gpu.zeros_like(q)", String::new()),
        ("n = q.shape[0] + q.size + len(q)", String::new()),
        ("print(q.unit, q.to_host())", String::new()),
        (
            "for i in prange(len(q)):\n    q[i] = 5.0 * u.m",
            String::new(),
        ),
        (
            "for i in prange(len(q)):\n    q[i] += 5.0 * u.m",
            String::new(),
        ),
        ("e = q * 2.0", read("`*`")),
        ("e = d * u.km", read("`*`")),
        ("e = -q", read("`-`")),
        ("q *= 2.0", read("`*=`")),
        ("d += 1.0", read("`+=`")),
        ("print(q == q)", read("`==`")),
        ("print(abs(q))", read("`abs`")),
        ("print(max(q))", read("`max`")),
        ("print(min(d))", read("`min`")),
        ("for x in q:\n    pass", read("a `for` loop over it")),
        ("e = q.to(u.m)", other_unit.to_owned()),
        ("e = q.to_value(u.m)", other_unit.to_owned()),
        ("metres(q)", other_unit.to_owned()),
        ("e = q.value", numbers.to_owned()),
        (
            "for i in prange(len(q)):\n    d[i] = q.value[i]",
            numbers.to_owned(),
        ),
    ];
    check_unit_messages(&cases);
}

/// The errors of a plain device array are those of one with a unit, and a copy keeps the unit it
/// is given, so both sides have the same one.
#[test]
fn a_unit_changes_no_other_rule_of_a_device_array() {
    let cases = [
        (
            "print(q[0])",
            "an element of a `DeviceArray` is only in reach of a `prange` loop".to_owned(),
        ),
        (
            "print(q)",
            "a `DeviceArray` is on a GPU, so it cannot be shown from here".to_owned(),
        ),
        (
            "q[1:] = h[1:]",
            "a slice of a `DeviceArray` cannot be assigned to".to_owned(),
        ),
        (
            "print(q.sum())",
            "`Quantity[DeviceArray[f64, 1], km]` has no method `sum`".to_owned(),
        ),
        (
            "gpu.copy_into(q, h.to(u.m))",
            "a `Quantity[Array[f64, 1], m]` cannot be copied into a \
             `Quantity[DeviceArray[f64, 1], km]`"
                .to_owned(),
        ),
        (
            "gpu.copy_into(q, h.value)",
            "a `Array[f64, 1]` cannot be copied into a `Quantity[DeviceArray[f64, 1], km]`"
                .to_owned(),
        ),
        (
            "for i in prange(len(q)):\n    q[i] = 1.0 * u.s",
            "`s` and `km` are different kinds of unit".to_owned(),
        ),
        (
            "for i in prange(len(q)):\n    q[i] = h[i]",
            "`h` is an array of the host, and this loop runs on a GPU".to_owned(),
        ),
    ];
    check_unit_messages(&cases);
}

/// Reading a whole array's numbers says what to write instead, in full.
#[test]
fn the_numbers_of_a_device_array_are_read_one_at_a_time() {
    let program = "\
from astrobaryon import units as u
from gpu import DeviceArray


def f(d: Quantity[DeviceArray[f64, 1], u.km]) -> None:
    print(d.value)
";
    assert_eq!(
        rendered(program),
        "\
error: the numbers of a `DeviceArray` with a unit cannot be read as a whole
 --> main.byn:6:11
  |
6 |     print(d.value)
  |           ^^^^^^^ a new array on the GPU, which can fail
  = note: read the number of each element in the `prange` loop, `d[i].value`, or those of a \
         copy, `d.to_host().value`"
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
