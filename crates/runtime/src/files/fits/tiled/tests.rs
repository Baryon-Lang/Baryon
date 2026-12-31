//! Tests of tile-compressed images: the image a compressed HDU's `Z` keywords describe,
//! and decoded pixels converted as a plain image's are.

use super::super::read_hdu;
use super::super::tests::{block, data, file};
use super::*;
use std::fs;

/// A file of an empty primary HDU and a compressed image of 3 by 2 `i16`s shifted by
/// `BZERO = 32768`, as `AstroPy` writes a `uint16` image, then a plain binary table.
fn compressed(test: &str) -> String {
    let path = file(test);
    let mut bytes = block(&[
        "SIMPLE  =                    T",
        "BITPIX  =                    8",
        "NAXIS   =                    0",
        "EXTEND  =                    T",
    ]);
    bytes.extend(block(&[
        "XTENSION= 'BINTABLE'           / binary table extension",
        "BITPIX  =                    8",
        "NAXIS   =                    2",
        "NAXIS1  =                    8",
        "NAXIS2  =                    1",
        "PCOUNT  =                    4",
        "GCOUNT  =                    1",
        "TFIELDS =                    1",
        "TTYPE1  = 'COMPRESSED_DATA'",
        "TFORM1  = '1PB(4)  '",
        "ZIMAGE  =                    T",
        "ZBITPIX =                   16",
        "ZNAXIS  =                    2",
        "ZNAXIS1 =                    3",
        "ZNAXIS2 =                    2",
        "ZTILE1  =                    3",
        "ZTILE2  =                    2",
        "ZCMPTYPE= 'GZIP_1  '",
        "BSCALE  =                    1",
        "BZERO   =                32768",
    ]));
    bytes.extend(data(&[0; 12]));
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
    path
}

#[test]
fn the_z_keywords_describe_the_image_and_a_negative_hdu_counts_from_the_end() {
    let path = compressed("described");
    assert_eq!(read_hdu(&path, -1), read_hdu(&path, 2));
    assert_eq!(read_hdu(&path, -3), read_hdu(&path, 0));
    let missing = read_hdu(&path, i64::MIN).unwrap_err();
    assert_eq!(
        missing.strerror,
        format!("there is no HDU {}; the file has 3", i64::MIN)
    );
    let table = read_hdu(&path, 1).unwrap();
    let image = table.tiled().unwrap().unwrap();
    assert_eq!(
        (image.bitpix, image.axes.clone(), image.size),
        (16, vec![3, 2], 12)
    );
    assert_eq!((image.bscale, image.bzero), (1.0, 32768.0));
    assert_eq!(image.cards, table.cards);
    assert_eq!(read_hdu(&path, 2).unwrap().tiled().unwrap(), None);
    assert_eq!(read_hdu(&path, 0).unwrap().tiled().unwrap(), None);
    fs::remove_file(path).unwrap();
}

/// An image of more than a band reads as the same numbers, up to its last, and gives the memory of
/// the decoded ones back: on Linux the whole pages in the middle are zeros afterwards.
#[test]
fn a_large_decoded_image_gives_its_memory_back_as_it_is_read() {
    let path = compressed("bands");
    let mut image = read_hdu(&path, 1).unwrap().tiled().unwrap().unwrap();
    let count = BAND * BUFFER / 2 + 77;
    image.axes = vec![count];
    image.size = 2 * count as u64;
    let number = |index: usize| u16::try_from(index % 65_521).unwrap();
    let mut decoded: Vec<u8> = (0..count)
        .flat_map(|index| (number(index) ^ 0x8000).to_ne_bytes())
        .collect();
    let mut elements = vec![0_u8; 2 * count];
    read_decoded(&path, &image, Pixel::U16, &mut elements, &mut decoded).unwrap();
    for (index, element) in elements.as_chunks::<2>().0.iter().enumerate() {
        assert_eq!(u16::from_ne_bytes(*element), number(index), "{index}");
    }
    if cfg!(target_os = "linux") {
        let middle = BAND * BUFFER / 4;
        assert!(
            decoded[middle..middle + BUFFER]
                .iter()
                .all(|&byte| byte == 0)
        );
    }
    fs::remove_file(path).unwrap();
}

/// An image of several pieces, which every core converts, reads as the same numbers one at a time:
/// scaled, and NaN where the number is the header's blank, wherever in a piece that is.
#[test]
fn a_long_decoded_image_converts_in_pieces() {
    let path = compressed("pieces");
    let mut image = read_hdu(&path, 1).unwrap().tiled().unwrap().unwrap();
    let count: u16 = 40_000;
    image.axes = vec![usize::from(count), 5];
    image.size = 5 * 2 * u64::from(count);
    (image.bscale, image.bzero, image.blank) = (0.25, 3.5, Some(-7));
    let blanks = [0, 255, 256, 32_767, 32_768, 199_999];
    let stored: Vec<i16> = (0..5 * usize::from(count))
        .map(
            |index| match i16::try_from(index % 30_011).unwrap() - 15_000 {
                _ if blanks.contains(&index) => -7,
                -7 => 8,
                number => number,
            },
        )
        .collect();
    let mut decoded: Vec<u8> = stored
        .iter()
        .flat_map(|value| value.to_ne_bytes())
        .collect();
    let mut doubles = vec![0_u8; 8 * stored.len()];
    read_decoded(&path, &image, Pixel::F64, &mut doubles, &mut decoded).unwrap();
    for (index, (element, number)) in doubles.as_chunks::<8>().0.iter().zip(&stored).enumerate() {
        let value = f64::from_ne_bytes(*element);
        if blanks.contains(&index) {
            assert!(value.is_nan(), "{index}");
        } else {
            let expected = f64::from(*number) * 0.25 + 3.5;
            assert_eq!(value.to_bits(), expected.to_bits(), "{index}");
        }
    }
    fs::remove_file(path).unwrap();
}

#[test]
fn decoded_pixels_convert_as_a_plain_image_s_do() {
    let path = compressed("decoded");
    let image = read_hdu(&path, 1).unwrap().tiled().unwrap().unwrap();
    let stored: [i16; 6] = [-32768, -1, 0, 1, 2, 32767];
    let mut decoded: Vec<u8> = stored
        .iter()
        .flat_map(|value| value.to_ne_bytes())
        .collect();
    let mut unsigned = [0_u8; 12];
    read_decoded(&path, &image, Pixel::U16, &mut unsigned, &mut decoded).unwrap();
    let values: Vec<u16> = unsigned
        .chunks_exact(2)
        .map(|pair| u16::from_ne_bytes([pair[0], pair[1]]))
        .collect();
    assert_eq!(values, [0, 32767, 32768, 32769, 32770, 65535]);
    let mut floats = [0_u8; 24];
    read_decoded(&path, &image, Pixel::F32, &mut floats, &mut decoded).unwrap();
    let first = f32::from_ne_bytes([floats[0], floats[1], floats[2], floats[3]]);
    assert_eq!(first.to_bits(), 0.0_f32.to_bits());
    let failure = read_decoded(&path, &image, Pixel::U16, &mut unsigned, &mut decoded[..10]);
    assert_eq!(
        failure.unwrap_err().strerror,
        "the tiles of the compressed FITS image decode to 10 bytes, not the 12 of the image"
    );
    let refused = read_decoded(&path, &image, Pixel::I16, &mut unsigned, &mut decoded);
    assert!(
        refused
            .unwrap_err()
            .strerror
            .contains("does not read as `i16`")
    );
    fs::remove_file(path).unwrap();
}

#[test]
fn z_keywords_that_describe_no_image_are_invalid() {
    let table = Hdu {
        cards: vec![
            "XTENSION= 'BINTABLE'".to_owned(),
            "ZIMAGE  =                    T".to_owned(),
            "ZBITPIX =                   12".to_owned(),
            "ZNAXIS  =                    0".to_owned(),
        ],
        offset: 0,
        bitpix: 8,
        axes: vec![8, 1],
        bscale: 1.0,
        bzero: 0.0,
        blank: None,
        size: 8,
    };
    assert_eq!(
        table.tiled().unwrap_err(),
        "the FITS header has BITPIX = 12, which the standard does not allow"
    );
}
