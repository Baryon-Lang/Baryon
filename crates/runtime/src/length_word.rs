//! The second word of a `str` value: how many bytes the text has, with two flags in the top bits
//! (decision 0022). Every read of a length from a `str` that compiled code holds goes through
//! [`byte_count`], so nothing else needs to know about the flags.

/// The top bit of a length word, set when the bytes are not owned (decision 0022).
pub(crate) const NOT_OWNED: u64 = 1 << 63;

/// The bit of a length word below the top one, set when the text is known to be plain: ASCII
/// alone, one byte for each character (decision 0022). Compiled code then finds a character with
/// no search. Clear means not known, so leaving it clear is always correct, only slower.
pub(crate) const PLAIN: u64 = 1 << 62;

/// The shortest text the runtime looks through to set [`PLAIN`], in bytes. Finding a character of
/// a shorter one is quick without it, and most texts a program makes are shorter.
const WORTH_MARKING: usize = 64;

/// The number of bytes in the length word `word`, without its two flags.
pub(crate) fn byte_count(word: u64) -> usize {
    usize::try_from(word & (PLAIN - 1)).unwrap_or(0)
}

/// The bytes of an empty string: none, at an address with memory behind it, which `&[]` has not.
///
/// The C library's `memcmp` reads under a mask on processors with AVX-512. For no bytes it still
/// tries the address, and one that is not mapped takes the processor 60 ns to pass over, so
/// `name == ""` took 67 ns where it takes 3.5 (roadmap 2.41).
pub(crate) fn no_bytes() -> &'static [u8] {
    /// As many bytes as one of its reads takes.
    static BEHIND: [u8; 64] = [0; 64];
    &BEHIND[..0]
}

/// The length word of an owned text that holds `text`, marked [`PLAIN`] when that is worth
/// knowing and true. Takes time in proportion to a text of 64 bytes or more.
pub(crate) fn owned_word(text: &[u8]) -> u64 {
    let length = u64::try_from(text.len()).unwrap_or(0);
    if text.len() >= WORTH_MARKING && text.is_ascii() {
        length | PLAIN
    } else {
        length
    }
}

/// The length word of the owned text `text`, which a text of `before` bytes with the length word
/// `word` grew into. Reads only the bytes that were added when `word` settles the others, so
/// building a text piece by piece costs time in proportion to the text.
pub(crate) fn grown_word(word: u64, before: usize, text: &[u8]) -> u64 {
    let length = u64::try_from(text.len()).unwrap_or(0);
    let unread = if word & PLAIN != 0 {
        before
    } else if word & NOT_OWNED != 0 || before < WORTH_MARKING {
        // Nothing has looked at those bytes: a view, or a text too short to be marked.
        0
    } else {
        // An owned text of this length is marked unless some character is not ASCII.
        return length;
    };
    let added = text.get(unread..).unwrap_or(text);
    if text.len() >= WORTH_MARKING && added.is_ascii() {
        length | PLAIN
    } else {
        length
    }
}

/// Every ASCII character in order, so that a text of one of them can borrow its byte here and
/// ask for no memory.
static ASCII: [u8; 128] = {
    let mut characters = [0; 128];
    let (mut at, mut code) = (0, 0);
    while at < characters.len() {
        characters[at] = code;
        (at, code) = (at + 1, code + 1);
    }
    characters
};

/// The one byte of `text` in memory that lasts as long as the program, when `text` is one ASCII
/// character.
pub(crate) fn lasting_character(text: &[u8]) -> Option<&'static u8> {
    match text {
        &[byte] => ASCII.get(usize::from(byte)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{
        NOT_OWNED, PLAIN, byte_count, grown_word, lasting_character, no_bytes, owned_word,
    };

    /// The word of a marked text of `count` bytes.
    fn plain(count: u64) -> u64 {
        count | PLAIN
    }

    /// The word of an unmarked text of `count` bytes that are not owned.
    fn view(count: u64) -> u64 {
        count | NOT_OWNED
    }

    /// The flags never show in the count, and a text is marked only from 64 bytes on and only
    /// when every character is ASCII.
    #[test]
    fn a_word_holds_the_count_and_marks_long_plain_text() {
        assert_eq!(byte_count(NOT_OWNED | plain(5)), 5);
        assert_eq!(owned_word(&[b'a'; 63]), 63);
        assert_eq!(owned_word(&[b'a'; 64]), plain(64));
        let accented = format!("{}é", "a".repeat(64));
        assert_eq!(owned_word(accented.as_bytes()), 66);
    }

    /// A text that grows is marked while it stays plain, whatever it started as, and never again
    /// once a character is not ASCII.
    #[test]
    fn a_grown_text_is_marked_while_it_stays_plain() {
        let letters = [b'a'; 80];
        let accented = format!("é{}", "a".repeat(78));
        assert_eq!(grown_word(plain(70), 70, &letters), plain(80));
        assert_eq!(grown_word(10, 10, &letters), plain(80));
        assert_eq!(grown_word(view(70), 70, &letters), plain(80));
        assert_eq!(grown_word(10, 10, &letters[..20]), 20);
        assert_eq!(grown_word(70, 70, accented.as_bytes()), 80);
        assert_eq!(grown_word(10, 10, accented.as_bytes()), 80);
        assert_eq!(grown_word(view(70), 70, accented.as_bytes()), 80);
        let ending = format!("{}é", "a".repeat(78));
        assert_eq!(grown_word(plain(78), 78, ending.as_bytes()), 80);
    }

    /// Only a text of one ASCII character lasts.
    #[test]
    fn one_plain_character_lasts() {
        for code in 0..128 {
            assert_eq!(lasting_character(&[code]), Some(&code));
        }
        assert_eq!(lasting_character(b""), None);
        assert_eq!(lasting_character(b"ab"), None);
        assert_eq!(lasting_character(&[0xC3]), None);
    }

    /// An empty text compares as Rust's own does.
    #[test]
    fn no_bytes_compare_as_an_empty_text() {
        assert_eq!(no_bytes(), b"");
        assert!(no_bytes() < b"a".as_slice());
        assert!(b"a".as_slice() > no_bytes());
    }
}
