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
//! - A *borrow* is one way to hold a value without owning it: a field, an element, a loop's
//!   variable ([`BORROWS`]).
//!
//! Each pair is a function that borrows its values from its caller, and the caller reads them all
//! again afterwards. The compiler may refuse a pair, which is safe. A pair it accepts runs under
//! Valgrind as a site of the ownership sweep ([`run_sites`]), so a value taken from its owner is a
//! read of freed memory or a second free, and fails the test.
//!
//! The list cannot fall behind the language. Three tests compare it with what the compiler itself
//! knows: every kind of syntax ([`every_kind_of_syntax_is_listed`]), every built-in name
//! ([`every_built_in_function_is_listed`]) and every method of a list, a dict and a set
//! ([`every_method_is_listed`]). A new one of any of these fails until it has a place, or a line
//! that says why it takes no value.

use super::ownership::KINDS;
use super::ownership_program::{Site, run_sites};
use super::{BARYON, package, stderr};
use database::BUILTINS;
use source::FileId;
use std::collections::BTreeSet;
use std::io;
use std::process::Command;

/// The places, one file per theme.
const PLACES: &[&str] = &[
    include_str!("../fixtures/borrowed_values/expressions.byn"),
    include_str!("../fixtures/borrowed_values/built_ins.byn"),
    include_str!("../fixtures/borrowed_values/containers.byn"),
    include_str!("../fixtures/borrowed_values/statements.byn"),
    include_str!("../fixtures/borrowed_values/calls.byn"),
];

/// The types and functions the places use.
const PRELUDE: &str = include_str!("../fixtures/borrowed_values/prelude.byn");

/// The site that holds [`PRELUDE`], without which no place builds.
const PRELUDE_SITE: &str = "places_prelude";

/// Every way a place's value is borrowed: its name, the loop around the place if there is one,
/// and the expression that replaces `BORROWED`.
const BORROWS: [(&str, Option<&str>, &str); 3] = [
    ("field", None, "b.item"),
    ("element", None, "xs[0]"),
    ("loop_variable", Some("for x in xs:"), "x"),
];

/// The fewest pairs a kind's program may build, of about 600. Most of the others move a value out
/// of its owner, which the compiler refuses; a struct builds about 90. Fewer means the harness,
/// not the compiler, has gone wrong.
const MINIMUM_BUILT: usize = 70;

/// One place that takes a value: a `# place:` block.
struct Place {
    /// The block's name, which names its functions.
    name: &'static str,
    /// Whether the block returns the value, so its function's result is the swept type.
    returns: bool,
    /// The block's lines.
    lines: Vec<&'static str>,
}

/// Every place in [`PLACES`], in file order. A block starts at a line `# place: <name>`, followed
/// by ` returns` when it returns the value, and ends at an empty line.
fn places() -> Vec<Place> {
    let mut places: Vec<Place> = Vec::new();
    for line in PLACES.iter().flat_map(|file| file.lines()) {
        if let Some(marker) = line.strip_prefix("# place: ") {
            let (name, returns) = match marker.strip_suffix(" returns") {
                Some(name) => (name, true),
                None => (marker, false),
            };
            places.push(Place {
                name,
                returns,
                lines: Vec::new(),
            });
        } else if !line.is_empty()
            && !line.starts_with('#')
            && let Some(place) = places.last_mut()
        {
            place.lines.push(line);
        }
    }
    places
}

/// The site for `place` given the value borrowed as `borrow` says: a function that borrows, and
/// the site's own function, which owns the values and reads them again after the call.
fn site(place: &Place, (borrow, around, expression): (&str, Option<&str>, &str)) -> Site {
    let name = format!("{}__{borrow}", place.name);
    let result = if place.returns { " -> ITEM" } else { "" };
    let mut lines = vec![format!(
        "def {name}__borrows(n: int, b: Holder[ITEM], xs: list[ITEM]){result}:"
    )];
    let mut indent = "    ";
    if let Some(around) = around {
        lines.push(format!("{indent}{around}"));
        indent = "        ";
    }
    for line in &place.lines {
        let line = line.replace("BORROWED", expression);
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
            &format!("        {name}__borrows(n, b, xs)"),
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

/// Runs every place with every borrow for the kind of value called `kind` in [`KINDS`].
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
fn sweep(kind: &str) -> io::Result<()> {
    let Some(known) = KINDS.iter().find(|known| known.name == kind) else {
        return Err(io::Error::other(format!("no kind is called `{kind}`")));
    };
    let mut sites = vec![Site {
        name: PRELUDE_SITE.to_owned(),
        once: false,
        text: PRELUDE.to_owned(),
    }];
    for place in places() {
        sites.extend(BORROWS.iter().map(|&borrow| site(&place, borrow)));
    }
    let package = format!("borrowed-values-{kind}");
    let skipped = run_sites(known, &package, &sites, MINIMUM_BUILT)?;
    assert!(
        !skipped.iter().any(|name| name == PRELUDE_SITE),
        "the prelude does not build for `{kind}`"
    );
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

/// The kinds of syntax no place uses, by the reason each takes no value the program borrows.
const SYNTAX_WITHOUT_PLACE: &[(&str, &[&str])] = &[
    (
        "a definition or a declaration, whose parts are places of their own",
        &[
            "Alias",
            "ClassDefinition",
            "Decorator",
            "DoubleStarParameter",
            "Global",
            "Import",
            "ImportFrom",
            "Nonlocal",
            "ParameterSpecification",
            "StarParameter",
            "TypeAlias",
            "TypeParameters",
            "TypeVariable",
            "TypeVariableTuple",
        ],
    ),
    (
        "a value of its own, with nothing inside",
        &[
            "BytesLiteral",
            "Ellipsis",
            "False",
            "Float",
            "Imaginary",
            "True",
        ],
    ),
    ("a jump", &["Break", "Continue"]),
    ("not in the language", &["Await", "TemplateString"]),
    ("what the parser puts where it found an error", &["Missing"]),
];

/// The built-in names no place calls, by the reason each takes no value the program borrows.
const BUILT_INS_WITHOUT_PLACE: &[(&str, &[&str])] = &[
    (
        "makes a number from a number, which is copied",
        &[
            "complex128",
            "complex64",
            "f32",
            "f64",
            "i16",
            "i32",
            "i64",
            "i8",
            "u16",
            "u32",
            "u64",
            "u8",
        ],
    ),
    (
        "a type or a trait, named in annotations and class headers",
        &[
            "Borrow",
            "Callable",
            "Copy",
            "Dyn",
            "Embed",
            "Enum",
            "Exception",
            "File",
            "Final",
            "Fixed",
            "Float",
            "Hashable",
            "InOut",
            "Number",
            "Owned",
            "Protocol",
            "Quantity",
            "Raises",
            "Self",
            "Struct",
            "VectorSpace",
            "Warning",
        ],
    ),
    (
        "a decorator or a block, which holds statements",
        &[
            "bench",
            "builtin",
            "default_types",
            "elementwise",
            "layout",
            "property",
            "simd",
            "test",
            "unsafe",
        ],
    ),
    (
        "copies what it is given: the rows of frames, the name of a unit, a prompt",
        &["concat", "def_unit", "input"],
    ),
];

/// The methods of a list, a dict and a set that no place calls.
const METHODS_WITHOUT_PLACE: &[(&str, &[&str])] = &[("takes no argument", &["clear", "reverse"])];

/// Every kind of syntax is in a place, or in [`SYNTAX_WITHOUT_PLACE`], never both. The kinds are
/// read from the source of `SyntaxKind`, so a new one is found without a change here.
#[test]
fn every_kind_of_syntax_is_listed() {
    let source = include_str!("../../../syntax/src/kind.rs");
    let (_, variants) = source.split_once("pub enum SyntaxKind {").unwrap();
    let (variants, _) = variants.split_once("\n}").unwrap();
    let kinds: BTreeSet<String> = variants
        .lines()
        .filter_map(|line| line.trim().strip_suffix(','))
        .filter(|line| line.chars().all(char::is_alphanumeric))
        .map(str::to_owned)
        .collect();
    let blocks: Vec<String> = places()
        .iter()
        .map(|place| {
            let body = place.lines.join(
                "
    ",
            );
            format!(
                "def {}():
    {body}
",
                place.name
            )
        })
        .collect();
    let text = blocks.join(
        "
",
    );
    let parsed = parser::parse(FileId::from_index(0), &text);
    let used: BTreeSet<String> = parsed
        .tree()
        .nodes()
        .iter()
        .map(|node| format!("{:?}", node.kind()))
        .collect();
    compare("kinds of syntax", &kinds, &used, SYNTAX_WITHOUT_PLACE);
}

/// Every built-in name is called in a place, or is in [`BUILT_INS_WITHOUT_PLACE`], never both.
#[test]
fn every_built_in_function_is_listed() {
    let names: BTreeSet<String> = BUILTINS.iter().map(|&name| name.to_owned()).collect();
    let used = called("");
    compare("built-in names", &names, &used, BUILT_INS_WITHOUT_PLACE);
}

/// Every method of a list, a dict and a set is called in a place, or is in
/// [`METHODS_WITHOUT_PLACE`], never both. The methods are the ones the compiler names when a
/// program calls one that does not exist.
#[test]
fn every_method_is_listed() -> io::Result<()> {
    let program = "def main():\n    [1].nothing()\n    {1: 2}.nothing()\n    {1}.nothing()\n";
    let directory = package("borrowed-values-methods", &[("main.byn", program)])?;
    let output = Command::new(BARYON)
        .arg("check")
        .arg(directory.join("package"))
        .output()?;
    let errors = stderr(&output);
    let mut methods = BTreeSet::new();
    let mut notes = 0;
    for note in errors.lines().filter(|line| line.contains("= note: a ")) {
        notes += 1;
        // The names in backquotes, up to what the note says of other uses.
        let (names, _) = note.split_once(", and ").unwrap_or((note, ""));
        methods.extend(names.split('`').skip(1).step_by(2).map(str::to_owned));
    }
    assert_eq!(notes, 3, "one note for each container:\n{errors}");
    compare("methods", &methods, &called("."), METHODS_WITHOUT_PLACE);
    Ok(())
}

/// The names the places call: those written `name(` right after `before`, or, when `before` is
/// empty, not after a `.`.
fn called(before: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for line in places().iter().flat_map(|place| &place.lines) {
        for (end, _) in line.match_indices('(') {
            let head = &line[..end];
            let name = head
                .rsplit(|letter: char| !letter.is_alphanumeric() && letter != '_')
                .next()
                .unwrap_or_default();
            let method = head[..head.len() - name.len()].ends_with('.');
            if method == (before == ".") {
                names.insert(name.to_owned());
            }
        }
    }
    names
}

/// Checks that each of `all` is in exactly one of `used` and `excused`, and that `excused` names
/// nothing else.
///
/// # Panics
///
/// Panics, failing the test, with the names that are in neither or in both.
fn compare(
    what: &str,
    all: &BTreeSet<String>,
    used: &BTreeSet<String>,
    excused: &[(&str, &[&str])],
) {
    let excused: BTreeSet<String> = excused
        .iter()
        .flat_map(|(_, names)| *names)
        .map(|&name| name.to_owned())
        .collect();
    let missing: Vec<&String> = all
        .iter()
        .filter(|name| !used.contains(*name) && !excused.contains(*name))
        .collect();
    assert!(
        missing.is_empty(),
        "these {what} have no place in tests/fixtures/borrowed_values: {missing:?}"
    );
    let stale: Vec<&String> = excused
        .iter()
        .filter(|name| used.contains(*name) || !all.contains(*name))
        .collect();
    assert!(
        stale.is_empty(),
        "these {what} are excused and need not be: {stale:?}"
    );
}
