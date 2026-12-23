//! The text a string literal writes: its quotes taken off and its backslash escapes read as
//! Python reads them, so `"a\tb"` is `a`, a tab, `b`. Lowering stores that text in a
//! [`ConstantValue::Str`](mir::ConstantValue::Str) or an f-string's literal piece.
//!
//! Read: `\\`, `\'`, `\"`, `\n`, `\t`, `\r`, `\a`, `\b`, `\f`, `\v`, octal `\ooo`, `\xhh`,
//! `\uXXXX`, `\UXXXXXXXX`, and a backslash before a line end, which joins the lines. As in
//! Python, a backslash before any other character stays as written: `"\d"` is `\d`. A raw
//! string, `r"..."`, keeps every backslash. A literal in several parts, `"a" "b"`, is their texts
//! joined. Not read yet: `\N{name}`, which needs the Unicode name table, and bytes `b"..."`.
//! Each gives `None`, which lowering reports as not lowered.

/// The text of the string literal `written`, as the source spells it: one part or more, each
/// an optional `r` or `u` prefix, one or three quotes, the body, the same quotes. `None` for
/// what is not read yet (see the module documentation).
pub(crate) fn string(written: &str) -> Option<String> {
    let (mut text, mut rest) = part(written)?;
    loop {
        rest = between_parts(rest);
        if rest.is_empty() {
            return Some(text);
        }
        let (more, after) = part(rest)?;
        text.push_str(&more);
        rest = after;
    }
}

/// The text of the first part of the literal `written`, and what follows that part.
fn part(written: &str) -> Option<(String, &str)> {
    let (raw, rest) = match written.chars().next()? {
        'r' | 'R' => (true, &written[1..]),
        'u' | 'U' => (false, &written[1..]),
        _ => (false, written),
    };
    let quote = rest
        .chars()
        .next()
        .filter(|&quote| quote == '"' || quote == '\'')?;
    let triple: String = [quote; 3].iter().collect();
    let delimiter = if rest.starts_with(&triple) {
        triple.as_str()
    } else {
        &rest[..1]
    };
    decode(&rest[delimiter.len()..], raw, Some(delimiter), false)
}

/// `rest` without what may stand between two parts of a literal: spaces, line ends, a
/// backslash before one, and comments.
fn between_parts(mut rest: &str) -> &str {
    loop {
        rest = rest.trim_start_matches(|next: char| next.is_whitespace() || next == '\\');
        if !rest.starts_with('#') {
            return rest;
        }
        rest = rest.find('\n').map_or("", |end| &rest[end..]);
    }
}

/// The text of a piece of literal text in an f-string: its escapes read unless the f-string is
/// `raw`, and `{{` and `}}` read as one brace. `None` for `\N{name}`.
pub(crate) fn formatted(written: &str, raw: bool) -> Option<String> {
    decode(written, raw, None, true).map(|(text, _)| text)
}

/// Reads `body` up to an unescaped `delimiter`, or to its end when there is none, and gives the
/// text with what follows the delimiter. With `braces`, `{{` and `}}` are one brace each.
fn decode<'a>(
    body: &'a str,
    raw: bool,
    delimiter: Option<&str>,
    braces: bool,
) -> Option<(String, &'a str)> {
    let mut text = String::with_capacity(body.len());
    let mut rest = body;
    while let Some(next) = rest.chars().next() {
        if let Some(after) = delimiter.and_then(|delimiter| rest.strip_prefix(delimiter)) {
            return Some((text, after));
        }
        if braces && (rest.starts_with("{{") || rest.starts_with("}}")) {
            text.push(next);
            rest = &rest[2..];
            continue;
        }
        rest = &rest[next.len_utf8()..];
        if next != '\\' {
            text.push(next);
            continue;
        }
        let escaped = rest.chars().next()?;
        rest = &rest[escaped.len_utf8()..];
        if raw {
            // A raw string keeps the backslash, and the character after it never ends the
            // string, so `r"\""` is a backslash and a quote.
            text.push('\\');
            text.push(escaped);
            continue;
        }
        match escaped {
            '\n' => {}
            '\r' => rest = rest.strip_prefix('\n').unwrap_or(rest),
            '\\' | '\'' | '"' => text.push(escaped),
            'a' => text.push('\u{7}'),
            'b' => text.push('\u{8}'),
            'f' => text.push('\u{c}'),
            'n' => text.push('\n'),
            'r' => text.push('\r'),
            't' => text.push('\t'),
            'v' => text.push('\u{b}'),
            '0'..='7' => {
                let digits = 1 + rest
                    .chars()
                    .take(2)
                    .take_while(|digit| ('0'..='7').contains(digit))
                    .count();
                let start = body.len() - rest.len() - 1;
                let value = u32::from_str_radix(&body[start..start + digits], 8).ok()?;
                text.push(char::from_u32(value)?);
                rest = &rest[digits - 1..];
            }
            'x' | 'u' | 'U' => {
                let digits = match escaped {
                    'x' => 2,
                    'u' => 4,
                    _ => 8,
                };
                let hex = rest
                    .get(..digits)
                    .filter(|hex| hex.chars().all(|digit| digit.is_ascii_hexdigit()))?;
                let value = u32::from_str_radix(hex, 16).ok()?;
                text.push(char::from_u32(value)?);
                rest = &rest[digits..];
            }
            'N' => return None,
            _ => {
                text.push('\\');
                text.push(escaped);
            }
        }
    }
    // A literal ends at its delimiter; an f-string's text has none.
    delimiter.is_none().then_some((text, rest))
}
