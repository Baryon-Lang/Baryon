//! The library's sort of a column, called at a type it has a faster sort for (roadmap 1.14.43).
//!
//! Lowering calls `ordered_floats` or `ordered_integers` of `<std>/frame_order.byn` in place of
//! `ordered` where it knows that a column holds `f64` or `i64`. In a generic function, such as
//! `Array.sort`, it knows only `T`, so it calls `ordered[T]`, which compares elements and takes
//! two to three times as long. Each instance's body has the type in place, so this module makes
//! the same choice there. The three functions take the same parameters and give the same order.
//! `sorted_floats` and `sorted_integers` take the place of `sorted_values` in the same way
//! (roadmap 1.14.45 and 1.14.68).

use mir::{Body, Callee, TerminatorKind};
use syntax::{Role, SyntaxKind};
use types::{Float, Integer, Item, Primitive, Type, TypeDb, TypeKind};

/// Sends each call of `ordered` in `body`, an instance's with its types in place, to the sort
/// made for its column's type, where there is one.
///
/// Only an instance's body may be given. `ordered_integers`, which is not generic, calls
/// `ordered` itself for integers of a wide range, and would otherwise call itself for ever.
/// Cost: one look at each block's call.
pub(super) fn choose<'db>(db: &'db dyn TypeDb, body: &mut Body<'db>) {
    for outlined in &mut body.outlined {
        choose(db, outlined);
    }
    for block in &mut body.blocks {
        if let TerminatorKind::Call {
            callee:
                Callee::Function {
                    item,
                    type_arguments,
                },
            ..
        } = &mut block.terminator.kind
            && let Some(faster) = faster(db, *item, type_arguments)
        {
            *item = faster;
            type_arguments.clear();
        }
    }
}

/// The function that sorts a column as `item` called with `arguments` does, in less time:
/// `None` unless `item` is the library's `ordered` or `sorted_values` at `f64` or `i64`.
fn faster<'db>(db: &'db dyn TypeDb, item: Item<'db>, arguments: &[Type<'db>]) -> Option<Item<'db>> {
    let [element] = arguments else {
        return None;
    };
    let file = item.file(db);
    let source = file.source(db);
    if database::library_module(source.name()) != Some("frame_order") {
        return None;
    }
    let tree = db.parse(file).tree();
    let wanted = match (tree.text(item.name(db), source.text()), element.kind(db)) {
        ("ordered", TypeKind::Primitive(Primitive::Float(Float::F64))) => "ordered_floats",
        ("ordered", TypeKind::Primitive(Primitive::Integer(Integer::I64))) => "ordered_integers",
        ("sorted_values", TypeKind::Primitive(Primitive::Float(Float::F64))) => "sorted_floats",
        ("sorted_values", TypeKind::Primitive(Primitive::Integer(Integer::I64))) => {
            "sorted_integers"
        }
        _ => return None,
    };
    let name = tree
        .children_with(tree.root(), Role::Body)
        .filter(|&statement| tree.kind(statement) == SyntaxKind::FunctionDefinition)
        .filter_map(|function| tree.child(function, Role::Name))
        .find(|&name| tree.text(name, source.text()) == wanted)?;
    Some(Item::new(db, item.package(db), file, name))
}
