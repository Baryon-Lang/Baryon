//! Standard modules that give way to a program's own file of the same name.
//!
//! An import of a standard module's name is an error in a program that has a file of that name
//! (decision 0046, amendment of 2026-11-13). A module added after 1.0.0 instead leaves the name to
//! the program's file, and `baryon check` says so (decision 0105, point 5). `constants` came with
//! 1.0.0 and does so already (the amendment of 2026-12-24); `scratch` came after it. The library's
//! own imports always mean the standard module.

use crate::imports::Importer;
use crate::items::{Import, ImportTarget};
use database::{Definition, ModuleName, STANDARD_MODULES};
use diagnostics::{Diagnostic, Severity};
use syntax::SyntaxTree;

/// The standard modules that give way. A module added in a later release belongs here.
const YIELDING: [&str; 6] = [
    "constants",
    "getpass",
    "scratch",
    "secrets",
    "urllib.error",
    "urllib.request",
];

/// The standard library module called `name`, if there is one, whatever files the program has.
pub(crate) fn standard(name: &str) -> Option<&'static str> {
    STANDARD_MODULES.into_iter().find(|&module| module == name)
}

impl Importer<'_> {
    /// The standard library module that `name` means in the importing file: none when the program
    /// has a file or a folder of that name and the module gives way to it.
    pub(crate) fn standard(&self, name: &str) -> Option<&'static str> {
        standard(name).filter(|_| self.replaced(name).is_none())
    }

    /// What an import of the standard module `name` reads instead when the module gives way: the
    /// program's file, "`constants.byn`", or its folder of modules, "the folder `constants`".
    fn replaced(&self, name: &str) -> Option<String> {
        if self.in_library || !YIELDING.contains(&name) {
            return None;
        }
        let module = ModuleName::from_dotted(name)?;
        match self.modules.get(&module) {
            Some(own) => Some(format!("`{}`", own.source(self.db).name())),
            None => self.exists(&module).then(|| format!("the folder `{name}`")),
        }
    }

    /// Whether `path` is no module and only holds standard ones, as `urllib` holds `urllib.parse`
    /// and `xml.etree` the module `ElementTree`. A module or folder of the program's named so comes
    /// first.
    pub(crate) fn only_holds(&self, path: &str) -> bool {
        standard(path).is_none()
            && STANDARD_MODULES.iter().any(|module| {
                module
                    .strip_prefix(path)
                    .is_some_and(|rest| rest.starts_with('.'))
            })
            && !ModuleName::from_dotted(path).is_some_and(|name| self.exists(&name))
    }

    /// What `path` is when it only holds standard modules, `xml.etree` in `xml`.
    pub(crate) fn held(&self, path: &str) -> Option<Definition> {
        ModuleName::from_dotted(path)
            .filter(|_| self.only_holds(path))
            .map(Definition::Module)
    }

    /// A note at `import`, written in `tree`, when it reads the program's file and a standard
    /// module of that name exists. It is no warning: the program is right as it is.
    pub(crate) fn notice(&self, tree: &SyntaxTree, import: &Import) -> Option<Diagnostic> {
        let (module, node) = match &import.target {
            ImportTarget::Module { written, .. } => (written, import.node),
            ImportTarget::Member {
                module,
                module_node,
                ..
            } => (module, *module_node),
            ImportTarget::Relative => return None,
        };
        let own = self.replaced(module)?;
        let message = format!("the standard library has a module `{module}` too");
        Some(
            Diagnostic::new(Severity::Note, message)
                .with_primary(tree.span(node), "the program's own")
                .with_note(format!("to use the library's, give {own} another name")),
        )
    }

    /// What to say when the program's module `module` has no `member`, but the standard module
    /// that gave way to it has.
    pub(crate) fn replaced_member_note(&self, module: &str, member: &str) -> Option<String> {
        let own = self.replaced(module)?;
        self.library(module, member)?;
        Some(format!(
            "the standard library's `{module}` has `{member}`, but this program has {own}, which \
             is imported instead; give it another name to use the library's"
        ))
    }
}
