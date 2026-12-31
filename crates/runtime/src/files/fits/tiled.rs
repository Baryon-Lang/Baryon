//! Tile-compressed FITS images (roadmap 4.2.5.3): an image stored as a binary table, one row a
//! tile, under the tiled-image convention of the FITS standard 4.0, section 10. The table's
//! header says so with `ZIMAGE = T`, and describes the image with the keywords of an image
//! header, each with a `Z` in front: `ZBITPIX`, `ZNAXIS`, `ZNAXIS1` and on.
//!
//! The runtime does not decode the tiles. The standard library's `fits` module reads the table
//! and decodes every tile in Baryon, and the compiled call hands the decoded image here: the
//! numbers of `ZBITPIX`'s type in the machine's byte order, `ZNAXIS1` fastest. This module
//! describes that image from the table's header and converts its numbers into the array as
//! [`read_image`](super::read_image) converts the numbers of an image in the file, so a
//! compressed image reads as the same image stored plainly would.

use super::image::on_every_core;
use super::numbers::reversed;
use super::{BUFFER, ErrorKind, Hdu, OsFailure, Pixel, converted, describe, fitting, value};
use crate::large_blocks;

/// How many pieces of [`BUFFER`] bytes are converted between two gifts of memory to the system,
/// which each wait for every core: 16 MiB. An image of no more keeps its decoded numbers.
const BAND: usize = 256;

impl Hdu {
    /// The image a tile-compressed HDU holds, when this HDU is a binary table with
    /// `ZIMAGE = T`: described as an image HDU would be, from the `Z` keywords, with the
    /// table's `BSCALE` and `BZERO` and its cards. `None` for any other HDU.
    ///
    /// # Errors
    ///
    /// The message of the `INVALID_DATA` failure when the `Z` keywords do not describe an
    /// image as the standard requires.
    pub(crate) fn tiled(&self) -> Result<Option<Self>, String> {
        let table = value(&self.cards, "XTENSION")
            .is_some_and(|kind| kind.trim_matches('\'').trim() == "BINTABLE");
        if !table || value(&self.cards, "ZIMAGE") != Some("T") {
            return Ok(None);
        }
        // The `Z` keywords renamed to those of an image header, the table's own left out, so
        // the image is checked and measured exactly as a plain one is.
        let renamed = self
            .cards
            .iter()
            .filter_map(|card| {
                let keyword = card.get(..8).unwrap_or(card).trim_end();
                let image = keyword == "BITPIX" || keyword.starts_with("NAXIS");
                if image || keyword == "PCOUNT" || keyword == "GCOUNT" {
                    return None;
                }
                let renamed = ["ZBITPIX", "ZNAXIS"]
                    .iter()
                    .any(|prefix| keyword.starts_with(prefix));
                Some(if renamed {
                    format!("{:<8}{}", &keyword[1..], card.get(8..).unwrap_or(""))
                } else {
                    card.clone()
                })
            })
            .collect();
        let mut image = describe(renamed, 0)?;
        image.cards.clone_from(&self.cards);
        Ok(Some(image))
    }
}

/// Checks that `decoded` is as many bytes as `image` has, which [`Hdu::tiled`] gave for the HDU in
/// the file at `path`. A library decoder that read a damaged file, or took it for none, gives
/// others. It is to be asked before memory is taken for the image, whose axes a header of a few
/// bytes can claim to be of any length.
///
/// # Errors
///
/// Fails with `INVALID_DATA` when the sizes differ.
pub(crate) fn check_decoded(path: &str, image: &Hdu, decoded: &[u8]) -> Result<(), OsFailure> {
    if u64::try_from(decoded.len()).ok() == Some(image.size) {
        return Ok(());
    }
    Err(OsFailure::new(
        ErrorKind::InvalidData,
        format!(
            "the tiles of the compressed FITS image decode to {} bytes, not the {} of the image",
            decoded.len(),
            image.size
        ),
        path,
    ))
}

/// Converts the decoded image `decoded`, the numbers of `image`'s `BITPIX` type in the
/// machine's byte order, into `memory` as elements of `pixel`, after the checks and with the
/// conversions of [`read_image`](super::read_image). `image` is what [`Hdu::tiled`] gave for
/// the HDU, in the file at `path`.
///
/// The memory of a large `decoded` goes back to the system as its numbers are converted, so the
/// image is never in memory twice. What `decoded` holds afterwards is not said.
///
/// # Errors
///
/// Fails with `INVALID_DATA` when the image does not read as `pixel`, or when `decoded` is
/// not the image's size, which a library decoder that read a damaged file would give.
pub(crate) fn read_decoded(
    path: &str,
    image: &Hdu,
    pixel: Pixel,
    memory: &mut [u8],
    decoded: &mut [u8],
) -> Result<(), OsFailure> {
    let invalid = |message: String| OsFailure::new(ErrorKind::InvalidData, message, path);
    let width = fitting(image, pixel).map_err(invalid)?;
    check_decoded(path, image, decoded)?;
    // A piece at a time, on every core, each number turned big-endian as a file stores it, then
    // converted as a plain read converts it. A piece fits the processor's cache.
    let numbers = BUFFER / width;
    let turn = |decoded: &[u8], elements: &mut [u8]| {
        if cfg!(target_endian = "little") {
            let mut stored = vec![0_u8; decoded.len()];
            reversed(decoded, width, &mut stored);
            converted(&stored, width, image, pixel, elements);
        } else {
            converted(decoded, width, image, pixel, elements);
        }
    };
    let (stored, made) = (numbers * width, numbers * pixel.size());
    let large = decoded.len() > BAND * stored;
    let bands = memory.chunks_mut(BAND * made);
    for (memory, decoded) in bands.zip(decoded.chunks_mut(BAND * stored)) {
        let given: &[u8] = decoded;
        on_every_core(memory, made, &|index, elements| {
            let from = index * stored;
            let to = from + elements.len() / pixel.size() * width;
            turn(&given[from..to], elements);
            Ok(())
        })
        .map_err(|error| OsFailure::from_io(&error, path))?;
        if large {
            large_blocks::let_go(decoded);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
