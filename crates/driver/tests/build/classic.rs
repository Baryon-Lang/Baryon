//! The image library's readers and writers of the classic picture formats (roadmap 4.8.19), built
//! and run. A program cannot import their files, so each test puts copies of them beside the
//! program.
//!
//! The files and what they were made from are in `tests/fixtures/classic`; its `README.md` says how
//! they were made.

use super::{baryon_build, package, program_command, stderr};
use std::fs;
use std::io;

/// The library's files that every reader needs, and what the test programs share, by name.
const SHARED: [(&str, &str); 3] = [
    (
        "images_limit.byn",
        include_str!("../../library/images_limit.byn"),
    ),
    (
        "images_indexed.byn",
        include_str!("../../library/images_indexed.byn"),
    ),
    ("checks.byn", include_str!("../fixtures/classic/checks.byn")),
];

/// Builds the package `name` of the `files` and those of `SHARED`, runs it with the `lists` of
/// pictures beside it, and expects it to print `expected`.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
fn check(
    name: &str,
    files: &[(&str, &str)],
    lists: &[(&str, &str)],
    expected: &str,
) -> io::Result<()> {
    let directory = package(name, &[files, &SHARED].concat())?;
    for (file, text) in lists {
        fs::write(directory.join(file), text)?;
    }
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&program).current_dir(&directory).output()?;
    assert_eq!(stderr(&ran), "");
    assert_eq!(String::from_utf8_lossy(&ran.stdout), expected);
    Ok(())
}

/// Every BMP picture is what its file was made from, each broken file gives an error that says what
/// is wrong, a file cut or changed at any byte gives a picture or an error, and what is written has
/// the bytes the description asks for. A debug build also checks that no sum passes an integer's
/// range.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
#[test]
fn bmp_files_hold_what_they_were_made_from() -> io::Result<()> {
    check(
        "classic-bmp",
        &[
            ("main.byn", include_str!("../fixtures/classic/bmp.byn")),
            ("bmp_read.byn", include_str!("../../library/bmp_read.byn")),
            ("bmp_write.byn", include_str!("../../library/bmp_write.byn")),
        ],
        &[
            ("bmp.txt", include_str!("../fixtures/classic/bmp.txt")),
            (
                "bmp_damaged.txt",
                include_str!("../fixtures/classic/bmp_damaged.txt"),
            ),
        ],
        include_str!("../fixtures/classic/bmp_printed.txt"),
    )
}

/// The same for the text and byte formats of Netpbm and for PFM, with samples of 1 to 16 bits and
/// floats. A text file cut in its last number, or after it, still gives a picture.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
#[test]
fn pnm_files_hold_what_they_were_made_from() -> io::Result<()> {
    check(
        "classic-pnm",
        &[
            ("main.byn", include_str!("../fixtures/classic/pnm.byn")),
            ("pnm_read.byn", include_str!("../../library/pnm_read.byn")),
            ("pnm_write.byn", include_str!("../../library/pnm_write.byn")),
        ],
        &[
            ("pnm.txt", include_str!("../fixtures/classic/pnm.txt")),
            (
                "pnm_damaged.txt",
                include_str!("../fixtures/classic/pnm_damaged.txt"),
            ),
        ],
        include_str!("../fixtures/classic/pnm_printed.txt"),
    )
}

/// The same for TGA, plain and run-length encoded, with every meaning of its alpha bits.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
#[test]
fn tga_files_hold_what_they_were_made_from() -> io::Result<()> {
    check(
        "classic-tga",
        &[
            ("main.byn", include_str!("../fixtures/classic/tga.byn")),
            ("tga_read.byn", include_str!("../../library/tga_read.byn")),
            ("tga_write.byn", include_str!("../../library/tga_write.byn")),
        ],
        &[
            ("tga.txt", include_str!("../fixtures/classic/tga.txt")),
            (
                "tga_damaged.txt",
                include_str!("../fixtures/classic/tga_damaged.txt"),
            ),
        ],
        include_str!("../fixtures/classic/tga_printed.txt"),
    )
}

/// The same for QOI and farbfeld.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
#[test]
fn qoi_files_hold_what_they_were_made_from() -> io::Result<()> {
    check(
        "classic-qoi",
        &[
            ("main.byn", include_str!("../fixtures/classic/qoi.byn")),
            (
                "farbfeld_files.byn",
                include_str!("../../library/farbfeld_files.byn"),
            ),
            ("qoi_read.byn", include_str!("../../library/qoi_read.byn")),
            ("qoi_write.byn", include_str!("../../library/qoi_write.byn")),
        ],
        &[
            ("qoi.txt", include_str!("../fixtures/classic/qoi.txt")),
            (
                "qoi_damaged.txt",
                include_str!("../fixtures/classic/qoi_damaged.txt"),
            ),
        ],
        include_str!("../fixtures/classic/qoi_printed.txt"),
    )
}

/// The same for PCX, SGI and Sun raster files.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
#[test]
fn raster_files_hold_what_they_were_made_from() -> io::Result<()> {
    check(
        "classic-raster",
        &[
            ("main.byn", include_str!("../fixtures/classic/raster.byn")),
            ("pcx_files.byn", include_str!("../../library/pcx_files.byn")),
            ("sgi_files.byn", include_str!("../../library/sgi_files.byn")),
            ("sun_files.byn", include_str!("../../library/sun_files.byn")),
        ],
        &[
            ("raster.txt", include_str!("../fixtures/classic/raster.txt")),
            (
                "raster_damaged.txt",
                include_str!("../fixtures/classic/raster_damaged.txt"),
            ),
        ],
        include_str!("../fixtures/classic/raster_printed.txt"),
    )
}

/// The same for icons and cursors, whose pictures are BMP and PNG files, and for XPM and XBM.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
#[test]
fn icon_files_hold_what_they_were_made_from() -> io::Result<()> {
    check(
        "classic-icons",
        &[
            ("main.byn", include_str!("../fixtures/classic/icons.byn")),
            (
                "icon_files.byn",
                include_str!("../../library/icon_files.byn"),
            ),
            ("xpm_files.byn", include_str!("../../library/xpm_files.byn")),
            ("xbm_files.byn", include_str!("../../library/xbm_files.byn")),
            (
                "css_colors.byn",
                include_str!("../../library/css_colors.byn"),
            ),
            (
                "images_named.byn",
                include_str!("../../library/images_named.byn"),
            ),
            ("bmp_read.byn", include_str!("../../library/bmp_read.byn")),
            ("png_read.byn", include_str!("../../library/png_read.byn")),
            ("png_rows.byn", include_str!("../../library/png_rows.byn")),
            (
                "png_samples.byn",
                include_str!("../../library/png_samples.byn"),
            ),
            ("png_write.byn", include_str!("../../library/png_write.byn")),
            (
                "zlib_codes.byn",
                include_str!("../../library/zlib_codes.byn"),
            ),
            (
                "zlib_deflate.byn",
                include_str!("../../library/zlib_deflate.byn"),
            ),
            (
                "zlib_matches.byn",
                include_str!("../../library/zlib_matches.byn"),
            ),
            (
                "zlib_pieces.byn",
                include_str!("../../library/zlib_pieces.byn"),
            ),
            (
                "zlib_inflate.byn",
                include_str!("../../library/zlib_inflate.byn"),
            ),
            (
                "zlib_streams.byn",
                include_str!("../../library/zlib_streams.byn"),
            ),
            (
                "zlib_tables.byn",
                include_str!("../../library/zlib_tables.byn"),
            ),
        ],
        &[
            ("icons.txt", include_str!("../fixtures/classic/icons.txt")),
            (
                "icons_damaged.txt",
                include_str!("../fixtures/classic/icons_damaged.txt"),
            ),
        ],
        include_str!("../fixtures/classic/icons_printed.txt"),
    )
}

/// The same for Radiance HDR files.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
#[test]
fn hdr_files_hold_what_they_were_made_from() -> io::Result<()> {
    check(
        "classic-hdr",
        &[
            ("main.byn", include_str!("../fixtures/classic/hdr.byn")),
            ("hdr_files.byn", include_str!("../../library/hdr_files.byn")),
        ],
        &[
            ("hdr.txt", include_str!("../fixtures/classic/hdr.txt")),
            (
                "hdr_damaged.txt",
                include_str!("../fixtures/classic/hdr_damaged.txt"),
            ),
        ],
        include_str!("../fixtures/classic/hdr_printed.txt"),
    )
}

/// The same for DDS files.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
#[test]
fn dds_files_hold_what_they_were_made_from() -> io::Result<()> {
    check(
        "classic-dds",
        &[
            ("main.byn", include_str!("../fixtures/classic/dds.byn")),
            ("dds_bc6.byn", include_str!("../../library/dds_bc6.byn")),
            ("dds_bc7.byn", include_str!("../../library/dds_bc7.byn")),
            (
                "dds_blocks.byn",
                include_str!("../../library/dds_blocks.byn"),
            ),
            ("dds_read.byn", include_str!("../../library/dds_read.byn")),
            ("dds_sets.byn", include_str!("../../library/dds_sets.byn")),
            (
                "half_floats.byn",
                include_str!("../../library/half_floats.byn"),
            ),
        ],
        &[
            ("dds.txt", include_str!("../fixtures/classic/dds.txt")),
            (
                "dds_damaged.txt",
                include_str!("../fixtures/classic/dds_damaged.txt"),
            ),
        ],
        include_str!("../fixtures/classic/dds_printed.txt"),
    )
}

/// The same for GIF files, whose pictures are laid over each other in turn.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
#[test]
fn gif_files_hold_what_they_were_made_from() -> io::Result<()> {
    check(
        "classic-gif",
        &[
            ("main.byn", include_str!("../fixtures/classic/gif.byn")),
            ("gif_read.byn", include_str!("../../library/gif_read.byn")),
        ],
        &[
            ("gif.txt", include_str!("../fixtures/classic/gif.txt")),
            (
                "gif_damaged.txt",
                include_str!("../fixtures/classic/gif_damaged.txt"),
            ),
        ],
        include_str!("../fixtures/classic/gif_printed.txt"),
    )
}
