//! `read_parquet` of a file whose metadata cannot be true, built and run: the counts its row
//! groups give must add up to the file's own count without overflowing (roadmap 1.9.1061), and
//! a length near the largest integer must not overflow the reader's cursor (roadmap 1.9.1155),
//! and a map of booleans must move it (roadmap 1.9.1157).

use super::package;
use std::fs;
use std::process::Command;

/// A Parquet file of one column of two `i64`s, 42 and 99, whose footer says 2 rows but whose
/// five row groups say (2^62 − 1) four times and 6: a sum that wraps to 2 in 64 bits. Made by
/// the script in Neon's issue #1461.
const WRAPPED_ROWS: &str = "\
504152311500152015242c15041500150615060000103c2a0000000000000063000000000000001502192c48\
06736368656d6115020015042500180178001604195c191c26081c1504191500191801781502160016461646\
26080000164616feffffffffffffff7f00191c26081c15041915001918017815021600164616462608000016\
4616feffffffffffffff7f00191c26081c150419150019180178150216001646164626080000164616feffff\
ffffffffff7f00191c26081c150419150019180178150216001646164626080000164616feffffffffffffff\
7f00191c26081c1504191500191801781502160416461646260800001646160c0000d700000050415231";

/// A 100-byte file whose `created_by` text claims `2**63 - 10` bytes, from Neon's issue #1576.
const HUGE_LENGTH: &str = "\
504152311500150815082c15021500150615060000010000001502192c4806736368656d6115020015022500\
180178001602191c191c3c15021915001918017815001602162a162a26080000162a16020028f6ffffffffff\
ffff7f004300000050415231";

/// A 23-byte file whose metadata holds a map of 2^50 entries of `bool` keys and values, from
/// Neon's issue #1581.
const BOOLEAN_MAP: &str = "504152311b808080808080800211000b00000050415231";

/// The bytes a string of hexadecimal digits stands for.
fn bytes(hexadecimal: &str) -> Vec<u8> {
    (0..hexadecimal.len())
        .step_by(2)
        .filter_map(|at| u8::from_str_radix(&hexadecimal[at..at + 2], 16).ok())
        .collect()
}

/// Row groups whose counts overflow `int` when added are a damaged file, a `ValueError`, in a
/// debug and a release build (Neon's issue #1461): the sum panicked in a debug build and, in a
/// release one, wrapped to the file's count and read the file as if it were whole.
#[test]
fn row_group_counts_that_overflow_are_damage() {
    reads_as_damaged("frame_parquet_wrapped_rows", WRAPPED_ROWS).unwrap();
}

/// A text length near the largest integer in the metadata is a damaged file (Neon's issue
/// #1576): adding it to the cursor panicked with an integer overflow in a debug build and, in a
/// release one, wrapped the cursor below zero, so the file was read as a frame.
#[test]
fn a_huge_length_in_the_metadata_is_damage() {
    reads_as_damaged("frame_parquet_huge_length", HUGE_LENGTH).unwrap();
}

/// A map whose keys and values are `bool`s moves the cursor a byte for each, so a map that
/// claims 2^50 entries runs past the end and is a damaged file (Neon's issue #1581). Before,
/// skipping such a map never moved the cursor and looped 2^50 times.
#[test]
fn a_map_of_booleans_moves_past_its_items() {
    reads_as_damaged("frame_parquet_boolean_map", BOOLEAN_MAP).unwrap();
}

/// Builds a program that reads the Parquet file `hexadecimal` stands for, in a debug and a
/// release build, and checks each prints that its metadata is damaged.
///
/// # Errors
///
/// Returns the error of writing the package or the file, or of starting a build or a run.
fn reads_as_damaged(name: &str, hexadecimal: &str) -> std::io::Result<()> {
    let program = r#"
class R(Struct):
    x: i64


def main() -> None:
    try:
        df: DataFrame[R] = DataFrame.read_parquet("damaged.parquet")
        print(df.shape)
    except ValueError as error:
        print(error.message)
    except OSError as error:
        print(error)
"#;
    super::build_runtime();
    let directory = package(name, &[("main.byn", program)])?;
    fs::write(directory.join("damaged.parquet"), bytes(hexadecimal))?;
    for mode in [&[][..], &["--release"][..]] {
        let executable = directory.join("program");
        let output = Command::new(super::BARYON)
            .arg("build")
            .args(mode)
            .arg(directory.join("package"))
            .arg(&executable)
            .output()?;
        assert!(output.status.success(), "{output:?}");
        let ran = Command::new(&executable)
            .current_dir(&*directory)
            .output()?;
        assert_eq!(String::from_utf8_lossy(&ran.stderr), "", "{mode:?}");
        assert_eq!(
            String::from_utf8_lossy(&ran.stdout),
            "damaged.parquet: the metadata of the file is damaged\n",
            "{mode:?}"
        );
    }
    Ok(())
}
