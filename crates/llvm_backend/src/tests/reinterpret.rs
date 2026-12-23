//! Reading a number's bits as another type of the same width: [`Rvalue::Reinterpret`].

use super::{Database, build, end, module, parameter, primitive, run, span};
use mir::{Body, Local, Operand, Rvalue, Statement, StatementKind, TerminatorKind};
use types::{Float, Integer, Mode, Primitive, Type};

/// `def f(x: from) -> to`, which returns the bits of `x`.
fn reinterpreted<'db>(from: Type<'db>, to: Type<'db>) -> Body<'db> {
    let mut body = Body::new(to, span());
    let x = body.push_local(from, parameter("x", Mode::Borrow), span());
    let block = body.push_block(end(TerminatorKind::Return));
    body.blocks[block.index()].statements.push(Statement {
        kind: StatementKind::Assign(
            Local::RETURN.into(),
            Rvalue::Reinterpret(Operand::Copy(x.into()), to),
        ),
        span: span(),
    });
    body
}

/// The bits of a float are those C copies with `memcpy`, both ways and at both widths, with the
/// sign of zero and a NaN's payload kept.
#[test]
fn bits_are_copied_unchanged_both_ways() {
    let database = Database::default();
    let float = |float| primitive(&database, Primitive::Float(float));
    let integer = |integer| primitive(&database, Primitive::Integer(integer));
    let (f64, f32) = (float(Float::F64), float(Float::F32));
    let (u64, i64, u32) = (
        integer(Integer::U64),
        integer(Integer::I64),
        integer(Integer::U32),
    );
    let text = module(
        &database,
        &[
            ("bits_of_double", reinterpreted(f64, u64)),
            ("double_of_bits", reinterpreted(u64, f64)),
            ("bits_of_float", reinterpreted(f32, u32)),
            ("signed_of_unsigned", reinterpreted(u64, i64)),
        ],
    );
    let main = "\
#include <math.h>
#include <stdio.h>
#include <string.h>
unsigned long bits_of_double(double);
double double_of_bits(unsigned long);
unsigned bits_of_float(float);
long signed_of_unsigned(unsigned long);
int main(void) {
    double back = double_of_bits(0x7ff8000000001234ul);
    unsigned long kept;
    memcpy(&kept, &back, sizeof kept);
    printf(\"%lx %lx %lx\\n\", bits_of_double(1.0), bits_of_double(-0.0), kept);
    printf(\"%x %ld\\n\", bits_of_float(-2.0f), signed_of_unsigned(-1ul));
    return 0;
}
";
    let executable = build("reinterpret", &text, main);
    assert_eq!(
        run(&executable, &[]).unwrap(),
        "3ff0000000000000 8000000000000000 7ff8000000001234\nc0000000 -1\n"
    );
}
