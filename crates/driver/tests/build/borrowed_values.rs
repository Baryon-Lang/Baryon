//! The borrowed-value sweep (roadmap 1.18.6): every place that takes a value, given a value the
//! program only borrows.
//!
//! `next((star.name for star in stars), "none")` once freed a text twice: `next` kept the name,
//! and the list it was borrowed from still owned it (issue #2976). An element of an array of texts
//! stored into its neighbour did the same (issue #2966). Both are one kind of fault, a place that
//! takes a value and does not ask whether the value may be taken, so this test lists the places
//! instead of waiting for the next one:
//!
//! - A *place* is one way a program can take a value: an item of a display, the default of
//!   `dict.get`, a branch of a conditional expression, a `return`. Each is a `# place:` block in
//!   `tests/fixtures/borrowed_values/`, written against `BORROWED`, the value, and `NEW1` and
//!   `NEW2`, two new ones.
//! - A *way* fills a place ([`WAYS`]). Three borrow the value: a field, an element, a loop's
//!   variable. Two raise an error halfway: the value itself, or the one after it, when the place
//!   may have taken the first already and must free it once on the way out.
//!
//! Each pair is a function that borrows its values from its caller, and the caller catches the
//! error and reads all its values again afterwards. The compiler may refuse a pair, which is
//! safe. A pair it accepts runs under Valgrind as a site of the ownership sweep ([`run_sites`]),
//! so a value taken from its owner is a read of freed memory or a second free, and fails the
//! test.
//!
//! The places, and the tests that compare their list with the compiler, are in
//! `borrowed_value_places.rs`.

use super::borrowed_value_places::{Place, places};
use super::ownership::KINDS;
use super::ownership_program::{Site, run_sites};
use std::collections::BTreeSet;
use std::io;

/// The types and functions the places use.
const PRELUDE: &str = include_str!("../fixtures/borrowed_values/prelude.byn");

/// The site that holds [`PRELUDE`], without which no place builds.
const PRELUDE_SITE: &str = "places_prelude";

/// One way to fill a place.
struct Way {
    /// The way's name, the second half of its sites' names.
    name: &'static str,
    /// The loop around the place, if there is one.
    around: Option<&'static str>,
    /// The expression that replaces `BORROWED`.
    value: &'static str,
    /// The expression that replaces `NEW2`, which is left for [`run_sites`] when `None`.
    new: Option<&'static str>,
}

/// Every way a place is filled: three that borrow the value, and two that raise halfway. In
/// `raises` the value itself raises. In `raises_after` it is a new one, which the place has taken
/// when `NEW2` after it raises, so it must be freed on the way out, once.
const WAYS: [Way; 5] = [
    Way {
        name: "field",
        around: None,
        value: "b.item",
        new: None,
    },
    Way {
        name: "element",
        around: None,
        value: "xs[0]",
        new: None,
    },
    Way {
        name: "loop_variable",
        around: Some("for x in xs:"),
        value: "x",
        new: None,
    },
    Way {
        name: "raises",
        around: None,
        value: "make_or_raise(n)",
        new: None,
    },
    Way {
        name: "raises_after",
        around: None,
        value: "NEW1",
        new: Some("make_or_raise(n)"),
    },
];

/// The fewest pairs a kind's program may build, of about 1,050. Most of the others move a value out
/// of its owner, which the compiler refuses; a struct builds about 130. Fewer means the harness,
/// not the compiler, has gone wrong.
const MINIMUM_BUILT: usize = 100;

/// The site for `place` filled as `way` says: a function that holds the place, and the site's own
/// function, which owns the values, catches the error and reads the values again after the call.
fn site(place: &Place, way: &Way) -> Site {
    let name = format!("{}__{}", place.name, way.name);
    let result = if place.returns { "ITEM" } else { "None" };
    let mut lines = vec![format!(
        "def {name}__filled(n: int, b: Holder[ITEM], xs: list[ITEM]) -> Raises[{result}, Oops]:"
    )];
    let mut indent = "    ";
    if let Some(around) = way.around {
        lines.push(format!("{indent}{around}"));
        indent = "        ";
    }
    for line in &place.lines {
        let line = line.replace("NEW2", way.new.unwrap_or("NEW2"));
        let line = line.replace("BORROWED", way.value);
        lines.push(format!("{indent}{line}"));
    }
    if place.returns {
        lines.push("    return NEW2".to_owned());
    }
    lines.extend(
        [
            "",
            "",
            &format!("def {name}():"),
            "    b = Holder(NEW1)",
            "    xs = [NEW1, NEW2]",
            "    for n in range(2):",
            "        try:",
            &format!("            {name}__filled(n, b, xs)"),
            "        except Oops as error:",
            "            print(error.what)",
            "    show(b.item)",
            "    for x in xs:",
            "        show(x)",
            "",
        ]
        .map(str::to_owned),
    );
    Site {
        name,
        once: false,
        text: lines.join("\n"),
    }
}

/// The site for the imports `place` alone needs. Without the module it is dropped, and the place's
/// sites after it, since they use names it does not define.
fn imports(place: &Place) -> Site {
    let name = format!("{}__imports", place.name);
    let lines = place.imports.join("\n");
    Site {
        text: format!("{lines}\n\n\ndef {name}():\n    pass\n"),
        name,
        once: false,
    }
}

/// Runs every place filled each of `ways` for the kind of value called `kind` in [`KINDS`], in
/// the scratch package `package`, and returns the names of the pairs the compiler refused, of
/// which at least `minimum` must be left.
///
/// # Errors
///
/// Fails when no kind is called `kind`, and when the scratch package cannot be written or a
/// program cannot be started.
///
/// # Panics
///
/// Panics, failing the test, when a pair the compiler accepts frees a value twice, reads a freed
/// one or leaks one.
fn run_places(kind: &str, ways: &[Way], package: &str, minimum: usize) -> io::Result<Vec<String>> {
    let Some(known) = KINDS.iter().find(|known| known.name == kind) else {
        return Err(io::Error::other(format!("no kind is called `{kind}`")));
    };
    let mut sites = vec![Site {
        name: PRELUDE_SITE.to_owned(),
        once: false,
        text: PRELUDE.to_owned(),
    }];
    for place in places() {
        if !place.imports.is_empty() {
            sites.push(imports(&place));
        }
        sites.extend(ways.iter().map(|way| site(&place, way)));
    }
    let skipped = run_sites(known, package, &sites, minimum)?;
    assert!(
        !skipped.iter().any(|name| name == PRELUDE_SITE),
        "the prelude does not build for `{kind}`"
    );
    Ok(skipped)
}

/// Runs every place filled every way of [`WAYS`] for `kind`.
///
/// # Errors
///
/// As [`run_places`].
///
/// # Panics
///
/// As [`run_places`].
fn sweep(kind: &str) -> io::Result<()> {
    let package = format!("borrowed-values-{kind}");
    run_places(kind, &WAYS, &package, MINIMUM_BUILT)?;
    Ok(())
}

/// Text made at run time, which most programs keep in fields and lists.
#[test]
fn borrowed_text() {
    sweep("str").unwrap();
}

/// A list of texts, which has no copy the compiler makes by itself.
#[test]
fn borrowed_list() {
    sweep("list-str").unwrap();
}

/// A struct of a text and a list.
#[test]
fn borrowed_struct() {
    sweep("struct").unwrap();
}

/// A struct with `__del__`, which must run once for each value.
#[test]
fn borrowed_struct_with_destructor() {
    sweep("destructor").unwrap();
}

/// A new value, which every place that builds at all takes.
const NEW_VALUE: Way = Way {
    name: "new",
    around: None,
    value: "NEW1",
    new: None,
};

/// The places that build for none of the kinds [`every_place_builds_with_a_new_value`] tries,
/// each because of what the compiler does not build yet. The sweep fills them all the same, so
/// each is checked from the day it builds. An entry that builds by then does no harm, so the
/// change that builds it may leave it here; take it out when you see it.
const NOT_BUILT_YET: &[&str] = &[
    "and",
    "and_right",
    "bool",
    "counter_of_generator",
    "defaultdict_store",
    "deque_append",
    "deque_appendleft",
    "deque_extend",
    "deque_generator",
    "deque_of",
    "dict_merge",
    "dict_of_generator",
    "dict_unpacked",
    "double_star_arguments",
    "exit_message",
    "extend_generator",
    "filter",
    "format",
    "fromkeys",
    "heappush",
    "heappushpop",
    "heapreplace",
    "insort",
    "join_generator",
    "list_of_generator",
    "list_unpacked",
    "map",
    "match_mapping",
    "match_star",
    "match_subject_kept",
    "max_default",
    "max_generator",
    "max_generator_key",
    "max_two",
    "min_default",
    "min_two",
    "nested_generator",
    "next_no_default",
    "or",
    "or_right",
    "or_shown",
    "percent",
    "reduce",
    "reduce_body",
    "reduce_gives",
    "repr",
    "set_of_generator",
    "sorted_generator",
    "sorted_plain_generator",
    "star_arguments",
    "sum_start",
    "sum_start_keyword",
    "tuple_of_value",
    "unpack_list",
    "unpack_star",
    "walrus",
    "yield",
    "yield_from",
];

/// Every place builds with a new value for some kind, or is in [`NOT_BUILT_YET`]. The sweep
/// itself cannot tell a borrowed value refused from a place with a mistake in it, which would be
/// refused for ever.
#[test]
fn every_place_builds_with_a_new_value() -> io::Result<()> {
    let mut never: BTreeSet<String> = places()
        .iter()
        .map(|place| place.name.to_owned())
        .filter(|name| !NOT_BUILT_YET.contains(&name.as_str()))
        .collect();
    for kind in ["str", "list-str", "struct"] {
        let package = format!("places-with-a-new-{kind}");
        let skipped = run_places(kind, &[NEW_VALUE], &package, 1)?;
        never.retain(|name| skipped.contains(&format!("{name}__{}", NEW_VALUE.name)));
    }
    assert!(never.is_empty(), "these places never build: {never:?}");
    Ok(())
}
