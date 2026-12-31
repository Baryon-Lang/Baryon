//! The functions compiled code calls for FITS files (decision 0044): the standard library's
//! `fits.getheader`, `fits.getdata` and `fits.writeto` call them, and parse and build the
//! header cards in Baryon.
//!
//! Each raises as the array file functions do (the `array_files` module): the last parameter is
//! the address of the caller's `Raises[None, OSError]`, and the result is `true` when the call
//! failed and wrote its error there. An HDU is numbered as `AstroPy`'s `ext` numbers it, the
//! primary HDU 0. An element type is one of the `ELEMENT_*` numbers the array printer uses, a
//! number type other than a complex one.
//!
//! An `Array[T, rank]` is its header, as compiled code lays it out: a pointer to the elements,
//! then `rank` lengths, then `rank` strides in elements, each 64 bits. FITS names the axes
//! fastest first, `NAXIS1` the length of a row, so an array's shape is the axes reversed, as
//! `AstroPy`'s is.

use super::array_files::{runs, write_header};
use super::files::{RaisedError, finish};
use super::npy::bytes_given;
use super::print_array::{
    ELEMENT_F32, ELEMENT_F64, ELEMENT_I8, ELEMENT_I16, ELEMENT_I32, ELEMENT_I64, ELEMENT_U8,
    ELEMENT_U16, ELEMENT_U32, ELEMENT_U64,
};
use super::string_lists::{OwnedList, TextValue, write_list};
use super::strings::text;
use crate::files::fits::{self, CHUNK, Pixel};
use crate::files::npy::fits_memory;
use crate::files::{ErrorKind, OsFailure};
use crate::length_word::byte_count;
use crate::memory;
use crate::panic::{Failure, panic};
use std::io::{self, Write};

/// `fits.getheader(path, ext)`: writes to `out` a new `list[str]` of the cards of HDU `ext` in
/// the FITS file whose path is the `length` bytes at `path`, each 80 characters, `END` and the
/// blank cards after it left out. Returns `true`, with the error at `error`, when the operating
/// system refuses, or with the kind `INVALID_DATA` when the file is not FITS or has no HDU
/// `ext`. A gzipped file gives no cards, and the standard library then unzips it (roadmap
/// 4.2.19.29). A long string's `CONTINUE` cards are written as the file holds them; the standard
/// library's `fits` module joins them.
///
/// Cost: the headers of the HDUs up to `ext`; the data before it is skipped, not read.
///
/// # Panics
///
/// Ends the program with a panic when the system has no memory left.
///
/// # Safety
///
/// `path` points to `length` readable bytes of UTF-8, `out` to a writable [`OwnedList`] and
/// `error` to a writable [`RaisedError`].
///
/// # Example
///
/// See [`baryon_rt_fits_write`], whose file this reads.
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_fits_cards(
    path: *const u8,
    length: usize,
    ext: i64,
    out: *mut OwnedList,
    error: *mut RaisedError,
) -> bool {
    // SAFETY: the caller guarantees `length` readable bytes of UTF-8 at `path`.
    let path = unsafe { text(path, length) };
    let result = fits::cards(path, ext);
    let write = |cards: Vec<String>| {
        let cards: Vec<&str> = cards.iter().map(String::as_str).collect();
        // SAFETY: the caller guarantees `out` is writable.
        unsafe { write_list(&cards, out) };
    };
    // SAFETY: the caller guarantees `error` is writable.
    unsafe { finish(result, write, error) }
}

/// `fits.getdata(path, ext)`: reads the image of HDU `ext` in the FITS file whose path is the
/// `length` bytes at `path` into a new row-major array of `rank` dimensions and elements of the
/// type numbered `element`, and writes its header to `out`. An `ext` below 0 is `AstroPy`'s
/// choice when a program gives none: the primary HDU, or HDU 1 when the primary HDU has no
/// data. An integer type reads the type the file stores, or its other signedness shifted by
/// `BZERO` as `AstroPy` writes it; a float type reads any image, with `BSCALE` and `BZERO`
/// applied in its precision.
///
/// A tile-compressed image, a binary table with `ZIMAGE = T` (roadmap 4.2.5.3), is read from
/// `decoded`, an `Array[u8, 1]` that the standard library's `fits` module decoded from the
/// table's tiles: the numbers of `ZBITPIX`'s type in the machine's byte order. For any other
/// HDU `decoded` is empty and the pixels are read from the file; of a gzipped file it is a FITS
/// file whose last HDU is the one asked for (roadmap 4.2.19.29). An empty path, which names no
/// file, says that `decoded` is a FITS file in memory, which is read in the file's place: that
/// of an HDU the program made (roadmap 4.2.19.4). With an empty path, an `ext` below 0 says that
/// `decoded` is a FITS header followed by a run's bytes, how far apart two runs start and a path,
/// and that the pixels it describes lie in such runs from `-ext` bytes into that file on: rows of a
/// larger image, `hdu.section[1000:3000, 20:40]` (roadmap 4.2.19.15).
///
/// Returns `true`, with the error at `error`, when the operating system refuses, or with the
/// kind `INVALID_DATA` when the file is not FITS, the HDU is a table that is not a compressed
/// image or another extension that is not an image, holds no image or one of another rank,
/// the image does not read as the type, the file ends inside it, or `decoded` is not the
/// compressed image's size.
///
/// Cost: the headers up to the HDU, one allocation, and one pass over the pixels, converted
/// from big-endian as they are read, on every core from 1 MiB on. The memory of a large compressed
/// image's `decoded` goes back to the system on the way, so the pixels are not in memory twice.
///
/// # Panics
///
/// Ends the program with a panic for an element number that is not a number type FITS holds,
/// which the checker never passes, or when the image does not fit in memory.
///
/// # Safety
///
/// `path` points to `length` readable bytes of UTF-8, `decoded` to a readable rank-1 array
/// header whose bytes may be written, and are not read after the call, `out` to `1 + 2 * rank`
/// writable 64-bit words and `error` to a writable [`RaisedError`].
///
/// # Example
///
/// See [`baryon_rt_fits_write`], whose file this reads.
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_fits_read(
    path: *const u8,
    length: usize,
    ext: i64,
    decoded: *const i64,
    element: u32,
    rank: usize,
    out: *mut i64,
    error: *mut RaisedError,
) -> bool {
    let pixel = pixel(element);
    // SAFETY: the caller guarantees `length` readable bytes of UTF-8 at `path`.
    let path = unsafe { text(path, length) };
    let mut copy = Vec::new();
    // SAFETY: the caller guarantees an array of bytes at `decoded` that it gives up, and waits.
    let decoded = unsafe { bytes_given(decoded, &mut copy) };
    // The file is looked into only where the pixels given start as a FITS file does.
    let unzipped = decoded.starts_with(b"SIMPLE  =") && fits::gzipped(path);
    let result = if unzipped {
        let source = fits::Source::unzipped(path, decoded);
        fits::read_hdu(source, -1).and_then(|hdu| read(source, ext, &hdu, pixel, rank, &mut []))
    } else if !path.is_empty() {
        let source = fits::Source::from(path);
        fits::read_hdu(source, ext).and_then(|hdu| read(source, ext, &hdu, pixel, rank, decoded))
    } else if ext < 0 {
        read_runs(decoded, ext.unsigned_abs(), pixel, rank)
    } else {
        let source = fits::Source::memory(decoded);
        fits::read_hdu(source, ext).and_then(|hdu| read(source, ext, &hdu, pixel, rank, &mut []))
    };
    // SAFETY: the caller guarantees `1 + 2 * rank` writable words at `out`, and `read` gives a
    // shape `rank` long.
    let write = |(data, shape): (*mut u8, Vec<usize>)| unsafe { write_header(out, data, &shape) };
    // SAFETY: the caller guarantees `error` is writable.
    unsafe { finish(result, write, error) }
}

/// Reads the image that the FITS header in `held` describes, whose pixels lie in runs in a file,
/// the first `offset` bytes in: text after the header gives the bytes of a run, how far apart two
/// start, and the file's path, parted by spaces, as `<std>/fits_section.byn` writes them.
fn read_runs(
    held: &[u8],
    offset: u64,
    pixel: Pixel,
    rank: usize,
) -> Result<(*mut u8, Vec<usize>), OsFailure> {
    let source = fits::Source::memory(held);
    let mut hdu = fits::read_hdu(source, 0)?;
    let told = usize::try_from(hdu.offset).ok();
    let told = told.and_then(|start| str::from_utf8(held.get(start..)?).ok());
    let parts = told.and_then(|told| {
        let mut parts = told.splitn(3, ' ');
        let length = parts.next()?.parse().ok().filter(|&length| length > 0)?;
        let pitch = parts.next()?.parse().ok()?;
        Some((fits::Runs { length, pitch }, parts.next()?))
    });
    let Some((runs, path)) = parts else {
        panic(Failure::Message("a FITS section without its place"), None);
    };
    hdu.offset = offset;
    read(
        fits::Source::runs(path, runs),
        0,
        &hdu,
        pixel,
        rank,
        &mut [],
    )
}

/// Reads the image of `hdu`, HDU `ext` of the file `source`, into new memory as `pixel`s:
/// the memory and the shape, the axes reversed. The memory is freed again when the read fails.
#[allow(unsafe_code, reason = "reads into memory it allocates")]
fn read(
    source: fits::Source<'_>,
    ext: i64,
    hdu: &fits::Hdu,
    pixel: Pixel,
    rank: usize,
    decoded: &mut [u8],
) -> Result<(*mut u8, Vec<usize>), OsFailure> {
    let path = source.path();
    let invalid = |message: String| OsFailure::new(ErrorKind::InvalidData, message, path);
    let tiled = hdu.tiled().map_err(invalid)?;
    let hdu = tiled.as_ref().unwrap_or(hdu);
    if let (None, Some(kind)) = (&tiled, hdu.not_image()) {
        let advice = if kind.ends_with("table") {
            "not an image; read it into a `DataFrame`"
        } else {
            "which is not read yet"
        };
        return Err(invalid(format!(
            "HDU {ext} of the FITS file is {kind}, {advice}"
        )));
    }
    if hdu.axes.is_empty() {
        return Err(invalid(format!(
            "HDU {ext} of the FITS file holds no image"
        )));
    }
    if hdu.axes.len() != rank {
        return Err(invalid(format!(
            "HDU {ext} of the FITS file holds an image of rank {}, not rank {rank} as the \
             program asks",
            hdu.axes.len()
        )));
    }
    let count = hdu
        .axes
        .iter()
        .try_fold(1_i64, |count, &length| {
            count.checked_mul(i64::try_from(length).ok()?)
        })
        .unwrap_or(i64::MAX);
    // A compressed image's pixels are not in the file as they are in memory: they arrive
    // already decoded, and must be the image's size before memory is taken for it.
    if tiled.is_some() {
        fits::check_decoded(path, hdu, decoded)?;
    } else {
        fits::image_in_file(source, hdu)?;
    }
    if !fits_memory(hdu.axes.iter().map(|&length| length as u64), pixel.size()) {
        return Err(invalid(format!(
            "HDU {ext} of the FITS file holds an image larger than memory can hold"
        )));
    }
    let size = pixel.size();
    let (pointer, layout) = match memory::array_layout(count, size, size)
        .and_then(|layout| Ok((memory::allocate_zeroed(layout)?, layout)))
    {
        Ok(memory) => memory,
        Err(failure) => panic(failure, None),
    };
    // SAFETY: the allocation holds `layout.size()` zeroed bytes that nothing else refers to; an
    // empty one is an aligned pointer that is never read through.
    let memory = unsafe { std::slice::from_raw_parts_mut(pointer.as_ptr(), layout.size()) };
    let result = if tiled.is_some() {
        fits::read_decoded(path, hdu, pixel, memory, decoded)
    } else {
        fits::read_image(source, hdu, pixel, memory)
    };
    if let Err(failure) = result {
        // SAFETY: `pointer` came from `allocate_zeroed` with this layout just above.
        unsafe { memory::deallocate(pointer, layout) };
        return Err(failure);
    }
    let shape = hdu.axes.iter().rev().copied().collect();
    Ok((pointer.as_ptr(), shape))
}

/// `fits.writeto(path, data, header, overwrite, checksum)`: writes the array whose header is at
/// `array`, of `rank` dimensions and elements of the type numbered `element`, to the file whose
/// path is the `length` bytes at `path`, as a FITS file of one image as `AstroPy` writes it: the
/// mandatory cards, with the `card_count` cards at `cards` that are not mandatory when `header`
/// is true (the program gave a header) or `EXTEND` when it is false, `END`, then every element
/// in row-major order, big-endian, with the unsigned types and `i8` shifted by `BZERO`. Adds
/// `CHECKSUM` and `DATASUM` cards, stamped with the time in UTC, when `checksum` is true.
/// Makes the file, or replaces the one there when `overwrite` is true. Returns `true`, with the
/// error at `error`, when the operating system refuses, with the kind `FILE_EXISTS` when the
/// file exists and `overwrite` is false, or with `INVALID_DATA` when a card is longer than 80
/// characters or not ASCII.
///
/// Cost: one pass over the elements, converted to big-endian as they are written; with
/// `checksum`, the header is written twice.
///
/// # Panics
///
/// Ends the program with a panic for an element number that is not a number type FITS holds,
/// which the checker never passes.
///
/// # Safety
///
/// `path` points to `length` readable bytes of UTF-8; `array` to a readable array header of
/// `rank` dimensions, whose every element its lengths and strides reach is readable and
/// unchanged during the call; `cards` to `card_count` readable [`TextValue`]s of UTF-8; and
/// `error` to a writable [`RaisedError`].
///
/// # Example
///
/// ```
/// use runtime::{
///     ELEMENT_I16, OwnedList, TextValue, baryon_rt_deallocate, baryon_rt_fits_cards,
///     baryon_rt_fits_read, baryon_rt_fits_verify, baryon_rt_fits_write,
/// };
/// use std::mem::MaybeUninit;
///
/// let path = std::env::temp_dir().join(format!("baryon-doc-fits-{}.fits", std::process::id()));
/// let path = path.to_str().unwrap();
/// let mut pixels = [1_i16, -2, 3, -4, 5, -6];
/// // A 2 by 3 image: the pointer, the lengths, then the strides.
/// let image = [pixels.as_mut_ptr() as i64, 2, 3, 3, 1];
/// let card = "OBJECT  = 'M31     '";
/// let cards = [TextValue { bytes: card.as_ptr(), word: card.len() as u64 }];
/// let mut loaded = [0_i64; 5];
/// // An empty array of decoded bytes: the image is not compressed.
/// let decoded = [0_i64, 0, 1];
/// let mut header = MaybeUninit::<OwnedList>::uninit();
/// let mut error = MaybeUninit::uninit();
/// // SAFETY: the path and the card are the strings' bytes, `image` describes `pixels`, and
/// // `loaded`, `header` and `error` are locals. The read pixels are freed once.
/// unsafe {
///     let failed = baryon_rt_fits_write(
///         path.as_ptr(), path.len(), image.as_ptr(), 2, ELEMENT_I16, cards.as_ptr(), 1, true,
///         true, true, error.as_mut_ptr(),
///     );
///     assert!(!failed);
///     let failed = baryon_rt_fits_verify(path.as_ptr(), path.len(), true, error.as_mut_ptr());
///     assert!(!failed);
///     let failed = baryon_rt_fits_read(
///         path.as_ptr(), path.len(), 0, decoded.as_ptr(), ELEMENT_I16, 2, loaded.as_mut_ptr(),
///         error.as_mut_ptr(),
///     );
///     assert!(!failed);
///     assert_eq!(loaded[1..], [2, 3, 3, 1]);
///     let data = loaded[0] as *mut u8;
///     assert_eq!(data.cast::<i16>().add(5).read(), -6);
///     baryon_rt_deallocate(data, 12, 2);
///     let failed = baryon_rt_fits_cards(
///         path.as_ptr(), path.len(), 0, header.as_mut_ptr(), error.as_mut_ptr(),
///     );
///     assert!(!failed);
///     // SIMPLE, BITPIX, NAXIS, NAXIS1, NAXIS2, OBJECT, CHECKSUM and DATASUM.
///     assert_eq!(header.assume_init().length, 8);
/// }
/// std::fs::remove_file(path).unwrap();
/// ```
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
#[allow(
    clippy::too_many_arguments,
    reason = "compiled code passes each part of the call as its own argument"
)]
pub unsafe extern "C" fn baryon_rt_fits_write(
    path: *const u8,
    length: usize,
    array: *const i64,
    rank: usize,
    element: u32,
    cards: *const TextValue,
    card_count: usize,
    header: bool,
    overwrite: bool,
    checksum: bool,
    error: *mut RaisedError,
) -> bool {
    let pixel = pixel(element);
    // SAFETY: the caller guarantees `length` readable bytes of UTF-8 at `path`.
    let path = unsafe { text(path, length) };
    let cards: &[TextValue] = if card_count == 0 {
        &[]
    } else {
        // SAFETY: the caller guarantees `card_count` readable values at `cards`.
        unsafe { std::slice::from_raw_parts(cards, card_count) }
    };
    let cards: Vec<String> = cards
        .iter()
        .map(|card| {
            let length = byte_count(card.word);
            // SAFETY: the caller guarantees each card points to `length` readable bytes of
            // UTF-8.
            unsafe { text(card.bytes, length) }.to_owned()
        })
        .collect();
    // SAFETY: the caller guarantees a header at `array`, whose first word is the pointer.
    let data = unsafe { array.cast::<*const u8>().read() };
    // SAFETY: the header's `rank` lengths follow the pointer.
    let lengths = unsafe { std::slice::from_raw_parts(array.wrapping_add(1), rank) };
    // SAFETY: and its `rank` strides follow the lengths.
    let strides = unsafe { std::slice::from_raw_parts(array.wrapping_add(1 + rank), rank) };
    let axes: Vec<usize> = lengths
        .iter()
        .rev()
        .map(|&length| usize::try_from(length).unwrap_or(0))
        .collect();
    let result = fits::write(
        path,
        pixel,
        &axes,
        header.then_some(&cards[..]),
        (overwrite, checksum),
        |writer| {
            let mut stored = Stored {
                writer,
                pixel,
                chunk: Vec::new(),
                written: 0,
            };
            // SAFETY: the caller's promise about the elements, passed on.
            unsafe { runs(&mut stored, data, lengths, strides, pixel.size()) }?;
            Ok(stored.written)
        },
    );
    // SAFETY: the caller guarantees `error` is writable.
    unsafe { finish(result, |()| {}, error) }
}

/// `fits.getdata(path, checksum=checking)`'s check, before the read: when `checking` is true,
/// checks the `CHECKSUM` and `DATASUM` cards of every HDU of the FITS file whose path is the
/// `length` bytes at `path` that has them, as `AstroPy` does when it opens a file with
/// `checksum=True`; when it is false, does nothing and returns `false`. Returns `true`,
/// with the error at `error`, when the operating system refuses, or with the kind
/// `INVALID_DATA` and `AstroPy`'s warning text, such as `Checksum verification failed for HDU
/// ('PRIMARY', 1).`, at the first card that does not match, or when the file is not FITS.
/// `AstroPy` warns there and reads on; a program gets an `OSError` instead.
///
/// Cost: one pass over the HDUs that have the cards; the others are skipped.
///
/// # Safety
///
/// `path` points to `length` readable bytes of UTF-8 and `error` to a writable
/// [`RaisedError`].
///
/// # Example
///
/// See [`baryon_rt_fits_write`], whose file this checks.
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_fits_verify(
    path: *const u8,
    length: usize,
    checking: bool,
    error: *mut RaisedError,
) -> bool {
    if !checking {
        return false;
    }
    // SAFETY: the caller guarantees `length` readable bytes of UTF-8 at `path`.
    let path = unsafe { text(path, length) };
    let result = fits::verify(path);
    // SAFETY: the caller guarantees `error` is writable.
    unsafe { finish(result, |()| {}, error) }
}

/// The pixel type of the element type numbered `element`.
///
/// # Panics
///
/// Ends the program with a panic for a number that is not a number type FITS holds, which the
/// checker never passes.
pub(super) fn pixel(element: u32) -> Pixel {
    match element {
        ELEMENT_U8 => Pixel::U8,
        ELEMENT_I8 => Pixel::I8,
        ELEMENT_I16 => Pixel::I16,
        ELEMENT_U16 => Pixel::U16,
        ELEMENT_I32 => Pixel::I32,
        ELEMENT_U32 => Pixel::U32,
        ELEMENT_I64 => Pixel::I64,
        ELEMENT_U64 => Pixel::U64,
        ELEMENT_F32 => Pixel::F32,
        ELEMENT_F64 => Pixel::F64,
        _ => panic(Failure::Message("FITS element type out of range"), None),
    }
}

/// A writer that stores elements as a FITS image holds them: the elements of `pixel` it is
/// given, in the machine's byte order, go to `writer` as [`fits::store`] turns them, a chunk that
/// fits the processor's cache at a time. It is given whole elements, as [`runs`] writes them.
struct Stored<'a> {
    /// Where the stored bytes go.
    writer: &'a mut dyn Write,
    /// The type of the elements.
    pixel: Pixel,
    /// The stored form of the chunk being written.
    chunk: Vec<u8>,
    /// How many bytes have gone to `writer`.
    written: u64,
}

impl Write for Stored<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let whole = bytes.len() - bytes.len() % self.pixel.size();
        if self.chunk.len() < whole.min(CHUNK) {
            self.chunk.resize(whole.min(CHUNK), 0);
        }
        for elements in bytes[..whole].chunks(CHUNK) {
            let stored = &mut self.chunk[..elements.len()];
            fits::store(elements, self.pixel, stored);
            self.writer.write_all(stored)?;
        }
        self.written += whole as u64;
        Ok(whole)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.writer.flush()
    }
}

#[cfg(test)]
#[allow(
    unsafe_code,
    reason = "the tests call the exported functions as compiled code does"
)]
mod tests;
