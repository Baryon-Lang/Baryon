//! The pixels of a FITS image: checking that the file holds them all, then reading them a chunk
//! at a time, on every core, and converting them, through `numbers`, from the big-endian type
//! `BITPIX` names to the element type the program asked for. Split from the parent module, which
//! finds the HDU; the tile-compressed reader (`tiled`) converts decoded pixels the same way.

use super::numbers::{floats, load};
use super::{CHUNK, ErrorKind, Hdu, OsFailure, Pixel, Source};
use crate::parallel;
use std::io;
use std::sync::{Mutex, PoisonError};

/// The most pieces of an image, of [`CHUNK`] bytes, that one thread turns alone.
const FEW: usize = 4;

/// The most runs of pixels, each at its own place in the file, that make a piece.
const RUNS: usize = 1024;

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
    let invalid = |message: String| OsFailure::new(ErrorKind::InvalidData, message, path);
    let width = fitting(hdu, pixel).map_err(invalid)?;
    let input = source.input()?;
    let keeps = keeps_bits(hdu, pixel);
    // Short runs spread over the file take longer to fetch than their bytes say.
    let run = source.runs.map_or(CHUNK, |runs| runs.length);
    let per_piece = run.saturating_mul(RUNS).min(CHUNK) / width * pixel.size();
    let turn = |index: usize, elements: &mut [u8]| {
        let numbers = |bytes: usize| bytes / pixel.size() * width;
        let from = (index as u64) * numbers(per_piece) as u64;
        let read = |stored: &mut [u8]| match source.runs {
            Some(runs) => runs.read(&input, hdu.offset, from, stored),
            None => input.read(stored, hdu.offset + from),
        };
        if keeps {
            // Read into the array itself and turned there, while the piece is still in the
            // processor's cache.
            read(elements)?;
            load(elements, pixel);
        } else {
            let mut stored = vec![0_u8; numbers(elements.len())];
            read(&mut stored)?;
            converted(&stored, width, hdu, pixel, elements);
        }
        Ok(())
    };
    on_every_core(memory, per_piece, &turn).map_err(|error: io::Error| {
        if error.kind() == io::ErrorKind::UnexpectedEof {
            invalid("the file ends inside the FITS image".to_owned())
        } else {
            OsFailure::from_io(&error, path)
        }
    })
}

/// Calls `turn` with the number and the memory of each piece of `memory`, `size` bytes but for the
/// last: on every core when there are more than [`FEW`], which cost less than waking the threads.
///
/// # Errors
///
/// Fails with the error of the first piece whose `turn` fails, as turning them in order does.
pub(super) fn on_every_core(
    memory: &mut [u8],
    size: usize,
    turn: &(impl Fn(usize, &mut [u8]) -> io::Result<()> + Sync),
) -> io::Result<()> {
    let pieces = memory.chunks_mut(size).collect();
    on_every_piece(pieces, &|index, piece| turn(index, piece))
}

/// Calls `turn` with the number of each of `pieces` and the piece, as [`on_every_core`] does with
/// those of one memory: a piece may be memory of several arrays.
///
/// # Errors
///
/// Fails as [`on_every_core`] does.
pub(super) fn on_every_piece<T: Send>(
    mut pieces: Vec<T>,
    turn: &(impl Fn(usize, &mut T) -> io::Result<()> + Sync),
) -> io::Result<()> {
    if pieces.len() <= FEW {
        let mut pieces = pieces.iter_mut().enumerate();
        return pieces.try_for_each(|(index, piece)| turn(index, piece));
    }
    // Each lock is taken once, by the thread that turns the piece: it only proves to the compiler
    // that no two threads write one piece.
    let pieces: Vec<Mutex<(T, io::Result<()>)>> = pieces
        .into_iter()
        .map(|piece| Mutex::new((piece, Ok(()))))
        .collect();
    let count = i64::try_from(pieces.len()).unwrap_or(i64::MAX);
    parallel::run(count, &|chunk| {
        for index in chunk.start..chunk.end {
            let index = usize::try_from(index).unwrap_or(usize::MAX);
            let mut piece = pieces[index].lock().unwrap_or_else(PoisonError::into_inner);
            piece.1 = turn(index, &mut piece.0);
        }
    });
    pieces.into_iter().try_for_each(|piece| {
        let piece = piece.into_inner().unwrap_or_else(PoisonError::into_inner);
        piece.1
    })
}

/// Whether each element of `pixel` keeps the bits `hdu`'s image stores for it, but for their
/// order and the top bit of a type `BZERO` shifts: always for an integer type, once [`fitting`]
/// has passed it, and for a float type when the image holds that type and has no scaling. A
/// signalling NaN stays one.
fn keeps_bits(hdu: &Hdu, pixel: Pixel) -> bool {
    let float = matches!(pixel, Pixel::F32 | Pixel::F64);
    !float || (pixel.stored().0 == hdu.bitpix && !hdu.scaled())
}

/// Writes into `elements` the values of the stored big-endian numbers `stored`, each `width`
/// bytes of `hdu`'s `BITPIX`, as elements of `pixel`, which [`fitting`] has checked fit it.
/// Plain and decoded reads both convert through here, a chunk at a time.
pub(super) fn converted(stored: &[u8], width: usize, hdu: &Hdu, pixel: Pixel, elements: &mut [u8]) {
    if keeps_bits(hdu, pixel) {
        elements.copy_from_slice(stored);
        load(elements, pixel);
        return;
    }
    floats(stored, hdu, pixel, elements);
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
    match width {
        1 => mark::<1>(stored, blank, pixel, elements),
        2 => mark::<2>(stored, blank, pixel, elements),
        4 => mark::<4>(stored, blank, pixel, elements),
        _ => mark::<8>(stored, blank, pixel, elements),
    }
}

/// [`blanked`] of numbers of `W` bytes, the last `W` bytes of `blank` the missing one. A piece
/// without one is only looked through, several numbers at a time.
fn mark<const W: usize>(stored: &[u8], blank: i64, pixel: Pixel, elements: &mut [u8]) {
    /// The numbers looked through at once.
    const PIECE: usize = 256;
    let mut number = [0; W];
    number.copy_from_slice(&blank.to_be_bytes()[8 - W..]);
    let size = pixel.size();
    let pieces = stored.as_chunks::<W>().0.chunks(PIECE);
    for (numbers, elements) in pieces.zip(elements.chunks_mut(PIECE * size)) {
        let found: usize = numbers.iter().map(|one| usize::from(*one == number)).sum();
        if found == 0 {
            continue;
        }
        for (element, _) in (elements.chunks_exact_mut(size).zip(numbers))
            .filter(|(_, candidate)| **candidate == number)
        {
            match pixel {
                Pixel::F32 => element.copy_from_slice(&f32::NAN.to_ne_bytes()),
                Pixel::F64 => element.copy_from_slice(&f64::NAN.to_ne_bytes()),
                _ => {}
            }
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
