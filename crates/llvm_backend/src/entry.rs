//! The program's entry point: a C `main` that calls the package's `main` function and turns how
//! it ended into the exit status. A test program's C `main` does the same for the one `@test`
//! function its command-line argument chooses.
//!
//! A `main` that cannot fail returns 0. A `main` that can fail (the reference, "Errors") is
//! passed an error value to write into, like any fallible call; when it fails, the C `main`
//! reads which error it holds and prints it to standard error as `error: ValueError: no such
//! mass`, as Python's report ends, or as `error: ParseError(position=-3)` for an error whose text
//! would leave out a field, then returns 1. Status 1 differs from a panic's 101, so a
//! script can tell a reported failure from a bug. Before any return, the C `main` has the
//! runtime write out a line `print(..., end="")` left unended, since returning from C skips the
//! clean-up that would.

use crate::Unsupported;
use crate::debug::FRAME;
use crate::function::Function;
use crate::literal::global;
use mir::Body;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use types::{Type, TypeKind};

impl<'db> Function<'_, '_, 'db> {
    /// The C `main` that runs the function `symbol`, which raises `errors`, as text, with the
    /// declarations of what it calls.
    pub(crate) fn entry(
        mut self,
        symbol: &str,
        errors: &[Type<'db>],
    ) -> Result<(String, BTreeMap<String, String>), Unsupported> {
        let signature = self.entry_signature("define i32 @main()");
        self.start();
        self.run(symbol, errors, "")?;
        let text = self.finished(&signature);
        Ok((text, self.calls))
    }

    /// The C `main` of a test program, as text, with the declarations of what it calls: it runs
    /// the one test of `tests` whose position its first command-line argument names, counting
    /// from 0, and exits as [`entry`](Self::entry)'s `main` would for that function. Without an
    /// argument, or with one that names no test, it returns 2.
    ///
    /// One test per process keeps a panic, which ends the process, from ending the other tests.
    pub(crate) fn tests(
        mut self,
        tests: &[crate::Test<'_, 'db>],
    ) -> Result<(String, BTreeMap<String, String>), Unsupported> {
        let signature = self.entry_signature("define i32 @main(i32 %count, ptr %arguments)");
        self.start();
        self.declare("atoi", "declare i32 @atoi(ptr)");
        let given = self.emit("icmp sge i32 %count, 2");
        self.line(&format!("br i1 {given}, label %chosen, label %unknown"));
        self.line_label("chosen");
        let slot = self.emit("getelementptr inbounds ptr, ptr %arguments, i64 1");
        let text = self.emit(&format!("load ptr, ptr {slot}"));
        let position = self.emit(&format!("call i32 @atoi(ptr {text})"));
        let cases: Vec<String> = (0..tests.len())
            .map(|test| format!("i32 {test}, label %test{test}"))
            .collect();
        self.line(&format!(
            "switch i32 {position}, label %unknown [{}]",
            cases.join(" ")
        ));
        for (test, (symbol, errors)) in tests.iter().enumerate() {
            self.line_label(&format!("test{test}"));
            self.run(symbol, errors, &format!("test{test}."))?;
        }
        self.line_label("unknown");
        self.exit(2);
        let text = self.finished(&signature);
        Ok((text, self.calls))
    }

    /// Has the runtime report calls that go too deep, before the program runs.
    fn start(&mut self) {
        self.declare(
            "baryon_rt_start",
            "declare void @baryon_rt_start() nounwind",
        );
        self.line("call void @baryon_rt_start()");
    }

    /// The whole C `main` with `signature`, as text: the slots that printing or dropping an
    /// unhandled error asked for, the code, the failure blocks it jumps to, and the printers it
    /// outlined after the function, as [`write_body`](Self::write_body) writes any function's
    /// (roadmap 1.9.1089).
    fn finished(&mut self, signature: &str) -> String {
        self.code.push_str(&self.failures);
        let mut text = format!("{signature} {{\nstart:\n{}{}}}\n", self.slots, self.code);
        for helper in &self.helpers {
            text.push('\n');
            text.push_str(helper);
        }
        text
    }

    /// `signature` with the artificial subprogram of a C `main` added when line tables are on,
    /// which also becomes the location of every instruction written after.
    fn entry_signature(&mut self, signature: &str) -> String {
        match self.constants.entry_subprogram() {
            Some(scope) => {
                self.fixed_location = Some(format!("!DILocation(line: 0, scope: {scope})"));
                format!("{signature} {FRAME} !dbg {scope}")
            }
            None => signature.to_owned(),
        }
    }

    /// Calls the function `symbol`, which raises `errors`, then returns the exit status from the
    /// C `main`: 0, or 1 after reporting the error it raised. `prefix` starts every label and
    /// local name written, so several runs fit in one function.
    fn run(&mut self, symbol: &str, errors: &[Type<'db>], prefix: &str) -> Result<(), Unsupported> {
        let callee = global(symbol);
        // Declared for when the program is split into modules and `symbol` is defined in
        // another one; a module that defines it leaves the declaration out.
        if errors.is_empty() {
            self.declare(symbol, &format!("declare void {callee}()"));
            self.line(&format!("call void {callee}()"));
            self.exit(0);
            return Ok(());
        }
        let none = Type::new(self.types.db, TypeKind::None);
        let fallible = Type::new(
            self.types.db,
            TypeKind::Fallible {
                value: none,
                errors: errors.to_vec(),
            },
        );
        let llvm = self.types.value(fallible)?;
        let error = format!("%{prefix}error");
        let _ = writeln!(self.slots, "  {error} = alloca {llvm}");
        self.declare(symbol, &format!("declare i1 {callee}(ptr)"));
        let failed = self.emit(&format!("call i1 {callee}(ptr {error})"));
        self.line(&format!(
            "br i1 {failed}, label %{prefix}failed, label %{prefix}done"
        ));
        self.line_label(&format!("{prefix}done"));
        self.exit(0);
        self.line_label(&format!("{prefix}failed"));
        self.report_trail();
        let index = self.error_tag(&error, fallible)?;
        let cases: Vec<String> = (1..errors.len())
            .map(|position| format!("i8 {position}, label %{prefix}e{position}"))
            .collect();
        self.line(&format!(
            "switch i8 {index}, label %{prefix}e0 [{}]",
            cases.join(" ")
        ));
        for (position, &ty) in errors.iter().enumerate() {
            self.line_label(&format!("{prefix}e{position}"));
            let position = u32::try_from(position)
                .map_err(|_| Unsupported::new("a function that raises this many errors"))?;
            let (payload, _) = self.error_payload(&error, fallible, position)?;
            self.report(&payload, ty)?;
            // The error is dropped once printed, so it is freed before the program ends
            // (roadmap 1.9.977).
            self.drop_value(&payload, ty)?;
            self.exit(1);
        }
        Ok(())
    }

    /// Prints where the error that ended the program was raised and the calls it left, before the
    /// line that names the error, in a module that traces errors (the `trail` module).
    fn report_trail(&mut self) {
        if self.constants.traces {
            self.declare(
                "baryon_rt_error_trail",
                "declare void @baryon_rt_error_trail() nounwind",
            );
            self.line("call void @baryon_rt_error_trail()");
        }
    }

    /// Returns `status` from the C `main`, after writing out a line `print(..., end="")` left
    /// unended: returning from C ends the process without Rust's clean-up, which would.
    fn exit(&mut self, status: u8) {
        self.declare(
            "baryon_rt_flush",
            "declare void @baryon_rt_flush() nounwind",
        );
        self.line("call void @baryon_rt_flush()");
        self.line(&format!("ret i32 {status}"));
    }

    /// Prints the error of type `ty` at `address` to standard error, as
    /// `error: ValueError: no such mass` and a line end.
    fn report(&mut self, address: &str, ty: Type<'db>) -> Result<(), Unsupported> {
        let value = self
            .load(address, ty)?
            .ok_or_else(|| Unsupported::new("printing an error with no value"))?;
        self.print_report(&value, ty)
    }
}

/// An empty body, which the entry's writer needs to exist but never reads.
pub(crate) fn no_body(db: &dyn database::Db) -> Body<'_> {
    let span = source::Span::new(source::FileId::from_index(0), 0, 0);
    Body::new(Type::new(db, TypeKind::None), span)
}
