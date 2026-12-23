//! Reading a number's bits as another type: [`Rvalue::Reinterpret`].

use super::{Database, assign, end, span};
use crate::{Body, Local, LocalKind, Operand, Rvalue, TerminatorKind};
use types::{Float, Integer, Mode, Primitive, Type, TypeKind};

/// The bits of a float parameter make a valid body, and it is written with the type they are
/// read as.
#[test]
fn the_bits_of_a_float_are_displayed_with_their_type() {
    let database = Database::default();
    let number = |primitive| Type::new(&database, TypeKind::Primitive(primitive));
    let float = number(Primitive::Float(Float::F64));
    let bits = number(Primitive::Integer(Integer::U64));
    let mut body = Body::new(bits, span());
    let x = body.push_local(
        float,
        LocalKind::Parameter {
            name: "x".into(),
            mode: Mode::Borrow,
        },
        span(),
    );
    let block = body.push_block(end(TerminatorKind::Return));
    body.blocks[block.index()].statements = vec![assign(
        Local::RETURN,
        Rvalue::Reinterpret(Operand::Copy(x.into()), bits),
    )];

    assert_eq!(body.validate(&database), Vec::new());
    assert_eq!(
        body.display(&database).to_string(),
        "\
fn(_1: f64) -> u64 {
    let _0: u64; // return
    let _1: f64; // parameter x

    bb0: {
        _0 = bits as u64(copy _1);
        return;
    }
}
"
    );
}
