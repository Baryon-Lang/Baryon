//! Title case, for `text.title()` (roadmap 1.7.74): the first letter of each word large and the
//! rest small, as Python writes it; and `text.capitalize()` and `text.swapcase()` (roadmap
//! 1.7.91), which change case by the same rules.
//!
//! Rust's standard library maps characters to upper and lower case but not to title case, which
//! differs for few of them, so the differences are written here.

/// `text` in title case, as Python's `text.title()`: the first of each run of letters in title
/// case and the others in lower case. A letter here is a character with a case, so a digit or an
/// apostrophe starts a new word, `"they're"` becomes `"They'Re"`, and Chinese text is unchanged.
///
/// Cost: one pass over the text; a capital sigma inside a word also reads its word.
pub(super) fn title(text: &str) -> String {
    let mut titled = String::with_capacity(text.len());
    let mut inside = false;
    for (at, character) in text.char_indices() {
        let cased = is_cased(character);
        match (cased, inside) {
            (false, _) => titled.push(character),
            (true, false) => push_title(&mut titled, character),
            (true, true) if character == 'Σ' => titled.push(small_sigma(text, at)),
            (true, true) => titled.extend(character.to_lowercase()),
        }
        inside = cased;
    }
    titled
}

/// `text` with its first character in title case and every other in lower case, as Python's
/// `text.capitalize()`.
///
/// The whole text is changed to lower case, where the standard library is fastest and knows the
/// two small sigmas, and what that made of the first character is then left out.
///
/// Cost: two passes over the text.
pub(crate) fn capitalize(text: &str) -> String {
    let Some(first) = text.chars().next() else {
        return String::new();
    };
    let lower = text.to_lowercase();
    let left_out: usize = first.to_lowercase().map(char::len_utf8).sum();
    let mut changed = String::with_capacity(lower.len());
    push_title(&mut changed, first);
    changed.push_str(&lower[left_out..]);
    changed
}

/// `text` with its upper case letters in lower case and its lower case ones in upper case, as
/// Python's `text.swapcase()`. A letter in title case, such as `"ǅ"`, is unchanged.
///
/// Cost: one pass over the text; a capital sigma also reads its word.
pub(crate) fn swap_case(text: &str) -> String {
    let mut changed = String::with_capacity(text.len());
    for (at, character) in text.char_indices() {
        match character {
            'a'..='z' => changed.push(character.to_ascii_uppercase()),
            'A'..='Z' => changed.push(character.to_ascii_lowercase()),
            'Σ' => changed.push(small_sigma(text, at)),
            _ if character.is_uppercase() => changed.extend(character.to_lowercase()),
            _ if character.is_lowercase() => changed.extend(character.to_uppercase()),
            _ => changed.push(character),
        }
    }
    changed
}

/// Whether `character` has a case, Unicode's `Cased`: it is upper case, lower case, or one of
/// the few title case letters, such as `"ǅ"`.
fn is_cased(character: char) -> bool {
    character.is_lowercase() || character.is_uppercase() || is_title_letter(character)
}

/// Whether `character` is a letter in title case, Unicode's category `Lt`: a pair of Latin
/// letters with only the first large, or a Greek capital with a small iota beside it.
pub(super) fn is_title_letter(character: char) -> bool {
    matches!(
        character,
        'ǅ' | 'ǈ'
            | 'ǋ'
            | 'ǲ'
            | '\u{1f88}'..='\u{1f8f}'
            | '\u{1f98}'..='\u{1f9f}'
            | '\u{1fa8}'..='\u{1faf}'
            | '\u{1fbc}'
            | '\u{1fcc}'
            | '\u{1ffc}'
    )
}

/// Adds `character` in title case to `text`, by Unicode's full mapping. It is upper case but for
/// the letters named here, and for one that upper case makes several of, whose others stay
/// small: `"ß"` gives `"Ss"`.
fn push_title(text: &mut String, character: char) {
    match character {
        _ if is_title_letter(character) => text.push(character),
        'Ǆ' | 'ǆ' => text.push('ǅ'),
        'Ǉ' | 'ǉ' => text.push('ǈ'),
        'Ǌ' | 'ǌ' => text.push('ǋ'),
        'Ǳ' | 'ǳ' => text.push('ǲ'),
        // Georgian letters have capitals, used only for whole words, never to start one.
        '\u{10d0}'..='\u{10fa}' | '\u{10fd}'..='\u{10ff}' => text.push(character),
        // A Greek small letter with an iota below it, whose one-character capital keeps it.
        '\u{1f80}'..='\u{1faf}' => text.extend(char::from_u32(u32::from(character) | 8)),
        '\u{1fb3}' | '\u{1fc3}' | '\u{1ff3}' => {
            text.extend(char::from_u32(u32::from(character) + 9));
        }
        // The one character here whose first capital is a mark: `"ŉ"` is `"ʼN"`.
        'ŉ' => text.push_str("ʼN"),
        _ => {
            let mut capitals = character.to_uppercase();
            text.extend(capitals.next());
            for capital in capitals {
                match capital {
                    // The iota stays below its letter.
                    'Ι' => text.push('\u{345}'),
                    _ => text.extend(capital.to_lowercase()),
                }
            }
        }
    }
}

/// The small letter of the capital sigma at byte `at` of `text`: `"ς"` at the end of a word and
/// `"σ"` elsewhere, by Unicode's `Final_Sigma` rule, which looks past marks and apostrophes on
/// both sides. The standard library knows the rule, so the text between the spaces around the
/// sigma is mapped, and the letter read from the result.
fn small_sigma(text: &str, at: usize) -> char {
    let after = &text[at + 'Σ'.len_utf8()..];
    if after.starts_with(|next| matches!(next, 'α'..='ω' | 'Α'..='Ω')) {
        return 'σ';
    }
    let start = text[..at]
        .char_indices()
        .rev()
        .find(|(_, before)| before.is_whitespace())
        .map_or(0, |(space, _)| space);
    let end = after
        .find(char::is_whitespace)
        .map_or(text.len(), |length| text.len() - after.len() + length);
    let before = text[start..at].to_lowercase().len();
    text[start..end].to_lowercase()[before..]
        .chars()
        .next()
        .unwrap_or('σ')
}
