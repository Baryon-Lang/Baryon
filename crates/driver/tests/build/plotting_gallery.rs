//! What fifteen everyday figures showed beside matplotlib's (roadmap 3.15.34): the colors of a
//! histogram and the curve over it, the place of an image beside its colorbar, and the cells of an
//! image in a PNG file of many dots. The numbers are matplotlib 3.11.2's.

use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// Builds and runs `body`, the lines of a `main` that draws, as the package `name`, gives the folder
/// it wrote its files into to `look`, and returns what it printed.
///
/// # Errors
///
/// Fails when the package cannot be written, the program cannot be run, or `look` fails.
fn drawn(name: &str, body: &str, look: impl Fn(&Path) -> io::Result<()>) -> io::Result<String> {
    let program = format!(
        "import byplot as plt\nfrom images import Image\n\n\ndef main() -> Raises[None, OSError | ValueError]:\n{body}"
    );
    let directory = package(name, &[("main.byn", &program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert_eq!(stderr(&ran), "");
    look(&directory)?;
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// `hist` takes its color from the cycle of `plot`, so a curve over it has another, and `bar` and
/// `scatter` go on with one of their own. A color that is given takes none from either.
#[test]
fn a_curve_over_a_histogram_has_its_own_color() {
    let body = r#"    x = Array([1.0, 2.0])
    ax = plt.axes()
    ax.bar(x, x, label="bar")
    ax.hist(x, label="first")
    ax.plot(x, x, label="curve")
    ax.scatter(x, x, label="points")
    ax.hist(x, color="red", label="given")
    ax.hist(x, histtype="step", label="step")
    for one in ax.artists:
        print(one.label, one.color)
"#;
    assert_eq!(
        drawn("plotting-gallery-colors", body, |_| Ok(())).unwrap(),
        "bar #1f77b4\nfirst #1f77b4\ncurve #ff7f0e\npoints #ff7f0e\ngiven #ff0000\nstep #2ca02c\n"
    );
}

/// Axes narrowed to keep the cells of an image square stand beside their colorbar.
#[test]
fn an_image_stands_beside_its_colorbar() {
    let body = "    for k, (rows, columns) in enumerate([(4, 4), (4, 40), (40, 4)]):
        ax = plt.axes()
        ax.imshow(Array.zeros((rows, columns)))
        ax.colorbar()
        ax.savefig(f\"{k}.svg\")
";
    // The left edge and width matplotlib gives the axes, in points: 460.8 times its fractions.
    let expected = [(77.184, 266.112), (57.6, 285.696), (316.685, 26.611)];
    drawn("plotting-gallery-colorbar", body, |folder| {
        for (k, (left, width)) in expected.iter().enumerate() {
            let svg = fs::read_to_string(folder.join(format!("{k}.svg")))?;
            let frame = format!("<rect x=\"{left:.3}\"");
            let wide = format!("width=\"{width:.3}\"");
            let line = svg.lines().find(|line| line.contains(&frame));
            assert!(
                line.is_some_and(|line| line.contains(&wide)),
                "{k}: {frame} {wide}"
            );
        }
        Ok(())
    })
    .unwrap();
}

/// Cells of five pixels are kept sharp in a PNG file, though they are below three at 100 dots an
/// inch, where they are blended.
#[test]
fn an_image_of_many_dots_keeps_its_cells_sharp() {
    let body = "    chess = Array.zeros((60, 60))
    for i in range(60):
        for j in range(60):
            chess[i, j] = float((i + j) % 2)
    for dpi in [100, 200]:
        fig = plt.subplots(1, 1, (2.0, 2.0))
        fig.axes[0].imshow(chess, cmap=\"gray\")
        fig.savefig(\"a.png\", dpi=f64(dpi))
        pixels = Image.open(\"a.png\").to_array(u8)
        side = pixels.shape[0]
        gray = 0
        for i in range(side * 3 // 10, side * 7 // 10):
            for j in range(side * 3 // 10, side * 7 // 10):
                if 0 < int(pixels[i, j, 0]) < 255:
                    gray += 1
        print(dpi, gray > 0)
";
    assert_eq!(
        drawn("plotting-gallery-dots", body, |_| Ok(())).unwrap(),
        "100 True\n200 False\n"
    );
}
