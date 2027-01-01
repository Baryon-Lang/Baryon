//! The runtime: the code linked into every compiled program, beside the program's own.
//!
//! The compiler turns a program into machine code, but some of what that code does is the same in
//! every program and is written once, here: getting memory from the system, ending the program
//! when a check fails, printing, and running `prange` loops on every core. The design plan asks
//! for a runtime "as small as C's": no garbage collector, no scheduler, no reflection.
//!
//! Where it sits: the runtime is not part of the compiler. It is built as a static library
//! (`libruntime.a`) that the driver links into each program (roadmap 1.11), and the backend emits
//! calls to the functions it exports (roadmap 1.10). It is the one crate of kind `runtime`, which
//! may depend on no other workspace crate, so nothing from the compiler ends up inside a user's
//! program (decision 0021).
//!
//! What compiled code calls, all with C names and the C calling convention:
//!
//! | Function | Job |
//! | --- | --- |
//! | [`baryon_rt_allocate`], [`baryon_rt_deallocate`] | Heap memory for a value, from the system allocator |
//! | [`baryon_rt_allocate_array`] | Memory for an array's elements, checking the length and the size; an IR `NewArray` |
//! | [`baryon_rt_allocate_zeroed_array`] | The same with every byte zero; an IR `ZeroedArray` |
//! | [`baryon_rt_panic`] | End the program with a message the compiler wrote, such as a failed `assert` |
//! | [`baryon_rt_panic_index`] | End the program for an index out of range (decision 0010) |
//! | [`baryon_rt_panic_slice`] | End the program for a slice out of range |
//! | [`baryon_rt_panic_length_mismatch`] | End the program for arrays of different lengths combined element by element |
//! | [`baryon_rt_panic_reshape`] | End the program for `a.reshape(shape)` with a shape of a different size |
//! | [`baryon_rt_panic_stepped_slice`] | End the program for `xs[::2] = ys` with a `list` of another length than the slice |
//! | [`baryon_rt_panic_unpack`] | End the program for `a, b = xs` with a `list` of another length |
//! | [`baryon_rt_error_raised`], [`baryon_rt_error_started`], [`baryon_rt_error_passed`], [`baryon_rt_error_trail`] | Note where an error was raised and each call it left, and print them when it ends the program, in a debug build |
//! | [`baryon_rt_chunk_count`], [`baryon_rt_parallel_for`] | Run a `prange` loop on the thread pool, in fixed chunks |
//! | [`baryon_rt_accumulator_new`], [`baryon_rt_accumulator_slot`], [`baryon_rt_accumulator_table`], [`baryon_rt_accumulator_chunk_done`], [`baryon_rt_accumulator_finish`] | Give each chunk of a `prange` loop private blocks of an array listed in `accumulate=`, and combine them into it in the fixed tree |
//! | [`baryon_rt_print_i64`], [`baryon_rt_print_u64`], [`baryon_rt_print_f64`], [`baryon_rt_print_f32`], [`baryon_rt_print_bool`], [`baryon_rt_print_str`] | Print one argument of `print` to standard output, or a field of an error that ends `main` to standard error, as Python writes it |
//! | [`baryon_rt_print_missing_file`] | Say which folder was looked in for a missing file, under the error that ended `main` |
//! | [`baryon_rt_show_begin`], [`baryon_rt_show_end`] | Stand around a call of a class's `__str__` or `__repr__` that `print` or an f-string makes (decision 0108) |
//! | [`baryon_rt_text_new`], [`baryon_rt_text_str`], [`baryon_rt_text_i64`], [`baryon_rt_text_u64`], [`baryon_rt_text_f64`], [`baryon_rt_text_f32`], [`baryon_rt_text_bool`], [`baryon_rt_text_captured`], [`baryon_rt_text_finish`] | Build an owned `str` from pieces, each value formatted with a [`FormatSpec`] as Python's `format` writes it: an f-string or a `+` |
//! | [`baryon_rt_text_copy`] | Copy a `str` into memory of its own, for `copy()` |
//! | [`baryon_rt_text_append`] | Add to the end of a `str` where it is, for `text += piece` |
//! | [`baryon_rt_sum_f64`], [`baryon_rt_sum_f32`] | Add a float array's elements in `NumPy`'s pairwise order, for `a.sum()` |
//! | [`baryon_rt_reduce_lines_f64`], [`baryon_rt_reduce_lines_f32`] | The sum, smallest, largest or summed squares of each line along an axis of a large array, on every core |
//! | [`baryon_rt_sum_strided_f64`], [`baryon_rt_sum_strided_f32`] | The same for an `Array` that may be a view, with any strides |
//! | [`baryon_rt_pairwise_leaves`], [`baryon_rt_pairwise_leaf_end`], [`baryon_rt_pairwise_combine_f64`], [`baryon_rt_pairwise_combine_f32`] | Sum a whole-array expression one pairwise leaf at a time without storing it, with the bits of `a.sum()` (decision 0041) |
//! | [`baryon_rt_dot_f64`], [`baryon_rt_dot_f32`] | Add the products of two float arrays' elements in the same order, for `a.dot(b)` |
//! | [`baryon_rt_dot_strided_f64`], [`baryon_rt_dot_strided_f32`] | The same for two rank-1 `Array`s that may be views, each with its stride |
//! | [`baryon_rt_sin_f64`], [`baryon_rt_cos_f64`], [`baryon_rt_tan_f64`], [`baryon_rt_asin_f64`], [`baryon_rt_acos_f64`], [`baryon_rt_atan_f64`], [`baryon_rt_atan2_f64`], [`baryon_rt_exp_f64`], [`baryon_rt_log_f64`], [`baryon_rt_log2_f64`], [`baryon_rt_log10_f64`], [`baryon_rt_pow_f64`], [`baryon_rt_sinh_f64`], [`baryon_rt_cosh_f64`], [`baryon_rt_tanh_f64`], [`baryon_rt_cbrt_f64`], [`baryon_rt_hypot_f64`] | The `math` functions, each correctly rounded: the float nearest the exact value, on every platform |
//! | [`baryon_rt_exp_f64x8`], [`baryon_rt_log_f64x8`], [`baryon_rt_log2_f64x8`], [`baryon_rt_log10_f64x8`], [`baryon_rt_sin_f64x8`], [`baryon_rt_cos_f64x8`], [`baryon_rt_sin_and_cos_f64x8`], [`baryon_rt_pow_f64x8`], [`baryon_rt_asin_f64x8`], [`baryon_rt_atan_f64x8`], [`baryon_rt_atan2_f64x8`], [`baryon_rt_hypot_f64x8`] | The same of eight numbers at once, with the same bits, for a loop the compiler vectorizes |
//! | [`baryon_rt_sin_f32`], [`baryon_rt_cos_f32`], [`baryon_rt_tan_f32`], [`baryon_rt_asin_f32`], [`baryon_rt_acos_f32`], [`baryon_rt_atan_f32`], [`baryon_rt_atan2_f32`], [`baryon_rt_exp_f32`], [`baryon_rt_log_f32`], [`baryon_rt_log2_f32`], [`baryon_rt_log10_f32`], [`baryon_rt_pow_f32`], [`baryon_rt_sinh_f32`], [`baryon_rt_cosh_f32`], [`baryon_rt_tanh_f32`], [`baryon_rt_cbrt_f32`], [`baryon_rt_hypot_f32`] | The same for an `f32` |
//! | [`baryon_rt_sin_and_cos_f64`] | The sine and the cosine of one angle, for less than the price of both |
//! | [`baryon_rt_print_complex128`], [`baryon_rt_print_complex64`] | Print a complex number as Python's `repr` writes it, such as `(1+2j)` |
//! | [`baryon_rt_power_complex128`], [`baryon_rt_power_complex64`] | `z ** w` on complex numbers, as Python computes it |
//! | [`baryon_rt_str_compare`], [`baryon_rt_str_contains`], [`baryon_rt_str_length`] | Compare two `str`s by code point, find one inside another, and count characters, for `==`, `<`, `in` and `len` of `str` |
//! | [`baryon_rt_print_array`] | Print an array as `NumPy`'s `print` writes an `ndarray`, such as `[1.  2.5]`, its element type one of the `ELEMENT_*` constants (decision 0033) |
//! | [`baryon_rt_print_str_quoted`] | Print a `str` inside a tuple or struct, or a field of an error that ends `main`, as Python's `repr` writes it, quoted |
//! | [`baryon_rt_dict_find`], [`baryon_rt_dict_insert`], [`baryon_rt_dict_copy`], [`baryon_rt_dict_remove`], [`baryon_rt_dict_next`], [`baryon_rt_dict_last`], [`baryon_rt_dict_length`], [`baryon_rt_dict_free`] | The hash table behind `dict`: find a key, add one, copy a table, remove an entry, step through the entries in insertion order, find the newest, count and free (decision 0035) |
//! | [`baryon_rt_panic_item`] | End the program for `xs.remove(value)` or `xs.index(value)` of a value that is not in the `list` |
//! | [`baryon_rt_panic_key`] | End the program for `d[k]` of a key that is not in the `dict` |
//! | [`baryon_rt_panic_element`] | End the program for `s.remove(x)` of an element that is not in the `set` |
//! | [`baryon_rt_argument_count`], [`baryon_rt_argument`], [`baryon_rt_environment_get`], [`baryon_rt_exit`] | Read the command-line arguments and an environment variable as owned `str`s, and end the program with an exit status, for `sys.argv`, `os.environ` and `sys.exit` (decision 0036) |
//! | [`baryon_rt_file_open`], [`baryon_rt_file_read`], [`baryon_rt_file_read_line`], [`baryon_rt_file_read_lines`], [`baryon_rt_file_write`], [`baryon_rt_file_flush`], [`baryon_rt_file_close`], [`baryon_rt_file_drop`], [`baryon_rt_file_share`] | Open a text file and read, write, flush and close it, or give a second handle on it, each failure written as an `OSError` the way a compiled function raises one (decision 0036) |
//! | [`baryon_rt_environment_entries`] | List every environment variable's name and value, for `os.environ.copy()` |
//! | [`baryon_rt_path_part`], [`baryon_rt_path_join`], [`baryon_rt_path_is`] | The parts of a `pathlib.Path` as CPython's `pathlib` gives them, joining with `/`, and whether a path names a file or a directory (decision 0036) |
//! | [`baryon_rt_path_list`], [`baryon_rt_path_entries`], [`baryon_rt_path_glob`], [`baryon_rt_path_remove`], [`baryon_rt_path_rename`], [`baryon_rt_path_make_directory`], [`baryon_rt_path_remove_directory`], [`baryon_rt_path_copy`], [`baryon_rt_path_fact`], [`baryon_rt_current_directory`] | List a directory, with or without what each entry is, find the paths that match a pattern, remove and rename a file, make and remove directories, copy a file, read a file's size and times and read the current directory, each failure written as an `OSError` |
//! | [`baryon_rt_array_from_file`], [`baryon_rt_array_to_file`] | Read a file of raw elements into a new array and write an array's elements to a file, as `NumPy`'s `fromfile` and `tofile` do, or save a FITS file opened with `mode="update"`, each failure an `OSError` (decision 0036) |
//! | [`baryon_rt_array_load`], [`baryon_rt_array_load_member`], [`baryon_rt_array_save`] | Read a `.npy` file, or one taken out of a `.npz` archive, into a new array of the element type and rank the program names, and write an array as one, as `NumPy`'s `load` and `save` do, each failure an `OSError` (decision 0043) |
//! | [`baryon_rt_fits_cards`], [`baryon_rt_fits_read`], [`baryon_rt_fits_write`], [`baryon_rt_fits_verify`] | Read the header cards and the image of one HDU of a FITS file, write an array as a FITS image with a program's cards, and check a file's `CHECKSUM` and `DATASUM` cards, as `AstroPy`'s `getheader`, `getdata`, `writeto` and `checksum=True` do, each failure an `OSError` (decision 0044) |
//! | [`baryon_rt_netcdf_open`], [`baryon_rt_netcdf_chunks`], [`baryon_rt_netcdf_read`] | Describe the header of a `NetCDF` file, classic or NetCDF-4, list a NetCDF-4 variable's deflated chunks for the standard library's `zlib` to inflate, and read one of its variables into a new array, scaled as `netCDF4` scales it, for the `netCDF4` module's `Dataset`, each failure an `OSError` (decisions 0047 and 0052) |
//! | [`baryon_rt_netcdf_define`], [`baryon_rt_netcdf_write`] | Apply one change (a new file, a dimension, a variable or an attribute) to a `NetCDF` classic file, and write an array as all the values of one of its variables, packed as `netCDF4` packs them, each failure an `OSError` (decision 0047) |
//! | [`baryon_rt_hdf5_open`], [`baryon_rt_hdf5_chunks`], [`baryon_rt_hdf5_read`] | Describe the groups, datasets and attributes of an HDF5 file, list a dataset's deflated chunks for the standard library's `zlib` to inflate, and read the dataset into a new array, for the `h5by` module, each failure an `OSError` (decision 0052) |
//! | [`baryon_rt_hdf5_create`], [`baryon_rt_hdf5_change`], [`baryon_rt_hdf5_drop`] | Make an HDF5 file kept open in memory, apply one change to it (a group, a dataset with its values, or an attribute), writing only what the change touched, laid out byte for byte as h5py lays it out, and giving back the lines that describe what it added, and free it; a change h5py refuses raises its `ValueError`, any other failure an `OSError` (decision 0052) |
//! | [`baryon_rt_file_standard`], [`baryon_rt_file_print`], [`baryon_rt_input`] | Make the `File` that `sys.stdin`, `sys.stdout` or `sys.stderr` gives, write a `print(..., file=f)` to its file, and read a line for `input`, raising `EOFError` at the end of the input (decision 0036) |
//! | [`baryon_rt_subprocess_run`] | Run another program from an argument list, with no shell, wait for it and write a [`CompletedProcess`]: its exit status and, when asked, its output, for `subprocess.run` (decision 0036) |
//! | [`baryon_rt_monotonic_clock`], [`baryon_rt_wall_clock`] | Read a clock that never goes back and the system's date, as `f64` seconds, for `time.perf_counter`, `time.monotonic` and `time.time` (roadmap 1.13.19) |
//! | [`baryon_rt_format_spec`], [`baryon_rt_format_filled`] | Read a format specification the program made as it ran, `f"{x:{spec}}"`, and check one whose width or precision alone is a value, `f"{x:{width}.2f}"` |
//! | [`baryon_rt_system_number`] | A clock in whole nanoseconds, the process id or the number of processors, for the standard `time` and `os` modules (roadmap 1.7.155) |
//! | [`baryon_rt_local_offset`] | How many seconds the computer's own clock is ahead of UTC at a moment, for the standard `datetime` module (roadmap 1.7.118) |
//! | [`baryon_rt_sleep`] | Stop the calling thread for a number of seconds, for `time.sleep` (roadmap 1.7.92) |
//! | [`baryon_rt_start`] | Have calls that go too deep reported, before the C `main` runs the program |
//! | [`baryon_rt_flush`] | Write out a line `print(..., end="")` left unended, before the C `main` returns |
//! | [`baryon_rt_warn`], [`baryon_rt_warn_counted`], [`baryon_rt_warnings_filter`], [`baryon_rt_warnings_reset`], [`baryon_rt_warnings_save`], [`baryon_rt_warnings_restore`], [`baryon_rt_warnings_record`], [`baryon_rt_warnings_recorded`], [`baryon_rt_warnings_record_text`], [`baryon_rt_warnings_record_line`], [`baryon_rt_warnings_close`], [`baryon_rt_warnings_fail`] | Issue a warning, shown on standard error, recorded, ignored or turned into a panic as the thread's filters decide, change those filters, and read what a `catch_warnings(record=True)` block recorded, and fail a `bytest.warns` block, for the `warnings` and `bytest` modules (decision 0082) |
//!
//! A panic prints its message, the [`Location`] of the check and, when the program has debug
//! information, a backtrace of its `.byn` frames to standard error, then exits with status 101. Panics cannot be caught (decision 0005), so the runtime never unwinds.
//!
//! This crate is the one place outside a backend where `unsafe` code is allowed, under the rules
//! decision 0021 sets: each item that uses it says why, each `unsafe` block carries a
//! `// SAFETY:` comment and does one unsafe thing, and the logic lives in safe functions the
//! exported wrappers call.
//!
//! # Example
//!
//! The calls compiled code makes for `a = zeros(n)` followed by `a[i]` with `i` out of range,
//! written in Rust:
//!
//! ```no_run
//! use runtime::{Location, baryon_rt_allocate_array, baryon_rt_deallocate, baryon_rt_panic_index};
//!
//! static ALLOCATION: Location = Location::new("heat.byn", 4, 9);
//! static INDEX: Location = Location::new("heat.byn", 5, 5);
//!
//! let (n, i) = (8_i64, 10_i64);
//! // SAFETY: the locations are statics; the elements are written before they are read and
//! // freed once with the size they were allocated with.
//! unsafe {
//!     let a = baryon_rt_allocate_array(n, 8, 8, &ALLOCATION).cast::<f64>();
//!     for index in 0..8 {
//!         a.add(index).write(0.0);
//!     }
//!     if !(0..n).contains(&i) {
//!         // Prints "panic: index 10 is out of range for dimension 0 of length 8" and
//!         // "  --> heat.byn:5:5", then exits with status 101.
//!         baryon_rt_panic_index(i, 0, n, &INDEX);
//!     }
//!     baryon_rt_deallocate(a.cast(), 64, 8);
//! }
//! ```

mod abi;
mod accumulate;
mod along;
mod backtrace;
mod complex;
mod deep_calls;
mod dict;
mod files;
mod format;
mod globs;
mod gpu;
mod large_blocks;
mod length_word;
mod location;
mod matrix;
mod memory;
mod net;
mod numbers;
mod panic;
mod panic_notes;
mod parallel;
mod paths;
mod philox;
mod print;
mod print_array;
mod radix;
mod rounded;
mod sha1;
mod sha256;
mod sha512;
mod shortest;
mod sort_doubles;
mod sort_lanes;
mod streams;
mod strings;
mod subprocess;
mod sum;
mod system_library;
mod trail;
mod view;
mod warnings;
mod window;

pub use abi::{
    ArrayHeader, CompletedProcess, DatedText, DeviceBuffer, DeviceError, DeviceKernel,
    DeviceMemory, ELEMENT_BOOL, ELEMENT_COMPLEX64, ELEMENT_COMPLEX128, ELEMENT_F32, ELEMENT_F64,
    ELEMENT_I8, ELEMENT_I16, ELEMENT_I32, ELEMENT_I64, ELEMENT_U8, ELEMENT_U16, ELEMENT_U32,
    ELEMENT_U64, ElementLayout, FailedDeviceCheck, FilledSpec, Gemm, HashConstants, HashState,
    HashedBytes, NetReceived, NetSent, NetText, OsError, OwnedList, OwnedText, RaisedDeviceError,
    RaisedEndOfInput, RaisedError, RaisedValueError, SineAndCosine, SortedText, TextBuilder,
    TextValue, ValueError, WindowBytes, WindowCopied, WindowNumbers, WindowPicture, WindowTitle,
    baryon_rt_accumulator_chunk_done, baryon_rt_accumulator_finish, baryon_rt_accumulator_new,
    baryon_rt_accumulator_slot, baryon_rt_accumulator_table, baryon_rt_acos_f32,
    baryon_rt_acos_f64, baryon_rt_allocate, baryon_rt_allocate_array,
    baryon_rt_allocate_zeroed_array, baryon_rt_argument, baryon_rt_argument_count,
    baryon_rt_array_decode, baryon_rt_array_from_file, baryon_rt_array_load,
    baryon_rt_array_load_member, baryon_rt_array_save, baryon_rt_array_to_file, baryon_rt_asin_f32,
    baryon_rt_asin_f64, baryon_rt_asin_f64x8, baryon_rt_atan_f32, baryon_rt_atan_f64,
    baryon_rt_atan_f64x8, baryon_rt_atan2_f32, baryon_rt_atan2_f64, baryon_rt_atan2_f64x8,
    baryon_rt_cbrt_f32, baryon_rt_cbrt_f64, baryon_rt_chunk_count, baryon_rt_cos_f32,
    baryon_rt_cos_f64, baryon_rt_cos_f64x8, baryon_rt_cosh_f32, baryon_rt_cosh_f64,
    baryon_rt_current_directory, baryon_rt_datetime_iso_letter, baryon_rt_deallocate,
    baryon_rt_dict_copy, baryon_rt_dict_find, baryon_rt_dict_free, baryon_rt_dict_insert,
    baryon_rt_dict_last, baryon_rt_dict_length, baryon_rt_dict_next, baryon_rt_dict_remove,
    baryon_rt_dot_f32, baryon_rt_dot_f64, baryon_rt_dot_strided_f32, baryon_rt_dot_strided_f64,
    baryon_rt_environment_entries, baryon_rt_environment_get, baryon_rt_error_passed,
    baryon_rt_error_raised, baryon_rt_error_started, baryon_rt_error_trail, baryon_rt_exit,
    baryon_rt_exp_f32, baryon_rt_exp_f64, baryon_rt_exp_f64x8, baryon_rt_file_close,
    baryon_rt_file_drop, baryon_rt_file_flush, baryon_rt_file_open, baryon_rt_file_print,
    baryon_rt_file_read, baryon_rt_file_read_line, baryon_rt_file_read_lines, baryon_rt_file_share,
    baryon_rt_file_standard, baryon_rt_file_write, baryon_rt_fits_cards, baryon_rt_fits_read,
    baryon_rt_fits_verify, baryon_rt_fits_write, baryon_rt_flush, baryon_rt_format_filled,
    baryon_rt_format_spec, baryon_rt_gpu_allocate, baryon_rt_gpu_allocate_like, baryon_rt_gpu_copy,
    baryon_rt_gpu_device, baryon_rt_gpu_free, baryon_rt_gpu_read, baryon_rt_gpu_run,
    baryon_rt_gpu_write, baryon_rt_hashlib_sha1, baryon_rt_hashlib_sha256,
    baryon_rt_hashlib_sha512, baryon_rt_hdf5_change, baryon_rt_hdf5_chunks, baryon_rt_hdf5_create,
    baryon_rt_hdf5_drop, baryon_rt_hdf5_open, baryon_rt_hdf5_read, baryon_rt_hypot_f32,
    baryon_rt_hypot_f64, baryon_rt_hypot_f64x8, baryon_rt_input, baryon_rt_local_offset,
    baryon_rt_log_f32, baryon_rt_log_f64, baryon_rt_log_f64x8, baryon_rt_log2_f32,
    baryon_rt_log2_f64, baryon_rt_log2_f64x8, baryon_rt_log10_f32, baryon_rt_log10_f64,
    baryon_rt_log10_f64x8, baryon_rt_matrix_product_f32, baryon_rt_matrix_product_f64,
    baryon_rt_monotonic_clock, baryon_rt_multiply_matrices_f32, baryon_rt_multiply_matrices_f64,
    baryon_rt_netcdf_chunks, baryon_rt_netcdf_define, baryon_rt_netcdf_open, baryon_rt_netcdf_read,
    baryon_rt_netcdf_write, baryon_rt_pairwise_combine_f32, baryon_rt_pairwise_combine_f64,
    baryon_rt_pairwise_leaf_end, baryon_rt_pairwise_leaves, baryon_rt_panic,
    baryon_rt_panic_element, baryon_rt_panic_exponent, baryon_rt_panic_index, baryon_rt_panic_item,
    baryon_rt_panic_key, baryon_rt_panic_length_mismatch, baryon_rt_panic_reshape,
    baryon_rt_panic_slice, baryon_rt_panic_stepped_slice, baryon_rt_panic_unpack,
    baryon_rt_parallel_for, baryon_rt_path_copy, baryon_rt_path_entries, baryon_rt_path_fact,
    baryon_rt_path_glob, baryon_rt_path_is, baryon_rt_path_join, baryon_rt_path_list,
    baryon_rt_path_make_directory, baryon_rt_path_part, baryon_rt_path_remove,
    baryon_rt_path_remove_directory, baryon_rt_path_rename, baryon_rt_philox_new,
    baryon_rt_philox_uniform, baryon_rt_pow_f32, baryon_rt_pow_f64, baryon_rt_pow_f64x8,
    baryon_rt_power_complex64, baryon_rt_power_complex128, baryon_rt_print_array,
    baryon_rt_print_bool, baryon_rt_print_complex64, baryon_rt_print_complex128,
    baryon_rt_print_f32, baryon_rt_print_f64, baryon_rt_print_i64, baryon_rt_print_missing_file,
    baryon_rt_print_str, baryon_rt_print_str_quoted, baryon_rt_print_u64,
    baryon_rt_reduce_lines_f32, baryon_rt_reduce_lines_f64, baryon_rt_round_f32,
    baryon_rt_round_f64, baryon_rt_round_i64, baryon_rt_show_begin, baryon_rt_show_end,
    baryon_rt_sin_and_cos_f64, baryon_rt_sin_and_cos_f64x8, baryon_rt_sin_f32, baryon_rt_sin_f64,
    baryon_rt_sin_f64x8, baryon_rt_sinh_f32, baryon_rt_sinh_f64, baryon_rt_sleep, baryon_rt_sort,
    baryon_rt_sort_keys_alike, baryon_rt_sort_keys_piece, baryon_rt_sort_paths, baryon_rt_sort_str,
    baryon_rt_start, baryon_rt_str_capitalize, baryon_rt_str_code_of, baryon_rt_str_compare,
    baryon_rt_str_contains, baryon_rt_str_count, baryon_rt_str_encode, baryon_rt_str_ends_with,
    baryon_rt_str_find, baryon_rt_str_find_within, baryon_rt_str_from_code, baryon_rt_str_index,
    baryon_rt_str_is_digit, baryon_rt_str_is_kind, baryon_rt_str_join, baryon_rt_str_length,
    baryon_rt_str_lower, baryon_rt_str_pad, baryon_rt_str_parse_float, baryon_rt_str_parse_int,
    baryon_rt_str_partition, baryon_rt_str_remove_affix, baryon_rt_str_replace,
    baryon_rt_str_replace_at_most, baryon_rt_str_split, baryon_rt_str_split_at_most,
    baryon_rt_str_split_lines, baryon_rt_str_split_whitespace,
    baryon_rt_str_split_whitespace_at_most, baryon_rt_str_starts_with, baryon_rt_str_strip,
    baryon_rt_str_strip_characters, baryon_rt_str_swap_case, baryon_rt_str_take,
    baryon_rt_str_title, baryon_rt_str_upper, baryon_rt_str_zero_fill, baryon_rt_subprocess_run,
    baryon_rt_sum_f32, baryon_rt_sum_f64, baryon_rt_sum_strided_f32, baryon_rt_sum_strided_f64,
    baryon_rt_system_number, baryon_rt_tan_f32, baryon_rt_tan_f64, baryon_rt_tanh_f32,
    baryon_rt_tanh_f64, baryon_rt_text_append, baryon_rt_text_bool, baryon_rt_text_captured,
    baryon_rt_text_complex64, baryon_rt_text_complex128, baryon_rt_text_copy, baryon_rt_text_f32,
    baryon_rt_text_f64, baryon_rt_text_finish, baryon_rt_text_i64, baryon_rt_text_new,
    baryon_rt_text_str, baryon_rt_text_u64, baryon_rt_urllib_sockets_close,
    baryon_rt_urllib_sockets_failure, baryon_rt_urllib_sockets_open,
    baryon_rt_urllib_sockets_receive, baryon_rt_urllib_sockets_secure,
    baryon_rt_urllib_sockets_send, baryon_rt_urllib_sockets_take_failure, baryon_rt_wall_clock,
    baryon_rt_warn, baryon_rt_warn_counted, baryon_rt_warnings_close, baryon_rt_warnings_fail,
    baryon_rt_warnings_filter, baryon_rt_warnings_record, baryon_rt_warnings_record_line,
    baryon_rt_warnings_record_text, baryon_rt_warnings_recorded, baryon_rt_warnings_reset,
    baryon_rt_warnings_restore, baryon_rt_warnings_save, baryon_rt_window_close,
    baryon_rt_window_copy, baryon_rt_window_next, baryon_rt_window_open, baryon_rt_window_paste,
    baryon_rt_window_scale, baryon_rt_window_set_title, baryon_rt_window_show,
    baryon_rt_window_take,
};
pub use accumulate::Accumulator;
pub use dict::{DictLayout, KeyPart, STR_PART, Table};
pub use files::OpenFile;
pub use files::hdf5::WritingFile;
pub use format::FormatSpec;
pub use location::Location;
pub use parallel::ChunkBody;
pub use philox::Philox;
