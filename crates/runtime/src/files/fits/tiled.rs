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
//!
//! This module also makes `AstroPy`'s choice of HDU when a program names none: the primary HDU,
//! or HDU 1 when the primary HDU has no axes, as in a compressed image's file.

use super::{
    BUFFER, ErrorKind, Hdu, OsFailure, Pixel, converted, describe, fitting, read_hdu, value,
};

/// The `ext` the compiler passes when a program gives `fits.getdata` none. It is a number no
/// file has an HDU for, counted from the start or from the end; -1, which it once was, is the last
/// HDU (roadmap 1.9.1250). `<std>/fits_tiles_header.byn` and `<std>/frame_fits.byn` hold the same
/// number.
pub(crate) const OMITTED: i64 = i64::MIN + 1;

/// The HDU `fits.getdata` reads for the `ext` a program gave: `ext` itself, or `AstroPy`'s
/// choice when it is [`OMITTED`]: the primary HDU, or HDU 1 when the primary HDU has no axes. An
/// image with an axis of length 0 is still an image, and is the one read (roadmap 1.9.1309).
///
/// # Errors
///
/// Fails as [`read_hdu`] does for the primary HDU when it must be read to choose.
pub(crate) fn chosen(path: &str, ext: i64) -> Result<i64, OsFailure> {
    if ext != OMITTED {
        return Ok(ext);
    }
    let primary = read_hdu(path, 0)?;
    Ok(i64::from(primary.axes.is_empty()))
}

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

/// Converts the decoded image `decoded`, the numbers of `image`'s `BITPIX` type in the
/// machine's byte order, into `memory` as elements of `pixel`, after the checks and with the
/// conversions of [`read_image`](super::read_image). `image` is what [`Hdu::tiled`] gave for
/// the HDU, in the file at `path`.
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
    decoded: &[u8],
) -> Result<(), OsFailure> {
    let invalid = |message: String| OsFailure::new(ErrorKind::InvalidData, message, path);
    let width = fitting(image, pixel).map_err(invalid)?;
    if u64::try_from(decoded.len()).ok() != Some(image.size) {
        return Err(invalid(format!(
            "the tiles of the compressed FITS image decode to {} bytes, not the {} of the image",
            decoded.len(),
            image.size
        )));
    }
    // A chunk at a time, each number turned big-endian as a file stores it, then converted
    // as a plain read converts it.
    let mut stored = vec![0_u8; BUFFER - BUFFER % width];
    let per_chunk = stored.len() / width * pixel.size();
    for (elements, numbers) in memory
        .chunks_mut(per_chunk)
        .zip(decoded.chunks(stored.len()))
    {
        let stored = &mut stored[..numbers.len()];
        stored.copy_from_slice(numbers);
        if cfg!(target_endian = "little") {
            for number in stored.chunks_exact_mut(width) {
                number.reverse();
            }
        }
        converted(stored, width, image, pixel, elements);
    }
    Ok(())
}

#[cfg(test)]
mod tests;
