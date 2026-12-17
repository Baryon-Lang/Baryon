//! The fields of the lines that describe an HDF5 or a classic `NetCDF` file to the standard
//! library, and that the library sends back as changes (`files::hdf5`, `files::netcdf`).
//!
//! A line is a tag and fields separated by tabs, and some fields are lists separated by commas.
//! A name or a text in a file may hold a tab or a comma itself, so each such field is written
//! escaped: `%` as `%25`, a tab as `%09` and a comma as `%2C`, as a URL escapes them. An
//! escaped field holds no tab and no comma, so a line splits where it was joined. The standard
//! library's `<std>/line_fields.byn` escapes and unescapes the same three
//! (roadmap 1.9.1162, Neon's issue #1589).

use std::borrow::Cow;

/// `text` with `%`, tabs and commas escaped, so it can stand as one field, or one item of a
/// list, in a line: `a<tab>b,c%` is `a%09b%2Cc%25`.
pub(crate) fn escaped(text: &str) -> Cow<'_, str> {
    if !text.contains(['%', '\t', ',']) {
        return Cow::Borrowed(text);
    }
    let mut escaped = String::with_capacity(text.len() + 8);
    for character in text.chars() {
        match character {
            '%' => escaped.push_str("%25"),
            '\t' => escaped.push_str("%09"),
            ',' => escaped.push_str("%2C"),
            other => escaped.push(other),
        }
    }
    Cow::Owned(escaped)
}

/// The text the field `field` holds: [`escaped`] undone. A `%` not followed by one of the
/// three escapes is kept as it is.
pub(crate) fn unescaped(field: &str) -> Cow<'_, str> {
    if !field.contains('%') {
        return Cow::Borrowed(field);
    }
    let mut text = String::with_capacity(field.len());
    let mut rest = field;
    while let Some(at) = rest.find('%') {
        text.push_str(&rest[..at]);
        let escape = rest.get(at..at + 3);
        let (character, length) = match escape {
            Some("%25") => ('%', 3),
            Some("%09") => ('\t', 3),
            Some("%2C") => (',', 3),
            _ => ('%', 1),
        };
        text.push(character);
        rest = &rest[at + length..];
    }
    text.push_str(rest);
    Cow::Owned(text)
}

#[cfg(test)]
mod tests {
    use super::{escaped, unescaped};

    #[test]
    fn a_field_holds_no_tab_or_comma_and_reads_back() {
        for text in ["plain", "a\tb", "x,y", "100%", "%09", "%2C\t,%", "", "\t"] {
            let field = escaped(text);
            assert!(!field.contains(['\t', ',']), "{field}");
            assert_eq!(unescaped(&field), text);
        }
        assert_eq!(escaped("a\tb,c%"), "a%09b%2Cc%25");
        assert_eq!(unescaped("50%"), "50%");
    }
}
