//! The characters `DataFrame.read_csv` is told that a file uses in its own way (roadmap
//! 1.14.42): `comment=`, which ends a line's cells, `thousands=`, which stands between the digits
//! of a number, and `decimal=`, its decimal mark. Each is one character written out, as `sep=` is,
//! so that two of them being the same is found when compiling.

use super::Body;
use super::calls::Arguments;
use syntax::NodeId;
use types::{Type, TypeKind};

/// The three keywords, each with the character it stands for when it is not written.
const MARKS: [(&str, Option<&str>); 3] = [
    ("comment", None),
    ("thousands", None),
    ("decimal", Some(".")),
];

impl<'db> Body<'db> {
    /// Checks `value`, the argument of the keyword `name` of `read_csv`, whose arguments are
    /// `arguments`: a string literal of one mark of punctuation, or a space for `thousands`. A
    /// digit, a letter and a sign are part of numbers, and a double quote and a backslash of how
    /// cells are written.
    ///
    /// # Errors
    ///
    /// The unknown type, after reporting any other value and marking every argument untyped.
    pub(super) fn csv_mark(
        &mut self,
        name: &str,
        value: NodeId,
        arguments: &Arguments,
    ) -> Result<(), Type<'db>> {
        let one = self.literal_text(value).is_some_and(|text| {
            let spaced = name == "thousands" && text == " ";
            let mark = text.len() == 1
                && text.bytes().all(|byte| byte.is_ascii_punctuation())
                && !matches!(text, "\\" | "\"" | "+" | "-");
            spaced || mark
        });
        if !one {
            self.untyped(arguments);
            let message =
                format!("`{name}` of `DataFrame.read_csv` is one mark of punctuation, written out");
            let hint = match name {
                "comment" => "for example `comment=\"#\"`",
                "thousands" => {
                    "for example `thousands=\",\"`, or `thousands=\" \"` for a space; a digit, a \
                     letter and a sign are part of numbers"
                }
                _ => {
                    "for example `decimal=\",\"`; a digit, a letter and a sign are part of numbers"
                }
            };
            return Err(self
                .lowerer
                .error(value, &message, "not one mark", Some(hint)));
        }
        let str = Type::new(self.db, TypeKind::Str);
        self.expression(value, Some(str));
        Ok(())
    }

    /// Reports two of `comment`, `thousands`, `decimal` and `sep` among the `arguments` of
    /// `read_csv` that are the same character and could not be told apart. A separator may stand
    /// inside a number, `"1,234"`, since such a cell is in quotes.
    ///
    /// # Errors
    ///
    /// The unknown type, after the report.
    pub(super) fn csv_marks_differ(&mut self, arguments: &Arguments) -> Result<(), Type<'db>> {
        let written = |name: &str| {
            arguments
                .keywords
                .iter()
                .find(|&&(keyword, _)| self.tree.text(keyword, self.text) == name)
                .map(|&(_, value)| value)
        };
        let character = |(name, without): (&str, Option<&'static str>)| {
            let value = written(name);
            value
                .and_then(|value| self.literal_text(value))
                .or(without)
                .map(|text| (name.to_owned(), text.to_owned(), value))
        };
        let [comment, thousands, decimal] = MARKS.map(character);
        let sep = character(("sep", Some(",")));
        let pairs = [
            (&comment, &sep),
            (&comment, &thousands),
            (&comment, &decimal),
            (&thousands, &decimal),
        ];
        for (first, second) in pairs {
            let (Some((name, text, value)), Some((other, same, there))) = (first, second) else {
                continue;
            };
            let Some(value) = value.or(*there).filter(|_| text == same) else {
                continue;
            };
            let message = format!("`{name}` and `{other}` are the same character, `{text}`");
            let hint = format!(
                "`{other}` is `\"{same}\"` when it is not written: say which character the file has"
            );
            let hint = there.is_none().then_some(hint.as_str());
            return Err(self
                .lowerer
                .error(value, &message, "the file uses it for both?", hint));
        }
        Ok(())
    }
}
