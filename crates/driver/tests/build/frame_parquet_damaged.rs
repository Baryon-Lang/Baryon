//! `read_parquet` of a file whose metadata cannot be true, built and run: the counts its row
//! groups give must add up to the file's own count without overflowing (roadmap 1.9.1061), and
//! a length near the largest integer must not overflow the reader's cursor (roadmap 1.9.1155),
//! a map of booleans must move it (roadmap 1.9.1157), the footer's rows must be the values the
//! row groups hold before memory is asked for them (roadmap 1.9.907), a dictionary's byte
//! count must not overflow (roadmap 1.9.994), and a dictionary position of 32 bits must not
//! panic (roadmap 1.9.920).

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

/// A 111-byte file of two `i64` rows that may miss values and do not, 7 and 9.
const WHOLE: &str = "\
504152311500152c152c2c150415001506150600000200000004010700000000000000090000000000000015\
04192c4806736368656d6115020015042502180178001604191c191c26081c15041925000619180178150016\
04164e164e26080000164e160400003c00000050415231";

/// An 87-byte file whose footer says 2^61 rows of an `i64` column over a row group of none,
/// from Neon's issue #1251.
const HUGE_ROWS: &str = "\
504152311502192c4806736368656d61150200150425001801780016808080808080808040191c191c26081c\
15041915001918017815001600160016002600000016001680808080808080804000004b00000050415231";

/// A 113-byte file of one `i32` row whose dictionary page is 42 and whose data page picks
/// position 2^31 in 32 bits, from Neon's issue #1265.
const HIGH_POSITION: &str = "\
504152311504150815084c1502150000002a0000001500150c150c2c15021510150015000000200200000080\
1504192c4806736368656d6115020015022500180178001602191c191c26081c191801781502191500150016\
0216501650262a260800001650160200003d00000050415231";

/// A 122-byte file of one `i64` row whose dictionary page claims 2^61 entries and holds one,
/// 777, from Neon's issue #1244.
const WRAPPED_DICTIONARY: &str = "\
504152311504151015104c158080808080808080401500000009030000000000001500150615062c15021510\
1506150600000502001502192c4806736368656d6115020015042500180178001602191c191c26081c150419\
15001918017815001602166216622642260800001662160200003d00000050415231";

/// A 205-byte file of 24 `i64` rows, three of 42 and 21 of 99, written by pyarrow 27 and with two
/// bytes of its positions altered: a run of none, then one of 24 (issue #2853).
const EMPTY_RUN: &str = "\
504152311504152015204c150415001200002a0000000000000063000000000000001506150e150e5c1530150015\
30151015041500121c00000030010100f830011504192c35001806736368656d6115020015042502180178001630\
191c191c26001c150419350006101918017815001630167a167a26442608292c1504150015020015001510150200\
3c290619260030000000167a16302608167a002820706172717565742d6370702d6172726f772076657273696f6e\
2032372e302e30191c1c0000008400000050415231";

/// A file of 20 `i64` rows of 42 and one of none, in one Zstandard page of version 2 by pyarrow
/// 27, whose header is altered to say that it holds 0 bytes, fewer than its own levels take.
const NEGATIVE_PAGE: &str = "\
5041523115061580001586015c152a1502152a150015081500111c0000002801020028b52ffd20a0b50100e4022a\
002a002a002a002a002a002a002a002a002a002a002a002a002a002a002a002a002a002a002a0000000000000013\
54020003011504192c35001806736368656d611502001504250218017800162a191c191c26001c15041925060019\
180178150c162a16fc0216ba012608491c150015001502003c29061926022800000016fc02162a260816ba010028\
20706172717565742d6370702d6172726f772076657273696f6e2032372e302e30191c1c0000007e000000504152\
31";

/// What a program prints for a file whose metadata cannot be true.
const METADATA: &str = "damaged.parquet: the metadata of the file is damaged\n";

/// What a program prints for a file whose pages cannot be true.
const PAGES: &str = "damaged.parquet: the pages of the column 'x' are damaged\n";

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
    reads_as_damaged(
        "frame_parquet_wrapped_rows",
        WRAPPED_ROWS,
        ("i64", METADATA),
    )
    .unwrap();
}

/// A text length near the largest integer in the metadata is a damaged file (Neon's issue
/// #1576): adding it to the cursor panicked with an integer overflow in a debug build and, in a
/// release one, wrapped the cursor below zero, so the file was read as a frame.
#[test]
fn a_huge_length_in_the_metadata_is_damage() {
    reads_as_damaged("frame_parquet_huge_length", HUGE_LENGTH, ("i64", METADATA)).unwrap();
}

/// A map whose keys and values are `bool`s moves the cursor a byte for each, so a map that
/// claims 2^50 entries runs past the end and is a damaged file (Neon's issue #1581). Before,
/// skipping such a map never moved the cursor and looped 2^50 times.
#[test]
fn a_map_of_booleans_moves_past_its_items() {
    reads_as_damaged("frame_parquet_boolean_map", BOOLEAN_MAP, ("i64", METADATA)).unwrap();
}

/// A footer that counts more rows than the row groups hold is damage, found before memory for
/// the rows is asked for (Neon's issue #1251): 2^61 rows asked for 2^58 bytes and ended the
/// program.
#[test]
fn rows_the_row_groups_do_not_hold_are_damage() {
    reads_as_damaged("frame_parquet_huge_rows", HUGE_ROWS, ("i64", PAGES)).unwrap();
}

/// A dictionary position of 32 bits with its highest bit set is no position, so the page is
/// damaged (Neon's issue #1265): it panicked as a number that does not fit in `i32`.
#[test]
fn a_dictionary_position_past_i32_is_damage() {
    reads_as_damaged("frame_parquet_high_position", HIGH_POSITION, ("i32", PAGES)).unwrap();
}

/// A dictionary of 2^61 `i64` entries is more than its 8-byte page holds (Neon's issue #1244,
/// roadmap 1.9.994): its byte count, entries times width, overflowed in a debug build and
/// wrapped to 0 in a release build, which passed the check and read a value.
#[test]
fn a_dictionary_whose_byte_count_overflows_is_damage() {
    reads_as_damaged(
        "frame_parquet_wrapped_dictionary",
        WRAPPED_DICTIONARY,
        ("i64", PAGES),
    )
    .unwrap();
}

/// A run of no positions is damage, as it is to pyarrow (issue #2853): the reader stepped over it
/// and took what follows for the next run, so the page read as other numbers.
#[test]
fn a_run_of_no_positions_is_damage() {
    reads_as_damaged("frame_parquet_empty_run", EMPTY_RUN, ("i64", PAGES)).unwrap();
}

/// A page of version 2 that holds fewer bytes than its levels take is damage (issue #3138): the
/// bytes left for its values were fewer than none, and the program ended with a panic.
#[test]
fn a_page_shorter_than_its_levels_is_damage() {
    reads_as_damaged("frame_parquet_negative_page", NEGATIVE_PAGE, ("i64", PAGES)).unwrap();
}

/// A column that may neither miss values nor always have one, a chunk whose type is not its
/// column's, and levels of an encoding that is not read are errors (issue #3711): the reader took
/// no notice of them and gave other numbers. `WHOLE` itself reads.
#[test]
fn fields_that_disagree_are_damage() {
    let levels =
        "damaged.parquet: the column 'x' has levels of the encoding 4, which is not read yet\n";
    let cases = [
        ("whole", "", "", "(2, 1)\n"),
        ("repetition", "250218017800", "250618017800", METADATA),
        ("type", "1c15041925", "1c150a1925", METADATA),
        ("levels", "150415001506", "150415001508", levels),
    ];
    for (name, from, to, printed) in cases {
        let name = format!("frame_parquet_disagree_{name}");
        reads_as_damaged(&name, &WHOLE.replacen(from, to, 1), ("i64 | None", printed)).unwrap();
    }
}

/// Builds a program that reads the Parquet file `hexadecimal` stands for as a frame of one
/// field `x` of the type `field`, in a debug and a release build, and checks each prints
/// `printed`.
///
/// # Errors
///
/// Returns the error of writing the package or the file, or of starting a build or a run.
fn reads_as_damaged(
    name: &str,
    hexadecimal: &str,
    (field, printed): (&str, &str),
) -> std::io::Result<()> {
    let program = r#"
class R(Struct):
    x: FIELD


def main() -> None:
    try:
        df: DataFrame[R] = DataFrame.read_parquet("damaged.parquet")
        print(df.shape)
    except ValueError as error:
        print(error.message)
    except OSError as error:
        print(error)
"#
    .replace("FIELD", field);
    super::build_runtime();
    let directory = package(name, &[("main.byn", &program)])?;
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
        assert_eq!(String::from_utf8_lossy(&ran.stdout), printed, "{mode:?}");
    }
    Ok(())
}
