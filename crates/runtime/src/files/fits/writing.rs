//! Writing a FITS file of one image, as `AstroPy`'s `writeto` writes it: the cards it starts
//! with, a program's own cards, the checksum cards when asked for, and the padding to whole
//! blocks.

use super::checksum::{Sum, Summing, checksummed, timestamp, with_cards};
use super::{BUFFER, CARD, ErrorKind, OsFailure, Pixel, padded};
use std::fs;
use std::io::{self, BufWriter, Read, Seek, SeekFrom, Write};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};

/// The cards `AstroPy`'s `writeto` writes first for an image of `pixel`s with the axes `axes`,
/// `NAXIS1` first: `SIMPLE`, `BITPIX`, `NAXIS`, each `NAXISn`, `EXTEND`, and `BSCALE` and
/// `BZERO` for a type stored shifted, with `AstroPy`'s comments.
pub(super) fn mandatory(pixel: Pixel, axes: &[usize]) -> Vec<String> {
    let (bitpix, bzero) = pixel.stored();
    let mut cards = vec![
        card("SIMPLE", "T", "conforms to FITS standard"),
        card("BITPIX", &bitpix.to_string(), "array data type"),
        card(
            "NAXIS",
            &axes.len().to_string(),
            "number of array dimensions",
        ),
    ];
    for (axis, length) in axes.iter().enumerate() {
        cards.push(card(&format!("NAXIS{}", axis + 1), &length.to_string(), ""));
    }
    cards.push(card("EXTEND", "T", ""));
    if bzero != 0.0 {
        cards.push(card("BSCALE", "1", ""));
        #[allow(
            clippy::cast_possible_truncation,
            reason = "each shift is a whole number"
        )]
        cards.push(card("BZERO", &(bzero as i128).to_string(), ""));
    }
    cards
}

/// One card with a value in the fixed format: the keyword in columns 1 to 8, `= ` in 9 and 10,
/// the value right-justified to column 30, and ` / comment` after it when there is one, padded
/// with spaces to 80 characters.
fn card(keyword: &str, value: &str, comment: &str) -> String {
    let mut text = format!("{keyword:<8}= {value:>20}");
    if !comment.is_empty() {
        text.push_str(" / ");
        text.push_str(comment);
    }
    format!("{text:<80}")
}

/// Whether the program's `card` stays out of the header of an image of `pixel`s: one whose
/// keyword [`mandatory`] writes, which a program's own header cannot replace, and which
/// `AstroPy` drops too; and `BLANK`, the stored number of a missing pixel, in an image of
/// floats, where the FITS standard forbids it (section 4.4.2.5), since a missing float is NaN.
fn is_left_out(card: &str, pixel: Pixel) -> bool {
    let is_blank = card.get(..8).unwrap_or(card).trim_end() == "BLANK";
    is_mandatory(card) || (is_blank && pixel.stored().0 < 0)
}

/// Whether `card`'s keyword is one [`mandatory`] writes.
fn is_mandatory(card: &str) -> bool {
    let keyword = card.get(..8).unwrap_or(card).trim_end();
    matches!(
        keyword,
        "SIMPLE" | "BITPIX" | "NAXIS" | "EXTEND" | "BSCALE" | "BZERO" | "END"
    ) || keyword
        .strip_prefix("NAXIS")
        .is_some_and(|axis| !axis.is_empty() && axis.bytes().all(|byte| byte.is_ascii_digit()))
}

/// The card a program's header holds as `card`, as a file holds it: its first 80 characters when
/// a line feed follows them, which marks a card that does not hold its whole comment, kept after
/// it (`<std>/fits_card_parse.byn`'s `card_marked`; roadmap 1.9.496); any other as it is.
fn card_text(card: &str) -> &str {
    match card.as_bytes().get(CARD) {
        Some(b'\n') => card.get(..CARD).unwrap_or(card),
        _ => card,
    }
}

/// Writes a FITS file of one image to `path` as `AstroPy`'s `writeto` does: `SIMPLE`, `BITPIX`,
/// `NAXIS` and each `NAXISn`; then `EXTEND` when the program gave no header, or the program's
/// `cards` without their mandatory ones when it did; with `BSCALE` and `BZERO` for a type stored
/// shifted placed as [`placed`] places them; `CHECKSUM` and `DATASUM` when `checksum` is true,
/// placed as [`with_cards`] places them; `END` and blank cards to a whole block; then the
/// image that `emit` writes in big-endian order, returning its size in bytes; then zeros to a
/// whole block. Makes the file, or replaces the one there when `overwrite` is true. With
/// `checksum`, the header is written first with the sums left at zero and written again over
/// itself, at the same size, once the data has been summed on its way out, so the data is
/// still written in one pass.
///
/// # Errors
///
/// Fails as the operating system does, with `FILE_EXISTS` when the file exists and
/// `overwrite` is false, and with `INVALID_DATA` when a card is longer than 80 characters or
/// not ASCII.
pub(crate) fn write(
    path: &str,
    pixel: Pixel,
    axes: &[usize],
    cards: Option<&[String]>,
    (overwrite, checksum): (bool, bool),
    emit: impl FnOnce(&mut dyn Write) -> io::Result<u64>,
) -> Result<(), OsFailure> {
    let failed = |error: io::Error| OsFailure::from_io(&error, path);
    let given: Vec<&str> = cards
        .unwrap_or_default()
        .iter()
        .map(|card| card_text(card))
        .collect();
    if let Some(card) = given
        .iter()
        .find(|card| card.len() > CARD || !card.is_ascii())
    {
        return Err(OsFailure::new(
            ErrorKind::InvalidData,
            format!("a FITS card must be 80 ASCII characters at most: {card}"),
            path,
        ));
    }
    let file = if overwrite {
        replaced(path)
    } else {
        fs::File::create_new(path)
    }
    .map_err(failed)?;
    let mut writer = BufWriter::with_capacity(BUFFER, file);
    // `mandatory` gives the cards up to each `NAXISn`, then `EXTEND`, then the scaling cards.
    let mandatory = mandatory(pixel, axes);
    let (leading, rest) = mandatory.split_at(3 + axes.len());
    let (extend, scaling) = rest.split_at(1);
    let middle = match cards {
        None => extend,
        Some(_) => &[],
    };
    let program: Vec<&str> = given
        .iter()
        .copied()
        .filter(|card| !is_left_out(card, pixel))
        .collect();
    let scaling: Vec<&str> = scaling.iter().map(String::as_str).collect();
    let cards: Vec<String> = leading
        .iter()
        .chain(middle)
        .map(String::as_str)
        .chain(placed(&program, &scaling, axes.len()))
        .map(|card| format!("{card:<80}"))
        .collect();
    let when = timestamp();
    let header = |datasum: u32| {
        let mut cards = cards.clone();
        if checksum {
            with_cards(&mut cards, datasum, &when);
        }
        let mut header = String::new();
        for card in &cards {
            push_card(&mut header, card);
        }
        push_card(&mut header, "END");
        let header_size = usize::try_from(padded(header.len() as u64)).unwrap_or(usize::MAX);
        header.push_str(&" ".repeat(header_size - header.len()));
        if checksum {
            checksummed(&mut header, datasum);
        }
        header
    };
    writer.write_all(header(0).as_bytes()).map_err(failed)?;
    let (written, datasum) = if checksum {
        let mut summing = Summing {
            inner: &mut writer,
            sum: Sum::default(),
        };
        let written = emit(&mut summing).map_err(failed)?;
        (written, summing.sum.value())
    } else {
        (emit(&mut writer).map_err(failed)?, 0)
    };
    let padding = padded(written) - written;
    io::copy(&mut io::repeat(0).take(padding), &mut writer).map_err(failed)?;
    writer.flush().map_err(failed)?;
    if checksum {
        let file = writer.get_mut();
        file.seek(SeekFrom::Start(0)).map_err(failed)?;
        file.write_all(header(datasum).as_bytes()).map_err(failed)?;
    }
    Ok(())
}

/// An empty file at `path`, in place of the one there. A plain file with no other name is removed
/// and made again with its permissions, as `AstroPy` removes it: emptying a file makes some
/// file systems, such as `ext4`, write the new pixels to the disk before the program goes on,
/// longer than everything else here takes (roadmap 4.2.5.7). Anything else, such as a link or a
/// device, or a file in a folder that does not let its files be removed, is emptied and written
/// to.
///
/// # Errors
///
/// Fails as the operating system does.
fn replaced(path: &str) -> io::Result<fs::File> {
    let plain = fs::symlink_metadata(path)
        .ok()
        .filter(|old| old.is_file() && old.nlink() == 1 && !old.permissions().readonly());
    if let Some(old) = plain
        && fs::remove_file(path).is_ok()
    {
        // Made with the old permissions, so nobody else can open it even for a moment; the second
        // step gives back what the process's own mask took away.
        let file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(old.mode())
            .open(path)?;
        file.set_permissions(old.permissions())?;
        return Ok(file);
    }
    fs::File::create(path)
}

/// The program's cards `program` with the scaling cards `scaling` among them, as `AstroPy`
/// appends a card it adds: after the last card that is not commentary (`COMMENT`, `HISTORY`
/// or no keyword), so commentary cards at the end stay at the end, wherever the program's
/// header had its own `BSCALE` and `BZERO`. Each card `AstroPy` adds, every `NAXISn` of the
/// `axes` axes and each scaling card, takes the place of one blank card at the end of the
/// header while there is one, so those blank cards are dropped.
fn placed<'a>(program: &[&'a str], scaling: &[&'a str], axes: usize) -> Vec<&'a str> {
    let blank = program
        .iter()
        .rev()
        .take_while(|card| card.trim().is_empty())
        .count();
    let kept = &program[..program.len() - blank.min(axes + scaling.len())];
    let commentary = |card: &&&str| {
        let keyword = card.get(..8).unwrap_or(card).trim_end();
        matches!(keyword, "" | "COMMENT" | "HISTORY")
    };
    let at = kept.len() - kept.iter().rev().take_while(commentary).count();
    let mut cards = kept[..at].to_vec();
    cards.extend_from_slice(scaling);
    cards.extend_from_slice(&kept[at..]);
    cards
}

/// Appends `card`, at most 80 characters, to `header`, padded with spaces to 80.
pub(super) fn push_card(header: &mut String, card: &str) {
    header.push_str(card);
    header.extend(std::iter::repeat_n(' ', CARD.saturating_sub(card.len())));
}

#[cfg(test)]
mod tests;
