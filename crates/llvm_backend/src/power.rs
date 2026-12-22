//! Powers of floats, `x ** y` and `math.pow(x, y)`, with the same bits in every build.
//!
//! At `-O2` LLVM rewrites `llvm.pow` when it can see a constant: a power of 2 as `x * x`, 0.5 as
//! a square root, -1 as `1 / x`, and a base that is a power of 2 as `exp2`. At `-O0` it calls the
//! C library's `pow`, whose last digit can differ from each of those. So a power goes through a
//! helper, written into every module that uses it, that makes the choice itself from the values
//! and forbids LLVM to make another (decision 0048, roadmap 1.9.2045):
//!
//! | Power | Computed as | Why |
//! | --- | --- | --- |
//! | `x ** 2` | `x * x` | Correctly rounded, and one instruction |
//! | `x ** 0.5` | The square root, with `pow`'s answers at -0.0 and -inf | The same |
//! | `x ** -1` | `1 / x` | The same |
//! | `2 ** y` | The C library's `exp2` | As accurate as `pow`, and about four times faster |
//! | Any other | The C library's `pow` | |
//!
//! The helper tests the values, not how they are written, so `x ** 2` and `x ** n` with an `n`
//! that is 2 when the program runs agree too, and so do two builds of which only one can see that
//! `n` is constant. A release build puts the helper in line and drops the tests a constant
//! exponent settles; otherwise they cost a few comparisons beside a call of `pow`.

use crate::function::Function;

impl Function<'_, '_, '_> {
    /// Emits the power whose base and exponent are `values`, each written `<type> <value>`, at
    /// the LLVM type `llvm` whose intrinsics end in `suffix`, `f64` or `f32`, and returns the
    /// result's name.
    pub(crate) fn power(&mut self, values: &[String], (llvm, suffix): (&str, &str)) -> String {
        for (name, parameters) in [("sqrt", 1), ("fabs", 1), ("exp2", 1), ("pow", 2)] {
            let parameters = vec![llvm; parameters].join(", ");
            self.declare(
                &format!("llvm.{name}.{suffix}"),
                &format!("declare {llvm} @llvm.{name}.{suffix}({parameters})"),
            );
        }
        self.declare(
            &format!("llvm.is.constant.{suffix}"),
            &format!("declare i1 @llvm.is.constant.{suffix}({llvm})"),
        );
        let symbol = format!("baryon_power_{suffix}");
        self.declare(&symbol, &helper(&symbol, llvm, suffix));
        self.emit(&format!("call {llvm} @{symbol}({})", values.join(", ")))
    }
}

/// The definition of the helper `symbol`, for the LLVM type `llvm` whose intrinsics end in
/// `suffix`. It is `internal`, so each module of a program that is built in parts has its own.
///
/// `nobuiltin` on a call keeps LLVM from rewriting it, and also from computing it when it
/// compiles. For `exp2` that is needed too, since LLVM folds `exp2` of a constant as `pow`. For
/// `pow` it would be a loss, `10.0 ** 3` called each time it runs, so when both values prove
/// constant (`llvm.is.constant`, which `-O0` answers with false) a plain call is folded, to what
/// the C library gives.
fn helper(symbol: &str, llvm: &str, suffix: &str) -> String {
    format!(
        "define internal {llvm} @{symbol}({llvm} %x, {llvm} %y) nounwind {{
start:
  %squared = fcmp oeq {llvm} %y, 2.0
  br i1 %squared, label %square, label %not_square
square:
  %product = fmul {llvm} %x, %x
  ret {llvm} %product
not_square:
  %halved = fcmp oeq {llvm} %y, 0.5
  br i1 %halved, label %root, label %not_root
root:
  %signed = call {llvm} @llvm.sqrt.{suffix}({llvm} %x)
  %positive = call {llvm} @llvm.fabs.{suffix}({llvm} %signed)
  %lowest = fcmp oeq {llvm} %x, 0xFFF0000000000000
  %either = select i1 %lowest, {llvm} 0x7FF0000000000000, {llvm} %positive
  ret {llvm} %either
not_root:
  %inverted = fcmp oeq {llvm} %y, -1.0
  br i1 %inverted, label %reciprocal, label %not_reciprocal
reciprocal:
  %quotient = fdiv {llvm} 1.0, %x
  ret {llvm} %quotient
not_reciprocal:
  %binary = fcmp oeq {llvm} %x, 2.0
  br i1 %binary, label %exponential, label %general
exponential:
  %scaled = call {llvm} @llvm.exp2.{suffix}({llvm} %y) nobuiltin
  ret {llvm} %scaled
general:
  %known_base = call i1 @llvm.is.constant.{suffix}({llvm} %x)
  %known_exponent = call i1 @llvm.is.constant.{suffix}({llvm} %y)
  %known = and i1 %known_base, %known_exponent
  br i1 %known, label %constant, label %variable
constant:
  %folded = call {llvm} @llvm.pow.{suffix}({llvm} %x, {llvm} %y)
  ret {llvm} %folded
variable:
  %power = call {llvm} @llvm.pow.{suffix}({llvm} %x, {llvm} %y) nobuiltin
  ret {llvm} %power
}}"
    )
}
