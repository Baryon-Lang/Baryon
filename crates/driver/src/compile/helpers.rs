//! Which functions of a program LLVM can compute eight at a time in a loop that calls them, for
//! the backend's marks on such loops (roadmap 1.13.29, [`llvm_backend::Module::helpers`]).
//!
//! What one body says of itself is a query, [`helper`]. What it calls is followed by plain
//! functions, since functions that call each other would make a query that needs itself.

use super::queries::{Ready, Settings, Wanted, ready_body};
use std::collections::HashMap;
use types::{Item, Type, TypeDb};

/// The most functions looked at for one call. LLVM puts far fewer into one loop, and the limit
/// keeps a long chain of calls from using up the compiler's stack.
const MOST: usize = 32;

/// What one function's body says ([`llvm_backend::Helper`]), kept between builds.
#[derive(Clone, Debug, PartialEq, Eq, salsa::SalsaValue)]
struct Helper<'db> {
    /// Whether it takes a function that has a form for eight numbers itself.
    mathematics: bool,
    /// The functions it calls.
    calls: Vec<Wanted<'db>>,
}

/// What the body of `wanted` says of itself, or `None` when LLVM could not compute eight of its
/// calls at once or it cannot be compiled.
#[salsa::tracked(returns(ref))]
fn helper<'db>(
    db: &'db dyn TypeDb,
    settings: Settings<'db>,
    wanted: Wanted<'db>,
) -> Option<Helper<'db>> {
    let Ready::Body(body) = ready_body(db, settings, wanted) else {
        return None;
    };
    let found = llvm_backend::Helper::of(db, body)?;
    let calls = found.calls.into_iter();
    Some(Helper {
        mathematics: found.mathematics,
        calls: calls
            .map(|(item, arguments)| Wanted::new(db, item, arguments))
            .collect(),
    })
}

/// Whether the function `item`, at the type arguments `arguments`, or one it calls takes a
/// function that has a form for eight numbers; `None` when LLVM could not compute eight of its
/// calls at once, as when it calls itself, directly or through others, or reaches more than
/// [`MOST`].
///
/// Cost: one look at each function it reaches, whose bodies the build needs anyway.
pub(super) fn takes_mathematics<'db>(
    db: &'db dyn TypeDb,
    settings: Settings<'db>,
    item: Item<'db>,
    arguments: &[Type<'db>],
) -> Option<bool> {
    let wanted = Wanted::new(db, item, arguments.to_vec());
    follow(db, settings, wanted, &mut HashMap::new())
}

/// [`takes_mathematics`] of `wanted`, with the answers so far in `known`. A function whose answer
/// is still being looked for is there as `None`, which is also the answer for one that calls
/// itself.
fn follow<'db>(
    db: &'db dyn TypeDb,
    settings: Settings<'db>,
    wanted: Wanted<'db>,
    known: &mut HashMap<Wanted<'db>, Option<bool>>,
) -> Option<bool> {
    if let Some(answer) = known.get(&wanted) {
        return *answer;
    }
    if known.len() == MOST {
        return None;
    }
    known.insert(wanted, None);
    let helper = helper(db, settings, wanted).as_ref()?;
    let mut mathematics = helper.mathematics;
    for &called in &helper.calls {
        mathematics |= follow(db, settings, called, known)?;
    }
    known.insert(wanted, Some(mathematics));
    Some(mathematics)
}
