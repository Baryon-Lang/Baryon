//! The functions compiled code calls, exported with C names and the C calling convention.
//!
//! Every name starts with `baryon_rt_`, so the runtime's symbols never collide with a program's. The
//! backend declares each function with the signature written here and calls it by name; nothing
//! else about the runtime is visible to compiled code. Each function is a thin wrapper: it turns
//! raw pointers into references, under the promise in its `# Safety` section, and calls the safe
//! code in the other modules.

mod accumulate;
mod along;
mod array_files;
mod blas;
mod clock;
mod complex;
mod datetime_iso;
mod dict;
mod files;
mod fits;
mod formats;
mod gpu;
mod hashlib;
mod hdf5;
mod lanes;
mod matrix;
mod memory;
mod netcdf;
mod npy;
mod numbers;
mod output;
mod pairwise;
mod panics;
mod parallel;
mod paths;
mod philox;
mod print_array;
mod process;
mod round;
mod rounded;
mod sort;
mod sort_keys;
mod streams;
mod string_lists;
mod string_methods;
mod string_searches;
mod string_words;
mod strings;
mod subprocess;
mod sum;
mod text;
mod text_growth;
mod trail;
mod urllib_sockets;
mod utf8;
mod warnings;
mod window;

pub use accumulate::{
    baryon_rt_accumulator_chunk_done, baryon_rt_accumulator_finish, baryon_rt_accumulator_new,
    baryon_rt_accumulator_slot, baryon_rt_accumulator_table,
};
pub use along::{baryon_rt_reduce_lines_f32, baryon_rt_reduce_lines_f64};
pub use array_files::{
    ArrayHeader, ElementLayout, baryon_rt_array_from_file, baryon_rt_array_to_file,
};
pub use blas::{Gemm, baryon_rt_matrix_product_f32, baryon_rt_matrix_product_f64};
pub use clock::{
    baryon_rt_local_offset, baryon_rt_monotonic_clock, baryon_rt_sleep, baryon_rt_system_number,
    baryon_rt_wall_clock,
};
pub use complex::{
    baryon_rt_power_complex64, baryon_rt_power_complex128, baryon_rt_print_complex64,
    baryon_rt_print_complex128,
};
pub use datetime_iso::{DatedText, baryon_rt_datetime_iso_letter};
pub use dict::{
    baryon_rt_dict_copy, baryon_rt_dict_find, baryon_rt_dict_free, baryon_rt_dict_insert,
    baryon_rt_dict_last, baryon_rt_dict_length, baryon_rt_dict_next, baryon_rt_dict_remove,
    baryon_rt_panic_element, baryon_rt_panic_key,
};
pub use files::{
    OsError, RaisedError, baryon_rt_file_close, baryon_rt_file_drop, baryon_rt_file_flush,
    baryon_rt_file_open, baryon_rt_file_read, baryon_rt_file_read_line, baryon_rt_file_read_lines,
    baryon_rt_file_share, baryon_rt_file_write,
};
pub use fits::{
    baryon_rt_fits_cards, baryon_rt_fits_read, baryon_rt_fits_verify, baryon_rt_fits_write,
};
pub use formats::{FilledSpec, baryon_rt_format_filled, baryon_rt_format_spec};
pub use gpu::{
    DeviceBuffer, DeviceError, DeviceKernel, DeviceMemory, FailedDeviceCheck, RaisedDeviceError,
    baryon_rt_gpu_allocate, baryon_rt_gpu_allocate_like, baryon_rt_gpu_copy, baryon_rt_gpu_device,
    baryon_rt_gpu_free, baryon_rt_gpu_read, baryon_rt_gpu_run, baryon_rt_gpu_write,
};
pub use hashlib::{
    HashConstants, HashState, HashedBytes, baryon_rt_hashlib_sha1, baryon_rt_hashlib_sha256,
    baryon_rt_hashlib_sha512,
};
pub use hdf5::{
    baryon_rt_hdf5_change, baryon_rt_hdf5_chunks, baryon_rt_hdf5_create, baryon_rt_hdf5_drop,
    baryon_rt_hdf5_open, baryon_rt_hdf5_read,
};
pub use lanes::{
    baryon_rt_asin_f64x8, baryon_rt_atan_f64x8, baryon_rt_atan2_f64x8, baryon_rt_cos_f64x8,
    baryon_rt_exp_f64x8, baryon_rt_hypot_f64x8, baryon_rt_log_f64x8, baryon_rt_log2_f64x8,
    baryon_rt_log10_f64x8, baryon_rt_pow_f64x8, baryon_rt_sin_and_cos_f64x8, baryon_rt_sin_f64x8,
};
pub use matrix::{baryon_rt_multiply_matrices_f32, baryon_rt_multiply_matrices_f64};
pub use memory::{
    baryon_rt_allocate, baryon_rt_allocate_array, baryon_rt_allocate_zeroed_array,
    baryon_rt_deallocate,
};
pub use netcdf::{
    baryon_rt_netcdf_chunks, baryon_rt_netcdf_define, baryon_rt_netcdf_open, baryon_rt_netcdf_read,
    baryon_rt_netcdf_write,
};
pub use npy::{baryon_rt_array_load, baryon_rt_array_load_member, baryon_rt_array_save};
pub use numbers::{
    RaisedValueError, ValueError, baryon_rt_str_parse_float, baryon_rt_str_parse_int,
};
pub use output::{
    baryon_rt_flush, baryon_rt_print_bool, baryon_rt_print_f32, baryon_rt_print_f64,
    baryon_rt_print_i64, baryon_rt_print_missing_file, baryon_rt_print_str,
    baryon_rt_print_str_quoted, baryon_rt_print_u64,
};
pub use pairwise::{
    baryon_rt_pairwise_combine_f32, baryon_rt_pairwise_combine_f64, baryon_rt_pairwise_leaf_end,
    baryon_rt_pairwise_leaves,
};
pub use panics::{
    baryon_rt_panic, baryon_rt_panic_exponent, baryon_rt_panic_index, baryon_rt_panic_item,
    baryon_rt_panic_length_mismatch, baryon_rt_panic_reshape, baryon_rt_panic_slice,
    baryon_rt_panic_stepped_slice, baryon_rt_panic_unpack,
};
pub use parallel::{baryon_rt_chunk_count, baryon_rt_parallel_for};
pub use paths::{
    baryon_rt_current_directory, baryon_rt_path_copy, baryon_rt_path_entries, baryon_rt_path_fact,
    baryon_rt_path_glob, baryon_rt_path_is, baryon_rt_path_join, baryon_rt_path_list,
    baryon_rt_path_make_directory, baryon_rt_path_part, baryon_rt_path_remove,
    baryon_rt_path_remove_directory, baryon_rt_path_rename,
};
pub use philox::{baryon_rt_philox_new, baryon_rt_philox_uniform};
pub use print_array::{
    ELEMENT_BOOL, ELEMENT_COMPLEX64, ELEMENT_COMPLEX128, ELEMENT_F32, ELEMENT_F64, ELEMENT_I8,
    ELEMENT_I16, ELEMENT_I32, ELEMENT_I64, ELEMENT_U8, ELEMENT_U16, ELEMENT_U32, ELEMENT_U64,
    baryon_rt_print_array,
};
pub use process::{
    baryon_rt_argument, baryon_rt_argument_count, baryon_rt_environment_entries,
    baryon_rt_environment_get, baryon_rt_exit, baryon_rt_start,
};
pub use round::{baryon_rt_round_f32, baryon_rt_round_f64, baryon_rt_round_i64};
pub use rounded::{
    SineAndCosine, baryon_rt_acos_f32, baryon_rt_acos_f64, baryon_rt_asin_f32, baryon_rt_asin_f64,
    baryon_rt_atan_f32, baryon_rt_atan_f64, baryon_rt_atan2_f32, baryon_rt_atan2_f64,
    baryon_rt_cbrt_f32, baryon_rt_cbrt_f64, baryon_rt_cos_f32, baryon_rt_cos_f64,
    baryon_rt_cosh_f32, baryon_rt_cosh_f64, baryon_rt_exp_f32, baryon_rt_exp_f64,
    baryon_rt_hypot_f32, baryon_rt_hypot_f64, baryon_rt_log_f32, baryon_rt_log_f64,
    baryon_rt_log2_f32, baryon_rt_log2_f64, baryon_rt_log10_f32, baryon_rt_log10_f64,
    baryon_rt_pow_f32, baryon_rt_pow_f64, baryon_rt_sin_and_cos_f64, baryon_rt_sin_f32,
    baryon_rt_sin_f64, baryon_rt_sinh_f32, baryon_rt_sinh_f64, baryon_rt_tan_f32,
    baryon_rt_tan_f64, baryon_rt_tanh_f32, baryon_rt_tanh_f64,
};
pub use sort::{baryon_rt_sort, baryon_rt_sort_paths, baryon_rt_sort_str};
pub use sort_keys::{SortedText, baryon_rt_sort_keys_alike, baryon_rt_sort_keys_piece};
pub use streams::{
    RaisedEndOfInput, baryon_rt_file_print, baryon_rt_file_standard, baryon_rt_input,
};
pub use string_lists::{
    OwnedList, TextValue, baryon_rt_str_join, baryon_rt_str_partition, baryon_rt_str_split,
    baryon_rt_str_split_at_most, baryon_rt_str_split_lines, baryon_rt_str_split_whitespace,
    baryon_rt_str_split_whitespace_at_most,
};
pub use string_methods::{
    baryon_rt_str_ends_with, baryon_rt_str_find, baryon_rt_str_lower, baryon_rt_str_replace,
    baryon_rt_str_starts_with, baryon_rt_str_strip, baryon_rt_str_strip_characters,
    baryon_rt_str_take, baryon_rt_str_upper,
};
pub use string_searches::{
    baryon_rt_str_find_within, baryon_rt_str_index, baryon_rt_str_remove_affix,
    baryon_rt_str_replace_at_most,
};
pub use string_words::{
    baryon_rt_str_capitalize, baryon_rt_str_code_of, baryon_rt_str_count, baryon_rt_str_from_code,
    baryon_rt_str_is_digit, baryon_rt_str_is_kind, baryon_rt_str_pad, baryon_rt_str_swap_case,
    baryon_rt_str_title, baryon_rt_str_zero_fill,
};
pub use strings::{baryon_rt_str_compare, baryon_rt_str_contains, baryon_rt_str_length};
pub use subprocess::{CompletedProcess, baryon_rt_subprocess_run};
pub use sum::{
    baryon_rt_dot_f32, baryon_rt_dot_f64, baryon_rt_dot_strided_f32, baryon_rt_dot_strided_f64,
    baryon_rt_sum_f32, baryon_rt_sum_f64, baryon_rt_sum_strided_f32, baryon_rt_sum_strided_f64,
};
pub use text::{
    OwnedText, TextBuilder, baryon_rt_show_begin, baryon_rt_show_end, baryon_rt_text_bool,
    baryon_rt_text_captured, baryon_rt_text_complex64, baryon_rt_text_complex128,
    baryon_rt_text_copy, baryon_rt_text_f32, baryon_rt_text_f64, baryon_rt_text_finish,
    baryon_rt_text_i64, baryon_rt_text_new, baryon_rt_text_str, baryon_rt_text_u64,
};
pub use text_growth::baryon_rt_text_append;
pub use trail::{
    baryon_rt_error_passed, baryon_rt_error_raised, baryon_rt_error_started, baryon_rt_error_trail,
};
pub use urllib_sockets::{
    NetReceived, NetSent, NetText, baryon_rt_urllib_sockets_close,
    baryon_rt_urllib_sockets_failure, baryon_rt_urllib_sockets_open,
    baryon_rt_urllib_sockets_receive, baryon_rt_urllib_sockets_secure,
    baryon_rt_urllib_sockets_send, baryon_rt_urllib_sockets_take_failure,
};
pub use utf8::{baryon_rt_array_decode, baryon_rt_str_encode};
pub use warnings::{
    baryon_rt_warn, baryon_rt_warn_counted, baryon_rt_warnings_close, baryon_rt_warnings_fail,
    baryon_rt_warnings_filter, baryon_rt_warnings_record, baryon_rt_warnings_record_line,
    baryon_rt_warnings_record_text, baryon_rt_warnings_recorded, baryon_rt_warnings_reset,
    baryon_rt_warnings_restore, baryon_rt_warnings_save,
};
pub use window::{
    WindowBytes, WindowCopied, WindowNumbers, WindowPicture, WindowTitle, baryon_rt_window_close,
    baryon_rt_window_copy, baryon_rt_window_next, baryon_rt_window_open, baryon_rt_window_paste,
    baryon_rt_window_scale, baryon_rt_window_set_title, baryon_rt_window_show,
    baryon_rt_window_take,
};

use crate::Location;

/// The location `location` points to, or `None` for a null pointer.
///
/// # Safety
///
/// `location` is null or points to a valid [`Location`] that lives as long as the program.
#[allow(unsafe_code, reason = "reads a location compiled code points to")]
unsafe fn location<'a>(location: *const Location) -> Option<&'a Location> {
    // SAFETY: the caller guarantees the pointer is null or valid for the program's life.
    unsafe { location.as_ref() }
}
