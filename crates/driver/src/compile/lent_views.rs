//! Whether a function may give an `InOut` parameter a whole new array, asked of the program's
//! functions so that a slice is passed without a copy to those that do not (roadmap 1.9.2261,
//! `monomorphize::lend_views`).

use super::queries::{Settings, Wanted, resolved};
use monomorphize::ParameterUse;
use std::collections::HashSet;
use types::TypeDb;

/// What the instance `wanted` does with its `InOut` parameter at `position` as a whole
/// (roadmap 1.9.2261). A query, so a function that many calls lend a view to is read once, and an edit
/// of it that leaves the answer alone rewrites none of its callers.
#[salsa::tracked(returns(ref))]
fn parameter_use<'db>(
    db: &'db dyn TypeDb,
    settings: Settings<'db>,
    wanted: Wanted<'db>,
    position: usize,
) -> ParameterUse<'db> {
    // A body with errors is reported when it is compiled.
    resolved(db, settings, wanted).map_or(ParameterUse::Replaced, |body| {
        monomorphize::parameter_use(&body, position)
    })
}

/// Whether the instance and parameter `first` names may give that parameter another array, itself
/// or through a function it passes it on to, however long the chain. Each parameter is asked about
/// once, so functions that call each other end the walk.
pub(super) fn replaces<'db>(
    db: &'db dyn TypeDb,
    settings: Settings<'db>,
    first: &monomorphize::Parameter<'db>,
) -> bool {
    let mut seen = HashSet::from([first.clone()]);
    let mut pending = vec![first.clone()];
    while let Some((item, arguments, position)) = pending.pop() {
        let wanted = Wanted::new(db, item, arguments);
        let ParameterUse::PassedTo(passed) = parameter_use(db, settings, wanted, position) else {
            return true;
        };
        for parameter in passed {
            if seen.insert(parameter.clone()) {
                pending.push(parameter.clone());
            }
        }
    }
    false
}
