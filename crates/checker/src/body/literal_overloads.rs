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
use super::overloads::Given;
use crate::literals::{Value, listed};
use database::File;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Declaration, Item, Signature, Type};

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

    /// Reports an argument for a parameter that the overloads of `callee` in `file`, with their
    /// `signatures`, list literals for, where the argument is a literal none lists (point 4 of
    /// the amendment), or is not a literal and no overload takes the parameter as its plain
    /// type, as `quad`'s `weight=` held in a variable. An argument is matched to each
    /// overload's parameter by keyword, or by position.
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
            let mut parameter_name = None;
            let mut plain = false;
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
                let Some(found) = &listed[index] else {
                    plain = true;
                    continue;
                };
                parameter_name = Some(signature.parameters[index].name.clone());
                for value in found {
                    if !values.contains(value) {
                        values.push(value.clone());
                    }
                }
            }
            let Some(parameter) = parameter_name else {
                continue;
            };
            let shown: Vec<String> = values.iter().map(Value::shown).collect();
            let note = format!("`{parameter}` takes {}", shown.join(", "));
            let (message, label) = match written {
                Some(written) if !values.contains(written) => (
                    format!(
                        "`{}` is not a `{parameter}` that `{callee}` takes",
                        written.shown()
                    ),
                    "not one of the listed values",
                ),
                None if !plain => (
                    format!("the `{parameter}` of `{callee}` must be written as a literal"),
                    "not a literal",
                ),
                _ => continue,
            };
            self.untyped(arguments);
            return Err(self.lowerer.error(node, &message, label, Some(&note)));
        }
        Ok(())
    }

    /// Each argument's keyword and the literal it is written as, if any, from a trial check as
    /// [`Self::given`] makes; `None` when an argument's check reported an error.
    pub(super) fn written(
        &mut self,
        arguments: &Arguments,
    ) -> Option<Vec<(Option<String>, Option<Value>)>> {
        let (given, failed) = self.given(arguments);
        (!failed).then(|| {
            given
                .into_iter()
                .map(|(keyword, argument)| (keyword, argument.value))
                .collect()
        })
    }
}

impl<'db> Body<'db> {
    /// Checks a call of the one function `name` in the library file `file`, which has no
    /// overloads, against the literals its parameters list: a literal it does not list, or a
    /// variable where it lists literals, is the same error as for an overloaded name, so
    /// `least_squares(..., method="trf")` is an error naming `"lm"`.
    ///
    /// # Errors
    ///
    /// The call's type, unknown, after reporting the argument.
    pub(super) fn single_function_literals(
        &mut self,
        callee: &str,
        file: File,
        name: NodeId,
        arguments: &Arguments,
    ) -> Result<(), Type<'db>> {
        let item = Item::new(self.db, self.lowerer.package, file, name);
        let Declaration::Function(signature) = self.db.declaration(item).declaration.clone() else {
            return Ok(());
        };
        if self
            .listed_parameters(file, name, &signature)
            .iter()
            .all(Option::is_none)
        {
            return Ok(());
        }
        let Some(written) = self.written(arguments) else {
            return Ok(());
        };
        self.unlisted_literal(callee, file, &[(name, signature)], &written, arguments)
    }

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

/// The candidate of `fitting` whose every argument's rank is no higher than another's, each with
/// its ranks, or `None` when no one candidate is: point 4 of decision 0067.
pub(super) fn nearest<T: Copy>(fitting: &[(T, Vec<u8>)]) -> Option<T> {
    match all_nearest(fitting)[..] {
        [chosen] => Some(chosen),
        _ => None,
    }
}

/// Every candidate of `fitting` whose every argument's rank is no higher than another's: more than
/// one when a call is ambiguous.
pub(super) fn all_nearest<T: Copy>(fitting: &[(T, Vec<u8>)]) -> Vec<T> {
    fitting
        .iter()
        .filter(|(_, ranks)| {
            fitting
                .iter()
                .all(|(_, other)| ranks.iter().zip(other).all(|(mine, theirs)| mine <= theirs))
        })
        .map(|&(candidate, _)| candidate)
        .collect()
}

impl Given<'_> {
    /// The arguments `given`, each number literal of them taken as the number an optional holds
    /// too, as a call of a function with one definition takes it: `-1` for an `f64 | None`
    /// (roadmap 1.9.2163). Overloads are matched with these only when none fits without, so a
    /// call never moves from the overload it ran before.
    pub(super) fn climbing(given: &[(Option<String>, Self)]) -> Vec<(Option<String>, Self)> {
        given
            .iter()
            .map(|(keyword, argument)| {
                let mut argument = argument.clone();
                argument.climbs = true;
                (keyword.clone(), argument)
            })
            .collect()
    }
}

/// The one overload, among `signatures` with the literals each parameter lists in `listed`,
/// that lists a literal the call writes in `written`, matched by keyword or by position;
/// `None` when no overload or more than one does. The chooser checks a call that fits no
/// overload against this one, since the literal picked it, so the error names what is wrong
/// there rather than a parameter some other overload lacks.
pub(super) fn picked_by_literal(
    signatures: &[(NodeId, Signature<'_>)],
    listed: &[Vec<Option<Vec<Value>>>],
    written: &[(Option<String>, Option<Value>)],
) -> Option<NodeId> {
    let mut picked: Vec<NodeId> = Vec::new();
    for ((overload, signature), listed) in signatures.iter().zip(listed) {
        let lists = written
            .iter()
            .enumerate()
            .any(|(position, (keyword, value))| {
                let index = match keyword {
                    Some(name) => signature.parameters.iter().position(|p| &p.name == name),
                    None => (position < signature.parameters.len()).then_some(position),
                };
                matches!(
                    (value, index.and_then(|index| listed[index].as_ref())),
                    (Some(value), Some(values)) if values.contains(value)
                )
            });
        if lists && !picked.contains(overload) {
            picked.push(*overload);
        }
    }
    match picked[..] {
        [chosen] => Some(chosen),
        _ => None,
    }
}
