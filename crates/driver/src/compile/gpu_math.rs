//! The library's maths functions for loops on a GPU (decision 0103): `<std>/gpu_math.byn` and the
//! internal files it is split into, which a kernel calls where the processor calls the runtime.

use database::{LIBRARY_ROOT, Package};
use mir::{Body, MathFunction, TerminatorKind};
use syntax::{Role, SyntaxKind};
use types::{Item, TypeDb};

/// The name of the file that defines the functions, which the names of the internal ones start
/// with.
const MODULE: &str = "gpu_math";

/// Whether `item` is a definition of one of the files.
pub(super) fn holds(db: &dyn TypeDb, item: Item<'_>) -> bool {
    let source = item.file(db).source(db);
    source
        .name()
        .strip_prefix(LIBRARY_ROOT)
        .is_some_and(|within| within.starts_with(MODULE))
}

/// The function of `<std>/gpu_math.byn` named as `function` is in Python's `math`; `None` for one
/// that it does not define, which loops on a GPU refuse.
///
/// Cost: a pass over the statements of the file, once for each call of a function in a kernel.
pub(super) fn function<'db>(
    db: &'db dyn TypeDb,
    package: Package,
    function: MathFunction,
) -> Option<Item<'db>> {
    let wanted = function.name().strip_prefix("math.")?;
    let file = database::modules(db, package).library(MODULE)?;
    let tree = db.parse(file).tree();
    let text = file.source(db).text();
    let name = tree
        .children_with(tree.root(), Role::Body)
        .filter(|&statement| tree.kind(statement) == SyntaxKind::FunctionDefinition)
        .filter_map(|definition| tree.child(definition, Role::Name))
        .find(|&name| tree.text(name, text) == wanted)?;
    Some(Item::new(db, package, file, name))
}

/// `body` without its overflow checks, so its whole numbers wrap in a debug build too, as every
/// function's do in a release build: 128-bit arithmetic is made of sums and products that drop
/// their upper bits.
pub(super) fn wrapping(mut body: Body<'_>) -> Body<'_> {
    for block in &mut body.blocks {
        if let TerminatorKind::Assert { check, target, .. } = &block.terminator.kind
            && check.is_overflow()
        {
            block.terminator.kind = TerminatorKind::Goto(*target);
        }
    }
    body
}
