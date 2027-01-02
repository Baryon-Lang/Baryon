//! PDF output (roadmap 3.15.7, decision 0046), built and run: `savefig` with a `.pdf` name
//! writes the figure as one vector page with its text in an embedded Type 3 font, as
//! matplotlib's PDF backend does.
//!
//! The reference page in `tests/fixtures/plotting` was written by this program and checked by
//! eye, drawn by poppler, against the PNG of the same figure; its `README.md` says how. The
//! program reads its own file back with `zlib`, so the page's drawing operators can be
//! compared as text, and the test checks the file's table of objects byte by byte.

use super::{Scratch, baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::{Command, Output};

/// The directory of reference plots.
fn fixtures() -> &'static Path {
    Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/plotting"
    ))
}

/// Builds `program` as the package `name`, runs it in its directory, and returns what it
/// printed and the directory, which is removed when it is dropped.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
fn run(name: &str, program: &str) -> io::Result<(Output, Scratch)> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    Ok((ran, directory))
}

/// A grid of plots: filled contours under dashed and solid contour lines, an image with a
/// colorbar, error bars on logarithmic axes, and bars under a half-transparent filled area,
/// with text in Greek. It writes `grid.pdf`, then the page's operators, the first stream of
/// the file, as `page.txt`.
const GRID: &str = "\
import byplot as plt
from math import exp
from zlib import decompress


def main() -> Raises[None, OSError | ValueError]:
    n = 30
    x = Array.zeros(n)
    for k in range(n):
        x[k] = -3.0 + 6.0 * float(k) / float(n - 1)
    z = Array.zeros((n, n))
    for i in range(n):
        for j in range(n):
            z[i, j] = exp(-(x[j] - 1.0) ** 2 - x[i] ** 2) - exp(-(x[j] + 1.0) ** 2 - x[i] ** 2)
    fig = plt.subplots(2, 2)
    fig.axes[0].contourf(x, x, z)
    fig.axes[0].contour(x, x, z, colors=\"k\")
    fig.axes[0].set_title(\"AVA dipole\")
    fig.axes[1].imshow(z)
    fig.axes[1].colorbar()
    t = Array([1.0, 2.0, 4.0, 8.0, 16.0, 32.0])
    fig.axes[2].errorbar(t, t * t, yerr=0.2 * t * t, fmt=\"o\", capsize=3.0)
    fig.axes[2].set_xscale(\"log\")
    fig.axes[2].set_yscale(\"log\")
    fig.axes[3].bar(Array([1.0, 2.0, 3.0]), Array([3.0, -1.0, 2.0]))
    fig.axes[3].fill_between(t / 10.0, t / 16.0, alpha=0.3)
    fig.axes[3].text(1.0, 2.5, \"µ = 2.0 (Ω)\", ha=\"center\")
    fig.axes[3].set_ylabel(\"ΔT (K)\")
    fig.savefig(\"grid.pdf\")
    data = Array.fromfile(\"grid.pdf\", u8)
    at = 0
    while not (data[at] == u8(115) and data[at + 1] == u8(116) and data[at + 5] == u8(109)):
        at += 1
    length = 0
    k = 0
    while k < at:
        if data[k] == u8(47) and data[k + 1] == u8(76) and data[k + 2] == u8(101):
            length = 0
            k += 8
            while data[k] != u8(32):
                length = 10 * length + int(data[k]) - 48
                k += 1
        k += 1
    stream: list[u8] = []
    for k in range(at + 7, at + 7 + length):
        stream.append(data[k])
    decompress(Array(stream)).tofile(\"page.txt\")
";

/// How many objects the PDF file `file` holds when it is well formed, every entry of its table of
/// objects giving where that object starts, and its trailer counting them and naming where the
/// table is; `None` otherwise.
pub(super) fn well_formed(file: &[u8]) -> Option<usize> {
    let tail = String::from_utf8_lossy(file.get(file.len().checked_sub(32)?..)?);
    let start: usize = tail
        .rsplit("startxref\n")
        .next()?
        .lines()
        .next()?
        .parse()
        .ok()?;
    let table = std::str::from_utf8(file.get(start..)?).ok()?;
    let mut lines = table.lines();
    let mut whole = file.starts_with(b"%PDF-1.4\n") && lines.next()? == "xref";
    let count: usize = lines.next()?.strip_prefix("0 ")?.parse().ok()?;
    whole &= lines.next()? == "0000000000 65535 f ";
    for object in 1..count {
        let offset: usize = lines.next()?.get(..10)?.parse().ok()?;
        whole &= file
            .get(offset..)?
            .starts_with(format!("{object} 0 obj\n").as_bytes());
    }
    whole &= table.contains(&format!("trailer\n<< /Size {count} /Root 1 0 R >>"));
    whole.then_some(count - 1)
}

/// The figure's page draws as the reference page, its text kerned (`AVA`) and in Greek, and
/// the file is a well-formed PDF 1.4 file: every entry of its table of objects gives where
/// that object starts, and its trailer counts them and names where the table is.
#[test]
fn figures_are_written_as_pdf_pages() {
    let (ran, directory) = run("plotting-pdf", GRID).unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(ran.status.code(), Some(0));
    let page = fs::read_to_string(directory.join("page.txt")).unwrap();
    let reference = fs::read_to_string(fixtures().join("grid_page.txt")).unwrap();
    assert_eq!(page, reference, "the page differs from grid_page.txt");
    let file = fs::read(directory.join("grid.pdf")).unwrap();
    assert!(well_formed(&file).is_some(), "the file is not well formed");
}

/// A PDF file holds the outlines of the characters it uses and no others, the signs of formulas
/// among them, each with its Unicode name (roadmap 3.15.16).
#[test]
fn a_pdf_holds_the_characters_it_uses() {
    let program = "\
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    ax = plt.axes()
    ax.set_xticks(Array.zeros(0))
    ax.set_yticks(Array.zeros(0))
    ax.set_title(\"√2 ħ\")
    ax.savefig(\"signs.pdf\")
";
    let (ran, directory) = run("plotting-pdf-signs", program).unwrap();
    assert_eq!(stderr(&ran), "");
    let file = fs::read(directory.join("signs.pdf")).unwrap();
    let file = String::from_utf8_lossy(&file);
    let codes = file
        .split_once("/Differences [")
        .and_then(|(_, rest)| rest.split_once(']'))
        .map(|(codes, _)| codes.split_whitespace().count() / 2);
    assert_eq!(codes, Some(4), "a space, a 2 and two signs");
}

/// The accented letters of a label are in the PDF file as a font of their own, and in the PNG file
/// as themselves and not the box of a character the font lacks (roadmap 3.15.100).
#[test]
fn accented_letters_are_drawn() {
    let program = "\
import byplot as plt


def draw(name: str, file: str) -> Raises[None, OSError | ValueError]:
    ax = plt.axes()
    ax.set_xticks(Array.zeros(0))
    ax.set_yticks(Array.zeros(0))
    ax.set_title(name)
    ax.savefig(file)


def main() -> Raises[None, OSError | ValueError]:
    draw(\"São Čapek\", \"names.pdf\")
    draw(\"ã\", \"tilde.png\")
    draw(\"à\", \"grave.png\")
    draw(\"ж\", \"box.png\")
    draw(\"я\", \"other.png\")
";
    let (ran, directory) = run("plotting-accents", program).unwrap();
    assert_eq!(stderr(&ran), "");
    let file = fs::read(directory.join("names.pdf")).unwrap();
    assert!(well_formed(&file).is_some(), "the file is not well formed");
    let file = String::from_utf8_lossy(&file);
    let accented = file
        .split_once("/Name /F3")
        .and_then(|(_, rest)| rest.split_once("/Differences ["))
        .and_then(|(_, rest)| rest.split_once(']'))
        .map(|(codes, _)| codes.split_whitespace().count() / 2);
    assert_eq!(accented, Some(2), "two accented letters");
    let png = |name: &str| fs::read(directory.join(name)).unwrap();
    assert_eq!(png("box.png"), png("other.png"), "both are the box");
    assert_ne!(png("tilde.png"), png("box.png"));
    assert_ne!(png("tilde.png"), png("grave.png"));
}

/// `savefig` writes no PDF for a file it cannot create, and raises `OSError`, as it does for
/// SVG and PNG.
#[test]
fn unwritable_pdf_files_raise_os_error() {
    let program = "\
import byplot as plt


def main() -> None:
    ax = plt.axes()
    for name in [\"missing/plot.pdf\", \"missing/plot.png\"]:
        try:
            ax.savefig(name)
        except OSError:
            print(\"OSError\", name)
        except ValueError:
            print(\"ValueError\")
";
    let (ran, _directory) = run("plotting-pdf-missing", program).unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "OSError missing/plot.pdf\nOSError missing/plot.png\n"
    );
}
