//! Tests that turning whole runs of numbers gives, bit for bit, what turning them one at a time
//! by the standard's definition gives.

use super::super::tests::file;
use super::super::{CHUNK, Pixel, read_image};
use super::*;
use std::fs;

/// Every type a program reads an image as.
const PIXELS: [Pixel; 10] = [
    Pixel::U8,
    Pixel::I8,
    Pixel::I16,
    Pixel::U16,
    Pixel::I32,
    Pixel::U32,
    Pixel::I64,
    Pixel::U64,
    Pixel::F32,
    Pixel::F64,
];

/// `count` bytes of no pattern, the same on every run.
fn bytes(count: usize) -> Vec<u8> {
    let mut state = 1_u64;
    let next = || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        state.to_be_bytes()[0]
    };
    std::iter::repeat_with(next).take(count).collect()
}

/// The image of `size` bytes of `bitpix`, scaled by `bscale` and `bzero`.
fn image(bitpix: i64, bscale: f64, bzero: f64, size: usize) -> Hdu {
    let width = usize::try_from(bitpix.unsigned_abs() / 8).unwrap();
    Hdu {
        cards: Vec::new(),
        offset: 0,
        bitpix,
        axes: vec![size / width],
        bscale,
        bzero,
        blank: None,
        size: size as u64,
    }
}

/// The value of the one number `stored`, of `hdu`'s image, as an `f32` and as an `f64`: a whole
/// number for an unsigned image, else `number * bscale + bzero` in each precision, a `BZERO` of 0
/// not added.
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    reason = "the float nearest the number is what is wanted"
)]
fn value(stored: &[u8], hdu: &Hdu) -> (f32, f64) {
    let whole = stored
        .iter()
        .fold(0_u64, |number, &byte| (number << 8) | u64::from(byte));
    let half = 1_i128 << (8 * stored.len() - 1);
    if hdu.unsigned() {
        let number = whole ^ (1 << (8 * stored.len() - 1));
        return (number as f32, number as f64);
    }
    let signed = i128::from(whole);
    let signed = if signed >= half && hdu.bitpix != 8 {
        signed - 2 * half
    } else {
        signed
    };
    let (single, double) = match hdu.bitpix {
        -32 => {
            let number = f32::from_bits(u32::try_from(whole).unwrap());
            (number, f64::from(number))
        }
        -64 => (f64::from_bits(whole) as f32, f64::from_bits(whole)),
        _ => (signed as f64 as f32, signed as f64),
    };
    if !hdu.scaled() {
        return (single, double);
    }
    let scaled = (single * hdu.bscale as f32, double * hdu.bscale);
    if hdu.bzero == 0.0 {
        return scaled;
    }
    (scaled.0 + hdu.bzero as f32, scaled.1 + hdu.bzero)
}

/// Every stored type, scaled in every way, reads as each float type as its numbers do one at a
/// time, in an image of more than one chunk that ends inside one.
#[test]
fn floats_are_those_of_each_number_alone() {
    let path = file("numbers");
    let stored = bytes(CHUNK * 2 + 48);
    fs::write(&path, &stored).unwrap();
    for bitpix in [8_i64, 16, 32, 64, -32, -64] {
        let middle = 2.0_f64.powi(i32::try_from(bitpix.unsigned_abs()).unwrap() - 1);
        for (bscale, bzero) in [(1.0, 0.0), (1.0, middle), (-0.1, 0.0), (2.5, -3.7)] {
            let hdu = image(bitpix, bscale, bzero, stored.len());
            let width = usize::try_from(bitpix.unsigned_abs() / 8).unwrap();
            let values: Vec<(f32, f64)> = stored
                .chunks_exact(width)
                .map(|number| value(number, &hdu))
                .collect();
            let mut singles = vec![0_u8; values.len() * 4];
            read_image(&path, &hdu, Pixel::F32, &mut singles).unwrap();
            let mut doubles = vec![0_u8; values.len() * 8];
            read_image(&path, &hdu, Pixel::F64, &mut doubles).unwrap();
            for (place, &(single, double)) in values.iter().enumerate() {
                let case = format!("{bitpix} {bscale} {bzero}: number {place}");
                let read = f32::from_ne_bytes(singles[place * 4..][..4].try_into().unwrap());
                let same = read.to_bits() == single.to_bits() || (read.is_nan() && single.is_nan());
                assert!(same, "{case}: {read}, not {single}");
                let read = f64::from_ne_bytes(doubles[place * 8..][..8].try_into().unwrap());
                let same = read.to_bits() == double.to_bits() || (read.is_nan() && double.is_nan());
                assert!(same, "{case}: {read}, not {double}");
            }
        }
    }
    fs::remove_file(path).unwrap();
}

/// Each type is stored big-endian, `BZERO` less than its value, and reads back as it was.
#[test]
fn every_type_is_stored_as_the_standard_says() {
    let elements = bytes(4800);
    for pixel in PIXELS {
        let mut stored = vec![0_u8; elements.len()];
        store(&elements, pixel, &mut stored);
        let flipped = u8::from(pixel.stored().1 != 0.0) << 7;
        for (element, number) in elements
            .chunks_exact(pixel.size())
            .zip(stored.chunks_exact(pixel.size()))
        {
            let mut wanted = element.to_vec();
            if cfg!(target_endian = "little") {
                wanted.reverse();
            }
            wanted[0] ^= flipped;
            assert_eq!(number, wanted, "{pixel:?}");
        }
        load(&mut stored, pixel);
        assert_eq!(stored, elements, "{pixel:?}");
    }
}
