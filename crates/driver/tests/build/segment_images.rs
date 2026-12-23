//! `SegmentationImage.imshow`, `imshow_map` and `reset_cmap` (roadmap 4.7.19), against the pixels
//! and colorbar labels matplotlib 3.11.2 and Photutils 3.1.1 recorded in
//! `tests/fixtures/segment_images/`, and `byplot`'s tables of colours and named ticks.

use super::library_warnings::prints_and_warns;
use super::plotting_images::embedded_png;
use super::{baryon_build, package, panic_report, stderr};
use std::fs;
use std::io;
use std::process::Command;

/// Six label images, each drawn by `imshow` and by `imshow_map` in a table of RGB rows, a table
/// of RGBA rows and a named colormap, at opacities from 0.11 to 1, have matplotlib's pixels to
/// the byte, and every colorbar has Photutils' ticks and labels, or none past `max_labels`.
#[test]
fn label_images_match_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/segment_images/segment_images.byn");
    let directory = package("photutils-segment-images", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let bars = String::from_utf8_lossy(&ran.stdout).into_owned();
    let mut bars = bars.lines();
    let expected = include_str!("../fixtures/segment_images/segment_images.txt");
    assert_eq!(expected.lines().count(), 36);
    for line in expected.lines() {
        let (drawing, bar) = line
            .split_once(" | ")
            .map_or((line, None), |(d, b)| (d, Some(b)));
        let (name, colors) = drawing.split_once(' ').unwrap_or_default();
        let svg = fs::read_to_string(directory.join(format!("{name}.svg")))?;
        let (width, height, pixels) = embedded_png(&svg).unwrap_or_default();
        assert_eq!((width, height), (9, 7), "{name}");
        let drawn: Vec<String> = pixels
            .chunks(4)
            .map(|p| format!("{},{},{},{}", p[0], p[1], p[2], p[3]))
            .collect();
        assert_eq!(drawn.join(" "), colors, "{name}");
        if let Some(bar) = bar {
            assert_eq!(bars.next(), Some(format!("{name} {bar}").as_str()));
        }
    }
    assert_eq!(bars.next(), None);
    Ok(())
}

/// `cmap` keeps the colours `reset_cmap` drew, in a copy too, until the labels are edited, when
/// it returns to those of seed 0, as Photutils' cached colormap does; `imshow_map` keeps each
/// label's own colour; an image with no labels has no colours and no colorbar.
#[test]
fn colours_follow_their_labels() -> io::Result<()> {
    prints_and_warns(
        "photutils-segment-colours",
        include_str!("../fixtures/segment_images/colours.byn"),
        "True False\nTrue\nTrue\nTrue True\nTrue\n",
        "AstropyUserWarning: The colorbar was not plotted because the number of labels \
         is greater than max_labels=1.\n",
    )
}

/// A table of colours that matplotlib's `ListedColormap` refuses, an opacity outside 0 to 1 and
/// tick labels that are not one per tick panic, where matplotlib raises `ValueError`.
#[test]
fn bad_colours_and_ticks_panic() -> io::Result<()> {
    let cases = [
        (
            "ax.imshow(x, cmap=Array.zeros((0, 3)))",
            "at least one color",
        ),
        (
            "ax.imshow(x, cmap=Array.zeros((2, 2)))",
            "rows are RGB or RGBA",
        ),
        (
            "ax.imshow(x, cmap=Array.zeros((2, 3)) + 1.5)",
            "within 0-1 range",
        ),
        (
            "ax.imshow(x, cmap=Array.zeros((2, 3)) + nan)",
            "within 0-1 range",
        ),
        ("ax.imshow(x, alpha=1.5)", "alpha must be between 0 and 1"),
        (
            "ax.imshow(x)\n    ax.colorbar(ticks=Array([0.0, 1.0]), ticklabels=[\"a\"])",
            "colorbar has 2 ticks but 1 ticklabels",
        ),
    ];
    for (index, (call, message)) in cases.iter().enumerate() {
        let program = format!(
            "import byplot as plt\nfrom math import nan\n\n\ndef main() -> None:\n    \
             x = Array.zeros((2, 2)) * nan\n    ax = plt.axes()\n    {call}\n"
        );
        let directory = package(
            &format!("plotting-bad-colours-{index}"),
            &[("main.byn", &program)],
        )?;
        let (output, executable) = baryon_build(&directory)?;
        assert!(output.status.success(), "{}", stderr(&output));
        let ran = Command::new(&executable).current_dir(&directory).output()?;
        assert_eq!(ran.status.code(), Some(101), "{call}");
        assert!(
            panic_report(&ran).contains(message),
            "{}",
            panic_report(&ran)
        );
    }
    Ok(())
}
