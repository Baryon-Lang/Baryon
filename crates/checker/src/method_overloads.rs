//! A struct's methods that share a name (decision 0086, roadmap 1.7.27; record 0081 for the
//! operator methods, roadmap 3.34).
//!
//! A struct may define a method, `__init__` included, more than once, each taking different
//! parameter types, as the standard library's functions may share a name (decision 0067): a
//! `Time` has an `__init__` for a `str` and one for an `f64`, and `Time(x)` picks by `x`'s
//! type. Two definitions whose parameters have the same types could never be told apart, so
//! that is an error here, at the class, and so is a second definition of a property's name,
//! which is read without parentheses:
//!
//! ```text
//! error: `Time` defines `__init__` twice with the same parameter types
//! ```

use crate::classes::Classes;
use crate::outline::Entry;
use crate::properties::is_property;
use diagnostics::Diagnostic;
use std::collections::BTreeMap;
use types::{Declaration, Item};

impl Classes<'_> {
    /// Reports a method of the struct `entry` defined twice with the same parameter types.
    pub(crate) fn method_overloads(&self, entry: &Entry, diagnostics: &mut Vec<Diagnostic>) {
        let class = Item::new(self.db, self.package, self.file, entry.name);
        let Declaration::Struct { methods, .. } = &self.db.declaration(class).declaration else {
            return;
        };
        let mut by_name: BTreeMap<&str, Vec<Item<'_>>> = BTreeMap::new();
        for &method in methods {
            by_name
                .entry(self.text(method.name(self.db)))
                .or_default()
                .push(method);
        }
        let class_name = self.text(entry.name);
        for (name, defined) in by_name {
            // A property is read without parentheses, so its name has one definition (0083).
            if let [first, rest @ ..] = &defined[..]
                && !rest.is_empty()
                && defined.iter().any(|&method| is_property(self.db, method))
            {
                for later in rest {
                    diagnostics.push(
                        Diagnostic::error(format!("`{name}` is defined twice in `{class_name}`"))
                            .with_primary(self.tree.span(later.name(self.db)), "defined again")
                            .with_secondary(self.tree.span(first.name(self.db)), "first here")
                            .with_note(
                                "a property is read without parentheses, so its name has one \
                                 definition (decisions 0083 and 0086)",
                            ),
                    );
                }
                continue;
            }
            let mut seen = Vec::new();
            for &method in &defined {
                let types: Option<Vec<_>> = match &self.db.declaration(method).declaration {
                    Declaration::Function(signature) => Some(
                        signature
                            .parameters
                            .iter()
                            .map(|parameter| parameter.ty)
                            .collect(),
                    ),
                    _ => None,
                };
                if let Some(&(earlier, _)) = seen.iter().find(|(_, earlier)| *earlier == types) {
                    diagnostics.push(
                        Diagnostic::error(format!(
                            "`{class_name}` defines `{name}` twice with the same parameter types"
                        ))
                        .with_primary(self.tree.span(method.name(self.db)), "defined again")
                        .with_secondary(self.tree.span(Item::name(earlier, self.db)), "first here")
                        .with_note(
                            "each definition of a method takes different parameter types, so \
                             the compiler can pick one by its arguments (decision 0086)",
                        ),
                    );
                } else {
                    seen.push((method, types));
                }
            }
        }
    }
}
