//! HDF5 files whose groups are linked more than once by hard links, built and run: `h5by`
//! reads each group once and finds it under every path, as h5py does; and slices at the least
//! `i64`. The files were written by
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

/// The names of an object's attributes are walked where they are listed: in a `for` loop, a
/// comprehension and a call that takes any iterable. Before, `attrs` there was reported as no field
/// of the object.
#[test]
fn h5by_walks_the_names_of_attributes() {
    let program = "\
import h5by


def main() -> Raises[None, OSError | KeyError]:
    f = h5by.File(\"shared.h5\")
    bottom: h5by.Group = f[\"g3/b/a/b\"]
    for name in bottom.attrs.keys():
        value: int = bottom.attrs[name]
        print(name, value)
    print(sorted(bottom.attrs.keys()), [len(name) for name in f[\"g0/d\"].attrs.keys()])
    for name in f.attrs.keys():
        print(name)
";
    let (output, _) = run("h5by_attribute_names", program).unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "x 1\n['x'] []\n");
}

/// The least `i64` as a slice's stop picks nothing and as a step is refused, where each was read
/// as a part left out (roadmap 1.9.1355, issue #1966). The message of the step is one off.
#[test]
fn h5by_slices_at_the_least_int_pick_nothing() {
    let program = "\
import h5by


def main() -> Raises[None, OSError | KeyError | IndexError | ValueError]:
    f = h5by.File(\"earliest.h5\")
    least: i64 = -9223372036854775807 - 1
    stop: Array[i64, 1] = f[\"count\"][0:least]
    start: Array[i64, 1] = f[\"count\"][least:]
    print(stop, start)
    try:
        step: Array[i64, 1] = f[\"count\"][0:3:least]
        print(step)
    except ValueError as error:
        print(error.message)
";
    let (output, _) = run("h5by_least", program).unwrap();
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "[] [ 7 -8  9]\nStep must be >= 1 (got -9223372036854775807)\n"
    );
}
