//! Reductions along an axis of a large array, each one call of the runtime with the array's
//! lengths and strides. The C program stands in for the runtime.

use super::{Database, build, end, parameter, primitive, run, span};
use mir::{
    Argument, BlockId, Body, Builtin, Callee, Constant, ConstantValue, LineReduction, Local,
    Operand, Place, TerminatorKind,
};
use types::{Float, Mode, Primitive, Type, TypeKind};

/// The C program: a stand-in for the runtime's function that shows its arguments.
const MAIN: &str = r#"
    #include <stdio.h>
    #include <stdint.h>
    typedef struct { double *data; int64_t length[3], stride[3]; } Cube;
    typedef struct { double *data; int64_t length[2], stride[2]; } Matrix;
    void largest(const Cube *, Matrix *);
    void squares(const Cube *, Matrix *);
    void baryon_rt_reduce_lines_f64(const double *data, int32_t rank, const int64_t *lengths,
                                    const int64_t *strides, int32_t axis, int32_t reduction,
                                    double divisor, double *result) {
        printf("%g %d", data[0], rank);
        for (int i = 0; i < rank; i++) {
            printf(" %lldx%lld", (long long)lengths[i], (long long)strides[i]);
        }
        printf(" %d %d %g %g\n", axis, reduction, divisor, result[0]);
    }
    int main(void) {
        double values[1] = { 1.5 }, results[1] = { 2.5 };
        Cube cube = { values, { 4, 5, 6 }, { 60, -6, 2 } };
        Matrix matrix = { results, { 4, 6 }, { 6, 1 } };
        largest(&cube, &matrix);
        squares(&cube, &matrix);
        return 0;
    }
"#;

/// The call passes the array's address, rank, lengths and strides, the axis, the reduction's number,
/// the divisor and the result's address.
#[test]
fn lines_are_reduced_by_the_runtime() {
    let database = Database::default();
    let element = primitive(&database, Primitive::Float(Float::F64));
    let none = Type::new(&database, TypeKind::None);
    let [matrix, cube] = [2, 3].map(|rank| Type::new(&database, TypeKind::Array { element, rank }));
    let reducing = |reduction: LineReduction, axis: u32| {
        let mut body = Body::new(none, span());
        let source = body.push_local(cube, parameter("source", Mode::Borrow), span());
        let result = body.push_local(matrix, parameter("result", Mode::InOut), span());
        let divisor = Operand::Constant(Constant {
            ty: element,
            value: ConstantValue::Float(0.5_f64.to_bits()),
        });
        body.push_block(end(TerminatorKind::Call {
            callee: Callee::Builtin(Builtin::ReduceLines { reduction, axis }),
            arguments: vec![
                Argument::Borrow(Place::from(source)),
                Argument::Owned(divisor),
                Argument::InOut(Place::from(result)),
            ],
            destination: Local::RETURN.into(),
            target: BlockId::new(1),
            error: None,
        }));
        body.push_block(end(TerminatorKind::Return));
        body
    };
    let functions = [
        ("largest", reducing(LineReduction::Max, 1)),
        ("squares", reducing(LineReduction::Squares, 2)),
    ];
    let text = super::module(&database, &functions);
    let executable = build("lines", &text, MAIN);
    let expected = "1.5 3 4x60 5x-6 6x2 1 2 0.5 2.5\n1.5 3 4x60 5x-6 6x2 2 3 0.5 2.5\n";
    assert_eq!(run(&executable, &[]), Ok(expected.to_owned()));
}
