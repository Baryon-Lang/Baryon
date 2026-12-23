//! The methods of `str` a [`Builtin::Text`](crate::Builtin::Text) call performs (roadmap
//! 1.13.12): taking characters by position, splitting, stripping, joining, searching, counting,
//! padding, replacing and changing case, each as Python's method of the same name, reading a
//! number from text for `int(text)` and `float(text)`, turning a code point into a character and
//! back for `chr` and `ord`, and turning text into UTF-8 bytes and back for `text.encode()` and
//! `data.decode()` (decision 0064).

/// A method of `str`, called by [`Builtin::Text`](crate::Builtin::Text).
///
/// Every `str` argument is passed `Borrow`, or `Owned` for a literal, and is read, never
/// changed, but for the one [`Append`](Self::Append) adds to. A method that makes text gives a new `str` that owns its bytes (decision 0022), never
/// a view into an argument, so it outlives the text it came from. Positions count characters,
/// code points, as Python's do, so each method that takes or gives one reads the text from its
/// start, in time linear in its length.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, salsa::SalsaValue)]
pub enum TextMethod {
    /// `text += piece`: two arguments, the text passed `InOut` and the piece; the destination
    /// has type `None`. The text keeps its memory when there is room at its end and moves to a
    /// larger block otherwise, so a text built piece by piece costs time in proportion to its
    /// length. Running out of memory panics; the call cannot fail otherwise.
    Append,
    /// `text[i]` and `text[i:j:k]`: four arguments, the `str`, then the position of the first
    /// character taken, the number of characters taken and the step between them, each an `i64`
    /// passed `Owned`; the destination is a `str`. The stage that writes the call checks first
    /// that every position taken lies inside the text, as for a list slice; the call itself
    /// cannot fail.
    Take,
    /// `text.split(separator)`: two arguments, the text and the separator; the destination is a
    /// `list[str]` of the pieces between the separators, in a buffer with room for exactly them.
    /// Two separators next to each other give an empty piece. An empty separator panics with
    /// `empty separator`, Python's `ValueError` message.
    Split,
    /// `text.split()`: one argument; the destination is a `list[str]` of the words that runs of
    /// whitespace separate, with no empty word. The call cannot fail.
    SplitWhitespace,
    /// `text.strip()`, or `text.strip(characters)`: one or two arguments, the text and the
    /// characters to remove, whitespace when there is no second; the destination is a `str`
    /// without them at either end. The call cannot fail.
    Strip,
    /// `text.lstrip()`: as [`Strip`](Self::Strip), at the start only.
    StripStart,
    /// `text.rstrip()`: as [`Strip`](Self::Strip), at the end only.
    StripEnd,
    /// `separator.join(pieces)`: two arguments, the separator `str` and a `list[str]`; the
    /// destination is a `str`. The call cannot fail.
    Join,
    /// `text.startswith(prefix)`: two arguments; the destination is a `bool`. The call cannot
    /// fail.
    StartsWith,
    /// `text.endswith(suffix)`: two arguments; the destination is a `bool`. The call cannot fail.
    EndsWith,
    /// `text.find(needle)`: two arguments; the destination is an `i64`, the character position
    /// of the first occurrence, 0 for the empty string, or -1. The call cannot fail.
    Find,
    /// `text.count(needle, start, end)`: four arguments, the text, the needle and two `i64`s
    /// passed `Owned`, the character positions between which it is counted; the destination is
    /// an `i64`, the number of occurrences that do not overlap. A negative position counts from
    /// the end and one outside the text stops at its end, as in a Python slice, so 0 and the
    /// largest `i64` mean the whole text. An empty needle occurs before every character and at
    /// the end. The call cannot fail.
    Count,
    /// `text.isdigit()`: one argument; the destination is a `bool`, whether the text has a
    /// character and every one is a digit as Unicode defines it, so `"²"` is one and `"½"` is
    /// not. The call cannot fail.
    IsDigit,
    /// `text.splitlines(keepends)`: two arguments, the text and a `bool` passed `Owned`; the
    /// destination is a `list[str]` of the lines, each with its line end when the `bool` is
    /// true. Every line end Python knows separates lines, `"\r\n"` counts as one, and text that
    /// ends with one has no empty last line. The call cannot fail.
    SplitLines,
    /// `text.ljust(width, fill)`: three arguments, the text, an `i64` passed `Owned` and the
    /// text to pad with; the destination is a `str`, the text followed by enough of `fill` to
    /// make it `width` characters long. Panics unless `fill` is one character, where Python
    /// raises `TypeError`.
    PadEnd,
    /// `text.rjust(width, fill)`: as [`PadEnd`](Self::PadEnd), with the padding first.
    PadStart,
    /// `text.center(width, fill)`: as [`PadEnd`](Self::PadEnd), with the padding on both sides.
    /// An odd character goes where Python puts it: before the text when `width` is odd, and
    /// after it when `width` is even.
    Center,
    /// `text.replace(old, new)`: three arguments; the destination is a `str` with every
    /// occurrence of `old` replaced. An empty `old` matches between every two characters and at
    /// both ends, as in Python. The call cannot fail.
    Replace,
    /// `text.lower()`: one argument; the destination is a `str`, by Unicode's full case mapping.
    /// The call cannot fail.
    Lower,
    /// `text.upper()`: one argument; the destination is a `str`, by Unicode's full case mapping,
    /// so `"ß"` becomes `"SS"`. The call cannot fail.
    Upper,
    /// `text.title()`: one argument; the destination is a `str` in which the first letter of
    /// each run of letters is in title case and the others in lower case, by Unicode's full case
    /// mapping. The call cannot fail.
    Title,
    /// `chr(code)`: one argument, an `i64` passed `Owned`; the destination is a `str` of the one
    /// character whose code point it is. Panics when there is none: outside 0 to 0x10ffff, where
    /// Python raises `ValueError`, and for a surrogate, 0xd800 to 0xdfff, which UTF-8 text
    /// cannot hold (decision 0022).
    FromCode,
    /// `ord(character)`: one argument, a `str`; the destination is an `i64`, the code point of
    /// its one character. Panics when it is not one character, where Python raises `TypeError`.
    CodeOf,
    /// `int(text)` (decision 0037): one argument; the destination is an `i64`, the integer the
    /// text writes as Python's `int(text)` reads it, with whitespace around it, a sign, and
    /// ASCII digits with single underscores between them. Text that is not such an integer, or
    /// one outside `i64`'s range, fails: the call has an error edge whose local is a
    /// `Raises[None, ValueError]`, with `ValueError` the class of the standard library's own
    /// source (decision 0038), and a backend writes the failure there as a compiled function that
    /// raises does. The destination is written only on success.
    ParseInt,
    /// `float(text)` (decision 0037): one argument; the destination is an `f64`, the nearest to
    /// the number the text writes as Python's `float(text)` reads it, including `inf`,
    /// `infinity` and `nan` in any case. Text that is not a number fails as
    /// [`ParseInt`](Self::ParseInt) does, with the same error edge.
    ParseFloat,
    /// `text.encode()` (decision 0064): one argument, the text; the destination is an
    /// `Array[u8, 1]` of the text's UTF-8 bytes, a new array of exactly their length. A `str`
    /// is UTF-8 already (decision 0022), so this is one copy. The call cannot fail.
    Encode,
    /// `data.decode()` (decision 0064): one argument, an `Array[u8, 1]` passed `Borrow`; the
    /// destination is a `str` of the same bytes. Bytes that are not UTF-8 fail as
    /// [`ParseInt`](Self::ParseInt) does, with the same error edge, and the `ValueError` carries
    /// Python's message, such as `'utf-8' codec can't decode byte 0xff in position 0: invalid
    /// start byte`. The destination is written only on success.
    Decode,
}

impl TextMethod {
    /// The name the source calls it by.
    ///
    /// ```
    /// assert_eq!(mir::TextMethod::Append.name(), "str +=");
    /// assert_eq!(mir::TextMethod::Take.name(), "str slice");
    /// assert_eq!(mir::TextMethod::SplitWhitespace.name(), "str.split");
    /// assert_eq!(mir::TextMethod::StripEnd.name(), "str.rstrip");
    /// assert_eq!(mir::TextMethod::PadStart.name(), "str.rjust");
    /// assert_eq!(mir::TextMethod::ParseFloat.name(), "float");
    /// assert_eq!(mir::TextMethod::Decode.name(), "Array.decode");
    /// ```
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Append => "str +=",
            Self::Take => "str slice",
            Self::Split | Self::SplitWhitespace => "str.split",
            Self::Strip => "str.strip",
            Self::StripStart => "str.lstrip",
            Self::StripEnd => "str.rstrip",
            Self::Join => "str.join",
            Self::StartsWith => "str.startswith",
            Self::EndsWith => "str.endswith",
            Self::Find => "str.find",
            Self::Count => "str.count",
            Self::IsDigit => "str.isdigit",
            Self::SplitLines => "str.splitlines",
            Self::PadEnd => "str.ljust",
            Self::PadStart => "str.rjust",
            Self::Center => "str.center",
            Self::Replace => "str.replace",
            Self::Lower => "str.lower",
            Self::Upper => "str.upper",
            Self::Title => "str.title",
            Self::FromCode => "chr",
            Self::CodeOf => "ord",
            Self::ParseInt => "int",
            Self::ParseFloat => "float",
            Self::Encode => "str.encode",
            Self::Decode => "Array.decode",
        }
    }
}
