//! Overloaded library functions (decision 0067): a standard-library module may define one
//! function name more than once, and each call runs the overload its arguments fit.
//!
//! The resolver binds the name to its first definition; the overloads are the functions of the
//! same name in the same file. A call checks its arguments once without an expected type to
//! learn their types, discards what that check reported, and keeps the overloads whose
//! parameters accept them: an argument fits a parameter of a compatible type, and a number
//! literal also fits a wider number type, at a rank (point 4 of the decision): an int literal
//! fits an integer type at rank 0, a float at 1 and a complex number at 2, and a float literal a
//! float at 0 and a complex number at 1. A quantity also fits a parameter in another unit of its
//! kind, at a rank after one in exactly its unit. Of the overloads that fit, the one whose every
//! argument's rank is no higher than another's wins; when none is, the call is ambiguous. When
//! nothing fits, a number literal is also taken as the number an optional holds, so `vmin=-1`
//! fits a `vmin: f64 | None` (roadmap 1.9.2163). A lambda fits a `Callable` of as many values as
//! it takes, since its types come from there, and what it gives chooses between overloads that
//! nothing else does (`lambda_overloads`). A
//! generic overload, whose bound excludes the concrete overloads' types (point 6), is chosen
//! when no concrete one fits. The chosen overload is then checked as an ordinary call, so
//! every error the call has is reported against it.

use super::Body;
use super::calls::Arguments;
use super::literal_overloads::{all_nearest, nearest, picked_by_literal};
use super::relations::compatible;
use crate::literals::Value;
use crate::passing::one_way;
use database::{File, library_module};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Declaration, Item, Mode, Primitive, Signature, Type, TypeKind};

/// What a call's argument is, for choosing an overload: its type, and whether it is a number
/// literal, which fits wider number types.
#[derive(Clone)]
pub(super) struct Given<'db> {
    /// The argument's type, checked without an expected type.
    pub(super) ty: Type<'db>,
    /// Whether it is an int literal, a float literal or neither, signs included.
    pub(super) literal: Literal,
    /// The literal it is written as, for a `Literal[...]` parameter: a string, an integer or a
    /// `bool`.
    pub(super) value: Option<Value>,
    /// The items of a tuple or list written out that holds a number literal; empty for any other
    /// argument.
    pub(super) parts: Vec<Given<'db>>,
    /// Whether a number literal also climbs to the number an optional holds, `-1` to an
    /// `f64 | None`; `false` until no overload fits without it (see [`Given::climbing`]).
    pub(super) climbs: bool,
    /// Whether it is a tuple written out in the call, whose quantities convert one by one.
    pub(super) tuple: bool,
    /// How many values a lambda takes; `None` for any other argument.
    pub(super) lambda: Option<usize>,
}

/// The kind of number literal an argument is.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Literal {
    /// `2` or `-2`.
    Integer,
    /// `2.0` or `-2.0`.
    Float,
    /// Any other expression.
    No,
}

impl<'db> Body<'db> {
    /// The overloads of the function `name` defines in `file`: every top-level function of the
    /// same name, in source order, when `file` is a library file and there is more than one;
    /// otherwise empty.
    pub(super) fn overloads(&self, file: File, name: NodeId) -> Vec<NodeId> {
        if library_module(file.source(self.db).name()).is_none() {
            return Vec::new();
        }
        let tree = self.db.parse(file).tree();
        let text = file.source(self.db).text();
        let wanted = tree.text(name, text);
        let found: Vec<NodeId> = tree
            .children_with(tree.root(), Role::Body)
            .filter(|&statement| tree.kind(statement) == SyntaxKind::FunctionDefinition)
            .filter_map(|statement| tree.child(statement, Role::Name))
            .filter(|&node| tree.text(node, text) == wanted)
            .collect();
        if found.len() > 1 { found } else { Vec::new() }
    }

    /// The overload of `overloads`, defined in `file`, that the call `node` runs, or an error
    /// naming the overloads when none fits or two fit equally well. `callee` is the name as
    /// written. When an argument has an error of its own, the call reports nothing more: the
    /// argument's unknown type would fit every overload and read as an ambiguous call, and the
    /// caller's check of the arguments reports the argument's error alone.
    pub(super) fn choose_overload(
        &mut self,
        node: NodeId,
        callee: &str,
        file: File,
        overloads: &[NodeId],
        arguments: &Arguments,
    ) -> Result<NodeId, Type<'db>> {
        let (given, failed) = self.given(arguments);
        let unknown = |(_, given): &(Option<String>, Given<'db>)| {
            matches!(given.ty.kind(self.db), TypeKind::Unknown)
        };
        if failed || given.iter().any(unknown) {
            return Err(self.lowerer.unknown());
        }
        let signatures: Vec<(NodeId, Signature<'db>)> = overloads
            .iter()
            .filter_map(|&overload| {
                let item = Item::new(self.db, self.lowerer.package, file, overload);
                match self.db.declaration(item).declaration.clone() {
                    Declaration::Function(signature) => Some((overload, signature)),
                    _ => None,
                }
            })
            .collect();
        let written: Vec<(Option<String>, Option<Value>)> = given
            .iter()
            .map(|(keyword, argument)| (keyword.clone(), argument.value.clone()))
            .collect();
        self.unlisted_literal(callee, file, &signatures, &written, arguments)?;
        let listed: Vec<Vec<Option<Vec<Value>>>> = signatures
            .iter()
            .map(|(overload, signature)| self.listed_parameters(file, *overload, signature))
            .collect();
        // A generic overload that lists literals is chosen by them, as a concrete one is (card
        // 83), and one with a required keyword by that keyword (card 86); one with neither is
        // the fallback, chosen when nothing else fits.
        let lists = |listed: &[Option<Vec<Value>>]| listed.iter().any(Option::is_some);
        let keyed: Vec<bool> = signatures
            .iter()
            .map(|&(overload, _)| !self.required_keywords(file, overload).is_empty())
            .collect();
        let fit = |given: &[(Option<String>, Given<'db>)]| -> Vec<(NodeId, Vec<u8>)> {
            signatures
                .iter()
                .zip(&listed)
                .zip(&keyed)
                .filter(|(((_, signature), listed), keyed)| {
                    signature.type_parameters.is_empty() || lists(listed) || **keyed
                })
                .map(|(pair, _)| pair)
                .filter(|((overload, signature), _)| {
                    let taken = self.positional_parameters(file, *overload, signature);
                    arguments.positional.len() <= taken
                })
                .filter_map(|((overload, signature), listed)| {
                    self.ranks((file, signature), listed, given, arguments)
                        .map(|ranks| (*overload, ranks))
                })
                .collect()
        };
        let mut fitting = fit(&given);
        if let Some(chosen) = nearest(&fitting) {
            return Ok(chosen);
        }
        if fitting.is_empty() {
            // A literal that one overload lists picks it, so the call is checked against it and
            // reports what is wrong there, such as `quad(..., weight="alg")` with no `wvar=`.
            if let Some(chosen) = picked_by_literal(&signatures, &listed, &written) {
                return Ok(chosen);
            }
            let generic: Vec<NodeId> = signatures
                .iter()
                .zip(&listed)
                .zip(&keyed)
                .filter(|(((_, signature), listed), keyed)| {
                    !signature.type_parameters.is_empty() && !lists(listed) && !**keyed
                })
                .map(|(((overload, _), _), _)| *overload)
                .collect();
            if let [chosen] = self.kept_for_classes(generic, &signatures, &given)[..] {
                return Ok(chosen);
            }
            fitting = fit(&Given::climbing(&given));
            if let Some(chosen) = nearest(&fitting) {
                return Ok(chosen);
            }
            let each = self.of_elements(&given).map(|elements| fit(&elements));
            if let Some(chosen) = self.nearest_elementwise(file, each.unwrap_or_default()) {
                return Ok(chosen);
            }
        }
        if fitting.is_empty() {
            return Err(self.no_overload(node, callee, file, &signatures, &given, arguments));
        }
        let best = all_nearest(&fitting);
        let tied: Vec<&(NodeId, Signature<'db>)> = signatures
            .iter()
            .filter(|(overload, _)| best.contains(overload))
            .collect();
        let parameters: Vec<_> = tied.iter().map(|(_, tied)| &tied.parameters[..]).collect();
        if let Some(exact) = self.exact_for_lambdas(&parameters, arguments) {
            return Ok(tied[exact].0);
        }
        let shown: Vec<String> = fitting
            .iter()
            .map(|&(overload, _)| format!("`{}`", self.header(file, overload)))
            .collect();
        let hint = self.unit_choice_note(&parameters, &given, arguments);
        Err(self.ambiguous(node, callee, &shown, hint))
    }

    /// Reports the call `node` of `callee`, which the overloads with the headers `shown` all take.
    /// `hint` says what to write, where one is known.
    pub(super) fn ambiguous(
        &mut self,
        node: NodeId,
        callee: &str,
        shown: &[String],
        hint: Option<String>,
    ) -> Type<'db> {
        let message = format!("this call of `{callee}` fits more than one overload");
        let hint = hint.unwrap_or_else(|| format!("the overloads are {}", shown.join(", ")));
        self.lowerer
            .error(node, &message, "ambiguous call", Some(&hint))
    }

    /// The nearest of the overloads `fitting`, defined in `file`, that is `@elementwise`; `None`
    /// when none is, or none is nearest.
    fn nearest_elementwise(
        &self,
        file: File,
        mut fitting: Vec<(NodeId, Vec<u8>)>,
    ) -> Option<NodeId> {
        fitting
            .retain(|&(overload, _)| crate::elementwise::is_elementwise(self.db, file, overload));
        nearest(&fitting)
    }

    /// The arguments `given` with the element in place of each array, by which an `@elementwise`
    /// overload is chosen, `jv(v: f64, x: f64)` for `jv(0, xs)` (decision 0073); `None` when no
    /// argument is an array.
    fn of_elements(
        &self,
        given: &[(Option<String>, Given<'db>)],
    ) -> Option<Vec<(Option<String>, Given<'db>)>> {
        let arrays = given
            .iter()
            .any(|(_, argument)| self.is_any_array(argument.ty));
        arrays.then(|| {
            given
                .iter()
                .map(|(keyword, argument)| {
                    let mut argument = argument.clone();
                    argument.ty = self.element_of(argument.ty);
                    (keyword.clone(), argument)
                })
                .collect()
        })
    }

    /// The definition the function name `node`, read as a value, stands for: `name` itself when
    /// it has no overloads, and otherwise the one overload whose signature is the `Callable`
    /// the context expects (point 5 of decision 0067), or, when none is, the one overload that
    /// has further parameters with defaults alone, as a function without overloads fits a shorter
    /// `Callable` (decision 0026). Anywhere else, or when none or more than one fits, it is an
    /// error.
    pub(super) fn overload_value(
        &mut self,
        node: NodeId,
        file: File,
        name: NodeId,
        expected: Option<Type<'db>>,
    ) -> Result<NodeId, Type<'db>> {
        let overloads = self.overloads(file, name);
        if overloads.is_empty() {
            return Ok(name);
        }
        let wanted = expected.and_then(|expected| match expected.kind(self.db) {
            TypeKind::Callable {
                parameters,
                modes,
                returns,
            } => Some((parameters.clone(), modes.clone(), *returns)),
            _ => None,
        });
        // Whether `overload` takes what the `Callable` passes and returns what it returns. With
        // `shorter` it may have further parameters, when each has a default, and none that the
        // `Callable` passes is taken by name only.
        let has = |overload: NodeId, shorter: bool| {
            let item = Item::new(self.db, self.lowerer.package, file, overload);
            let Some((parameters, modes, returns)) = &wanted else {
                return false;
            };
            let Declaration::Function(signature) = &self.db.declaration(item).declaration else {
                return false;
            };
            let left_out = signature.parameters.get(parameters.len()..);
            // The parameters after `*` stand last, and a call of a value cannot name them.
            let by_position = signature.parameters.len() - one_way(self.db, item).count_by_name();
            signature.type_parameters.is_empty()
                && signature.returns == *returns
                && left_out.is_some_and(|left_out| {
                    (left_out.is_empty() || shorter && parameters.len() <= by_position)
                        && left_out
                            .iter()
                            .all(|parameter| parameter.default && parameter.mode != Mode::InOut)
                })
                && signature
                    .parameters
                    .iter()
                    .zip(parameters)
                    .zip(modes)
                    .all(|((parameter, ty), mode)| parameter.ty == *ty && parameter.mode == *mode)
        };
        let fitting = |shorter: bool| -> Vec<NodeId> {
            overloads
                .iter()
                .copied()
                .filter(|&overload| has(overload, shorter))
                .collect()
        };
        let mut matching = fitting(false);
        if matching.is_empty() {
            matching = fitting(true);
        }
        if let [chosen] = matching[..] {
            return Ok(chosen);
        }
        let shown = self.tree.text(node, self.text).to_owned();
        let headers: Vec<String> = overloads
            .iter()
            .map(|&overload| format!("`{}`", self.header(file, overload)))
            .collect();
        let message = if matching.len() > 1 {
            format!("more than one overload of `{shown}` fits this `Callable`")
        } else if wanted.is_some() {
            format!("no overload of `{shown}` has the signature this `Callable` needs")
        } else {
            format!("`{shown}` has overloads, so it is a value only where a `Callable` is expected")
        };
        let hint = format!("the overloads are {}", headers.join(", "));
        Err(self
            .lowerer
            .error(node, &message, "an overloaded function", Some(&hint)))
    }

    /// Reports each concrete overload of the generic function `name` whose arguments the generic
    /// one also takes: a generic overload's bound must exclude every concrete overload's types
    /// (point 6 of decision 0067), so that no call fits both. A second generic overload of the
    /// name is reported too, at the later one, since the rule allows one generic among concrete
    /// overloads and a call could not choose between two, unless they take different classes.
    pub(super) fn overlapping_overloads(&mut self, name: NodeId) {
        if self.signature.type_parameters.is_empty() {
            return;
        }
        let file = self.lowerer.file;
        let overloads = self.overloads(file, name);
        let earlier = overloads.iter().take_while(|&&overload| overload != name);
        for &overload in earlier {
            let item = Item::new(self.db, self.lowerer.package, file, overload);
            if let Declaration::Function(first) = &self.db.declaration(item).declaration
                && !first.type_parameters.is_empty()
                && !self.separated_by_required_keywords(name, overload, first)
                && !self.separated_by_literals(name, overload, first)
                && !self.separated_by_classes(first)
            {
                let message = format!(
                    "`{}` already has a generic overload, `{}`",
                    self.tree.text(name, self.text),
                    self.header(file, overload)
                );
                self.lowerer.error(
                    name,
                    &message,
                    "a second generic overload",
                    Some("one generic overload may sit beside concrete ones, never two"),
                );
                return;
            }
        }
        for overload in overloads {
            let item = Item::new(self.db, self.lowerer.package, file, overload);
            let Declaration::Function(concrete) = self.db.declaration(item).declaration.clone()
            else {
                continue;
            };
            let generic = &self.signature.parameters;
            let overlaps = concrete.type_parameters.is_empty()
                && concrete.parameters.len() == generic.len()
                && generic
                    .iter()
                    .zip(&concrete.parameters)
                    .all(|(mine, theirs)| self.unifies(mine.ty, theirs.ty));
            if overlaps {
                let message = format!(
                    "this generic overload also takes the arguments of `{}`",
                    self.header(file, overload)
                );
                self.lowerer.error(
                    name,
                    &message,
                    "overlaps a concrete overload",
                    Some("a generic overload's bound must exclude every concrete overload's types"),
                );
            }
        }
    }

    /// Whether the generic parameter type `generic` takes a value of the concrete type
    /// `concrete`: each type parameter in it stands for a type that satisfies its bound.
    pub(super) fn unifies(&self, generic: Type<'db>, concrete: Type<'db>) -> bool {
        match (generic.kind(self.db), concrete.kind(self.db)) {
            (TypeKind::Parameter { file, name }, _) => {
                crate::traits::bound(self.db, self.lowerer.package, *file, *name).is_none_or(
                    |bound| {
                        crate::traits::satisfies(self.db, self.lowerer.package, bound, concrete)
                    },
                )
            }
            (
                TypeKind::Array { element, rank },
                TypeKind::Array {
                    element: theirs,
                    rank: their_rank,
                },
            )
            | (
                TypeKind::DeviceArray { element, rank },
                TypeKind::DeviceArray {
                    element: theirs,
                    rank: their_rank,
                },
            ) => rank == their_rank && self.unifies(*element, *theirs),
            (TypeKind::List(element), TypeKind::List(theirs)) => self.unifies(*element, *theirs),
            (
                TypeKind::Dict { key, value },
                TypeKind::Dict {
                    key: their_key,
                    value: their_value,
                },
            ) => self.unifies(*key, *their_key) && self.unifies(*value, *their_value),
            // A unit takes those of its kind.
            (
                TypeKind::Quantity { value, unit },
                TypeKind::Quantity {
                    value: theirs,
                    unit: found,
                },
            ) => {
                self.unifies(*value, *theirs)
                    && crate::units::conversion_unasked(found, unit).is_some()
            }
            _ => generic == concrete,
        }
    }

    /// Each argument's type and literal kind, checked without an expected type. The check is a
    /// trial: what it reports is discarded, and the ownership state it changed, such as a move
    /// or a borrow, is put back, and so are its unit steps, which the chosen overload's check
    /// would apply again, squaring a factor (roadmap 1.9.984); each call copies the steps once.
    /// The flag says whether the check of an argument reported an error; an argument whose
    /// error was reported before the body's check, such as an undefined name, has the type
    /// `Unknown` instead.
    pub(super) fn given(
        &mut self,
        arguments: &Arguments,
    ) -> (Vec<(Option<String>, Given<'db>)>, bool) {
        let before = self.lowerer.diagnostics.len();
        let state = self.state.clone();
        let units = self.typed.units.clone();
        let mut given = Vec::new();
        for &argument in &arguments.positional {
            let ty = self.given_type(argument);
            given.push((None, self.given_as(argument, ty)));
        }
        for &(name, value) in &arguments.keywords {
            let ty = self.given_type(value);
            let name = self.tree.text(name, self.text).to_owned();
            given.push((Some(name), self.given_as(value, ty)));
        }
        let failed = self.lowerer.diagnostics.len() > before;
        self.forget_errors(before);
        self.state = state;
        self.typed.units = units;
        (given, failed)
    }

    /// The type of the argument `node`, checked without an expected type: `type[T]` for the name
    /// of a type, which is an error anywhere but at a parameter that takes one. A list written
    /// out in whole numbers and floats is one of floats in any order, `[2, 50, x / 2]`, since no
    /// overload can take it as anything else.
    fn given_type(&mut self, node: NodeId) -> Type<'db> {
        if self.tree.kind(node) == SyntaxKind::Lambda {
            return self.unread_lambda();
        }
        // `defaultdict(int)`: the empty value `int` stands for is known already.
        if let Some(&ty) = self.checked_early.get(&node) {
            return ty;
        }
        if let Some(ty) = self.named_class(node) {
            return ty;
        }
        let floats = self.mixed_floats(node);
        self.expression(node, floats)
    }

    /// The argument `node`, already checked to have type `ty`, as a call's overloads are
    /// chosen by: its type, and the literal it is written as, if any.
    pub(super) fn given_as(&self, node: NodeId, ty: Type<'db>) -> Given<'db> {
        Given {
            ty,
            literal: self.literal_kind(node),
            value: crate::literals::written(self.tree, self.text, node),
            parts: self.display_parts(node, ty),
            climbs: false,
            tuple: self.tree.kind(node) == SyntaxKind::Tuple,
            lambda: self.lambda_values(node),
        }
    }

    /// The kind of number literal `node` is, looking through a sign.
    fn literal_kind(&self, node: NodeId) -> Literal {
        if !self.is_number_literal(node) {
            return Literal::No;
        }
        let mut node = node;
        while self.tree.kind(node) == SyntaxKind::UnaryOperation {
            match self.tree.child(node, Role::Value) {
                Some(value) => node = value,
                None => return Literal::No,
            }
        }
        match self.tree.kind(node) {
            SyntaxKind::Integer => Literal::Integer,
            SyntaxKind::Float => Literal::Float,
            _ => Literal::No,
        }
    }

    /// The rank at which each argument, or each item of a display with a number literal in it
    /// (the `display_overloads` module), fits its parameter of `signature`, a function of `file`,
    /// in the order given, or `None` when one does not fit, a keyword names no parameter, or a
    /// parameter without a default is left out.
    fn ranks(
        &self,
        (file, signature): (File, &Signature<'db>),
        listed: &[Option<Vec<Value>>],
        given: &[(Option<String>, Given<'db>)],
        arguments: &Arguments,
    ) -> Option<Vec<u8>> {
        let parameters = &signature.parameters;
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
            // A generic overload's other parameters are checked once it is chosen: literals alone
            // choose among generic overloads, which no other argument can tell apart.
            let generic = !signature.type_parameters.is_empty() && listed[index].is_none();
            if self.takes_unit_name(file, &parameters[index], argument.ty) {
                ranks.push(0);
            } else if generic {
                ranks.resize(ranks.len() + argument.leaves(), 0);
            } else if let Some(listed) = &listed[index] {
                let rank = self.rank(parameters[index].ty, Some(listed), argument)?;
                ranks.resize(ranks.len() + argument.leaves(), rank);
            } else {
                ranks.extend(self.converting_ranks(parameters[index].ty, argument)?);
            }
        }
        let complete = parameters
            .iter()
            .zip(&filled)
            .all(|(parameter, &filled)| filled || parameter.default);
        complete.then_some(ranks)
    }

    /// How far `argument` is from `parameter`'s type: 0 when it fits as it is, more for a
    /// number literal taken at a wider type, `None` when it does not fit. A parameter typed
    /// `Literal[...]`, whose values are `listed`, takes only an argument written as one of them,
    /// at 0; any other parameter takes a literal argument at an odd rank, so the `Literal`
    /// overload is nearer (the amendment of 2026-12-05 to decision 0067, point 3), and the
    /// number ladder keeps its order.
    pub(super) fn rank(
        &self,
        parameter: Type<'db>,
        listed: Option<&[Value]>,
        argument: &Given<'db>,
    ) -> Option<u8> {
        if let Some(listed) = listed {
            return argument
                .value
                .as_ref()
                .is_some_and(|value| listed.contains(value))
                .then_some(0);
        }
        if let Some(values) = argument.lambda {
            return self.takes_lambda(parameter, values).then_some(0);
        }
        let written = argument.value.is_some() || argument.literal != Literal::No;
        let primitive = match parameter.kind(self.db) {
            TypeKind::Primitive(primitive) => Some(*primitive),
            TypeKind::Optional(held) if argument.climbs => match held.kind(self.db) {
                TypeKind::Primitive(primitive) => Some(*primitive),
                _ => None,
            },
            _ => None,
        };
        // A literal's place on the ladder integer, float, complex, and the parameter's: the
        // literal climbs, never descends.
        let from = match argument.literal {
            Literal::Integer => Some(0),
            Literal::Float => Some(1),
            Literal::No => None,
        };
        let to = match primitive {
            Some(Primitive::Integer(_)) => Some(0),
            Some(Primitive::Float(_)) => Some(1),
            Some(Primitive::Complex(_)) => Some(2),
            _ => None,
        };
        // An integer literal too large for an integer parameter, `300` for a `u8`, does not
        // fit it, so a wider overload is chosen (roadmap 1.9.452).
        if let (Some(Primitive::Integer(integer)), Some(Value::Integer(number))) =
            (primitive, &argument.value)
            && !i64::try_from(*number).is_ok_and(|number| crate::constant::fits(integer, number))
        {
            return None;
        }
        let rank = match (from, to) {
            (Some(from), Some(to)) if to >= from => Some(to - from),
            _ => compatible(self.db, parameter, argument.ty).then_some(0),
        }?;
        Some(if written { 2 * rank + 1 } else { rank })
    }
}
