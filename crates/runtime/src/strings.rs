//! The text processing behind `str`'s methods (roadmap 1.13.12): taking characters by position,
//! splitting, stripping, joining, searching, counting, padding, replacing and changing case, each
//! as Python's `str` method of the same name does it.
//!
//! These functions are safe Rust over `&str`. The exported functions in `abi::string_methods`,
//! `abi::string_words`, `abi::string_searches` and `abi::string_lists` turn compiled code's
//! pointers into `&str`s, call these, and hand the results back as owned text. Positions are
//! counted in characters, code points, as Python counts them, never in bytes, so each function
//! that takes or gives a position reads the text from its start: the cost is linear in the
//! length.

mod characters;
mod digits;
mod pieces;
mod title;

pub(crate) use characters::{Kind, is_kind};
pub(crate) use pieces::{Origin, partition, split_at_most, split_whitespace_at_most};
pub(crate) use title::{capitalize, swap_case};

/// `text.title()`: see [`title::title`].
pub(crate) fn title(text: &str) -> String {
    title::title(text)
}

/// Whether `text` has a character and every one is a digit, as Python's `text.isdigit()`.
pub(crate) fn is_digits(text: &str) -> bool {
    !text.is_empty() && text.chars().all(digits::is_digit)
}

/// Whether `character` is whitespace as Python's `str.isspace`, `str.split()` and `str.strip()`
/// see it: Unicode's `White_Space` characters, which Rust's [`char::is_whitespace`] tests, and
/// the four ASCII separators `\x1c` to `\x1f`, which Python counts too.
pub(crate) fn is_python_whitespace(character: char) -> bool {
    character.is_whitespace() || ('\x1c'..='\x1f').contains(&character)
}

/// The characters of `text` at `start`, `start + step`, `start + 2 * step` and so on, `count` of
/// them, as one new string: Python's `text[i]` when `count` is 1, and a slice `text[i:j:k]`
/// otherwise. Positions are character positions. The caller has checked that every position
/// lies inside the text; one that does not is skipped, never read.
///
/// A step of 1 copies one run of bytes; any other step collects the characters first, so it
/// costs one pass and one array of the text's characters.
pub(crate) fn take(text: &str, start: i64, count: i64, step: i64) -> String {
    let (Ok(start), Ok(count)) = (usize::try_from(start), usize::try_from(count)) else {
        return String::new();
    };
    // In ASCII text each character is the byte at its position, so nothing before it is read.
    let plain = text.is_ascii();
    if step == 1 {
        if plain {
            let end = start.saturating_add(count).min(text.len());
            return text.get(start..end).unwrap_or_default().to_owned();
        }
        return text.chars().skip(start).take(count).collect();
    }
    let Ok(start) = i64::try_from(start) else {
        return String::new();
    };
    let positions = (0..count).filter_map(|taken| {
        let position = i64::try_from(taken)
            .ok()?
            .checked_mul(step)?
            .checked_add(start)?;
        usize::try_from(position).ok()
    });
    if plain {
        let bytes = text.as_bytes();
        let taken = positions.filter_map(|position| bytes.get(position).copied());
        return taken.map(char::from).collect();
    }
    let characters: Vec<char> = text.chars().collect();
    positions
        .filter_map(|position| characters.get(position).copied())
        .collect()
}

/// The pieces of `text` between each occurrence of `separator`, as Python's
/// `text.split(separator)`: two separators next to each other give an empty piece, and the empty
/// text gives one empty piece. `separator` is not empty; the caller panics first, where Python
/// raises `ValueError: empty separator`.
///
/// Another single character, `"–"`, is searched for as a character, in between a fifth and nine
/// tenths of the time of the search for a text.
pub(crate) fn split<'a>(text: &'a str, separator: &str) -> Vec<&'a str> {
    // One ASCII character, the commonest separator, is looked for as a byte: the search for a
    // longer one prepares itself first, which costs more than splitting a short line.
    if let &[byte] = separator.as_bytes() {
        let count = text.bytes().filter(|&other| other == byte).count();
        let mut pieces = Vec::with_capacity(count + 1);
        pieces.extend(text.split(char::from(byte)));
        return pieces;
    }
    let mut characters = separator.chars();
    match (characters.next(), characters.next()) {
        (Some(character), None) => text.split(character).collect(),
        _ => text.split(separator).collect(),
    }
}

/// The words of `text`, as Python's `text.split()` with no separator: runs of whitespace
/// ([`is_python_whitespace`]) separate them, and whitespace at either end gives no empty word, so
/// text that is only whitespace has no words.
pub(crate) fn split_whitespace(text: &str) -> Vec<&str> {
    if text.is_ascii() {
        return ascii_words(text);
    }
    text.split(is_python_whitespace)
        .filter(|word| !word.is_empty())
        .collect()
}

/// The words of `text`, all ASCII, as [`split_whitespace`] gives them, read a byte at a time.
fn ascii_words(text: &str) -> Vec<&str> {
    // Room for words of five letters, so a long text seldom moves the list.
    let mut words = Vec::with_capacity(text.len() / 6 + 1);
    let mut start = 0;
    for (at, byte) in text.bytes().enumerate() {
        // Most characters are above a space, so one comparison passes over them.
        if byte <= b' ' && matches!(byte, b'\t'..=b'\r' | b'\x1c'..=b' ') {
            if start < at {
                words.push(&text[start..at]);
            }
            start = at + 1;
        }
    }
    if start < text.len() {
        words.push(&text[start..]);
    }
    words
}

/// Which ends of a string a strip removes characters from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Side {
    /// Both ends: `strip`.
    Both,
    /// The start: `lstrip`.
    Start,
    /// The end: `rstrip`.
    End,
}

impl Side {
    /// The side compiled code passes as `code`: 0 for both ends, 1 for the start and 2 for the
    /// end. Any other value strips both ends.
    pub(crate) fn from_code(code: i32) -> Self {
        match code {
            1 => Self::Start,
            2 => Self::End,
            _ => Self::Both,
        }
    }
}

/// `text` with the characters `strip` matches removed from `side`, as Python's `strip`,
/// `lstrip` and `rstrip`.
pub(crate) fn strip(text: &str, side: Side, strip: impl Fn(char) -> bool) -> &str {
    match side {
        Side::Both => text.trim_matches(strip),
        Side::Start => text.trim_start_matches(strip),
        Side::End => text.trim_end_matches(strip),
    }
}

/// The position of the first occurrence of `needle` in `text`, in characters, or -1 when it
/// does not occur, as Python's `text.find(needle)`. The empty string occurs at 0.
pub(crate) fn find(text: &str, needle: &str) -> i64 {
    text.find(needle).map_or(-1, |byte| {
        i64::try_from(text[..byte].chars().count()).unwrap_or(i64::MAX)
    })
}

/// The position in `text` of the occurrence of `needle` nearest to `from` that lies in the
/// characters from `start` up to `end`, as Python's `text.find(needle, start, end)` and
/// `text.rfind(needle, start, end)`, or `None` when there is none. The positions are read as
/// [`count`] reads them.
///
/// Cost: one pass over the text, and one more to find the positions when either is given.
pub(crate) fn find_within(
    text: &str,
    needle: &str,
    (start, end): (i64, i64),
    from: Origin,
) -> Option<i64> {
    let part = part(text, start, end)?;
    let byte = match from {
        Origin::Start => part.find(needle),
        Origin::End => part.rfind(needle),
    }?;
    let skipped = part.as_ptr().addr() - text.as_ptr().addr();
    i64::try_from(text[..skipped + byte].chars().count()).ok()
}

/// How many times `needle` occurs in the characters of `text` from `start` up to `end`, with no
/// two occurrences overlapping, as Python's `text.count(needle, start, end)`. A negative position
/// counts from the end, and one outside the text stops at its end, so 0 and `i64::MAX` mean the
/// whole text. The empty needle occurs before each character and at the end, but nowhere when
/// the range starts past the text or ends before its own start.
///
/// Cost: one pass over the text, and one more to find the positions when either is given.
pub(crate) fn count(text: &str, needle: &str, start: i64, end: i64) -> i64 {
    let Some(part) = part(text, start, end) else {
        return 0;
    };
    let mut characters = needle.chars();
    // A single character is found faster by itself than as a text of one.
    let found = match (characters.next(), characters.next()) {
        (Some(one), None) => part.matches(one).count(),
        _ => part.matches(needle).count(),
    };
    i64::try_from(found).unwrap_or(i64::MAX)
}

/// The characters of `text` from `start` up to `end`, by Python's rules for the bounds of its
/// searches, or `None` when `start` is past the end of the text or of the range.
fn part(text: &str, start: i64, end: i64) -> Option<&str> {
    if start == 0 && end == i64::MAX {
        return Some(text);
    }
    let length = i64::try_from(text.chars().count()).unwrap_or(i64::MAX);
    let position = |given: i64| match given {
        i64::MIN..0 => given.saturating_add(length).max(0),
        _ => given,
    };
    let (start, end) = (position(start), position(end).min(length));
    let count = usize::try_from(end.checked_sub(start)?).ok()?;
    let mut characters = text.chars();
    if let Some(skipped) = usize::try_from(start).ok()?.checked_sub(1) {
        characters.nth(skipped);
    }
    let rest = characters.as_str();
    let length = rest
        .char_indices()
        .nth(count)
        .map_or(rest.len(), |(byte, _)| byte);
    Some(&rest[..length])
}

/// The lines of `text`, each with its line end when `keep` says so, as Python's
/// `text.splitlines(keep)`. A line ends at any of the characters Python ends one at, not only
/// `"\n"`, and `"\r\n"` is one end. Text that ends with a line end has no empty line after it, and
/// empty text has no lines.
pub(crate) fn split_lines(text: &str, keep: bool) -> Vec<&str> {
    let mut lines = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        let (line, end) = match rest.find(is_line_end) {
            Some(line) => {
                let after = &rest[line..];
                let end = after.chars().next().map_or(0, char::len_utf8);
                (line, if after.starts_with("\r\n") { 2 } else { end })
            }
            None => (rest.len(), 0),
        };
        lines.push(&rest[..if keep { line + end } else { line }]);
        rest = &rest[line + end..];
    }
    lines
}

/// Whether a line of Python's `splitlines` ends at `character`.
fn is_line_end(character: char) -> bool {
    matches!(
        character,
        '\n'..='\r' | '\x1c'..='\x1e' | '\u{85}' | '\u{2028}' | '\u{2029}'
    )
}

/// `text` made `width` characters long with `fill` around it, as Python's `ljust`, `rjust` and
/// `center`: after it for [`Side::End`], before it for [`Side::Start`], and on both sides for
/// [`Side::Both`], where an odd character goes before the text when `width` is odd and after it
/// when `width` is even, as in Python. Text already that long is unchanged.
///
/// # Errors
///
/// The number of bytes the result needs, when there is no memory for them.
pub(crate) fn pad(text: &str, width: i64, fill: char, side: Side) -> Result<String, usize> {
    let length = text.chars().count();
    let missing = usize::try_from(width).unwrap_or(0).saturating_sub(length);
    let before = match side {
        Side::Start => missing,
        Side::End => 0,
        Side::Both => missing / 2 + usize::from(missing % 2 == 1 && width % 2 == 1),
    };
    let bytes = missing
        .saturating_mul(fill.len_utf8())
        .saturating_add(text.len());
    let mut padded = String::new();
    padded.try_reserve_exact(bytes).map_err(|_| bytes)?;
    padded.extend(std::iter::repeat_n(fill, before));
    padded.push_str(text);
    padded.extend(std::iter::repeat_n(fill, missing - before));
    Ok(padded)
}

/// `text` with zeros before it to make it `width` characters long, as Python's
/// `text.zfill(width)`: a `+` or `-` that starts it stays in front of them.
///
/// # Errors
///
/// The number of bytes the result needs, when there is no memory for them.
pub(crate) fn zero_fill(text: &str, width: i64) -> Result<String, usize> {
    let mut filled = pad(text, width, '0', Side::Start)?;
    let zeros = filled.len() - text.len();
    if zeros > 0 && text.starts_with(['+', '-']) {
        // Every byte up to the sign is a zero, so the two trade places.
        let sign = &text[..1];
        filled.replace_range(zeros..=zeros, "0");
        filled.replace_range(..1, sign);
    }
    Ok(filled)
}

#[cfg(test)]
mod tests;
