//! Calls of a struct's overloaded methods and `__init__` (decision 0086, roadmap 1.7.27).
//!
//! A struct may define a method, or `__init__`, more than once with different parameter types.
//! A call checks its arguments once without an expected type, as a call of an overloaded
//! library function does (the `overloads` module, decision 0067), and keeps the definitions
//! whose parameters take them: an argument fits a parameter of a compatible type, a number
//! literal also fits a wider number type at a rank, and a parameter whose type names a type
//! parameter, the struct's or the method's own, fits an argument that satisfies its bound, at
//! a rank after every concrete fit. Of
//! the definitions that fit, the one whose every argument's rank is no higher than another's is
//! chosen, and the call is then checked against it as an ordinary call. None fitting, or two
//! fitting equally well, is an error that lists every definition:
//!
//! ```text
//! error: this call of `Time` fits more than one overload
//! ```

use super::Body;
use super::calls::Arguments;
use super::operator_methods::Method;
use super::overloads::Given;
use super::relations;
use crate::outline::outline;
use syntax::NodeId;
use types::{Item, Parameter, Type, TypeKind};

/// The rank at which a parameter whose type names a type parameter takes an argument: after
/// every rank a concrete parameter gives, the widest literal's included.
const GENERIC: u8 = 8;

impl<'db> Body<'db> {
    /// The definition of `candidates`, the overloads of the method `callee`, each with its
    /// signature, that the call `node` with `arguments` runs. The first `skip` parameters of
    /// each are not matched to arguments: 1 where the receiver is passed as `self`, 0 for a
    /// class call. When an argument has an error of its own, nothing more is reported.
    pub(super) fn choose_method(
        &mut self,
        node: NodeId,
        callee: &str,
        candidates: &[Method<'db>],
        skip: usize,
        arguments: &Arguments,
    ) -> Result<Method<'db>, Type<'db>> {
        let (given, failed) = self.given(arguments);
        let unknown = given
            .iter()
            .any(|(_, given)| matches!(given.ty.kind(self.db), TypeKind::Unknown));
        if failed || unknown {
            return Err(self.lowerer.unknown());
        }
        let fitting: Vec<(usize, Vec<u8>)> = candidates
            .iter()
            .enumerate()
            .filter_map(|(index, (_, signature))| {
                let parameters = signature.parameters.get(skip..).unwrap_or_default();
                self.method_ranks(parameters, &given, arguments)
                    .map(|ranks| (index, ranks))
            })
            .collect();
        let best: Vec<usize> = fitting
            .iter()
            .filter(|(_, ranks)| {
                fitting
                    .iter()
                    .all(|(_, other)| ranks.iter().zip(other).all(|(mine, theirs)| mine <= theirs))
            })
            .map(|&(index, _)| index)
            .collect();
        if let [chosen] = best[..] {
            return Ok(candidates[chosen].clone());
        }
        let shown: Vec<String> = if fitting.is_empty() {
            (0..candidates.len()).collect::<Vec<usize>>()
        } else {
            fitting.iter().map(|&(index, _)| index).collect()
        }
        .into_iter()
        .map(|index| format!("`{}`", self.method_header(candidates[index].0)))
        .collect();
        let (message, label) = if fitting.is_empty() {
            (
                format!("no overload of `{callee}` takes these arguments"),
                "no overload fits",
            )
        } else {
            (
                format!("this call of `{callee}` fits more than one overload"),
                "ambiguous call",
            )
        };
        let hint = format!("the overloads are {}", shown.join(", "));
        Err(self.lowerer.error(node, &message, label, Some(&hint)))
    }

    /// The rank at which each of `given`, the call's arguments in order, fits its parameter of
    /// `parameters`, or `None` when one does not fit, a keyword names no parameter, or a
    /// parameter without a default is left out. A parameter whose type names a type parameter
    /// fits an argument that its bound takes at [`GENERIC`], after every concrete fit, so a
    /// concrete definition is chosen first, as decision 0067 point 6 chooses a generic library
    /// overload only when no concrete one fits; the call's own check then finds the type
    /// argument.
    fn method_ranks(
        &self,
        parameters: &[Parameter<'db>],
        given: &[(Option<String>, Given<'db>)],
        arguments: &Arguments,
    ) -> Option<Vec<u8>> {
        if arguments.positional.len() > parameters.len() {
            return None;
        }
        let mut filled = vec![false; parameters.len()];
        let mut ranks = Vec::new();
        for (position, (keyword, argument)) in given.iter().enumerate() {
            let index = match keyword {
                Some(name) => parameters
                    .iter()
                    .position(|parameter| &parameter.name == name)?,
                None => position,
            };
            if filled[index] {
                return None;
            }
            filled[index] = true;
            let parameter = parameters[index].ty;
            ranks.push(if relations::is_open(self.db, parameter) {
                self.takes_generic(parameter, argument.ty)
                    .then_some(GENERIC)?
            } else {
                self.rank(parameter, None, argument)?
            });
        }
        let complete = parameters
            .iter()
            .zip(&filled)
            .all(|(parameter, &filled)| filled || parameter.default);
        complete.then_some(ranks)
    }

    /// Whether `argument` can be given for the parameter type `parameter`, which names a type
    /// parameter: a type parameter takes what satisfies its bound, an array or a list one of
    /// such elements, and any other shape is left to the call's own check.
    fn takes_generic(&self, parameter: Type<'db>, argument: Type<'db>) -> bool {
        match parameter.kind(self.db) {
            TypeKind::Parameter { .. } | TypeKind::Array { .. } | TypeKind::List(_) => {
                self.unifies(parameter, argument)
            }
            _ => true,
        }
    }

    /// The header of the method `item` as written, `def __init__(self, text: str)`, on one
    /// line, for listing a method's overloads.
    pub(super) fn method_header(&self, item: Item<'db>) -> String {
        let file = item.file(self.db);
        let name = item.name(self.db);
        let tree = self.db.parse(file).tree();
        let text = file.source(self.db).text();
        match outline(self.db, file).get(name) {
            Some(entry) => {
                let start = tree.span(entry.statement).start() as usize;
                super::overload_headers::one_line(&text[start..])
            }
            None => tree.text(name, text).to_owned(),
        }
    }
}
