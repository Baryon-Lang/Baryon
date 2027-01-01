//! Mathematical functions: a call of [`Builtin::Math`](mir::Builtin::Math) becomes a call of one
//! of three things, and the result is stored at the destination:
//!
//! - **the runtime's correctly rounded function**, such as `baryon_rt_sin_f64` (the `rounded`
//!   module), for the common functions: the same bits on every platform;
//! - **the LLVM intrinsic**, such as `llvm.sqrt.f64`, where the answer is exact or correctly
//!   rounded already: LLVM turns it into one instruction and folds it on constants;
//! - **the C math library's function**, such as `expm1` or `erff`, for the rest, which the driver
//!   links with `-lm` (decision 0020). Its result can differ in the last bit between platforms, as
//!   `NumPy`'s does.
//!
//! Since none of them can fail, the call needs no error edge and no check. Every operand and the
//! result share one float type, as `mir` requires, except `**` on complex numbers, which calls the
//! runtime (the `complex` module).
//!
//! A [`Builtin::Sum`](mir::Builtin::Sum) of floats calls the runtime's pairwise sum, and a
//! [`Builtin::Dot`](mir::Builtin::Dot) its pairwise dot product. A `Fixed` array is one
//! contiguous run in row-major order, so it passes the address of the first element and the
//! element count to `baryon_rt_sum_f64` or `baryon_rt_dot_f64` and their `f32` forms. An `Array`
//! may be a view, a slice that skips elements or walks backwards, so a sum of one passes its
//! element pointer, rank, lengths and strides to `baryon_rt_sum_strided_f64`, and a dot product
//! with one passes each element pointer and stride to `baryon_rt_dot_strided_f64`. The runtime
//! reduces a contiguous array where it lies and gathers any other first.
//!
//! A [`Builtin::MatrixProduct`](mir::Builtin::MatrixProduct) passes each matrix's element
//! pointer, lengths and strides to the runtime, and in a `--blas` build the address of
//! `cblas_dgemm` or `cblas_sgemm` before them, which the runtime then calls (decision 0040). A
//! vector goes as a matrix of one row on the left and of one column on the right.

use crate::Unsupported;
use crate::function::{Destination, Function, block_label};
use crate::ty::Number;
use mir::{Argument, BlockId, MathFunction, Place};
use types::TypeKind;

impl<'db> Function<'_, '_, 'db> {
    /// Writes `destination = function(arguments…)` and goes to `target`.
    pub(crate) fn math(
        &mut self,
        function: MathFunction,
        arguments: &[Argument<'db>],
        destination: &Place,
        target: BlockId,
    ) -> Result<(), Unsupported> {
        let (destination, ty) = self.destination(destination)?;
        let complex = self.complex_part(ty);
        let (llvm, suffix) = match (self.types.number(ty), complex) {
            (Some(Number::Float(32)), _) => ("float", "f32"),
            (Some(Number::Float(_)), _) => ("double", "f64"),
            (_, Some(_)) => ("", ""),
            _ => return Err(self.types.unsupported(ty)),
        };
        let mut values = Vec::with_capacity(arguments.len());
        for argument in arguments {
            let value = match argument {
                Argument::Owned(operand) => self.value(operand)?.0,
                Argument::Borrow(place) | Argument::InOut(place) | Argument::Spread(place) => {
                    self.place_value(place)?
                        .ok_or_else(|| Unsupported::new("`None` where a value is needed"))?
                        .0
                }
            };
            values.push(value);
        }
        if let Some(part) = complex {
            if function != MathFunction::Power {
                return Err(Unsupported::new(format!(
                    "`{}` of complex numbers",
                    function.name()
                )));
            }
            let Destination::Address(address) = destination else {
                // A complex number is never a register.
                return Err(Unsupported::new("a complex number in a register"));
            };
            return self.complex_power(part, &values, &address, target);
        }
        let values: Vec<String> = values
            .into_iter()
            .map(|value| format!("{llvm} {value}"))
            .collect();
        let result = match routine(function) {
            Routine::Intrinsic(name) if !must_stay(name, suffix) => {
                let intrinsic = format!("llvm.{name}.{suffix}");
                let parameters = vec![llvm; function.arity()].join(", ");
                self.declare(
                    &intrinsic,
                    &format!("declare {llvm} @{intrinsic}({parameters})"),
                );
                self.emit(&format!("call {llvm} @{intrinsic}({})", values.join(", ")))
            }
            // A call that must stay is one of the C function, since the loop vectorizer drops
            // the attribute of an intrinsic's call (`must_stay`). `readnone` lets LLVM move and
            // merge it as it does the intrinsic: no program reads C's `errno`. LLVM 16 and newer
            // read it as `memory(none)`, a spelling that clang 15, the oldest `baryon build`
            // takes (decision 0020), refuses.
            Routine::Intrinsic(name) => {
                let symbol = library_symbol(name, suffix);
                let parameters = vec![llvm; function.arity()].join(", ");
                self.declare(
                    &symbol,
                    &format!("declare {llvm} @{symbol}({parameters}) nounwind willreturn readnone"),
                );
                self.emit(&format!(
                    "call {llvm} @{symbol}({}) nobuiltin",
                    values.join(", ")
                ))
            }
            Routine::Rounded(name) => self.rounded(name, suffix, llvm, arguments, &values),
            Routine::Library(name) => {
                let symbol = library_symbol(name, suffix);
                let parameters = vec![llvm; function.arity()].join(", ");
                self.declare(
                    &symbol,
                    &format!("declare {llvm} @{symbol}({parameters}) nounwind"),
                );
                let attribute = if must_stay(name, suffix) {
                    " nobuiltin"
                } else {
                    ""
                };
                self.emit(&format!(
                    "call {llvm} @{symbol}({}){attribute}",
                    values.join(", ")
                ))
            }
            Routine::LogGamma => {
                // `lgamma_r` writes the sign of gamma through its pointer instead of into C's
                // global `signgam`, so calls in parallel loops never race.
                let symbol = library_symbol("lgamma", suffix) + "_r";
                self.declare(
                    &symbol,
                    &format!("declare {llvm} @{symbol}({llvm}, ptr) nounwind"),
                );
                let sign = self.slot("i32");
                self.emit(&format!(
                    "call {llvm} @{symbol}({}, ptr {sign})",
                    values.join(", ")
                ))
            }
        };
        self.store(&destination, (ty, llvm), &result)?;
        self.line(&format!("br label %{}", block_label(target)));
        Ok(())
    }

    /// Writes `destination = array.sum()` for an `Array` or `Fixed` array of floats, through
    /// the runtime's pairwise sum, and goes to `target`.
    pub(crate) fn sum(
        &mut self,
        arguments: &[Argument<'db>],
        destination: &Place,
        target: BlockId,
    ) -> Result<(), Unsupported> {
        let [Argument::Borrow(array)] = arguments else {
            return Err(Unsupported::new(
                "`sum` with arguments other than one borrowed array",
            ));
        };
        self.reduction("sum", &[array], destination, target)
    }

    /// Writes `destination = left.dot(right)` for two rank-1 arrays of floats of the same
    /// length, through the runtime's pairwise dot product, and goes to `target`. Lowering has
    /// checked the lengths, so the count is the first array's.
    pub(crate) fn dot(
        &mut self,
        arguments: &[Argument<'db>],
        destination: &Place,
        target: BlockId,
    ) -> Result<(), Unsupported> {
        let [Argument::Borrow(left), Argument::Borrow(right)] = arguments else {
            return Err(Unsupported::new(
                "`dot` with arguments other than two borrowed arrays",
            ));
        };
        self.reduction("dot", &[left, right], destination, target)
    }

    /// Writes `left @ right` of `f32` or `f64` arrays, two matrices or a matrix and a vector, into
    /// `result`, the new array lowering made, by the runtime's `baryon_rt_multiply_matrices_<float>`, and goes to `target`
    /// (roadmap 3.10.15).
    ///
    /// Everything goes by value. An address of a header would let it be read and written
    /// elsewhere, for all LLVM knows, and the loops lowering writes beside this call for small
    /// matrices would then load it again at every step.
    pub(crate) fn matrix_product(
        &mut self,
        arguments: &[Argument<'db>],
        target: BlockId,
    ) -> Result<(), Unsupported> {
        let [
            Argument::Borrow(left),
            Argument::Borrow(right),
            Argument::InOut(result),
        ] = arguments
        else {
            return Err(Unsupported::new(
                "`@` with arguments other than two borrowed matrices and a result",
            ));
        };
        let (_, ty) = self.place(result)?;
        let (element, _) = self.array(ty)?;
        let suffix = match self.types.number(element) {
            Some(Number::Float(32)) => "f32",
            Some(Number::Float(_)) => "f64",
            _ => return Err(self.types.unsupported(element)),
        };
        let mut values = Vec::with_capacity(11);
        let mut lengths = Vec::with_capacity(3);
        for (array, is_left) in [(left, true), (right, false)] {
            let (data, rank) = self.elements(array)?;
            // A vector on the left is a matrix of one row, and on the right one of one column.
            let (strides, sizes) = if rank == 2 {
                (
                    [self.stride(array, 0)?, self.stride(array, 1)?],
                    [self.length(array, 0)?, self.length(array, 1)?],
                )
            } else if is_left {
                let strides = ["0".to_owned(), self.stride(array, 0)?];
                (strides, ["1".to_owned(), self.length(array, 0)?])
            } else {
                let strides = [self.stride(array, 0)?, "0".to_owned()];
                (strides, [self.length(array, 0)?, "1".to_owned()])
            };
            values.push(format!("ptr {data}"));
            values.extend(strides.map(|stride| format!("i64 {stride}")));
            lengths.extend(sizes);
        }
        // The result's rows are contiguous, and so is a vector.
        let (data, rank) = self.elements(result)?;
        let stride = if rank == 2 {
            self.stride(result, 0)?
        } else {
            "1".to_owned()
        };
        values.extend([format!("ptr {data}"), format!("i64 {stride}")]);
        for length in [&lengths[0], &lengths[2], &lengths[3]] {
            values.push(format!("i64 {length}"));
        }
        let function = format!("baryon_rt_multiply_matrices_{suffix}");
        self.declare(
            &function,
            &format!(
                "declare void @{function}(ptr nocapture, i64, i64, ptr nocapture, i64, i64, \
                 ptr nocapture, i64, i64, i64, i64) nounwind"
            ),
        );
        self.line(&format!("call void @{function}({})", values.join(", ")));
        self.line(&format!("br label %{}", block_label(target)));
        Ok(())
    }

    /// The address of the first element of an `Array`, and its rank.
    fn elements(&mut self, array: &Place) -> Result<(String, u32), Unsupported> {
        let (address, ty) = self.place(array)?;
        let (_, rank) = self.array(ty)?;
        Ok((self.emit(&format!("load ptr, ptr {address}")), rank))
    }

    /// Writes `left @ right` of two `f32` or `f64` matrices into `result`, the new array
    /// lowering made, through the system BLAS, and goes to `target` (decision 0040, roadmap
    /// 3.10.2). The call goes to the runtime's `baryon_rt_matrix_product_<float>` with the
    /// address of `cblas_dgemm` or `cblas_sgemm` as its first argument, so this function is
    /// the only place a BLAS symbol is named, and only a program built with `--blas` names it.
    pub(crate) fn blas_product(
        &mut self,
        arguments: &[Argument<'db>],
        target: BlockId,
    ) -> Result<(), Unsupported> {
        let [
            Argument::Borrow(left),
            Argument::Borrow(right),
            Argument::InOut(result),
        ] = arguments
        else {
            return Err(Unsupported::new(
                "`@` through BLAS with arguments other than two borrowed matrices and a result",
            ));
        };
        let (_, ty) = self.place(result)?;
        let (element, _) = self.array(ty)?;
        let (llvm, suffix, gemm) = match self.types.number(element) {
            Some(Number::Float(32)) => ("float", "f32", "cblas_sgemm"),
            Some(Number::Float(_)) => ("double", "f64", "cblas_dgemm"),
            _ => return Err(self.types.unsupported(element)),
        };
        let mut values = vec![format!("ptr @{gemm}")];
        for array in [left, right, result] {
            let Reduced {
                data,
                header: Some((2, lengths, strides)),
                ..
            } = self.reduced(array)?
            else {
                return Err(Unsupported::new(
                    "`@` through BLAS of arrays that are not matrices",
                ));
            };
            values.extend([data, lengths, strides].map(|address| format!("ptr {address}")));
        }
        self.declare(
            gemm,
            &format!(
                "declare void @{gemm}(i32, i32, i32, i32, i32, i32, {llvm}, ptr, i32, ptr, i32, \
                 {llvm}, ptr, i32)"
            ),
        );
        let function = format!("baryon_rt_matrix_product_{suffix}");
        self.declare(
            &function,
            &format!(
                "declare void @{function}({}) nounwind",
                ["ptr"; 10].join(", ")
            ),
        );
        self.line(&format!("call void @{function}({})", values.join(", ")));
        self.line(&format!("br label %{}", block_label(target)));
        Ok(())
    }

    /// Writes `destination` as a call of the runtime's `sum` or `dot`, named `name`, over
    /// `arrays`, and goes to `target`.
    ///
    /// When every operand is a `Fixed` array, each is one contiguous run, so the call is
    /// `baryon_rt_<name>_<float>(data…, count)`. An `Array` may be a view, a slice that skips
    /// elements or walks backwards, so when any operand is one the call goes to the `strided`
    /// form: `sum` passes the element pointer, rank, lengths and strides, and `dot`, of two
    /// rank-1 arrays, passes each element pointer with its stride, then the count.
    fn reduction(
        &mut self,
        name: &str,
        arrays: &[&Place],
        destination: &Place,
        target: BlockId,
    ) -> Result<(), Unsupported> {
        let (address, ty) = self.place(destination)?;
        let (llvm, suffix) = match self.types.number(ty) {
            Some(Number::Float(32)) => ("float", "f32"),
            Some(Number::Float(_)) => ("double", "f64"),
            _ => return Err(self.types.unsupported(ty)),
        };
        let mut operands = Vec::with_capacity(arrays.len());
        for &array in arrays {
            operands.push(self.reduced(array)?);
        }
        let [first, ..] = operands.as_slice() else {
            return Err(Unsupported::new("a reduction of no arrays"));
        };
        let count = first.count.clone();
        let (function, parameters, values) = match (name, &operands[..]) {
            _ if operands.iter().all(|operand| operand.header.is_none()) => {
                let mut values: Vec<String> = operands
                    .iter()
                    .map(|operand| format!("ptr {}", operand.data))
                    .collect();
                values.push(format!("i64 {count}"));
                let parameters = vec!["ptr"; operands.len()].join(", ") + ", i64";
                (format!("baryon_rt_{name}_{suffix}"), parameters, values)
            }
            ("sum", [array]) => {
                let (rank, lengths, strides) = array.header.clone().unwrap_or_default();
                let values = vec![
                    format!("ptr {}", array.data),
                    format!("i32 {rank}"),
                    format!("ptr {lengths}"),
                    format!("ptr {strides}"),
                ];
                let parameters = "ptr, i32, ptr, ptr".to_owned();
                (
                    format!("baryon_rt_sum_strided_{suffix}"),
                    parameters,
                    values,
                )
            }
            ("dot", [left, right]) => {
                let mut values = Vec::with_capacity(5);
                for operand in [left, right] {
                    let stride = match &operand.header {
                        Some((_, _, strides)) => self.emit(&format!("load i64, ptr {strides}")),
                        None => "1".to_owned(),
                    };
                    values.push(format!("ptr {}", operand.data));
                    values.push(format!("i64 {stride}"));
                }
                values.push(format!("i64 {count}"));
                let parameters = "ptr, i64, ptr, i64, i64".to_owned();
                (
                    format!("baryon_rt_dot_strided_{suffix}"),
                    parameters,
                    values,
                )
            }
            _ => return Err(Unsupported::new("this reduction of arrays")),
        };
        self.declare(
            &function,
            &format!("declare {llvm} @{function}({parameters}) nounwind"),
        );
        let result = self.emit(&format!("call {llvm} @{function}({})", values.join(", ")));
        self.line(&format!("store {llvm} {result}, ptr {address}"));
        self.line(&format!("br label %{}", block_label(target)));
        Ok(())
    }

    /// The `Array` or `Fixed` array at `array` as an operand of a reduction: the address of its
    /// first element, its element count, the product of its lengths, and, for an `Array`, which
    /// may be strided, its rank and the addresses of its header's lengths and strides.
    pub(crate) fn reduced(&mut self, array: &Place) -> Result<Reduced, Unsupported> {
        let (array_address, array_type) = self.place(array)?;
        match array_type.kind(self.types.db) {
            TypeKind::Fixed { shape, .. } => Ok(Reduced {
                data: array_address,
                count: shape.elements().to_string(),
                header: None,
            }),
            &TypeKind::Array { rank, .. } => {
                let header = self.types.value(array_type)?;
                let data = self.emit(&format!("load ptr, ptr {array_address}"));
                let [lengths, strides] = [1, 2].map(|part| {
                    self.emit(&format!(
                        "getelementptr inbounds {header}, ptr {array_address}, i32 0, i32 {part}, i32 0"
                    ))
                });
                let mut count = "1".to_owned();
                for dimension in 0..rank {
                    let length = self.length(array, dimension)?;
                    count = self.emit(&format!("mul i64 {count}, {length}"));
                }
                Ok(Reduced {
                    data,
                    count,
                    header: Some((rank, lengths, strides)),
                })
            }
            _ => Err(self.types.unsupported(array_type)),
        }
    }
}

/// An array operand of a reduction, as [`Function::reduced`] reads it.
pub(crate) struct Reduced {
    /// The address of the first element.
    pub(crate) data: String,
    /// The element count, an `i64` value or constant.
    pub(crate) count: String,
    /// For an `Array`: its rank and the addresses of its header's lengths and strides, so the
    /// runtime can walk a view. `None` for a `Fixed` array, always one contiguous run.
    header: Option<(u32, String, String)>,
}

/// How the backend computes a [`MathFunction`].
enum Routine {
    /// An LLVM intrinsic, named without its `llvm.` prefix and type suffix. LLVM folds these on
    /// constants and turns the ones the target has an instruction for, such as `sqrt` and
    /// `floor`, into that instruction.
    Intrinsic(&'static str),
    /// A function of the C math library, named by its `f64` form: `tan`, whose `f32` form is
    /// `tanf`.
    Library(&'static str),
    /// The runtime's correctly rounded function.
    Rounded(&'static str),
    /// `lgamma_r` or `lgammaf_r`, which take a pointer for the sign of gamma.
    LogGamma,
}

/// Whether LLVM computes `function` itself, eight at a time in a loop it vectorizes, with or
/// without a test before it.
pub(crate) fn is_intrinsic(function: MathFunction) -> bool {
    matches!(routine(function), Routine::Intrinsic(_))
}

/// How `function` is computed. Intrinsics cover the functions LLVM 18, the oldest the driver
/// supports, has one for; the C library covers the rest.
fn routine(function: MathFunction) -> Routine {
    match function {
        MathFunction::Sqrt => Routine::Intrinsic("sqrt"),
        MathFunction::Exp => Routine::Rounded("exp"),
        MathFunction::Exp2 => Routine::Intrinsic("exp2"),
        MathFunction::Log => Routine::Rounded("log"),
        MathFunction::Log2 => Routine::Rounded("log2"),
        MathFunction::Log10 => Routine::Rounded("log10"),
        MathFunction::Sin => Routine::Rounded("sin"),
        MathFunction::Cos => Routine::Rounded("cos"),
        MathFunction::Power => Routine::Rounded("pow"),
        MathFunction::Fabs => Routine::Intrinsic("fabs"),
        MathFunction::CopySign => Routine::Intrinsic("copysign"),
        MathFunction::FusedMultiplyAdd => Routine::Intrinsic("fma"),
        MathFunction::Floor => Routine::Intrinsic("floor"),
        MathFunction::Ceil => Routine::Intrinsic("ceil"),
        MathFunction::Truncate => Routine::Intrinsic("trunc"),
        MathFunction::RoundEven => Routine::Intrinsic("roundeven"),
        MathFunction::Cbrt => Routine::Rounded("cbrt"),
        MathFunction::ExpMinusOne => Routine::Library("expm1"),
        MathFunction::LogOnePlus => Routine::Library("log1p"),
        MathFunction::Tan => Routine::Rounded("tan"),
        MathFunction::Asin => Routine::Rounded("asin"),
        MathFunction::Acos => Routine::Rounded("acos"),
        MathFunction::Atan => Routine::Rounded("atan"),
        MathFunction::Atan2 => Routine::Rounded("atan2"),
        MathFunction::Sinh => Routine::Rounded("sinh"),
        MathFunction::Cosh => Routine::Rounded("cosh"),
        MathFunction::Tanh => Routine::Rounded("tanh"),
        MathFunction::Asinh => Routine::Library("asinh"),
        MathFunction::Acosh => Routine::Library("acosh"),
        MathFunction::Atanh => Routine::Library("atanh"),
        MathFunction::Erf => Routine::Library("erf"),
        MathFunction::Erfc => Routine::Library("erfc"),
        MathFunction::Gamma => Routine::Library("tgamma"),
        MathFunction::Hypot => Routine::Rounded("hypot"),
        MathFunction::TruncatedRemainder => Routine::Library("fmod"),
        MathFunction::LogGamma => Routine::LogGamma,
    }
}

/// Whether LLVM must not replace a call of the function `name` at the float type `suffix`.
///
/// `nobuiltin` keeps LLVM from replacing the call. At `-O2` it does so in two ways that change
/// the last digit, where `-O0` calls the C library and both builds must agree (decision 0048):
///
/// - It computes `exp2` of a constant as `pow(2, x)`.
/// - It computes an `f32` function of a constant with the `f64` one, `asinhf(x)` as `asinh(x)`
///   rounded (roadmap 1.9.2048). The functions with one exact or correctly rounded answer, such as
///   `sqrt` and `floor`, are the same either way, and stay one instruction.
///
/// The call must be one of the C function, `exp2` and not `llvm.exp2.f64`. In a loop it
/// vectorizes, LLVM replaces an intrinsic's call with one on several numbers and drops
/// `nobuiltin`, then may rewrite that (roadmap 1.9.2067). The runtime's functions need none of
/// this, since LLVM does not know them.
fn must_stay(name: &str, suffix: &str) -> bool {
    let exact = [
        "sqrt",
        "fabs",
        "copysign",
        "fma",
        "floor",
        "ceil",
        "trunc",
        "roundeven",
        "fmod",
    ]
    .contains(&name);
    name == "exp2" || (suffix == "f32" && !exact)
}

/// The C library's name for `name` at the float type `suffix`: `name` itself for `f64`, and
/// `name` with `f` after it for `f32`, as C names `tanf`.
fn library_symbol(name: &str, suffix: &str) -> String {
    match suffix {
        "f32" => format!("{name}f"),
        _ => name.to_owned(),
    }
}
