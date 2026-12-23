//! What a program sees when a loop on a GPU, or the GPU, fails (decision 0099): a bug in the body
//! panics at its own line, and a device that cannot do its work raises `DeviceError`.

use super::super::{baryon_build, package, stderr};
use super::{panics, prints};
use std::io;
use std::process::Command;

/// An index past the end in a loop on the GPU panics with the line of the index, as one on the
/// host does.
#[test]
fn an_index_past_the_end_panics_at_its_line() -> io::Result<()> {
    panics(
        "gpu-index",
        "\
import gpu
from gpu import DeviceError


def main() -> Raises[None, DeviceError]:
    d = gpu.zeros(10)
    for i in prange(20):
        d[i] = 1.0
",
        "\
panic: index 10 is out of range for dimension 0 of length 10
  --> main.byn:8:11
",
    )
}

/// A failed `assert` in a function the loop calls, written below it in the file, is reported at
/// the function's own line.
#[test]
fn a_failed_assert_in_a_called_function_panics_at_its_line() -> io::Result<()> {
    panics(
        "gpu-assert",
        r#"import gpu
from gpu import DeviceError


def main() -> Raises[None, DeviceError]:
    d = gpu.zeros(10, dtype=i64)
    for i in prange(10):
        d[i] = checked(i)


def checked(x: i64) -> i64:
    assert x < 5, "too big"
    return x
"#,
        "panic: assertion failed: x < 5, \"too big\"\n  --> main.byn:12:5\n",
    )
}

/// Whole-number overflow, division by zero and a conversion that does not fit panic with the
/// host's words.
#[test]
fn arithmetic_that_fails_panics() -> io::Result<()> {
    let program = |line: &str| {
        format!(
            "\
import gpu
from gpu import DeviceError


def main() -> Raises[None, DeviceError]:
    d = gpu.zeros(10, dtype=i64)
    small = gpu.zeros(10, dtype=i8)
    for i in prange(10):
        {line}
"
        )
    };
    panics(
        "gpu-overflow",
        &program("d[i] = 9_223_372_036_854_775_800 + i"),
        "panic: integer overflow",
    )?;
    panics(
        "gpu-zero",
        &program("d[i] = 10 // (i - 3)"),
        "panic: integer division by zero",
    )?;
    panics(
        "gpu-conversion",
        &program("small[i] = i8(100 * i)"),
        "panic: the value does not fit in `i8`",
    )
}

/// `copy_into` of two shapes, and a negative length, panic as they do on the host.
#[test]
fn wrong_lengths_panic() -> io::Result<()> {
    panics(
        "gpu-shapes",
        "\
import gpu
from gpu import DeviceError


def main() -> Raises[None, DeviceError]:
    d = gpu.zeros((3, 4))
    gpu.copy_into(d, Array.zeros((3, 5)))
",
        "panic: array lengths differ in dimension 1: 4 and 5\n  --> main.byn:7:5\n",
    )?;
    panics(
        "gpu-negative",
        "\
import gpu
from gpu import DeviceError


def main() -> Raises[None, DeviceError]:
    n = -3
    d = gpu.zeros(n)
",
        "panic: ",
    )
}

/// A name no device has and an array with no room on the device raise `DeviceError`, whose kind
/// says which it is, and the program goes on.
#[test]
fn a_device_error_is_caught() -> io::Result<()> {
    prints(
        "gpu-errors",
        r#"import gpu
from gpu import DeviceError, DeviceErrorKind


def main() -> Raises[None, DeviceError]:
    d = gpu.zeros(4)
    try:
        gpu.device("no such card")
    except DeviceError as error:
        print(error.kind, error.message.startswith("no GPU is named `no such card`"))
    try:
        gpu.zeros((1 << 40, 1000))
    except DeviceError as error:
        print(error.kind == DeviceErrorKind.OUT_OF_MEMORY)
    try:
        for i in prange(4):
            d[i] = 2.0 * i
    except DeviceError as error:
        print("lost", error.message)
    print(d.to_host())
"#,
        "DeviceErrorKind.NO_DEVICE True\nTrue\n[0. 2. 4. 6.]\n",
    )
}

/// With no device allowed by the environment's list of drivers, the first call raises
/// `NO_DEVICE`. The program needs no GPU to start: this is what lets one executable run on every
/// machine.
#[test]
fn no_device_is_an_error_when_first_used() -> io::Result<()> {
    let directory = package(
        "gpu-none",
        &[(
            "main.byn",
            r#"import gpu
from gpu import DeviceError


def main() -> None:
    print("started")
    try:
        gpu.device()
    except DeviceError as error:
        print(error.kind)
"#,
        )],
    )?;
    let (built, program) = baryon_build(&directory)?;
    assert!(built.status.success(), "{}", stderr(&built));
    let output = Command::new(program)
        .env("VK_DRIVER_FILES", "/dev/null")
        .env("VK_ICD_FILENAMES", "/dev/null")
        .output()?;
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "started\nDeviceErrorKind.NO_DEVICE\n",
        "{}",
        stderr(&output)
    );
    Ok(())
}
