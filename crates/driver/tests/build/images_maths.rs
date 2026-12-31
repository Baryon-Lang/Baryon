//! The maths behind the filters of the image library, internal to it (roadmap 4.8.5 to 4.8.8),
//! where it follows papers, a manual or rules of our own and is not compared with GIMP. What is
//! compared is in `gimp_images.rs`.

use super::{baryon_build, package, program_command, stderr};
use std::fs;
use std::io;
use std::path::Path;

/// Builds and runs `text` beside copies of `files`, which are internal files of the library that a
/// program cannot import, and of the fixtures `inputs`, and gives what it prints.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
pub(crate) fn printed_beside(
    name: &str,
    text: &str,
    files: &[(&str, &str)],
    inputs: &[&str],
) -> io::Result<String> {
    let mut sources = vec![("main.byn", text)];
    sources.extend(files);
    let directory = package(name, &sources)?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/images");
    for file in inputs {
        fs::copy(fixtures.join(file), directory.join(file))?;
    }
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&program).current_dir(&directory).output()?;
    assert_eq!(stderr(&ran), "");
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// The place in the order of the samples around a pixel is found by counting ranks, and is that of
/// sorting them: in three shapes, with every alpha, few values, NaN and a radius past the edges.
#[test]
fn counting_ranks_finds_what_sorting_finds() -> io::Result<()> {
    let found = printed_beside(
        "images-middle-ranks",
        include_str!("../fixtures/images/middle_ranks.byn"),
        &[
            (
                "images_colors.byn",
                include_str!("../../library/images_colors.byn"),
            ),
            (
                "images_middle_ranks.byn",
                include_str!("../../library/images_middle_ranks.byn"),
            ),
            (
                "images_smooth.byn",
                include_str!("../../library/images_smooth.byn"),
            ),
            (
                "images_tables.byn",
                include_str!("../../library/images_tables.byn"),
            ),
        ],
        &[],
    )?;
    assert_eq!(found, RANKED);
    Ok(())
}

/// What `middle_ranks.byn` prints.
const RANKED: &str = "\
1 by 1: 1200 samples, 0 differ
9 by 1: 10800 samples, 0 differ
1 by 11: 13200 samples, 0 differ
23 by 17: 469200 samples, 0 differ
7 by 300: 1512000 samples, 0 differ
no rows: (0, 3, 4)
";

/// Zoom and Circular Motion Blur give nearly what `motion.py` adds up from thousands of samples,
/// and no blur changes a picture of one colour or takes notice of an alpha of 1.
#[test]
fn fast_blurs_are_near_the_exact_means() -> io::Result<()> {
    let found = printed_beside(
        "images-fast-blurs",
        include_str!("../fixtures/images/fast_blurs.byn"),
        &[
            (
                "images_areas.byn",
                include_str!("../../library/images_areas.byn"),
            ),
            (
                "images_motion.byn",
                include_str!("../../library/images_motion.byn"),
            ),
            (
                "images_tables.byn",
                include_str!("../../library/images_tables.byn"),
            ),
            (
                "images_colors.byn",
                include_str!("../../library/images_colors.byn"),
            ),
        ],
        &["motion_in.npy", "motion_out.npy"],
    )?;
    assert_eq!(found, FAST_BLURS);
    Ok(())
}

/// What `fast_blurs.byn` prints.
const FAST_BLURS: &str = "\
zoom: 0.006 at most, 0.0003 on average
zoom outwards, off centre: 0.036 at most, 0.0009 on average
a quarter turn: 0.057 at most, 0.0011 on average
a whole turn, off centre: 0.015 at most, 0.0009 on average
far to one side: True True
";

/// The filters that clean a picture, on a picture of random numbers with a brighter block: they
/// give what `clean.py` worked out with `SciPy`, and noise goes while an edge keeps most of its
/// height.
#[test]
fn cleaning_filters_follow_their_papers() -> io::Result<()> {
    let found = printed_beside(
        "images-clean",
        include_str!("../fixtures/images/clean.byn"),
        &[
            (
                "images_clean.byn",
                include_str!("../../library/images_clean.byn"),
            ),
            (
                "images_nearer.byn",
                include_str!("../../library/images_nearer.byn"),
            ),
            (
                "images_middles.byn",
                include_str!("../../library/images_middles.byn"),
            ),
            (
                "stats_select.byn",
                include_str!("../../library/stats_select.byn"),
            ),
            (
                "images_blur.byn",
                include_str!("../../library/images_blur.byn"),
            ),
            (
                "images_gauss.byn",
                include_str!("../../library/images_gauss.byn"),
            ),
            (
                "images_gauss_lines.byn",
                include_str!("../../library/images_gauss_lines.byn"),
            ),
            (
                "images_tables.byn",
                include_str!("../../library/images_tables.byn"),
            ),
            (
                "images_taps.byn",
                include_str!("../../library/images_taps.byn"),
            ),
            (
                "images_colors.byn",
                include_str!("../../library/images_colors.byn"),
            ),
        ],
        &[
            "clean_in.npy",
            "clean_planes.npy",
            "clean_quiet.npy",
            "clean_neighbors.npy",
        ],
    )?;
    assert_eq!(found, CLEAN);
    Ok(())
}

/// The median change of a picture is exact, however it is found.
#[test]
fn noise_is_measured_by_the_exact_median() -> io::Result<()> {
    let found = printed_beside(
        "images-middles",
        include_str!("../fixtures/images/middles.byn"),
        &[
            (
                "images_middles.byn",
                include_str!("../../library/images_middles.byn"),
            ),
            (
                "stats_select.byn",
                include_str!("../../library/stats_select.byn"),
            ),
        ],
        &[],
    )?;
    assert_eq!(found, MIDDLES);
    Ok(())
}

/// What `middles.byn` prints.
const MIDDLES: &str = "\
small True True
small True True
noise True True
noise True True
few sizes True True
few sizes True True
mostly none True True
mostly none True True
misleading True True
misleading True True
not finite True True
not finite nan nan
close True True
close True True
";

/// What `clean.byn` prints.
const CLEAN: &str = "\
wavelet planes: equal
planes added: equal
quietened: equal
quietened in 32 bits: equal
no strength: equal
no planes: equal
seven planes: equal
neighbours: equal
no neighbours: equal
one pixel: equal
a row at a time: 0
even rows kept: [ 0.  2.  4. 10. 16.]
odd rows kept: [1. 1. 5. 9. 9.]
one row: [16.]
beside a clear row: [9.  9.  9.  0.5]
noise: 0.0201, then 0.0012
edge: 0.60, then 0.45
a NaN in green: 1 nan 1
";

/// The blurs that differ from place to place give what `focus.py` worked out with `SciPy`, and a
/// tile has no seam.
#[test]
fn blurs_that_vary_mix_the_nearest_two() -> io::Result<()> {
    let found = printed_beside(
        "images-focus",
        include_str!("../fixtures/images/focus.byn"),
        &[
            (
                "images_focus.byn",
                include_str!("../../library/images_focus.byn"),
            ),
            (
                "images_gauss.byn",
                include_str!("../../library/images_gauss.byn"),
            ),
            (
                "images_gauss_lines.byn",
                include_str!("../../library/images_gauss_lines.byn"),
            ),
            (
                "images_tables.byn",
                include_str!("../../library/images_tables.byn"),
            ),
            (
                "images_colors.byn",
                include_str!("../../library/images_colors.byn"),
            ),
        ],
        &[
            "focus_in.npy",
            "focus_shares.npy",
            "focus_varied.npy",
            "focus_tiled.npy",
        ],
    )?;
    assert_eq!(found, FOCUS);
    Ok(())
}

/// The recursive blur leaves out what is 0, wherever something lies on a line, and never works with
/// numbers so small that a processor takes long for them. Elsewhere it makes the same as the plain
/// filter.
#[test]
fn blurs_leave_out_what_is_clear() -> io::Result<()> {
    let found = printed_beside(
        "images-gauss-lines",
        include_str!("../fixtures/images/gauss_lines.byn"),
        &[(
            "images_gauss_lines.byn",
            include_str!("../../library/images_gauss_lines.byn"),
        )],
        &[],
    )?;
    let names = ["nothing", "one", "start", "end", "two", "below 0", "all"];
    let expected: String = ["1.0", "2.5", "6.0"]
        .iter()
        .flat_map(|deviation| names.map(|name| format!("{deviation} {name} True True\n")))
        .collect();
    assert_eq!(found, expected);
    Ok(())
}

/// What `focus.byn` prints.
const FOCUS: &str = "\
varied: equal
tiled: equal
no share: equal
no radius: equal
not tiled: equal
in cells: 0.2 of 255 steps from every pixel
flat: equal
flat tile: equal
seam: 0.2041, middle 0.2041
circle: ['0.00', '0.50', '1.00'], down 0.50, aslant 0.38
square: ['0.00', '0.50', '1.00'], down 0.50, aslant 0.25
diamond: ['0.00', '0.50', '1.00'], down 0.50, aslant 0.62
horizontal: ['0.00', '0.00', '0.00'], down 0.50, aslant 0.12
vertical: ['0.00', '0.50', '1.00'], down 0.00, aslant 0.25
turned: down 0.707, right 1.000
";

/// The colours of one picture given to another are what `transfer.py` worked out with `NumPy`.
#[test]
fn colours_go_from_one_picture_to_another() -> io::Result<()> {
    let found = printed_beside(
        "images-transfer",
        include_str!("../fixtures/images/transfer.byn"),
        &[
            (
                "images_colors.byn",
                include_str!("../../library/images_colors.byn"),
            ),
            (
                "images_tables.byn",
                include_str!("../../library/images_tables.byn"),
            ),
            (
                "images_transfer.byn",
                include_str!("../../library/images_transfer.byn"),
            ),
        ],
        &[
            "transfer_in.npy",
            "transfer_sample.npy",
            "transfer_colors.npy",
        ],
    )?;
    assert_eq!(found, TRANSFER);
    Ok(())
}

/// What `transfer.byn` prints.
const TRANSFER: &str = "\
colours given: equal
its own colours: equal
one colour: equal
";

/// The filters that add noise give what `noise.py` worked out with `NumPy` from the same draws,
/// and are as strong as GIMP's manual says. The tables that give the noise of 8 and 16 bits change
/// no sample.
#[test]
fn noise_follows_the_manual_and_the_seed() -> io::Result<()> {
    let found = printed_beside(
        "images-noise",
        include_str!("../fixtures/images/noise.byn"),
        &[
            (
                "images_noise.byn",
                include_str!("../../library/images_noise.byn"),
            ),
            (
                "images_grain.byn",
                include_str!("../../library/images_grain.byn"),
            ),
            (
                "images_colors.byn",
                include_str!("../../library/images_colors.byn"),
            ),
            (
                "images_hues.byn",
                include_str!("../../library/images_hues.byn"),
            ),
            (
                "images_tones.byn",
                include_str!("../../library/images_tones.byn"),
            ),
        ],
        &["clean_in.npy", "noise.npy"],
    )?;
    assert_eq!(found, NOISE);
    Ok(())
}

/// What `noise.byn` prints.
const NOISE: &str = "\
case 0: equal
case 1: equal
case 2: equal
case 3: equal
case 4: equal
case 5: equal
case 6: equal
case 7: equal
settings of 0 change 0.0
normal noise of 0.2: mean 0.50, sd 0.100
even noise of 0.2: 0.300 to 0.700
hurled at 0.25: 0.25 of the pixels
1 channels, multiplied False: 0 differ
1 channels, multiplied True: 0 differ
2 channels, multiplied False: 0 differ
2 channels, multiplied True: 0 differ
3 channels, multiplied False: 0 differ
3 channels, multiplied True: 0 differ
4 channels, multiplied False: 0 differ
4 channels, multiplied True: 0 differ
";

/// The filters that sharpen or find edges give a picture of 8 bits the samples they give it as
/// light, though they take most of them from tables.
#[test]
fn sharpening_with_tables_changes_no_sample() -> io::Result<()> {
    let found = printed_beside(
        "images-sharpen",
        include_str!("../fixtures/images/sharpen.byn"),
        &[
            (
                "images_blur.byn",
                include_str!("../../library/images_blur.byn"),
            ),
            (
                "images_colors.byn",
                include_str!("../../library/images_colors.byn"),
            ),
            (
                "images_edges.byn",
                include_str!("../../library/images_edges.byn"),
            ),
            (
                "images_gauss.byn",
                include_str!("../../library/images_gauss.byn"),
            ),
            (
                "images_gauss_lines.byn",
                include_str!("../../library/images_gauss_lines.byn"),
            ),
            (
                "images_outlines.byn",
                include_str!("../../library/images_outlines.byn"),
            ),
            (
                "images_outlines_floats.byn",
                include_str!("../../library/images_outlines_floats.byn"),
            ),
            (
                "images_sharpen.byn",
                include_str!("../../library/images_sharpen.byn"),
            ),
            (
                "images_steps.byn",
                include_str!("../../library/images_steps.byn"),
            ),
            (
                "images_tables.byn",
                include_str!("../../library/images_tables.byn"),
            ),
            (
                "images_taps.byn",
                include_str!("../../library/images_taps.byn"),
            ),
            (
                "images_tones.byn",
                include_str!("../../library/images_tones.byn"),
            ),
        ],
        &[],
    )?;
    assert_eq!(found, SHARPEN);
    Ok(())
}

/// What `sharpen.byn` prints.
const SHARPEN: &str = "\
34600 samples in 16 pictures
unsharp mask 0
high pass 0
difference 0
edge 0
sobel 0
laplace 0
gradient 0
high pass in 16 bits or floats 0
difference in 16 bits or floats 0
edge in 16 bits or floats 0
edge of floats 0
laplace of floats 0
gradient of floats 0
high pass of floats 0
";

/// A colour filter that works out each colour of a picture once gives the samples it gives when it
/// works out every pixel.
#[test]
fn each_colour_once_changes_no_sample() -> io::Result<()> {
    let found = printed_beside(
        "images-distinct",
        include_str!("../fixtures/images/distinct.byn"),
        &[
            (
                "images_colors.byn",
                include_str!("../../library/images_colors.byn"),
            ),
            (
                "images_distinct.byn",
                include_str!("../../library/images_distinct.byn"),
            ),
            (
                "images_hues.byn",
                include_str!("../../library/images_hues.byn"),
            ),
            (
                "images_spread.byn",
                include_str!("../../library/images_spread.byn"),
            ),
            (
                "images_tables.byn",
                include_str!("../../library/images_tables.byn"),
            ),
            (
                "images_tones.byn",
                include_str!("../../library/images_tones.byn"),
            ),
            (
                "images_transfer.byn",
                include_str!("../../library/images_transfer.byn"),
            ),
        ],
        &[],
    )?;
    assert_eq!(
        found,
        "numbers 0\nlight 0\nstretched, stronger, matched 0 0 0\nfew colours: True\nnoise: False\n"
    );
    Ok(())
}

/// The medians and other ranks that go by the bits of the samples are those of sorting.
#[test]
fn ranks_by_bits_are_those_of_sorting() -> io::Result<()> {
    let found = printed_beside(
        "images-bitwise",
        include_str!("../fixtures/images/bitwise.byn"),
        &[(
            "images_bitwise.byn",
            include_str!("../../library/images_bitwise.byn"),
        )],
        &[],
    )?;
    assert_eq!(found, "79527 samples, 0 bytes and 0 words wrong\n");
    Ok(())
}

/// The motion and lens blurs that are added up a row at a time give the samples of the plain ways,
/// with 8 bits, 16 bits and floats.
#[test]
fn sums_of_taps_change_no_sample() -> io::Result<()> {
    let found = printed_beside(
        "images-taps",
        include_str!("../fixtures/images/taps.byn"),
        &[
            (
                "images_blur.byn",
                include_str!("../../library/images_blur.byn"),
            ),
            (
                "images_colors.byn",
                include_str!("../../library/images_colors.byn"),
            ),
            (
                "images_gauss.byn",
                include_str!("../../library/images_gauss.byn"),
            ),
            (
                "images_gauss_lines.byn",
                include_str!("../../library/images_gauss_lines.byn"),
            ),
            (
                "images_lens.byn",
                include_str!("../../library/images_lens.byn"),
            ),
            (
                "images_tables.byn",
                include_str!("../../library/images_tables.byn"),
            ),
            (
                "images_taps.byn",
                include_str!("../../library/images_taps.byn"),
            ),
            (
                "images_tones.byn",
                include_str!("../../library/images_tones.byn"),
            ),
        ],
        &[],
    )?;
    assert_eq!(found, "15151 samples\nmotion [0, 0, 0]\nlens [0, 0, 0]\n");
    Ok(())
}

/// Samples of 16 bits, most of them found by a parabola, are those of the power.
#[test]
fn parabolas_change_no_sample() -> io::Result<()> {
    let found = printed_beside(
        "images-tables",
        include_str!("../fixtures/images/tables.byn"),
        &[
            (
                "images_colors.byn",
                include_str!("../../library/images_colors.byn"),
            ),
            (
                "images_tables.byn",
                include_str!("../../library/images_tables.byn"),
            ),
        ],
        &[],
    )?;
    assert_eq!(
        found,
        "1048699 lights, samples that differ: 0\nwithout tables: 0\nfloats: 0\n"
    );
    Ok(())
}

/// The filters that follow published rules or our own, not GIMP's, give what those rules say.
#[test]
fn own_rules_give_the_numbers_worked_out() -> io::Result<()> {
    let found = printed_beside(
        "images-rules",
        include_str!("../fixtures/images/rules.byn"),
        &[
            (
                "images_blur.byn",
                include_str!("../../library/images_blur.byn"),
            ),
            (
                "images_colors.byn",
                include_str!("../../library/images_colors.byn"),
            ),
            (
                "images_edges.byn",
                include_str!("../../library/images_edges.byn"),
            ),
            (
                "images_gauss.byn",
                include_str!("../../library/images_gauss.byn"),
            ),
            (
                "images_gauss_lines.byn",
                include_str!("../../library/images_gauss_lines.byn"),
            ),
            (
                "images_hues.byn",
                include_str!("../../library/images_hues.byn"),
            ),
            (
                "images_lens.byn",
                include_str!("../../library/images_lens.byn"),
            ),
            (
                "images_spread.byn",
                include_str!("../../library/images_spread.byn"),
            ),
            (
                "images_tables.byn",
                include_str!("../../library/images_tables.byn"),
            ),
            (
                "images_taps.byn",
                include_str!("../../library/images_taps.byn"),
            ),
            (
                "images_tones.byn",
                include_str!("../../library/images_tones.byn"),
            ),
        ],
        &["motion_in.npy", "motion_out.npy"],
    )?;
    assert_eq!(found, RULES);
    Ok(())
}

/// What `rules.byn` prints.
const RULES: &str = "\
brighter: 0.6000 1.0000
darker: 0.1000 0.0000
contrast 0.5: 0.2000 0.5000 0.8000
contrast -0.5: 0.4000 0.5000 0.6000
contrast 1: 0.0000 0.5000 1.0000
contrast -1: 0.5000 0.5000 0.5000
there and back: 0.4500
red of grey 0.0: 0.4000 0.0000 0.0000
red of grey 0.5: 0.6000 0.7000 0.6000
red of grey 1.0: 1.0000 1.0000 0.6000
alike in all: 0.5000 0.5000 0.3000
lightness kept: 0.6250 0.3750 0.3750 0.5000
5 given up: 0.0000 0.5000 1.0000
6 are not: 0.2500 0.6250 1.0000
three pixels: 0.0000 0.3333 1.0000
gradient: 0.0000 0.2500 0.0000 0.0000 0.5000 0.0000
roberts: 0.0000 0.3536 0.0000 0.0000 0.7071 0.0000
differential: 0.0000 0.5000 0.0000 0.0000 1.0000 0.0000
laplace: 0.0000 0.2500 0.0000 0.0000
zoom: 0.002 at most, 0.0002 on average
zoom outwards, off centre: 0.011 at most, 0.0005 on average
a quarter turn: 0.014 at most, 0.0002 on average
a whole turn, off centre: 0.007 at most, 0.0001 on average
a whole turn and the part inside: 0.001 apart
far away, one colour: True True
True True True True True True nan inf -1e+30 0.5
";
