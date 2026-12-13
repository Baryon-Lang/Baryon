//! `Builtin::FromBuffer` and `Builtin::ToBytes`, `Array.frombuffer` and `a.tobytes()` (roadmap
//! 1.14.6): the bytes of a view come out in row-major order, and bytes read back are the
//! numbers, from the offset on.

use super::{Database, build, end, parameter, primitive, run, span};
use crate::Module;
use mir::{
    Argument, BlockId, Body, Builtin, Callee, Constant, ConstantValue, Operand, TerminatorKind,
};
use types::{Float, Integer, Mode, Primitive, Type, TypeKind};

/// The module text of `body`, defined as `convert`.
fn module_of(database: &Database, body: &Body<'_>) -> String {
    let symbol = super::symbol_of(database);
    let sources = super::sources();
    let mut module = Module::new(
        database,
        &sources,
        &super::no_structs,
        &super::no_names,
        &symbol,
    );
    module.define("convert", body, &[]).unwrap();
    module.finish()
}

/// `Array[element, rank]`.
fn array(database: &Database, element: Primitive, rank: u32) -> Type<'_> {
    let element = primitive(database, element);
    Type::new(database, TypeKind::Array { element, rank })
}

/// `def convert(out: InOut[Array[u8, 1]], a: Array[f64, 2]): out = a.tobytes()`. The result is
/// written through a pointer, as the tests of `Builtin::Copy` do, so a C caller agrees with
/// the function on where it goes on every target.
#[test]
fn a_view_gives_its_bytes_row_major() {
    let database = Database::default();
    let bytes = array(&database, Primitive::Integer(Integer::U8), 1);
    let grid = array(&database, Primitive::Float(Float::F64), 2);
    let mut body = Body::new(Type::new(&database, TypeKind::None), span());
    let out = body.push_local(bytes, parameter("out", Mode::InOut), span());
    let a = body.push_local(grid, parameter("a", Mode::Borrow), span());
    body.push_block(end(TerminatorKind::Call {
        callee: Callee::Builtin(Builtin::ToBytes),
        arguments: vec![Argument::Borrow(a.into())],
        destination: out.into(),
        target: BlockId::new(1),
        error: None,
    }));
    body.push_block(end(TerminatorKind::Return));
    let main = r#"
        #include <stdio.h>
        #include <stdint.h>
        #include <string.h>
        typedef struct { double *data; int64_t length[2], stride[2]; } Grid;
        typedef struct { uint8_t *data; int64_t length, stride; } Bytes;
        void convert(Bytes *, const Grid *);
        int main(void) {
            double data[6] = {1, 2, 3, 4, 5, 6};
            Grid views[2] = {{data, {3, 2}, {1, 3}}, {data, {2, 3}, {3, 1}}};
            for (int v = 0; v < 2; v++) {
                Bytes raw;
                convert(&raw, &views[v]);
                printf("%lld bytes, stride %lld:", (long long)raw.length, (long long)raw.stride);
                for (int i = 0; i < 6; i++) {
                    double value;
                    memcpy(&value, raw.data + 8 * i, 8);
                    printf(" %g", value);
                }
                printf("\n");
            }
            return 0;
        }
    "#;
    let executable = build("to-bytes", &module_of(&database, &body), main);
    assert_eq!(
        run(&executable, &[]).unwrap(),
        "48 bytes, stride 1: 1 4 2 5 3 6\n48 bytes, stride 1: 1 2 3 4 5 6\n"
    );
}

/// `def convert(out: InOut[Array[f64, 1]], data: Array[u8, 1], count: i64): out =
/// Array.frombuffer(data, f64, count, 8)`: the numbers after the first eight bytes, from bytes
/// that lie in a row and from a view that takes every other byte.
#[test]
fn bytes_are_read_as_numbers_from_an_offset() {
    let database = Database::default();
    let int = primitive(&database, Primitive::Integer(Integer::I64));
    let bytes = array(&database, Primitive::Integer(Integer::U8), 1);
    let floats = array(&database, Primitive::Float(Float::F64), 1);
    let mut body = Body::new(Type::new(&database, TypeKind::None), span());
    let out = body.push_local(floats, parameter("out", Mode::InOut), span());
    let data = body.push_local(bytes, parameter("data", Mode::Borrow), span());
    let count = body.push_local(int, parameter("count", Mode::Borrow), span());
    body.push_block(end(TerminatorKind::Call {
        callee: Callee::Builtin(Builtin::FromBuffer),
        arguments: vec![
            Argument::Borrow(data.into()),
            Argument::Owned(Operand::Copy(count.into())),
            Argument::Owned(Operand::Constant(Constant::integer(int, 8))),
            Argument::Owned(Operand::Constant(Constant::integer(int, 0))),
            Argument::Owned(Operand::Constant(boolean(&database, false))),
        ],
        destination: out.into(),
        target: BlockId::new(1),
        error: None,
    }));
    body.push_block(end(TerminatorKind::Return));
    let main = r#"
        #include <stdio.h>
        #include <stdint.h>
        #include <string.h>
        typedef struct { double *data; int64_t length, stride; } Floats;
        typedef struct { const uint8_t *data; int64_t length, stride; } Bytes;
        void convert(Floats *, const Bytes *, int64_t);
        int main(void) {
            double numbers[3] = {1.5, -2.25, 1e300};
            uint8_t row[24], spread[48] = {0};
            memcpy(row, numbers, 24);
            for (int i = 0; i < 24; i++) spread[2 * i] = row[i];
            Bytes sources[2] = {{row, 24, 1}, {spread, 24, 2}};
            int64_t counts[2] = {-1, 1};
            for (int s = 0; s < 2; s++) {
                Floats read;
                convert(&read, &sources[s], counts[s]);
                printf("%lld:", (long long)read.length);
                for (int i = 0; i < read.length; i++) printf(" %g", read.data[i]);
                printf("\n");
            }
            return 0;
        }
    "#;
    let executable = build("from-buffer", &module_of(&database, &body), main);
    assert_eq!(
        run(&executable, &[]).unwrap(),
        "2: -2.25 1e+300\n1: -2.25\n"
    );
}

/// A `bool` constant, the last argument of `Builtin::FromBuffer`.
fn boolean(database: &Database, value: bool) -> Constant<'_> {
    Constant {
        ty: primitive(database, Primitive::Bool),
        value: ConstantValue::Bool(value),
    }
}

/// `def convert(out: InOut[Array[f64, 1]], data: Array[u8, 1], count: i64): out =
/// Array.frombuffer(data, f64, count, 4, stride=12, byteorder=">")`: one big-endian field of
/// records of 12 bytes, from bytes that lie in a row and from a view that takes every other
/// byte.
#[test]
fn a_big_endian_field_of_records_is_read_with_a_stride() {
    let database = Database::default();
    let int = primitive(&database, Primitive::Integer(Integer::I64));
    let bytes = array(&database, Primitive::Integer(Integer::U8), 1);
    let floats = array(&database, Primitive::Float(Float::F64), 1);
    let mut body = Body::new(Type::new(&database, TypeKind::None), span());
    let out = body.push_local(floats, parameter("out", Mode::InOut), span());
    let data = body.push_local(bytes, parameter("data", Mode::Borrow), span());
    let count = body.push_local(int, parameter("count", Mode::Borrow), span());
    body.push_block(end(TerminatorKind::Call {
        callee: Callee::Builtin(Builtin::FromBuffer),
        arguments: vec![
            Argument::Borrow(data.into()),
            Argument::Owned(Operand::Copy(count.into())),
            Argument::Owned(Operand::Constant(Constant::integer(int, 4))),
            Argument::Owned(Operand::Constant(Constant::integer(int, 12))),
            Argument::Owned(Operand::Constant(boolean(&database, true))),
        ],
        destination: out.into(),
        target: BlockId::new(1),
        error: None,
    }));
    body.push_block(end(TerminatorKind::Return));
    let main = r#"
        #include <stdio.h>
        #include <stdint.h>
        #include <string.h>
        typedef struct { double *data; int64_t length, stride; } Floats;
        typedef struct { const uint8_t *data; int64_t length, stride; } Bytes;
        void convert(Floats *, const Bytes *, int64_t);
        int main(void) {
            double numbers[3] = {1.5, -2.25, 1e300};
            uint8_t row[36] = {0}, spread[72] = {0};
            for (int r = 0; r < 3; r++) {
                uint8_t little[8];
                memcpy(little, &numbers[r], 8);
                for (int b = 0; b < 8; b++) row[12 * r + 4 + b] = little[7 - b];
            }
            for (int i = 0; i < 36; i++) spread[2 * i] = row[i];
            Bytes sources[2] = {{row, 36, 1}, {spread, 36, 2}};
            int64_t counts[2] = {-1, 2};
            for (int s = 0; s < 2; s++) {
                Floats read;
                convert(&read, &sources[s], counts[s]);
                printf("%lld:", (long long)read.length);
                for (int i = 0; i < read.length; i++) printf(" %g", read.data[i]);
                printf("\n");
            }
            return 0;
        }
    "#;
    let executable = build("from-buffer-stride", &module_of(&database, &body), main);
    assert_eq!(
        run(&executable, &[]).unwrap(),
        "3: 1.5 -2.25 1e+300\n2: 1.5 -2.25\n"
    );
}
