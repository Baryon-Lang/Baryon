//! End-to-end tests of `baryon build` (roadmap 1.11.3): packages compiled by the `baryon` executable,
//! linked with the real runtime, and run. They check that the backend calls the runtime's
//! functions by the names and signatures it exports (decision 0021), which no other test can,
//! since the backend may not depend on the runtime.
//!
//! This file holds the helpers every test shares; each submodule tests one kind of value, and
//! `programs` tests the core language.

use std::collections::BTreeSet;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::{Mutex, Once, PoisonError};

mod angles;
mod argparse;
mod array_axes;
mod array_bytes;
mod array_choice_stores;
mod array_files;
mod array_joining;
mod array_math;
mod array_methods;
mod array_order;
mod array_positions;
mod array_ranges;
mod array_shapes;
mod array_unpacking;
mod array_walks;
mod assertions;
mod astrobaryon_blackbody;
mod astrobaryon_blocks;
mod astrobaryon_bls;
mod astrobaryon_colour_images;
mod astrobaryon_compound;
mod astrobaryon_constants;
mod astrobaryon_convolution;
mod astrobaryon_convolution_fft;
mod astrobaryon_convolution_lines;
mod astrobaryon_convolution_model_kernels;
mod astrobaryon_equivalencies;
mod astrobaryon_fitting;
mod astrobaryon_fitting_large;
mod astrobaryon_fitting_own_linear;
mod astrobaryon_functional;
mod astrobaryon_linear;
mod astrobaryon_lombscargle;
mod astrobaryon_lombscargle_multiband;
mod astrobaryon_modeling;
mod astrobaryon_modeling_edges;
mod astrobaryon_modeling_more;
mod astrobaryon_modeling_splines;
mod astrobaryon_nddata;
mod astrobaryon_nddata_tools;
mod astrobaryon_refused_values;
mod astrobaryon_settings;
mod astrobaryon_sky_axes;
mod astrobaryon_sky_rotations;
mod astrobaryon_statistics;
mod astrobaryon_stats;
mod astrobaryon_stats_axis;
mod astrobaryon_stats_certain;
mod astrobaryon_stats_rest;
mod astrobaryon_tied;
mod astrobaryon_time;
mod astrobaryon_timeseries;
mod astrobaryon_transforms;
mod astrobaryon_units;
mod astrobaryon_visualization;
mod astronomy_edges;
mod astronomy_tables;
mod astropy_coverage;
mod astropy_data_programs;
mod astropy_prints;
mod astropy_programs;
mod astropy_small_names;
mod astropy_table_programs;
mod astropy_tabular;
mod astropy_tutorials;
mod axes;
mod axis_steps;
mod background;
mod base64;
mod beginner_errors;
mod beginner_guides;
mod boolean_targets;
mod borrowed_fillers;
mod borrowed_names;
mod borrowed_value_places;
mod borrowed_values;
mod borrowing_captures;
mod broadcast;
mod bsplines;
mod built_in_argument_order;
mod builtins;
mod bytes_io;
mod bytest;
mod bz2;
mod callable_defaults;
mod callable_modes;
mod calls_side_by_side;
mod catalogs;
mod ccdproc;
mod centroids;
mod changed_parameters;
mod chosen_rows;
mod chosen_stores;
mod clang;
mod class_aliases;
mod class_items;
mod classic;
mod clipboard;
mod collections;
mod column_maps;
mod column_walks;
mod column_weights;
mod comparisons;
mod complex;
mod complex_arrays;
mod compressed_edges;
mod constants;
mod converted_arguments;
mod cosmology;
mod cosmology_files;
mod counter;
mod csv;
mod curve_fit;
mod curve_fit_bounds;
mod damaged_data_files;
mod date_columns;
mod date_parts;
mod datetime_module;
mod deep_calls;
mod default_calls;
mod defaults;
mod destructors;
mod detection;
mod dicts;
mod dispatched_methods;
mod distance_weights;
mod drop_order;
mod ds9_regions;
mod edge_inputs;
mod eight_lanes;
mod eight_lanes_parallel;
mod end_indices;
mod enums;
mod erfa;
mod erfa_tranche_two;
mod error_calls;
mod errors;
mod evaluation_order;
mod everyday_built_ins;
mod everyday_files;
mod everyday_modules;
mod everyday_text;
mod examples;
mod expression_extremes;
mod extreme_arguments;
mod extremes;
mod fft;
mod fft_axis;
mod fft_lines;
mod fft_long;
mod fft_powers;
mod fft_special_values;
mod field_defaults;
mod files;
mod finally;
mod fitpack_splines;
mod fits;
mod fits_ascii;
mod fits_ascii_write;
mod fits_checksum;
mod fits_columns;
mod fits_compressed;
mod fits_diff;
mod fits_dump;
mod fits_edges;
mod fits_files;
mod fits_groups;
mod fits_gzip;
mod fits_header_numbers;
mod fits_header_place;
mod fits_headers;
mod fits_names;
mod fits_section;
mod fits_stream;
mod fits_tables;
mod fits_tables_write;
mod fits_update_mode;
mod fits_viewer;
mod fitted_splines;
mod flag_loops;
mod float_generics;
mod forwarded_callables;
mod frame_anti_joins;
mod frame_arguments;
mod frame_benchmark;
mod frame_bins;
mod frame_choice;
mod frame_columns;
mod frame_csv;
mod frame_csv_ahead;
mod frame_csv_decimals;
mod frame_csv_groups;
mod frame_csv_keywords;
mod frame_csv_marks;
mod frame_csv_parts;
mod frame_distinct;
mod frame_everyday;
mod frame_float_keys;
mod frame_forms;
mod frame_group_counts;
mod frame_group_loops;
mod frame_group_methods;
mod frame_group_sums;
mod frame_group_unsorted;
mod frame_groups;
mod frame_info;
mod frame_join_cross;
mod frame_join_keys;
mod frame_join_marks;
mod frame_join_rules;
mod frame_joins;
mod frame_keys;
mod frame_lists;
mod frame_lookup;
mod frame_middles;
mod frame_missing;
mod frame_order;
mod frame_outer;
mod frame_pairs;
mod frame_parquet;
mod frame_parquet_ahead;
mod frame_parquet_apache;
mod frame_parquet_backing;
mod frame_parquet_bits;
mod frame_parquet_damaged;
mod frame_parquet_dates;
mod frame_parquet_decimals;
mod frame_parquet_dictionary;
mod frame_parquet_statistics;
mod frame_parquet_whole;
mod frame_products;
mod frame_reshape;
mod frame_rows;
mod frame_sort;
mod frame_stack;
mod frame_taken;
mod frame_text_order;
mod frame_units;
mod frame_whole;
mod frames;
mod from_name;
mod fstring_forms;
mod fusion;
mod generic_instances;
mod generic_methods;
mod gimp_filters;
mod gimp_images;
mod gimp_layers;
mod gimp_notes;
mod gimp_texts;
mod gimp_xcf;
mod gpu;
mod grid;
mod group_functions;
mod growing_types;
mod gui;
mod gui_fields;
mod gui_menus;
mod gui_previews;
mod gui_quick;
mod gui_rows;
mod gui_spin_box;
mod guide;
mod gzip_open;
mod h5by;
mod h5by_groups;
mod hashlib;
mod histogram_rules;
mod hoisting;
mod holding_itself;
mod iers;
mod image_colors;
mod image_drizzle;
mod image_stacking;
mod image_transforms;
mod images;
mod images_analysis;
mod images_animation;
mod images_brushes;
mod images_captions;
mod images_combine;
mod images_damaged;
mod images_decor;
mod images_editing;
mod images_editing_alpha;
mod images_editing_brushes;
mod images_editing_channels;
mod images_editing_depth;
mod images_editing_filters;
mod images_editing_lists;
mod images_editing_paths;
mod images_editing_texts;
mod images_exif;
mod images_exr;
mod images_filters;
mod images_filters_fabrics;
mod images_filters_flares;
mod images_filters_lamps;
mod images_filters_lights;
mod images_filters_paints;
mod images_filters_places;
mod images_filters_regions;
mod images_filters_shadows;
mod images_fonts;
mod images_gif;
mod images_guides;
mod images_kept;
mod images_layers;
mod images_light;
mod images_masks_off;
mod images_maths;
mod images_nearby;
mod images_paths;
mod images_photos;
mod images_pillow;
mod images_printing;
mod images_profiles;
mod images_range;
mod images_render;
mod images_retouch;
mod images_selections;
mod images_webp;
mod independent_loops;
mod inflate;
mod initializers;
mod integer_edges;
mod integer_sums;
mod integrate;
mod integrate_multi;
mod integrate_validation;
mod interp1d;
mod interpolate_arrays;
mod interpolate_through;
mod interpolation;
mod ir_agreement;
mod isophote;
mod iterable_lists;
mod iterable_reductions;
mod itertools;
mod joined_values;
mod joining;
mod jpeg;
mod jpl_ephemeris;
mod json;
#[cfg(all(target_os = "linux", target_env = "gnu"))]
mod kept_memory;
mod kept_programs;
mod kernels;
mod lambdas;
mod large_fixed;
mod large_sums;
mod large_values;
mod late_conversions;
mod least_squares;
mod least_squares_edges;
mod lent_conditionals;
mod library_stops;
mod library_warnings;
mod library_wrong_results;
mod light_curves;
mod linalg;
mod linalg_factors;
mod list_choosers;
mod list_deletes;
mod list_literals;
mod list_methods;
mod list_patterns;
mod list_slices;
mod list_unpacking;
mod lists_and_loops;
mod long_extremes;
mod long_lines;
mod loop_else;
mod loop_exits;
mod lz4;
mod lzma;
mod lzma_compress;
mod lzma_open_write;
mod magnitudes;
mod managers;
mod mask_truth;
mod match_captures;
mod match_text;
mod math;
mod math_values;
mod matrix_vector;
mod method_overloads;
mod minimize;
mod minimize_nan;
mod minimize_scalar;
mod missing_distinct;
mod missing_dropped;
mod missing_groups;
mod missing_joins;
mod missing_rows;
mod missing_shown;
mod missing_text;
mod modules;
mod nan_missing;
mod narrowed_rebinding;
mod narrowing;
mod nddata_covariance;
mod ndimage;
mod ndimage_patches;
mod nested_arrays;
mod netcdf;
mod netcdf_writing;
mod newton;
mod next_value;
mod none_checks;
mod none_narrowing;
mod none_values;
mod npy;
mod npz;
mod number_built_ins;
mod number_constants;
mod numbered_loops;
mod numpy_functions;
mod numpy_methods;
mod numpy_quickstart;
mod older_linux;
mod one_pass;
mod one_way_arguments;
mod openngc;
mod optimize;
mod optimize_tools;
mod optional_arguments;
mod optional_arithmetic;
mod optional_arrays;
mod optional_comparisons;
mod optional_equality;
mod optional_field_moves;
mod optional_lists;
mod optional_loops;
mod optional_selection;
mod optional_sorts;
mod optional_stores;
mod optional_text_comparisons;
mod options_structs;
mod os_path;
mod overflow;
mod overloaded_values;
mod own_functions_in_order;
mod owned_arguments;
mod ownership;
mod ownership_program;
mod panic_order;
mod parallel;
mod parallel_targets;
mod parameter_copies;
mod partial_index;
mod parts;
mod paths;
mod photo_editor;
mod photo_editor_brushes;
mod photo_editor_cage;
mod photo_editor_counting;
mod photo_editor_export;
mod photo_editor_filling;
mod photo_editor_filters;
mod photo_editor_fitting;
mod photo_editor_guides;
mod photo_editor_handles;
mod photo_editor_joining;
mod photo_editor_layers;
mod photo_editor_lettering;
mod photo_editor_picking;
mod photo_editor_presets;
mod photo_editor_pulling;
mod photo_editor_retouch;
mod photo_editor_selecting;
mod photo_editor_sizing;
mod photo_editor_split;
mod photo_editor_staying;
mod photo_editor_tracing;
mod photo_editor_window;
mod photo_editor_writing;
mod photoshop;
mod photutils;
mod photutils_depth;
mod photutils_epsf;
mod photutils_indexing;
mod photutils_model_images;
mod photutils_nddata;
mod photutils_own_functions;
mod photutils_pills;
mod photutils_polygons;
mod photutils_profiles;
mod photutils_psf;
mod photutils_psf_matching;
mod photutils_simulation;
mod photutils_small;
mod photutils_user_guide;
mod photutils_utils;
mod plotting;
mod plotting_annotate;
mod plotting_areas;
mod plotting_bands;
mod plotting_bar_labels;
mod plotting_bars;
mod plotting_boxes;
mod plotting_clabel;
mod plotting_colors;
mod plotting_constrained;
mod plotting_contour;
mod plotting_date_rules;
mod plotting_dates;
mod plotting_edges;
mod plotting_events;
mod plotting_fields;
mod plotting_figure_bar;
mod plotting_figure_labels;
mod plotting_figures;
mod plotting_finer_gaps;
mod plotting_formatters;
mod plotting_formulas;
mod plotting_free_places;
mod plotting_gallery;
mod plotting_gaps;
mod plotting_gridspec;
mod plotting_groups;
mod plotting_hard;
mod plotting_hexagons;
mod plotting_images;
mod plotting_inks;
mod plotting_label_lines;
mod plotting_layout;
mod plotting_legend_handles;
mod plotting_legend_places;
mod plotting_limits;
mod plotting_lists;
mod plotting_locators;
mod plotting_log;
mod plotting_margins;
mod plotting_norms;
mod plotting_once;
mod plotting_order;
mod plotting_patches;
mod plotting_pdf;
mod plotting_pies;
mod plotting_places;
mod plotting_png;
mod plotting_ranges;
mod plotting_sides;
mod plotting_slanted;
mod plotting_slanted_cells;
mod plotting_spines;
mod plotting_streams;
mod plotting_symlog;
mod plotting_tight;
mod plotting_touches;
mod plotting_transform;
mod plotting_tutorial;
mod plotting_twins;
mod plotting_values;
mod png;
mod polynomial_fit;
mod position_columns;
mod powers;
mod preview_edges;
mod preview_refusals;
mod print;
mod process;
mod programs;
mod quad;
mod quad_weight;
mod quickstart_names;
mod raised_classes;
mod random;
mod rbf;
mod rect_bivariate_spline;
mod recursion;
mod reductions;
mod reference_edges;
mod regular_expressions;
mod root_scalar;
mod rows_as_one;
mod scipy;
mod scipy_distributions;
mod scipy_guide;
mod scipy_hard_inputs;
mod scipy_refused_values;
mod scipy_splines;
mod scratch;
mod segment_images;
mod segment_regions;
mod segmentation;
mod segments;
mod sequence_comparisons;
mod series_tables;
mod sets;
mod several_targets;
mod shapes;
mod short_sums;
mod shown;
mod shown_holders;
mod signal_axis;
mod signal_notch;
mod signal_zoom;
mod signed_literals;
mod sky_altaz;
mod sky_apertures;
mod sky_apparent;
mod sky_barycentric;
mod sky_benchmark;
mod sky_bodies;
mod sky_centre;
mod sky_chains;
mod sky_coord;
mod sky_dated;
mod sky_distance;
mod sky_engine;
mod sky_ephemeris;
mod sky_first_lines;
mod sky_frames;
mod sky_functions;
mod sky_guide;
mod sky_hadec;
mod sky_interpolated;
mod sky_itrs;
mod sky_light_time;
mod sky_many;
mod sky_match;
mod sky_motion;
mod sky_offsets;
mod sky_programs;
mod sky_separation;
mod sky_shown;
mod sky_solar;
mod slices;
mod snappy;
mod solve_ivp;
mod solve_ivp_dense;
mod solve_ivp_dop853;
mod solve_ivp_events;
mod solve_ivp_stiff;
mod sort_keys;
mod sorting;
mod source_catalog;
mod spatial;
mod special;
mod special_bessel;
mod special_complex;
mod special_complex_orders;
mod special_edges;
mod special_elliptic;
mod special_everyday;
mod special_far_arguments;
mod special_far_ends;
mod special_fitted;
mod special_huge;
mod special_hypergeometric;
mod special_joins;
mod special_large_orders;
mod special_mathieu;
mod special_parabolic;
mod special_polynomials;
mod special_ranges;
mod special_ranges_b;
mod special_ranges_c;
mod special_rescan;
mod special_rescan_ends;
mod special_rescan_pass2;
mod special_rescan_pass2b;
mod special_rescan_pass3;
mod special_rescan_pass3b;
mod special_rescan_pass3c;
mod special_rescan_pass4;
mod special_rescan_pass5;
mod special_rescan_pass5b;
mod special_rescan_pass6;
mod special_rescan_pass6b;
mod special_rescan_pass7;
mod special_rescan_pass8;
mod special_sweep;
mod special_termination;
mod special_waves;
mod spectral;
mod splines;
mod stack_values;
mod star_targets;
mod statements;
mod states;
mod statistics;
mod statistics_module;
mod stats;
mod stats_axis;
mod stats_measures;
mod stats_nan;
mod streams;
mod struct_copies;
mod struct_items;
mod struct_operators;
mod structs;
mod subprocess;
mod swaps;
mod system_names;
mod tabbed_names;
mod table_csv;
mod table_csv_rows;
mod table_dimensionless;
mod table_ecsv_parts;
mod table_fits;
mod table_fits_positions;
mod table_fits_times;
mod table_ipac;
mod table_mrt;
mod table_near;
mod table_votable;
mod table_votable_choice;
mod table_votable_objects;
mod table_votable_parts;
mod temporaries;
mod tess_search;
mod testing;
mod text;
mod text_accessor;
mod text_arrays;
mod text_columns;
mod text_constants;
mod text_growth;
mod text_keys;
mod text_letters;
mod text_methods;
mod text_positions;
mod text_rows;
mod text_searches;
mod text_stores;
mod text_tables;
mod tiff;
mod time_columns;
mod time_tools;
mod timings;
mod trait_defaults;
mod traits;
mod transposes;
mod try_else;
mod tuple_items;
mod union_members;
mod union_with_none;
mod unions;
mod unit_functions;
mod unit_scales;
mod units;
mod units_as_text;
mod units_close;
mod units_integral;
mod univariate_splines;
mod unpacked_sizes;
mod unused_names;
mod unused_results;
mod unwind_leaks;
mod user_iterators;
mod utf8_text;
mod variadic;
mod vector;
mod view_safety;
mod views;
mod warnings;
mod warnings_loops;
mod watching;
mod wcs;
mod wcs_alternates;
mod wcs_celestial_frame;
mod wcs_fit;
mod wcs_indices;
mod wcs_parts;
mod wcs_shared;
mod wcs_slices;
mod wcs_tables;
mod wcs_validate;
mod wider_borrows;
mod wider_counters;
mod window;
mod with_file_exits;
mod wrong_results;
mod xml;
mod yaml_headers;
mod zeroed_padding;
mod zlib;
mod zlib_fast;
mod zstd;
mod zstd_fast;

/// The `baryon` executable cargo built for these tests.
const BARYON: &str = env!("CARGO_BIN_EXE_baryon");

/// Builds the runtime archive next to `baryon`, where `baryon build` looks for it, once per run.
/// `cargo test` builds the runtime only as a Rust library, not as the static library.
///
/// When the race check runs ([`RACE_CHECK`]), the archive is built with the runtime's
/// `race-check` feature, whose thread pool Helgrind can follow.
fn build_runtime() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let mut arguments = vec!["build", "--quiet", "--package", "runtime"];
        if std::env::var_os(RACE_CHECK).is_some() {
            arguments.extend(["--features", "race-check"]);
        }
        let built = Command::new(env!("CARGO"))
            .args(arguments)
            .status()
            .is_ok_and(|status| status.success());
        assert!(built, "building the runtime failed");
        assert!(
            Path::new(BARYON).with_file_name("libruntime.a").is_file(),
            "the runtime archive is not next to `baryon`"
        );
    });
}

/// A test's scratch directory, removed when it goes out of scope unless the test is panicking,
/// so a failed test leaves its package and executable behind to inspect.
///
/// Each test builds an executable of several megabytes, so without the removal every run of
/// the suite left about 100 MB in the system's temporary directory, and a machine with a small
/// disk filled up after a few dozen runs.
struct Scratch(
    /// The directory.
    PathBuf,
);

impl std::ops::Deref for Scratch {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.0
    }
}

impl AsRef<Path> for Scratch {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
}

/// A new directory holding the package `files`, each a path and its text, for the test `name`.
/// It is removed when the test passes; see [`Scratch`].
///
/// The tests run in parallel and each name is one directory, which this function first empties,
/// so two tests sharing a name would delete each other's files. A name used twice panics, so
/// that mistake fails every run instead of one run in a few.
fn package(name: &str, files: &[(&str, &str)]) -> io::Result<Scratch> {
    static NAMES: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());
    let fresh = NAMES
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(name.to_owned());
    assert!(fresh, "two tests use the package name `{name}`");
    let directory =
        std::env::temp_dir().join(format!("baryon-build-test-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    for (path, text) in files {
        let path = directory.join("package").join(path);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, text)?;
    }
    Ok(Scratch(directory))
}

/// Runs `baryon build` on the package in `directory`; its output, and the executable's path.
fn baryon_build(directory: &Path) -> io::Result<(Output, PathBuf)> {
    build_runtime();
    let program = directory.join("program");
    let output = Command::new(BARYON)
        .arg("build")
        .arg(directory.join("package"))
        .arg(&program)
        .output()?;
    Ok((output, program))
}

/// The environment variable that turns on the nightly race check (roadmap 1.18.5,
/// `docs/bug-hunts.md`): a directory, where each program that
/// [`program_command`] starts writes Valgrind Helgrind's report. Unset, programs run on their own.
const RACE_CHECK: &str = "BARYON_RACE_CHECK";

/// A command that runs the built program at `path`: on its own, or under Helgrind when
/// [`RACE_CHECK`] names a directory. The tests of parallel code start their programs with it.
///
/// Helgrind runs with fair scheduling, so every worker thread runs chunks; otherwise the thread
/// that starts a loop can take every chunk before a worker wakes, and a race goes unseen. It
/// reads `helgrind.supp`, which hides the reports that are not races and says why each is not.
/// Its report goes to a file in the directory, not to standard error, so the test's own checks
/// see the program's output unchanged; the nightly job reads the reports afterwards.
fn program_command(path: &Path) -> Command {
    match std::env::var_os(RACE_CHECK) {
        Some(directory) => {
            let mut log = std::ffi::OsString::from("--log-file=");
            log.push(Path::new(&directory).join("helgrind-%p.log"));
            let mut suppressions = std::ffi::OsString::from("--suppressions=");
            suppressions
                .push(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/build/helgrind.supp"));
            let mut command = Command::new("valgrind");
            command
                .args(["--tool=helgrind", "--fair-sched=yes"])
                .arg(suppressions)
                .arg(log)
                .arg(path);
            command
        }
        None => Command::new(path),
    }
}

/// The text of standard error.
fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// The text of standard error before a panic's backtrace: its message and location. The test
/// `panics_print_a_backtrace_of_baryon_frames` checks the backtrace itself.
fn panic_report(output: &Output) -> String {
    let text = stderr(output);
    match text.split_once(BACKTRACE) {
        Some((report, _)) => report.to_owned(),
        None => text,
    }
}

/// The text of standard error [`without_calls`].
fn error_report(output: &Output) -> String {
    without_calls(&stderr(output))
}

/// `text` without the calls an uncaught error left, which a debug build prints before the line that
/// names it. `error_calls` checks the calls themselves.
fn without_calls(text: &str) -> String {
    match text.split_once(BACKTRACE) {
        Some((before, rest)) => {
            let calls = rest
                .split_inclusive('\n')
                .take_while(|line| line.starts_with("  "));
            let length: usize = calls.map(str::len).sum();
            before.to_owned() + &rest[length..]
        }
        None => text.to_owned(),
    }
}

/// The line a panic's backtrace starts with, and the calls of an uncaught error.
const BACKTRACE: &str = "backtrace, most recent call last:\n";
