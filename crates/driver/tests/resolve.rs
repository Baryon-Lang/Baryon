//! Name resolution, end to end: packages of small programs go through the parser, the syntax
//! check and the resolver, and the rendered diagnostics are compared in full.
//!
//! These tests live in the driver because they need two implementations, the parser and the
//! resolver, and only an application crate may depend on both (decision 0001).

use driver::Session;

/// Checks a package of `(path, text)` files and returns every diagnostic, rendered and joined
/// by blank lines. An empty string means the package is clean. A file that cannot be added
/// returns the reason instead, which fails the test's comparison.
fn check(files: &[(&str, &str)]) -> String {
    let mut session = Session::new();
    for (path, text) in files {
        if let Err(error) = session.add_file(*path, *text) {
            return error.to_string();
        }
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// Checks a package of one file, `main.byn`.
fn check_one(text: &str) -> String {
    check(&[("main.byn", text)])
}

#[test]
fn locals_parameters_and_module_names_resolve() {
    let program = r#"
from math import sqrt

SCALE: Final = 2.0
Vec3 = Fixed[f64, (3,)]


class Particle(Struct):
    mass: f64
    position: Vec3

    def energy(self, speed: f64) -> f64:
        return 0.5 * self.mass * speed**2


def norm(v: Vec3) -> f64:
    total = 0.0
    for i in range(3):
        total += v[i] * v[i]
    return sqrt(total) * SCALE


def classify(value: f64) -> str:
    if value < 0.0:
        label = "negative"
    else:
        label = "positive"
    squares = [k * k for k in range(4) if k != value]
    match len(squares):
        case 0:
            other = "none"
        case count:
            other = f"{count}"
    return label + other


def main():
    with unsafe:
        print(norm(Vec3(1.0, 2.0, 3.0)), classify(-1.0))
"#;
    assert_eq!(check_one(program), "");
}

#[test]
fn an_undefined_name_is_reported_where_it_is_read() {
    let program = "def area(radius: f64) -> f64:\n    return PI * radius**2\n";
    assert_eq!(
        check_one(program),
        "error: undefined name `PI`\n --> main.byn:2:12\n  |\n2 |     return PI * radius**2\n  |            ^^ not defined in this scope"
    );
}

#[test]
fn sorted_and_reversed_are_built_in_names() {
    let program = "def main():\n    xs = [3, 1, 2]\n    ys = sorted(xs)\n    for x in reversed(xs):\n        print(x)\n";
    assert_eq!(check_one(program), "");
}

/// `property` is a built-in name (decision 0083), and a program that defines its own
/// `property`, as a function, a local variable or a field, reads its own definition as before:
/// scopes are searched before the built-in names, and a field is read through its value.
#[test]
fn a_program_may_still_name_its_own_property() {
    let program = "def property(x: f64) -> f64:\n    return 2.0 * x\n\n\ndef count() -> i64:\n    total = 0\n    for property in range(3):\n        total += property\n    return total\n\n\nclass Sample(Struct):\n    property: f64\n\n\ndef main():\n    sample = Sample(0.5)\n    print(property(1.5), count(), sample.property)\n";
    assert_eq!(check_one(program), "");
}

#[test]
fn a_method_does_not_see_its_class_body() {
    let program = "class Box(Struct):\n    size: f64\n\n    def volume(self) -> f64:\n        return size**3\n";
    assert_eq!(
        check_one(program),
        "error: undefined name `size`\n --> main.byn:5:16\n  |\n5 |         return size**3\n  |                ^^^^ not defined in this scope"
    );
}

#[test]
fn a_comprehension_variable_stays_in_the_comprehension() {
    let program = "def squares() -> int:\n    values = [k * k for k in range(4)]\n    return k\n";
    assert_eq!(
        check_one(program),
        "error: undefined name `k`\n --> main.byn:3:12\n  |\n3 |     return k\n  |            ^ not defined in this scope"
    );
}

#[test]
fn names_resolve_across_modules() {
    let nbody = "G: Final = 6.674e-11\n\n\ndef step(dt: f64) -> f64:\n    return dt * G\n";
    let main = "import physics.nbody\nimport physics.nbody as nb\nfrom physics.nbody import step, G\nfrom physics import nbody\n\n\ndef main():\n    print(physics.nbody.step(0.1), nb.G, step(G), nbody.step(1.0))\n";
    assert_eq!(
        check(&[("physics/nbody.byn", nbody), ("main.byn", main)]),
        ""
    );
}

/// A name whose import failed is reported once, at the import, not again at each use.
#[test]
fn a_missing_module_or_member_is_reported() {
    let nbody =
        "def step(dt: f64) -> f64:\n    return dt\n\n\ndef _kick() -> f64:\n    return 1.0\n";
    let main = "import physics.nbdy\nfrom physics.nbody import stepp\nfrom physics.nbody import _kick\n\n\ndef main():\n    print(physics.nbody.leap(1.0))\n";
    assert_eq!(
        check(&[("physics/nbody.byn", nbody), ("main.byn", main)]),
        [
            "error: no module named `physics.nbdy`\n --> main.byn:1:8\n  |\n1 | import physics.nbdy\n  |        ^^^^^^^^^^^^ no such module",
            "error: module `physics.nbody` has no `stepp`\n --> main.byn:2:27\n  |\n2 | from physics.nbody import stepp\n  |                           ^^^^^ not defined there\n  = note: did you mean `step`?",
            "error: `_kick` is private to module `physics.nbody`\n --> main.byn:3:27\n  |\n3 | from physics.nbody import _kick\n  |                           ^^^^^ private name\n  = note: a name starting with `_` can only be used in its own module",
        ]
        .join("\n\n")
    );
}

#[test]
fn a_member_read_through_a_module_is_checked() {
    let nbody = "def step(dt: f64) -> f64:\n    return dt\n";
    let main = "import physics.nbody as nb\n\n\ndef main():\n    print(nb.leap(1.0))\n";
    assert_eq!(
        check(&[("physics/nbody.byn", nbody), ("main.byn", main)]),
        "error: module `physics.nbody` has no `leap`\n --> main.byn:5:14\n  |\n5 |     print(nb.leap(1.0))\n  |              ^^^^ not defined there"
    );
}

#[test]
fn a_name_imported_twice_over_resolves_to_its_definition() {
    let values = "C: Final = 299792458.0\n";
    let units = "from values import C\n";
    let main = "from units import C\n\n\ndef main():\n    print(C)\n";
    assert_eq!(
        check(&[
            ("values.byn", values),
            ("units.byn", units),
            ("main.byn", main)
        ]),
        ""
    );
}

/// The same through a file named `constants.byn`, as many physics programs have: that file
/// is read, and the only thing said is that the standard library has such a module too.
#[test]
fn a_name_imported_twice_over_from_the_programs_constants_brings_a_note() {
    let constants = "C: Final = 299792458.0\n";
    let units = "from constants import C\n";
    let main = "from units import C\n\n\ndef main():\n    print(C)\n";
    assert_eq!(
        check(&[
            ("constants.byn", constants),
            ("units.byn", units),
            ("main.byn", main)
        ]),
        "note: the standard library has a module `constants` too\n --> units.byn:1:6\n  |\n1 | from constants import C\n  |      ^^^^^^^^^ the program's own\n  = note: to use the library's, give `constants.byn` another name"
    );
}

#[test]
fn imports_in_a_circle_are_reported() {
    let first = "from second import x\n";
    let second = "from first import x\n";
    let rendered = check(&[("first.byn", first), ("second.byn", second)]);
    assert!(
        rendered.contains("error: module `second` imports `x`, but that import fails"),
        "{rendered}"
    );
}

/// Standard modules resolve by name; `random.Philox` read as a value rather than called is
/// reported by the checker (roadmap 1.9.56).
#[test]
fn standard_library_modules_are_accepted_by_name() {
    let nbody = "def step() -> f64:\n    return 1.0\n";
    let forces = "def total() -> f64:\n    return 1.0\n";
    let program = "import math\nimport random\nfrom math import sqrt\nimport math.special\nimport physics.nbody\nimport physics.forces\n\n\ndef main():\n    print(math.pi, sqrt(2.0), random.Philox, physics.forces.total())\n";
    assert_eq!(
        check(&[
            ("physics/nbody.byn", nbody),
            ("physics/forces.byn", forces),
            ("main.byn", program)
        ]),
        "error: the standard library module `math` has no submodules\n --> main.byn:4:8\n  |\n4 | import math.special\n  |        ^^^^^^^^^^^^ no such module\n\nerror: `random.Philox` is not a value in Baryon\n  --> main.byn:10:38\n   |\n10 |     print(math.pi, sqrt(2.0), random.Philox, physics.forces.total())\n   |                                      ^^^^^^ not a constant\n   = note: only a module's constants, such as `math.pi`, and most functions of `math` are read without a call; the language reference lists what `random` has"
    );
}

/// Python 3.14's `compression.zstd` is a module inside a package; `from compression.zstd import
/// x` and `from compression import zstd` both find it (decision 0049).
#[test]
fn a_standard_module_inside_a_package_is_found() {
    let program = "from compression import zstd\nfrom compression.zstd import decompress\n\n\ndef main() -> Raises[None, OSError]:\n    print(len(zstd.decompress(Array.zeros(0, u8))), len(decompress(Array.zeros(0, u8))))\n";
    assert_eq!(check_one(program), "");
}

/// The library files `byplot` draws through, such as `colors` and `artist`, are not standard
/// modules (decision 0046): a program's own `colors.byn` is the one it imports, and `byplot`
/// still finds its own.
/// A module inside a standard module that has names of its own is imported from it by name, as in
/// Python, beside those names (roadmap 4.8.38).
#[test]
fn a_standard_module_inside_a_module_is_imported_by_name() {
    let program = "from images import Image, ImageOps, filters\n\n\ndef main() -> Raises[None, ValueError]:\n    grey = Image.new(\"L\", (2, 2))\n    print(ImageOps.mirror(grey).size, filters.gaussian_blur(grey, 1.0).size)\n";
    assert_eq!(check_one(program), "");
}

#[test]
fn a_program_module_named_as_a_plotting_helper_is_its_own() {
    let colors = "def red() -> str:\n    return \"mine\"\n";
    let program = "import byplot as plt\nfrom colors import red\n\n\ndef main():\n    ax = plt.axes()\n    print(red())\n";
    assert_eq!(check(&[("colors.byn", colors), ("main.byn", program)]), "");
    let helper = "from artist import Artist\n";
    assert_eq!(
        check_one(helper),
        "error: no module named `artist`\n --> main.byn:1:6\n  |\n1 | from artist import Artist\n  |      ^^^^^^ no such module"
    );
}

/// A standard module's public file re-exports names from internal files with
/// `from special_gamma import gamma as gamma` (decision 0062): a program finds them by
/// `from special import` and by `special.`, the internal files stay hidden, and a program's own
/// module named as one is the one it imports, while `special` still finds the library's.
#[test]
fn a_standard_module_reexports_from_its_internal_files() {
    let program = "import special\nfrom special import gamma, j0\n\n\ndef main():\n    print(gamma(4.0), j0(0.0), special.erf(1.0), special.kn(2, 1.0))\n";
    assert_eq!(check_one(program), "");
    let typed = "from special import gamma\n\n\ndef main():\n    label: str = gamma(4.0)\n    print(label)\n";
    assert_eq!(
        check_one(typed),
        "error: expected `str`, found `f64`\n --> main.byn:5:18\n  |\n5 |     label: str = gamma(4.0)\n  |                  ^^^^^^^^^^ the annotation says `str`"
    );
    assert_eq!(
        check_one("from special_gamma import gamma\n"),
        "error: no module named `special_gamma`\n --> main.byn:1:6\n  |\n1 | from special_gamma import gamma\n  |      ^^^^^^^^^^^^^ no such module"
    );
    let mine = "def gamma() -> str:\n    return \"mine\"\n";
    let program = "from special import erf\nfrom special_gamma import gamma\n\n\ndef main():\n    print(gamma(), erf(1.0))\n";
    assert_eq!(
        check(&[("special_gamma.byn", mine), ("main.byn", program)]),
        ""
    );
}

/// Only the re-export form passes a name on from a standard-library file (decision 0062). A
/// plain import stays the file's own: `byplot` imports `save_axes` from its internal `figure`,
/// and `linalg` imports `sqrt` from `math`, and neither name is `byplot`'s or `linalg`'s. Had
/// either import been followed, it would not be an error. A name a standard module does not
/// define is reported at its import (roadmap 1.7.147), or at its call through the module
/// (roadmap 1.9.52).
#[test]
fn a_plain_import_in_a_standard_file_is_not_reexported() {
    let helper = "from byplot import save_axes\n\n\ndef main():\n    label: str = save_axes(1)\n    print(label)\n";
    assert_eq!(
        check_one(helper),
        "error: `byplot.save_axes` is not in Baryon yet\n --> main.byn:1:20\n  |\n1 | from byplot import save_axes\n  |                    ^^^^^^^^^ not defined there\n  = note: `byplot` has `Axes`, `Circle`, `Ellipse`, `FancyArrowPatch`, `FancyBboxPatch`, `Figure`, `Patch`, `Polygon`, `Rectangle`, `axes` and `subplots`"
    );
    let standard = "import linalg\nfrom linalg import sqrt\n\n\ndef main():\n    label: str = sqrt(4.0)\n    other: str = linalg.sqrt(4.0)\n    print(label, other)\n";
    assert_eq!(
        check_one(standard),
        "error: `linalg.sqrt` is not in Baryon yet\n --> main.byn:2:20\n  |\n2 | from linalg import sqrt\n  |                    ^^^^ not defined there\n  = note: the language reference lists what `linalg` has; the roadmap's Ideas table is the place to ask for more\n\nerror: `linalg.sqrt` is not in Baryon yet\n --> main.byn:7:18\n  |\n7 |     other: str = linalg.sqrt(4.0)\n  |                  ^^^^^^^^^^^^^^^^ not built\n  = note: the language reference lists what `linalg` has; the roadmap's Ideas table is the place to ask for more"
    );
}

/// A program's own modules pass on every name they import, with or without `as`, as Python's
/// do and as they did before decision 0062: the re-export rule is the standard library's only.
#[test]
fn a_program_module_passes_on_what_it_imports() {
    let source = "def mass() -> f64:\n    return 1.0\n\n\ndef charge() -> f64:\n    return 2.0\n";
    let middle = "from source import mass\nfrom source import charge as charge\n";
    let program = "from middle import charge, mass\n\n\ndef main():\n    first: str = mass()\n    second: str = charge()\n    print(first, second)\n";
    assert_eq!(
        check(&[
            ("source.byn", source),
            ("middle.byn", middle),
            ("main.byn", program)
        ]),
        "error: expected `str`, found `f64`\n --> main.byn:5:18\n  |\n5 |     first: str = mass()\n  |                  ^^^^^^ the annotation says `str`\n\nerror: expected `str`, found `f64`\n --> main.byn:6:19\n  |\n6 |     second: str = charge()\n  |                   ^^^^^^^^ the annotation says `str`"
    );
}

/// A program's module named as a standard module can never be imported, so importing that name
/// says so, instead of failing later on a member the standard module lacks.
#[test]
fn a_program_module_named_as_a_standard_module_is_reported() {
    let stats = "def spread() -> f64:\n    return 1.0\n";
    let program = "from stats import spread\n";
    assert_eq!(
        check(&[("stats.byn", stats), ("main.byn", program)]),
        "error: `stats.byn` has the name of the standard library module `stats`\n --> main.byn:1:6\n  |\n1 | from stats import spread\n  |      ^^^^^ imports the standard module\n  = note: an import of `stats` always finds the standard module; rename the file"
    );
}

/// `constants` came with 1.0.0, when many programs had a `constants.byn`, so it gives way to one
/// (decision 0105, amended 2026-12-24): the program's file is imported, by every form of import,
/// and one note for each file that imports it says that the library has a module of that name.
#[test]
fn a_programs_own_constants_win_over_the_standard_module() {
    let own = "C: Final = 3.0\n\n\ndef twice(x: f64) -> f64:\n    return 2.0 * x\n";
    let program = "import constants\nfrom constants import C, twice\n\n\ndef main():\n    print(twice(C), constants.C)\n";
    assert_eq!(
        check(&[("constants.byn", own), ("main.byn", program)]),
        "note: the standard library has a module `constants` too\n --> main.byn:1:8\n  |\n1 | import constants\n  |        ^^^^^^^^^ the program's own\n  = note: to use the library's, give `constants.byn` another name"
    );
    let program = "from constants import h\n\n\ndef main():\n    print(h)\n";
    let errors = check(&[("constants.byn", own), ("main.byn", program)]);
    assert!(
        errors.ends_with("error: module `constants` has no `h`\n --> main.byn:1:23\n  |\n1 | from constants import h\n  |                       ^ not defined there\n  = note: the standard library's `constants` has `h`, but this program has `constants.byn`, which is imported instead; give it another name to use the library's"),
        "{errors}"
    );
    assert_eq!(check_one(program), "");
}

/// A folder `constants` of the program's modules wins as a file does. An import of one of its
/// modules brings no note, since the standard module has none inside it.
#[test]
fn a_programs_own_folder_of_constants_wins_over_the_standard_module() {
    let solar = "MASS: Final = 1.5\n";
    let program = "import constants.solar\nfrom constants.solar import MASS\n\n\ndef main():\n    print(MASS, constants.solar.MASS)\n";
    assert_eq!(
        check(&[("constants/solar.byn", solar), ("main.byn", program)]),
        ""
    );
    let program = "from constants import h, solar\n\n\ndef main():\n    print(h, solar.MASS)\n";
    let errors = check(&[("constants/solar.byn", solar), ("main.byn", program)]);
    assert!(
        errors.ends_with("has `h`, but this program has the folder `constants`, which is imported instead; give it another name to use the library's"),
        "{errors}"
    );
}

/// A library file that imports `constants` gets the standard module, whatever files the program
/// has.
#[test]
fn the_librarys_imports_of_constants_find_the_standard_module() {
    let own = "h: Final = \"mine\"\n";
    let library = "from constants import h\n\n\ndef photon(frequency: f64) -> f64:\n    return h * frequency\n";
    let program = "from constants import h\n\n\ndef main():\n    print(h.upper())\n";
    let rendered = check(&[
        ("constants.byn", own),
        ("<std>/scratch.byn", library),
        ("main.byn", program),
    ]);
    assert!(
        rendered.starts_with("note: the standard library has a module `constants` too"),
        "{rendered}"
    );
    assert!(!rendered.contains("error"), "{rendered}");
}

/// `cluster.hierarchy` came after 1.0.0, so it gives way to all that a program calls `cluster`: a
/// file, in which `hierarchy` may be anything, and a folder, with a `hierarchy.byn` or without one.
#[test]
fn a_programs_own_cluster_wins_over_the_standard_module() {
    let own = "def hierarchy() -> int:\n    return 3\n\n\ndef size() -> int:\n    return 4\n";
    let program = "import cluster\nfrom cluster import hierarchy, size\n\n\ndef main():\n    print(hierarchy() + size() + cluster.size())\n";
    assert_eq!(check(&[("cluster.byn", own), ("main.byn", program)]), "");
    let program = "from cluster.stars import size\n\n\ndef main():\n    print(size())\n";
    assert_eq!(
        check(&[("cluster/stars.byn", own), ("main.byn", program)]),
        ""
    );
    let program = "import cluster.hierarchy\nfrom cluster.hierarchy import size\nfrom cluster import hierarchy\n\n\ndef main():\n    print(size() + hierarchy.size() + cluster.hierarchy.size())\n";
    let rendered = check(&[("cluster/hierarchy.byn", own), ("main.byn", program)]);
    assert_eq!(
        rendered,
        "note: the standard library has a module `cluster.hierarchy` too\n --> main.byn:1:8\n  |\n1 | import cluster.hierarchy\n  |        ^^^^^^^^^^^^^^^^^ the program's own\n  = note: to use the library's, give the folder `cluster` another name"
    );
}

/// A program without a `cluster` of its own gets the library's by every form of import.
#[test]
fn every_import_of_cluster_hierarchy_finds_the_standard_module() {
    for program in [
        "from cluster.hierarchy import linkage\n\n\ndef main():\n    print(linkage(Array([1.0])))\n",
        "from cluster import hierarchy\n\n\ndef main():\n    print(hierarchy.linkage(Array([1.0])))\n",
        "import cluster.hierarchy as h\n\n\ndef main():\n    print(h.linkage(Array([1.0])))\n",
    ] {
        assert_eq!(check_one(program), "", "{program}");
    }
}

#[test]
fn a_relative_import_is_reported() {
    let program = "from . import helpers\n";
    assert_eq!(
        check_one(program),
        "error: relative imports are not supported\n --> main.byn:1:15\n  |\n1 | from . import helpers\n  |               ^^^^^^^ imported relative to this module\n  = note: write the module's full name from the package root, such as `from physics.nbody import step`"
    );
}

#[test]
fn a_top_level_name_defined_twice_is_reported() {
    let program = "def step() -> f64:\n    return 1.0\n\n\ndef step() -> f64:\n    return 2.0\n";
    assert_eq!(
        check_one(program),
        "error: `step` is defined twice in this module\n --> main.byn:5:5\n  |\n5 | def step() -> f64:\n  |     ^^^^ defined again here\n ::: main.byn:1:5\n  |\n1 | def step() -> f64:\n  |     ---- first defined here\n  = note: one name means one thing in a module; rename one of them"
    );
}

/// A class's fields, methods and enum members share one set of names: a second field or enum
/// member stopped in clang with a redefinition (issue #1009). A struct's second `def area`
/// with other parameter types is an overload (decision 0086), so it is not reported.
#[test]
fn a_name_defined_twice_in_a_class_is_reported() {
    let program = "class Box(Struct):\n    width: f64\n    width: f64\n\n    def area(self) -> f64:\n        return self.width\n\n    def area(self, scale: f64) -> f64:\n        return self.width * scale\n\n\nclass Color(Enum):\n    RED = 1\n    RED = 2\n";
    assert_eq!(
        check_one(program),
        "error: `width` is defined twice in `Box`\n --> main.byn:3:5\n  |\n3 |     width: f64\n  |     ^^^^^ defined again here\n ::: main.byn:2:5\n  |\n2 |     width: f64\n  |     ----- first defined here\n  = note: one name means one thing in a class; only a struct's methods may share a name, with different parameter types (decision 0086)\n\nerror: `RED` is defined twice in `Color`\n  --> main.byn:14:5\n   |\n14 |     RED = 2\n   |     ^^^ defined again here\n  ::: main.byn:13:5\n   |\n13 |     RED = 1\n   |     --- first defined here\n   = note: one name means one thing in a class; only a struct's methods may share a name, with different parameter types (decision 0086)"
    );
}

#[test]
fn type_parameters_are_visible_in_the_signature_and_body() {
    let program =
        "def first[T: Copy](values: list[T]) -> T:\n    result: T = values[0]\n    return result\n";
    assert_eq!(check_one(program), "");
}

#[test]
fn a_file_with_syntax_errors_reports_only_those() {
    let program = "def main(:\n    print(missing)\n";
    let rendered = check_one(program);
    assert!(!rendered.contains("undefined name"), "{rendered}");
}

#[test]
fn every_example_program_resolves() {
    let directory = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/examples");
    let mut session = Session::new();
    let mut count = 0;
    for entry in std::fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|extension| extension == "byn") {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            session
                .add_file(name, std::fs::read_to_string(&path).unwrap())
                .unwrap();
            count += 1;
        }
    }
    assert!(count >= 5);
    let rendered: Vec<String> = session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect();
    assert!(rendered.is_empty(), "{}", rendered.join("\n\n"));
}

/// An alias of a class stands for the class (roadmap 1.9.356), followed through aliases and
/// imports; aliases in a circle are not followed for ever, and each is reported once as
/// defined in terms of itself.
#[test]
fn aliases_in_a_circle_are_reported_once_each() {
    let program = "A = B\nB = A\n\n\ndef main() -> None:\n    x: A = 1\n    print(x)\n";
    let errors = check_one(program);
    let reported: Vec<&str> = errors
        .lines()
        .filter(|line| line.starts_with("error:"))
        .collect();
    assert_eq!(
        reported,
        [
            "error: `A` is defined in terms of itself",
            "error: `B` is defined in terms of itself",
        ]
    );
}

/// A chain of aliases in one file is followed however long it is, as Python does; before, a
/// chain of 17 stayed an alias, so a constructor or an `except` through it was refused as not
/// a class (roadmap 1.9.384).
#[test]
fn a_long_chain_of_aliases_stands_for_its_class() {
    let mut program = String::from("class Point(Struct):\n    x: f64\n\n\nA0 = Point\n");
    for link in 1..=20 {
        let line = format!("A{link} = A{}\n", link - 1);
        program.push_str(&line);
    }
    program.push_str("\n\ndef main() -> None:\n    p = A20(1.5)\n    print(p.x)\n");
    assert_eq!(check_one(&program), "");
}
