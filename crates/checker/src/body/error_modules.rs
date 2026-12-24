//! The module a program imports an error class from, for the advice under an error nothing
//! handles.
//!
//! The standard library keeps most error classes in internal files, which a program cannot
//! import, and a public module re-exports each: `NoConvergence` is defined in
//! `astrobaryon_wcs_solve` and imported from `astrobaryon.wcs`. A call that can fail often comes
//! from yet another module, so the program does not show where the class is (roadmap 4.2.19.32).

use super::Body;
use database::{File, LIBRARY_ROOT, Modules, STANDARD_MODULES, library_module, module_name};
use syntax::{Role, SyntaxKind};
use types::{Type, TypeKind};

/// The most re-exports followed from a public module to a class.
const MAXIMUM_CHAIN: usize = 8;

impl<'db> Body<'db> {
    /// The line that imports the error type `error`, `from linalg import LinAlgError`, when the
    /// file can write the type only after one: a class of another file that is no built-in and
    /// that no `from` line here names. None too when no module a program can import has it.
    pub(super) fn import_of(&self, error: Type<'db>) -> Option<String> {
        let TypeKind::Struct(class) = error.kind(self.db) else {
            return None;
        };
        let text = class.file.source(self.db).text();
        let name = self.db.parse(class.file).tree().text(class.name, text);
        let path = class.file.source(self.db).name();
        let imported = || {
            self.tree
                .children_with(self.tree.root(), Role::Body)
                .filter(|&statement| self.tree.kind(statement) == SyntaxKind::ImportFrom)
                .flat_map(|statement| self.tree.children_with(statement, Role::Item))
                .filter_map(|alias| self.tree.child(alias, Role::Name))
                .any(|imported| self.tree.text(imported, self.text) == name)
        };
        if class.file == self.lowerer.file
            || path == format!("{LIBRARY_ROOT}builtins.byn")
            || imported()
        {
            return None;
        }
        let module = if library_module(path).is_some() {
            let modules = database::modules(self.db, self.lowerer.package);
            STANDARD_MODULES
                .iter()
                .find(|module| {
                    modules
                        .library(module)
                        .is_some_and(|file| self.gives(modules, file, name, class.file, 0))
                })
                .map(|&module| module.to_owned())?
        } else {
            module_name(self.db, class.file).as_ref().ok()?.to_string()
        };
        Some(format!("from {module} import {name}"))
    }

    /// Whether the library file `file` defines the class `name` of the file `home`, or re-exports
    /// it with `from other import name as name` (decision 0062), after `depth` re-exports already.
    fn gives(&self, modules: &Modules, file: File, name: &str, home: File, depth: usize) -> bool {
        if file == home {
            return true;
        }
        let text = file.source(self.db).text();
        // Most modules never write the name, and reading their text costs less than their tree.
        if depth >= MAXIMUM_CHAIN || !text.contains(name) {
            return false;
        }
        let tree = self.db.parse(file).tree();
        tree.children_with(tree.root(), Role::Body)
            .filter(|&statement| tree.kind(statement) == SyntaxKind::ImportFrom)
            .any(|statement| {
                let reexported = tree.children_with(statement, Role::Item).any(|item| {
                    [Role::Name, Role::Alias].into_iter().all(|role| {
                        tree.child(item, role)
                            .is_some_and(|written| tree.text(written, text) == name)
                    })
                });
                reexported
                    && tree
                        .child(statement, Role::Module)
                        .and_then(|module| modules.library(tree.text(module, text)))
                        .is_some_and(|next| self.gives(modules, next, name, home, depth + 1))
            })
    }
}
