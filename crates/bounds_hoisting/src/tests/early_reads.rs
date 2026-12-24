//! Which elements the copy of a loop reads before the test they are behind (roadmap 2.30).

use super::*;

/// What the block behind the test does before it calls `exp`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Before {
    /// Nothing.
    Nothing,
    /// Writes an element, which may be the one the call takes.
    Store,
    /// Writes the local it names the element by, so that it is the counter no longer.
    Index,
}

/// `for i in range(0, n): if i < k: x = exp(a[i])`, hoisted, as text. The check asks for the
/// length of `a`, or with `short` for 8. Without `calls`, `x` is the element itself.
fn hoisted(before: Before, short: bool, calls: bool) -> String {
    let database = Database::default();
    let mut builder = Builder::new(&database);
    let float = Type::new(&database, TypeKind::Primitive(Primitive::Float(Float::F64)));
    let [tested, length, index] = [builder.boolean, builder.int, builder.int];
    let [tested, length, index] = [tested, length, index].map(|ty| builder.temporary(ty));
    let x = builder.temporary(float);
    let element = Place::from(a()).project(Projection::Index(vec![index]));

    let test = Rvalue::Binary(BinaryOperator::Less, copy(counter()), copy(k()));
    let behind = TerminatorKind::Branch {
        condition: copy(tested),
        then: BlockId::new(3),
        otherwise: BlockId::new(5),
    };
    let size = if short {
        builder.integer(8)
    } else {
        copy(length)
    };
    let (check, inside) = builder.check(index, size, 4);
    let mut checked = vec![
        assign(index, Rvalue::Use(copy(counter()))),
        assign(length, Rvalue::Length(Place::from(a()), 0)),
    ];
    checked.extend(check);
    let mut last = match before {
        Before::Nothing => Vec::new(),
        Before::Store => vec![Statement {
            kind: StatementKind::Assign(element.clone(), Rvalue::Use(copy(x))),
            span: span(),
        }],
        Before::Index => vec![assign(index, Rvalue::Use(builder.integer(0)))],
    };
    let read = Operand::Copy(element);
    let end = if calls {
        TerminatorKind::Call {
            callee: Callee::Builtin(Builtin::Math(MathFunction::Exp)),
            arguments: vec![Argument::Owned(read)],
            destination: Place::from(x),
            target: BlockId::new(5),
            error: None,
        }
    } else {
        last.push(assign(x, Rvalue::Use(read)));
        TerminatorKind::Goto(BlockId::new(5))
    };
    let blocks = vec![
        (vec![assign(tested, test)], behind),
        (checked, inside),
        (last, end),
    ];
    let mut body = builder.finish(blocks);
    hoist(&database, &mut body, &|_| {
        types::Declared::Struct(Vec::new())
    });
    assert!(body.validate(&database).is_empty());
    body.display(&database).to_string()
}

/// `a[i]` is read by the counter in the block that tests it, and the call takes what was read. The
/// loop as it was still reads it behind the test. There are two of each: one of the two copies made
/// for the stride of `a` is for a stride of 1.
#[test]
fn reads_an_element_before_the_test_it_is_behind() {
    let text = hoisted(Before::Nothing, false, true);
    assert_eq!(text.matches("= copy _3[_4];\n").count(), 2, "{text}");
    assert_eq!(text.matches("copy _3[_7]").count(), 2, "{text}");
}

/// An element stays behind its test when a statement before it writes memory, when its index is
/// another by then, when its length was not the one checked, and when no function of mathematics is
/// behind the test.
#[test]
fn leaves_other_elements_behind_their_tests() {
    for (before, short, calls) in [
        (Before::Store, false, true),
        (Before::Index, false, true),
        (Before::Nothing, true, true),
        (Before::Nothing, false, false),
    ] {
        let text = hoisted(before, short, calls);
        assert!(!text.contains("copy _3[_4]"), "{text}");
    }
}
