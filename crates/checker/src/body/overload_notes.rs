//! The note under a call that no overload takes.
//!
//! A few short overloads are listed whole. `SkyCoord` has four definitions of some 30 parameters
//! each, whose list was 8,000 characters on one line, so a long list gives way to what is wrong
//! with this call: the keyword no definition has, or the argument none takes, with the types its
//! parameter has (roadmap 1.7.90).

use super::Body;
use super::calls::Arguments;
use super::overloads::Given;
use database::File;
use syntax::NodeId;
use types::{Parameter, Signature, Type, TypeKind};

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

impl<'db> Body<'db> {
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
        let candidates: Vec<Candidate<'db>> = signatures
            .iter()
            .map(|(overload, signature)| Candidate {
                header: self.header(file, *overload),
                parameters: signature.parameters.clone(),
                positional: self.positional_parameters(file, *overload, signature),
            })
            .collect();
        let hint = self.refused_note(&candidates, given, arguments, |index, place, given| {
            let (overload, signature) = &signatures[index];
            let listed = self.listed_parameters(file, *overload, signature);
            let parameter = signature.parameters[place].ty;
            !signature.type_parameters.is_empty()
                || self
                    .rank(parameter, listed[place].as_deref(), given)
                    .is_some()
                || self.display_ranks(parameter, given).is_some()
        });
        let message = format!("no overload of `{callee}` takes these arguments");
        self.lowerer
            .error(node, &message, "no overload fits", Some(&hint))
    }

    /// The note for a call with `arguments`, of the types `given`, which none of `candidates`
    /// takes. `fits` says whether an argument fits the parameter at a place of a candidate.
    pub(super) fn refused_note(
        &self,
        candidates: &[Candidate<'db>],
        given: &[(Option<String>, Given<'db>)],
        arguments: &Arguments,
        fits: impl Fn(usize, usize, &Given<'db>) -> bool,
    ) -> String {
        if let Some(advice) = self.missing_values_note(candidates, arguments) {
            return advice;
        }
        if missing(candidates, given, &fits).is_none()
            && let Some(advice) = self.converted_note(candidates, given, arguments, &fits)
        {
            return advice;
        }
        let headers: Vec<String> = candidates
            .iter()
            .map(|candidate| format!("`{}`", candidate.header))
            .collect();
        let whole = format!("the overloads are {}", headers.join(", "));
        if whole.len() <= LONGEST {
            return whole;
        }
        let names = parameter_names(candidates);
        let most = candidates.iter().map(|candidate| candidate.positional);
        if arguments.positional.len() > most.max().unwrap_or(0) {
            return format!("give the arguments by name; the parameters are {names}");
        }
        let nodes = arguments
            .positional
            .iter()
            .copied()
            .chain(arguments.keywords.iter().map(|&(_, value)| value));
        for (position, ((keyword, argument), node)) in given.iter().zip(nodes).enumerate() {
            let places: Vec<(usize, usize)> = candidates
                .iter()
                .enumerate()
                .filter_map(|(index, candidate)| {
                    let place = match keyword {
                        Some(name) => candidate
                            .parameters
                            .iter()
                            .position(|parameter| parameter.name == *name),
                        None => (position < candidate.positional).then_some(position),
                    };
                    place.map(|place| (index, place))
                })
                .collect();
            if let (Some(name), true) = (keyword, places.is_empty()) {
                return format!("there is no parameter `{name}`; the parameters are {names}");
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
            return self.misfit(node, &parameters, argument.ty);
        }
        match missing(candidates, given, fits) {
            Some(missing) => format!("with these arguments it also needs {missing}"),
            None => format!("no one overload takes these together; the parameters are {names}"),
        }
    }

    /// The note for a call that an overload of `candidates` takes once some of its arguments are
    /// converted, `chi2.sf(x, dof)` with a whole `dof` or `curve_fit(f, x, y, [1.0])`: how each is
    /// written, for the overload that needs the fewest. `None` when no overload is that near, or none
    /// is needed.
    fn converted_note(
        &self,
        candidates: &[Candidate<'db>],
        given: &[(Option<String>, Given<'db>)],
        arguments: &Arguments,
        fits: impl Fn(usize, usize, &Given<'db>) -> bool,
    ) -> Option<String> {
        let values: Vec<NodeId> = arguments
            .positional
            .iter()
            .copied()
            .chain(arguments.keywords.iter().map(|&(_, value)| value))
            .collect();
        let conversions = |(index, candidate): (usize, &Candidate<'db>)| {
            let mut filled = vec![false; candidate.parameters.len()];
            let mut notes: Vec<String> = Vec::new();
            for (position, ((keyword, argument), &node)) in given.iter().zip(&values).enumerate() {
                let place = match keyword {
                    Some(name) => candidate
                        .parameters
                        .iter()
                        .position(|parameter| parameter.name == *name)?,
                    None => (position < candidate.positional).then_some(position)?,
                };
                *filled.get_mut(place)? = true;
                if !fits(index, place, argument) {
                    let wanted = candidate.parameters[place].ty;
                    if self.takes_arrays_elsewhere(candidates, place, wanted, argument.ty) {
                        return None;
                    }
                    let note = self.conversion_note(node, wanted, argument.ty)?;
                    if !notes.contains(&note) {
                        notes.push(note);
                    }
                }
            }
            let complete = candidate
                .parameters
                .iter()
                .zip(filled)
                .all(|(parameter, filled)| filled || parameter.default);
            (complete && !notes.is_empty()).then_some(notes)
        };
        candidates
            .iter()
            .enumerate()
            .filter_map(conversions)
            .min_by_key(Vec::len)
            .map(|notes| notes.join("; "))
    }

    /// Whether `found` is an array, one number is `wanted` at `place`, and another overload of
    /// `candidates` takes an array there, as `isclose` does: the function then does not take one
    /// number at a time, and the list of its overloads says more.
    fn takes_arrays_elsewhere(
        &self,
        candidates: &[Candidate<'db>],
        place: usize,
        wanted: Type<'db>,
        found: Type<'db>,
    ) -> bool {
        let is_array = |ty: Type<'db>| matches!(ty.kind(self.db), TypeKind::Array { .. });
        is_array(found)
            && !is_array(wanted)
            && candidates.iter().any(|candidate| {
                candidate
                    .parameters
                    .get(place)
                    .is_some_and(|parameter| is_array(parameter.ty))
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

    /// The note for the argument `node`, of type `found`, that fits none of `parameters`, the
    /// one it is given for in each overload.
    fn misfit(&self, node: NodeId, parameters: &[&Parameter<'db>], found: Type<'db>) -> String {
        let mut types: Vec<String> = Vec::new();
        for parameter in parameters {
            let shown = format!("`{}`", self.show(parameter.ty));
            if !types.contains(&shown) {
                types.push(shown);
            }
        }
        if types.len() > MOST_TYPES {
            let more = types.len() - MOST_TYPES;
            types.truncate(MOST_TYPES);
            types.push(format!("{more} more"));
        }
        let name = parameters.first().map_or("", |parameter| &parameter.name);
        let advice = parameters
            .iter()
            .find_map(|parameter| self.conversion_note(node, parameter.ty, found))
            .map_or_else(String::new, |advice| format!("; {advice}"));
        format!(
            "`{name}` takes {}, found `{}`{advice}",
            types.join(" or "),
            self.show(found)
        )
    }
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
