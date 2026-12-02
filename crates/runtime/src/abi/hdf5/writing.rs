//! The functions compiled code calls to write HDF5 files (decision 0052, amendment of
//! 2026-11-21): `h5by.File(path, "w")` makes a file and holds the runtime's [`WritingFile`],
//! one pointer; each change passes it a line, as `files::hdf5::writing` documents, with a new
//! dataset's values, and gets back the lines that describe what it added; and the drop of the
//! `File` frees it. The file on disk is complete after every change, so the drop writes
//! nothing; it only asks the operating system to flush the file to the disk.

use super::super::array_files::runs;
use super::super::files::{RaisedError, finish, raise};
use super::super::fits::pixel;
use super::super::netcdf::RaisedMessage;
use super::super::string_lists::{OwnedList, write_list};
use super::super::strings::text;
use super::super::text::owned;
use crate::files::OsFailure;
use crate::files::fits::Pixel;
use crate::files::hdf5::{ChangeFailure, WritingFile, worded};

/// `h5by.File(path, "w")`: makes a new, empty HDF5 file at the `length` bytes of `path`,
/// replacing any there, and writes the open file to `*out`. Returns `true`, with the error at
/// `error`, when the operating system refuses.
///
/// # Safety
///
/// `path` points to `length` readable bytes of UTF-8, `out` to a writable pointer and `error`
/// to a writable [`RaisedError`].
///
/// # Example
///
/// ```
/// use runtime::{
///     ELEMENT_F64, OwnedList, baryon_rt_hdf5_change, baryon_rt_hdf5_create, baryon_rt_hdf5_drop,
/// };
/// use std::mem::MaybeUninit;
///
/// let path = std::env::temp_dir().join(format!("baryon-doc-h5w-{}.h5", std::process::id()));
/// let path = path.to_str().unwrap();
/// let mut file = MaybeUninit::uninit();
/// let mut lines = MaybeUninit::<OwnedList>::uninit();
/// let mut error = MaybeUninit::uninit();
/// let mut values = [1.5_f64, 2.5, 3.5];
/// // A rank-1 array of three: the pointer, the length, then the stride.
/// let array = [values.as_mut_ptr() as i64, 3, 1];
/// // SAFETY: the path and the lines are the strings' bytes, `array` describes `values`, and
/// // `file`, `lines` and `error` are locals; the file is dropped once and not used after. The
/// // description lines are left to the process's end.
/// unsafe {
///     let made = baryon_rt_hdf5_create(
///         path.as_ptr(), path.len(), file.as_mut_ptr(), error.as_mut_ptr(),
///     );
///     assert!(!made);
///     let file = file.assume_init();
///     let group = "G\truns";
///     let failed = baryon_rt_hdf5_change(
///         file, group.as_ptr(), group.len(), std::ptr::null(), 0, ELEMENT_F64,
///         lines.as_mut_ptr(), error.as_mut_ptr(),
///     );
///     assert!(!failed);
///     // The element type and the lengths left empty, to be the array's.
///     let dataset = "D\truns/x\t\t";
///     let failed = baryon_rt_hdf5_change(
///         file, dataset.as_ptr(), dataset.len(), array.as_ptr(), 1, ELEMENT_F64,
///         lines.as_mut_ptr(), error.as_mut_ptr(),
///     );
///     assert!(!failed);
///     // One line, `D\t/runs/x\t<f8\t3`.
///     assert_eq!(lines.assume_init().length, 1);
///     baryon_rt_hdf5_drop(file);
/// }
/// // As long as the file h5py writes for `f.create_group("runs")`, then
/// // `f.create_dataset("runs/x", data=[1.5, 2.5, 3.5])`.
/// assert_eq!(std::fs::metadata(path).unwrap().len(), 2456);
/// std::fs::remove_file(path).unwrap();
/// ```
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_hdf5_create(
    path: *const u8,
    length: usize,
    out: *mut *mut WritingFile,
    error: *mut RaisedError,
) -> bool {
    // SAFETY: the caller guarantees `length` readable bytes of UTF-8 at `path`.
    let path = unsafe { text(path, length) };
    let result = WritingFile::create(path).map(Box::new);
    // SAFETY: the caller guarantees `out` is writable.
    let write = |file| unsafe { out.write(Box::into_raw(file)) };
    // SAFETY: the caller guarantees `error` is writable.
    unsafe { finish(result, write, error) }
}

/// A change to the open HDF5 file `file`, or to a file opened to read when `file` is null:
/// the `length` bytes at `line` are the change, as `files::hdf5::writing` documents. `array`,
/// when not null, is the header of the values of a new dataset or of an attribute's numbers,
/// an array of `rank` dimensions and elements of the type numbered `element`; where the line
/// leaves a dataset's or an attribute's element type and lengths empty, they are the array's.
/// Writes to `out` a new `list[str]` of the lines that describe what the change added, as a
/// file read is described.
///
/// Returns `true`, with the error at `error`, a `Raises[list[str], OSError | ValueError]`:
/// h5py's `ValueError`, tag 1, when h5py refuses the change (a name already taken, a group
/// that is not there), the line is not a change the module writes, the array does not fill
/// the dataset, or `file` is null, with h5py's message for a file opened to read; a refused
/// change leaves the file as it was. An `OSError`, tag 0, when the operating system refuses.
///
/// Cost: the array's elements gathered once, then the structures the change touched and the
/// new values written.
///
/// # Panics
///
/// Ends the program with a panic for an element number that is not a number type, which the
/// checker never passes, or when the system has no memory left.
///
/// # Safety
///
/// `file` is null or came from [`baryon_rt_hdf5_create`], is not dropped, and nothing else uses
/// it during the call; `line` points to `length` readable bytes of UTF-8; `array`, unless null,
/// to a readable array header of `rank` dimensions, whose every element its lengths and
/// strides reach is readable and unchanged during the call; `out` to a writable
/// [`OwnedList`]; and `error` to a writable `Raises[list[str], OSError | ValueError]`.
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
#[allow(
    clippy::too_many_arguments,
    reason = "compiled code passes each part of the call as its own argument"
)]
pub unsafe extern "C" fn baryon_rt_hdf5_change(
    file: *mut WritingFile,
    line: *const u8,
    length: usize,
    array: *const i64,
    rank: usize,
    element: u32,
    out: *mut OwnedList,
    error: *mut RaisedError,
) -> bool {
    if file.is_null() {
        // SAFETY: the caller guarantees `length` readable bytes of UTF-8 at `line`.
        let line = unsafe { text(line, length) };
        let refused = worded(
            line,
            "Unable to synchronously create object (no write intent on file)",
        );
        // SAFETY: the caller's promises about `out` and `error`, passed on.
        return unsafe { finish_change(Err(ChangeFailure::Refused(refused)), out, error) };
    }
    // SAFETY: the caller guarantees a non-null `file` is a live `WritingFile` used by nothing
    // else.
    let file = unsafe { &mut *file };
    // SAFETY: the caller guarantees `length` readable bytes of UTF-8 at `line`.
    let line = unsafe { text(line, length) };
    let mut values = Vec::new();
    let mut line = line.to_owned();
    if !array.is_null() {
        let pixel = pixel(element);
        // SAFETY: the caller guarantees a header at `array`, whose first word is the pointer.
        let data = unsafe { array.cast::<*const u8>().read() };
        // SAFETY: the header's `rank` lengths follow the pointer.
        let lengths = unsafe { std::slice::from_raw_parts(array.wrapping_add(1), rank) };
        // SAFETY: and its `rank` strides follow the lengths.
        let strides = unsafe { std::slice::from_raw_parts(array.wrapping_add(1 + rank), rank) };
        // SAFETY: the caller's promise about the elements, passed on; writing to a `Vec`
        // cannot fail.
        let gathered = unsafe { runs(&mut values, data, lengths, strides, pixel.size()) };
        if let Err(failure) = gathered {
            let failure = ChangeFailure::Os(OsFailure::from_io(&failure, file.path()));
            // SAFETY: the caller's promises about `out` and `error`, passed on.
            return unsafe { finish_change(Err(failure), out, error) };
        }
        line = filled(&line, numpy(pixel), lengths);
    }
    let result = file.change(&line, &values);
    // SAFETY: the caller's promises about `out` and `error`, passed on.
    unsafe { finish_change(result, out, error) }
}

/// Writes `result`'s lines to `out` as a new `list[str]` and returns `false`, or raises its
/// failure at `error` and returns `true`: an `OSError`, tag 0, or h5py's `ValueError`, tag 1,
/// one owned `str`, its `message`, where the `OSError` would start.
///
/// # Safety
///
/// `out` points to a writable [`OwnedList`] and `error` to a writable
/// `Raises[list[str], OSError | ValueError]`.
#[allow(unsafe_code, reason = "writes values compiled code owns")]
unsafe fn finish_change(
    result: Result<Vec<String>, ChangeFailure>,
    out: *mut OwnedList,
    error: *mut RaisedError,
) -> bool {
    match result {
        Ok(lines) => {
            let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
            // SAFETY: the caller guarantees `out` is writable.
            unsafe { write_list(&lines, out) };
            false
        }
        // SAFETY: the caller guarantees `error` is writable.
        Err(ChangeFailure::Os(failure)) => unsafe { raise(&failure, error) },
        Err(ChangeFailure::Refused(message)) => {
            let raised = RaisedMessage {
                tag: 1,
                message: owned(&message),
            };
            // SAFETY: the caller guarantees `error` is writable and holds this error type,
            // laid out as a `RaisedMessage`: an `OSError` and an `OwnedText` both start at
            // offset 8.
            unsafe { error.cast::<RaisedMessage>().write(raised) };
            true
        }
    }
}

/// `line` with the element type `name` and the `lengths` of the array given with it where a
/// `D` or an `A` line leaves them empty; any other line as it is.
fn filled(line: &str, name: &str, lengths: &[i64]) -> String {
    let mut fields: Vec<&str> = line.split('\t').collect();
    let at = match fields.first() {
        Some(&"D") => 2,
        Some(&"A") => 3,
        _ => return line.to_owned(),
    };
    let shape: Vec<String> = lengths.iter().map(i64::to_string).collect();
    let shape = shape.join(",");
    if fields.len() > at + 1 && fields[at].is_empty() && fields[at + 1].is_empty() {
        fields[at] = name;
        fields[at + 1] = &shape;
    }
    fields.join("\t")
}

/// The name `NumPy` gives the element type `pixel`.
fn numpy(pixel: Pixel) -> &'static str {
    match pixel {
        Pixel::U8 => "|u1",
        Pixel::I8 => "|i1",
        Pixel::I16 => "<i2",
        Pixel::U16 => "<u2",
        Pixel::I32 => "<i4",
        Pixel::U32 => "<u4",
        Pixel::I64 => "<i8",
        Pixel::U64 => "<u8",
        Pixel::F32 => "<f4",
        Pixel::F64 => "<f8",
    }
}

/// The drop of an `h5by.File`: frees the open file, or does nothing for a null `file`, a file
/// opened to read. The file on disk is already complete and closed, so nothing is written;
/// the operating system is only asked to flush it to the disk, and nothing can fail.
///
/// # Safety
///
/// `file` is null or came from [`baryon_rt_hdf5_create`], is not used during the call, and
/// compiled code never uses it again.
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_hdf5_drop(file: *mut WritingFile) {
    if !file.is_null() {
        // SAFETY: the caller guarantees a non-null `file` came from `Box::into_raw` and is
        // used no more.
        drop(unsafe { Box::from_raw(file) });
    }
}

#[cfg(test)]
mod tests {
    use super::filled;

    #[test]
    fn an_arrays_type_and_lengths_fill_only_empty_fields() {
        assert_eq!(filled("D\tx\t\t", "<f8", &[2, 3]), "D\tx\t<f8\t2,3");
        assert_eq!(
            filled("D\tx\t\t\t\tshuffle", "<i4", &[4]),
            "D\tx\t<i4\t4\t\tshuffle"
        );
        assert_eq!(filled("A\tx\tw\t\t", "|u1", &[]), "A\tx\tw\t|u1\t");
        assert_eq!(filled("D\tx\t<f4\t2", "<f8", &[2]), "D\tx\t<f4\t2");
        assert_eq!(filled("G\tx", "<f8", &[2]), "G\tx");
    }
}
