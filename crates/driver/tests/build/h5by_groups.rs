//! HDF5 files whose groups are linked more than once by hard links, built and run: `h5by`
//! reads each group once and finds it under every path, as h5py does. The files were written by
//! h5py, as the fixtures' `README.md` says.

use super::h5by::run;

/// A group linked twice from the next, 21 levels up, opens at once and every path through the
/// links is found; before, the walk took each of the two million paths and hung (roadmap
/// 1.9.1246, Neon's issue #1767). A path through a hard link back to the root is found too. The
/// output is h5py's for the same lookups.
#[test]
fn h5by_finds_a_group_under_every_hard_link_to_it() {
    let program = "\
import h5by


def main() -> Raises[None, OSError | KeyError]:
    f = h5by.File(\"shared.h5\")
    print(len(f.keys()), f[\"g21/a/b/a\"].keys())
    path = \"g21\"
    for _ in range(10):
        path += \"/a/b\"
    path += \"/a/d\"
    deep: Array[i64, 1] = f[path][...]
    bottom: h5by.Group = f[\"g3/b/a/b\"]
    x: int = bottom.attrs[\"x\"]
    print(deep, bottom.name, x, bottom.keys())
    print(\"g3/a/b/a/d\" in f, \"g3/a/c\" in f, \"g3/a\" in f)
    loops = h5by.File(\"links.h5\")
    back: h5by.Group = loops[\"g/back\"]
    print(back.name, back.keys(), \"g/a2\" in back)
    for name in [\"g/back/a\", \"g/back/g/back/g/a2\", \"s/back/s/a2\"]:
        values: Array[i64, 1] = loops[name][...]
        print(values)
    try:
        missing: Array[i64, 1] = loops[\"g/back/b\"][...]
        print(missing)
    except KeyError as error:
        print(error.message)
";
    let (output, _) = run("h5by_groups", program).unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "22 ['a', 'b']\n\
         [1 2] /g3/b/a/b 1 ['d']\n\
         True False True\n\
         /g/back ['a', 'g', 'nowhere', 'outside', 's'] True\n\
         [1 2]\n\
         [1 2]\n\
         [1 2]\n\
         \"Unable to synchronously open object (object 'b' doesn't exist)\"\n"
    );
}
