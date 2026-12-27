//! Formulas in a plot's labels (roadmap 3.15.23, decision 0046), built and run: what stands between
//! dollar signs is laid out as matplotlib 3.11's `mathtext` lays it out, and drawn in SVG, PNG and
//! PDF, or refused with what cannot be drawn.
//!
//! The files in `tests/fixtures/plotting` were recorded from matplotlib or written by these
//! programs; its `README.md` says which and how.

use super::plotting_pdf::well_formed;
use super::{Scratch, baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::PathBuf;
use std::process::{Command, Output};

/// The file `name` of the recorded labels and reference plots.
fn fixture(name: &str) -> PathBuf {
    PathBuf::from(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/plotting"
    ))
    .join(name)
}

/// Builds `program` as the package `name`, with `matplotlib_formulas.txt` beside it, runs it
/// there, and returns what it printed and the package's directory, which is removed when it is
/// dropped.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
fn run(name: &str, program: &str) -> io::Result<(Output, Scratch)> {
    let directory = package(name, &[("main.byn", program)])?;
    let labels = "matplotlib_formulas.txt";
    fs::copy(fixture(labels), directory.join(labels))?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    Ok((ran, directory))
}

/// A letter or a rule of a formula: what it is, `"rule"` for a rule, and its numbers: x, y upwards
/// from the baseline and the font size of a letter; x, y, the width and the height of a rule.
type Piece = (String, Vec<f64>);

/// The text after the first `start` in `text` and before the `end` that follows.
fn between<'a>(text: &'a str, start: &str, end: &str) -> &'a str {
    let rest = text.split_once(start).map_or("", |(_, rest)| rest);
    rest.split_once(end).map_or(rest, |(found, _)| found)
}

/// The numbers of `text`, separated by spaces, NaN for a word that is none, which agrees with no
/// place.
fn numbers(text: &str) -> Vec<f64> {
    text.split(' ')
        .map(|word| word.parse().unwrap_or(f64::NAN))
        .collect()
}

/// The first letter of each run of letters, each letter drawn as an outline, `∑` say, with no
/// name, and each rule of the formula that `lines` of an SVG file draw, and how many letters the
/// runs hold, not counting spaces.
fn drawn(lines: &[&str]) -> (Vec<Piece>, usize) {
    let mut pieces = Vec::new();
    let mut count = 0;
    for part in lines.iter().flat_map(|line| line.split('<')) {
        let value = |name: &str| -> f64 {
            let text = between(part, &format!(" {name}=\""), "\"");
            text.parse().unwrap_or(f64::NAN)
        };
        if part.starts_with("tspan") {
            let run = part.split_once('>').map_or("", |(_, run)| run);
            let run = run.replace("&lt;", "<").replace("&gt;", ">");
            count += run.chars().filter(|letter| *letter != ' ').count();
            if let Some(first) = run.chars().next().filter(|first| *first != ' ') {
                let place = vec![value("x"), -value("y"), value("font-size")];
                pieces.push((first.to_string(), place));
            }
        } else if part.starts_with("path") {
            let place = numbers(between(part, "translate(", ")"));
            pieces.push((String::new(), vec![place[0], -place[1]]));
            count += 1;
        } else if part.starts_with("rect") {
            let (width, height) = (value("width"), value("height"));
            let place = vec![value("x"), -value("y") - height, width, height];
            pieces.push(("rule".to_owned(), place));
        }
    }
    (pieces, count)
}

/// Whether `ours` is where matplotlib has `theirs`, for letters 100 points tall: half a point
/// apart at most, once the line is lifted by less than a point, as matplotlib does to give it a
/// height in whole points. It also rounds where it centres and kerns.
fn agree(ours: &Piece, theirs: &Piece) -> bool {
    let named = ours.0.is_empty() || ours.0 == theirs.0;
    named
        && ours.1.iter().zip(&theirs.1).enumerate().all(|(k, (a, b))| {
            let lifted = if k == 1 { 0.5 } else { 0.0 };
            (b - lifted - a).abs() <= 0.52
        })
}

/// Each of 80 labels of astronomy and physics plots, from `$x^2$` to nested fractions, accents,
/// sums with limits, Greek letters and units, has its letters and rules where matplotlib has
/// them. Brackets and roots that stretch are not among them: matplotlib takes taller ones from
/// another font, and Baryon stretches `DejaVu Sans`'s own.
#[test]
fn formulas_are_laid_out_as_matplotlib_does() {
    let program = "\
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    ax = plt.axes()
    with open(\"matplotlib_formulas.txt\") as file:
        for block in file.read().split(\"\\n\\n\"):
            ax.text(0.0, 0.0, block.split(\"\\n\")[0], fontsize=100)
    ax.savefig(\"labels.svg\")
";
    let (ran, directory) = run("plotting-formulas-layout", program).unwrap();
    assert_eq!(stderr(&ran), "");
    let plot = fs::read_to_string(directory.join("labels.svg")).unwrap();
    let lines: Vec<&str> = plot.lines().collect();
    let starts: Vec<usize> = (0..lines.len())
        .filter(|&line| lines[line].starts_with("<text transform="))
        .collect();
    let recorded = fs::read_to_string(fixture("matplotlib_formulas.txt")).unwrap();
    let blocks: Vec<&str> = recorded.trim_end().split("\n\n").collect();
    assert_eq!((starts.len(), blocks.len()), (80, 80));
    for (block, &start) in blocks.iter().zip(&starts) {
        let end = if lines[start + 1].starts_with("<g") {
            start + 2
        } else {
            start + 1
        };
        let (ours, count) = drawn(&lines[start..end]);
        let mut theirs: Vec<Piece> = Vec::new();
        for line in block.lines().skip(1).filter(|line| !line.starts_with(' ')) {
            let (name, place) = line.split_once(' ').unwrap();
            theirs.push((name.to_owned(), numbers(place)));
        }
        let rules = theirs.iter().filter(|piece| piece.0 == "rule").count();
        assert_eq!(count, theirs.len() - rules, "{block}\n{ours:?}");
        for piece in &ours {
            assert!(
                theirs.iter().any(|other| agree(piece, other)),
                "{piece:?} is not in {block}"
            );
        }
    }
}

/// Two plots with formulas in the title, axis labels, legend, tick names, text upright and turned,
/// and an arrow's text, drawn as the stored SVG and PNG files, and written as a well-formed PDF
/// file with both fonts.
#[test]
fn formulas_are_drawn_as_the_reference_files() {
    let program = include_str!("../fixtures/plotting/formulas.byn");
    let (ran, directory) = run("plotting-formulas-drawn", program).unwrap();
    assert_eq!(stderr(&ran), "");
    for (drawn, stored) in [("plot.svg", "formulas.svg"), ("plot.png", "formulas.png")] {
        let drawn = fs::read(directory.join(drawn)).unwrap();
        let stored = fs::read(fixture(stored)).unwrap();
        assert!(drawn == stored, "the plot is not the reference file");
    }
    let file = fs::read(directory.join("plot.pdf")).unwrap();
    assert!(well_formed(&file).is_some(), "the file is not well formed");
    let text = String::from_utf8_lossy(&file);
    assert!(text.contains("/Name /F1 ") && text.contains("/Name /F2 "));
}

/// `savefig` raises `ValueError`, as matplotlib does, for a formula it cannot read, with the label
/// and why, and writes no file; a lone dollar sign, or `\$`, is only text.
#[test]
fn formulas_that_cannot_be_drawn_raise() {
    let program = r#"
import os

import byplot as plt


def main() -> Raises[None, OSError]:
    for label in [
        r"$\mathbf{x}$", r"$\alhpa$", r"$x^$", r"$\frac{1}$", r"${x$", r"$x}$", r"$x^2^3$", r"$\α$",
        "", r"\$5 to $6", "5$", r"$\left(a \rightarrow b\right)$",
    ]:
        if label == "":
            print([name.copy() for name in os.listdir(".") if name.startswith("plot.")])
            continue
        for name in ["plot.svg", "plot.png", "plot.pdf"]:
            ax = plt.axes()
            ax.set_title(label)
            try:
                ax.savefig(name)
                print(name, "written")
            except ValueError as error:
                if name == "plot.svg":
                    print(error)
"#;
    let (ran, _directory) = run("plotting-formulas-refused", program).unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        r"cannot draw the label `$\mathbf{x}$`: `\mathbf` is not a command Baryon draws
cannot draw the label `$\alhpa$`: `\alhpa` is not a command Baryon draws
cannot draw the label `$x^$`: nothing follows its last `^` or `_`
cannot draw the label `$\frac{1}$`: expected `{`
cannot draw the label `${x$`: expected `}` before its end
cannot draw the label `$x}$`: a `}` closes nothing
cannot draw the label `$x^2^3$`: two superscripts; put the first in braces with its letter
cannot draw the label `$\α$`: `\α` is not a command Baryon draws
[]
plot.svg written
plot.png written
plot.pdf written
plot.svg written
plot.png written
plot.pdf written
plot.svg written
plot.png written
plot.pdf written
"
    );
}

/// `\$` in a label draws a dollar sign, as in matplotlib, so a price needs no formula: a label with
/// one such sign draws what the lone sign does in every format, and one with several, or with a
/// formula too, holds no backslash.
#[test]
fn an_escaped_dollar_sign_is_a_dollar_sign() {
    let program = r#"
import byplot as plt


def drawn(label: str, name: str) -> Raises[Array[u8, 1], OSError | ValueError]:
    """The file `name` of an axes with `label` as its title and beside both axes."""
    ax = plt.axes()
    ax.set_title(label)
    ax.set_xlabel(label)
    ax.set_ylabel(label)
    ax.savefig(name)
    return Array.fromfile(name, dtype=u8)


def main() -> Raises[None, OSError | ValueError]:
    for name in ["a.svg", "a.png", "a.pdf"]:
        print((drawn(r"costs \$7", name) == drawn("costs $7", name)).all())
    ax = plt.axes()
    ax.set_title(r"\$5 to \$6")
    ax.set_xlabel(r"\$8 to $9")
    ax.set_ylabel(r"$x$ at \$3")
    ax.savefig("plot.svg")
"#;
    let (ran, directory) = run("plotting-dollar-signs", program).unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "True\nTrue\nTrue\n");
    let plot = fs::read_to_string(directory.join("plot.svg")).unwrap();
    assert!(plot.contains(">$5 to $6</text>"), "{plot}");
    assert!(plot.contains(">$8 to $9</text>"), "{plot}");
    assert!(plot.contains('$') && !plot.contains('\\'), "{plot}");
}
