//! FITS files (decision 0044): the header cards of an HDU and the pixels of an image, read and
//! written as the FITS standard 4.0 defines them, in safe code the exported functions in
//! `abi::fits` call. What a header's cards mean to a program is parsed in Baryon, in the
//! standard library's `fits` module; this module reads only what it needs to find and convert
//! the pixels.
//!
//! A FITS file is a sequence of HDUs (header and data units). A header is 80-byte ASCII cards,
//! `KEYWORD = value / comment`, ending with the card `END`, padded with blank cards to a
//! multiple of 2880 bytes. An image's data follows: `NAXIS1 * NAXIS2 * ...` big-endian numbers
//! of the type `BITPIX` names (8 `u8`, 16 `i16`, 32 `i32`, 64 `i64`, -32 `f32`, -64 `f64`),
//! `NAXIS1` varying fastest, padded with zeros to a multiple of 2880 bytes. An extension's data
//! is `|BITPIX| / 8 * GCOUNT * (PCOUNT + NAXIS1 * NAXIS2 * ...)` bytes, which is how a reader
//! skips an HDU it does not want.
//!
//! Cost: a read is the headers of the HDUs before the one wanted, then one pass over its
//! pixels, converted from big-endian as they are copied into the array.

use super::{BUFFER, ErrorKind, OsFailure};
use std::fs;
use std::io::{self, Read, Seek, SeekFrom};

/// The size of a FITS block: headers and data are padded to a multiple of it.
pub(crate) const BLOCK: usize = 2880;

/// The size of a header card.
pub(crate) const CARD: usize = 80;

/// The bytes of pixels read or written at once: enough that the system calls cost little, few
/// enough that a chunk stays in the processor's cache while its numbers are turned.
pub(crate) const CHUNK: usize = 256 * 1024;

/// What one HDU's header says about its data, and its cards.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Hdu {
    /// Every card before `END`, each 80 characters, in the file's order.
    pub(crate) cards: Vec<String>,
    /// Where the data starts, in bytes from the start of the file.
    pub(crate) offset: u64,
    /// The type of the stored numbers: 8, 16, 32, 64, -32 or -64.
    pub(crate) bitpix: i64,
    /// The length of each axis, `NAXIS1` first.
    pub(crate) axes: Vec<usize>,
    /// `BSCALE`, 1 when the header has none.
    pub(crate) bscale: f64,
    /// `BZERO`, 0 when the header has none.
    pub(crate) bzero: f64,
    /// `BLANK`, the stored number of a missing pixel of an integer image: `None` when the header
    /// has none, or one that is not a whole number, which `AstroPy` passes over, and for floats.
    pub(crate) blank: Option<i64>,
    /// The size of the data in bytes, before its padding.
    pub(crate) size: u64,
}

impl Hdu {
    /// Whether the stored numbers are scaled: `BSCALE` other than 1 or `BZERO` other than 0,
    /// exactly, as the standard's defaults are written.
    #[allow(
        clippy::float_cmp,
        reason = "the defaults are exact values a header writes"
    )]
    fn scaled(&self) -> bool {
        self.bscale != 1.0 || self.bzero != 0.0
    }

    /// Whether the image holds unsigned 16, 32 or 64-bit integers, stored as signed ones that
    /// `BZERO` shifts by half their range, as [`Pixel::stored`] gives them.
    pub(crate) fn unsigned(&self) -> bool {
        self.bscale.to_bits() == 1.0_f64.to_bits()
            && [Pixel::U16, Pixel::U32, Pixel::U64]
                .iter()
                .any(|pixel| pixel.stored() == (self.bitpix, self.bzero))
    }

    /// What the HDU is when it is an extension other than an image, such as `a binary table`,
    /// named for an error: its data is not pixels, though its `BITPIX` and `NAXIS` describe
    /// it as bytes. `None` for the primary HDU and image extensions.
    pub(crate) fn not_image(&self) -> Option<String> {
        let kind = value(&self.cards, "XTENSION")?.trim_matches('\'').trim();
        match kind {
            "IMAGE" => None,
            "BINTABLE" => Some("a binary table".to_owned()),
            "TABLE" => Some("an ASCII table".to_owned()),
            other => Some(format!("an extension of type {other}")),
        }
    }
}

/// The type of the elements a program reads an image into or writes one from, numbered as the
/// runtime's `ELEMENT_*` constants number them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Pixel {
    /// `u8`.
    U8,
    /// `i8`.
    I8,
    /// `i16`.
    I16,
    /// `u16`.
    U16,
    /// `i32`.
    I32,
    /// `u32`.
    U32,
    /// `i64`.
    I64,
    /// `u64`.
    U64,
    /// `f32`.
    F32,
    /// `f64`.
    F64,
}

impl Pixel {
    /// The size of one element in bytes.
    pub(crate) fn size(self) -> usize {
        match self {
            Self::U8 | Self::I8 => 1,
            Self::I16 | Self::U16 => 2,
            Self::I32 | Self::U32 | Self::F32 => 4,
            Self::I64 | Self::U64 | Self::F64 => 8,
        }
    }

    /// How the FITS standard stores this type: `BITPIX` and `BZERO`. A signed `i8` and the
    /// unsigned types wider than a byte are stored as the other signedness with `BZERO`
    /// shifting them, as `AstroPy` stores them.
    pub(crate) fn stored(self) -> (i64, f64) {
        match self {
            Self::U8 => (8, 0.0),
            Self::I8 => (8, -128.0),
            Self::I16 => (16, 0.0),
            Self::U16 => (16, 32768.0),
            Self::I32 => (32, 0.0),
            Self::U32 => (32, 2_147_483_648.0),
            Self::I64 => (64, 0.0),
            Self::U64 => (64, 9_223_372_036_854_775_808.0),
            Self::F32 => (-32, 0.0),
            Self::F64 => (-64, 0.0),
        }
    }

    /// The name of the type, for messages.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::U8 => "u8",
            Self::I8 => "i8",
            Self::I16 => "i16",
            Self::U16 => "u16",
            Self::I32 => "i32",
            Self::U32 => "u32",
            Self::I64 => "i64",
            Self::U64 => "u64",
            Self::F32 => "f32",
            Self::F64 => "f64",
        }
    }
}

/// A FITS file to read: the one at a path, or one in memory, which `hdu.data` reads of an HDU
/// that the program made (roadmap 4.2.19.4).
#[derive(Clone, Copy)]
pub(crate) struct Source<'a> {
    /// The path, or what an error names in its place for a file in memory.
    path: &'a str,
    /// The bytes of a file in memory.
    held: Option<&'a [u8]>,
}

impl<'a> Source<'a> {
    /// The file whose bytes are `held`.
    pub(crate) fn memory(held: &'a [u8]) -> Self {
        Self {
            path: "the HDU",
            held: Some(held),
        }
    }

    /// The path, as an error names the file.
    pub(crate) fn path(self) -> &'a str {
        self.path
    }

    /// Opens the file for reading: a reader, and the file's size in bytes.
    fn open(self) -> Result<(Box<dyn Input + 'a>, u64), OsFailure> {
        if let Some(held) = self.held {
            return Ok((Box::new(io::Cursor::new(held)), held.len() as u64));
        }
        let failed = |error: io::Error| OsFailure::from_io(&error, self.path);
        let file = fs::File::open(self.path).map_err(failed)?;
        let length = file.metadata().map_err(failed)?.len();
        Ok((Box::new(file), length))
    }
}

impl<'a, S: AsRef<str> + ?Sized> From<&'a S> for Source<'a> {
    fn from(path: &'a S) -> Self {
        Self {
            path: path.as_ref(),
            held: None,
        }
    }
}

/// What a [`Source`] opens: bytes to read from any place.
trait Input: Read + Seek {}

impl<T: Read + Seek> Input for T {}

/// Reads the header of HDU `ext` of the FITS file `source`, counting the primary HDU as 0, and
/// from the end of the file when `ext` is below 0, as `AstroPy`'s list of HDUs counts: -1 is the
/// last HDU (roadmap 1.9.1250, Neon's issue #1771). Counting from the end reads every header
/// twice.
///
/// # Errors
///
/// Fails as the operating system does, and with `INVALID_DATA` when the file is not FITS, has
/// fewer HDUs, or has a header this reader cannot follow.
pub(crate) fn read_hdu<'a>(source: impl Into<Source<'a>>, ext: i64) -> Result<Hdu, OsFailure> {
    let source = source.into();
    let path = source.path();
    let failed = |error: io::Error| OsFailure::from_io(&error, path);
    let invalid = |message: String| OsFailure::new(ErrorKind::InvalidData, message, path);
    let (file, length) = source.open()?;
    let mut file = io::BufReader::with_capacity(BUFFER, file);
    let mut offset = 0_u64;
    let last = usize::try_from(ext).unwrap_or(usize::MAX);
    for index in 0..=last {
        if ext < 0 && index > 0 && offset >= length {
            // Every HDU is counted: `index` of them.
            let count = i64::try_from(index).unwrap_or(i64::MAX);
            return match count.saturating_add(ext) {
                wanted @ 0.. => read_hdu(source, wanted),
                _ => Err(invalid(format!(
                    "there is no HDU {ext}; the file has {count}"
                ))),
            };
        }
        let hdu = header(&mut file, offset, index).map_err(|failure| match failure {
            Failure::Io(error) => failed(error),
            Failure::Invalid(message) => invalid(message),
        })?;
        if index == last {
            return Ok(hdu);
        }
        // `describe` checked that this sum fits.
        offset = hdu.offset + padded(hdu.size);
        file.seek(SeekFrom::Start(offset)).map_err(failed)?;
    }
    Err(invalid(format!("there is no HDU {ext}")))
}

/// Why reading a header failed: the operating system, or the bytes.
enum Failure {
    /// A read failed.
    Io(io::Error),
    /// The bytes are not a FITS header this reader follows; the message says why.
    Invalid(String),
}

/// Reads the header of HDU number `index` that starts `offset` bytes into `file`, where `file`
/// is positioned.
fn header(file: &mut impl Read, offset: u64, index: usize) -> Result<Hdu, Failure> {
    let mut cards = Vec::new();
    let mut block = vec![0_u8; BLOCK];
    let mut blocks = 0_u64;
    'blocks: loop {
        let mut filled = 0;
        while filled < BLOCK {
            match file.read(&mut block[filled..]) {
                Ok(0) => break,
                Ok(count) => filled += count,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(error) => return Err(Failure::Io(error)),
            }
        }
        if filled < BLOCK {
            return Err(Failure::Invalid(
                if index > 0 && blocks == 0 && filled == 0 {
                    format!("there is no HDU {index}; the file has {index}")
                } else if index == 0 && blocks == 0 && !block[..filled].starts_with(b"SIMPLE  =") {
                    "the file is not a FITS file: it does not start with SIMPLE".to_owned()
                } else {
                    "the file ends inside a FITS header".to_owned()
                },
            ));
        }
        blocks += 1;
        for card in block.chunks_exact(CARD) {
            // A byte past ASCII, which the standard does not allow, reads as `?`, as in `AstroPy`.
            let card: String = card
                .iter()
                .map(|&byte| {
                    if byte.is_ascii() {
                        char::from(byte)
                    } else {
                        '?'
                    }
                })
                .collect();
            if cards.is_empty() && blocks == 1 {
                let first = if index == 0 { "SIMPLE  =" } else { "XTENSION=" };
                if !card.starts_with(first) {
                    return Err(Failure::Invalid(if index == 0 {
                        "the file is not a FITS file: it does not start with SIMPLE".to_owned()
                    } else {
                        format!("HDU {index} does not start with XTENSION")
                    }));
                }
            }
            if card.trim_end() == "END" {
                break 'blocks;
            }
            cards.push(card);
        }
    }
    let hdu_offset = offset + blocks * BLOCK as u64;
    describe(cards, hdu_offset).map_err(Failure::Invalid)
}

/// What `cards` say about the data that starts at `offset`. The error is the message of the
/// `INVALID_DATA` failure.
fn describe(cards: Vec<String>, offset: u64) -> Result<Hdu, String> {
    let integer = |keyword: &str| -> Result<Option<i64>, String> {
        value(&cards, keyword)
            .map(|text| {
                text.parse::<i64>()
                    .map_err(|_| format!("the FITS keyword {keyword} is not an integer: {text}"))
            })
            .transpose()
    };
    let real = |keyword: &str, default: f64| -> Result<f64, String> {
        value(&cards, keyword).map_or(Ok(default), |text| {
            // Rust also reads the words `nan` and `inf`, which no FITS number is (roadmap
            // 1.9.1405, Neon's issue #2048).
            let number = text.replace(['D', 'd'], "E");
            number
                .parse::<f64>()
                .ok()
                .filter(|_| !number.contains(['n', 'N']))
                .ok_or_else(|| format!("the FITS keyword {keyword} is not a number: {text}"))
        })
    };
    let bitpix = integer("BITPIX")?.ok_or("the FITS header has no BITPIX")?;
    if ![8, 16, 32, 64, -32, -64].contains(&bitpix) {
        return Err(format!(
            "the FITS header has BITPIX = {bitpix}, which the standard does not allow"
        ));
    }
    let naxis = integer("NAXIS")?.ok_or("the FITS header has no NAXIS")?;
    let naxis = usize::try_from(naxis)
        .ok()
        .filter(|&naxis| naxis <= 999)
        .ok_or_else(|| format!("the FITS header has NAXIS = {naxis}"))?;
    let mut axes = Vec::with_capacity(naxis);
    for axis in 1..=naxis {
        let keyword = format!("NAXIS{axis}");
        let length =
            integer(&keyword)?.ok_or_else(|| format!("the FITS header has no {keyword}"))?;
        axes.push(
            usize::try_from(length)
                .map_err(|_| format!("the FITS header has {keyword} = {length}"))?,
        );
    }
    let pcount = integer("PCOUNT")?.unwrap_or(0);
    let gcount = integer("GCOUNT")?.unwrap_or(1);
    // Both count, so neither is below zero; before, the size took their magnitudes (roadmap
    // 1.9.999, Neon's issue #1249).
    for (keyword, count) in [("PCOUNT", pcount), ("GCOUNT", gcount)] {
        if count < 0 {
            return Err(format!("the FITS header has {keyword} = {count}"));
        }
    }
    // The lengths come from the file, so a corrupt header can name more data than a `u64`
    // counts; that is invalid data, never an overflow.
    let too_big = || "the FITS header describes more data than a file can hold".to_owned();
    let elements = if axes.is_empty() {
        0
    } else {
        axes.iter()
            .try_fold(1_u64, |product, &length| product.checked_mul(length as u64))
            .ok_or_else(too_big)?
    };
    let size = pcount
        .unsigned_abs()
        .checked_add(elements)
        .and_then(|count| count.checked_mul(gcount.unsigned_abs()))
        .and_then(|count| count.checked_mul(bitpix.unsigned_abs() / 8))
        .ok_or_else(too_big)?;
    // The next HDU starts after the data, padded to whole blocks; [`read_hdu`] relies on that
    // offset fitting a `u64`.
    size.checked_next_multiple_of(BLOCK as u64)
        .and_then(|padded| offset.checked_add(padded))
        .ok_or_else(too_big)?;
    Ok(Hdu {
        bscale: real("BSCALE", 1.0)?,
        bzero: real("BZERO", 0.0)?,
        blank: value(&cards, "BLANK")
            .and_then(|text| text.parse().ok())
            .filter(|_| bitpix > 0),
        cards,
        offset,
        bitpix,
        axes,
        size,
    })
}

/// The value text of the card whose keyword is `keyword`, without its comment: `None` when no
/// card has it or the card has no value. A string keeps its quotes and any `/` inside them, so
/// `EXTNAME = 'A/B'` gives `'A/B'`; a doubled quote inside it stays doubled.
fn value<'a>(cards: &'a [String], keyword: &str) -> Option<&'a str> {
    let card = cards
        .iter()
        .find(|card| card.get(..8).is_some_and(|name| name.trim_end() == keyword))?;
    let text = card.get(8..)?.strip_prefix("= ")?;
    let trimmed = text.trim_start();
    if trimmed.starts_with('\'') {
        // The string ends at the quote that is not doubled; before, the value ended at the
        // first `/`, inside the string (roadmap 1.9.1214, Neon's issue #1733).
        let mut characters = trimmed.char_indices().skip(1).peekable();
        while let Some((at, character)) = characters.next() {
            if character == '\'' {
                if characters.peek().is_some_and(|&(_, next)| next == '\'') {
                    characters.next();
                } else {
                    return trimmed.get(..=at);
                }
            }
        }
        return Some(trimmed.trim_end());
    }
    Some(text.split('/').next().unwrap_or("").trim())
}

/// `size` rounded up to a whole number of blocks.
fn padded(size: u64) -> u64 {
    size.div_ceil(BLOCK as u64) * BLOCK as u64
}

mod checksum;
mod image;
mod numbers;
mod tiled;
mod writing;

pub(crate) use checksum::verify;
use image::{converted, fitting};
pub(crate) use image::{image_in_file, read_image};
pub(crate) use numbers::store;
pub(crate) use tiled::read_decoded;
pub(crate) use writing::write;
#[cfg(test)]
use writing::{mandatory, push_card};

#[cfg(test)]
mod tests;
