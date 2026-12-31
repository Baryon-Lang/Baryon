//! Runs of a FITS image's numbers turned from the big-endian form a file stores into a program's
//! elements, and back. The type of a run is settled before its loop starts, so each loop does one
//! thing to numbers of one size and the compiler turns several of them at a time (roadmap
//! 4.2.5.7).

use super::{Hdu, Pixel};

/// Writes into `stored` the numbers `elements`, `pixel`s in the machine's byte order, as a FITS
/// file holds them: big-endian, with the top bit flipped where `BZERO` shifts the type, which
/// takes 2 to the power of its width less one from an unsigned number and adds 128 to an `i8`.
/// The two slices are of one length, a whole number of elements.
pub(crate) fn store(elements: &[u8], pixel: Pixel, stored: &mut [u8]) {
    let shifted = pixel.stored().1 != 0.0;
    match pixel.size() {
        1 => each(elements, stored, |[byte]| [byte ^ (u8::from(shifted) << 7)]),
        2 => each(elements, stored, |bytes| {
            (u16::from_ne_bytes(bytes) ^ (u16::from(shifted) << 15)).to_be_bytes()
        }),
        4 => each(elements, stored, |bytes| {
            (u32::from_ne_bytes(bytes) ^ (u32::from(shifted) << 31)).to_be_bytes()
        }),
        _ => each(elements, stored, |bytes| {
            (u64::from_ne_bytes(bytes) ^ (u64::from(shifted) << 63)).to_be_bytes()
        }),
    }
}

/// Turns `elements`, which hold numbers as a FITS file stores `pixel`s, into `pixel`s in the
/// machine's byte order, where they lie: [`store`] undone.
pub(super) fn load(elements: &mut [u8], pixel: Pixel) {
    let shifted = pixel.stored().1 != 0.0;
    match pixel.size() {
        1 => {
            for byte in elements {
                *byte ^= u8::from(shifted) << 7;
            }
        }
        2 => {
            for number in elements.as_chunks_mut().0 {
                let value = u16::from_be_bytes(*number) ^ (u16::from(shifted) << 15);
                *number = value.to_ne_bytes();
            }
        }
        4 => {
            for number in elements.as_chunks_mut().0 {
                let value = u32::from_be_bytes(*number) ^ (u32::from(shifted) << 31);
                *number = value.to_ne_bytes();
            }
        }
        _ => {
            for number in elements.as_chunks_mut().0 {
                let value = u64::from_be_bytes(*number) ^ (u64::from(shifted) << 63);
                *number = value.to_ne_bytes();
            }
        }
    }
}

/// Writes into `target` the numbers of `width` bytes in `source` with their bytes the other way
/// round: from the machine's order to a file's where the machine is little-endian.
pub(super) fn reversed(source: &[u8], width: usize, target: &mut [u8]) {
    match width {
        1 => target.copy_from_slice(source),
        2 => each(source, target, |bytes| {
            u16::from_ne_bytes(bytes).swap_bytes().to_ne_bytes()
        }),
        4 => each(source, target, |bytes| {
            u32::from_ne_bytes(bytes).swap_bytes().to_ne_bytes()
        }),
        _ => each(source, target, |bytes| {
            u64::from_ne_bytes(bytes).swap_bytes().to_ne_bytes()
        }),
    }
}

/// Writes into `elements` the numbers of `hdu`'s image in `stored`, as elements of `pixel`, a
/// float type, with `BSCALE` and `BZERO` applied as `AstroPy` applies them: in the precision of
/// the result, `number * bscale + bzero`.
///
/// `AstroPy` reads an [`Hdu::unsigned`] image as whole numbers instead: adding `BZERO` as a float
/// would drop the digits of a small number next to 2**63, or 2**31 in an `f32` (issue #2052).
/// Flipping the top bit adds it exactly.
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    reason = "the float nearest the number is what `AstroPy`'s conversion gives"
)]
pub(super) fn floats(stored: &[u8], hdu: &Hdu, pixel: Pixel, elements: &mut [u8]) {
    if hdu.unsigned() {
        // `BZERO` is half the type's range, so adding it flips the top bit.
        return match hdu.bitpix {
            16 => plain(stored, pixel, elements, |bytes| {
                let number = u16::from_be_bytes(bytes) ^ (1 << 15);
                (f32::from(number), f64::from(number))
            }),
            32 => plain(stored, pixel, elements, |bytes| {
                let number = u32::from_be_bytes(bytes) ^ (1 << 31);
                (number as f32, f64::from(number))
            }),
            _ => plain(stored, pixel, elements, |bytes| {
                let number = u64::from_be_bytes(bytes) ^ (1 << 63);
                (number as f32, number as f64)
            }),
        };
    }
    match hdu.bitpix {
        8 => scaled(stored, hdu, pixel, elements, |[byte]| {
            (f32::from(byte), f64::from(byte))
        }),
        16 => scaled(stored, hdu, pixel, elements, |bytes| {
            let number = i16::from_be_bytes(bytes);
            (f32::from(number), f64::from(number))
        }),
        32 => scaled(stored, hdu, pixel, elements, |bytes| {
            let number = i32::from_be_bytes(bytes);
            (number as f32, f64::from(number))
        }),
        // An `f32` of a 64-bit integer goes through the nearest `f64`, as it always has here.
        64 => scaled(stored, hdu, pixel, elements, |bytes| {
            let number = i64::from_be_bytes(bytes) as f64;
            (number as f32, number)
        }),
        -32 => scaled(stored, hdu, pixel, elements, |bytes| {
            let number = f32::from_be_bytes(bytes);
            (number, f64::from(number))
        }),
        _ => scaled(stored, hdu, pixel, elements, |bytes| {
            let number = f64::from_be_bytes(bytes);
            (number as f32, number)
        }),
    }
}

/// [`floats`] of an image that is not unsigned, whose stored `W` bytes `number` turns into an
/// `f32` and an `f64`.
fn scaled<const W: usize>(
    stored: &[u8],
    hdu: &Hdu,
    pixel: Pixel,
    elements: &mut [u8],
    number: impl Fn([u8; W]) -> (f32, f64),
) {
    if !hdu.scaled() {
        return plain(stored, pixel, elements, number);
    }
    let scale = hdu.bscale;
    // `AstroPy` does not add a `BZERO` of 0, which would turn a -0 into 0. Adding -0 changes no
    // number, so it stands for that here.
    let zero = if hdu.bzero == 0.0 { -0.0 } else { hdu.bzero };
    #[allow(
        clippy::cast_possible_truncation,
        reason = "`AstroPy` scales in the precision of the result"
    )]
    let (scale_single, zero_single) = (scale as f32, zero as f32);
    plain(stored, pixel, elements, |bytes| {
        let (single, double) = number(bytes);
        (single * scale_single + zero_single, double * scale + zero)
    });
}

/// Writes into `elements` the first of what `number` gives for each `W` bytes of `stored` when
/// `pixel` is `f32`, and the second for `f64`.
fn plain<const W: usize>(
    stored: &[u8],
    pixel: Pixel,
    elements: &mut [u8],
    number: impl Fn([u8; W]) -> (f32, f64),
) {
    if pixel == Pixel::F32 {
        each(stored, elements, |bytes| number(bytes).0.to_ne_bytes());
    } else {
        each(stored, elements, |bytes| number(bytes).1.to_ne_bytes());
    }
}

/// Writes into `target`, for each `W` bytes of `source`, the `S` bytes `turned` gives.
fn each<const W: usize, const S: usize>(
    source: &[u8],
    target: &mut [u8],
    turned: impl Fn([u8; W]) -> [u8; S],
) {
    let numbers = source.as_chunks().0;
    for (element, number) in target.as_chunks_mut().0.iter_mut().zip(numbers) {
        *element = turned(*number);
    }
}

#[cfg(test)]
mod tests;
