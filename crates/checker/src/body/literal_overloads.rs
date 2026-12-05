//! The overload chooser's side of literal parameter types (decision 0067, amendment of
//! 2026-12-05): which literals each overload's parameters list, and the compile error for a
//! call that writes a literal none of them lists.
//!
//! `solve_ivp`'s overloads list `"RK45"` and `"DOP853"` for `method`, and a third takes any
//! `str`. A call with `method="RK54"` would fit the third, so point 4 of the amendment makes it
//! an error naming the listed values, as decision 0065 point 2 made it before:
//!
//! ```text
//! error: `"RK54"` is not a `method` that `solve_ivp` takes
//! ```

use super::Body;
use super::calls::Arguments;
use crate::literals::{Value, listed};
use database::File;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Signature, Type};

impl<'db> Body<'db> {
    /// The literals each parameter of `signature`, the signature of the overload whose name is
    /// `overload` in `file`, lists when typed `Literal[...]`, in the order of the signature's
    /// parameters; `None` for a parameter of any other type.
    pub(super) fn listed_parameters(
        &self,
        file: File,
        overload: NodeId,
        signature: &Signature<'db>,
    ) -> Vec<Option<Vec<Value>>> {
        let tree = self.db.parse(file).tree();
        let text = file.source(self.db).text();
        let written: Vec<(String, Option<Vec<Value>>)> = tree
            .children_with(tree.root(), Role::Body)
            .find(|&statement| tree.child(statement, Role::Name) == Some(overload))
            .and_then(|definition| tree.child(definition, Role::Parameters))
            .into_iter()
            .flat_map(|parameters| tree.children(parameters))
            .filter(|&parameter| tree.kind(parameter) == SyntaxKind::Parameter)
            .filter_map(|parameter| {
                let name = tree
                    .text(tree.child(parameter, Role::Name)?, text)
                    .to_owned();
                let values = tree
                    .child(parameter, Role::Annotation)
                    .and_then(|annotation| listed(tree, text, annotation));
                Some((name, values))
            })
            .collect();
        signature
            .parameters
            .iter()
            .map(|parameter| {
                written
                    .iter()
                    .find(|(name, _)| *name == parameter.name)
                    .and_then(|(_, values)| values.clone())
            })
            .collect()
    }

    /// Reports an argument written as a literal that the overloads of `callee` in `file`, with
    /// their `signatures`, list
    /// literals for, where none lists this one: point 4 of the amendment. An argument is
    /// matched to each overload's parameter by keyword, or by position.
    ///
    /// # Errors
    ///
    /// The call's type, unknown, after reporting the first such argument, with the listed
    /// values in the note.
    pub(super) fn unlisted_literal(
        &mut self,
        callee: &str,
        file: File,
        signatures: &[(NodeId, Signature<'db>)],
        given: &[(Option<String>, Option<Value>)],
        arguments: &Arguments,
    ) -> Result<(), Type<'db>> {
        let nodes: Vec<NodeId> = arguments
            .positional
            .iter()
            .copied()
            .chain(arguments.keywords.iter().map(|&(_, value)| value))
            .collect();
        for (position, ((keyword, written), &node)) in given.iter().zip(&nodes).enumerate() {
            let Some(written) = written else {
                continue;
            };
            let mut parameter_name = None;
            let mut values: Vec<Value> = Vec::new();
            for (overload, signature) in signatures {
                let index = match keyword {
                    Some(name) => signature.parameters.iter().position(|p| &p.name == name),
                    None => (position < signature.parameters.len()).then_some(position),
                };
                let Some(index) = index else {
                    continue;
                };
                let listed = self.listed_parameters(file, *overload, signature);
                if let Some(found) = &listed[index] {
                    parameter_name = Some(signature.parameters[index].name.clone());
                    for value in found {
                        if !values.contains(value) {
                            values.push(value.clone());
                        }
                    }
                }
            }
            if let Some(parameter) = parameter_name
                && !values.contains(written)
            {
                let shown: Vec<String> = values.iter().map(Value::shown).collect();
                let message = format!(
                    "`{}` is not a `{parameter}` that `{callee}` takes",
                    written.shown()
                );
                let note = format!("`{parameter}` takes {}", shown.join(", "));
                self.untyped(arguments);
                return Err(self.lowerer.error(
                    node,
                    &message,
                    "not one of the listed values",
                    Some(&note),
                ));
            }
        }
        Ok(())
    }
}

impl<'db> Body<'db> {
    /// Whether the generic function being checked, named `name`, and the earlier generic
    /// overload `earlier`, with signature `signature`, are told apart by literals (card 83):
    /// they list literals for the same parameter and no literal twice, or one lists literals
    /// for a parameter the other takes as its plain type, as the fallback for a variable, or
    /// does not have, as `quad` without `weight=` beside its weighted overloads. Two
    /// overloads that list a literal twice are reported here, at `name`.
    pub(super) fn separated_by_literals(
        &mut self,
        name: NodeId,
        earlier: NodeId,
        signature: &Signature<'db>,
    ) -> bool {
        let file = self.lowerer.file;
        let mine = self.signature.clone();
        let mine: Vec<(String, Option<Vec<Value>>)> = mine
            .parameters
            .iter()
            .map(|parameter| parameter.name.clone())
            .zip(self.listed_parameters(file, name, &mine))
            .collect();
        let theirs: Vec<(String, Option<Vec<Value>>)> = signature
            .parameters
            .iter()
            .map(|parameter| parameter.name.clone())
            .zip(self.listed_parameters(file, earlier, signature))
            .collect();
        let mut separated = false;
        for (parameter, listed) in &mine {
            let other = theirs
                .iter()
                .find(|(name, _)| name == parameter)
                .map(|(_, listed)| listed);
            match (listed, other) {
                (Some(mine), Some(Some(theirs))) => {
                    if let Some(twice) = mine.iter().find(|value| theirs.contains(value)) {
                        let message = format!(
                            "`{}` lists `{}` for `{parameter}`, as another overload does",
                            self.tree.text(name, self.text),
                            twice.shown()
                        );
                        self.lowerer.error(
                            name,
                            &message,
                            "a literal listed twice",
                            Some("each literal picks one overload, so no two may list it"),
                        );
                        return true;
                    }
                    separated = true;
                }
                // The other takes the parameter as its plain type, or has no such parameter, so
                // a call that writes one of these literals cannot fit it.
                (Some(_), Some(None) | None) | (None, Some(Some(_))) => separated = true,
                _ => {}
            }
        }
        let lists_alone = theirs.iter().any(|(parameter, listed)| {
            listed.is_some() && !mine.iter().any(|(name, _)| name == parameter)
        });
        separated || lists_alone
    }
}
