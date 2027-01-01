//! Boxes and whiskers (roadmap 3.15.37, decision 0046), built and run: `boxplot` draws what
//! matplotlib 3.11.2 draws for the same data.

use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::{Command, Output};

/// Builds and runs the `main` whose lines are `body`, as the package `name`.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
fn run(name: &str, body: &str) -> io::Result<Output> {
    let program = format!(
        "import byplot as plt\nfrom math import inf, nan\n\n\n\
         def main() -> Raises[None, OSError | ValueError]:\n{body}"
    );
    let directory = package(name, &[("main.byn", &program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    Command::new(&executable).current_dir(&directory).output()
}

/// The box, its whiskers, caps and median stand where `matplotlib.cbook.boxplot_stats` has them,
/// and the elements beyond the whiskers are marked, those below first.
#[test]
fn a_box_has_matplotlibs_quartiles_and_whiskers() {
    let body = r#"    ax = plt.axes()
    ax.boxplot([[7.0, 1.0, 2.0, 2.5, 3.0, 3.5, 4.0, -5.0, 20.0]])
    for one in ax.artists:
        print(one.x, one.y, one.color, one.linewidth)
"#;
    let ran = run("plotting-box", body).unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "\
[0.925 1.075 1.075 0.925 0.925] [2. 2. 4. 4. 2.] #000000 1.0
[1. 1.] [2. 1.] #000000 1.0
[0.9625 1.0375] [1. 1.] #000000 1.0
[1. 1.] [4. 7.] #000000 1.0
[0.9625 1.0375] [7. 7.] #000000 1.0
[0.925 1.075] [3. 3.] #ff7f0e 1.0
[1. 1.] [-5. 20.] none 1.0
[0.5 1.5] [3. 3.] none 0.0
"
    );
}

/// Every form of the data gives the same boxes, lying boxes have x and y exchanged, a second call
/// stands its boxes beside the first one's, and a sample that is empty or has a NaN has a name and
/// no box.
#[test]
fn boxes_take_lists_arrays_and_columns() {
    let body = r#"    a = Array([1.0, 2.0, 3.0, 10.0])
    b = Array([2.0, 5.0, 6.0, 7.0])
    table = Array.zeros((4, 2))
    table[:, 0] = a
    table[:, 1] = b
    drawn: list[str] = []
    for form in range(4):
        ax = plt.axes()
        if form == 0:
            ax.boxplot([a.copy(), b.copy()], True)
        elif form == 1:
            ax.boxplot(table, notch=True)
        elif form == 2:
            ax.boxplot([[1.0, 2.0, 3.0, 10.0], [2.0, 5.0, 6.0, 7.0]], notch=True)
        else:
            ax.boxplot(a, True, positions=[1])
            ax.boxplot(b, True, positions=[2], widths=0.5)
        ax.savefig("a.svg")
        with open("a.svg") as file:
            drawn.append(file.read())
    print(drawn[0] == drawn[1], drawn[0] == drawn[2], len(drawn[3]) == len(drawn[0]))
    ax = plt.axes()
    ax.boxplot([[1.0, 2.0, 3.0, 10.0], [], [1.0, nan]], orientation="horizontal", sym="")
    ax.boxplot([[1.0, 2.0]], orientation="horizontal", positions=[4.5], tick_labels=["last"])
    print(ax.artists[0].x, ax.artists[0].y)
    ax.savefig("b.svg")
    with open("b.svg") as file:
        text = file.read()
        print([name.copy() for name in ["1", "2", "3", "last"] if f">{name}</text>" in text])
"#;
    let ran = run("plotting-box-forms", body).unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "\
True True True
[1.75 1.75 4.75 4.75 1.75] [0.85 1.15 1.15 0.85 0.85]
['1', '2', '3', 'last']
"
    );
}

/// `whis` moves the whiskers, `patch_artist` fills, `showmeans`, `showcaps`, `showfliers` and `sym`
/// say what is drawn, and a legend names the boxes once.
#[test]
fn the_parts_of_a_box_can_be_chosen() {
    let body = r##"    x = Array([1.0, 2.0, 3.0, 10.0])
    ax = plt.axes()
    ax.boxplot(x, whis=inf, showcaps=False, showmeans=True)
    print(len(ax.artists), ax.artists[2].y, ax.artists[4].y, ax.artists[4].marker)
    ax = plt.axes()
    ax.boxplot(x, whis=0.1, sym="rs", patch_artist=True, label="all")
    print(len(ax.artists), ax.artists[0].color, ax.artists[0].label, ax.artists[6].label == "")
    print(ax.artists[7].y, ax.artists[7].marker, ax.artists[7].color)
    ax = plt.axes()
    ax.boxplot(x, showfliers=False, label="one")
    print(len(ax.artists), ax.artists[5].label)
"##;
    let ran = run("plotting-box-parts", body).unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "\
6 [ 4.75 10.  ] [4.] ^
9 #1f77b4 all True
[ 1. 10.] s #ff0000
7 one
"
    );
}

/// What matplotlib raises `ValueError` for stops the program with words that say what is wrong.
#[test]
fn wrong_boxes_are_named() {
    let cases = [
        (
            "ax.boxplot([[1.0]], orientation=\"up\")",
            "'up' is not an orientation: use 'vertical' or 'horizontal'",
        ),
        (
            "ax.boxplot([[1.0], [2.0]], positions=[1])",
            "boxplot needs as many positions as boxes: 2, not 1",
        ),
        (
            "ax.boxplot([[1.0]], tick_labels=[\"a\", \"b\"])",
            "boxplot needs as many tick_labels as boxes: 1, not 2",
        ),
    ];
    for (k, (line, message)) in cases.iter().enumerate() {
        let body = format!("    ax = plt.axes()\n    {line}\n");
        let ran = run(&format!("plotting-box-faults-{k}"), &body).unwrap();
        let report = panic_report(&ran);
        assert!(report.contains(message), "{report}");
    }
}
