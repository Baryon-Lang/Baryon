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
use crate::receivers;
use database::File;
use diagnostics::Diagnostic;
use std::collections::BTreeMap;
use syntax::NodeId;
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
                .entry(crate::embed::item_name(self.db, method))
                .or_default()
                .push(method);
        }
        let owner = (self.file, entry.name);
        let class_name = self.text(entry.name);
        for (name, defined) in by_name {
            let mut seen: Vec<Item<'_>> = Vec::new();
            for &method in &defined {
                let Some(&earlier) = seen
                    .iter()
                    .find(|&&earlier| self.clash(earlier, method, owner))
                else {
                    seen.push(method);
                    continue;
                };
                let property = is_property(self.db, earlier) || is_property(self.db, method);
                let (message, note) = if property {
                    (
                        format!("`{name}` is defined twice in `{class_name}`"),
                        "a property is read without parentheses, so its name has one \
                         definition for each receiver type (decisions 0083, 0086 and 0087)",
                    )
                } else {
                    let message = format!(
                        "`{class_name}` defines `{name}` twice with the same parameter types"
                    );
                    let typed = receivers::receiver_arguments(self.db, earlier, owner).is_some()
                        || receivers::receiver_arguments(self.db, method, owner).is_some();
                    let note = if typed {
                        "each definition for a receiver type, and each for every type, takes \
                         different parameter types, so the compiler can pick one by its \
                         arguments (decisions 0086 and 0087)"
                    } else {
                        "each definition of a method takes different parameter types, so the \
                         compiler can pick one by its arguments (decision 0086)"
                    };
                    (message, note)
                };
                diagnostics.push(
                    Diagnostic::error(message)
                        .with_primary(self.tree.span(method.name(self.db)), "defined again")
                        .with_secondary(self.tree.span(earlier.name(self.db)), "first here")
                        .with_note(note),
                );
            }
        }
    }

    /// Whether the methods `earlier` and `later`, of one name in the struct `class`, could never
    /// be told apart: both exist for some receiver type (decision 0087), and one is a property or
    /// both take the same parameter types.
    fn clash(&self, earlier: Item<'_>, later: Item<'_>, class: (File, NodeId)) -> bool {
        let (first, second) = (
            receivers::receiver_arguments(self.db, earlier, class),
            receivers::receiver_arguments(self.db, later, class),
        );
        if first.is_some() && second.is_some() && first != second {
            return false;
        }
        is_property(self.db, earlier)
            || is_property(self.db, later)
            || receivers::same_parameters(self.db, (earlier, later), class)
    }
}
