//! The library's sort of a column, called at a type it has a faster sort for (roadmap 1.14.43).
//!
//! Lowering calls `ordered_floats` or `ordered_integers` of `<std>/frame_order.byn` in place of
//! `ordered` where it knows that a column holds `f64` or `i64`. In a generic function, such as
//! `Array.sort`, it knows only `T`, so it calls `ordered[T]`, which compares elements and takes
//! two to three times as long. Each instance's body has the type in place, so this module makes
//! the same choice there. The three functions take the same parameters and give the same order.
//! `sorted_floats` and `sorted_integers` take the place of `sorted_values` in the same way
//! (roadmap 1.14.45 and 1.14.68).
//!
//! On x86-64 the runtime's sort, [`Builtin::Sort`], has vector instructions for `f64` (roadmap
//! 2.72). There `sorted_values` keeps its place and its `sort_here` becomes that call. On other
//! processors the runtime sorts an array of 4,000 to 40,000 floats a quarter slower than
//! `sorted_floats` does.

use mir::{Argument, Body, Builtin, Callee, Constant, ConstantValue, Operand, TerminatorKind};
use syntax::{Role, SyntaxKind};
use types::{Float, Integer, Item, Primitive, Type, TypeDb, TypeKind};

/// Sends each call of a sort in `body`, an instance's with its types in place, to the sort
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
        let TerminatorKind::Call {
            callee, arguments, ..
        } = &mut block.terminator.kind
        else {
            continue;
        };
        let Callee::Function {
            item,
            type_arguments,
        } = callee
        else {
            continue;
        };
        match faster(db, *item, type_arguments) {
            Some(Faster::Library(faster)) => {
                *item = faster;
                type_arguments.clear();
            }
            Some(Faster::Runtime) => {
                *callee = Callee::Builtin(Builtin::Sort);
                arguments.push(Argument::Owned(Operand::Constant(Constant {
                    ty: Type::new(db, TypeKind::Primitive(Primitive::Bool)),
                    value: ConstantValue::Bool(false),
                })));
            }
            None => {}
        }
    }
}

/// Whether the runtime sorts `f64`s with vector instructions on the processors that this compiler
/// builds programs for, which are of the kind it runs on.
const VECTORS: bool = cfg!(target_arch = "x86_64");

/// What sorts numbers of one type in less time than the library's function for any type.
enum Faster<'db> {
    /// Another function of the library, which takes the same arguments.
    Library(Item<'db>),
    /// [`Builtin::Sort`], which also takes whether to sort from the largest.
    Runtime,
}

/// The function that sorts a column as `item` called with `arguments` does, in less time:
/// `None` unless `item` is the library's `ordered`, `sorted_values` or `sort_here` at a type that
/// has it.
fn faster<'db>(
    db: &'db dyn TypeDb,
    item: Item<'db>,
    arguments: &[Type<'db>],
) -> Option<Faster<'db>> {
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
        ("sort_here", TypeKind::Primitive(Primitive::Float(Float::F64))) => {
            return Some(Faster::Runtime);
        }
        ("sorted_values", TypeKind::Primitive(Primitive::Float(Float::F64))) if !VECTORS => {
            "sorted_floats"
        }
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
    Some(Faster::Library(Item::new(db, item.package(db), file, name)))
}
