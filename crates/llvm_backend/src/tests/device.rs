//! Loops and arrays on a device (decision 0093). A C stand-in for the runtime plays the device:
//! it reads the block of arguments the module lays out, and answers as each test asks. What a
//! kernel computes is tested where one runs, in the driver's tests.

use super::{
    Database, assign, build, end, no_names, no_structs, parameter, primitive, run, sources, span,
    symbol_of,
};
use crate::{DeviceCheck, DeviceFailure, DeviceKernel, KernelError, Module};
use mir::{
    Argument, BinaryOperator, BlockId, Body, Builtin, Callee, Check, Constant, ConstantValue,
    DeviceMethod, ErrorEdge, Local, LocalKind, Operand, Reduction, ReductionOperator, Rvalue,
    TerminatorKind,
};
use types::{Float, Integer, Mode, Primitive, Type, TypeKind};

/// `DeviceArray[f64, 1]`.
fn device_array(database: &Database) -> Type<'_> {
    Type::new(
        database,
        TypeKind::DeviceArray {
            element: primitive(database, Primitive::Float(Float::F64)),
            rank: 1,
        },
    )
}

/// `Raises[None, E]`, where the error `E` is a plain `i64` so that C reads it easily.
fn raised(database: &Database) -> Type<'_> {
    Type::new(
        database,
        TypeKind::Fallible {
            value: Type::new(database, TypeKind::None),
            errors: vec![primitive(database, Primitive::Integer(Integer::I64))],
        },
    )
}

/// The constant `value` of type `ty`.
fn constant(ty: Type<'_>, value: ConstantValue) -> Operand<'_> {
    Operand::Constant(Constant { ty, value })
}

/// `def total(d: DeviceArray[f64, 1], n: i64) -> f64`: `sum = 0.5`, then `n` iterations on the
/// device that add into it; `-1.0` when the device fails.
fn total(database: &Database) -> Body<'_> {
    let f64 = primitive(database, Primitive::Float(Float::F64));
    let i64 = primitive(database, Primitive::Integer(Integer::I64));
    let array = device_array(database);
    let mut outlined = Body::new(Type::new(database, TypeKind::None), span());
    outlined.push_local(i64, parameter("i", Mode::Owned), span());
    outlined.push_local(array, parameter("d", Mode::Borrow), span());
    outlined.push_local(f64, parameter("sum", Mode::InOut), span());
    outlined.push_block(end(TerminatorKind::Return));

    let mut body = Body::new(f64, span());
    let d = body.push_local(array, parameter("d", Mode::Borrow), span());
    let n = body.push_local(i64, parameter("n", Mode::Borrow), span());
    let sum = body.push_local(f64, LocalKind::Temporary, span());
    let error = body.push_local(raised(database), LocalKind::Temporary, span());
    body.outlined.push(outlined);
    let entry = body.push_block(end(TerminatorKind::ParallelFor {
        body: 0,
        count: Operand::Copy(n.into()),
        arguments: vec![Argument::Borrow(d.into())],
        reductions: vec![Reduction {
            place: sum.into(),
            operator: ReductionOperator::Add,
        }],
        accumulations: Vec::new(),
        target: BlockId::new(1),
        device: Some(ErrorEdge {
            error,
            target: BlockId::new(2),
        }),
    }));
    body.blocks[entry.index()].statements = vec![assign(
        sum,
        Rvalue::Use(Operand::Constant(Constant::float(f64, 0.5))),
    )];
    for value in [
        Operand::Copy(sum.into()),
        Operand::Constant(Constant::float(f64, -1.0)),
    ] {
        let block = body.push_block(end(TerminatorKind::Return));
        body.blocks[block.index()].statements = vec![assign(Local::RETURN, Rvalue::Use(value))];
    }
    body
}

/// A stand-in for the runtime's kernel runner. It prints what it was given, and answers by the
/// iteration count: 1000 is a device that fails, 2000 a check that fails, and any other count a
/// loop whose sum is 2.25.
const RUNNER: &str = r#"
    #include <stdint.h>
    #include <stdio.h>
    #include <string.h>
    typedef struct { const uint32_t *words; uint64_t length; uint32_t group, reductions; } Kernel;
    typedef struct { uint64_t check; uint64_t values[3]; } Failed;
    typedef struct { void *handle; uint64_t address; int64_t length, stride; } Array;
    uint8_t baryon_rt_gpu_run(const Kernel *kernel, const uint64_t *arguments, uint64_t words,
                              uint64_t count, void *const *handles, uint64_t handle_count,
                              uint64_t *results, Failed *failed, void *error) {
        Array array;
        memcpy(&array, (const char *)arguments + 24, sizeof array);
        printf("%u %u, %llu words, group %u, %u reductions\n", kernel->words[0], kernel->words[1],
               (unsigned long long)kernel->length, kernel->group, kernel->reductions);
        printf("%llu iterations, %llu words, %llu handles, array %llu of %lld\n",
               (unsigned long long)count, (unsigned long long)words,
               (unsigned long long)handle_count, (unsigned long long)array.address,
               (long long)array.length);
        if (handles[0] != array.handle) return 1;
        (void)error;
        if (count == 1000) return 1;
        if (count == 2000) {
            failed->check = 0;
            failed->values[0] = 12;
            failed->values[1] = 10;
            return 2;
        }
        double sum = 2.25;
        memcpy(results, &sum, 8);
        return 0;
    }
    double total(const Array *, int64_t);
    int main(int count, char **arguments) {
        long long n = 0;
        sscanf(arguments[count - 1], "%lld", &n);
        int here = 0;
        Array array = {&here, 4096, 7, 1};
        printf("%g\n", total(&array, n));
        return 0;
    }
"#;

/// A loop on a device lays its arguments out where the kernel reads them, hands the runtime each
/// array's handle, and joins the kernel's result to the variable's value. A device that fails
/// goes to the error edge, a failed check panics with its own values and place, and a loop of no
/// iterations asks nothing of the device.
#[test]
fn a_loop_on_a_device_runs_its_kernel() {
    let database = Database::default();
    let symbol = symbol_of(&database);
    let sources = sources();
    let compile = |_: &Body<'_>, operators: &[ReductionOperator]| {
        assert_eq!(operators, [ReductionOperator::Add]);
        let zero = || {
            constant(
                primitive(&database, Primitive::Bool),
                ConstantValue::Bool(true),
            )
        };
        Ok(DeviceKernel {
            words: vec![7, 8, 9],
            group: 256,
            arguments: vec![Some(24)],
            size: 56,
            tables: Vec::new(),
            checks: vec![DeviceCheck {
                failure: DeviceFailure::Check(Check::IndexInBounds {
                    dimension: 0,
                    index: zero(),
                    length: zero(),
                }),
                span: span(),
            }],
        })
    };
    let mut module = Module::new(&database, &sources, &no_structs, &no_names, &symbol);
    module.kernels(&compile);
    module.define("total", &total(&database), &[]).unwrap();
    let executable = build("device_loop", &module.finish(), RUNNER);
    let given = |count: u64| {
        format!(
            "7 8, 3 words, group 256, 1 reductions\n\
             {count} iterations, 7 words, 1 handles, array 4096 of 7\n"
        )
    };
    assert_eq!(
        run(&executable, &["7"]).unwrap(),
        format!("{}2.75\n", given(7))
    );
    assert_eq!(run(&executable, &["0"]).unwrap(), "0.5\n");
    assert_eq!(
        run(&executable, &["1000"]).unwrap(),
        format!("{}-1\n", given(1000))
    );
    assert_eq!(
        run(&executable, &["2000"]).unwrap_err(),
        format!(
            "{}panic: index 12 is out of range for dimension 0 of length 10\n  \
             --> heat.byn:1:1\n",
            given(2000)
        )
    );
}

/// A loop that the kernel's compiler refuses is refused with its words and its place, and a
/// module that was given no compiler says so.
#[test]
fn a_loop_that_cannot_run_on_a_device_says_why() {
    let database = Database::default();
    let symbol = symbol_of(&database);
    let sources = sources();
    let body = total(&database);
    let mut module = Module::new(&database, &sources, &no_structs, &no_names, &symbol);
    assert_eq!(
        module.define("total", &body, &[]).unwrap_err().to_string(),
        "this build has no compiler for loops on a GPU"
    );
    let compile = |_: &Body<'_>, _: &[ReductionOperator]| {
        Err(KernelError {
            message: "it is too hard".to_owned(),
            span: Some(span()),
        })
    };
    let mut module = Module::new(&database, &sources, &no_structs, &no_names, &symbol);
    module.kernels(&compile);
    let refused = module.define("total", &body, &[]).unwrap_err();
    assert_eq!(refused.to_string(), "it is too hard");
    assert_eq!(refused.span(), Some(span()));
}

/// `gpu.zeros` writes the shape and strides itself and asks the runtime for the memory, with the
/// number of elements, their size and whether they need `f64`; dropping the array frees it.
#[test]
fn zeros_ask_the_runtime_for_memory() {
    let database = Database::default();
    let i64 = primitive(&database, Primitive::Integer(Integer::I64));
    let none = Type::new(&database, TypeKind::None);
    let mut body = Body::new(i64, span());
    let n = body.push_local(i64, parameter("n", Mode::Borrow), span());
    let array = body.push_local(device_array(&database), LocalKind::Temporary, span());
    let error = body.push_local(raised(&database), LocalKind::Temporary, span());
    let length = body.push_local(i64, LocalKind::Temporary, span());
    body.push_block(end(TerminatorKind::Call {
        callee: Callee::Builtin(Builtin::Device(DeviceMethod::Zeros)),
        arguments: vec![
            Argument::Owned(constant(none, ConstantValue::None)),
            Argument::Owned(Operand::Copy(n.into())),
        ],
        destination: array.into(),
        target: BlockId::new(1),
        error: Some(ErrorEdge {
            error,
            target: BlockId::new(2),
        }),
    }));
    let made = body.push_block(end(TerminatorKind::Return));
    body.blocks[made.index()].statements = vec![
        assign(length, Rvalue::Length(array.into(), 0)),
        assign(
            Local::RETURN,
            Rvalue::Binary(
                BinaryOperator::Add,
                Operand::Copy(length.into()),
                constant(i64, ConstantValue::Integer(1)),
            ),
        ),
        mir::Statement {
            kind: mir::StatementKind::Drop(array.into()),
            span: span(),
        },
    ];
    let failed = body.push_block(end(TerminatorKind::Return));
    body.blocks[failed.index()].statements = vec![assign(
        Local::RETURN,
        Rvalue::Use(constant(i64, ConstantValue::Integer(-1))),
    )];
    let text = super::module(&database, &[("made", body)]);
    let main = r#"
        #include <stdbool.h>
        #include <stdint.h>
        #include <stdio.h>
        #include <stdlib.h>
        bool baryon_rt_gpu_allocate(const char *name, uint64_t name_length, int64_t count,
                                    uint64_t size, bool float64, void **out, void *error) {
            (void)error;
            printf("%s %llu: %lld of %llu, f64 %d\n", name ? "named" : "best",
                   (unsigned long long)name_length, (long long)count, (unsigned long long)size,
                   float64);
            out[0] = out;
            out[1] = 0;
            return count == 9;
        }
        void baryon_rt_gpu_free(void *handle) { printf("%s\n", handle ? "freed" : "nothing"); }
        int64_t made(int64_t);
        int main(int count, char **arguments) {
            printf("%lld\n", (long long)made(atoll(arguments[count - 1])));
            return 0;
        }
    "#;
    let executable = build("device_zeros", &text, main);
    assert_eq!(
        run(&executable, &["5"]).unwrap(),
        "best 0: 5 of 8, f64 1\nfreed\n6\n"
    );
    assert_eq!(
        run(&executable, &["9"]).unwrap(),
        "best 0: 9 of 8, f64 1\n-1\n"
    );
    assert_eq!(
        run(&executable, &["-3"]).unwrap_err(),
        "panic: array length is negative\n  --> heat.byn:1:1\n"
    );
}
