//! The operations on `str` that need no runtime call when the text is plain, that is ASCII alone:
//! `len(text)`, `text[i]` and `text[i:j]`, and comparing two texts that differ in their first
//! character.
//!
//! Text is stored as UTF-8, where finding the character at a position means reading every byte
//! before it. In a plain text each character is one byte, so the position is the address. The
//! [`PLAIN`] bit of the length word says which case holds (decision 0022). Each function here
//! writes a test of that bit: one branch does the work in place, and the other makes the
//! runtime call that serves any text.

use crate::Unsupported;
use crate::function::{Function, block_label};
use crate::strings::{COMPARE, LENGTH};
use crate::text::{PLAIN, STATIC, TEXT};
use mir::{Argument, BlockId, Place};

/// Every ASCII character in order. A text of one of them borrows its byte here, so `text[i]`
/// asks for no memory and there is nothing to free.
const ASCII: [u8; 128] = {
    let mut characters = [0; 128];
    let (mut at, mut code) = (0, 0);
    while at < characters.len() {
        characters[at] = code;
        (at, code) = (at + 1, code + 1);
    }
    characters
};

impl<'db> Function<'_, '_, 'db> {
    /// Writes `destination = len(text)`, in characters, and goes to `target`: the byte count of
    /// a plain text, and a count by the runtime of any other.
    pub(crate) fn count_characters(
        &mut self,
        arguments: &[Argument<'db>],
        destination: &Place,
        target: BlockId,
    ) -> Result<(), Unsupported> {
        if let [text] = arguments {
            let (_, length, other) = self.when_plain(text, None)?;
            let (address, _) = self.place(destination)?;
            self.line(&format!("store i64 {length}, ptr {address}"));
            self.line(&format!("br label %{}", block_label(target)));
            self.line_label(&other);
        }
        self.text_builtin(&LENGTH, arguments, destination, target)
    }

    /// Writes the branch of `destination = text[start:start + count]` for a plain text, which
    /// goes to `target`, and leaves the code after it to serve any other text, and a step other
    /// than 1. The positions are checked already. A `count` written as 1, as `text[i]` has,
    /// borrows the character from [`ASCII`]; any other copies the bytes.
    pub(crate) fn take_plain(
        &mut self,
        arguments: &[Argument<'db>],
        destination: &Place,
        target: BlockId,
    ) -> Result<(), Unsupported> {
        let [
            text,
            Argument::Owned(start),
            Argument::Owned(count),
            Argument::Owned(step),
        ] = arguments
        else {
            return Err(Unsupported::new("a `str` position that is not owned"));
        };
        let step = self.value(step)?.0;
        let (bytes, _, other) = self.when_plain(text, Some(&format!("icmp eq i64 {step}, 1")))?;
        let (start, count) = (self.value(start)?.0, self.value(count)?.0);
        let first = self.emit(&format!(
            "getelementptr inbounds i8, ptr {bytes}, i64 {start}"
        ));
        let taken = if count == "1" {
            let code = self.emit(&format!("load i8, ptr {first}"));
            let code = self.emit(&format!("zext i8 {code} to i64"));
            let characters = self.constants.bytes(&ASCII);
            let character = self.emit(&format!(
                "getelementptr inbounds i8, ptr {characters}, i64 {code}"
            ));
            let word = (1 | STATIC | PLAIN).cast_signed();
            let taken = self.emit(&format!("insertvalue {TEXT} poison, ptr {character}, 0"));
            self.emit(&format!("insertvalue {TEXT} {taken}, i64 {word}, 1"))
        } else {
            let copy = self.copied_text(&first, &count);
            let word = self.emit(&format!("extractvalue {TEXT} {copy}, 1"));
            let word = self.emit(&format!("or i64 {word}, {PLAIN}"));
            self.emit(&format!("insertvalue {TEXT} {copy}, i64 {word}, 1"))
        };
        let (address, _) = self.place(destination)?;
        self.line(&format!("store {TEXT} {taken}, ptr {address}"));
        self.line(&format!("br label %{}", block_label(target)));
        self.line_label(&other);
        Ok(())
    }

    /// Writes `destination` as -1, 0 or 1 for the order of two `str`s and goes to `target`. Two
    /// first bytes that differ settle it, since UTF-8 orders as code points do, and so do two
    /// equal ones when each text is that byte alone; the runtime compares the rest.
    pub(crate) fn compare_text(
        &mut self,
        arguments: &[Argument<'db>],
        destination: &Place,
        target: BlockId,
    ) -> Result<(), Unsupported> {
        if let [a, b] = arguments {
            let (a, a_length) = self.text_argument(a)?;
            let (b, b_length) = self.text_argument(b)?;
            let (read, settle, call) = (self.fresh_block(), self.fresh_block(), self.fresh_block());
            let a_holds = self.emit(&format!("icmp ne i64 {a_length}, 0"));
            let b_holds = self.emit(&format!("icmp ne i64 {b_length}, 0"));
            let both = self.emit(&format!("and i1 {a_holds}, {b_holds}"));
            self.line(&format!("br i1 {both}, label %{read}, label %{call}"));
            self.line_label(&read);
            let a = self.emit(&format!("load i8, ptr {a}"));
            let b = self.emit(&format!("load i8, ptr {b}"));
            let differ = self.emit(&format!("icmp ne i8 {a}, {b}"));
            let bytes = self.emit(&format!("or i64 {a_length}, {b_length}"));
            let single = self.emit(&format!("icmp eq i64 {bytes}, 1"));
            let settled = self.emit(&format!("or i1 {differ}, {single}"));
            self.line(&format!("br i1 {settled}, label %{settle}, label %{call}"));
            self.line_label(&settle);
            let less = self.emit(&format!("icmp ult i8 {a}, {b}"));
            let unequal = self.emit(&format!("zext i1 {differ} to i64"));
            let order = self.emit(&format!("select i1 {less}, i64 -1, i64 {unequal}"));
            let (address, _) = self.place(destination)?;
            self.line(&format!("store i64 {order}, ptr {address}"));
            self.line(&format!("br label %{}", block_label(target)));
            self.line_label(&call);
        }
        self.text_builtin(&COMPARE, arguments, destination, target)
    }

    /// Writes the test of whether the `str` that `argument` passes is plain, and `also`, an
    /// instruction that gives an `i1`, holds. Starts the block where both do. Returns the text's
    /// bytes, their count, and the block for every other case, which the caller starts once it
    /// has ended this one.
    fn when_plain(
        &mut self,
        argument: &Argument<'db>,
        also: Option<&str>,
    ) -> Result<(String, String, String), Unsupported> {
        let value = self.text_passed(argument)?;
        let bytes = self.emit(&format!("extractvalue {TEXT} {value}, 0"));
        let word = self.emit(&format!("extractvalue {TEXT} {value}, 1"));
        let length = self.text_length(&word);
        let mark = self.emit(&format!("and i64 {word}, {PLAIN}"));
        let mut plain = self.emit(&format!("icmp ne i64 {mark}, 0"));
        if let Some(also) = also {
            let holds = self.emit(also);
            plain = self.emit(&format!("and i1 {plain}, {holds}"));
        }
        let (here, other) = (self.fresh_block(), self.fresh_block());
        self.line(&format!("br i1 {plain}, label %{here}, label %{other}"));
        self.line_label(&here);
        Ok((bytes, length, other))
    }
}
