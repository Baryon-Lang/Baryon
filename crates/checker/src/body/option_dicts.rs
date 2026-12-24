//! `matplotlib`'s dicts of settings, `arrowprops=dict(arrowstyle="->", lw=2)` and
//! `bbox=dict(boxstyle="round")`, which are structs in `byplot` (roadmap 3.15.17).
//!
//! A Baryon dict holds one type of value (decision 0071), so `Axes.annotate` and `Axes.text` take a
//! `FancyArrowPatch` and a `FancyBboxPatch`, `matplotlib`'s own classes for these keys. The dict is
//! what every script and guide writes, so its error shows the program's own keys as the arguments
//! of the struct.

use super::Body;
use super::calls::Arguments;
use database::File;
use syntax::{NodeId, Role, SyntaxKind};
use types::Type;

/// The struct of `byplot` that holds what `matplotlib` gives the parameter `parameter` as a dict.
fn settings_of(parameter: &str) -> Option<&'static str> {
    match parameter {
        "arrowprops" => Some("FancyArrowPatch"),
        "bbox" => Some("FancyBboxPatch"),
        _ => None,
    }
}

/// The struct of `byplot` whose settings the key `key` can only be one of.
fn struct_with(key: &str) -> Option<&'static str> {
    match key {
        "arrowstyle" => Some("FancyArrowPatch"),
        "boxstyle" => Some("FancyBboxPatch"),
        _ => None,
    }
}

/// The name in full of a short key: `linewidth` for `lw`.
fn full_key(key: &str) -> &str {
    match key {
        "lw" => "linewidth",
        "fc" => "facecolor",
        "ec" => "edgecolor",
        _ => key,
    }
}

impl<'db> Body<'db> {
    /// Reports a dict that a keyword of `arguments` gives a method of the library file `file`
    /// where `byplot` takes a struct, and checks the other arguments. `None` when there is none.
    pub(super) fn refused_settings(
        &mut self,
        file: File,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let given = arguments.keywords.iter().find_map(|&(name, value)| {
            let parameter = self.tree.text(name, self.text);
            self.settings_entries(value)
                .is_some()
                .then_some((parameter, value))
        });
        let (parameter, value) = given?;
        let refused = self.refused_setting(file, parameter, value)?;
        let others = arguments.keywords.iter().map(|&(_, other)| other);
        for other in arguments.positional.iter().copied().chain(others) {
            if other != value {
                self.expression(other, None);
            }
        }
        Some(refused)
    }

    /// Reports `value`, given to the parameter `parameter` of a method of the library file `file`,
    /// when it is a dict and `byplot` takes a struct there. `None` for any other argument.
    pub(super) fn refused_setting(
        &mut self,
        file: File,
        parameter: &str,
        value: NodeId,
    ) -> Option<Type<'db>> {
        let name = settings_of(parameter).filter(|_| self.is_plotting(file))?;
        let entries = self.settings_entries(value)?;
        let message = format!("`{parameter}` is a `{name}`, not a dict");
        let hint = format!(
            "write its keys as arguments: `{parameter}=plt.{name}({})`",
            entries.join(", ")
        );
        Some(
            self.lowerer
                .error(value, &message, "a dict of settings", Some(&hint)),
        )
    }

    /// The note for the call `dict(...)` with `arguments` when its keys are those of one of
    /// `byplot`'s structs: a script may give the dict a name before it draws.
    pub(super) fn settings_note(&self, arguments: &Arguments) -> Option<String> {
        let mut keys = arguments.keywords.iter();
        let name = keys.find_map(|&(key, _)| struct_with(self.tree.text(key, self.text)))?;
        let entries = self.keyword_entries(arguments);
        Some(format!(
            "`byplot` takes a struct: `plt.{name}({})`",
            entries.join(", ")
        ))
    }

    /// The entries of `value` written as keyword arguments, when it is a dict display or a call
    /// `dict(...)`.
    fn settings_entries(&self, value: NodeId) -> Option<Vec<String>> {
        match self.tree.kind(value) {
            SyntaxKind::Dictionary => Some(
                self.tree
                    .children_with(value, Role::Item)
                    .filter_map(|entry| {
                        let key = self.tree.child(entry, Role::Key)?;
                        let item = self.tree.child(entry, Role::Value)?;
                        let key = self.tree.text(key, self.text);
                        let key = key.trim_matches(['"', '\'']);
                        Some(format!("{}={}", full_key(key), self.quoted(item)))
                    })
                    .collect(),
            ),
            SyntaxKind::Call => {
                let function = self.tree.child(value, Role::Function)?;
                (self.tree.text(function, self.text) == "dict")
                    .then(|| self.keyword_entries(&self.arguments(value)))
            }
            _ => None,
        }
    }

    /// The keyword arguments `arguments` with the short names of `matplotlib` in full.
    fn keyword_entries(&self, arguments: &Arguments) -> Vec<String> {
        let mut entries = Vec::new();
        for &(key, value) in &arguments.keywords {
            let key = full_key(self.tree.text(key, self.text));
            entries.push(format!("{key}={}", self.quoted(value)));
        }
        entries
    }
}
