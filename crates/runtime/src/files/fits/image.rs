//! The pixels of a FITS image: checking that the file holds them all, then reading them a chunk
//! at a time and converting each number from the big-endian type `BITPIX` names to the element
//! type the program asked for, applying `BSCALE` and `BZERO`. Split from the parent module,
//! which finds the HDU; the tile-compressed reader (`tiled`) converts decoded pixels the same
//! way.

use super::{BUFFER, ErrorKind, Hdu, OsFailure, Pixel, Source};
use std::io::{self, Read, Seek, SeekFrom};
use std::ops::Add;

/// Checks that the file at `path` holds every byte of `hdu`'s image, before memory is asked
/// for it: a header of 2,880 bytes can name an image of 800 GB, which ended the program when
/// the reader asked for that much (roadmap 1.9.999, Neon's issue #1249).
///
/// # Errors
///
/// Fails as the operating system does, and with `INVALID_DATA` when the file ends before the
/// image does.
pub(crate) fn image_in_file<'a>(source: impl Into<Source<'a>>, hdu: &Hdu) -> Result<(), OsFailure> {
    let source = source.into();
    let path = source.path();
    let (_, length) = source.open()?;
    let end = hdu
        .axes
        .iter()
        .try_fold(hdu.bitpix.unsigned_abs() / 8, |bytes, &axis| {
            bytes.checked_mul(axis as u64)
        })
        .and_then(|bytes| bytes.checked_add(hdu.offset));
    if end.is_some_and(|end| end <= length) {
        Ok(())
    } else {
        Err(OsFailure::new(
            ErrorKind::InvalidData,
            "the file ends inside the FITS image".to_owned(),
            path,
        ))
    }
}

/// Reads the image of `hdu`, in the file `source`, into `memory`, as elements of `pixel`,
/// after checking that the image fits them: the type stored or its unsigned form with `BZERO`
/// for an integer type, any image for a float type, with `BSCALE` and `BZERO` applied as
/// `AstroPy` applies them, in the precision of the type asked for. `memory` holds
/// `elements * pixel.size()` bytes, where `elements` is the image's size.
///
/// # Errors
///
/// Fails as the operating system does, and with `INVALID_DATA` when the image does not fit
/// `pixel` or the file ends before the image does.
pub(crate) fn read_image<'a>(
    source: impl Into<Source<'a>>,
    hdu: &Hdu,
    pixel: Pixel,
    memory: &mut [u8],
) -> Result<(), OsFailure> {
    let source = source.into();
    let path = source.path();
    let failed = |error: io::Error| OsFailure::from_io(&error, path);
    let invalid = |message: String| OsFailure::new(ErrorKind::InvalidData, message, path);
    let width = fitting(hdu, pixel).map_err(invalid)?;
    let (mut file, _) = source.open()?;
    file.seek(SeekFrom::Start(hdu.offset)).map_err(failed)?;
    let mut stored = vec![0_u8; BUFFER - BUFFER % width];
    let per_chunk = stored.len() / width * pixel.size();
    for elements in memory.chunks_mut(per_chunk) {
        let stored = &mut stored[..elements.len() / pixel.size() * width];
        file.read_exact(stored).map_err(|error| {
            if error.kind() == io::ErrorKind::UnexpectedEof {
                invalid("the file ends inside the FITS image".to_owned())
            } else {
                failed(error)
            }
        })?;
        converted(stored, width, hdu, pixel, elements);
    }
    Ok(())
}

/// Writes into `elements` the values of the stored big-endian numbers `stored`, each `width`
/// bytes of `hdu`'s `BITPIX`, as elements of `pixel`, which [`fitting`] has checked fit it.
/// Plain and decoded reads both convert through here, a chunk at a time, so [`convert`] has
/// one caller and is inlined into this loop.
pub(super) fn converted(stored: &[u8], width: usize, hdu: &Hdu, pixel: Pixel, elements: &mut [u8]) {
    if hdu.unsigned() && matches!(pixel, Pixel::F32 | Pixel::F64) {
        unsigned_floats(stored, width, pixel, elements);
    } else {
        for (element, number) in elements
            .chunks_exact_mut(pixel.size())
            .zip(stored.chunks_exact(width))
        {
            convert(number, hdu, pixel, element);
        }
    }
    if let Some(blank) = hdu.blank {
        blanked(stored, width, blank, pixel, elements);
    }
}

/// Makes NaN of each float of `elements` whose stored number in `stored`, before any scaling, is
/// `blank`, the header's `BLANK`: a missing pixel, as in `AstroPy` (issue #2054). An integer has no
/// NaN and keeps its number. A pass of its own, so an image without `BLANK` pays nothing for it.
fn blanked(stored: &[u8], width: usize, blank: i64, pixel: Pixel, elements: &mut [u8]) {
    // The last `width` bytes of the blank's own big-endian form are what the file stores for it,
    // when the type can hold it at all.
    let limit = 1_i128 << (8 * width - 1);
    let held = if width == 1 {
        (0..2 * limit).contains(&i128::from(blank))
    } else {
        (-limit..limit).contains(&i128::from(blank))
    };
    if !held {
        return;
    }
    let bytes = blank.to_be_bytes();
    let number = &bytes[8 - width..];
    for (element, _) in elements
        .chunks_exact_mut(pixel.size())
        .zip(stored.chunks_exact(width))
        .filter(|(_, candidate)| *candidate == number)
    {
        match pixel {
            Pixel::F32 => element.copy_from_slice(&f32::NAN.to_ne_bytes()),
            Pixel::F64 => element.copy_from_slice(&f64::NAN.to_ne_bytes()),
            _ => {}
        }
    }
}

/// The size in bytes of one stored number of `hdu`'s image, after checking that the image
/// reads as elements of `pixel`, as [`read_image`] describes; the error is the message of the
/// `INVALID_DATA` failure.
pub(super) fn fitting(hdu: &Hdu, pixel: Pixel) -> Result<usize, String> {
    let float = matches!(pixel, Pixel::F32 | Pixel::F64);
    if !float
        && (pixel.stored() != (hdu.bitpix, hdu.bzero) || hdu.bscale.to_bits() != 1.0_f64.to_bits())
    {
        let scaling = if hdu.scaled() {
            format!(" with BSCALE = {} and BZERO = {}", hdu.bscale, hdu.bzero)
        } else {
            String::new()
        };
        return Err(format!(
            "the FITS image has BITPIX = {}{scaling}, which does not read as `{}`; read it as a \
             float array",
            hdu.bitpix,
            pixel.name()
        ));
    }
    Ok(usize::try_from(hdu.bitpix.unsigned_abs() / 8).unwrap_or(8))
}

/// `value`, a pixel times `BSCALE`, plus `zero`, `hdu`'s `BZERO` in the pixel's precision. A
/// `BZERO` of 0 is not added, as in `AstroPy`: adding it would turn a -0 into 0.
fn shifted<T: Add<Output = T>>(value: T, zero: T, hdu: &Hdu) -> T {
    if hdu.bzero == 0.0 {
        value
    } else {
        value + zero
    }
}

/// Writes into `elements` the unsigned numbers of `stored`, `width` bytes each of an
/// [`Hdu::unsigned`] image, as elements of `pixel`, a float type. `AstroPy` reads such an image as
/// whole numbers; adding `BZERO` as a float would drop the digits of a small number next to 2**63,
/// or 2**31 in an `f32` (issue #2052). Flipping the top bit adds it exactly. A loop of its own, so
/// other images pay nothing for it.
fn unsigned_floats(stored: &[u8], width: usize, pixel: Pixel, elements: &mut [u8]) {
    let shift = 1_u64 << (8 * width - 1);
    for (element, number) in elements
        .chunks_exact_mut(pixel.size())
        .zip(stored.chunks_exact(width))
    {
        let mut bytes = [0_u8; 8];
        bytes[8 - width..].copy_from_slice(number);
        let whole = u64::from_be_bytes(bytes) ^ shift;
        #[allow(
            clippy::cast_precision_loss,
            reason = "the float nearest the number is what `AstroPy`'s conversion gives"
        )]
        if pixel == Pixel::F32 {
            element.copy_from_slice(&(whole as f32).to_ne_bytes());
        } else {
            element.copy_from_slice(&(whole as f64).to_ne_bytes());
        }
    }
}

/// Writes into `element` the value of one stored big-endian number `stored`, of `hdu`'s
/// `BITPIX`, as an element of `pixel`, which `read_image` has checked fits it.
fn convert(stored: &[u8], hdu: &Hdu, pixel: Pixel, element: &mut [u8]) {
    let mut bytes = [0_u8; 8];
    bytes[..stored.len()].copy_from_slice(stored);
    // The stored number as the widest type of its kind; an integer as its bits, so the
    // unsigned forms come out of the same bits with the top bit flipped, as `BZERO` shifts them.
    let (integer, float) = match hdu.bitpix {
        8 => (i64::from(bytes[0]), f64::from(bytes[0])),
        16 => {
            let value = i16::from_be_bytes([bytes[0], bytes[1]]);
            (i64::from(value), f64::from(value))
        }
        32 => {
            let value = i32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
            (i64::from(value), f64::from(value))
        }
        64 => {
            let value = i64::from_be_bytes(bytes);
            #[allow(clippy::cast_precision_loss, reason = "AstroPy converts the same way")]
            (value, value as f64)
        }
        -32 => (
            0,
            f64::from(f32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])),
        ),
        _ => (0, f64::from_be_bytes(bytes)),
    };
    let scaled = hdu.scaled();
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "each integer keeps its bits, as the checked BITPIX and BZERO promise"
    )]
    match pixel {
        Pixel::U8 => element.copy_from_slice(&[integer as u8]),
        Pixel::I8 => element.copy_from_slice(&((integer as u8) ^ 0x80).to_ne_bytes()),
        Pixel::I16 => element.copy_from_slice(&(integer as i16).to_ne_bytes()),
        Pixel::U16 => element.copy_from_slice(&((integer as u16) ^ 0x8000).to_ne_bytes()),
        Pixel::I32 => element.copy_from_slice(&(integer as i32).to_ne_bytes()),
        Pixel::U32 => element.copy_from_slice(&((integer as u32) ^ 0x8000_0000).to_ne_bytes()),
        Pixel::I64 => element.copy_from_slice(&integer.to_ne_bytes()),
        Pixel::U64 => element.copy_from_slice(&((integer as u64) ^ (1 << 63)).to_ne_bytes()),
        Pixel::F32 => {
            // `AstroPy` scales in the precision of the result: `stored * bscale + bzero` as `f32`s.
            // A stored `f32` read unscaled keeps its bits, a signalling NaN's too, which a trip
            // through an `f64` would quiet.
            let value = if hdu.bitpix == -32 && !scaled {
                f32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
            } else {
                float as f32
            };
            let value = if scaled {
                shifted(value * hdu.bscale as f32, hdu.bzero as f32, hdu)
            } else {
                value
            };
            element.copy_from_slice(&value.to_ne_bytes());
        }
        Pixel::F64 => {
            let value = if scaled {
                shifted(float * hdu.bscale, hdu.bzero, hdu)
            } else {
                float
            };
            element.copy_from_slice(&value.to_ne_bytes());
        }
    }
}
