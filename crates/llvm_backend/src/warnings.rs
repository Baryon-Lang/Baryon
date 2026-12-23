//! The `warnings` module (decision 0082): each [`WarningsFunction`] is one call of the runtime.
//!
//! | Function | Runtime call |
//! | --- | --- |
//! | [`Warn`](WarningsFunction::Warn) | `baryon_rt_warn(message, length, category, length, location)` |
//! | [`Filter`](WarningsFunction::Filter) | `baryon_rt_warnings_filter(action, length, message, length, category, length, module, length, line, append, location)` |
//! | [`Reset`](WarningsFunction::Reset) | `baryon_rt_warnings_reset()` |
//! | [`Save`](WarningsFunction::Save) | `baryon_rt_warnings_save()`, an `i64` |
//! | [`Restore`](WarningsFunction::Restore) | `baryon_rt_warnings_restore(depth)` |
//! | [`Record`](WarningsFunction::Record) | `baryon_rt_warnings_record()`, an `i64` |
//! | [`Recorded`](WarningsFunction::Recorded) | `baryon_rt_warnings_recorded(log)`, an `i64` |
//! | [`RecordText`](WarningsFunction::RecordText) | `baryon_rt_warnings_record_text(log, position, field, out)` |
//! | [`RecordLine`](WarningsFunction::RecordLine) | `baryon_rt_warnings_record_line(log, position)`, an `i64` |
//! | [`Close`](WarningsFunction::Close) | `baryon_rt_warnings_close(log)` |
//! | [`CallSite`](WarningsFunction::CallSite) | none: the location constant of the call, as an `i64` |
//! | [`WarnAtCaller`](WarningsFunction::WarnAtCaller) | `baryon_rt_warn` with the location the `i64` argument holds |
//! | [`WarnCounted`](WarningsFunction::WarnCounted) | `baryon_rt_warn_counted(before, length, after, length, category, length, location)` |
//! | [`Fail`](WarningsFunction::Fail) | `baryon_rt_warnings_fail`, which panics |
//!
//! The location is the constant for the call's own span, as a panic's is, so a warning names
//! the line of the `warnings.warn` call and the runtime can tell the places apart. A function
//! that warns with `stacklevel=2` takes its caller's location constant as a hidden last `i64`
//! parameter, each call passing its own (decision 0082, rule 2); the constant lives as long as
//! the program, so the number stays a valid address.

use crate::Unsupported;
use crate::function::{Function, block_label};
use mir::{Argument, BlockId, Place, WarningsFunction};

impl<'db> Function<'_, '_, 'db> {
    /// Writes a call of the `warnings` operation `function` with `arguments`, storing a result
    /// at `destination`, and goes to `target`.
    pub(crate) fn warnings_call(
        &mut self,
        function: WarningsFunction,
        arguments: &[Argument<'db>],
        destination: &Place,
        target: BlockId,
    ) -> Result<(), Unsupported> {
        match (function, arguments) {
            (WarningsFunction::CallSite, []) => {
                let location = self.constants.location(self.span);
                let site = self.emit(&format!("ptrtoint ptr {location} to i64"));
                let (address, _) = self.place(destination)?;
                self.line(&format!("store i64 {site}, ptr {address}"));
            }
            (function @ (WarningsFunction::Warn | WarningsFunction::WarnAtCaller), arguments) => {
                self.warn(function, arguments)?;
            }
            (
                WarningsFunction::Filter,
                [
                    action,
                    message,
                    category,
                    module,
                    Argument::Owned(line),
                    Argument::Owned(append),
                ],
            ) => {
                let texts = self.warning_texts([action, message, category, module])?;
                let (line, _) = self.value(line)?;
                let (append, _) = self.value(append)?;
                let location = self.constants.location(self.span);
                self.declare(
                    "baryon_rt_warnings_filter",
                    "declare void @baryon_rt_warnings_filter(ptr, i64, ptr, i64, ptr, i64, ptr, \
                     i64, i64, i1 zeroext, ptr) nounwind",
                );
                self.line(&format!(
                    "call void @baryon_rt_warnings_filter({texts}, i64 {line}, \
                     i1 zeroext {append}, ptr {location})"
                ));
            }
            (WarningsFunction::WarnCounted, [before, after, category]) => {
                let texts = self.warning_texts([before, after, category])?;
                let location = self.constants.location(self.span);
                self.declare(
                    "baryon_rt_warn_counted",
                    "declare void @baryon_rt_warn_counted(ptr, i64, ptr, i64, ptr, i64, ptr) \
                     nounwind",
                );
                self.line(&format!(
                    "call void @baryon_rt_warn_counted({texts}, ptr {location})"
                ));
            }
            (WarningsFunction::Fail, [message]) => {
                let (message, length) = self.text_argument(message)?;
                let location = self.constants.location(self.span);
                self.declare(
                    "baryon_rt_warnings_fail",
                    "declare void @baryon_rt_warnings_fail(ptr, i64, ptr) \
                     nomerge noreturn nounwind",
                );
                self.line(&format!(
                    "call void @baryon_rt_warnings_fail(ptr {message}, i64 {length}, ptr {location})"
                ));
            }
            (WarningsFunction::Reset, []) => {
                self.declare(
                    "baryon_rt_warnings_reset",
                    "declare void @baryon_rt_warnings_reset() nounwind",
                );
                self.line("call void @baryon_rt_warnings_reset()");
            }
            (WarningsFunction::Save, []) => {
                self.declare(
                    "baryon_rt_warnings_save",
                    "declare i64 @baryon_rt_warnings_save() nounwind",
                );
                let depth = self.emit("call i64 @baryon_rt_warnings_save()");
                let (address, _) = self.place(destination)?;
                self.line(&format!("store i64 {depth}, ptr {address}"));
            }
            (
                function @ (WarningsFunction::Restore
                | WarningsFunction::Record
                | WarningsFunction::Recorded
                | WarningsFunction::RecordLine
                | WarningsFunction::Close),
                numbers,
            ) => self.warnings_numbers(function, numbers, destination)?,
            (WarningsFunction::RecordText, numbers) => {
                let numbers = self.numbers(numbers)?;
                let (out, _) = self.place(destination)?;
                self.declare(
                    "baryon_rt_warnings_record_text",
                    "declare void @baryon_rt_warnings_record_text(i64, i64, i64, ptr) nounwind",
                );
                self.line(&format!(
                    "call void @baryon_rt_warnings_record_text({numbers}, ptr {out})"
                ));
            }
            _ => return Err(unexpected(function)),
        }
        self.line(&format!("br label %{}", block_label(target)));
        Ok(())
    }

    /// The runtime arguments of `texts`, a pointer and a length for each.
    fn warning_texts<const COUNT: usize>(
        &mut self,
        texts: [&Argument<'db>; COUNT],
    ) -> Result<String, Unsupported> {
        let mut written = Vec::new();
        for text in texts {
            let (bytes, length) = self.text_argument(text)?;
            written.push(format!("ptr {bytes}, i64 {length}"));
        }
        Ok(written.join(", "))
    }

    /// Writes a call of `baryon_rt_warn` for `warn` (`arguments` are the message and the
    /// category) or `warn` at the caller (a third argument holds the caller's location, as an
    /// `i64` made by a `CallSite`); a plain `warn` names this call's own location.
    fn warn(
        &mut self,
        function: WarningsFunction,
        arguments: &[Argument<'db>],
    ) -> Result<(), Unsupported> {
        let (message, category, caller) = match arguments {
            [message, category] => (message, category, None),
            [message, category, Argument::Owned(caller)] => (message, category, Some(caller)),
            _ => return Err(unexpected(function)),
        };
        let (message, message_length) = self.text_argument(message)?;
        let (category, category_length) = self.text_argument(category)?;
        let location = match caller {
            Some(caller) => {
                let (caller, _) = self.value(caller)?;
                self.emit(&format!("inttoptr i64 {caller} to ptr"))
            }
            None => self.constants.location(self.span),
        };
        self.declare(
            "baryon_rt_warn",
            "declare void @baryon_rt_warn(ptr, i64, ptr, i64, ptr) nounwind",
        );
        self.line(&format!(
            "call void @baryon_rt_warn(ptr {message}, i64 {message_length}, \
             ptr {category}, i64 {category_length}, ptr {location})"
        ));
        Ok(())
    }

    /// Writes a call of one of the `warnings` operations whose arguments are all `i64`s and
    /// whose result is an `i64` or nothing, storing an `i64` result at `destination`.
    fn warnings_numbers(
        &mut self,
        function: WarningsFunction,
        numbers: &[Argument<'db>],
        destination: &Place,
    ) -> Result<(), Unsupported> {
        let (name, parameters, result) = match function {
            WarningsFunction::Restore => ("baryon_rt_warnings_restore", "i64", "void"),
            WarningsFunction::Record => ("baryon_rt_warnings_record", "", "i64"),
            WarningsFunction::Recorded => ("baryon_rt_warnings_recorded", "i64", "i64"),
            WarningsFunction::RecordLine => ("baryon_rt_warnings_record_line", "i64, i64", "i64"),
            _ => ("baryon_rt_warnings_close", "i64", "void"),
        };
        let numbers = self.numbers(numbers)?;
        self.declare(
            name,
            &format!("declare {result} @{name}({parameters}) nounwind"),
        );
        if result == "void" {
            self.line(&format!("call void @{name}({numbers})"));
        } else {
            let value = self.emit(&format!("call i64 @{name}({numbers})"));
            let (address, _) = self.place(destination)?;
            self.line(&format!("store i64 {value}, ptr {address}"));
        }
        Ok(())
    }

    /// The `i64` arguments `numbers` as LLVM's argument list, such as `i64 %3, i64 0`.
    fn numbers(&mut self, numbers: &[Argument<'db>]) -> Result<String, Unsupported> {
        let mut written = Vec::new();
        for number in numbers {
            let Argument::Owned(number) = number else {
                return Err(Unsupported::new("a `warnings` number that is not owned"));
            };
            let (number, _) = self.value(number)?;
            written.push(format!("i64 {number}"));
        }
        Ok(written.join(", "))
    }
}

/// The error for a `warnings` operation whose arguments are not the ones lowering gives it.
fn unexpected(function: WarningsFunction) -> Unsupported {
    Unsupported::new(format!("`{}` with these arguments", function.name()))
}
