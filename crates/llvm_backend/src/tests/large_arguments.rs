//! Values of more than 16 numbers and pointers that a function takes as `Owned` (roadmap 2.79).

use super::{Database, assign, end, item, module, parameter, primitive, span};
use mir::{Argument, BlockId, Body, Callee, LocalKind, Operand, Place, Rvalue, TerminatorKind};
use types::{Float, Mode, Primitive, Type, TypeKind};

/// A tuple of `parts` items of type `part`.
fn many<'db>(database: &'db Database, part: Type<'db>, parts: usize) -> Type<'db> {
    Type::new(database, TypeKind::Tuple(vec![part; parts]))
}

/// `def take(value: Owned[T], other: T)`, which assigns `other` to `value` when it `changes` it
/// and does nothing otherwise.
fn take<'db>(database: &'db Database, ty: Type<'db>, changes: bool) -> Body<'db> {
    let mut body = Body::new(Type::new(database, TypeKind::None), span());
    let value = body.push_local(ty, parameter("value", Mode::Owned), span());
    let other = body.push_local(ty, parameter("other", Mode::Borrow), span());
    let block = body.push_block(end(TerminatorKind::Return));
    if changes {
        let other = Rvalue::Use(Operand::Copy(other.into()));
        body.blocks[block.index()].statements = vec![assign(value, other)];
    }
    body
}

/// `def give(value: Owned[T]): take(value)`, with the operand that `passed` makes of `value`.
fn give<'db>(
    database: &'db Database,
    ty: Type<'db>,
    passed: impl Fn(Place) -> Operand<'db>,
) -> Body<'db> {
    let none = Type::new(database, TypeKind::None);
    let mut body = Body::new(none, span());
    let value = body.push_local(ty, parameter("value", Mode::Owned), span());
    let nothing = body.push_local(none, LocalKind::Temporary, span());
    body.push_block(end(TerminatorKind::Call {
        callee: Callee::Function {
            item: item(database, "take"),
            type_arguments: Vec::new(),
        },
        arguments: vec![Argument::Owned(passed(value.into()))],
        destination: nothing.into(),
        target: BlockId::new(1),
        error: None,
    }));
    body.push_block(end(TerminatorKind::Return));
    body
}

/// A function takes an `Owned` tuple of 17 lists as a pointer to memory that is its own. One of 17
/// numbers, which the caller may still read, is only read there, and copied first by a function
/// that changes it. One of 16 is a value.
#[test]
fn a_large_owned_value_is_taken_as_memory() {
    let database = Database::default();
    let f64 = primitive(&database, Primitive::Float(Float::F64));
    let list = Type::new(&database, TypeKind::List(f64));
    let first = |ty, changes| {
        let text = module(&database, &[("take", take(&database, ty, changes))]);
        let define = text.find("define void @take(").unwrap();
        let end = text[define..].find("\n}").unwrap();
        text[define..define + end].to_owned()
    };
    let lists = first(many(&database, list, 17), true);
    assert!(
        lists.starts_with(
            "define void @take(ptr noalias nocapture align 8 dereferenceable(408) %a1"
        ),
        "{lists}"
    );
    assert!(!lists.contains("alloca"), "{lists}");
    let numbers = many(&database, f64, 17);
    for changes in [false, true] {
        let text = first(numbers, changes);
        assert!(
            text.starts_with("define void @take(ptr noalias nocapture readonly"),
            "{text}"
        );
        assert_eq!(text.contains("%_1 = alloca"), changes, "{text}");
    }
    let few = first(many(&database, f64, 16), false);
    assert!(few.starts_with("define void @take({ double"), "{few}");
}

/// The caller hands over the memory it moved the value from. A value that it keeps is copied for
/// the call, so that nothing the function does reaches the caller's.
#[test]
fn a_moved_large_value_stays_where_it_is() {
    let database = Database::default();
    let f64 = primitive(&database, Primitive::Float(Float::F64));
    let ty = many(&database, f64, 17);
    let moved = module(&database, &[("give", give(&database, ty, Operand::Move))]);
    assert!(moved.contains("call void @take(ptr %a1)"), "{moved}");
    assert!(!moved.contains("alloca"), "{moved}");
    let kept = module(&database, &[("give", give(&database, ty, Operand::Copy))]);
    assert!(!kept.contains("call void @take(ptr %a1)"), "{kept}");
    assert!(kept.contains("call void @llvm.memcpy"), "{kept}");
}
