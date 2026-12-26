//! Tests of FITS files: the cards written are `AstroPy`'s (8.0.2), and the files read are written
//! by these tests under the system's temporary directory, block by block as the standard lays
//! them out.

use super::*;
use std::fs;

/// A path for one test's file, named after it and this process.
pub(super) fn file(test: &str) -> String {
    let path = std::env::temp_dir().join(format!("baryon-fits-{}-{test}.fits", std::process::id()));
    path.to_str().unwrap().to_owned()
}

/// A header of `cards` and `END`, padded with blank cards to a whole block.
pub(super) fn block(cards: &[&str]) -> Vec<u8> {
    let mut text = String::new();
    for card in cards.iter().chain(&["END"]) {
        push_card(&mut text, card);
    }
    let size = usize::try_from(padded(text.len() as u64)).unwrap();
    text.push_str(&" ".repeat(size - text.len()));
    text.into_bytes()
}

/// `data` padded with zeros to a whole block.
pub(super) fn data(bytes: &[u8]) -> Vec<u8> {
    let mut bytes = bytes.to_vec();
    bytes.resize(usize::try_from(padded(bytes.len() as u64)).unwrap(), 0);
    bytes
}

#[test]
fn mandatory_cards_are_astropys() {
    let cards = mandatory(Pixel::U16, &[3, 2]);
    let trimmed: Vec<&str> = cards.iter().map(|card| card.trim_end()).collect();
    assert_eq!(
        trimmed,
        [
            "SIMPLE  =                    T / conforms to FITS standard",
            "BITPIX  =                   16 / array data type",
            "NAXIS   =                    2 / number of array dimensions",
            "NAXIS1  =                    3",
            "NAXIS2  =                    2",
            "EXTEND  =                    T",
            "BSCALE  =                    1",
            "BZERO   =                32768",
        ]
    );
    assert!(cards.iter().all(|card| card.len() == CARD));
    let shifted = mandatory(Pixel::U64, &[1]);
    assert_eq!(shifted[6].trim_end(), "BZERO   =  9223372036854775808");
    assert_eq!(
        mandatory(Pixel::I8, &[1])[6].trim_end(),
        "BZERO   =                 -128"
    );
    assert_eq!(mandatory(Pixel::F32, &[1]).len(), 5);
}

#[test]
fn an_extension_is_found_past_the_primary_hdu() {
    let path = file("extension");
    let mut bytes = block(&[
        "SIMPLE  =                    T",
        "BITPIX  =                   16",
        "NAXIS   =                    1",
        "NAXIS1  =                    3",
        "EXTEND  =                    T",
    ]);
    bytes.extend(data(&[0, 1, 0, 2, 0, 3]));
    bytes.extend(block(&[
        "XTENSION= 'IMAGE   '           / Image extension",
        "BITPIX  =                  -32",
        "NAXIS   =                    2",
        "NAXIS1  =                    2",
        "NAXIS2  =                    1",
        "PCOUNT  =                    0",
        "GCOUNT  =                    1",
        "BSCALE  =               2.0D+0 / a D exponent",
        "OBJECT  = 'M31 / core'",
    ]));
    bytes.extend(data(&[0x3f, 0xc0, 0, 0, 0xc0, 0x20, 0, 0]));
    fs::write(&path, &bytes).unwrap();
    let hdu = read_hdu(&path, 1).unwrap();
    assert_eq!(hdu.offset, 3 * BLOCK as u64);
    assert_eq!(
        (hdu.bitpix, hdu.axes.clone(), hdu.size),
        (-32, vec![2, 1], 8)
    );
    assert_eq!((hdu.bscale, hdu.bzero), (2.0, 0.0));
    assert_eq!(hdu.cards.len(), 9);
    assert!(hdu.cards[8].starts_with("OBJECT  = 'M31 / core'"));
    assert_eq!(hdu.not_image(), None);
    let mut memory = [0_u8; 16];
    read_image(&path, &hdu, Pixel::F64, &mut memory).unwrap();
    assert_eq!(memory[..8], 3.0_f64.to_ne_bytes());
    assert_eq!(memory[8..], (-5.0_f64).to_ne_bytes());
    let missing = read_hdu(&path, 2).unwrap_err();
    assert_eq!(missing.kind, ErrorKind::InvalidData);
    assert_eq!(missing.strerror, "there is no HDU 2; the file has 2");
    fs::remove_file(path).unwrap();
}

#[test]
fn a_table_is_named_not_read() {
    let path = file("table");
    let mut bytes = block(&[
        "SIMPLE  =                    T",
        "BITPIX  =                    8",
        "NAXIS   =                    0",
        "EXTEND  =                    T",
        "LONGSTR = 'the first part of a string &'",
        "CONTINUE  'and the rest of it'",
    ]);
    bytes.extend(block(&[
        "XTENSION= 'BINTABLE'           / binary table extension",
        "BITPIX  =                    8",
        "NAXIS   =                    2",
        "NAXIS1  =                    8",
        "NAXIS2  =                    1",
        "PCOUNT  =                    0",
        "GCOUNT  =                    1",
        "TFIELDS =                    1",
    ]));
    bytes.extend(data(&[0; 8]));
    fs::write(&path, &bytes).unwrap();
    let primary = read_hdu(&path, 0).unwrap();
    assert_eq!(primary.not_image(), None);
    let table = read_hdu(&path, 1).unwrap();
    assert_eq!(table.not_image().as_deref(), Some("a binary table"));
    fs::remove_file(path).unwrap();
}

#[test]
fn integers_read_as_stored_or_shifted_and_floats_scale_as_astropy_does() {
    let path = file("integers");
    let mut bytes = block(&[
        "SIMPLE  =                    T",
        "BITPIX  =                   16",
        "NAXIS   =                    1",
        "NAXIS1  =                    3",
        "BSCALE  =                    1",
        "BZERO   =                32768",
    ]);
    bytes.extend(data(&[0x80, 0, 0x7f, 0xff, 0x1c, 0x40]));
    fs::write(&path, &bytes).unwrap();
    let hdu = read_hdu(&path, 0).unwrap();
    let mut unsigned = [0_u8; 6];
    read_image(&path, &hdu, Pixel::U16, &mut unsigned).unwrap();
    let values: Vec<u16> = unsigned
        .chunks_exact(2)
        .map(|pair| u16::from_ne_bytes([pair[0], pair[1]]))
        .collect();
    assert_eq!(values, [0, 65535, 40000]);
    let mut floats = [0_u8; 12];
    read_image(&path, &hdu, Pixel::F32, &mut floats).unwrap();
    assert_eq!(floats[4..8], 65535.0_f32.to_ne_bytes());
    let mut signed = [0_u8; 6];
    let failure = read_image(&path, &hdu, Pixel::I16, &mut signed).unwrap_err();
    assert_eq!(failure.kind, ErrorKind::InvalidData);
    assert_eq!(
        failure.strerror,
        "the FITS image has BITPIX = 16 with BSCALE = 1 and BZERO = 32768, which does not read \
         as `i16`; read it as a float array"
    );
    fs::remove_file(path).unwrap();
}

/// `AstroPy` reads an unsigned image as whole numbers, so 1 and 5 stay 1 and 5 as floats; adding
/// `BZERO` as a float gave 0 for both (issue #2052).
#[test]
fn small_unsigned_numbers_keep_their_digits_as_floats() {
    let path = file("unsigned");
    let cases = [
        (
            "BITPIX  =                   32",
            "BZERO   =           2147483648",
            4,
        ),
        (
            "BITPIX  =                   64",
            "BZERO   =  9223372036854775808",
            8,
        ),
    ];
    for (bitpix, bzero, width) in cases {
        let mut bytes = block(&[
            "SIMPLE  =                    T",
            bitpix,
            "NAXIS   =                    1",
            "NAXIS1  =                    3",
            bzero,
        ]);
        // 0, 1 and 5 less half the unsigned range: the top bit set, and the number below it.
        let mut stored = vec![0_u8; 3 * width];
        for (place, number) in [0_u8, 1, 5].into_iter().enumerate() {
            stored[place * width] = 0x80;
            stored[place * width + width - 1] = number;
        }
        bytes.extend(data(&stored));
        fs::write(&path, &bytes).unwrap();
        let hdu = read_hdu(&path, 0).unwrap();
        let mut doubles = [0_u8; 24];
        read_image(&path, &hdu, Pixel::F64, &mut doubles).unwrap();
        assert_eq!(
            doubles[..],
            [0.0_f64, 1.0, 5.0].map(f64::to_ne_bytes).concat()
        );
        let mut singles = [0_u8; 12];
        read_image(&path, &hdu, Pixel::F32, &mut singles).unwrap();
        assert_eq!(
            singles[..],
            [0.0_f32, 1.0, 5.0].map(f32::to_ne_bytes).concat()
        );
    }
    fs::remove_file(path).unwrap();
}

/// A pixel stored as `BLANK` is missing: NaN as a float, whatever the scaling, and its stored
/// number as an integer. A `BLANK` that is not a whole number is passed over, as `AstroPy` does.
#[test]
fn a_missing_pixel_reads_as_nan() {
    let path = file("blank");
    let cases = [
        (
            "BLANK   =               -32768",
            "BSCALE  =                  1.0",
            [1.0, f64::NAN],
        ),
        (
            "BLANK   =               -32768",
            "BSCALE  =                  2.0",
            [2.0, f64::NAN],
        ),
        (
            "BLANK   =             -32768.0",
            "BSCALE  =                  1.0",
            [1.0, -32768.0],
        ),
    ];
    for (blank, bscale, wanted) in cases {
        let mut bytes = block(&[
            "SIMPLE  =                    T",
            "BITPIX  =                   16",
            "NAXIS   =                    1",
            "NAXIS1  =                    2",
            blank,
            bscale,
        ]);
        bytes.extend(data(&[0, 1, 0x80, 0]));
        fs::write(&path, &bytes).unwrap();
        let hdu = read_hdu(&path, 0).unwrap();
        let mut floats = [0_u8; 16];
        read_image(&path, &hdu, Pixel::F64, &mut floats).unwrap();
        assert_eq!(floats[..], wanted.map(f64::to_ne_bytes).concat());
        if bscale.ends_with("1.0") {
            let mut whole = [0_u8; 4];
            read_image(&path, &hdu, Pixel::I16, &mut whole).unwrap();
            assert_eq!(whole[..], [1_i16, -32768].map(i16::to_ne_bytes).concat());
        }
    }
    fs::remove_file(path).unwrap();
}

#[test]
fn what_is_not_fits_is_invalid_data() {
    let cases: [(&str, Vec<u8>, &str); 11] = [
        ("zipped", vec![0x1f, 0x8b, 8, 0], ZIPPED),
        (
            "zipped whole",
            [&[0x1f, 0x8b][..], &[8; BLOCK]].concat(),
            ZIPPED,
        ),
        (
            "text",
            b"1.5 2.5\n".to_vec(),
            "the file is not a FITS file: it does not start with SIMPLE",
        ),
        (
            "short",
            b"SIMPLE  =                    T".to_vec(),
            "the file ends inside a FITS header",
        ),
        (
            "simple",
            block(&["NAXIS   =                    0"]),
            "the file is not a FITS file: it does not start with SIMPLE",
        ),
        (
            "bitpix",
            block(&[
                "SIMPLE  =                    T",
                "BITPIX  =                   12",
            ]),
            "the FITS header has BITPIX = 12, which the standard does not allow",
        ),
        (
            "axes",
            block(&[
                "SIMPLE  =                    T",
                "BITPIX  =                    8",
                "NAXIS   =                    2",
                "NAXIS1  =        1099511627776",
                "NAXIS2  =        1099511627776",
            ]),
            "the FITS header describes more data than a file can hold",
        ),
        (
            "bytes",
            block(&[
                "SIMPLE  =                    T",
                "BITPIX  =                   64",
                "NAXIS   =                    1",
                "NAXIS1  =  9223372036854775807",
            ]),
            "the FITS header describes more data than a file can hold",
        ),
        (
            "padding",
            block(&[
                "SIMPLE  =                    T",
                "BITPIX  =                    8",
                "NAXIS   =                    1",
                "NAXIS1  =  9223372036854775807",
                "PCOUNT  =  9223372036854775807",
            ]),
            "the FITS header describes more data than a file can hold",
        ),
        // No FITS number is a word; `AstroPy` 8.0.3 refuses both files (roadmap 1.9.1405).
        (
            "scale",
            block(&[
                "SIMPLE  =                    T",
                "BITPIX  =                  -64",
                "NAXIS   =                    0",
                "BSCALE  =                  nan",
            ]),
            "the FITS keyword BSCALE is not a number: nan",
        ),
        (
            "zero",
            block(&[
                "SIMPLE  =                    T",
                "BITPIX  =                  -64",
                "NAXIS   =                    0",
                "BZERO   =                 -INF",
            ]),
            "the FITS keyword BZERO is not a number: -INF",
        ),
    ];
    for (name, bytes, message) in cases {
        let path = file(name);
        fs::write(&path, bytes).unwrap();
        let failure = read_hdu(&path, 0).unwrap_err();
        assert_eq!(failure.kind, ErrorKind::InvalidData, "{name}");
        assert_eq!(failure.strerror, message, "{name}");
        fs::remove_file(path).unwrap();
    }
}

#[test]
fn a_written_file_is_whole_blocks_and_reads_back() {
    let path = file("written");
    let cards = vec![
        format!("{:<80}", "OBJECT  = 'M31     '"),
        format!("{:<80}", "NAXIS   =                    7"),
    ];
    let values = [1.5_f32, -2.0];
    write(
        &path,
        Pixel::F32,
        &[2],
        Some(&cards),
        (false, false),
        |writer| {
            for value in values {
                writer.write_all(&value.to_be_bytes())?;
            }
            Ok(8)
        },
    )
    .unwrap();
    let bytes = fs::read(&path).unwrap();
    assert_eq!(bytes.len(), 2 * BLOCK);
    let hdu = read_hdu(&path, 0).unwrap();
    assert_eq!((hdu.bitpix, hdu.axes.clone()), (-32, vec![2]));
    assert_eq!(
        hdu.cards.len(),
        5,
        "the program's NAXIS card is dropped, and EXTEND is written only without a header"
    );
    assert!(hdu.cards[4].starts_with("OBJECT  = 'M31     '"));
    let again = write(
        &path,
        Pixel::F32,
        &[2],
        Some(&cards),
        (false, false),
        |_| Ok(0),
    )
    .unwrap_err();
    assert_eq!(again.kind, ErrorKind::FileExists);
    fs::remove_file(path).unwrap();
}

#[test]
fn an_f32_image_read_as_f32_keeps_its_bits() {
    // A signalling NaN, as `numpy` and `AstroPy` keep it: widened to an `f64` it came back
    // quiet, `0x7FEA_A9DE`.
    let path = file("signalling");
    let mut bytes = block(&[
        "SIMPLE  =                    T",
        "BITPIX  =                  -32",
        "NAXIS   =                    1",
        "NAXIS1  =                    2",
    ]);
    bytes.extend(data(&[0x7f, 0xaa, 0xa9, 0xde, 0x3f, 0xc0, 0, 0]));
    fs::write(&path, &bytes).unwrap();
    let hdu = read_hdu(&path, 0).unwrap();
    let mut floats = [0_u8; 8];
    read_image(&path, &hdu, Pixel::F32, &mut floats).unwrap();
    let bits: Vec<u32> = floats
        .chunks_exact(4)
        .map(|word| u32::from_ne_bytes(word.try_into().unwrap()))
        .collect();
    assert_eq!(bits, [0x7FAA_A9DE, 1.5_f32.to_bits()]);
}

#[test]
fn an_image_larger_than_its_file_is_refused_before_memory_is_asked_for() {
    // Neon's 2,880-byte file names 10**11 bytes of image; a negative PCOUNT or GCOUNT counts
    // nothing (roadmap 1.9.999, issue #1249).
    let path = file("huge-image");
    let huge = [
        "SIMPLE  =                    T",
        "BITPIX  =                    8",
    ];
    let mut cards = huge.to_vec();
    cards.extend([
        "NAXIS   =                    1",
        "NAXIS1  =         100000000000",
    ]);
    fs::write(&path, block(&cards)).unwrap();
    let hdu = read_hdu(&path, 0).unwrap();
    let failure = image_in_file(&path, &hdu).unwrap_err();
    assert_eq!(failure.kind, ErrorKind::InvalidData);
    assert_eq!(failure.strerror, "the file ends inside the FITS image");
    let mut cards = huge.to_vec();
    cards.extend([
        "NAXIS   =                    1",
        "NAXIS1  =                    3",
    ]);
    let mut written = block(&cards);
    written.extend(data(&[1, 2, 3]));
    fs::write(&path, &written).unwrap();
    image_in_file(&path, &read_hdu(&path, 0).unwrap()).unwrap();
    for keyword in [
        "PCOUNT  =                  -10",
        "GCOUNT  =                   -1",
    ] {
        let mut negative = cards.clone();
        negative.push(keyword);
        fs::write(&path, block(&negative)).unwrap();
        let failure = read_hdu(&path, 0).unwrap_err();
        assert_eq!(failure.kind, ErrorKind::InvalidData);
        let (name, count) = keyword.split_once('=').unwrap();
        assert_eq!(
            failure.strerror,
            format!("the FITS header has {} = {}", name.trim_end(), count.trim())
        );
    }
    fs::remove_file(&path).unwrap();
}

#[test]
fn a_string_value_keeps_the_slashes_inside_its_quotes() {
    let cards: Vec<String> = [
        "EXTNAME = 'A/B'              / the name",
        "OBJECT  = 'it''s / here'",
        "NAXIS   =                    2 / axes",
        "OPEN    = 'never closed / at all",
    ]
    .iter()
    .map(|card| (*card).to_owned())
    .collect();
    assert_eq!(value(&cards, "EXTNAME"), Some("'A/B'"));
    assert_eq!(value(&cards, "OBJECT"), Some("'it''s / here'"));
    assert_eq!(value(&cards, "NAXIS"), Some("2"));
    assert_eq!(value(&cards, "OPEN"), Some("'never closed / at all"));
}

#[test]
fn a_header_without_axes_has_no_data_whatever_its_pcount() {
    let path = file("no-axes");
    let bytes = block(&[
        "SIMPLE  =                    T",
        "BITPIX  =                    8",
        "NAXIS   =                    0",
        "PCOUNT  =                    3",
    ]);
    fs::write(&path, bytes).unwrap();
    assert_eq!(read_hdu(&path, 0).unwrap().size, 0);
    fs::remove_file(path).unwrap();
}
