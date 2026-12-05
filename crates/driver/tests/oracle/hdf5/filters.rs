//! Differential tests for HDF5 filter pipelines (`shuffle`, `Fletcher-32`, `gzip`, big-endian
//! filtered chunks, odd-byte `Fletcher-32`, >360-word `Fletcher-32`, `0xFFFF` checksum edge,
//! incompressible `gzip`, `lzf` refusal, and corrupt `Fletcher-32`) against `h5py`.

use super::{
    BARYON_HEX_HELPERS, check_dataset_map, check_err, load_manifest, parse_cases,
    push_try_read_dsets, run_baryon,
};
use crate::known::{KnownMismatch, assert_oracle_results};
use std::fmt::Write;

/// Known mismatches in `filter_pipelines_match_h5py`.
const KNOWN_FILTERS: &[KnownMismatch] = &[
    KnownMismatch {
        case: "earliest.u8_ff2_fletch",
        roadmap: "1.9.601",
        summary: "Fletcher-32 reader reduces 0xFFFF sums mod 65535 to 0 instead of 0xFFFF on [255, 255] chunks",
    },
    KnownMismatch {
        case: "latest.u8_ff2_fletch",
        roadmap: "1.9.601",
        summary: "Fletcher-32 reader reduces 0xFFFF sums mod 65535 to 0 instead of 0xFFFF on [255, 255] chunks",
    },
];

/// Tests all filter pipelines across both `earliest` and `latest` superblock formats plus a
/// bit-flipped `Fletcher-32` chunk fixture.
#[test]
fn filter_pipelines_match_h5py() {
    let manifest = load_manifest("reading.json").expect("read reading.json");
    let filters = &manifest["filters"];
    let specs: &[(&str, &str, u8)] = &[
        ("shuffle_only_f64", "f64", 2),
        ("shuffle_only_i32", "i32", 2),
        ("fletcher_only_f64", "f64", 2),
        ("shuffle_gzip_f64", "f64", 2),
        ("shuffle_gzip_i32", "i32", 2),
        ("shuffle_gzip_u16", "u16", 2),
        ("gzip_fletcher_f64", "f64", 2),
        ("gzip_fletcher_i32", "i32", 2),
        ("all_filters_f64", "f64", 2),
        ("all_filters_i16", "i16", 2),
        ("gzip_lvl0", "f64", 2),
        ("gzip_lvl1", "f64", 2),
        ("gzip_lvl9", "f64", 2),
        ("be_shuffle_gzip_f8", "f64", 2),
        ("be_shuffle_gzip_i4", "i32", 2),
        ("be_shuffle_fletch_i4", "i32", 2),
        ("u8_odd_shuf_fletch", "u8", 1),
        ("i8_odd_shuf_fletch", "i8", 1),
        ("u8_odd_fletch", "u8", 1),
        ("u8_odd_all", "u8", 1),
        ("u8_725_fletch", "u8", 1),
        ("u8_ff2_fletch", "u8", 1),
        ("incomp_gzip", "u8", 1),
        ("lzf_dset", "f64", 1),
    ];

    let mut program = format!(
        r#"import h5by

{BARYON_HEX_HELPERS}

def emit_dset(tag: str, name: str, d: h5by.Dataset, raw: Array[u8, 1]) -> None:
    print(f"CASE\t{{tag}}.{{name}}\tOK\t{{d.dtype}}\t{{d.shape}}\t{{hex_bytes(raw)}}")


def main() -> Raises[None, OSError | KeyError | IndexError | ValueError]:
"#
    );

    for (path, tag) in [
        ("filters_earliest.h5", "earliest"),
        ("filters_latest.h5", "latest"),
    ] {
        let _ = writeln!(program, "    with h5by.File(\"{path}\", \"r\") as f_{tag}:");
        push_try_read_dsets(&mut program, &format!("f_{tag}"), tag, specs);
    }

    program.push_str(
        r#"    with h5by.File("corrupt_fletcher.h5", "r") as bad_f:
        try:
            v: Array[i32, 1] = bad_f["bad"][...]
            print(f"CASE\tcorrupt_fletcher\tOK\t{len(v)}")
        except OSError as e:
            print(f"CASE\tcorrupt_fletcher\tERR\tOSError\t{e.strerror}")
"#,
    );

    let (stdout, _scratch) = run_baryon(
        "hdf5_filters",
        &program,
        &[
            "filters_earliest.h5",
            "filters_latest.h5",
            "corrupt_fletcher.h5",
        ],
    )
    .expect("run hdf5_filters");
    let map = parse_cases(&stdout);
    let mut results = Vec::new();
    let ok_names: Vec<&str> = specs
        .iter()
        .map(|&(name, _, _)| name)
        .filter(|&name| name != "lzf_dset")
        .collect();
    for prefix in ["earliest", "latest"] {
        check_dataset_map(&mut results, &map, prefix, &filters["datasets"], &ok_names);
        check_err(&mut results, &map, &format!("{prefix}.lzf_dset"), "OSError");
    }
    check_err(&mut results, &map, "corrupt_fletcher", "OSError");
    assert_oracle_results("hdf5::filters", KNOWN_FILTERS, &results);
}
