//! The names a standard module has, and the error for an import of one it does not have.
//!
//! `from math import nosuch` is refused where it is written, whether or not the program uses the
//! name, as Python refuses it (roadmap 1.7.147). The resolver finds the names that the library's
//! source files define. What is left is a member the compiler builds in, listed here in
//! [`BUILT_IN`], or a name that does not exist:
//!
//! ```text
//! error: module `math` has no `sqtr`
//!  --> main.byn:1:18
//!   |
//! 1 | from math import sqtr
//!   |                  ^^^^ not defined there
//!   = note: did you mean `sqrt`?
//! ```
//!
//! A name Python's module has and Baryon's does not yet, such as `integrate.nquad`, keeps its own
//! message, with what to write instead. The uses of a refused name are not reported again.

use crate::body::untyped_calls::python_member_note;
use crate::lower::Lowerer;
use crate::outline::{Kind, outline};
use database::{Definition, File, Modules, Package, STANDARD_MODULES};
use diagnostics::{Diagnostic, nearest};
use source::Span;
use std::collections::BTreeSet;
use syntax::{NodeId, Role, SyntaxKind};
use types::TypeDb;

/// The public members the compiler builds in, by module: the ones no file of the standard library
/// defines. A new one is added here, or no program can import it by name.
const BUILT_IN: [(&str, &[&str]); 15] = [
    (
        "math",
        &[
            "acos",
            "acosh",
            "asin",
            "asinh",
            "atan",
            "atan2",
            "atanh",
            "cbrt",
            "ceil",
            "comb",
            "copysign",
            "cos",
            "cosh",
            "degrees",
            "dist",
            "e",
            "erf",
            "erfc",
            "exp",
            "exp2",
            "expm1",
            "fabs",
            "factorial",
            "floor",
            "fma",
            "fmod",
            "frexp",
            "fsum",
            "gamma",
            "gcd",
            "hypot",
            "inf",
            "isclose",
            "isfinite",
            "isinf",
            "isnan",
            "isqrt",
            "lcm",
            "ldexp",
            "lgamma",
            "log",
            "log10",
            "log1p",
            "log2",
            "modf",
            "nan",
            "nextafter",
            "perm",
            "pi",
            "pow",
            "prod",
            "radians",
            "remainder",
            "sin",
            "sinh",
            "sqrt",
            "sumprod",
            "tan",
            "tanh",
            "tau",
            "trunc",
            "ulp",
        ],
    ),
    ("random", &["Philox"]),
    ("sys", &["argv", "exit", "stderr", "stdin", "stdout"]),
    (
        "os",
        &[
            "environ", "getcwd", "getenv", "listdir", "makedirs", "mkdir", "remove", "rename",
            "rmdir",
        ],
    ),
    ("os.path", &["getsize"]),
    ("time", &["monotonic", "perf_counter", "sleep", "time"]),
    ("enum", &["Enum", "auto"]),
    ("functools", &["cached_property"]),
    ("subprocess", &["run"]),
    (
        "warnings",
        &[
            "deprecated",
            "filterwarnings",
            "is_category",
            "resetwarnings",
            "simplefilter",
            "warn",
        ],
    ),
    ("bytest", &["warns"]),
    (
        "gpu",
        &[
            "DeviceArray",
            "copy_into",
            "device",
            "to_device",
            "zeros",
            "zeros_like",
        ],
    ),
    (
        "fits",
        &[
            "BinTableHDU",
            "ImageHDU",
            "PrimaryHDU",
            "TableHDU",
            "append",
            "getdata",
            "getheader",
            "getval",
            "table_to_hdu",
            "update",
            "writeto",
        ],
    ),
    ("netCDF4", &["Dataset"]),
    ("h5by", &["File"]),
];

/// The members of `module` that the compiler builds in.
fn built_in(module: &str) -> &'static [&'static str] {
    BUILT_IN
        .iter()
        .find(|(name, _)| *name == module)
        .map_or(&[], |&(_, members)| members)
}

/// Whether `member`, which no library file defines in the standard module `module`, does not
/// exist: the compiler does not build it in, and it is not one of the private members, starting
/// with `_`, that the library's own files use, when `in_library` says this is one.
fn is_missing(module: &str, member: &str, in_library: bool) -> bool {
    !(built_in(module).contains(&member) || in_library && member.starts_with('_'))
}

impl Lowerer<'_> {
    /// Whether `name`, written on its own, is a name that a `from` import takes from a standard
    /// module that does not have it. The import has its error, so a use says nothing more.
    /// `module.name` is not such a name: nothing else reports it.
    pub(crate) fn refused_import(&self, name: NodeId) -> bool {
        self.tree.kind(name) == SyntaxKind::Name
            && self.tree.node(name).role() != Role::Attribute
            && matches!(
                self.definition(name),
                Some(Definition::Standard { module, member: Some(member) })
                    if is_missing(module, member, self.in_library())
            )
    }

    /// Whether the file being checked is one of the standard library's own.
    fn in_library(&self) -> bool {
        database::library_module(self.file.source(self.db).name()).is_some()
    }
}

/// An error for each name that a `from` import in `file`, at the top level or in a function,
/// takes from a standard module that does not have it, in source order.
///
/// Cost: one pass over the file's tree. A module's names are listed only for a name it lacks.
pub(crate) fn check(db: &dyn TypeDb, package: Package, file: File) -> Vec<Diagnostic> {
    let (tree, text) = (db.parse(file).tree(), file.source(db).text());
    let resolution = db.resolve(package, file);
    let in_library = database::library_module(file.source(db).name()).is_some();
    let mut diagnostics = Vec::new();
    let mut open = vec![tree.root()];
    while let Some(node) = open.pop() {
        if tree.kind(node) != SyntaxKind::ImportFrom {
            let children: Vec<NodeId> = tree.children(node).collect();
            open.extend(children.into_iter().rev());
            continue;
        }
        let Some(from) = tree.child(node, Role::Module) else {
            continue;
        };
        for item in tree.children_with(node, Role::Item) {
            let Some(name) = tree.child(item, Role::Name) else {
                continue;
            };
            let bound = tree.child(item, Role::Alias).unwrap_or(name);
            let Some(Definition::Standard {
                module,
                member: Some(member),
            }) = resolution.definition(bound)
            else {
                continue;
            };
            // A name re-exported by a file of the program is reported in that file.
            if tree.text(from, text) == *module && is_missing(module, member, in_library) {
                let modules = database::modules(db, package);
                diagnostics.push(missing(db, modules, module, member, tree.span(name)));
            }
        }
    }
    diagnostics
}

/// The most names of a module that a note lists: about three lines of text.
const LISTED: usize = 16;

/// The error for the import, at `span`, of `member`, which the standard module `module` does not
/// have: with what to write instead when Python's module has it, or else the nearest name. A name
/// starting with `_` is private, as in a module of the program's own.
fn missing(
    db: &dyn TypeDb,
    modules: &Modules,
    module: &str,
    member: &str,
    span: Span,
) -> Diagnostic {
    if member.starts_with('_') {
        return Diagnostic::error(format!("`{member}` is private to module `{module}`"))
            .with_primary(span, "private name")
            .with_note("a name starting with `_` can only be used in its own module");
    }
    let error =
        |message: String| Diagnostic::error(message).with_primary(span, "not defined there");
    let not_yet = || error(format!("`{module}.{member}` is not in Baryon yet"));
    if let Some(note) = python_member_note(module, member) {
        return not_yet().with_note(note);
    }
    let names = members(db, modules, module);
    if let Some(near) = nearest(member, names.iter().copied()) {
        return error(format!("module `{module}` has no `{member}`"))
            .with_note(format!("did you mean `{near}`?"));
    }
    if names.len() > LISTED {
        return not_yet().with_note(reference_note(module));
    }
    let mut names: Vec<String> = names.iter().map(|name| format!("`{name}`")).collect();
    let last = names.pop().unwrap_or_default();
    let listed = match names.as_slice() {
        [] => last,
        _ => format!("{} and {last}", names.join(", ")),
    };
    not_yet().with_note(format!("`{module}` has {listed}"))
}

/// The note under a name that `module` lacks when nothing says what to write instead.
pub(crate) fn reference_note(module: &str) -> String {
    format!(
        "the language reference lists what `{module}` has; the roadmap's Ideas table is the place \
         to ask for more"
    )
}

/// Every public name a program can import from the standard module `module`: what its library file
/// defines or re-exports (decision 0062), what the compiler builds in, and its submodules.
fn members<'db>(db: &'db dyn TypeDb, modules: &Modules, module: &str) -> BTreeSet<&'db str> {
    let mut names: BTreeSet<&str> = built_in(module).iter().copied().collect();
    names.extend(STANDARD_MODULES.iter().filter_map(|other| {
        let member = other.strip_prefix(module)?.strip_prefix('.')?;
        (!member.contains('.')).then_some(member)
    }));
    if let Some(file) = modules.library(module) {
        let (tree, text) = (db.parse(file).tree(), file.source(db).text());
        names.extend(
            outline(db, file)
                .entries()
                .iter()
                .filter(|entry| entry.class.is_none() && entry.kind != Kind::Unsupported)
                .map(|entry| tree.text(entry.name, text)),
        );
        names.extend(
            tree.children_with(tree.root(), Role::Body)
                .filter(|&statement| tree.kind(statement) == SyntaxKind::ImportFrom)
                .flat_map(|statement| tree.children_with(statement, Role::Item))
                .filter_map(|item| {
                    let written = |role| Some(tree.text(tree.child(item, role)?, text));
                    written(Role::Alias).filter(|alias| Some(*alias) == written(Role::Name))
                }),
        );
    }
    names.retain(|name| !name.starts_with('_'));
    names
}
