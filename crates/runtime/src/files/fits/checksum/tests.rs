//! Tests of the checksum convention against values `AstroPy` 8.0.3 gives.

use super::{Sum, added, checksummed, encoded, text_card, timestamp, with_cards};
use crate::files::fits::{BLOCK, CARD, push_card};

/// Each value `encoded` and what `AstroPy`'s `_char_encode` gives for it.
#[test]
fn values_encode_as_astropy_encodes_them() {
    let cases = [
        (0, "0000000000000000"),
        (1, "0000100000000000"),
        (0xFFFF_FFFF, "orrrrooooooooooo"),
        (0x1234_5678, "N6AGN49EN4AEN49E"),
        (393_225, "2030301020102010"),
        (2_147_975_178, "2P4P4P1P2P1P2P1P"),
        (0x3A3B_5C60, "HEFGH99GHCCGH99G"),
    ];
    for (value, expected) in cases {
        assert_eq!(encoded(value), expected, "{value:#x}");
    }
}

/// Bytes fed in pieces that split words sum as `AstroPy`'s `_compute_checksum` sums them whole.
#[test]
fn pieces_sum_as_one_run() {
    let bytes: Vec<u8> = (0..1000).flat_map(|_| 1..12_u8).collect();
    let mut sum = Sum::default();
    for piece in bytes.chunks(7) {
        sum.feed(piece);
    }
    assert_eq!(sum.value(), 3_031_741_620);
    // Whole at once, and in pieces that end at a word and inside one.
    for size in [bytes.len(), 64, 101] {
        let mut sum = Sum::default();
        for piece in bytes.chunks(size) {
            sum.feed(piece);
        }
        assert_eq!(sum.value(), 3_031_741_620, "pieces of {size}");
    }
    let mut ones = Sum::default();
    ones.feed(&[0xFF; 16]);
    assert_eq!(ones.value(), u32::MAX);
}

/// Cards as `AstroPy` writes them, one image each.
fn images(cards: &[&str]) -> Vec<String> {
    cards.iter().map(|&card| format!("{card:<80}")).collect()
}

/// The keywords of `cards`, blank cards as empty strings.
fn keywords(cards: &[String]) -> Vec<&str> {
    cards.iter().map(|card| card[..8].trim_end()).collect()
}

/// The cards go where `AstroPy` puts them: appended before trailing commentary, moved next to
/// each other, using up blank cards at the end.
#[test]
fn cards_go_where_astropy_puts_them() {
    let object = "OBJECT  = 'M31     '";
    let cases: [(&[&str], &[&str]); 4] = [
        (
            &[object, "COMMENT c", "", ""],
            &["OBJECT", "CHECKSUM", "DATASUM", "COMMENT"],
        ),
        (
            &["CHECKSUM= 'x'", object, "", "", ""],
            &["OBJECT", "CHECKSUM", "DATASUM", ""],
        ),
        (
            &["DATASUM = 'x'", object, "", "", ""],
            &["CHECKSUM", "DATASUM", "OBJECT", "", ""],
        ),
        (
            &["CHECKSUM= 'y'", "DATASUM = 'x'", object, ""],
            &["CHECKSUM", "DATASUM", "OBJECT", ""],
        ),
    ];
    for (given, expected) in cases {
        let mut cards = images(given);
        with_cards(&mut cards, 393_225, "2026-12-19T12:00:00");
        assert_eq!(keywords(&cards), expected, "{given:?}");
    }
    let mut cards = images(&[object]);
    with_cards(&mut cards, 393_225, "2026-12-19T12:00:00");
    assert_eq!(
        cards[2].trim_end(),
        "DATASUM = '393225  '           / data unit checksum updated 2026-12-19T12:00:00"
    );
    assert_eq!(
        text_card("CHECKSUM", "fk8cgh6afh6afh6a", "c"),
        "CHECKSUM= 'fk8cgh6afh6afh6a'   / c"
    );
}

/// The header `AstroPy` writes for `np.arange(6, dtype=np.int16).reshape(2, 3)` with
/// `checksum=True` at noon UTC on 2026-12-19: the same `CHECKSUM` comes out, and the HDU sums
/// to negative zero.
#[test]
fn a_header_sums_to_negative_zero() {
    let mut cards = images(&[
        "SIMPLE  =                    T / conforms to FITS standard",
        "BITPIX  =                   16 / array data type",
        "NAXIS   =                    2 / number of array dimensions",
        "NAXIS1  =                    3",
        "NAXIS2  =                    2",
        "EXTEND  =                    T",
    ]);
    let data: Vec<u8> = (0..6_i16).flat_map(i16::to_be_bytes).collect();
    let mut data_sum = Sum::default();
    data_sum.feed(&data);
    with_cards(&mut cards, data_sum.value(), "2026-12-19T12:00:00");
    cards.push("END".to_owned());
    let mut header = String::new();
    for card in &cards {
        push_card(&mut header, card);
    }
    header.push_str(&" ".repeat(BLOCK - header.len()));
    checksummed(&mut header, data_sum.value());
    assert_eq!(&header[6 * CARD + 10..6 * CARD + 28], "'fk8cgh6afh6afh6a'");
    let mut sum = Sum::default();
    sum.feed(header.as_bytes());
    assert_eq!(added(sum.value(), data_sum.value()), u32::MAX);
}

/// The time is written as `AstroPy` writes it, to the second.
#[test]
fn the_timestamp_has_astropys_form() {
    let now = timestamp();
    let bytes = now.as_bytes();
    assert_eq!(bytes.len(), 19, "{now}");
    for (at, byte) in bytes.iter().enumerate() {
        match at {
            4 | 7 => assert_eq!(*byte, b'-'),
            10 => assert_eq!(*byte, b'T'),
            13 | 16 => assert_eq!(*byte, b':'),
            _ => assert!(byte.is_ascii_digit(), "{now}"),
        }
    }
    assert!(now.as_str() > "2026-01-01T00:00:00");
}
