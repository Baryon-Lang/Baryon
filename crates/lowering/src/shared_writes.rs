//! The second lock on parallel loops (roadmap 1.9.2203): every change that the body of a `prange`
//! loop makes to memory its iterations share, checked in one place whatever part of the language
//! made it.
//!
//! The checker proves a loop safe from its syntax (its `parallel` module), with a rule for each way
//! to change a value, and says what to write instead. A new way to change a value needs a new rule
//! there, and one that is forgotten lets two threads write the same memory. Here the loop is its
//! outlined body, where every feature has become a few kinds of step, so one rule holds them all:
//!
//! - A parameter the body borrows is never changed. An open file is borrowed by the calls that read
//!   or write it, which change what it has buffered, so each of them counts as a change below.
//! - A change of a parameter the body writes is at the loop variable on one dimension of a list or
//!   an array, and so is every other change of it that could meet it, on the same dimension:
//!   iteration `i` then writes only at its own `i`.
//!
//! Reductions and the arrays of `accumulate=` need no rule: each chunk of the loop has a private
//! copy of them. This check finds changes only. That no iteration reads what another changes, and
//! all the rules for `simd`, rest with the checker.
//!
//! A loop that fails here is one the checker should have refused, so the message is the last
//! resort. Cost: one walk over the body, and one comparison for each pair of changes that differ.

use crate::builder::Builder;
use diagnostics::Diagnostic;
use mir::{
    Argument, Body, Builtin, Callee, FileMethod, Local, LocalKind, Operand, Place, Projection,
    Rvalue, SliceIndex, StatementKind, TerminatorKind,
};
use source::Span;
use std::collections::{BTreeMap, BTreeSet};
use types::Mode;

#[cfg(test)]
mod tests;

/// How many steps of arithmetic [`Changes::fixed`] follows back from a local: enough for the
/// bounds of a slice, and an end for a local that is computed from itself.
const FOLLOWED: usize = 16;

/// One step from a parameter to the part of it that is changed.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Step {
    /// A field of a struct or an item of a tuple: what lies below two fields never meets.
    Field(u32),
    /// One element of a list, an array or a dict, whichever it is.
    Element,
    /// The value inside an optional, a union or an error.
    Inside,
}

/// A dimension of a list or an array inside a parameter: two changes at the loop variable on the
/// same one never meet in different iterations.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Dimension {
    /// The steps to the list or the array.
    container: Vec<Step>,
    /// The dimension, and the shape and the ranges it is seen through.
    seen: String,
}

/// One change of a parameter: the steps to the part changed, and each dimension on which it is at
/// the loop variable.
type Change = (Vec<Step>, BTreeSet<Dimension>);

/// One place that a step of the body changes.
struct Changed {
    /// The place.
    place: Place,
    /// Where the program changes it.
    span: Span,
    /// Whether the step borrows the place, an open file, and changes what it has buffered.
    through_borrow: bool,
}

/// What the check knows of one body.
struct Changes<'body, 'db> {
    /// The outlined body of the loop.
    body: &'body Body<'db>,
    /// The loop variable, when the loop names one.
    variable: Option<Local>,
    /// For each local that is assigned whole exactly once and changed nowhere else, its value.
    once: BTreeMap<Local, &'body Rvalue<'db>>,
}

impl Builder<'_> {
    /// Reports the first change in `body`, the outlined body of a `prange` loop, that two
    /// iterations could make to the same memory. `variable` is the loop variable in `body`, and
    /// `shared` the last parameter that is one of the loop's arguments; those after it are
    /// reductions and accumulated arrays.
    pub(crate) fn refuse_shared_writes(
        &mut self,
        body: &Body<'_>,
        variable: Option<Local>,
        shared: usize,
    ) {
        if let Some((local, span)) = racing_write(body, variable, shared) {
            self.report(vec![refusal(body, local, span)]);
        }
    }
}

/// The error for a change at `span` of the parameter `local` of `body`, or of a second handle on
/// one.
fn refusal(body: &Body<'_>, local: Local, span: Span) -> Diagnostic {
    let name = match &body.locals[local.index()].kind {
        LocalKind::Parameter { name, .. } | LocalKind::Variable { name } => format!("`{name}`"),
        LocalKind::Return | LocalKind::Temporary => "a shared value".to_owned(),
    };
    Diagnostic::error(format!(
        "iterations of this parallel loop may change the same part of {name}"
    ))
    .with_primary(span, "changed here")
    .with_note(
        "an iteration of `prange` may change only its own element, at the loop variable on the \
         same dimension everywhere; use `range` for a loop that changes anything else",
    )
}

/// The first change in `body` that two iterations could make to the same memory, as the parameter
/// it changes and where; `None` when there is none.
fn racing_write(body: &Body<'_>, variable: Option<Local>, shared: usize) -> Option<(Local, Span)> {
    let places = changed_places(body);
    let changes = Changes::new(body, variable, &places);
    let mut seen: BTreeMap<Local, BTreeSet<Change>> = BTreeMap::new();
    for Changed {
        place,
        span,
        through_borrow,
    } in &places
    {
        let found = Some((place.local, *span));
        let LocalKind::Parameter { mode, .. } = &body.locals[place.local.index()].kind else {
            // A second handle on a value is changed below itself: the handle is the iteration's
            // own.
            if !place.projections.is_empty() && changes.lends_shared(place.local, FOLLOWED) {
                return found;
            }
            continue;
        };
        match mode {
            Mode::Borrow if !through_borrow => return found,
            Mode::Owned => continue,
            Mode::InOut if place.local.index() > shared => continue,
            Mode::Borrow | Mode::InOut => {}
        }
        let change = changes.reached(place);
        let others = seen.entry(place.local).or_default();
        if change.1.is_empty() || others.iter().any(|other| may_meet(other, &change)) {
            return found;
        }
        others.insert(change);
    }
    None
}

/// Whether two changes of one parameter could reach the same memory in different iterations: no
/// field keeps them apart, and no dimension has both at the loop variable.
fn may_meet((left, left_at): &Change, (right, right_at): &Change) -> bool {
    let apart = left
        .iter()
        .zip(right)
        .find(|(left, right)| left != right)
        .is_some_and(|steps| matches!(steps, (Step::Field(_), Step::Field(_))));
    !apart && left_at.is_disjoint(right_at)
}

/// Every place `body` changes and where, in the order of its blocks.
fn changed_places(body: &Body<'_>) -> Vec<Changed> {
    let mut changed = Vec::new();
    for block in &body.blocks {
        let mut add = |places: Vec<Place>, span, through_borrow| {
            changed.extend(places.into_iter().map(|place| Changed {
                place,
                span,
                through_borrow,
            }));
        };
        for statement in &block.statements {
            add(statement.kind.changed(), statement.span, false);
        }
        let (terminator, span) = (&block.terminator.kind, block.terminator.span);
        add(terminator.changed(), span, false);
        add(used_file(terminator).into_iter().collect(), span, true);
    }
    changed
}

/// The open file that `terminator`, a call, borrows to read or write.
fn used_file(terminator: &TerminatorKind<'_>) -> Option<Place> {
    match terminator {
        TerminatorKind::Call {
            callee: Callee::Builtin(Builtin::File(method)),
            arguments,
            ..
        } if *method != FileMethod::Open => match arguments.first()? {
            Argument::Borrow(file) => Some(file.clone()),
            _ => None,
        },
        _ => None,
    }
}

impl<'body, 'db> Changes<'body, 'db> {
    /// What is known of `body`, whose loop variable is `variable` and which changes the places
    /// `changed`.
    fn new(body: &'body Body<'db>, variable: Option<Local>, changed: &[Changed]) -> Self {
        let mut count: BTreeMap<Local, usize> = BTreeMap::new();
        for Changed { place, .. } in changed {
            *count.entry(place.local).or_default() += 1;
        }
        let mut once = BTreeMap::new();
        for block in &body.blocks {
            for statement in &block.statements {
                if let StatementKind::Assign(place, value) = &statement.kind
                    && place.projections.is_empty()
                    && count.get(&place.local) == Some(&1)
                {
                    once.insert(place.local, value);
                }
            }
        }
        // An assignment to the loop variable in the body would put it at another's index.
        let variable = variable.filter(|variable| once.contains_key(variable));
        Self {
            body,
            variable,
            once,
        }
    }

    /// Whether `local` holds the loop variable: it is the variable, or a copy of it.
    fn is_variable(&self, mut local: Local) -> bool {
        for _ in 0..FOLLOWED {
            if Some(local) == self.variable {
                return true;
            }
            match self.once.get(&local) {
                Some(Rvalue::Use(Operand::Copy(from))) if from.projections.is_empty() => {
                    local = from.local;
                }
                _ => return false,
            }
        }
        false
    }

    /// The value of `local` as a text, when it is the same in every iteration: a constant, a
    /// borrowed parameter or a field of one, the length of a parameter, or arithmetic on those.
    /// Two locals with the same text hold the same value. `steps` ends the search.
    fn fixed(&self, local: Local, steps: usize) -> Option<String> {
        let steps = steps.checked_sub(1)?;
        if let LocalKind::Parameter { mode, .. } = &self.body.locals[local.index()].kind {
            return (*mode == Mode::Borrow).then(|| format!("{local:?}"));
        }
        match self.once.get(&local)? {
            Rvalue::Use(operand) => self.fixed_operand(operand, steps),
            Rvalue::Binary(operator, left, right)
            | Rvalue::CheckedBinary(operator, left, right) => {
                let left = self.fixed_operand(left, steps)?;
                let right = self.fixed_operand(right, steps)?;
                Some(format!("({left} {operator:?} {right})"))
            }
            Rvalue::Length(place, dimension) if self.is_part_of_parameter(place) => {
                Some(format!("length({place:?}, {dimension})"))
            }
            _ => None,
        }
    }

    /// [`fixed`](Self::fixed) of an operand.
    fn fixed_operand(&self, operand: &Operand<'db>, steps: usize) -> Option<String> {
        match operand {
            Operand::Constant(constant) => Some(format!("{:?}", constant.value)),
            Operand::Copy(place) if place.projections.is_empty() => self.fixed(place.local, steps),
            Operand::Copy(place) if self.is_part_of_parameter(place) => {
                let kind = &self.body.locals[place.local.index()].kind;
                matches!(
                    kind,
                    LocalKind::Parameter {
                        mode: Mode::Borrow,
                        ..
                    }
                )
                .then(|| format!("{place:?}"))
            }
            _ => None,
        }
    }

    /// Whether `place` is a parameter or a field of one, reached by no index.
    fn is_part_of_parameter(&self, place: &Place) -> bool {
        let kind = &self.body.locals[place.local.index()].kind;
        matches!(kind, LocalKind::Parameter { .. })
            && place
                .projections
                .iter()
                .all(|step| matches!(step, Projection::Field(_)))
    }

    /// Whether `local` is a second handle on a value of a parameter that the iterations share
    /// ([`Body::lent`]). `steps` ends the search.
    fn lends_shared(&self, local: Local, steps: usize) -> bool {
        let Some(steps) = steps.checked_sub(1) else {
            return true;
        };
        if !self.body.lent.contains(&local) {
            return false;
        }
        let statements = self.body.blocks.iter().flat_map(|block| &block.statements);
        statements
            .filter_map(|statement| match &statement.kind {
                StatementKind::Assign(to, Rvalue::Use(Operand::Copy(from)))
                    if to.local == local =>
                {
                    Some(from.local)
                }
                _ => None,
            })
            .any(|from| {
                let kind = &self.body.locals[from.index()].kind;
                matches!(kind, LocalKind::Parameter { .. })
                    || (from != local && self.lends_shared(from, steps))
            })
    }

    /// The steps to `place` from its parameter, and each dimension on which it is at the loop
    /// variable.
    fn reached(&self, place: &Place) -> Change {
        let mut steps = Vec::new();
        let mut at = BTreeSet::new();
        // The dimensions of the array in view, each as it is seen; `None` for one that the loop
        // variable does not name an element of its own on, and no list for an array seen whole.
        let mut view: Option<Vec<Option<String>>> = None;
        for projection in &place.projections {
            match projection {
                Projection::Field(field) => {
                    steps.push(Step::Field(*field));
                    view = None;
                }
                Projection::Value | Projection::Error(_) | Projection::Member(_) => {
                    steps.push(Step::Inside);
                    view = None;
                }
                Projection::Index(indices) => {
                    let dimensions = view.take().unwrap_or_else(|| whole(indices.len()));
                    for (&index, seen) in indices.iter().zip(dimensions) {
                        self.note(index, seen, &steps, &mut at);
                    }
                    steps.push(Step::Element);
                }
                Projection::Slice(ranges) => {
                    let taken = ranges
                        .iter()
                        .filter(|range| !matches!(range, SliceIndex::NewAxis));
                    let dimensions = view.take().unwrap_or_else(|| whole(taken.count()));
                    let mut dimensions = dimensions.into_iter();
                    let mut kept = Vec::new();
                    for range in ranges {
                        match range {
                            SliceIndex::NewAxis => kept.push(None),
                            SliceIndex::Index(index) => {
                                let seen = dimensions.next().flatten();
                                self.note(*index, seen, &steps, &mut at);
                            }
                            SliceIndex::Range { start, step, .. } => {
                                let seen = dimensions.next().flatten();
                                kept.push(seen.and_then(|seen| self.ranged(seen, *start, *step)));
                            }
                        }
                    }
                    view = Some(kept);
                }
                Projection::Transpose(order) => {
                    let dimensions = view.take().unwrap_or_else(|| whole(order.len()));
                    let turned = order.iter().map(|&dimension| {
                        let position = usize::try_from(dimension).ok()?;
                        dimensions.get(position).cloned().flatten()
                    });
                    view = Some(turned.collect());
                }
                Projection::Reshape(lengths) => {
                    let shape: Option<Vec<String>> = lengths
                        .iter()
                        .map(|&length| self.fixed(length, FOLLOWED))
                        .collect();
                    // Only a whole array has a new shape of its own.
                    let shape = shape.filter(|_| view.is_none());
                    let seen = |dimension| {
                        let shape = shape.as_ref()?.join(", ");
                        Some(format!("{dimension} of reshape({shape})"))
                    };
                    view = Some((0..lengths.len()).map(seen).collect());
                }
            }
        }
        (steps, at)
    }

    /// Adds to `at` the dimension `seen` of the array at `steps`, when `index` is the loop
    /// variable.
    fn note(
        &self,
        index: Local,
        seen: Option<String>,
        steps: &[Step],
        at: &mut BTreeSet<Dimension>,
    ) {
        if let Some(seen) = seen
            && self.is_variable(index)
        {
            at.insert(Dimension {
                container: steps.to_vec(),
                seen,
            });
        }
    }

    /// The dimension `seen` through a range from `start` by `step`: itself for a whole one, and
    /// `None` when the range is not the same in every iteration.
    fn ranged(&self, seen: String, start: Local, step: Local) -> Option<String> {
        let start = self.fixed(start, FOLLOWED)?;
        let step = self.fixed(step, FOLLOWED)?;
        if start == "Integer(0)" && step == "Integer(1)" {
            return Some(seen);
        }
        Some(format!("{seen} from {start} by {step}"))
    }
}

/// The `count` dimensions of an array seen whole.
fn whole(count: usize) -> Vec<Option<String>> {
    (0..count)
        .map(|dimension| Some(dimension.to_string()))
        .collect()
}
