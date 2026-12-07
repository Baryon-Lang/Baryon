//! Differential tests for `h5by` nested/dense groups, link paths, and hard/soft links
//! against `h5py` (`3.16.0` / `HDF5 2.0.0`).

use super::{
    BARYON_HEX_HELPERS, check_eq, format_py_str_list, load_manifest, parse_cases, run_baryon,
};
use crate::known::{KnownMismatch, assert_oracle_results};

/// Known mismatches in `groups_and_links_match_h5py`.
const KNOWN_GROUPS: &[KnownMismatch] = &[
    KnownMismatch {
        case: "latest.root_keys",
        roadmap: "1.9.606",
        summary: "root.keys() drops hard link z_hard_grp (1.9.606) and all soft links soft_dangling/soft_dset/soft_grp (1.9.607)",
    },
    KnownMismatch {
        case: "latest.hard_dset",
        roadmap: "1.9.606",
        summary: "alphabetically earlier hard link a_hard_early causes target_grp/target_dset lookup to raise KeyError",
    },
    KnownMismatch {
        case: "latest.hard_late",
        roadmap: "1.9.606",
        summary: "alphabetically later hard link z_hard_late is dropped by global address deduplication and raises KeyError",
    },
    KnownMismatch {
        case: "latest.soft_dset",
        roadmap: "1.9.607",
        summary: "soft links to datasets are skipped during file walk and raise KeyError",
    },
    KnownMismatch {
        case: "latest.soft_grp",
        roadmap: "1.9.607",
        summary: "soft links to groups are skipped during file walk and raise KeyError",
    },
    KnownMismatch {
        case: "earliest.root_keys",
        roadmap: "1.9.606",
        summary: "root.keys() drops hard link z_hard_grp (1.9.606) and all soft links soft_dangling/soft_dset/soft_grp (1.9.607)",
    },
    KnownMismatch {
        case: "earliest.hard_dset",
        roadmap: "1.9.606",
        summary: "alphabetically earlier hard link a_hard_early causes target_grp/target_dset lookup to raise KeyError",
    },
    KnownMismatch {
        case: "earliest.hard_late",
        roadmap: "1.9.606",
        summary: "alphabetically later hard link z_hard_late is dropped by global address deduplication and raises KeyError",
    },
    KnownMismatch {
        case: "earliest.soft_dset",
        roadmap: "1.9.607",
        summary: "soft links to datasets are skipped during file walk and raise KeyError",
    },
    KnownMismatch {
        case: "earliest.soft_grp",
        roadmap: "1.9.607",
        summary: "soft links to groups are skipped during file walk and raise KeyError",
    },
];

/// Baryon test body for [`groups_and_links_match_h5py`].
const GROUPS_BODY: &str = r#"
def check_file(path: str, tag: str) -> Raises[None, OSError | KeyError | IndexError | ValueError]:
    with h5by.File(path, "r") as f:
        print(f"CASE\t{tag}.root_keys\t{f.keys()}")
        print(f"CASE\t{tag}.empty_keys\t{f['empty_grp'].keys()}")
        dense: h5by.Group = f["nested_outer/dense_grp"]
        print(f"CASE\t{tag}.dense_keys\t{dense.keys()}")
        leaf1: Array[i32, 1] = f["/deep/b/c/d/leaf"][...]
        leaf2: Array[i32, 1] = f["deep"]["b"]["c"]["d"]["leaf"][...]
        print(f"CASE\t{tag}.deep_leaf\t{hex_bytes(leaf1.tobytes())}=={hex_bytes(leaf2.tobytes())}")
        d_sub: h5by.Group = f["deep"]
        print(f"CASE\t{tag}.in_nested\t{'deep/b/c' in f} {'/deep/b/c' in f} {'b/c' in d_sub} {'missing/x' not in f}")
        print(f"CASE\t{tag}.in_attr\t{'s_vlen_unicode' in f.attrs} {'nope' not in f.attrs}")

        try:
            hd: Array[i32, 1] = f["target_grp/target_dset"][...]
            print(f"CASE\t{tag}.hard_dset\t{hex_bytes(hd.tobytes())}")
        except KeyError as e:
            print(f"CASE\t{tag}.hard_dset\tERR\tKeyError\t{e.message}")
        try:
            he: Array[i32, 1] = f["a_hard_early"][...]
            print(f"CASE\t{tag}.hard_early\t{hex_bytes(he.tobytes())}")
        except KeyError as e:
            print(f"CASE\t{tag}.hard_early\tERR\tKeyError\t{e.message}")
        try:
            hl: Array[i32, 1] = f["z_hard_late"][...]
            print(f"CASE\t{tag}.hard_late\t{hex_bytes(hl.tobytes())}")
        except KeyError as e:
            print(f"CASE\t{tag}.hard_late\tERR\tKeyError\t{e.message}")
        try:
            sd: Array[i32, 1] = f["soft_dset"][...]
            print(f"CASE\t{tag}.soft_dset\t{hex_bytes(sd.tobytes())}")
        except KeyError as e:
            print(f"CASE\t{tag}.soft_dset\tERR\tKeyError\t{e.message}")
        try:
            sg: h5by.Group = f["soft_grp"]
            print(f"CASE\t{tag}.soft_grp\t{sg.keys()}")
        except KeyError as e:
            print(f"CASE\t{tag}.soft_grp\tERR\tKeyError\t{e.message}")


def main() -> Raises[None, OSError | KeyError | IndexError | ValueError]:
    check_file("edges.h5", "latest")
    check_file("edges_earliest.h5", "earliest")
"#;

/// Tests deeply nested groups, empty groups, nested dense groups (`libver="latest"` and
/// `earliest`), leading `/` paths, `in`/`not in`, hard links, and soft links.
#[test]
fn groups_and_links_match_h5py() {
    let oracle = load_manifest("edges.json").expect("read edges.json");
    let groups = &oracle["groups"];
    let program = format!("import h5by\n\n{BARYON_HEX_HELPERS}\n{GROUPS_BODY}");
    let (stdout, _scratch) =
        run_baryon("hdf5_groups", &program, &["edges.h5", "edges_earliest.h5"])
            .expect("run hdf5_groups");
    let map = parse_cases(&stdout);
    let mut results = Vec::new();
    let expected_root_keys = format_py_str_list(&groups["root_keys"]);
    let expected_dense_keys = format_py_str_list(&groups["nested_dense_keys"]);
    let expected_soft_grp = format_py_str_list(&groups["soft_grp_keys"]);
    let expected_hard = groups["hard_dset_hex"].as_str().expect("hex");
    let expected_soft = groups["soft_dset_hex"].as_str().expect("hex");

    for tag in ["latest", "earliest"] {
        check_eq(
            &mut results,
            &map,
            &format!("{tag}.root_keys"),
            &expected_root_keys,
        );
        check_eq(&mut results, &map, &format!("{tag}.empty_keys"), "[]");
        check_eq(
            &mut results,
            &map,
            &format!("{tag}.dense_keys"),
            &expected_dense_keys,
        );
        check_eq(
            &mut results,
            &map,
            &format!("{tag}.deep_leaf"),
            "0a00000014000000==0a00000014000000",
        );
        check_eq(
            &mut results,
            &map,
            &format!("{tag}.in_nested"),
            "True True True True",
        );
        check_eq(&mut results, &map, &format!("{tag}.in_attr"), "True True");
        check_eq(
            &mut results,
            &map,
            &format!("{tag}.hard_dset"),
            expected_hard,
        );
        check_eq(
            &mut results,
            &map,
            &format!("{tag}.hard_early"),
            expected_hard,
        );
        check_eq(
            &mut results,
            &map,
            &format!("{tag}.hard_late"),
            expected_hard,
        );
        check_eq(
            &mut results,
            &map,
            &format!("{tag}.soft_dset"),
            expected_soft,
        );
        check_eq(
            &mut results,
            &map,
            &format!("{tag}.soft_grp"),
            &expected_soft_grp,
        );
    }
    assert_oracle_results("hdf5::groups", KNOWN_GROUPS, &results);
}
