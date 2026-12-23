//! The text processing against answers Python gives.

use super::{
    Side, count, find, is_digits, is_python_whitespace, pad, split, split_lines, split_whitespace,
    strip, take, title,
};

/// Indexing and slicing count characters, with any step, as Python's do.
#[test]
fn take_counts_characters() {
    assert_eq!(take("Ångström", 0, 1, 1), "Å");
    assert_eq!(take("Ångström", 5, 1, 1), "r");
    assert_eq!(take("Ångström", 1, 3, 1), "ngs");
    assert_eq!(take("abcdef", 0, 3, 2), "ace");
    assert_eq!(take("abcdef", 5, 6, -1), "fedcba");
    assert_eq!(take("abc", 0, 0, 1), "");
    assert_eq!(take("abc", 2, 5, 1), "c");
}

/// `split(sep)` keeps empty pieces; `split()` drops them and splits on any whitespace run.
#[test]
fn split_matches_python() {
    assert_eq!(split("a,,b", ","), ["a", "", "b"]);
    assert_eq!(split("", ","), [""]);
    assert_eq!(split("é,ß,", ","), ["é", "ß", ""]);
    assert_eq!(split("1.0 :: 2.0", " :: "), ["1.0", "2.0"]);
    assert_eq!(split_whitespace("  1.0\t2.0\n 3 "), ["1.0", "2.0", "3"]);
    assert!(split_whitespace(" \t\n").is_empty());
    assert!(split_whitespace("").is_empty());
    assert_eq!(split_whitespace("a\x1fb\u{3000}c"), ["a", "b", "c"]);
}

/// Stripping removes whitespace, or the given characters, from the chosen ends.
#[test]
fn strip_matches_python() {
    assert_eq!(strip("  x y \n", Side::Both, is_python_whitespace), "x y");
    assert_eq!(strip("  x ", Side::Start, is_python_whitespace), "x ");
    assert_eq!(strip("  x ", Side::End, is_python_whitespace), "  x");
    assert_eq!(strip("xxaxbxx", Side::Both, |c| "x".contains(c)), "axb");
    assert_eq!(Side::from_code(1), Side::Start);
    assert_eq!(Side::from_code(2), Side::End);
    assert_eq!(Side::from_code(0), Side::Both);
}

/// `find` gives a character position, 0 for the empty string and -1 when nothing matches.
#[test]
fn find_counts_characters() {
    assert_eq!(find("Ångström", "ö"), 6);
    assert_eq!(find("abc", ""), 0);
    assert_eq!(find("abc", "d"), -1);
    assert_eq!(find("abcabc", "c"), 2);
}

/// `count` counts occurrences that do not overlap, between positions Python's rules read.
#[test]
fn count_matches_python() {
    let whole = |text, needle| count(text, needle, 0, i64::MAX);
    assert_eq!(whole("banana", "a"), 3);
    assert_eq!(whole("aaaa", "aa"), 2);
    assert_eq!(whole("Ångström", "ö"), 1);
    assert_eq!(whole("Ång", ""), 4);
    assert_eq!(whole("", ""), 1);
    assert_eq!(count("banana", "a", 2, i64::MAX), 2);
    assert_eq!(count("banana", "a", -3, -1), 1);
    assert_eq!(count("öaöa", "ö", 1, 3), 1);
    assert_eq!(count("abc", "", 3, i64::MAX), 1);
    assert_eq!(count("abc", "", 4, i64::MAX), 0);
    assert_eq!(count("abc", "", 2, 1), 0);
    assert_eq!(count("abc", "", i64::MIN, 99), 4);
}

/// Every digit Unicode defines counts, and numbers that are not digits do not.
#[test]
fn digits_match_python() {
    for (text, digits) in [
        ("2026", true),
        ("", false),
        ("-1", false),
        ("1.5", false),
        ("x²", false),
        ("²", true),
        ("٣४", true),
        ("①⑨", true),
        ("⑩", false),
        ("½", false),
        ("Ⅷ", false),
    ] {
        assert_eq!(is_digits(text), digits, "{text}");
    }
}

/// `title` starts a word after anything without a case, and follows Unicode's title case.
#[test]
fn title_matches_python() {
    for (text, titled) in [
        ("hello world", "Hello World"),
        ("they're BILL's 3rd", "They'Re Bill'S 3Rd"),
        ("straße ßa", "Straße Ssa"),
        ("ΟΔΥΣΣΕΥΣ ΣΑΣ'Α ΣΣ", "Οδυσσευς Σασ'Α Σς"),
        ("ǆungla ŉa ﬁn", "ǅungla ʼNa Fin"),
        ("ქართული", "ქართული"),
        ("ᾳ ᾲ ᾀ", "ᾼ Ὰ\u{345} ᾈ"),
        ("İSTANBUL", "İstanbul"),
        ("李 li", "李 Li"),
        ("", ""),
    ] {
        assert_eq!(title(text), titled);
    }
}

/// `splitlines` ends a line at each of Python's line ends, and `"\r\n"` is one.
#[test]
fn lines_match_python() {
    let text = "a\nb\r\nc\r\rd\x0be\x1cf\u{85}g\u{2028}";
    let lines = ["a", "b", "c", "", "d", "e", "f", "g"];
    assert_eq!(split_lines(text, false), lines);
    assert_eq!(split_lines(text, true).concat(), text);
    assert_eq!(split_lines("a\r\nb", true), ["a\r\n", "b"]);
    assert_eq!(split_lines("\n", false), [""]);
    assert!(split_lines("", false).is_empty());
}

/// The odd character of `center` goes where Python puts it.
#[test]
fn padding_matches_python() {
    let pad = |text, width, side| pad(text, width, '*', side).unwrap();
    assert_eq!(pad("ab", 5, Side::End), "ab***");
    assert_eq!(pad("ab", 5, Side::Start), "***ab");
    assert_eq!(pad("ab", 5, Side::Both), "**ab*");
    assert_eq!(pad("a", 4, Side::Both), "*a**");
    assert_eq!(pad("ab", 6, Side::Both), "**ab**");
    assert_eq!(pad("abc", -2, Side::Both), "abc");
    assert_eq!(super::pad("ö", 3, '→', Side::Start).unwrap(), "→→ö");
    assert!(super::pad("a", i64::MAX, '→', Side::End).is_err());
}

/// The quick way through ASCII text agrees with the general one for every ASCII character.
#[test]
fn every_ascii_character_splits_the_same_either_way() {
    for character in (0..128_u8).map(char::from) {
        let text = format!("{character}a{character}{character}b");
        let general: Vec<&str> = text
            .split(is_python_whitespace)
            .filter(|word| !word.is_empty())
            .collect();
        assert_eq!(split_whitespace(&text), general, "{character:?}");
    }
}
