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
use super::literal_overloads::all_nearest;
use super::operator_methods::Method;
use super::overload_notes::Candidate;
use super::overloads::Given;
use super::relations;
use crate::outline::outline;
use database::library_module;
use syntax::NodeId;
use types::{Callee, Declaration, Item, Parameter, Type, TypeKind};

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
        let fit = |given: &[(Option<String>, Given<'db>)]| -> Vec<(usize, Vec<u8>)> {
            candidates
                .iter()
                .enumerate()
                .filter_map(|(index, (item, signature))| {
                    let parameters = signature.parameters.get(skip..).unwrap_or_default();
                    self.method_ranks((*item, skip), parameters, given, arguments)
                        .map(|ranks| (index, ranks))
                })
                .collect()
        };
        let mut fitting = fit(&given);
        if fitting.is_empty() {
            fitting = fit(&Given::climbing(&given));
        }
        let best = all_nearest(&fitting);
        if let [chosen] = best[..] {
            return Ok(candidates[chosen].clone());
        }
        // A library class whose overloads all have defaults, as `timedelta` has one for whole
        // numbers and one for fractions, is built from nothing by the first.
        if let (&[first, _, ..], true) = (&best[..], given.is_empty())
            && library_module(candidates[first].0.file(self.db).source(self.db).name()).is_some()
        {
            return Ok(candidates[first].clone());
        }
        let tied: Vec<_> = best
            .iter()
            .map(|&index| {
                candidates[index]
                    .1
                    .parameters
                    .get(skip..)
                    .unwrap_or_default()
            })
            .collect();
        if let Some(exact) = self.exact_for_lambdas(&tied, arguments) {
            return Ok(candidates[best[exact]].clone());
        }
        if fitting.is_empty() {
            if let Some(refused) = self.refused_pillow_parameters(callee, candidates, arguments) {
                return Err(refused);
            }
            let shown: Vec<Candidate<'db>> = candidates
                .iter()
                .map(|(item, signature)| {
                    let count = signature.parameters.len();
                    let positional = self.positional_method_parameters(*item, count);
                    Candidate {
                        header: self.method_header(*item),
                        parameters: signature
                            .parameters
                            .get(skip..)
                            .unwrap_or_default()
                            .to_vec(),
                        positional: positional.saturating_sub(skip),
                    }
                })
                .collect();
            let hint = self.refused_note(&shown, &given, arguments, |index, place, given| {
                let parameter = shown[index].parameters[place].ty;
                self.parameter_ranks(candidates[index].0, skip + place, parameter, given)
                    .is_some()
            });
            let message = format!("no overload of `{callee}` takes these arguments");
            return Err(self
                .lowerer
                .error(node, &message, "no overload fits", Some(&hint)));
        }
        let shown: Vec<String> = fitting
            .iter()
            .map(|&(index, _)| format!("`{}`", self.method_header(candidates[index].0)))
            .collect();
        let message = format!("this call of `{callee}` fits more than one overload");
        let hint = format!("the overloads are {}", shown.join(", "));
        Err(self
            .lowerer
            .error(node, &message, "ambiguous call", Some(&hint)))
    }

    /// Reports each keyword of `arguments` that Pillow's method `callee` has and none of
    /// `candidates`, the overloads of the one in `images`, takes, with what to write instead. The
    /// list of overloads would not say. `None` when there is no such keyword.
    fn refused_pillow_parameters(
        &mut self,
        callee: &str,
        candidates: &[Method<'db>],
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let target = Callee::Method(candidates.first()?.0);
        let mut refused = None;
        for &(name, _) in &arguments.keywords {
            let written = self.tree.text(name, self.text);
            let taken = candidates.iter().any(|(_, signature)| {
                let mut parameters = signature.parameters.iter();
                parameters.any(|parameter| parameter.name == written)
            });
            if taken {
                continue;
            }
            if let Some(note) = self.pillow_parameter_note(&target, callee, written) {
                let message = format!("`{callee}` has no parameter `{written}`");
                refused = Some(
                    self.lowerer
                        .error(name, &message, "unknown parameter", Some(note)),
                );
            }
        }
        refused
    }

    /// The rank at which each of `given`, the call's arguments in order, fits its parameter of
    /// `parameters`, the parameters of the method `item` after its first `skip`, or `None`
    /// when one does not fit, a keyword names no parameter, more are given in order than stand
    /// before `*`, or a parameter without a default is left out.
    fn method_ranks(
        &self,
        (item, skip): (Item<'db>, usize),
        parameters: &[Parameter<'db>],
        given: &[(Option<String>, Given<'db>)],
        arguments: &Arguments,
    ) -> Option<Vec<u8>> {
        let count = skip + parameters.len();
        if skip + arguments.positional.len() > self.positional_method_parameters(item, count) {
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
            if self.takes_unit_name(item.file(self.db), &parameters[index], argument.ty) {
                ranks.push(0);
                continue;
            }
            ranks.extend(self.parameter_ranks(
                item,
                skip + index,
                parameters[index].ty,
                argument,
            )?);
        }
        let complete = parameters
            .iter()
            .zip(&filled)
            .all(|(parameter, &filled)| filled || parameter.default);
        complete.then_some(ranks)
    }

    /// The rank at which `argument` fits the parameter at `index` of the method `item`, whose
    /// type is `parameter` with the class's type arguments in place, or `None` when it does
    /// not fit. A display that holds a number literal has a rank for each item (the
    /// `display_overloads` module).
    ///
    /// A parameter whose written type names a type parameter, the struct's or the method's
    /// own, fits an argument its bound takes at [`GENERIC`], after every concrete fit, so a
    /// concrete definition is chosen first, as decision 0067 point 6 chooses a generic library
    /// overload only when no concrete one fits, even once the class's type argument has
    /// replaced the struct's parameter, so `put(x: i64)` wins over `put(x: T)` on a `Box[i64]`
    /// (roadmap 1.9.451). An argument the parameter only holds, as `A` in `A | B` or `f64` in
    /// `f64 | None`, ranks after one of exactly its type.
    pub(super) fn parameter_ranks(
        &self,
        item: Item<'db>,
        index: usize,
        parameter: Type<'db>,
        argument: &Given<'db>,
    ) -> Option<Vec<u8>> {
        if relations::is_open(self.db, parameter) {
            return self
                .takes_generic(parameter, argument.ty)
                .then(|| vec![GENERIC; argument.leaves()]);
        }
        let mut ranks = self.converting_ranks(parameter, argument)?;
        // An argument of exactly the parameter's type comes before one the parameter only
        // holds, as a union or an optional holds it (decision 0086 point 2); number types keep
        // the literal ladder's ranks, and so do the items of a display.
        let by_ladder = match parameter.kind(self.db) {
            TypeKind::Primitive(_) => true,
            TypeKind::Optional(_) => false,
            _ => self.display_places(parameter, argument).is_some(),
        };
        if parameter != argument.ty && !by_ladder {
            for rank in &mut ranks {
                *rank += 2;
            }
        }
        let written_open = match &self.db.declaration(item).declaration {
            Declaration::Function(signature) => signature
                .parameters
                .get(index)
                .is_some_and(|written| relations::is_open(self.db, written.ty)),
            _ => false,
        };
        if written_open {
            ranks.fill(GENERIC);
        }
        Some(ranks)
    }

    /// The ranks at which `argument` fits `parameter`, as `display_ranks` gives them, or 2 for a
    /// quantity in another unit of the parameter's kind, which fits after one in exactly its unit
    /// and is converted as a plain call converts it (decision 0078 point 4, roadmap 1.9.452 for
    /// methods and 4.2.18.2 for library functions), and so for each quantity of a tuple written out
    /// in the call.
    pub(super) fn converting_ranks(
        &self,
        parameter: Type<'db>,
        argument: &Given<'db>,
    ) -> Option<Vec<u8>> {
        let converts = || {
            let fits = self.converts_to(parameter, argument.ty)
                || self.tuple_converts(parameter, argument);
            fits.then(|| vec![2; argument.leaves()])
        };
        self.display_ranks(parameter, argument).or_else(converts)
    }

    /// Whether `found` is a quantity that a place of the quantity type `parameter` takes by
    /// converting it: the same number type, in another unit of the same kind.
    /// `Quantity[u.pc] | None` takes what `Quantity[u.pc]` takes.
    pub(super) fn converts_to(&self, parameter: Type<'db>, found: Type<'db>) -> bool {
        let parameter = match parameter.kind(self.db) {
            TypeKind::Optional(inner) => *inner,
            _ => parameter,
        };
        match (self.quantity_parts(parameter), self.quantity_parts(found)) {
            (Some((value, target)), Some((found_value, unit))) => {
                value == found_value && unit != target && unit.conversion_factor(&target).is_ok()
            }
            _ => false,
        }
    }

    /// Whether `argument` is a tuple written out in the call that a place of the tuple type
    /// `parameter` takes by converting some of its quantities ([`Self::converts_to`]). A tuple
    /// held in a variable keeps its units, since its items have no place of their own in the call.
    fn tuple_converts(&self, parameter: Type<'db>, argument: &Given<'db>) -> bool {
        match (parameter.kind(self.db), argument.ty.kind(self.db)) {
            (TypeKind::Tuple(places), TypeKind::Tuple(items)) if argument.tuple => {
                places.len() == items.len()
                    && places
                        .iter()
                        .zip(items)
                        .all(|(place, item)| place == item || self.converts_to(*place, *item))
            }
            _ => false,
        }
    }

    /// Whether `argument` can be given for the parameter type `parameter`, which names a type
    /// parameter: a type parameter takes what satisfies its bound, an array or a list one of
    /// such elements, and any other shape is left to the call's own check.
    fn takes_generic(&self, parameter: Type<'db>, argument: Type<'db>) -> bool {
        match parameter.kind(self.db) {
            TypeKind::Parameter { .. }
            | TypeKind::Array { .. }
            | TypeKind::DeviceArray { .. }
            | TypeKind::List(_)
            | TypeKind::Dict { .. } => self.unifies(parameter, argument),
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
