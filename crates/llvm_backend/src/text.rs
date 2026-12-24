//! `str` values (decision 0022): a pointer to UTF-8 bytes and a length word, `{ ptr, i64 }`.
//!
//! The low 62 bits of the length word are the byte count. The top bit is set when the value does
//! not own its bytes, as for a literal, whose bytes are a constant in the program: a literal
//! costs nothing at run time, and a drop frees only a string whose bit is clear. The bit below it
//! is set when the text is known to be ASCII alone, which lets [`plain_text`](crate::plain_text)
//! find a character with no search. Every read of a length goes through
//! [`text_length`](Function::text_length), which masks both bits off, so no other code needs to
//! know about them.

use crate::Unsupported;
use crate::function::{Function, block_label};
use crate::late_loops::place_type;
use crate::print::{CAPTURE, Form};
use crate::ty::Number;
use mir::{Argument, BlockId, Piece, Place};
use types::{FormatSpec, Type, TypeKind};

/// The LLVM type of a `str` value.
pub(crate) const TEXT: &str = "{ ptr, i64 }";

/// The LLVM type of the runtime's `FormatSpec`: the fill, six one-byte parts, the width and the
/// precision.
pub(crate) const FORMAT_SPEC: &str = "{ i32, i8, i8, i8, i8, i8, i8, i64, i64 }";

/// The top bit of the length word, set when the bytes are not owned.
pub(crate) const STATIC: u64 = 1 << 63;

/// The bit of the length word below the top one, set when every character is known to be ASCII,
/// one byte each. Clear means not known.
pub(crate) const PLAIN: u64 = 1 << 62;

impl Function<'_, '_, '_> {
    /// The `str` value of the literal `text`, as an LLVM constant of type [`TEXT`]: its bytes,
    /// which are never copied, and its length with the "not owned" bit set, and the "plain" bit
    /// when it is ASCII alone.
    pub(crate) fn text_constant(&mut self, text: &str) -> String {
        let bytes = self.constants.bytes(text.as_bytes());
        let plain = if text.is_ascii() { PLAIN } else { 0 };
        // The length word's bits as LLVM writes an `i64`: signed, since the top bit is set.
        let word = (text.len() as u64 | STATIC | plain).cast_signed();
        format!("{{ ptr {bytes}, i64 {word} }}")
    }

    /// The pointer to the bytes of the `str` value `value`, and their number with the flags
    /// masked off.
    pub(crate) fn text_parts(&mut self, value: &str) -> (String, String) {
        let bytes = self.emit(&format!("extractvalue {TEXT} {value}, 0"));
        let word = self.emit(&format!("extractvalue {TEXT} {value}, 1"));
        (bytes, self.text_length(&word))
    }

    /// The byte count of the length word `word`: its low 62 bits.
    pub(crate) fn text_length(&mut self, word: &str) -> String {
        self.emit(&format!("and i64 {word}, {}", PLAIN - 1))
    }

    /// Frees the bytes of the `str` at `address` when it owns them, that is when the top bit of
    /// its length word is clear; a literal's bytes are left alone.
    pub(crate) fn free_text(&mut self, address: &str) {
        let field = self.emit(&format!(
            "getelementptr inbounds {TEXT}, ptr {address}, i32 0, i32 1"
        ));
        let word = self.emit(&format!("load i64, ptr {field}"));
        // The top bit is the sign bit, so an owned string's word is not negative.
        let owned = self.emit(&format!("icmp sge i64 {word}, 0"));
        let (free, done) = (self.fresh_block(), self.fresh_block());
        self.line(&format!("br i1 {owned}, label %{free}, label %{done}"));
        self.line_label(&free);
        let bytes = self.emit(&format!("load ptr, ptr {address}"));
        let length = self.text_length(&word);
        self.declare(
            "baryon_rt_deallocate",
            "declare void @baryon_rt_deallocate(ptr, i64, i64) nounwind",
        );
        self.line(&format!(
            "call void @baryon_rt_deallocate(ptr {bytes}, i64 {length}, i64 1)"
        ));
        self.line(&format!("br label %{done}"));
        self.line_label(&done);
    }
}

impl<'db> Function<'_, '_, 'db> {
    /// Writes `text += piece` ([`TextMethod::Append`](mir::TextMethod::Append)) and goes to
    /// `target`: the runtime adds the piece to the end of the `str` at the text's address.
    pub(crate) fn text_append(
        &mut self,
        arguments: &[Argument<'db>],
        target: BlockId,
    ) -> Result<(), Unsupported> {
        let [Argument::InOut(text), piece] = arguments else {
            return Err(Unsupported::new("`str +=` with these arguments"));
        };
        let (bytes, length) = self.text_argument(piece)?;
        let (address, _) = self.place(text)?;
        self.declare(
            "baryon_rt_text_append",
            "declare void @baryon_rt_text_append(ptr, ptr, i64) nounwind",
        );
        self.line(&format!(
            "call void @baryon_rt_text_append(ptr {address}, ptr {bytes}, i64 {length})"
        ));
        self.line(&format!("br label %{}", block_label(target)));
        Ok(())
    }

    /// The new, owned `str` that `pieces` build, through the runtime's string builder: one call
    /// per piece, then one that hands the bytes over (the `Format` rvalue). A `str` alone, which is
    /// how `text.copy()` arrives, is copied in one call instead.
    pub(crate) fn format(&mut self, pieces: &[Piece]) -> Result<String, Unsupported> {
        if let [Piece::Value(place, spec)] = pieces
            && *spec == FormatSpec::default()
            // A step `place_type` does not follow, such as a `dict` entry's, may still end at a `str`.
            && place_type(self.types, self.body, place)
                .is_none_or(|ty| matches!(ty.kind(self.types.db), TypeKind::Str))
        {
            let (address, ty) = self.place(place)?;
            if matches!(ty.kind(self.types.db), TypeKind::Str)
                && let Some(value) = self.load(&address, ty)?
            {
                return Ok(self.copy_text(&value));
            }
        }
        self.declare(
            "baryon_rt_text_new",
            "declare ptr @baryon_rt_text_new() nounwind",
        );
        let builder = self.emit("call ptr @baryon_rt_text_new()");
        for piece in pieces {
            match piece {
                Piece::Text(text) => {
                    let bytes = self.constants.bytes(text.as_bytes());
                    self.append(
                        &builder,
                        "str",
                        &format!("ptr {bytes}, i64 {}", text.len()),
                        "null",
                    );
                }
                Piece::Value(place, spec) => {
                    let spec = if *spec == FormatSpec::default() {
                        "null".to_owned()
                    } else {
                        self.constants.format_spec(spec)
                    };
                    self.append_value(&builder, place, &spec)?;
                }
                Piece::Formatted(place, spec) => {
                    let spec = self.made_spec(place, spec)?;
                    self.append_value(&builder, place, &spec)?;
                }
                Piece::Repr(place) => self.append_repr(&builder, place)?,
            }
        }
        self.declare(
            "baryon_rt_text_finish",
            &format!("declare {TEXT} @baryon_rt_text_finish(ptr) nounwind"),
        );
        Ok(self.emit(&format!(
            "call {TEXT} @baryon_rt_text_finish(ptr {builder})"
        )))
    }

    /// The address of the parts of the specification at `spec`, for the value at `place`. A `str`
    /// holds the specification's text: the runtime reads and checks it for the value's kind, and
    /// panics here when it does not fit. A tuple holds the parts themselves, laid out as the
    /// runtime's `FilledSpec`: the runtime checks the numbers among them that the program computed.
    fn made_spec(&mut self, place: &Place, spec: &Place) -> Result<String, Unsupported> {
        let (_, ty) = self.place(place)?;
        let number = match ty.kind(self.types.db) {
            TypeKind::Primitive(_) => self.types.number(ty),
            _ => None,
        };
        // The codes of the runtime's `Class`.
        let class = match number {
            Some(Number::Integer { .. }) => 0,
            Some(Number::Float(_)) => 1,
            Some(Number::Bool) => 2,
            None if self.complex_part(ty).is_some() => 3,
            None if matches!(ty.kind(self.types.db), TypeKind::Str) => 4,
            None => return Err(self.specified(ty)),
        };
        let location = self.constants.location(self.span);
        let (address, text) = self.place(spec)?;
        if matches!(text.kind(self.types.db), TypeKind::Tuple(_)) {
            self.declare(
                "baryon_rt_format_filled",
                "declare void @baryon_rt_format_filled(ptr, i8, ptr)",
            );
            self.line(&format!(
                "call void @baryon_rt_format_filled(ptr {address}, i8 {class}, ptr {location})"
            ));
            return Ok(address);
        }
        let text = self.load(&address, text)?.unwrap_or_default();
        let (bytes, length) = self.text_parts(&text);
        let parts = self.slot(FORMAT_SPEC);
        self.declare(
            "baryon_rt_format_spec",
            "declare void @baryon_rt_format_spec(ptr, i64, i8, ptr, ptr)",
        );
        self.line(&format!(
            "call void @baryon_rt_format_spec(ptr {bytes}, i64 {length}, i8 {class}, \
             ptr {parts}, ptr {location})"
        ));
        Ok(parts)
    }

    /// Appends to `builder` the value at `place` as Python's `repr` writes it: as `print` writes
    /// it inside a list, so a `str` is quoted.
    fn append_repr(&mut self, builder: &str, place: &Place) -> Result<(), Unsupported> {
        let (address, ty) = self.place(place)?;
        if !matches!(ty.kind(self.types.db), TypeKind::Primitive(_))
            && let Some(value) = self.load(&address, ty)?
        {
            self.print_value(CAPTURE, &value, ty, Form::Repr)?;
            self.append_captured(builder, "null");
            return Ok(());
        }
        // A number, a `bool` and `None` are written as `print` writes them.
        self.append_value(builder, place, "null")
    }

    /// The error for a format specification on a value of type `ty`, one `print` writes. Python
    /// raises a `TypeError` for most such types when the program runs. The checker refuses the
    /// specification, and on a type parameter's value at the call that makes it such a type
    /// (roadmap 1.7.32, issue #1211), so this stands behind it.
    fn specified(&self, ty: Type<'_>) -> Unsupported {
        let shown = ty.display(self.types.db);
        Unsupported::new(format!(
            "values of type `{shown}` with a format specification in an f-string, where Python \
             raises `TypeError` (roadmap item 1.7.32)"
        ))
    }

    /// A new `str` holding the bytes of the `str` value `value`, as `copy()` makes one. It lasts
    /// however long `value`'s bytes do: it owns a buffer of its own, or is one ASCII character,
    /// which the runtime keeps as a constant.
    pub(crate) fn copy_text(&mut self, value: &str) -> String {
        let (bytes, length) = self.text_parts(value);
        self.copied_text(&bytes, &length)
    }

    /// A new `str` holding a copy of the `length` bytes of UTF-8 at `bytes`.
    pub(crate) fn copied_text(&mut self, bytes: &str, length: &str) -> String {
        self.declare(
            "baryon_rt_text_copy",
            &format!("declare {TEXT} @baryon_rt_text_copy(ptr, i64) nounwind"),
        );
        self.emit(&format!(
            "call {TEXT} @baryon_rt_text_copy(ptr {bytes}, i64 {length})"
        ))
    }

    /// Appends the value at `place` with the specification at `spec`, through the runtime
    /// function for its type: a narrower integer is widened first, as for `print`, and a
    /// complex number passes its two parts.
    fn append_value(
        &mut self,
        builder: &str,
        place: &Place,
        spec: &str,
    ) -> Result<(), Unsupported> {
        let (address, ty) = self.place(place)?;
        let Some(value) = self.load(&address, ty)? else {
            if spec != "null" {
                return Err(self.specified(ty));
            }
            self.print_text(CAPTURE, b"None");
            self.append_captured(builder, spec);
            return Ok(());
        };
        if matches!(ty.kind(self.types.db), TypeKind::Str) {
            let (bytes, length) = self.text_parts(&value);
            self.append(builder, "str", &format!("ptr {bytes}, i64 {length}"), spec);
            return Ok(());
        }
        if let Some(part) = self.complex_part(ty) {
            let (kind, arguments) = self.complex_text(part, &value);
            self.append(builder, kind, &arguments, spec);
            return Ok(());
        }
        let number = match ty.kind(self.types.db) {
            TypeKind::Primitive(_) => self.types.number(ty),
            _ => None,
        };
        let (kind, argument) = match number {
            Some(Number::Bool) => ("bool", format!("i1 zeroext {value}")),
            Some(Number::Float(32)) => ("f32", format!("float {value}")),
            Some(Number::Float(_)) => ("f64", format!("double {value}")),
            Some(Number::Integer { bits, signed }) => {
                let widened = match (bits, signed) {
                    (64, _) => value,
                    (_, true) => self.emit(&format!("sext i{bits} {value} to i64")),
                    (_, false) => self.emit(&format!("zext i{bits} {value} to i64")),
                };
                (if signed { "i64" } else { "u64" }, format!("i64 {widened}"))
            }
            None if spec != "null" => return Err(self.specified(ty)),
            None => {
                self.print_value(CAPTURE, &value, ty, Form::Print)?;
                self.append_captured(builder, spec);
                return Ok(());
            }
        };
        self.append(builder, kind, &argument, spec);
        Ok(())
    }

    /// Appends to `builder`, with the specification at `spec`, the text the code before this
    /// call printed to the runtime's held stream: a value of any other type is printed there
    /// with the calls `print` makes for it, so an f-string writes what `print` writes
    /// (roadmap 1.9.57).
    fn append_captured(&mut self, builder: &str, spec: &str) {
        self.declare(
            "baryon_rt_text_captured",
            "declare void @baryon_rt_text_captured(ptr, ptr) nounwind",
        );
        self.line(&format!(
            "call void @baryon_rt_text_captured(ptr {builder}, ptr {spec})"
        ));
    }

    /// Calls `baryon_rt_text_{kind}` on `builder` with `value`, its typed argument or arguments,
    /// and the specification `spec`.
    fn append(&mut self, builder: &str, kind: &str, value: &str, spec: &str) {
        let parameters = match kind {
            "str" => "ptr, i64",
            "bool" => "i1 zeroext",
            "f32" => "float",
            "f64" => "double",
            "complex64" => "float, float",
            "complex128" => "double, double",
            _ => "i64",
        };
        let function = format!("baryon_rt_text_{kind}");
        self.declare(
            &function,
            &format!("declare void @{function}(ptr, {parameters}, ptr) nounwind"),
        );
        self.line(&format!(
            "call void @{function}(ptr {builder}, {value}, ptr {spec})"
        ));
    }
}
