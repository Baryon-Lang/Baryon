//! Differential tests for reading HDF5 dtypes, endianness, widening conversions, layouts,
//! chunk indexes, fill values, resizing, and degenerate/high-rank shapes against `h5py` (`3.16.0` /
//! `HDF5 2.0.0`).

use super::{
    BARYON_HEX_HELPERS, check_dataset_map, check_eq, check_err, load_manifest, parse_cases,
    push_try_read_dsets, run_baryon,
};
use crate::known::{KnownMismatch, assert_oracle_results};
use std::fmt::Write;

/// Known mismatches in `dtypes_and_conversions_match_h5py`.
const KNOWN_DTYPES: &[KnownMismatch] = &[];

/// Known mismatches in `layouts_and_shapes_match_h5py`.
const KNOWN_LAYOUTS: &[KnownMismatch] = &[
    KnownMismatch {
        case: "latest.chunked_empty_fill",
        roadmap: "1.9.600",
        summary: "latest-format unallocated chunked dataset stores UNDEFINED_ADDRESS chunk index and raises OSError instead of returning fill values",
    },
    KnownMismatch {
        case: "latest.zero_1d_chunk",
        roadmap: "1.9.600",
        summary: "latest-format zero-sized 1D chunked dataset stores UNDEFINED_ADDRESS chunk index and raises OSError instead of empty array",
    },
    KnownMismatch {
        case: "latest.zero_3d_chunk",
        roadmap: "1.9.600",
        summary: "latest-format zero-sized 3D chunked dataset stores UNDEFINED_ADDRESS chunk index and raises OSError instead of empty array",
    },
];

/// Baryon test body for [`dtypes_and_conversions_match_h5py`].
const DTYPES_BODY: &str = r#"
def emit_dset(tag: str, name: str, d: h5by.Dataset, raw: Array[u8, 1]) -> None:
    print(f"CASE\t{tag}.{name}\tOK\t{d.dtype}\t{d.shape}\t{hex_bytes(raw)}")


def dump_file(path: str, tag: str) -> Raises[None, OSError | KeyError | IndexError | ValueError]:
    with h5by.File(path, "r") as f:
        a0: Array[i8, 1] = f["i8_le"][...]
        emit_dset(tag, "i8_le", f["i8_le"], a0.tobytes())
        a1: Array[i16, 1] = f["i16_le"][...]
        emit_dset(tag, "i16_le", f["i16_le"], a1.tobytes())
        a2: Array[i16, 1] = f["i16_be"][...]
        emit_dset(tag, "i16_be", f["i16_be"], a2.tobytes())
        a3: Array[i16, 1] = f["i16_be_chunk"][...]
        emit_dset(tag, "i16_be_chunk", f["i16_be_chunk"], a3.tobytes())
        a4: Array[i32, 1] = f["i32_le"][...]
        emit_dset(tag, "i32_le", f["i32_le"], a4.tobytes())
        a5: Array[i32, 1] = f["i32_be"][...]
        emit_dset(tag, "i32_be", f["i32_be"], a5.tobytes())
        a6: Array[i32, 1] = f["i32_be_chunk"][...]
        emit_dset(tag, "i32_be_chunk", f["i32_be_chunk"], a6.tobytes())
        a7: Array[i64, 1] = f["i64_le"][...]
        emit_dset(tag, "i64_le", f["i64_le"], a7.tobytes())
        a8: Array[i64, 1] = f["i64_be"][...]
        emit_dset(tag, "i64_be", f["i64_be"], a8.tobytes())
        a9: Array[i64, 1] = f["i64_be_chunk"][...]
        emit_dset(tag, "i64_be_chunk", f["i64_be_chunk"], a9.tobytes())
        b0: Array[u8, 1] = f["u8_le"][...]
        emit_dset(tag, "u8_le", f["u8_le"], b0.tobytes())
        b1: Array[u16, 1] = f["u16_le"][...]
        emit_dset(tag, "u16_le", f["u16_le"], b1.tobytes())
        b2: Array[u16, 1] = f["u16_be"][...]
        emit_dset(tag, "u16_be", f["u16_be"], b2.tobytes())
        b3: Array[u16, 1] = f["u16_be_chunk"][...]
        emit_dset(tag, "u16_be_chunk", f["u16_be_chunk"], b3.tobytes())
        b4: Array[u32, 1] = f["u32_le"][...]
        emit_dset(tag, "u32_le", f["u32_le"], b4.tobytes())
        b5: Array[u32, 1] = f["u32_be"][...]
        emit_dset(tag, "u32_be", f["u32_be"], b5.tobytes())
        b6: Array[u32, 1] = f["u32_be_chunk"][...]
        emit_dset(tag, "u32_be_chunk", f["u32_be_chunk"], b6.tobytes())
        b7: Array[u64, 1] = f["u64_le"][...]
        emit_dset(tag, "u64_le", f["u64_le"], b7.tobytes())
        b8: Array[u64, 1] = f["u64_be"][...]
        emit_dset(tag, "u64_be", f["u64_be"], b8.tobytes())
        b9: Array[u64, 1] = f["u64_be_chunk"][...]
        emit_dset(tag, "u64_be_chunk", f["u64_be_chunk"], b9.tobytes())
        c0: Array[f32, 1] = f["f32_le"][...]
        emit_dset(tag, "f32_le", f["f32_le"], c0.tobytes())
        c1: Array[f32, 1] = f["f32_be"][...]
        emit_dset(tag, "f32_be", f["f32_be"], c1.tobytes())
        c2: Array[f32, 1] = f["f32_be_chunk"][...]
        emit_dset(tag, "f32_be_chunk", f["f32_be_chunk"], c2.tobytes())
        c3: Array[f64, 1] = f["f64_le"][...]
        emit_dset(tag, "f64_le", f["f64_le"], c3.tobytes())
        c4: Array[f64, 1] = f["f64_be"][...]
        emit_dset(tag, "f64_be", f["f64_be"], c4.tobytes())
        c5: Array[f64, 1] = f["f64_be_chunk"][...]
        emit_dset(tag, "f64_be_chunk", f["f64_be_chunk"], c5.tobytes())


def main() -> Raises[None, OSError | KeyError | IndexError | ValueError]:
    dump_file("dtypes_earliest.h5", "earliest")
    dump_file("dtypes_latest.h5", "latest")
    with h5by.File("dtypes_latest.h5", "r") as f:
        w0: Array[i16, 1] = f["u8_le"][...]
        print(f"CASE\twiden.u8_to_i16\t{hex_bytes(w0.tobytes())}")
        w1: Array[u64, 1] = f["u8_le"][...]
        print(f"CASE\twiden.u8_to_u64\t{hex_bytes(w1.tobytes())}")
        w2: Array[f64, 1] = f["u8_le"][...]
        print(f"CASE\twiden.u8_to_f64\t{hex_bytes(w2.tobytes())}")
        w3: Array[i64, 1] = f["i8_le"][...]
        print(f"CASE\twiden.i8_to_i64\t{hex_bytes(w3.tobytes())}")
        w4: Array[f32, 1] = f["i8_le"][...]
        print(f"CASE\twiden.i8_to_f32\t{hex_bytes(w4.tobytes())}")
        w5: Array[f64, 1] = f["f32_le"][...]
        print(f"CASE\twiden.f32_to_f64\t{hex_bytes(w5.tobytes())}")
        w6: Array[f32, 1] = f["f64_le"][...]
        print(f"CASE\twiden.f64_to_f32\t{hex_bytes(w6.tobytes())}")
        w7: Array[f64, 1] = f["i64_le"][...]
        print(f"CASE\twiden.i64_to_f64\t{hex_bytes(w7.tobytes())}")
        w8: Array[f64, 1] = f["u64_le"][...]
        print(f"CASE\twiden.u64_to_f64\t{hex_bytes(w8.tobytes())}")

        try:
            x0: Array[u8, 1] = f["i8_le"][...]
            print(f"CASE\tbad.i8_to_u8\tOK\t{len(x0)}")
        except OSError as e:
            print(f"CASE\tbad.i8_to_u8\tERR\tOSError\t{e.strerror}")
        try:
            x1: Array[i8, 1] = f["u8_le"][...]
            print(f"CASE\tbad.u8_to_i8\tOK\t{len(x1)}")
        except OSError as e:
            print(f"CASE\tbad.u8_to_i8\tERR\tOSError\t{e.strerror}")
        try:
            x2: Array[i32, 1] = f["u32_le"][...]
            print(f"CASE\tbad.u32_to_i32\tOK\t{len(x2)}")
        except OSError as e:
            print(f"CASE\tbad.u32_to_i32\tERR\tOSError\t{e.strerror}")
        try:
            x3: Array[i16, 1] = f["i32_le"][...]
            print(f"CASE\tbad.i32_to_i16\tOK\t{len(x3)}")
        except OSError as e:
            print(f"CASE\tbad.i32_to_i16\tERR\tOSError\t{e.strerror}")
        try:
            x4: Array[i64, 1] = f["f64_le"][...]
            print(f"CASE\tbad.f64_to_i64\tOK\t{len(x4)}")
        except OSError as e:
            print(f"CASE\tbad.f64_to_i64\tERR\tOSError\t{e.strerror}")
        try:
            x5: Array[f64, 2] = f["f64_le"][...]
            print(f"CASE\tbad.wrong_rank\tOK\t{x5.shape}")
        except OSError as e:
            print(f"CASE\tbad.wrong_rank\tERR\tOSError\t{e.strerror}")
"#;

/// Tests all 10 numeric dtypes (`i8`..`i64`, `u8`..`u64`, `f32`, `f64`) across little- and
/// big-endian, both `earliest` and `latest` formats, widening conversions, and invalid narrowing
/// conversions.
#[test]
fn dtypes_and_conversions_match_h5py() {
    let manifest = load_manifest("reading.json").expect("read reading.json");
    let dtypes = &manifest["dtypes"];
    let program = format!("import h5by\n\n{BARYON_HEX_HELPERS}\n{DTYPES_BODY}");
    let (stdout, _scratch) = run_baryon(
        "hdf5_dtypes",
        &program,
        &["dtypes_earliest.h5", "dtypes_latest.h5"],
    )
    .expect("run hdf5_dtypes");
    let map = parse_cases(&stdout);
    let mut results = Vec::new();
    let names = [
        "i8_le",
        "i16_le",
        "i16_be",
        "i16_be_chunk",
        "i32_le",
        "i32_be",
        "i32_be_chunk",
        "i64_le",
        "i64_be",
        "i64_be_chunk",
        "u8_le",
        "u16_le",
        "u16_be",
        "u16_be_chunk",
        "u32_le",
        "u32_be",
        "u32_be_chunk",
        "u64_le",
        "u64_be",
        "u64_be_chunk",
        "f32_le",
        "f32_be",
        "f32_be_chunk",
        "f64_le",
        "f64_be",
        "f64_be_chunk",
    ];
    for prefix in ["earliest", "latest"] {
        check_dataset_map(&mut results, &map, prefix, &dtypes["datasets"], &names);
    }
    for key in [
        "u8_to_i16",
        "u8_to_u64",
        "u8_to_f64",
        "i8_to_i64",
        "i8_to_f32",
        "f32_to_f64",
        "f64_to_f32",
        "i64_to_f64",
        "u64_to_f64",
    ] {
        let expected = dtypes["widen"][key].as_str().expect("widen hex");
        check_eq(&mut results, &map, &format!("widen.{key}"), expected);
    }
    for bad in [
        "i8_to_u8",
        "u8_to_i8",
        "u32_to_i32",
        "i32_to_i16",
        "f64_to_i64",
        "wrong_rank",
    ] {
        check_err(&mut results, &map, &format!("bad.{bad}"), "OSError");
    }
    assert_oracle_results("hdf5::dtypes", KNOWN_DTYPES, &results);
}

/// Tests implicit chunk index, custom fill values on unallocated chunks/contiguous datasets,
/// grown and shrunk resized datasets, 4D, zero-sized, 1-element, non-divisible 3D edge chunks,
/// and compact datasets.
#[test]
fn layouts_and_shapes_match_h5py() {
    let manifest = load_manifest("reading.json").expect("read reading.json");
    let layouts = &manifest["layouts"];
    let latest_specs: &[(&str, &str, u8)] = &[
        ("implicit_partial", "i32", 2),
        ("implicit_full", "f64", 2),
        ("chunked_fill", "i32", 2),
        ("chunked_empty_fill", "f64", 2),
        ("contig_late_fill", "i16", 1),
        ("contig_early_fill", "i16", 1),
        ("contig_nan_fill", "f32", 1),
        ("grow_ext", "i32", 1),
        ("shrink_ext", "i32", 1),
        ("grow_bt2", "i32", 2),
        ("d4_chunk", "f32", 4),
        ("d4_contig", "i32", 4),
        ("zero_1d_contig", "f64", 1),
        ("zero_1d_chunk", "f64", 1),
        ("zero_3d_contig", "i32", 3),
        ("zero_3d_chunk", "i32", 3),
        ("one_1d_contig", "i64", 1),
        ("one_1d_chunk", "i64", 1),
        ("one_2d_contig", "f64", 2),
        ("one_2d_chunk", "f64", 2),
        ("one_3d_contig", "u8", 3),
        ("one_3d_chunk", "u8", 3),
        ("edge_3d_i16", "i16", 3),
        ("edge_3d_f64", "f64", 3),
        ("compact_f64", "f64", 1),
        ("compact_u8", "u8", 1),
        ("compact_2d", "i32", 2),
    ];
    let earliest_specs: &[(&str, &str, u8)] = &[
        ("chunked_fill", "i32", 2),
        ("shrink_bt1", "i32", 2),
        ("grow_bt1", "i32", 2),
        ("edge_3d_i16", "i16", 3),
        ("zero_3d_contig", "i32", 3),
        ("d4_chunk", "f32", 4),
    ];

    let mut program = format!(
        r#"import h5by

{BARYON_HEX_HELPERS}

def emit_dset(tag: str, name: str, d: h5by.Dataset, raw: Array[u8, 1]) -> None:
    print(f"CASE\t{{tag}}.{{name}}\tOK\t{{d.dtype}}\t{{d.shape}}\t{{hex_bytes(raw)}}")


def main() -> Raises[None, OSError | KeyError | IndexError | ValueError]:
    with h5by.File("layouts.h5", "r") as f:
"#
    );
    push_try_read_dsets(&mut program, "f", "latest", latest_specs);
    let _ = writeln!(
        program,
        "    with h5by.File(\"layouts_earliest.h5\", \"r\") as g:"
    );
    push_try_read_dsets(&mut program, "g", "earliest", earliest_specs);

    let (stdout, _scratch) = run_baryon(
        "hdf5_layouts",
        &program,
        &["layouts.h5", "layouts_earliest.h5"],
    )
    .expect("run hdf5_layouts");
    let map = parse_cases(&stdout);
    let mut results = Vec::new();
    let latest_names: Vec<&str> = latest_specs.iter().map(|&(n, _, _)| n).collect();
    let earliest_names: Vec<&str> = earliest_specs.iter().map(|&(n, _, _)| n).collect();
    check_dataset_map(
        &mut results,
        &map,
        "latest",
        &layouts["latest"],
        &latest_names,
    );
    check_dataset_map(
        &mut results,
        &map,
        "earliest",
        &layouts["earliest"],
        &earliest_names,
    );
    assert_oracle_results("hdf5::layouts", KNOWN_LAYOUTS, &results);
}
