//! Conversions between number types, with the range checks the language reference's
//! "Conversions" requires: a narrowing integer conversion, or a float to integer one, that does
//! not keep the value panics.

use crate::Unsupported;
use crate::function::Function;
use crate::late_loops::widens;
use crate::literal::float;
use crate::panic::Failure;
use crate::ty::Number;
use mir::Operand;
use types::Type;

impl<'db> Function<'_, '_, 'db> {
    /// A number converted to the number type `to`, checked as the language reference's
    /// "Conversions" requires: a narrowing integer conversion, or a float to integer one, that
    /// does not keep the value panics, naming the target type.
    pub(crate) fn convert(
        &mut self,
        operand: &Operand<'db>,
        to: Type<'db>,
    ) -> Result<String, Unsupported> {
        let (value, from) = self.value(operand)?;
        if let Some(part) = self.complex_part(to) {
            return self.complex_convert(&value, from, part);
        }
        self.convert_value(&value, from, to)
    }

    /// The bits of the integer or float `operand` as the type `to`, of the same width.
    pub(crate) fn reinterpret(
        &mut self,
        operand: &Operand<'db>,
        to: Type<'db>,
    ) -> Result<String, Unsupported> {
        let (value, from) = self.value(operand)?;
        let (_, source) = self.scalar(from)?;
        let (_, target) = self.scalar(to)?;
        if source == target {
            return Ok(value);
        }
        Ok(self.emit(&format!("bitcast {source} {value} to {target}")))
    }

    /// The number `value` of type `from` converted to the real number type `to`, checked as
    /// [`convert`](Self::convert) says.
    pub(crate) fn convert_value(
        &mut self,
        value: &str,
        from: Type<'db>,
        to: Type<'db>,
    ) -> Result<String, Unsupported> {
        let value = value.to_owned();
        // The checker refuses a complex number converted to a real type, and `T(y)` where a call
        // makes `y` complex and `T` real at that call (roadmap 1.7.32, issue #1211). This stands
        // behind it, so that no such instance gives invalid IR.
        if self.complex_part(from).is_some() {
            return Err(Unsupported::new(format!(
                "converting the complex type `{}` to the real type `{}` in an instance of a \
                 type parameter, where Python raises `TypeError` (roadmap item 1.7.32)",
                from.display(self.types.db),
                to.display(self.types.db)
            )));
        }
        let (source, source_llvm) = self.scalar(from)?;
        let (target, target_llvm) = self.scalar(to)?;
        let instruction = match (source, target) {
            _ if source == target => return Ok(value),
            (Number::Bool, Number::Integer { .. }) => "zext",
            (Number::Bool, Number::Float(_)) => "uitofp",
            (Number::Integer { signed, .. }, Number::Float(_)) => {
                if signed {
                    "sitofp"
                } else {
                    "uitofp"
                }
            }
            (Number::Float(from_bits), Number::Float(to_bits)) => {
                if to_bits > from_bits {
                    "fpext"
                } else {
                    "fptrunc"
                }
            }
            (
                Number::Integer {
                    bits: from_bits,
                    signed: from_signed,
                },
                Number::Integer {
                    bits: to_bits,
                    signed: to_signed,
                },
            ) => {
                if !widens((from_bits, from_signed), (to_bits, to_signed)) {
                    self.check_integer_fits(
                        &value,
                        &source_llvm,
                        from_signed,
                        to_bits,
                        to_signed,
                        to,
                    );
                }
                match to_bits.cmp(&from_bits) {
                    std::cmp::Ordering::Greater => {
                        if from_signed {
                            "sext"
                        } else {
                            "zext"
                        }
                    }
                    std::cmp::Ordering::Less => "trunc",
                    std::cmp::Ordering::Equal => return Ok(value),
                }
            }
            (Number::Float(from_bits), Number::Integer { bits, signed }) => {
                let goes_on =
                    self.check_float_fits(&value, &source_llvm, from_bits, bits, signed, to);
                let instruction = if signed { "fptosi" } else { "fptoui" };
                let whole = format!("{instruction} {source_llvm} {value} to {target_llvm}");
                let whole = self.emit(&whole);
                return Ok(if goes_on {
                    // Of a value that does not fit, LLVM may make anything until it is frozen.
                    self.emit(&format!("freeze {target_llvm} {whole}"))
                } else {
                    whole
                });
            }
            _ => {
                return Err(Unsupported::new(format!(
                    "converting `{}` to `{}`",
                    from.display(self.types.db),
                    to.display(self.types.db)
                )));
            }
        };
        Ok(self.emit(&format!(
            "{instruction} {source_llvm} {value} to {target_llvm}"
        )))
    }

    /// Checks that the integer `value` fits an integer type `bits` wide, signed or not, by
    /// comparing it as an `i128`, which holds every value of every integer type. Returns what
    /// [`check_fits`](Self::check_fits) does.
    fn check_integer_fits(
        &mut self,
        value: &str,
        llvm: &str,
        from_signed: bool,
        bits: u32,
        signed: bool,
        to: Type<'db>,
    ) -> bool {
        let extend = if from_signed { "sext" } else { "zext" };
        let wide = self.emit(&format!("{extend} {llvm} {value} to i128"));
        let (minimum, maximum) = integer_range(bits, signed);
        let above = self.emit(&format!("icmp sge i128 {wide}, {minimum}"));
        let below = self.emit(&format!("icmp sle i128 {wide}, {maximum}"));
        let fits = self.emit(&format!("and i1 {above}, {below}"));
        self.check_fits(&fits, to)
    }

    /// Checks that the float `value`, rounded toward zero, fits an integer type `bits` wide,
    /// signed or not; NaN fails both comparisons. The comparisons are in the value's own type,
    /// where every bound below is exact, so a loop over `f32`s stays in `f32`. Returns what
    /// [`check_fits`](Self::check_fits) does.
    fn check_float_fits(
        &mut self,
        value: &str,
        llvm: &str,
        from_bits: u32,
        bits: u32,
        signed: bool,
        to: Type<'db>,
    ) -> bool {
        let (minimum, maximum) = integer_range(bits, signed);
        let single = from_bits == 32;
        // Above `minimum - 1` truncates to `minimum` or more. Where `minimum - 1` has no exact
        // float, as for `i64` and for an `i32` from an `f32`, nothing lies between it and
        // `minimum` either. For `u64` it is -1, exact, and `-0.5` truncates to 0, so the general
        // test is the right one.
        let exact = !signed || bits < if single { 32 } else { 64 };
        #[expect(
            clippy::cast_precision_loss,
            reason = "each bound used is a power of two, or one below it that is exact"
        )]
        let above = if exact {
            format!(
                "fcmp ogt {llvm} {value}, {}",
                float((minimum - 1) as f64, single)
            )
        } else {
            format!("fcmp oge {llvm} {value}, {}", float(minimum as f64, single))
        };
        let above = self.emit(&above);
        #[expect(
            clippy::cast_precision_loss,
            reason = "maximum + 1 is a power of two, exact in either float type"
        )]
        let limit = float((maximum + 1) as f64, single);
        let below = self.emit(&format!("fcmp olt {llvm} {value}, {limit}"));
        let fits = self.emit(&format!("and i1 {above}, {below}"));
        self.check_fits(&fits, to)
    }

    /// The failure of a conversion to `to` that cannot keep its value.
    pub(crate) fn lost_value(&self, to: Type<'db>) -> Failure {
        Failure::Message(format!(
            "the value does not fit in `{}`",
            to.display(self.types.db)
        ))
    }
}

/// The smallest and largest values of an integer type `bits` wide.
fn integer_range(bits: u32, signed: bool) -> (i128, i128) {
    if signed {
        (-(1_i128 << (bits - 1)), (1_i128 << (bits - 1)) - 1)
    } else {
        (0, (1_i128 << bits) - 1)
    }
}
