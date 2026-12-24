//! Calls: functions of the program, compiled into the kernel beside the loop's body, and the
//! built-ins a device can compute exactly.

use crate::Unsupported;
use crate::function::{Function, Instance, Written};
use crate::module::Id;
use crate::opcode::{Extended, Opcode};
use crate::routine::Name;
use crate::ty::{Form, Number};
use mir::{Argument, Builtin, Callee, MathFunction, Place};
use types::{Item, Type};

impl<'db> Function<'_, '_, 'db> {
    /// Writes `destination = callee(arguments…)`.
    pub(crate) fn call(
        &mut self,
        callee: &Callee<'db>,
        arguments: &[Argument<'db>],
        destination: &Place,
    ) -> Result<(), Unsupported> {
        match callee {
            Callee::Function {
                item,
                type_arguments,
            } => self.call_function(*item, type_arguments, arguments, destination),
            Callee::Value(_) => Err(Unsupported::new("calling a function held in a variable")),
            Callee::Builtin(Builtin::Math(function)) => {
                self.math(*function, arguments, destination)
            }
            Callee::Builtin(builtin) => Err(Unsupported::new(format!("`{}`", builtin.name()))),
        }
    }

    /// Calls the program's function `item` at `type_arguments`.
    fn call_function(
        &mut self,
        item: Item<'db>,
        type_arguments: &[Type<'db>],
        arguments: &[Argument<'db>],
        destination: &Place,
    ) -> Result<(), Unsupported> {
        let written = self.instance((item, type_arguments.to_vec()))?;
        let mut operands = vec![written.id];
        // The places changed through a copy, with the variable that holds it.
        let mut copies: Vec<(&Place, Id, Type<'db>)> = Vec::new();
        for argument in arguments {
            match argument {
                Argument::Owned(operand) => {
                    if let mir::Operand::Copy(place) | mir::Operand::Move(place) = operand {
                        let ty = self.place_type(place)?;
                        if self.kernel.form(ty)? == Form::Nothing {
                            continue;
                        }
                    } else if let mir::Operand::Constant(constant) = operand
                        && self.kernel.form(constant.ty)? == Form::Nothing
                    {
                        continue;
                    }
                    operands.push(self.operand(operand)?.0);
                }
                Argument::Borrow(place) => operands.extend(self.read(place)?),
                Argument::InOut(place) => {
                    if let Some(variable) = self.whole_variable(place) {
                        operands.push(variable);
                        continue;
                    }
                    let ty = self.place_type(place)?;
                    let Some(value) = self.read(place)? else {
                        continue;
                    };
                    let held = self.kernel.held(ty)?;
                    let copy = self.code.variable(&mut self.kernel.module, held);
                    self.code.act(Opcode::Store, &[copy.word(), value.word()]);
                    operands.push(copy);
                    copies.push((place, copy, ty));
                }
                Argument::Spread(_) => {
                    return Err(Unsupported::new("`*args`"));
                }
            }
        }
        let result = self.emit(Opcode::FunctionCall, written.returns, &operands);
        if written.fails {
            self.stop_if_stopped();
        }
        for (place, copy, ty) in copies {
            let held = self.kernel.held(ty)?;
            let value = self.emit(Opcode::Load, held, &[copy]);
            self.write(place, value)?;
        }
        let ty = self.place_type(destination)?;
        if self.kernel.form(ty)? == Form::Nothing {
            return Ok(());
        }
        self.write(destination, result)
    }

    /// What to call `instance` by, writing it first if this is its first call.
    fn instance(&mut self, instance: Instance<'db>) -> Result<Written, Unsupported> {
        if let Some(&written) = self.kernel.written.get(&instance) {
            return Ok(written);
        }
        if self.kernel.open.contains(&instance) {
            return Err(Unsupported::new("a function that calls itself"));
        }
        let body = (self.kernel.program.function)(instance.0, &instance.1)
            .ok_or_else(|| Unsupported::new("a call of a function with no body"))?;
        self.kernel.open.push(instance.clone());
        let written = self.kernel.function(body)?;
        self.kernel.open.pop();
        self.kernel.written.insert(instance, written);
        Ok(written)
    }

    /// Writes `destination = function(arguments…)` for a function of `math`: with the device's own
    /// instructions where every device computes the exact result, and with the program's function
    /// where Vulkan lets devices disagree, as about `sin`.
    fn math(
        &mut self,
        function: MathFunction,
        arguments: &[Argument<'db>],
        destination: &Place,
    ) -> Result<(), Unsupported> {
        let mut values = Vec::with_capacity(arguments.len());
        for argument in arguments {
            values.push(match argument {
                Argument::Owned(operand) => self.operand(operand)?.0,
                Argument::Borrow(place) | Argument::InOut(place) | Argument::Spread(place) => {
                    let ty = self.place_type(place)?;
                    self.read(place)?.ok_or_else(|| self.kernel.no_type(ty))?
                }
            });
        }
        let ty = self.place_type(destination)?;
        let number = self.kernel.number(ty)?;
        if let (MathFunction::Sqrt, Number::Float(bits)) = (function, number) {
            let root = self.routine(Name::SquareRoot(bits), &values);
            return self.write(destination, root);
        }
        if let (MathFunction::TruncatedRemainder, Number::Float(bits)) = (function, number) {
            let remainder = self.routine(Name::Remainder(bits), &values);
            return self.write(destination, remainder);
        }
        if let (MathFunction::CopySign, Number::Float(bits), [x, y]) =
            (function, number, &values[..])
        {
            let signed = self.copy_sign(bits, *x, *y);
            return self.write(destination, signed);
        }
        if number == Number::Float(64)
            && let Some(item) = (self.kernel.program.math)(function)
        {
            let written = self.instance((item, Vec::new()))?;
            let operands: Vec<Id> = [written.id].into_iter().chain(values).collect();
            let result = self.emit(Opcode::FunctionCall, written.returns, &operands);
            if written.fails {
                self.stop_if_stopped();
            }
            return self.write(destination, result);
        }
        let extended = match (function, number) {
            (MathFunction::Fabs, Number::Float(_)) => Extended::FAbs,
            (MathFunction::Floor, Number::Float(_)) => Extended::Floor,
            (MathFunction::Ceil, Number::Float(_)) => Extended::Ceil,
            (MathFunction::Truncate, Number::Float(_)) => Extended::Trunc,
            (MathFunction::RoundEven, Number::Float(_)) => Extended::RoundEven,
            (_, Number::Float(32)) if (self.kernel.program.math)(function).is_some() => {
                let name = function.name();
                return Err(Unsupported::new(format!("`{name}` of an `f32`")));
            }
            _ => {
                return Err(Unsupported::new(format!("`{}`", function.name())));
            }
        };
        let held = self.kernel.scalar(number);
        let result = self
            .code
            .extended(&mut self.kernel.module, extended, held, &values);
        self.write(destination, result)
    }
}
