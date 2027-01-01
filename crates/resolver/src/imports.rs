//! Resolving imports: finding the module, package or definition an import names.

use crate::items::{Binding, Import, ImportTarget, ModuleItems, module_items};
use crate::python_names::{module_note, package_note};
use crate::yielding::standard;
use database::{Db, Definition, File, ModuleName, Modules};
use diagnostics::{Diagnostic, nearest};
use syntax::{NodeId, SyntaxTree};

/// How many imports one name may pass through before resolution gives up: `from a import x`
/// where `a` itself imports `x` from `b`, and so on. Deep enough for any real chain of
/// re-exports, and it stops a cycle of imports from looping.
const MAXIMUM_CHAIN: usize = 16;

/// The names only the standard library's own files can use without an import: `_Writer`, the
/// type of the runtime's writer that an `h5by.File` opened to write holds (decision 0052,
/// amendment of 2026-11-21), `Literal`, which types a parameter that takes only the literals it
/// lists (decision 0067, amendment of 2026-12-05), and `_carrying_product`, which gives all 128
/// bits of a product of `u64`s plus a third (decision 0028, amendment of 2026-12-24). In a
/// program each of them is undefined.
const LIBRARY_BUILTINS: [&str; 3] = ["_Writer", "Literal", "_carrying_product"];

/// Resolves imports against one package's modules.
pub(crate) struct Importer<'a> {
    /// The database, for reading other modules' top-level names.
    pub(crate) db: &'a dyn Db,
    /// The package's module map.
    pub(crate) modules: &'a Modules,
    /// Whether the importing file is a standard library file, which may also import the
    /// library's internal files, such as `artist` and `axis` under `byplot` (decision 0046).
    pub(crate) in_library: bool,
}

impl<'a> Importer<'a> {
    /// An importer for a package with the given modules, for a file that is a standard library
    /// file when `in_library` is set.
    pub(crate) fn new(db: &'a dyn Db, modules: &'a Modules, in_library: bool) -> Self {
        Self {
            db,
            modules,
            in_library,
        }
    }

    /// The built-in `name` only the standard library's own files can use, when the importing
    /// file is one of them and `name` is one of [`LIBRARY_BUILTINS`].
    pub(crate) fn library_builtin(&self, name: &str) -> Option<&'static str> {
        let found = LIBRARY_BUILTINS
            .into_iter()
            .find(|&builtin| builtin == name);
        found.filter(|_| self.in_library)
    }

    /// What `import`, written in `tree`, refers to.
    ///
    /// # Errors
    ///
    /// Fails, with an error pointing into `tree`, when the module or the member does not
    /// exist, the member is private, or the import is relative.
    pub(crate) fn resolve(
        &self,
        tree: &SyntaxTree,
        import: &Import,
    ) -> Result<Definition, Diagnostic> {
        self.resolve_target(&import.target, 0).map_err(|failure| {
            let node = match (&import.target, failure.at) {
                (ImportTarget::Member { module_node, .. }, At::Module) => *module_node,
                (ImportTarget::Member { member_node, .. }, At::Member) => *member_node,
                _ => import.node,
            };
            let mut diagnostic =
                Diagnostic::error(failure.message).with_primary(tree.span(node), failure.label);
            if let Some(text) = failure.note {
                diagnostic = diagnostic.with_note(text);
            }
            diagnostic
        })
    }

    /// What `target` refers to, after passing through `depth` imports already.
    fn resolve_target(&self, target: &ImportTarget, depth: usize) -> Result<Definition, Failure> {
        match target {
            ImportTarget::Module { path, written } => {
                self.module(written, written, At::Module)?;
                self.module(path, written, At::Module)
            }
            ImportTarget::Member { module, member, .. } => self.member(module, member, depth),
            ImportTarget::Relative => Err(Failure {
                message: "relative imports are not supported".to_owned(),
                label: "imported relative to this module",
                note: Some(
                    "write the module's full name from the package root, such as \
                     `from physics.nbody import step`"
                        .to_owned(),
                ),
                at: At::Whole,
            }),
        }
    }

    /// The module or package `path` names, a standard library module or one of the program's.
    /// `written` is the whole path in the program, `urllib.parse` where `path` is the `urllib` that
    /// `import urllib.parse` binds.
    fn module(&self, path: &str, written: &str, at: At) -> Result<Definition, Failure> {
        if let Some(module) = self.standard(path).filter(|module| module.contains('.')) {
            return Ok(Definition::Standard {
                module,
                member: None,
            });
        }
        let mut components = path.split('.');
        if let Some(module) = self.standard(components.next().unwrap_or_default()) {
            self.unshadowed(module, at)?;
            return if components.next().is_none() {
                Ok(Definition::Standard {
                    module,
                    member: None,
                })
            } else {
                Err(Failure {
                    message: format!("the standard library module `{module}` has no submodules"),
                    label: "no such module",
                    note: module_note(path),
                    at,
                })
            };
        }
        // `import urllib.parse` binds `urllib`, which is no module and only holds some.
        ModuleName::from_dotted(path)
            .filter(|name| self.exists(name) || path != written && self.only_holds(path))
            .map(Definition::Module)
            .ok_or_else(|| Failure {
                message: format!("no module named `{path}`"),
                label: "no such module",
                note: package_note(path).or_else(|| module_note(path)),
                at,
            })
    }

    /// Whether the package has a module or a package called `name`.
    pub(crate) fn exists(&self, name: &ModuleName) -> bool {
        self.modules.get(name).is_some()
            || self.modules.iter().any(|(module, _)| {
                module.components().len() > name.components().len()
                    && module.components().starts_with(name.components())
            })
    }

    /// What `member` of `module` is: a submodule, or a top-level name of the module's file.
    fn member(&self, module: &str, member: &str, depth: usize) -> Result<Definition, Failure> {
        if let Some(standard) = self.standard(module) {
            self.unshadowed(standard, At::Module)?;
            return Ok(self.standard_member_at(standard, member, depth));
        }
        if self.in_library && self.modules.library(module).is_some() {
            let found = self.library_at(module, member, depth);
            // A file written for a struct of the program's (decisions 0096 and 0110) imports the
            // struct from its module, which may have the name of one of the library's files.
            let is_program =
                || ModuleName::from_dotted(module).is_some_and(|name| self.exists(&name));
            if found.is_some() || !is_program() {
                return found.ok_or_else(|| {
                    Failure::new(
                        format!("module `{module}` has no `{member}`"),
                        "not defined there",
                        At::Member,
                    )
                });
            }
        }
        if let Some(submodule) = standard(&format!("{module}.{member}")) {
            return Ok(Definition::Standard {
                module: submodule,
                member: None,
            });
        }
        if self.only_holds(module) {
            return self.held(&format!("{module}.{member}")).ok_or_else(|| {
                let message = format!("module `{module}` has no `{member}`");
                Failure::new(message, "not defined there", At::Member)
            });
        }
        let Definition::Module(name) = self.module(module, module, At::Module)? else {
            return Err(Failure::new(
                format!("the standard library module `{module}` has no submodules"),
                "no such module",
                At::Module,
            ));
        };
        // The file written for a private struct belongs to the struct's module.
        if member.starts_with('_') && !self.in_library {
            return Err(Failure {
                message: format!("`{member}` is private to module `{module}`"),
                label: "private name",
                note: Some(
                    "a name starting with `_` can only be used in its own module".to_owned(),
                ),
                at: At::Member,
            });
        }
        if let Some(submodule) = ModuleName::from_dotted(&format!("{module}.{member}"))
            .filter(|submodule| self.exists(submodule))
        {
            return Ok(Definition::Module(submodule));
        }
        let missing = |items: Option<&ModuleItems>| {
            let names = items.into_iter().flat_map(ModuleItems::iter);
            let public = names
                .map(|(name, _)| name)
                .filter(|name| !name.starts_with('_'));
            Failure {
                message: format!("module `{module}` has no `{member}`"),
                label: "not defined there",
                note: self.replaced_member_note(module, member).or_else(|| {
                    nearest(member, public).map(|name| format!("did you mean `{name}`?"))
                }),
                at: At::Member,
            }
        };
        let file = self.modules.get(&name);
        let items = file.map(|file| module_items(self.db, file));
        let Some((file, binding)) = file.zip(items.and_then(|items| items.get(member))) else {
            // `xml.etree` where the program has a folder `xml` of its own.
            let inside = format!("{module}.{member}");
            return self.held(&inside).ok_or_else(|| missing(items));
        };
        match binding {
            Binding::Defined(node) => Ok(self.defined(file, *node, depth)),
            Binding::Imported(_) if depth >= MAXIMUM_CHAIN => Err(Failure::new(
                format!("`{member}` is imported in a circle, ending at module `{module}`"),
                "imported in a circle",
                At::Member,
            )),
            Binding::Imported(import) => {
                self.resolve_target(&import.target, depth + 1).map_err(|_| {
                    Failure::new(
                        format!("module `{module}` imports `{member}`, but that import fails"),
                        "its import fails",
                        At::Member,
                    )
                })
            }
        }
    }

    /// What `member` means in `module.member`, where `module` is a module of the program and
    /// `node` is the `Name` node of `member` in `tree`.
    ///
    /// # Errors
    ///
    /// Fails, pointing at `node`, when the module has no such member or it is private.
    pub(crate) fn attribute(
        &self,
        tree: &SyntaxTree,
        module: &ModuleName,
        member: &str,
        node: NodeId,
    ) -> Result<Definition, Diagnostic> {
        self.member(&module.to_string(), member, 0)
            .map_err(|failure| {
                let diagnostic =
                    Diagnostic::error(failure.message).with_primary(tree.span(node), failure.label);
                match failure.note {
                    Some(text) => diagnostic.with_note(text),
                    None => diagnostic,
                }
            })
    }

    /// Checks that the program has no module of its own named as the standard module
    /// `module`, which an import of `module` could never reach: the standard module is found
    /// first, as Python finds a built-in module before a file of the same name.
    ///
    /// # Errors
    ///
    /// Fails, naming the program's file, when it has such a module and the import is the
    /// program's own; the standard library's imports always mean the standard module.
    fn unshadowed(&self, module: &str, at: At) -> Result<(), Failure> {
        if self.in_library {
            return Ok(());
        }
        let Some(file) = ModuleName::from_dotted(module).and_then(|name| self.modules.get(&name))
        else {
            return Ok(());
        };
        Err(Failure {
            message: format!(
                "`{}` has the name of the standard library module `{module}`",
                file.source(self.db).name()
            ),
            label: "imports the standard module",
            note: Some(format!(
                "an import of `{module}` always finds the standard module; rename the file"
            )),
            at,
        })
    }

    /// What `member` of the standard module `module` is: the class or function the standard
    /// library's source file for the module defines (decision 0038), such as `os.ErrorKind`,
    /// or else a member the compiler builds in, such as `os.getenv`. `enum.Enum` is the
    /// built-in `Enum`, and `os.path` the module of that name.
    pub(crate) fn standard_member(&self, module: &'static str, member: &str) -> Definition {
        self.standard_member_at(module, member, 0)
    }

    /// [`standard_member`](Self::standard_member), after passing through `depth` re-exports
    /// already.
    fn standard_member_at(&self, module: &'static str, member: &str, depth: usize) -> Definition {
        // Python's module for a name Baryon builds in, so both spellings are one definition
        // to every later stage (roadmap 1.7.52).
        if (module, member) == ("enum", "Enum") {
            return Definition::Builtin("Enum");
        }
        // AstroPy's module gives these three, which Baryon builds in, so a program written with
        // `u.Quantity` or `u.Unit` compiles unchanged (roadmap 3.35.3, 3.35.9).
        if module == "astrobaryon.units" {
            match member {
                "Quantity" => return Definition::Builtin("Quantity"),
                "def_unit" => return Definition::Builtin("def_unit"),
                "Unit" => return Definition::Builtin("Unit"),
                // The classes of magnitudes and other logarithms (roadmap 4.2.3.5).
                "Magnitude" => return Definition::Builtin("Magnitude"),
                "Dex" => return Definition::Builtin("Dex"),
                "Decibel" => return Definition::Builtin("Decibel"),
                "LogQuantity" => return Definition::Builtin("LogQuantity"),
                _ => {}
            }
        }
        // `import os` brings `os.path` with it, as in Python (roadmap 1.7.92), and `import images`
        // its modules.
        if let Some(found) = self.library_at(module, member, depth) {
            return found;
        }
        match standard(&format!("{module}.{member}")) {
            Some(submodule) => Definition::Standard {
                module: submodule,
                member: None,
            },
            None => Definition::Standard {
                module,
                member: Some(member.to_owned()),
            },
        }
    }

    /// The definition of `name` in the standard library's source file for `module`, if the
    /// package has that file and it defines or re-exports the name at its top level. A name
    /// starting with `_` is the library's own and is never found.
    ///
    /// A plain import is never found either, so a library file's own imports, such as
    /// `from math import sqrt`, do not become names of its module. Only a re-export is followed:
    /// `from special_gamma import gamma as gamma`, the name imported under its own name with
    /// `as` (decision 0062). That lets one public module, such as `special`, keep its functions
    /// in internal files of one family each, while every name still has one home: the file
    /// that defines it.
    pub(crate) fn library(&self, module: &str, name: &str) -> Option<Definition> {
        self.library_at(module, name, 0)
    }

    /// [`library`](Self::library), after passing through `depth` re-exports already. A chain
    /// longer than [`MAXIMUM_CHAIN`] is not followed, so a circle of re-exports finds nothing.
    fn library_at(&self, module: &str, name: &str, depth: usize) -> Option<Definition> {
        if name.starts_with('_') {
            return None;
        }
        let file = self.modules.library(module)?;
        match module_items(self.db, file).get(name)? {
            Binding::Defined(node) => Some(self.defined(file, *node, depth)),
            Binding::Imported(import) if depth < MAXIMUM_CHAIN && is_reexport(import) => {
                let ImportTarget::Member { module, member, .. } = &import.target else {
                    return None;
                };
                Importer::new(self.db, self.modules, true)
                    .member(module, member, depth + 1)
                    .ok()
            }
            Binding::Imported(_) => None,
        }
    }

    /// The definition of a name bound at the top level of `file`, the module being resolved.
    pub(crate) fn top_level(
        &self,
        tree: &SyntaxTree,
        file: File,
        binding: &Binding,
    ) -> Result<Definition, Diagnostic> {
        match binding {
            Binding::Defined(node) => Ok(self.defined(file, *node, 0)),
            Binding::Imported(import) => self.resolve(tree, import),
        }
    }

    /// What the top-level definition `node` of `file` stands for, after passing through
    /// `depth` imports or aliases already: the definition itself, or, for an alias of a class,
    /// `P = Point` or `P = shapes.Point`, the class (roadmap 1.9.356). Every stage after the
    /// resolver then sees the class wherever the alias is written, as a constructor, an enum's
    /// member, a class pattern or an `except`, as it sees an annotation. An alias of anything
    /// else stays the alias.
    ///
    /// An alias of another alias in the same file is followed however long the chain, as
    /// Python does; such a chain can be no longer than the file has aliases, so one that is
    /// longer is a circle, which stays the alias and is reported by the checker. Before, every
    /// alias counted toward [`MAXIMUM_CHAIN`] and a chain of 17 silently stayed the alias, so a
    /// constructor through it was "not a struct" (roadmap 1.9.384). A chain whose imports run
    /// past that limit still stays the alias.
    fn defined(&self, file: File, node: NodeId, depth: usize) -> Definition {
        self.defined_after(file, node, depth, 0)
    }

    /// [`defined`](Self::defined), after following `hops` aliases in `file` already.
    fn defined_after(&self, file: File, node: NodeId, depth: usize, hops: usize) -> Definition {
        let items = module_items(self.db, file);
        let alias = Definition::Item(file, node);
        let Some(name) = items.alias_of(node) else {
            return alias;
        };
        if hops > items.alias_count() || depth >= MAXIMUM_CHAIN {
            return alias;
        }
        let (first, rest) = name
            .split_once('.')
            .map_or((name, None), |(a, b)| (a, Some(b)));
        let found = match (items.get(first), rest) {
            (Some(Binding::Defined(defined)), None) => {
                Some(self.defined_after(file, *defined, depth, hops + 1))
            }
            (Some(Binding::Imported(import)), None) => {
                self.resolve_target(&import.target, depth + 1).ok()
            }
            (Some(Binding::Imported(import)), Some(rest)) => match &import.target {
                ImportTarget::Module { path, .. } => {
                    let (middle, member) = rest.rsplit_once('.').map_or(("", rest), |pair| pair);
                    let module = if middle.is_empty() {
                        path.clone()
                    } else {
                        format!("{path}.{middle}")
                    };
                    self.member(&module, member, depth + 1).ok()
                }
                _ => None,
            },
            _ => None,
        };
        match found {
            Some(Definition::Item(class_file, class))
                if module_items(self.db, class_file).is_class(class) =>
            {
                Definition::Item(class_file, class)
            }
            _ => alias,
        }
    }
}

/// Whether `import` is a re-export: `from module import name as name`, a member imported
/// under its own name with `as`, the form Python's type checkers read as a re-export (PEP 484).
/// The standard library follows it (decision 0062); any other import binds a name for the file
/// alone.
fn is_reexport(import: &Import) -> bool {
    matches!(
        &import.target,
        ImportTarget::Member { member, member_node, .. }
            if *member_node != import.node && *member == import.name
    )
}

/// Where in an import an error points.
#[derive(Clone, Copy)]
enum At {
    /// The module path after `from`, or the dotted path after `import`.
    Module,
    /// The imported member's name.
    Member,
    /// The bound name: for an error about the import as a whole.
    Whole,
}

/// Why an import failed, before it is placed in the source.
struct Failure {
    /// The diagnostic's message.
    message: String,
    /// The label under the source text.
    label: &'static str,
    /// An optional note on how to fix it.
    note: Option<String>,
    /// Which part of the import the error points at.
    at: At,
}

impl Failure {
    /// A failure with no note.
    fn new(message: String, label: &'static str, at: At) -> Self {
        Self {
            message,
            label,
            note: None,
            at,
        }
    }
}
