//! Tests of [`Builtin::Math`](mir::Builtin::Math): every [`MathFunction`] at `f64` and `f32`
//! gives the result of the function it is named after, bit for bit, on arguments that cover each
//! function's ordinary values, its edges and NaN. The runtime's correctly rounded functions are
//! stood in for by the C library's ([`STAND_INS`]): this crate does not depend on the runtime,
//! which tests its own.

use super::{Database, build, end, module, parameter, primitive, run, span};
use mir::{Argument, BlockId, Body, Builtin, Callee, Local, MathFunction, Operand, TerminatorKind};
use std::fmt::Write as _;
use types::{Float, Mode, Primitive, Type};

/// Every function, with the C library function or expression that computes it for `double`
/// arguments `a`, `b` and `c`; `f32` uses the same name with `f` after it.
const FUNCTIONS: &[(MathFunction, &str)] = &[
    (MathFunction::Sqrt, "sqrt"),
    (MathFunction::Cbrt, "cbrt"),
    (MathFunction::Exp, "exp"),
    (MathFunction::Exp2, "exp2"),
    (MathFunction::ExpMinusOne, "expm1"),
    (MathFunction::Log, "log"),
    (MathFunction::Log2, "log2"),
    (MathFunction::Log10, "log10"),
    (MathFunction::LogOnePlus, "log1p"),
    (MathFunction::Sin, "sin"),
    (MathFunction::Cos, "cos"),
    (MathFunction::Tan, "tan"),
    (MathFunction::Asin, "asin"),
    (MathFunction::Acos, "acos"),
    (MathFunction::Atan, "atan"),
    (MathFunction::Atan2, "atan2"),
    (MathFunction::Sinh, "sinh"),
    (MathFunction::Cosh, "cosh"),
    (MathFunction::Tanh, "tanh"),
    (MathFunction::Asinh, "asinh"),
    (MathFunction::Acosh, "acosh"),
    (MathFunction::Atanh, "atanh"),
    (MathFunction::Erf, "erf"),
    (MathFunction::Erfc, "erfc"),
    (MathFunction::Gamma, "tgamma"),
    (MathFunction::LogGamma, "lgamma"),
    (MathFunction::Fabs, "fabs"),
    (MathFunction::Hypot, "hypot"),
    (MathFunction::CopySign, "copysign"),
    (MathFunction::TruncatedRemainder, "fmod"),
    (MathFunction::FusedMultiplyAdd, "fma"),
    (MathFunction::Power, "pow"),
    (MathFunction::Floor, "floor"),
    (MathFunction::Ceil, "ceil"),
    (MathFunction::Truncate, "trunc"),
    (MathFunction::RoundEven, "rint"),
];

/// The functions that the runtime computes, correctly rounded.
const ROUNDED: &[&str] = &[
    "sin", "cos", "tan", "asin", "acos", "atan", "atan2", "sinh", "cosh", "tanh", "exp", "log",
    "log2", "log10", "cbrt", "pow", "hypot",
];

/// The runtime's functions, written in C as calls of the C library's.
const STAND_INS: &str = "\
#define ONE(name) \\
    double baryon_rt_##name##_f64(double x) { return name(x); } \\
    float baryon_rt_##name##_f32(float x) { return name##f(x); }
#define TWO(name) \\
    double baryon_rt_##name##_f64(double x, double y) { return name(x, y); } \\
    float baryon_rt_##name##_f32(float x, float y) { return name##f(x, y); }
ONE(sin) ONE(cos) ONE(tan) ONE(asin) ONE(acos) ONE(atan) ONE(sinh) ONE(cosh) ONE(tanh)
ONE(exp) ONE(log) ONE(log2) ONE(log10) ONE(cbrt) TWO(atan2) TWO(pow) TWO(hypot)
typedef double pair __attribute__((vector_size(16)));
#define EIGHT(name) \\
    void baryon_rt_##name##_f64x8(double *y, pair a, pair b, pair c, pair d, int needed) { \\
        for (int i = 0; i < 2; i++) { \\
            y[i] = name(a[i]); y[2 + i] = name(b[i]); \\
            y[4 + i] = name(c[i]); y[6 + i] = name(d[i]); \\
        } \\
    }
EIGHT(exp) EIGHT(log) EIGHT(log2) EIGHT(log10) EIGHT(sin) EIGHT(cos) EIGHT(asin) EIGHT(atan)
#define EIGHT_OF_TWO(name) \\
    void baryon_rt_##name##_f64x8(double *y, pair a, pair b, pair c, pair d, pair e, pair f, \\
                                  pair g, pair h, int needed) { \\
        for (int i = 0; i < 2; i++) { \\
            y[i] = name(a[i], e[i]); y[2 + i] = name(b[i], f[i]); \\
            y[4 + i] = name(c[i], g[i]); y[6 + i] = name(d[i], h[i]); \\
        } \\
    }
EIGHT_OF_TWO(pow) EIGHT_OF_TWO(atan2) EIGHT_OF_TWO(hypot)
struct both { double sine, cosine; };
struct both baryon_rt_sin_and_cos_f64(double x) { return (struct both){sin(x), cos(x)}; }
void baryon_rt_sin_and_cos_f64x8(struct both *y, pair a, pair b, pair c, pair d, int needed) {
    for (int i = 0; i < 2; i++) {
        y[i] = baryon_rt_sin_and_cos_f64(a[i]); y[2 + i] = baryon_rt_sin_and_cos_f64(b[i]);
        y[4 + i] = baryon_rt_sin_and_cos_f64(c[i]); y[6 + i] = baryon_rt_sin_and_cos_f64(d[i]);
    }
}
";

/// `def f(a: T, …) -> T: return function(a, …)`, with as many parameters as `function` takes.
fn call(ty: Type<'_>, function: MathFunction) -> Body<'_> {
    let mut body = Body::new(ty, span());
    let arguments = ["a", "b", "c"][..function.arity()]
        .iter()
        .map(|name| {
            let local = body.push_local(ty, parameter(name, Mode::Borrow), span());
            Argument::Owned(Operand::Copy(local.into()))
        })
        .collect();
    body.push_block(end(TerminatorKind::Call {
        callee: Callee::Builtin(Builtin::Math(function)),
        arguments,
        destination: Local::RETURN.into(),
        target: BlockId::new(1),
        error: None,
    }));
    body.push_block(end(TerminatorKind::Return));
    body
}

/// The C program that calls each compiled function, `baryon_<name>` and `baryon_<name>f`, on
/// every combination of the test values and prints each one whose bits differ from the C
/// library's. Two NaNs count as equal, since their payloads may differ.
fn main_program() -> String {
    let mut declarations = String::new();
    let mut checks = String::new();
    for &(function, c) in FUNCTIONS {
        let arity = function.arity();
        for (ty, suffix) in [("double", ""), ("float", "f")] {
            let parameters = vec![ty; arity].join(", ");
            let name = format!("baryon_{c}{suffix}");
            let _ = writeln!(declarations, "{ty} {name}({parameters});");
            let arguments = ["x[i]", "x[j]", "x[k]"][..arity].join(", ");
            let library = if c == "lgamma" {
                format!("lgamma{suffix}_r({arguments}, &sign)")
            } else {
                format!("{c}{suffix}({arguments})")
            };
            let mut loops = String::new();
            for index in &["i", "j", "k"][..arity] {
                let _ = write!(loops, "for (int {index} = 0; {index} < N; {index}++) ");
            }
            let _ = write!(
                checks,
                "    {{ {ty} x[N];\n      \
                 for (int n = 0; n < N; n++) x[n] = ({ty})values[n] * one;\n      \
                 {loops}{{ {ty} got = {name}({arguments}), want = {library};\n        \
                 if (!same(got, want)) printf(\"{c}{suffix}: %a gives %a, not %a\\n\", \
                 (double)x[i], (double)got, (double)want); }} }}\n"
            );
        }
    }
    format!(
        "#define _GNU_SOURCE\n#include <math.h>\n#include <stdio.h>\n#include <string.h>\n\
         double lgamma_r(double, int *);\nfloat lgammaf_r(float, int *);\n{STAND_INS}{declarations}\
         static int same(double a, double b) {{ return (isnan(a) && isnan(b)) || \
         memcmp(&a, &b, sizeof a) == 0; }}\n\
         #define N 12\n\
         static const double values[N] = {{0.0, -0.0, 0.5, -0.5, 1.0, -1.0, 2.5, -3.75, 10.0, \
         1e-9, INFINITY, NAN}};\n\
         int main(int count, char **arguments) {{\n    (void)arguments;\n    \
         double one = count; int sign;\n{checks}    puts(\"done\");\n    return 0;\n}}\n"
    )
}

/// Each function at `f64` and `f32` gives the bits of the function of its name on ordinary values,
/// signed zeros, values outside its domain, infinities and NaN, so lowering can rely on a
/// [`MathFunction`] meaning exactly the C function it is named after.
#[test]
fn every_math_function_is_the_one_it_is_named_after() {
    let database = Database::default();
    let mut functions = Vec::new();
    for &(function, c) in FUNCTIONS {
        for (float, suffix) in [(Float::F64, ""), (Float::F32, "f")] {
            let ty = primitive(&database, Primitive::Float(float));
            functions.push((format!("baryon_{c}{suffix}"), call(ty, function)));
        }
    }
    let functions: Vec<(&str, Body<'_>)> = functions
        .iter()
        .map(|(name, body)| (name.as_str(), body.clone()))
        .collect();
    let text = module(&database, &functions);
    let executable = build("math", &text, &main_program());
    assert_eq!(run(&executable, &[]).unwrap(), "done\n");
}

/// No function's module writes an attribute that only newer versions of `clang` read, so
/// clang 15, the oldest `baryon build` takes (decision 0020), accepts it. LLVM reads `memory(...)`
/// from version 16 on, and `readnone` in every version (roadmap 1.9.2115).
#[test]
fn every_math_function_is_text_that_clang_15_reads() {
    let database = Database::default();
    for &(function, c) in FUNCTIONS {
        for float in [Float::F64, Float::F32] {
            let ty = primitive(&database, Primitive::Float(float));
            let text = module(&database, &[("function", call(ty, function))]);
            assert!(!text.contains("memory("), "`{c}` at {float:?}:\n{text}");
        }
    }
}

/// The functions that the runtime rounds correctly are called there, and no other is.
#[test]
fn rounded_functions_are_called_in_the_runtime() {
    let database = Database::default();
    for &(function, c) in FUNCTIONS {
        for (float, suffix) in [(Float::F64, "f64"), (Float::F32, "f32")] {
            let ty = primitive(&database, Primitive::Float(float));
            let text = module(&database, &[("function", call(ty, function))]);
            let symbol = format!("@baryon_rt_{c}_{suffix}(");
            assert_eq!(text.contains(&symbol), ROUNDED.contains(&c), "{text}");
        }
    }
}

/// Outside a loop, the sine and the cosine of one angle come from one function that computes both,
/// and those of two angles from the functions for one. A function that takes only those may be part
/// of a loop of its caller, and has the call with a form for eight (the `eight_lanes` tests).
#[test]
fn a_sine_and_cosine_of_one_angle_are_computed_together() {
    let database = Database::default();
    let ty = primitive(&database, Primitive::Float(Float::F64));
    let text = |cosine_of: &str| {
        let mut body = Body::new(ty, span());
        let a = body.push_local(ty, parameter("a", Mode::Borrow), span());
        let b = body.push_local(ty, parameter("b", Mode::Borrow), span());
        let angle = if cosine_of == "a" { a } else { b };
        for (index, (function, angle)) in [(MathFunction::Sin, a), (MathFunction::Cos, angle)]
            .into_iter()
            .enumerate()
        {
            body.push_block(end(TerminatorKind::Call {
                callee: Callee::Builtin(Builtin::Math(function)),
                arguments: vec![Argument::Owned(Operand::Copy(angle.into()))],
                destination: Local::RETURN.into(),
                target: BlockId::new(index + 1),
                error: None,
            }));
        }
        body.push_block(end(TerminatorKind::Return));
        module(&database, &[("function", body)])
    };
    let calls = |text: &str, symbol: &str| {
        text.matches(&format!("call fp128 @{symbol}(double %"))
            .count()
    };
    assert_eq!(calls(&text("a"), "baryon_sin_and_cos_f64_packed"), 2);
    assert!(!text("b").contains("sin_and_cos"));
}
