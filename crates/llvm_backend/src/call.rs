//! Calls: arguments in their modes, the result stored at the destination, and for a callee that
//! can fail, its error edge.
//!
//! A function that can fail (decision 0005) takes one more parameter, last: a pointer to where
//! it writes its error. It returns `{ T, i1 }`, the value and whether it failed, or only the
//! `i1` when `T` is `None`. The caller passes the address of its error edge's local and
//! branches on the flag; the value is stored at the destination only on success, so a caught
//! error leaves the destination as it was.

use crate::Unsupported;
use crate::function::{Destination, Function, block_label};
use crate::literal::global;
use crate::print::{STDERR, STDOUT};
use crate::strings::CONTAINS;
use crate::ty::Repr;
use mir::{Argument, BlockId, Builtin, Callee, ErrorEdge, Operand, Place, TextMethod};
use types::Type;

impl<'db> Function<'_, '_, 'db> {
    /// Writes a call of `callee` with `arguments`, storing its result at `destination` and going
    /// to `target`; when `error` is present, the callee can fail and a failure goes to the edge's
    /// block with the error in the edge's local.
    pub(crate) fn call(
        &mut self,
        callee: &Callee<'db>,
        arguments: &[Argument<'db>],
        destination: &Place,
        target: BlockId,
        error: Option<&ErrorEdge>,
    ) -> Result<(), Unsupported> {
        let (item, type_arguments) = match callee {
            Callee::Function {
                item,
                type_arguments,
            } => (item, type_arguments),
            Callee::Builtin(builtin) if raises(*builtin) => {
                return self.raising_builtin(*builtin, arguments, destination, target, error);
            }
            Callee::Builtin(builtin) => {
                return self.builtin(*builtin, arguments, destination, target);
            }
            Callee::Value(_) => return Err(Unsupported::new("calls of `Callable` values")),
        };
        let symbol = (self.symbol)(item, type_arguments);
        let (mut written, mut parameters) = self.function_arguments(arguments)?;
        if let Some(edge) = error {
            let (address, _) = self.place(&edge.error.into())?;
            written.push(format!("ptr {address}"));
            parameters.push("ptr".to_owned());
        }
        let (address, ty) = self.destination(destination)?;
        let value = match self.types.repr(ty)? {
            Repr::Empty => None,
            Repr::Value(llvm) => Some(llvm),
        };
        // A large value comes back in a slot of this function's.
        let large = self.types.large(ty).then(|| value.clone()).flatten();
        let slot = large.as_ref().map(|llvm| self.slot(llvm));
        if let Some(slot) = &slot {
            written.insert(0, format!("ptr {slot}"));
            parameters.insert(0, "ptr".to_owned());
        }
        let value = value.filter(|_| slot.is_none());
        let returns = match (&value, error) {
            (None, None) => "void".to_owned(),
            (Some(llvm), None) => llvm.clone(),
            (None, Some(_)) => "i1".to_owned(),
            (Some(llvm), Some(_)) => format!("{{ {llvm}, i1 }}"),
        };
        let call = format!(
            "{} {returns} {}({})",
            call_word(&returns),
            global(&symbol),
            written.join(", ")
        );
        self.declare(
            &symbol,
            &format!(
                "declare {returns} {}({})",
                global(&symbol),
                parameters.join(", ")
            ),
        );
        let target = block_label(target);
        match (value, error) {
            (None, None) => {
                self.line(&call);
                self.store_returned(&address, ty, slot.as_deref())?;
            }
            (Some(llvm), None) => {
                let result = self.emit(&call);
                self.store(&address, (ty, &llvm), &result)?;
            }
            (None, Some(edge)) => {
                let failed = self.emit(&call);
                if slot.is_none() {
                    self.line(&format!(
                        "br i1 {failed}, label %{}, label %{target}",
                        block_label(edge.target)
                    ));
                    return Ok(());
                }
                let succeeded = self.fresh_block();
                self.line(&format!(
                    "br i1 {failed}, label %{}, label %{succeeded}",
                    block_label(edge.target)
                ));
                self.line_label(&succeeded);
                self.store_returned(&address, ty, slot.as_deref())?;
            }
            (Some(llvm), Some(edge)) => {
                let result = self.emit(&call);
                let failed = self.emit(&format!("extractvalue {returns} {result}, 1"));
                let succeeded = self.fresh_block();
                self.line(&format!(
                    "br i1 {failed}, label %{}, label %{succeeded}",
                    block_label(edge.target)
                ));
                self.line_label(&succeeded);
                let value = self.emit(&format!("extractvalue {returns} {result}, 0"));
                self.store(&address, (ty, &llvm), &value)?;
            }
        }
        self.line(&format!("br label %{target}"));
        Ok(())
    }

    /// Stores a large value of type `ty` that a call left in `slot` at `address`. Without a slot
    /// there is nothing to store.
    fn store_returned(
        &mut self,
        address: &Destination,
        ty: Type<'db>,
        slot: Option<&str>,
    ) -> Result<(), Unsupported> {
        let Some(slot) = slot else {
            return Ok(());
        };
        if let Some(value) = self.load(slot, ty)? {
            let llvm = self.types.value(ty)?;
            self.store(address, (ty, &llvm), &value)?;
        }
        Ok(())
    }

    /// Writes a call of `builtin`, one of those that can fail: an operation on a GPU's memory,
    /// a file operation, an array file, a path or directory operation, `subprocess.run`, `input`, or `int(text)` and
    /// `float(text)`. Each is a call of the runtime that raises through `error`, the call's error
    /// edge; a path operation that cannot fail, such as `path.name`, has no edge.
    fn raising_builtin(
        &mut self,
        builtin: Builtin,
        arguments: &[Argument<'db>],
        destination: &Place,
        target: BlockId,
        error: Option<&ErrorEdge>,
    ) -> Result<(), Unsupported> {
        match builtin {
            Builtin::Device(method) => {
                self.device_call(method, arguments, destination, target, error)
            }
            Builtin::File(method) => self.file_call(method, arguments, destination, target, error),
            Builtin::ArrayFile(method) => {
                self.array_file_call(method, arguments, destination, target, error)
            }
            Builtin::Path(method) => self.path_call(method, arguments, destination, target, error),
            Builtin::Run => self.subprocess_run(arguments, destination, target, error),
            Builtin::Input => self.input(arguments, destination, target, error),
            Builtin::Text(TextMethod::Decode) => self.decode(arguments, destination, target, error),
            Builtin::Text(method @ (TextMethod::Index | TextMethod::IndexLast)) => {
                self.text_index(method, arguments, destination, target, error)
            }
            Builtin::Text(method) => {
                self.parse_number(method, arguments, destination, target, error)
            }
            _ => Err(Unsupported::new(builtin.name())),
        }
    }

    /// The arguments of a call of a compiled function, each as LLVM writes it, `double %3`,
    /// and the parameter types they give its declaration. An argument of a type that takes no
    /// bytes is left out of both.
    fn function_arguments(
        &mut self,
        arguments: &[Argument<'db>],
    ) -> Result<(Vec<String>, Vec<String>), Unsupported> {
        let mut written = Vec::new();
        let mut parameters = Vec::new();
        for argument in arguments {
            let (ty, value) = match argument {
                Argument::Borrow(place)
                    if place.projections.is_empty() && self.promoted(place.local.index()) =>
                {
                    let Some((value, ty)) = self.place_value(place)? else {
                        continue;
                    };
                    (self.types.value(ty)?, value)
                }
                Argument::Borrow(place) => {
                    let (address, ty) = self.place(place)?;
                    if self.types.by_value(ty) {
                        let Some(value) = self.load(&address, ty)? else {
                            continue;
                        };
                        (self.types.value(ty)?, value)
                    } else {
                        ("ptr".to_owned(), address)
                    }
                }
                Argument::InOut(place) => {
                    // A parameter of a type that takes no bytes, such as `T | None` with `T`
                    // fixed to `None`, has no slot and no parameter (roadmap 1.9.889).
                    let (address, ty) = self.place(place)?;
                    if matches!(self.types.repr(ty)?, Repr::Empty) {
                        continue;
                    }
                    ("ptr".to_owned(), address)
                }
                Argument::Spread(_) => {
                    return Err(Unsupported::new("a `*args` left by monomorphization"));
                }
                Argument::Owned(operand) => {
                    let Some((value, ty)) = self.operand(operand)? else {
                        continue;
                    };
                    let moved = matches!(operand, Operand::Move(_));
                    match self.large_argument(&value, ty, moved)? {
                        Some(address) => ("ptr".to_owned(), address),
                        None => (self.types.value(ty)?, value),
                    }
                }
            };
            written.push(format!("{ty} {value}"));
            parameters.push(ty);
        }
        Ok((written, parameters))
    }

    /// Writes a call of the built-in function `builtin`, each of which the backend expands in
    /// place or turns into a call of the runtime, rather than a call of a compiled function.
    fn builtin(
        &mut self,
        builtin: Builtin,
        arguments: &[Argument<'db>],
        destination: &Place,
        target: BlockId,
    ) -> Result<(), Unsupported> {
        match builtin {
            Builtin::Print => self.print(STDOUT, arguments, target),
            Builtin::PrintError => self.print(STDERR, arguments, target),
            Builtin::FlushOutput => self.flush_output(arguments, target),
            Builtin::StandardStream => self.standard_stream(arguments, destination, target),
            Builtin::Math(function) => self.math(function, arguments, destination, target),
            Builtin::Append => self.list_append(arguments, target),
            Builtin::Pop => self.list_pop(arguments, destination, target),
            Builtin::Sum => self.sum(arguments, destination, target),
            Builtin::SumAlong => Err(Unsupported::new(
                "a sum along an axis left by array expansion",
            )),
            Builtin::Min | Builtin::Max => Err(Unsupported::new(
                "a smallest or largest element left by array expansion",
            )),
            Builtin::Dot => self.dot(arguments, destination, target),
            Builtin::PairwiseLeaves | Builtin::PairwiseLeafEnd => {
                self.pairwise_leaf(arguments, destination, target)
            }
            Builtin::PairwiseCombine => self.pairwise_combine(arguments, destination, target),
            Builtin::Philox => self.philox(arguments, destination, target),
            Builtin::Uniform => self.uniform(arguments, destination, target),
            Builtin::CarryingProduct => self.carrying_product(arguments, destination, target),
            Builtin::CompareStr => self.compare_text(arguments, destination, target),
            Builtin::ContainsStr => self.text_builtin(&CONTAINS, arguments, destination, target),
            Builtin::LengthStr => self.count_characters(arguments, destination, target),
            Builtin::CharacterStr => self.text_character(arguments, destination, target),
            Builtin::TextArray(step) => self.text_array_step(step, arguments, destination, target),
            Builtin::Text(TextMethod::Append) => self.text_append(arguments, target),
            Builtin::Text(method) => self.text_method(method, arguments, destination, target),
            Builtin::DictFind => self.dict_find(arguments, destination, target),
            Builtin::DictInsert => self.dict_insert(arguments, destination, target),
            Builtin::DictRemove => self.dict_remove(arguments, destination, target),
            Builtin::DictNext => self.dict_next(arguments, destination, target),
            Builtin::SetPop => self.set_pop(arguments, destination, target),
            Builtin::ArgumentCount => self.argument_count(arguments, destination, target),
            Builtin::Argument => self.argument(arguments, destination, target),
            Builtin::EnvironmentGet => self.environment_get(arguments, destination, target),
            Builtin::EnvironmentEntries => self.environment_entries(arguments, destination, target),
            Builtin::Exit => self.system_exit(arguments),
            Builtin::MonotonicClock => self.clock(false, arguments, destination, target),
            Builtin::WallClock => self.clock(true, arguments, destination, target),
            Builtin::LocalOffset => {
                self.number_of_number("baryon_rt_local_offset", arguments, destination, target)
            }
            Builtin::SystemNumber => {
                self.number_of_number("baryon_rt_system_number", arguments, destination, target)
            }
            Builtin::FromLibrary => Err(Unsupported::new("a question about a function's origin")),
            Builtin::Sleep => self.sleep(arguments, target),
            Builtin::Sort => self.list_sort(arguments, target, false),
            Builtin::RoundDigits => self.round_digits(arguments, destination, target),
            Builtin::ReduceLines { reduction, axis } => {
                self.reduce_lines((reduction, axis), arguments, target)
            }
            Builtin::MatrixProduct { blas: true } => self.blas_product(arguments, target),
            Builtin::MatrixProduct { blas: false } => self.matrix_product(arguments, target),
            Builtin::Copy => self.copy_built(arguments, destination, target),
            Builtin::FromBuffer => self.read_buffer(arguments, destination, target),
            Builtin::ToBytes => self.write_bytes(arguments, destination, target),
            Builtin::Warnings(function) => {
                self.warnings_call(function, arguments, destination, target)
            }
            // `Device`, `File`, `ArrayFile`, `Path`, `Run` and `Input` can fail, so `call` sends
            // them to `raising_builtin` with their error edge.
            Builtin::Device(_)
            | Builtin::File(_)
            | Builtin::ArrayFile(_)
            | Builtin::Run
            | Builtin::Input
            | Builtin::Path(_) => Err(Unsupported::new(builtin.name())),
        }
    }
}

/// The LLVM instruction that calls a function whose result has the type `returned`: `notail call`
/// for more than two floats, and `call` for any other.
///
/// On x86-64 LLVM returns two floats in registers and the next two on the x87 stack, which has room
/// for eight and which the caller empties, whether it uses them or not. LLVM drops the results
/// that no caller of a private function uses, and LLVM 18 then turns `return f(x)[0]` into a jump
/// to `f`: nobody takes the floats off the stack, and once it is full every float that passes
/// through it is NaN (issue #3127). `notail` keeps the call a call. An array counts as many.
pub(crate) fn call_word(returned: &str) -> &'static str {
    let floats = returned.matches("double").count() + returned.matches("float").count();
    if floats > 2 || (floats > 0 && returned.contains('[')) {
        "notail call"
    } else {
        "call"
    }
}

/// Whether a call of `builtin` can fail, and so raises through its error edge: an
/// operation on a GPU's memory, a file operation, an array file, a path or directory operation,
/// `subprocess.run`, `input`, `int(text)` and `float(text)`, or `data.decode()`.
fn raises(builtin: Builtin) -> bool {
    matches!(
        builtin,
        Builtin::Device(_)
            | Builtin::File(_)
            | Builtin::ArrayFile(_)
            | Builtin::Path(_)
            | Builtin::Run
            | Builtin::Input
            | Builtin::Text(
                TextMethod::ParseInt
                    | TextMethod::ParseFloat
                    | TextMethod::Decode
                    | TextMethod::Index
                    | TextMethod::IndexLast
            )
    )
}

#[cfg(test)]
mod tests {
    use super::call_word;

    /// Only a result of more than two floats, or of an array of them, is called with `notail`.
    #[test]
    fn results_of_three_floats_are_never_jumps() {
        for returned in [
            "void",
            "i64",
            "double",
            "{ double, i1 }",
            "{ float, float }",
        ] {
            assert_eq!(call_word(returned), "call", "{returned}");
        }
        for returned in [
            "{ double, double, double }",
            "{ { float, float, float, float }, i1 }",
            "{ ptr, [3 x double] }",
        ] {
            assert_eq!(call_word(returned), "notail call", "{returned}");
        }
    }
}
