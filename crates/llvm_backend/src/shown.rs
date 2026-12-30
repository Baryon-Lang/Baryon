//! Values a class writes itself (decision 0108): where `print`, `str` or an f-string writes a
//! struct whose class has `__str__` or `__repr__`, however deep inside another value, it calls
//! the method and writes the `str` it returns.
//!
//! The method takes the value by pointer, as any borrowed struct. It may build text of its own,
//! so the text held so far for an f-string is set aside while it runs. A method that shows its
//! own value again would call itself until the stack ran out, so the runtime counts the calls
//! inside one another, and past 1000, Python's limit, the program panics:
//!
//! ```text
//! panic: writing a `Node` as text went more than 1000 values deep; does its `__str__` or `__repr__` show the value itself?
//! ```

use crate::function::Function;
use crate::panic::Failure;
use crate::print::{Form, STDERR};
use crate::text::TEXT;
use crate::{ClassNames, Module, Unsupported};
use types::{Nominal, Type, TypeKind};

/// What a module without [`Module::shown_by`](crate::Module::shown_by) uses: no class has
/// `__str__` or `__repr__`.
pub(crate) fn none(_: &Nominal<'_>, _: bool) -> Option<String> {
    None
}

impl<'a, 'db> Module<'a, 'db> {
    /// Writes a struct whose class has `__str__` or `__repr__` with that method (decision 0108).
    /// `method` gives the symbol of the one that writes a struct: for a value inside another one
    /// when its flag is set, and for one `print` is given otherwise. Without it every struct is
    /// written as its fields. Call it before [`define`](Self::define).
    ///
    /// Cost: one call for each such value written, and the text the method returns.
    ///
    /// ```
    /// # #[salsa::db]
    /// # #[derive(Clone, Default)]
    /// # struct Database { storage: salsa::Storage<Self> }
    /// # #[salsa::db]
    /// # impl salsa::Database for Database {}
    /// # #[salsa::db]
    /// # impl database::Db for Database {
    /// #     fn parse(&self, _: database::File) -> &database::ParsedFile { unreachable!() }
    /// #     fn resolve(&self, _: database::Package, _: database::File) -> &database::Resolution {
    /// #         unreachable!()
    /// #     }
    /// # }
    /// let database = Database::default();
    /// let sources = source::SourceMap::new();
    /// let declared = |_: &types::Nominal<'_>| types::Declared::Struct(Vec::new());
    /// let symbol = |_: &types::Item<'_>, _: &[types::Type<'_>]| String::new();
    /// let names = |_: &types::Nominal<'_>| llvm_backend::ClassNames::default();
    /// let shown_by = |_: &types::Nominal<'_>, _: bool| None;
    /// let mut module =
    ///     llvm_backend::Module::new(&database, &sources, &declared, &names, &symbol);
    /// module.shown_by(&shown_by);
    /// assert!(!module.finish().contains("__repr__"));
    /// ```
    pub fn shown_by(&mut self, method: &'a crate::ShownBy<'a, 'db>) {
        self.types.shown_by = method;
    }
}

impl<'db> Function<'_, '_, 'db> {
    /// Prints the struct `value`, of type `ty`, to `stream` as the `str` the method `symbol` of
    /// its class returns, and frees that text.
    pub(crate) fn print_shown(
        &mut self,
        stream: u8,
        value: &str,
        ty: Type<'db>,
        symbol: &str,
    ) -> Result<(), Unsupported> {
        let text = self.shown_text(value, ty, symbol)?;
        let (bytes, length) = self.text_parts(&text);
        self.print_bytes(stream, &bytes, &length);
        self.free_shown(&text);
        Ok(())
    }

    /// Prints the error `value`, of type `ty`, which nothing caught, to standard error, as the last
    /// line of Python's report names it: `error: ValueError: no such mass`, its class and its
    /// text, or its class alone when the text is empty. An error with fields its text leaves out,
    /// one without a `__str__` that has more than a `message`, is written as inside a list.
    pub(crate) fn print_report(&mut self, value: &str, ty: Type<'db>) -> Result<(), Unsupported> {
        self.print_text(STDERR, b"error: ");
        let TypeKind::Struct(nominal) = ty.kind(self.types.db) else {
            return Err(self.printing(ty));
        };
        let names = (self.types.names)(nominal);
        let written = (self.types.shown_by)(nominal, false);
        let method =
            written.filter(|symbol| (self.types.shown_by)(nominal, true).as_ref() != Some(symbol));
        let text = match (&method, names.message) {
            (Some(symbol), _) => self.shown_text(value, ty, symbol)?,
            (None, Some(position)) if names.members.len() == 1 => {
                self.message_field(value, ty, position)?
            }
            _ => {
                self.print_value(STDERR, value, ty, Form::Repr)?;
                self.print_text(STDERR, b"\n");
                return Ok(());
            }
        };
        self.print_text(STDERR, names.class.as_bytes());
        let (bytes, length) = self.text_parts(&text);
        let empty = self.emit(&format!("icmp eq i64 {length}, 0"));
        let (some, done) = (self.fresh_block(), self.fresh_block());
        self.line(&format!("br i1 {empty}, label %{done}, label %{some}"));
        self.line_label(&some);
        self.print_text(STDERR, b": ");
        self.print_bytes(STDERR, &bytes, &length);
        self.line(&format!("br label %{done}"));
        self.line_label(&done);
        if method.is_some() {
            self.free_shown(&text);
        }
        self.print_text(STDERR, b"\n");
        // The class itself and not one of the program's own of that name, whose fields may hold
        // anything.
        let builtin = nominal.file.source(self.types.db).name() == "<std>/builtins.byn";
        if builtin && names.class == "OSError" {
            self.note_missing_file(value, ty, &names)?;
        }
        Ok(())
    }

    /// Prints, under the report of the built-in `OSError` `value`, of type `ty` with the fields
    /// `names` lists, which folder a missing file was looked for in. The runtime decides whether
    /// there is anything to say.
    fn note_missing_file(
        &mut self,
        value: &str,
        ty: Type<'db>,
        names: &ClassNames<'db>,
    ) -> Result<(), Unsupported> {
        let place = |field: &str| names.members.iter().position(|name| name == field);
        let (Some(errno), Some(filename)) = (place("errno"), place("filename")) else {
            return Ok(());
        };
        let errno = self.message_field(value, ty, errno)?;
        let filename = self.message_field(value, ty, filename)?;
        let (bytes, length) = self.text_parts(&filename);
        self.declare(
            "baryon_rt_print_missing_file",
            "declare void @baryon_rt_print_missing_file(i32, ptr, i64) nounwind",
        );
        self.line(&format!(
            "call void @baryon_rt_print_missing_file(i32 {errno}, ptr {bytes}, i64 {length})"
        ));
        Ok(())
    }

    /// The value of the field at `position` of the struct `value`, of type `ty`, still the
    /// struct's.
    pub(crate) fn message_field(
        &mut self,
        value: &str,
        ty: Type<'db>,
        position: usize,
    ) -> Result<String, Unsupported> {
        let llvm = self.types.value(ty)?;
        Ok(self.emit(&format!("extractvalue {llvm} {value}, {position}")))
    }

    /// Frees `text`, a `str` that [`shown_text`](Self::shown_text) gave.
    fn free_shown(&mut self, text: &str) {
        let held = self.slot(TEXT);
        self.line(&format!("store {TEXT} {text}, ptr {held}"));
        self.free_text(&held);
    }

    /// The `str` the method `symbol` of its class returns for the struct `value`, of type `ty`,
    /// for the caller to free.
    fn shown_text(
        &mut self,
        value: &str,
        ty: Type<'db>,
        symbol: &str,
    ) -> Result<String, Unsupported> {
        let llvm = self.types.value(ty)?;
        let address = self.slot(&llvm);
        self.line(&format!("store {llvm} {value}, ptr {address}"));
        self.declare(
            "baryon_rt_show_begin",
            "declare zeroext i1 @baryon_rt_show_begin() nounwind",
        );
        let shallow = self.emit("call zeroext i1 @baryon_rt_show_begin()");
        let class = match ty.kind(self.types.db) {
            TypeKind::Struct(nominal) => (self.types.names)(nominal).class,
            _ => String::new(),
        };
        let failure = self.failure_block(&Failure::Message(format!(
            "writing a `{class}` as text went more than 1000 values deep; does its `__str__` or \
             `__repr__` show the value itself?"
        )));
        let shown = self.fresh_block();
        self.line(&format!(
            "br i1 {shallow}, label %{shown}, label %{failure}"
        ));
        self.line_label(&shown);
        let callee = crate::literal::global(symbol);
        self.declare(symbol, &format!("declare {TEXT} {callee}(ptr)"));
        let text = self.emit(&format!("call {TEXT} {callee}(ptr {address})"));
        self.declare(
            "baryon_rt_show_end",
            "declare void @baryon_rt_show_end() nounwind",
        );
        self.line("call void @baryon_rt_show_end()");
        Ok(text)
    }
}
