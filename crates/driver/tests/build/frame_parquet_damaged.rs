//! `read_parquet` of a file whose metadata is damaged (roadmap 1.9.1155), built and run: a
//! length near the largest integer in the metadata raises `ValueError` instead of overflowing
//! the reader's cursor.

use super::{baryon_build, package};
use std::process::Command;

/// A 100-byte file whose `created_by` text claims `2**63 - 10` bytes (Neon's issue #1576).
/// Before, adding that length to the cursor panicked with an integer overflow in a debug build
/// and, in a `--release` build, wrapped the cursor below zero, so the file was read as a frame.
#[test]
fn a_huge_length_in_the_metadata_is_damage() {
    let program = "\
class Row(Struct):
    x: i32


def main() -> None:
    values = [
        80, 65, 82, 49, 21, 0, 21, 8, 21, 8, 44, 21, 2, 21, 0, 21, 6, 21, 6, 0, 0, 1,
        0, 0, 0, 21, 2, 25, 44, 72, 6, 115, 99, 104, 101, 109, 97, 21, 2, 0, 21, 2, 37,
        0, 24, 1, 120, 0, 22, 2, 25, 28, 25, 28, 60, 21, 2, 25, 21, 0, 25, 24, 1, 120,
        21, 0, 22, 2, 22, 42, 22, 42, 38, 8, 0, 0, 22, 42, 22, 2, 0, 40, 246, 255, 255,
        255, 255, 255, 255, 255, 127, 0, 67, 0, 0, 0, 80, 65, 82, 49
    ]
    data = Array.zeros(len(values), dtype=u8)
    for at in range(len(values)):
        data[at] = u8(values[at])
    try:
        data.tofile(\"bad.parquet\")
        frame: DataFrame[Row] = DataFrame.read_parquet(\"bad.parquet\")
        print(\"read\", frame.shape)
    except OSError as error:
        print(\"OSError:\", error)
    except ValueError as error:
        print(\"ValueError:\", error)
";
    let directory = package("parquet-huge-length", &[("main.byn", program)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{output:?}");
    let ran = Command::new(&executable)
        .current_dir(&*directory)
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&ran.stderr), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "ValueError: ValueError(message='bad.parquet: the metadata of the file is damaged')\n"
    );
    assert_eq!(ran.status.code(), Some(0));
}
