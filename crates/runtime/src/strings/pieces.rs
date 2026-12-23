//! Splitting text at most so many times, from either end, and partitioning it at one separator
//! (roadmap 1.7.91), each as Python's method does it. Every piece is a view into the text.

use super::is_python_whitespace;

/// The end of a text that a split or a search starts from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Origin {
    /// The start: `split`, `partition` and `find`.
    Start,
    /// The end: `rsplit`, `rpartition` and `rfind`.
    End,
}

impl Origin {
    /// The end compiled code passes: the text's end when `end` is true.
    pub(crate) fn from_flag(end: bool) -> Self {
        if end { Self::End } else { Self::Start }
    }
}

/// How many splits `limit` allows: a negative one, Python's default of -1, allows any number.
fn splits(limit: i64) -> usize {
    usize::try_from(limit).unwrap_or(usize::MAX - 1)
}

/// The pieces of `text` between at most `limit` occurrences of `separator`, found from `from`,
/// as Python's `text.split(separator, limit)` and `text.rsplit(separator, limit)`. `separator`
/// is not empty: the caller panics first.
pub(crate) fn split_at_most<'a>(
    text: &'a str,
    separator: &str,
    limit: i64,
    from: Origin,
) -> Vec<&'a str> {
    let pieces = splits(limit).saturating_add(1);
    match from {
        Origin::Start => text.splitn(pieces, separator).collect(),
        Origin::End => {
            let mut found: Vec<&str> = text.rsplitn(pieces, separator).collect();
            found.reverse();
            found
        }
    }
}

/// The words of `text`, with at most `limit` splits made from `from`, as Python's
/// `text.split(None, limit)` and `text.rsplit(None, limit)`. What is left after the last split
/// is one word, whose far end keeps its whitespace.
pub(crate) fn split_whitespace_at_most(text: &str, limit: i64, from: Origin) -> Vec<&str> {
    let mut words = Vec::new();
    let mut left = splits(limit);
    let mut rest = text;
    loop {
        rest = match from {
            Origin::Start => rest.trim_start_matches(is_python_whitespace),
            Origin::End => rest.trim_end_matches(is_python_whitespace),
        };
        if rest.is_empty() {
            break;
        }
        let cut = match from {
            _ if left == 0 => None,
            Origin::Start => rest.split_once(is_python_whitespace),
            Origin::End => rest
                .rsplit_once(is_python_whitespace)
                .map(|(before, word)| (word, before)),
        };
        let Some((word, others)) = cut else {
            words.push(rest);
            break;
        };
        words.push(word);
        rest = others;
        left -= 1;
    }
    if from == Origin::End {
        words.reverse();
    }
    words
}

/// The text before the first `separator` in `text`, the separator and the text after it, or
/// the last with [`Origin::End`], as Python's `partition` and `rpartition`. Without one the whole
/// text is the first of the three, or the last.
pub(crate) fn partition<'a>(text: &'a str, separator: &'a str, from: Origin) -> [&'a str; 3] {
    let found = match from {
        Origin::Start => text.split_once(separator),
        Origin::End => text.rsplit_once(separator),
    };
    match (found, from) {
        (Some((before, after)), _) => [before, separator, after],
        (None, Origin::Start) => [text, "", ""],
        (None, Origin::End) => ["", "", text],
    }
}
