//! The ownership sweep (roadmap 1.18.2): every kind of value that owns memory, crossed with every
//! place a program can own, borrow, move or drop one, built and run under Valgrind.
//!
//! Each hand-written test elsewhere checks one program, and its values are often string
//! literals, which are never freed (decision 0022), so a double free or a use after free of a
//! literal shows nothing. The sweep closes that gap by generating the programs instead:
//!
//! - A *kind* is a type that owns memory, such as `str` built at run time, `list[str]`, a dict,
//!   a set, an `Array`, a struct with a `str` and a list, a union of structs, a tuple, or a struct that
//!   holds itself (decision 0076). Every value a kind makes is new, built from a number, never a
//!   literal.
//! - A *site* is one place values go through: a temporary borrowed by a call, a conditional
//!   expression, a loop over a temporary list, an `Owned` parameter, a `raise` with locals alive,
//!   and so on. Sites are Baryon functions in `tests/fixtures/ownership/`, written once against
//!   the placeholder type `ITEM`.
//!
//! Each kind gets one program: the prelude, the kind's `show`, `size` and `make`, and every site
//! with `ITEM` replaced by the kind's type, each called from `main` after printing its name. One
//! program per kind, not per site, keeps the sweep to seventeen builds.
//!
//! A site the compiler does not build yet for a kind, such as `copy()` of a list of structs, is
//! reported by `baryon build` as not lowered or as a type error. The test drops each site the
//! build names and builds again, so the sweep grows by itself as the compiler builds more. A
//! site in [`KNOWN`] fails today with a bug that has an owner; it is left out until the fix
//! lands, and the fix deletes its entry.
//!
//! The program then runs under Valgrind when `valgrind` is on the search path (Linux), which
//! must report no invalid read, write or free, no use of uninitialised memory and no memory
//! definitely lost. Without Valgrind (macOS) the program still runs, and must exit with status 0
//! and print every site's name, so a double free that the system allocator catches fails here
//! too.

use super::ownership_program::{DEVICE_ARRAY, Kind, Site, run_sites};
use std::io;

/// Every kind the sweep covers: text, lists, dicts, sets and arrays, structs, unions and tuples that
/// hold them, an optional, containers nested two deep, a struct whose class has `__del__`
/// (decision 0063), alone and in a list, a generic `Copy` struct holding a list, which moves
/// (decision 0090), and an array on a GPU (decision 0093), whose program builds everywhere and
/// runs where there is one.
pub(super) const KINDS: &[Kind] = &[
    Kind {
        name: "str",
        annotation: "str",
        new: r#"f"s{@}""#,
        show: &["print(v)"],
        size: "len(v)",
    },
    Kind {
        name: "list-str",
        annotation: "list[str]",
        new: r#"[f"a{@}", f"b{@}"]"#,
        show: &["print(len(v), v[0], v[-1])"],
        size: "len(v)",
    },
    Kind {
        name: "list-int",
        annotation: "list[int]",
        new: "[@, @ + 1]",
        show: &["print(len(v), v[0])"],
        size: "len(v)",
    },
    Kind {
        name: "dict",
        annotation: "dict[str, str]",
        new: r#"{f"k{@}": f"v{@}"}"#,
        show: &["for key in v:", "    print(key, v[key])"],
        size: "len(v)",
    },
    Kind {
        name: "array",
        annotation: "Array[f64, 1]",
        new: "Array.ones(@ + 2)",
        show: &["print(v.sum())"],
        size: "len(v)",
    },
    Kind {
        name: "struct",
        annotation: "Rec",
        new: r#"Rec(f"r{@}", [f"t{@}"])"#,
        show: &["print(v.name, len(v.tags), v.tags[0])"],
        size: "len(v.tags)",
    },
    Kind {
        name: "union",
        annotation: "Shape",
        new: "make_shape(@)",
        show: &[
            "match v:",
            "    case Circle():",
            "        print(\"circle\")",
            "    case Square(count):",
            "        print(count)",
        ],
        size: "1",
    },
    Kind {
        name: "optional",
        annotation: "str | None",
        new: r#"f"o{@}""#,
        show: &[
            "if v is not None:",
            "    print(v)",
            "else:",
            "    print(\"none\")",
        ],
        size: "1",
    },
    Kind {
        name: "nested-list",
        annotation: "list[list[str]]",
        new: r#"[[f"n{@}"], [f"m{@}", f"p{@}"]]"#,
        show: &["print(len(v), v[1][1])"],
        size: "len(v)",
    },
    Kind {
        name: "dict-of-lists",
        annotation: "dict[str, list[str]]",
        new: r#"{f"d{@}": [f"e{@}"]}"#,
        show: &["for key in v:", "    print(key, v[key][0])"],
        size: "len(v)",
    },
    Kind {
        name: "list-of-structs",
        annotation: "list[Rec]",
        new: r#"[Rec(f"l{@}", [f"u{@}"])]"#,
        show: &["print(v[0].name, v[0].tags[0])"],
        size: "len(v)",
    },
    Kind {
        name: "destructor",
        annotation: "Closer",
        new: r#"Closer(f"c{@}", [f"x{@}"])"#,
        show: &["print(v.name, len(v.tags), v.tags[0])"],
        size: "len(v.tags)",
    },
    Kind {
        name: "list-of-destructors",
        annotation: "list[Closer]",
        new: r#"[Closer(f"h{@}", [f"y{@}"]), Closer(f"i{@}", [])]"#,
        show: &["print(len(v), v[0].name, v[0].tags[0])"],
        size: "len(v)",
    },
    Kind {
        name: "tuple",
        annotation: "tuple[str, list[str]]",
        new: r#"(f"t{@}", [f"w{@}"])"#,
        show: &["print(v[0], v[1][0])"],
        size: "len(v[1])",
    },
    Kind {
        name: "tree",
        annotation: "Tree",
        new: r#"Tree(f"r{@}", [Tree(f"k{@}", []), Tree(f"j{@}", [Tree(f"g{@}", [])])])"#,
        show: &["print(v.name, len(v.kids), v.kids[1].kids[0].name)"],
        size: "len(v.kids)",
    },
    Kind {
        name: "linked-list",
        annotation: "Link",
        new: r#"Link(f"a{@}", Link(f"b{@}", Link(f"z{@}", None)))"#,
        show: &[
            "print(v.name)",
            "match v.next:",
            "    case None:",
            "        print(\"end\")",
            "    case rest:",
            "        print(rest.name)",
        ],
        size: "1",
    },
    Kind {
        name: "boxed-optional",
        annotation: "Link | None",
        new: r#"Link(f"o{@}", Link(f"p{@}", None))"#,
        show: &[
            "if v is not None:",
            "    print(v.name)",
            "else:",
            "    print(\"none\")",
        ],
        size: "1",
    },
    Kind {
        name: "copy-struct-of-list",
        annotation: "Weighed[list[str]]",
        new: r#"Weighed([f"q{@}", f"s{@}"], 0.5)"#,
        show: &["print(len(v.value), v.value[0], v.weight)"],
        size: "len(v.value)",
    },
    Kind {
        name: "set",
        annotation: "set[str]",
        new: r#"{f"k{@}", f"j{@}"}"#,
        show: &["for name in v:", "    print(name)"],
        size: "len(v)",
    },
    Kind {
        name: DEVICE_ARRAY,
        annotation: "DeviceArray[f64, 1]",
        new: "on_device(@)",
        show: &["print(len(v))"],
        size: "len(v)",
    },
    Kind {
        name: "json-value",
        annotation: "json.Value",
        new: "from_json(@)",
        show: &["print(v)", "print(\"name\" in v)"],
        size: "len(v)",
    },
    Kind {
        name: "large-struct",
        annotation: "Large",
        new: "make_large(@)",
        show: &[
            "print(v.name, v.tags[0], v.pair[1], len(v.table), v.maybe)",
            "print(v.deep[0][0], v.parts[0].tags[0])",
        ],
        size: "len(v.tags)",
    },
];

/// The sites, one file per theme.
const SITES: &[&str] = &[
    include_str!("../fixtures/ownership/values.byn"),
    include_str!("../fixtures/ownership/conditional_parts.byn"),
    include_str!("../fixtures/ownership/loops.byn"),
    include_str!("../fixtures/ownership/containers.byn"),
    include_str!("../fixtures/ownership/sets.byn"),
    include_str!("../fixtures/ownership/calls.byn"),
    include_str!("../fixtures/ownership/call_fields.byn"),
    include_str!("../fixtures/ownership/errors.byn"),
    include_str!("../fixtures/ownership/managers.byn"),
    include_str!("../fixtures/ownership/files.byn"),
    include_str!("../fixtures/ownership/building.byn"),
    include_str!("../fixtures/ownership/operators.byn"),
    include_str!("../fixtures/ownership/quantities.byn"),
    include_str!("../fixtures/ownership/items.byn"),
    include_str!("../fixtures/ownership/appending.byn"),
    include_str!("../fixtures/ownership/lambdas.byn"),
    include_str!("../fixtures/ownership/text_elements.byn"),
    include_str!("../fixtures/ownership/kept.byn"),
];

/// Sites that fail today for every kind, each with the bug and who owns its fix. They are left
/// out of the sweep until the fix lands; the pull request with the fix deletes the entry, and
/// the sweep then checks the site for every kind. Empty while no bug the sweep found is open.
const KNOWN: &[(&str, &str)] = &[];

/// Every site in [`SITES`], in file order. A block starts at a line `# site: <name>`, followed
/// by ` once` for a site that does not depend on the kind.
fn sites() -> Vec<Site> {
    let mut sites: Vec<Site> = Vec::new();
    for file in SITES {
        for line in file.lines() {
            if let Some(marker) = line.strip_prefix("# site: ") {
                let mut words = marker.split_whitespace();
                let name = words.next().unwrap_or_default().to_owned();
                let once = words.next() == Some("once");
                sites.push(Site {
                    name,
                    once,
                    text: String::new(),
                });
            }
            if let Some(site) = sites.last_mut() {
                site.text.push_str(line);
                site.text.push('\n');
            }
        }
    }
    sites
}

/// The fewest sites a kind's program may build. Most kinds build about 90 of the 108; the
/// optional builds about 50, since borrowing a `str | None` is not built yet. Fewer means the
/// harness, not the compiler, has gone wrong.
const MINIMUM_BUILT: usize = 40;

/// Sweeps the kind at `index` of [`KINDS`] through every site that applies to it.
///
/// # Errors
///
/// Fails when the scratch package cannot be written or a program cannot be started.
///
/// # Panics
///
/// Panics, failing the test, as [`run_sites`] does.
fn sweep(index: usize) -> io::Result<()> {
    let kind = &KINDS[index];
    let all: Vec<Site> = sites()
        .into_iter()
        .filter(|site| !site.once || index == 0)
        .filter(|site| KNOWN.iter().all(|(name, _)| *name != site.name))
        .collect();
    run_sites(
        kind,
        &format!("ownership-{}", kind.name),
        &all,
        MINIMUM_BUILT,
    )?;
    Ok(())
}

/// One test per kind, so the kinds build and run in parallel.
macro_rules! sweeps {
    ($($test:ident => $index:expr,)*) => {
        $(
            #[doc = concat!("Sweeps the kind at position ", stringify!($index), " of [`KINDS`].")]
            #[test]
            fn $test() {
                sweep($index).unwrap();
            }
        )*
    };
}

sweeps! {
    ownership_of_str => 0,
    ownership_of_list_of_str => 1,
    ownership_of_list_of_int => 2,
    ownership_of_dict => 3,
    ownership_of_array => 4,
    ownership_of_struct => 5,
    ownership_of_union => 6,
    ownership_of_optional => 7,
    ownership_of_nested_list => 8,
    ownership_of_dict_of_lists => 9,
    ownership_of_list_of_structs => 10,
    ownership_of_destructor => 11,
    ownership_of_list_of_destructors => 12,
    ownership_of_tuple => 13,
    ownership_of_tree => 14,
    ownership_of_linked_list => 15,
    ownership_of_boxed_optional => 16,
    ownership_of_copy_struct_of_list => 17,
    ownership_of_set => 18,
    ownership_of_device_array => 19,
    ownership_of_json_value => 20,
    ownership_of_large_struct => 21,
}

/// The kinds and the test functions agree: one test per kind.
#[test]
fn every_kind_has_a_test() {
    assert_eq!(KINDS.len(), 22);
    assert!(sites().len() > 100);
    assert!(
        KNOWN
            .iter()
            .all(|(name, _)| sites().iter().any(|site| site.name == *name)),
        "a known failure names no site"
    );
}
