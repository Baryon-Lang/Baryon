//! Differential oracle tests for reading `FITS` images across all 10 numeric dtypes,
//! 1D–4D axis reversal, `BSCALE`/`BZERO` scaling, multi-HDU non-image extension skipping, special
//! floats, widening conversions, and documented error paths against `astropy.io.fits`.

use super::{
    BARYON_HEX_HELPERS, check_err, check_image_map, load_manifest, parse_cases,
    push_try_read_images, run_baryon,
};
use crate::known::{KnownMismatch, assert_oracle_results};
use std::fmt::Write;

/// Known mismatches in `fits_reading_matches_astropy`.
const KNOWN_READING: &[KnownMismatch] = &[KnownMismatch {
    case: "err.bintable_hdu",
    roadmap: "1.9.701",
    summary: "BinTableHDU with BITPIX=8 NAXIS=2 silently decodes raw table bytes as u8 pixels instead of raising OSError naming binary tables",
}];

/// Image read specifications mapped to `CASE` keys, file names, HDU index, Baryon element type,
/// and rank.
const IMAGE_SPECS: &[(&str, &str, usize, &str, u8)] = &[
    ("dtype.u8", "dtypes.fits", 0, "u8", 2),
    ("dtype.i8", "dtypes.fits", 1, "i8", 2),
    ("dtype.i16", "dtypes.fits", 2, "i16", 2),
    ("dtype.u16", "dtypes.fits", 3, "u16", 2),
    ("dtype.i32", "dtypes.fits", 4, "i32", 2),
    ("dtype.u32", "dtypes.fits", 5, "u32", 2),
    ("dtype.i64", "dtypes.fits", 6, "i64", 2),
    ("dtype.u64", "dtypes.fits", 7, "u64", 2),
    ("dtype.f32", "dtypes.fits", 8, "f32", 2),
    ("dtype.f64", "dtypes.fits", 9, "f64", 2),
    ("widening.i16_as_f32", "dtypes.fits", 2, "f32", 2),
    ("widening.i16_as_f64", "dtypes.fits", 2, "f64", 2),
    ("widening.u16_as_f64", "dtypes.fits", 3, "f64", 2),
    ("widening.i32_as_f64", "dtypes.fits", 4, "f64", 2),
    ("specials.f32", "specials.fits", 0, "f32", 1),
    ("specials.f64", "specials.fits", 1, "f64", 1),
    ("shapes.d1", "shapes.fits", 0, "i32", 1),
    ("shapes.d2", "shapes.fits", 1, "i16", 2),
    ("shapes.d3", "shapes.fits", 2, "f32", 3),
    ("shapes.d4", "shapes.fits", 3, "i16", 4),
    ("scaling.pos_f64", "scaling.fits", 0, "f64", 2),
    ("scaling.pos_f32", "scaling.fits", 0, "f32", 2),
    ("scaling.neg_f64", "scaling.fits", 1, "f64", 2),
    ("scaling.i32_f64", "scaling.fits", 2, "f64", 2),
    ("scaling.i32_f32", "scaling.fits", 2, "f32", 2),
    ("scaling.f32_f64", "scaling.fits", 3, "f64", 2),
    ("scaling.f32_f32", "scaling.fits", 3, "f32", 2),
    ("multi.ext2", "multi_skip.fits", 2, "i32", 2),
    ("multi.ext3", "multi_skip.fits", 3, "f64", 2),
];

/// Documented `OSError` failure probes mapped to `(case_id, path, ext, elem_ty, rank)`.
const ERROR_SPECS: &[(&str, &str, usize, &str, u8)] = &[
    ("err.u16_as_i16", "dtypes.fits", 3, "i16", 2),
    ("err.scaled_as_i16", "scaling.fits", 0, "i16", 2),
    ("err.f32_as_i32", "dtypes.fits", 8, "i32", 2),
    ("err.wrong_rank", "shapes.fits", 1, "i16", 1),
    ("err.missing_hdu", "dtypes.fits", 99, "f64", 2),
    ("err.empty_hdu", "multi_skip.fits", 0, "i32", 2),
    ("err.bintable_hdu", "multi_skip.fits", 1, "f64", 2),
    ("err.bad_magic", "bad_magic.fits", 0, "f64", 2),
    ("err.truncated", "truncated.fits", 0, "f64", 2),
    ("err.no_file", "missing_file.fits", 0, "f64", 2),
];

/// Builds the `Baryon` test program exercising image reads, default context, and errors.
fn build_reading_program() -> String {
    let mut out = format!(
        "import fits\n\n{BARYON_HEX_HELPERS}\n\n\
         def main() -> Raises[None, OSError]:\n"
    );
    push_try_read_images(&mut out, "ok", IMAGE_SPECS);
    push_try_read_images(&mut out, "err", ERROR_SPECS);
    let _ = writeln!(
        out,
        "    default_ctx = fits.getdata(\"scaling.fits\")\n\
         \x20   print(f\"CASE\\tscaling.default_ctx\\tOK\\t{{default_ctx.shape}}\\t{{hex_bytes(default_ctx.tobytes())}}\")"
    );
    out
}

/// Tests `fits.getdata` across all 10 dtypes, 1D–4D axis reversal, `BSCALE`/`BZERO` in `f32`
/// and `f64`, widening, multi-HDU non-image extension skipping, and `OSError` paths against
/// `astropy.io.fits`.
#[test]
fn fits_reading_matches_astropy() {
    let manifest = load_manifest("reading.json").expect("read reading.json");
    let program = build_reading_program();
    let (stdout, _scratch) = run_baryon(
        "fits_reading",
        &program,
        &[
            "dtypes.fits",
            "specials.fits",
            "shapes.fits",
            "scaling.fits",
            "multi_skip.fits",
            "bad_magic.fits",
            "truncated.fits",
        ],
    )
    .expect("run fits_reading");
    let map = parse_cases(&stdout);
    let mut results = Vec::new();

    let mut image_keys: Vec<&str> = IMAGE_SPECS.iter().map(|spec| spec.0).collect();
    image_keys.push("scaling.default_ctx");
    check_image_map(&mut results, &map, &manifest, &image_keys);

    // Special check reusing expected scaling.pos_f64 for no-context Array[f64, 2].
    if let Some(pos_entry) = manifest.get("scaling.pos_f64")
        && let (Some(shape_items), Some(hex)) =
            (pos_entry["shape"].as_array(), pos_entry["hex"].as_str())
        && let Some(last) = results.last_mut()
    {
        let expected = format!("OK\t{}\t{hex}", super::format_py_shape(shape_items));
        *last = (
            "scaling.default_ctx".to_owned(),
            map.get("scaling.default_ctx").map_or_else(
                || Err("missing output line for `scaling.default_ctx`".to_owned()),
                |actual| {
                    if actual == &expected {
                        Ok(())
                    } else {
                        Err(format!("expected `{expected}`, got `{actual}`"))
                    }
                },
            ),
        );
    }

    for &(err_case, ..) in ERROR_SPECS {
        check_err(&mut results, &map, err_case, "OSError");
    }

    assert_oracle_results("fits::reading", KNOWN_READING, &results);
}
