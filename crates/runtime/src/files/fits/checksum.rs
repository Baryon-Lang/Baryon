//! The `CHECKSUM` and `DATASUM` cards of the FITS checksum convention, as `AstroPy` writes and
//! checks them (roadmap 4.2.5.5): `DATASUM` is the 32-bit ones' complement sum of an HDU's data
//! as big-endian words, written as a decimal string; `CHECKSUM` is 16 characters chosen so the
//! sum of the whole HDU, header and data, is negative zero, all 32 bits set. Ported from the
//! Python of `AstroPy`'s `_ValidHDU` (BSD-3-Clause, listed in `THIRD-PARTY-NOTICES.md`).
//!
//! `AstroPy` stamps each card's comment with the local time; this module stamps it with UTC,
//! the same text on a machine whose clock is set to UTC.

use super::{BLOCK, CARD, ErrorKind, Failure, OsFailure, header, padded};
use std::fs;
use std::io::{self, BufReader, Read, Seek, SeekFrom, Write};
use std::time::{SystemTime, UNIX_EPOCH};

/// The keyword of the card that makes an HDU sum to negative zero.
pub(super) const CHECKSUM: &str = "CHECKSUM";

/// The keyword of the card that holds the sum of an HDU's data.
pub(super) const DATASUM: &str = "DATASUM";

/// A ones' complement sum of bytes taken as big-endian 32-bit words, fed in pieces of any
/// length: the convention's sum, with a last word short of 4 bytes padded with zeros.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Sum {
    /// The sum so far, its carries not yet folded back once it passes 32 bits.
    total: u64,
    /// The bytes fed so far, to place the next byte in its word.
    fed: u64,
}

impl Sum {
    /// Adds `bytes`, which follow the bytes already fed: whole words at once where one starts,
    /// the rest a byte at a time.
    pub(super) fn feed(&mut self, bytes: &[u8]) {
        let mut rest = bytes;
        if self.fed.is_multiple_of(4) {
            // The total is below 2**62 here and 2**20 words add less than 2**52.
            for chunk in bytes.chunks(4 << 20) {
                let (words, after) = chunk.as_chunks();
                let sum: u64 = words
                    .iter()
                    .map(|word| u64::from(u32::from_be_bytes(*word)))
                    .sum();
                self.total += sum;
                self.total = (self.total & 0xFFFF_FFFF) + (self.total >> 32);
                self.fed += (chunk.len() - after.len()) as u64;
                rest = after;
            }
        }
        for &byte in rest {
            let shift = 8 * (3 - self.fed % 4);
            self.total += u64::from(byte) << shift;
            self.fed += 1;
            // Fold the carries well before the 64 bits run out.
            if self.total >> 62 != 0 {
                self.total = (self.total & 0xFFFF_FFFF) + (self.total >> 32);
            }
        }
    }

    /// The sum, its carries added back into the low 32 bits.
    pub(super) fn value(self) -> u32 {
        let mut total = self.total;
        while total >> 32 != 0 {
            total = (total & 0xFFFF_FFFF) + (total >> 32);
        }
        u32::try_from(total).unwrap_or(u32::MAX)
    }
}

/// The ones' complement sum of `first` and `second`.
fn added(first: u32, second: u32) -> u32 {
    let (total, carried) = first.overflowing_add(second);
    total + u32::from(carried)
}

/// The 16 characters that encode `value`, as the convention's appendix and `AstroPy`'s
/// `_char_encode` do: each byte spread over four characters from `0` up, moved off the
/// punctuation between the digits and the letters, then the whole rotated one place right.
pub(super) fn encoded(value: u32) -> String {
    /// The characters no encoded byte may use: `:` to `@` and `[` to `` ` ``.
    const EXCLUDED: [u8; 13] = [
        0x3A, 0x3B, 0x3C, 0x3D, 0x3E, 0x3F, 0x40, 0x5B, 0x5C, 0x5D, 0x5E, 0x5F, 0x60,
    ];
    let mut characters = [0_u8; 16];
    for (index, byte) in value.to_be_bytes().into_iter().enumerate() {
        let quotient = byte / 4 + b'0';
        let mut spread = [quotient + byte % 4, quotient, quotient, quotient];
        let mut moved = true;
        while moved {
            moved = false;
            for excluded in EXCLUDED {
                for pair in [0, 2] {
                    if spread[pair] == excluded || spread[pair + 1] == excluded {
                        spread[pair] += 1;
                        spread[pair + 1] -= 1;
                        moved = true;
                    }
                }
            }
        }
        for (place, character) in spread.into_iter().enumerate() {
            characters[4 * place + index] = character;
        }
    }
    characters.rotate_right(1);
    characters.iter().map(|&byte| char::from(byte)).collect()
}

/// A card whose value is the string `value`, as `AstroPy` writes one: quoted, padded within
/// the quotes to 8 characters, the quoted text padded to 20, then ` / ` and `comment`.
pub(super) fn text_card(keyword: &str, value: &str, comment: &str) -> String {
    let quoted = format!("'{value:<8}'");
    format!("{keyword:<8}= {quoted:<20} / {comment}")
}

/// The time now in UTC as `AstroPy` writes it into the cards' comments, to the second:
/// `2026-12-19T18:05:11`.
pub(super) fn timestamp() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    let days = i64::try_from(seconds / 86_400).unwrap_or(0);
    let second = seconds % 86_400;
    // The civil date of a day count from 1970-01-01, in eras of 400 years from 0000-03-01.
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}",
        second / 3600,
        second / 60 % 60,
        second % 60
    )
}

/// The cards of a header `cards`, one image each, with `CHECKSUM` and `DATASUM` added as
/// `AstroPy`'s `add_checksum` adds them: `DATASUM` replaced where it is, or appended after the
/// last card that is not commentary; then `CHECKSUM` moved or inserted just before it. Each
/// card inserted takes the place of a blank card at the end while there is one. `CHECKSUM`
/// holds 16 zeros, for [`checksummed`] to replace once the sum is known.
pub(super) fn with_cards(cards: &mut Vec<String>, datasum: u32, when: &str) {
    let datasum = text_card(
        DATASUM,
        &datasum.to_string(),
        &format!("data unit checksum updated {when}"),
    );
    let checksum = text_card(
        CHECKSUM,
        &"0".repeat(16),
        &format!("HDU checksum updated {when}"),
    );
    let find = |cards: &[String], keyword: &str| {
        cards
            .iter()
            .position(|card| card.get(..8).unwrap_or(card).trim_end() == keyword)
    };
    if let Some(at) = find(cards, DATASUM) {
        cards[at] = datasum;
    } else {
        let commentary = |card: &String| {
            let keyword = card.get(..8).unwrap_or(card).trim_end();
            matches!(keyword, "" | "COMMENT" | "HISTORY")
        };
        let at = cards.len()
            - cards
                .iter()
                .rev()
                .take_while(|card| commentary(card))
                .count();
        cards.insert(at, datasum);
        use_blank(cards);
    }
    let before = find(cards, DATASUM).unwrap_or(cards.len());
    match find(cards, CHECKSUM) {
        Some(at) if at + 1 == before => cards[at] = checksum,
        Some(at) => {
            cards.remove(at);
            let before = find(cards, DATASUM).unwrap_or(cards.len());
            cards.insert(before, checksum);
            use_blank(cards);
        }
        None => {
            cards.insert(before, checksum);
            use_blank(cards);
        }
    }
}

/// Drops the last of `cards` when it is blank, as a card added uses up a blank card at the
/// end of `AstroPy`'s header.
fn use_blank(cards: &mut Vec<String>) {
    if cards.last().is_some_and(|card| card.trim().is_empty()) {
        cards.pop();
    }
}

/// The `header` of an HDU, its blocks whole, with the 16 zeros of its `CHECKSUM` card replaced
/// by the characters that make the header and the data whose sum is `datasum` sum to negative
/// zero.
pub(super) fn checksummed(header: &mut String, datasum: u32) {
    let zeros = format!("{CHECKSUM:<8}= '{}'", "0".repeat(16));
    let Some(at) = header
        .as_bytes()
        .chunks_exact(CARD)
        .position(|card| card.starts_with(zeros.as_bytes()))
    else {
        return;
    };
    let mut sum = Sum::default();
    sum.feed(header.as_bytes());
    let value = encoded(!added(sum.value(), datasum));
    let start = at * CARD + 11;
    header.replace_range(start..start + 16, &value);
}

/// A writer that passes every byte on to `inner` and sums them.
pub(super) struct Summing<'a> {
    /// Where the bytes go.
    pub(super) inner: &'a mut dyn Write,
    /// The sum of the bytes written.
    pub(super) sum: Sum,
}

impl Write for Summing<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let written = self.inner.write(bytes)?;
        self.sum.feed(&bytes[..written]);
        Ok(written)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

/// Checks the `CHECKSUM` and `DATASUM` cards of every HDU of the FITS file at `path` that has
/// them, as `AstroPy` does when it opens a file with `checksum=True`: `DATASUM` must be the sum
/// of the HDU's data, and the header and data together must sum to negative zero. An HDU
/// without the cards passes.
///
/// # Errors
///
/// Fails as the operating system does, and with `INVALID_DATA` and `AstroPy`'s warning text
/// at the first card that does not match, or when the file is not FITS.
pub(crate) fn verify(path: &str) -> Result<(), OsFailure> {
    let failed = |error: io::Error| OsFailure::from_io(&error, path);
    let invalid = |message: String| OsFailure::new(ErrorKind::InvalidData, message, path);
    let mut file = BufReader::with_capacity(super::BUFFER, fs::File::open(path).map_err(failed)?);
    let length = file.get_ref().metadata().map_err(failed)?.len();
    let mut start = 0_u64;
    let mut index = 0;
    while start < length {
        let hdu = header(&mut file, start, index).map_err(|failure| match failure {
            Failure::Io(error) => failed(error),
            Failure::Invalid(message) => invalid(message),
        })?;
        let card = |keyword: &str| super::value(&hdu.cards, keyword);
        if card(CHECKSUM).is_some() || card(DATASUM).is_some() {
            file.seek(SeekFrom::Start(start)).map_err(failed)?;
            let mut header_sum = Sum::default();
            let mut data_sum = Sum::default();
            fed(&mut file, hdu.offset - start, &mut header_sum).map_err(failed)?;
            fed(&mut file, hdu.size, &mut data_sum).map_err(failed)?;
            let name = card("EXTNAME").map_or_else(
                || {
                    if index == 0 {
                        "PRIMARY".to_owned()
                    } else {
                        String::new()
                    }
                },
                |name| name.trim_matches('\'').trim_end().to_owned(),
            );
            let version = card("EXTVER").unwrap_or("1");
            let failure = |what: &str| {
                invalid(format!(
                    "{what} verification failed for HDU ('{name}', {version})."
                ))
            };
            if card(CHECKSUM).is_some() && added(header_sum.value(), data_sum.value()) != u32::MAX {
                return Err(failure("Checksum"));
            }
            if let Some(written) = card(DATASUM) {
                let written = written.trim_matches('\'').trim();
                if written.parse::<u64>().ok() != Some(u64::from(data_sum.value())) {
                    return Err(failure("Datasum"));
                }
            }
        }
        start = hdu.offset + padded(hdu.size);
        file.seek(SeekFrom::Start(start)).map_err(failed)?;
        index += 1;
    }
    Ok(())
}

/// Feeds the next `count` bytes of `file` to `sum`.
fn fed(file: &mut impl Read, count: u64, sum: &mut Sum) -> io::Result<()> {
    let mut block = vec![0_u8; BLOCK * 16];
    let mut left = count;
    while left > 0 {
        let wanted = usize::try_from(left).map_or(block.len(), |left| left.min(block.len()));
        file.read_exact(&mut block[..wanted])?;
        sum.feed(&block[..wanted]);
        left -= wanted as u64;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
