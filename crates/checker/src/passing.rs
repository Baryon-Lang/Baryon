//! Parameters a call may pass in only one way: by position alone, those written before `/`, and by
//! name alone, those written after `*` (decision 0117).
//!
//! A signature holds only what a parameter is, as every stage after the checker needs, so the
//! two marks are read from the definition where a call or a trait is checked against it.

use crate::outline::outline;
use database::Db;
use syntax::Role;
use types::Item;

/// The parameters of a function that a call may pass in only one way, by name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct OneWay {
    /// Those written before `/`, passed by position only.
    by_position: Vec<String>,
    /// Those written after `*`, passed by name only, each with whether it has a default.
    by_name: Vec<(String, bool)>,
}

impl OneWay {
    /// Whether `parameter` is passed by position only.
    pub(crate) fn by_position(&self, parameter: &str) -> bool {
        self.by_position.iter().any(|name| name == parameter)
    }

    /// Whether `parameter` is passed by name only.
    pub(crate) fn by_name(&self, parameter: &str) -> bool {
        self.by_name.iter().any(|(name, _)| name == parameter)
    }

    /// How many parameters are passed by name only. They are a function's last.
    pub(crate) fn count_by_name(&self) -> usize {
        self.by_name.len()
    }

    /// The names of the parameters that are passed by name only, in the order they are written.
    pub(crate) fn names_by_name(&self) -> impl Iterator<Item = &str> {
        self.by_name.iter().map(|(name, _)| name.as_str())
    }

    /// The first parameter that is passed by name only and has no default, if there is one.
    pub(crate) fn required_by_name(&self) -> Option<&str> {
        self.by_name
            .iter()
            .find(|(_, default)| !default)
            .map(|(name, _)| name.as_str())
    }
}

/// The parameters of the function or method `item` that a call may pass in only one way. Those of
/// anything else, a class among them, may all be passed either way.
pub(crate) fn one_way(db: &dyn Db, item: Item<'_>) -> OneWay {
    let file = item.file(db);
    let source = db.parse(file);
    let (tree, text) = (source.tree(), file.source(db).text());
    let Some(parameters) = outline(db, file)
        .get(item.name(db))
        .and_then(|entry| tree.child(entry.statement, Role::Parameters))
    else {
        return OneWay::default();
    };
    let named = |role| {
        tree.children_with(parameters, role)
            .filter_map(|parameter| {
                let name = tree.text(tree.child(parameter, Role::Name)?, text);
                let default = tree.child(parameter, Role::Default).is_some();
                Some((name.to_owned(), default))
            })
    };
    OneWay {
        by_position: named(Role::PositionalOnly).map(|(name, _)| name).collect(),
        by_name: named(Role::KeywordOnly).collect(),
    }
}
