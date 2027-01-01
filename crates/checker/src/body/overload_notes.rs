//! The note under a call that no overload takes.
//!
//! A few short overloads are listed whole. `SkyCoord` has four definitions of some 30 parameters
//! each, whose list was 8,000 characters on one line, so a long list gives way to what is wrong
//! with this call: the keyword no definition has, or the argument none takes, with the types its
//! parameter has (roadmap 1.7.90). So does a list of any length when the argument can be converted:
//! `median([1.0, 2.0])` is told to make an array of the list (roadmap 4.2.19.38).

use super::Body;
use super::calls::Arguments;
use super::one_way_arguments::too_many_by_position;
use super::overloads::Given;
use database::File;
use syntax::NodeId;
use types::{Parameter, Primitive, Signature, Type, TypeKind};

/// The most characters a list of overloads may take before the note says instead what is wrong.
const LONGEST: usize = 700;

/// The most types a note lists for one parameter; the rest are counted.
const MOST_TYPES: usize = 3;

/// One overload, as the note reads it.
pub(super) struct Candidate<'db> {
    /// Its header, from `def` to before the `:`, on one line.
    pub(super) header: String,
    /// Its parameters, without the receiver.
    pub(super) parameters: Vec<Parameter<'db>>,
    /// How many of them an argument given by position may fill.
    pub(super) positional: usize,
}

impl<'db> Candidate<'db> {
    /// An overload with the parameters `parameters`, the first `positional` of which may be given
    /// by position. In a file of the library, `in_library`, a name that no call can write is shown
    /// as the documentation has it: `loc` for the `_loc` of `rng.normal(0.0, 1.0, 3)`.
    pub(super) fn new(
        mut header: String,
        mut parameters: Vec<Parameter<'db>>,
        positional: usize,
        in_library: bool,
    ) -> Self {
        if in_library {
            for parameter in &mut parameters {
                if let Some(name) = parameter.name.strip_prefix('_') {
                    header = header.replace(&format!(" _{name}: "), &format!(" {name}: "));
                    parameter.name = name.to_owned();
                }
            }
        }
        Self {
            header,
            parameters,
            positional,
        }
    }

    /// The parameter that the argument at `position`, or named `keyword`, is given for; `None`
    /// when this overload has none.
    fn place(&self, position: usize, keyword: Option<&str>) -> Option<usize> {
        match keyword {
            Some(name) => self
                .parameters
                .iter()
                .position(|parameter| parameter.name == name),
            None => (position < self.positional).then_some(position),
        }
    }
}

impl<'db> Body<'db> {
    /// Whether `file` is one of the standard library's own.
    pub(super) fn is_library(&self, file: File) -> bool {
        database::library_module(file.source(self.db).name()).is_some()
    }

    /// Reports the call `node` of `callee`, which none of `signatures`, its overloads in `file`,
    /// takes with `arguments`, of the types `given`.
    pub(super) fn no_overload(
        &mut self,
        node: NodeId,
        callee: &str,
        file: File,
        signatures: &[(NodeId, Signature<'db>)],
        given: &[(Option<String>, Given<'db>)],
        arguments: &Arguments,
    ) -> Type<'db> {
        let overloads: Vec<&[Parameter<'db>]> = signatures
            .iter()
            .map(|(_, signature)| signature.parameters.as_slice())
            .collect();
        if let Some(refused) = self.refused_library_parameters(file, callee, &overloads, arguments)
        {
            return refused;
        }
        if let Some(refused) = self.not_a_record(callee, file, given, arguments) {
            return refused;
        }
        let candidates: Vec<Candidate<'db>> = signatures
            .iter()
            .map(|(overload, signature)| {
                Candidate::new(
                    self.header(file, *overload),
                    signature.parameters.clone(),
                    self.positional_parameters(file, *overload, signature),
                    self.is_library(file),
                )
            })
            .collect();
        let hint = self.refused_note(
            node,
            &candidates,
            given,
            arguments,
            |index, place, given| {
                let (overload, signature) = &signatures[index];
                let listed = self.listed_parameters(file, *overload, signature);
                let parameter = signature.parameters[place].ty;
                !signature.type_parameters.is_empty()
                    || self
                        .rank(parameter, listed[place].as_deref(), given)
                        .is_some()
                    || self.display_ranks(parameter, given).is_some()
            },
        );
        let message = format!("no overload of `{callee}` takes these arguments");
        self.lowerer
            .error(node, &message, "no overload fits", Some(&hint))
    }

    /// The note for the call `node` with `arguments`, of the types `given`, which none of
    /// `candidates` takes. `fits` says whether an argument fits the parameter at a place of a
    /// candidate.
    pub(super) fn refused_note(
        &self,
        node: NodeId,
        candidates: &[Candidate<'db>],
        given: &[(Option<String>, Given<'db>)],
        arguments: &Arguments,
        fits: impl Fn(usize, usize, &Given<'db>) -> bool,
    ) -> String {
        if let Some(advice) = self
            .missing_values_note(candidates, arguments)
            .or_else(|| self.unit_note(candidates, given, arguments))
            .or_else(|| self.one_color_note(candidates, arguments))
        {
            return advice;
        }
        if let Some(advice) = self.unnamed_note(node, candidates, given, arguments, &fits) {
            return advice;
        }
        let headers: Vec<String> = candidates
            .iter()
            .map(|candidate| format!("`{}`", candidate.header))
            .collect();
        let nodes: Vec<NodeId> = arguments
            .positional
            .iter()
            .copied()
            .chain(arguments.keywords.iter().map(|&(_, value)| value))
            .collect();
        let whole = format!("the overloads are {}", headers.join(", "));
        let short = whole.len() <= LONGEST;
        let names = parameter_names(candidates);
        let most = candidates.iter().map(|candidate| candidate.positional);
        let most = most.max().unwrap_or(0);
        if arguments.positional.len() > most {
            let by_name = candidates
                .iter()
                .filter(|candidate| candidate.positional == most)
                .flat_map(|candidate| &candidate.parameters[most..])
                .map(|parameter| parameter.name.as_str());
            if let Some(advice) = too_many_by_position(most, by_name) {
                return advice;
            }
            return if short {
                whole
            } else {
                format!("give the arguments by name; the parameters are {names}")
            };
        }
        for (position, ((keyword, argument), &node)) in given.iter().zip(&nodes).enumerate() {
            let places: Vec<(usize, usize)> = candidates
                .iter()
                .enumerate()
                .filter_map(|(index, candidate)| {
                    let place = candidate.place(position, keyword.as_deref())?;
                    Some((index, place))
                })
                .collect();
            if let (Some(name), true) = (keyword, places.is_empty()) {
                return if short {
                    whole
                } else {
                    format!("there is no parameter `{name}`; the parameters are {names}")
                };
            }
            if places
                .iter()
                .any(|&(index, place)| fits(index, place, argument))
            {
                continue;
            }
            let parameters: Vec<&Parameter<'db>> = places
                .iter()
                .map(|&(index, place)| &candidates[index].parameters[place])
                .collect();
            // Advice comes from the overloads that the other arguments come closest to: after an
            // `int`, `show(x: int, level: u8)` is meant and not `show(x: str, level: f64)`.
            let wrong = |index: usize| misfits(index, &candidates[index], given, &fits);
            let fewest = places
                .iter()
                .filter_map(|&(index, _)| wrong(index))
                .map(|wrong| wrong.len());
            let fewest = fewest.min();
            let near: Vec<&Parameter<'db>> = places
                .iter()
                .filter(|&&(index, _)| wrong(index).map(|wrong| wrong.len()) == fewest)
                .map(|&(index, place)| &candidates[index].parameters[place])
                .collect();
            let (reason, advised) = self.misfit(node, &parameters, &near, argument);
            return if advised || !short { reason } else { whole };
        }
        if let Some(missing) = missing(candidates, given, &fits) {
            return if short {
                whole
            } else {
                format!("with these arguments it also needs {missing}")
            };
        }
        let is_function = |ty: Type<'db>| matches!(ty.kind(self.db), TypeKind::Callable { .. });
        let apart = nearest(is_function, candidates, given, &fits).map(|(place, parameter)| {
            let (reason, advised) =
                self.misfit(nodes[place], &[parameter], &[parameter], &given[place].1);
            (format!("with the other arguments, {reason}"), advised)
        });
        match apart {
            Some((reason, advised)) if advised || !short => reason,
            _ if short => whole,
            _ => format!("no one overload takes these together; the parameters are {names}"),
        }
    }

    /// The note for the call `node` when one of `candidates` takes every argument, had those past
    /// its `*` been given by name; `None` when none does. The arguments are as for
    /// [`Self::refused_note`].
    fn unnamed_note(
        &self,
        node: NodeId,
        candidates: &[Candidate<'db>],
        given: &[(Option<String>, Given<'db>)],
        arguments: &Arguments,
        fits: &impl Fn(usize, usize, &Given<'db>) -> bool,
    ) -> Option<String> {
        candidates
            .iter()
            .enumerate()
            .find_map(|(index, candidate)| {
                let unnamed = arguments.positional.get(candidate.positional..)?;
                if unnamed.is_empty() || !accepts(index, candidate, given, fits) {
                    return None;
                }
                let names = &candidate.parameters[candidate.positional..];
                let unnamed: Vec<(NodeId, &str)> = unnamed
                    .iter()
                    .zip(names)
                    .map(|(&argument, parameter)| (argument, parameter.name.as_str()))
                    .collect();
                Some(self.named_call_note(node, arguments, &unnamed))
            })
    }

    /// The note for a call that gives an array with missing values where some overload among
    /// `candidates` takes an array of the same elements, as `ax.plot(column)` does; `None` when
    /// no argument is one.
    fn missing_values_note(
        &self,
        candidates: &[Candidate<'db>],
        arguments: &Arguments,
    ) -> Option<String> {
        arguments
            .positional
            .iter()
            .copied()
            .chain(arguments.keywords.iter().map(|&(_, value)| value))
            .find_map(|node| {
                let found = self.typed.expression(node)?;
                if !self.is_optional_array(found) {
                    return None;
                }
                candidates
                    .iter()
                    .flat_map(|candidate| &candidate.parameters)
                    .find_map(|parameter| self.conversion_note(node, parameter.ty, found))
            })
    }

    /// The note for the first argument that is a plain number where every overload among
    /// `candidates` takes a quantity, `BlackBody(temperature=5000.0)`, or a quantity where every
    /// one takes a plain number, as `ax.plot(times, fluxes)` does; `None` when no argument is.
    fn unit_note(
        &self,
        candidates: &[Candidate<'db>],
        given: &[(Option<String>, Given<'db>)],
        arguments: &Arguments,
    ) -> Option<String> {
        let nodes = arguments
            .positional
            .iter()
            .copied()
            .chain(arguments.keywords.iter().map(|&(_, value)| value));
        given
            .iter()
            .zip(nodes)
            .enumerate()
            .find_map(|(position, ((keyword, argument), node))| {
                let parameters: Vec<&Parameter<'db>> = candidates
                    .iter()
                    .filter_map(|candidate| match keyword {
                        Some(name) => candidate
                            .parameters
                            .iter()
                            .find(|parameter| parameter.name == *name),
                        None => candidate.parameters[..candidate.positional].get(position),
                    })
                    .collect();
                let united = self.quantity_parts(argument.ty).is_some();
                let differs = |parameter: &&Parameter<'db>| self.takes_unit(parameter.ty) != united;
                if parameters.is_empty() || !parameters.iter().all(differs) {
                    return None;
                }
                let advice = parameters
                    .iter()
                    .find_map(|parameter| self.conversion_note(node, parameter.ty, argument.ty))?;
                let name = &parameters[0].name;
                Some(if united {
                    format!("`{name}` takes plain numbers: {advice}")
                } else {
                    format!("`{name}` takes a quantity: {advice}")
                })
            })
    }

    /// Whether a parameter of the type `ty` takes a quantity, or may leave it out.
    fn takes_unit(&self, ty: Type<'db>) -> bool {
        let ty = match ty.kind(self.db) {
            TypeKind::Optional(inner) => *inner,
            _ => ty,
        };
        self.quantity_parts(ty).is_some()
    }

    /// Whether a `found` becomes an `expected` only without its fraction: a float for an integer.
    fn loses_fraction(&self, expected: Type<'db>, found: Type<'db>) -> bool {
        matches!(
            (expected.kind(self.db), found.kind(self.db)),
            (
                TypeKind::Primitive(Primitive::Integer(_)),
                TypeKind::Primitive(Primitive::Float(_))
            )
        )
    }

    /// The note for the argument `node`, of type `found`, that fits none of `parameters`, the
    /// one it is given for in each overload, and whether it says how to convert the argument, to
    /// the type of one of `near`, its parameters in the overloads that may be meant.
    fn misfit(
        &self,
        node: NodeId,
        parameters: &[&Parameter<'db>],
        near: &[&Parameter<'db>],
        argument: &Given<'db>,
    ) -> (String, bool) {
        let found = argument.ty;
        let mut types: Vec<String> = Vec::new();
        for parameter in parameters {
            let shown = format!("`{}`", self.show(parameter.ty));
            if !types.contains(&shown) {
                types.push(shown);
            }
        }
        if let Some(advice) = self.too_many_values(parameters, argument) {
            return (advice, true);
        }
        if types.len() > MOST_TYPES {
            let more = types.len() - MOST_TYPES;
            types.truncate(MOST_TYPES);
            types.push(format!("{more} more"));
        }
        let name = near.first().map_or("", |parameter| &parameter.name);
        // `arange(0, n, 0.5)` is not meant for whole numbers: no advice to drop its fraction.
        let advice = self
            .floats_first(near)
            .filter(|parameter| !self.loses_fraction(parameter.ty, found))
            .find_map(|parameter| self.conversion_note(node, parameter.ty, found))
            .or_else(|| {
                let numbers = |parameter: &&Parameter<'db>| self.plain_numbers(node, parameter.ty);
                let number = near.iter().find_map(numbers)?;
                Some(format!("write `{number}`"))
            });
        let refusal = format!(
            "`{name}` takes {}, found `{}`",
            types.join(" or "),
            self.show(found)
        );
        match advice {
            Some(advice) => (format!("{refusal}; {advice}"), true),
            None => (refusal, false),
        }
    }

    /// `parameters` with the complex numbers last: a number becomes a float before it becomes a
    /// complex number, whichever overload is written first.
    fn floats_first<'a>(
        &self,
        parameters: &'a [&'a Parameter<'db>],
    ) -> impl Iterator<Item = &'a Parameter<'db>> {
        let (complex, others): (Vec<&Parameter<'db>>, Vec<&Parameter<'db>>) =
            parameters.iter().partition(|parameter| {
                let kind = parameter.ty.kind(self.db);
                matches!(kind, TypeKind::Primitive(Primitive::Complex(_)))
            });
        others.into_iter().chain(complex)
    }

    /// The note for a function that takes more values than any overload's `Callable`, where those
    /// differ in how many they take, as `curve_fit`'s do; `None` otherwise. The first overload is
    /// the one that takes any number of parameters, as one array.
    fn too_many_values(
        &self,
        parameters: &[&Parameter<'db>],
        argument: &Given<'db>,
    ) -> Option<String> {
        let takes = |ty: Type<'db>| match ty.kind(self.db) {
            TypeKind::Callable { parameters, .. } => Some(parameters.len()),
            TypeKind::Function { callable, .. } => match callable.kind(self.db) {
                TypeKind::Callable { parameters, .. } => Some(parameters.len()),
                _ => None,
            },
            _ => None,
        };
        let counts: Vec<usize> = parameters
            .iter()
            .map(|parameter| takes(parameter.ty))
            .collect::<Option<_>>()?;
        let (least, most) = (*counts.iter().min()?, *counts.iter().max()?);
        let given = argument.lambda.or_else(|| takes(argument.ty))?;
        let first = parameters.first()?;
        (least < most && given > most).then(|| {
            format!(
                "`{}` takes a function of {least} to {most} values, found one of {given}; pass \
                 more numbers to it as one array, `{}`",
                first.name,
                self.show(first.ty)
            )
        })
    }
}

/// Whether `candidate`, the overload at `index`, takes the arguments `given` when those given by
/// position may fill any parameter in its order: each fits its own, as `fits` says, no parameter
/// has two, and none without a default is left out.
fn accepts<'db>(
    index: usize,
    candidate: &Candidate<'db>,
    given: &[(Option<String>, Given<'db>)],
    fits: &impl Fn(usize, usize, &Given<'db>) -> bool,
) -> bool {
    let mut filled = vec![false; candidate.parameters.len()];
    for (position, (keyword, argument)) in given.iter().enumerate() {
        let place = match keyword {
            Some(name) => candidate
                .parameters
                .iter()
                .position(|parameter| parameter.name == *name),
            None => Some(position),
        };
        match place.and_then(|place| filled.get_mut(place).map(|slot| (place, slot))) {
            Some((place, slot)) if !*slot && fits(index, place, argument) => *slot = true,
            _ => return false,
        }
    }
    candidate
        .parameters
        .iter()
        .zip(filled)
        .all(|(parameter, filled)| filled || parameter.default)
}

/// The parameters without a default that `given` leaves out of the overload it comes nearest to
/// calling, the one with the fewest among those whose parameters the arguments fit, as `fits`
/// says: `newton(f, 1.0, fprime2=g)` lacks `fprime`, and `SkyCoord(ra=10.68, dec=41.27)` lacks
/// `unit`. `None` when no overload has a parameter that fits for every argument.
fn missing<'db>(
    candidates: &[Candidate<'db>],
    given: &[(Option<String>, Given<'db>)],
    fits: impl Fn(usize, usize, &Given<'db>) -> bool,
) -> Option<String> {
    let lacking = |(index, candidate): (usize, &Candidate<'db>)| {
        let mut filled = vec![false; candidate.parameters.len()];
        for (position, (keyword, argument)) in given.iter().enumerate() {
            let place = match keyword {
                Some(name) => candidate
                    .parameters
                    .iter()
                    .position(|parameter| parameter.name == *name)?,
                None => position,
            };
            *filled.get_mut(place)? = true;
            if !fits(index, place, argument) {
                return None;
            }
        }
        let lacking: Vec<String> = candidate
            .parameters
            .iter()
            .zip(filled)
            .filter(|(parameter, filled)| !filled && !parameter.default)
            .map(|(parameter, _)| format!("`{}`", parameter.name))
            .collect();
        (!lacking.is_empty()).then_some(lacking)
    };
    candidates
        .iter()
        .enumerate()
        .filter_map(lacking)
        .min_by_key(Vec::len)
        .map(|lacking| lacking.join(" and "))
}

/// The places among `given` of the arguments that do not fit `candidate`, the overload `index`;
/// `None` when it has no parameter for one of them.
fn misfits<'db>(
    index: usize,
    candidate: &Candidate<'db>,
    given: &[(Option<String>, Given<'db>)],
    fits: impl Fn(usize, usize, &Given<'db>) -> bool,
) -> Option<Vec<usize>> {
    let mut wrong = Vec::new();
    for (position, (keyword, argument)) in given.iter().enumerate() {
        if !fits(
            index,
            candidate.place(position, keyword.as_deref())?,
            argument,
        ) {
            wrong.push(position);
        }
    }
    Some(wrong)
}

/// The first argument that does not fit the overload which takes the most of `given`, by its place
/// among them, with the parameter it is given for there: `plot(x, [1.0, 2.0])` fits the overload
/// for two arrays but for its second argument. Of several such overloads the first counts whose
/// parameter there is not a function: in `curve_fit(f, x, y, p0=guess)` the model `f` says which
/// overload is meant, and the guess is what has to change. `None` when no overload has a parameter
/// for every argument.
fn nearest<'a, 'db>(
    is_function: impl Fn(Type<'db>) -> bool,
    candidates: &'a [Candidate<'db>],
    given: &[(Option<String>, Given<'db>)],
    fits: impl Fn(usize, usize, &Given<'db>) -> bool,
) -> Option<(usize, &'a Parameter<'db>)> {
    let (_, first, index) = candidates
        .iter()
        .enumerate()
        .filter_map(|(index, candidate)| {
            let wrong = misfits(index, candidate, given, &fits)?;
            let first = *wrong.first()?;
            let place = candidate.place(first, given[first].0.as_deref())?;
            let function = is_function(candidate.parameters[place].ty);
            Some(((wrong.len(), function), first, index))
        })
        .min_by_key(|&(order, ..)| order)?;
    let (keyword, _) = &given[first];
    let place = candidates[index].place(first, keyword.as_deref())?;
    Some((first, &candidates[index].parameters[place]))
}

/// The names of the parameters of all `candidates`, each once, in the order first met.
fn parameter_names(candidates: &[Candidate<'_>]) -> String {
    let mut names: Vec<String> = Vec::new();
    for parameter in candidates
        .iter()
        .flat_map(|candidate| &candidate.parameters)
    {
        let shown = format!("`{}`", parameter.name);
        if !names.contains(&shown) {
            names.push(shown);
        }
    }
    names.join(", ")
}
