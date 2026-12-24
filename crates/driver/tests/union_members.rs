//! A `match` on a union, and a method called on one, are compiled only for the members a program
//! can hold: an arm for a struct that nothing makes never runs (roadmap 4.2.19.3).

use driver::{Profile, Session};

/// Two shapes, and a function with a `match` on either that calls a generic function in each
/// arm, which is compiled only where it is called.
const SHAPES: &str = "
class Circle(Struct):
    radius: f64

    def area(self) -> f64:
        return 3.0 * self.radius * self.radius


class Square(Struct):
    side: f64

    def area(self) -> f64:
        return self.side * self.side


def shown[T](x: f64, kind: T) -> f64:
    print(kind)
    return x


def describe(shape: Circle | Square) -> f64:
    match shape:
        case Circle() as circle:
            return shown(circle.radius, 1)
        case Square() as square:
            return shown(square.side, \"square\")
";

/// How many instances of `shown` are in the module of [`SHAPES`] followed by `main`: one for
/// each arm of the `match` that is compiled.
fn arms(main: &str) -> Result<usize, String> {
    let module = compiled(main)?;
    Ok(module
        .lines()
        .filter(|line| line.starts_with("define ") && line.contains("main.shown"))
        .count())
}

/// The module of [`SHAPES`] followed by `main`, as text.
fn compiled(main: &str) -> Result<String, String> {
    let mut session = Session::new();
    session
        .add_file("main.byn", format!("{SHAPES}\n\n{main}"))
        .map_err(|error| format!("{error:?}"))?;
    session
        .compile(None, Profile::Debug)
        .map_err(|errors| format!("{errors:?}"))
}

/// The arm for a struct that the program never makes is left out, with the functions only that
/// arm calls.
#[test]
fn an_arm_for_a_struct_never_made_is_left_out() {
    assert_eq!(
        arms("def main():\n    print(describe(Circle(1.0)))\n"),
        Ok(1)
    );
    assert_eq!(
        arms("def main():\n    print(describe(Square(1.0)))\n"),
        Ok(1)
    );
}

/// An arm that was left out panics with a message that asks for a report, should the compiler have
/// missed a way to make its struct; a `match` with every arm has no such message.
#[test]
fn an_arm_left_out_asks_for_a_report() {
    let message = "this `match` met a struct the compiler left out; please report this as a bug in \
                   Baryon";
    let one = compiled("def main():\n    print(describe(Circle(1.0)))\n");
    assert_eq!(one.map(|module| module.contains(message)), Ok(true));
    let main = "def main():\n    print(describe(Circle(1.0)) + describe(Square(1.0)))\n";
    let both = compiled(main);
    assert_eq!(both.map(|module| module.contains(message)), Ok(false));
}

/// Making the struct anywhere brings its arm back, in a function never called too: every
/// function of the program itself is compiled.
#[test]
fn an_arm_for_a_struct_made_anywhere_is_kept() {
    let main = "def main():\n    print(describe(Circle(1.0)))\n";
    let other = "def other() -> Square:\n    return Square(2.0)\n";
    assert_eq!(arms(&format!("{main}\n\n{other}")), Ok(2));
}

/// A struct made only in an arm that is itself brought back by another struct counts: the arms
/// are found again until nothing changes.
#[test]
fn an_arm_opened_by_another_arm_is_kept() {
    let main = "
class Start(Struct):
    n: i64


class Middle(Struct):
    n: i64


def step[T](x: Start | Middle | Square, unused: T) -> f64:
    match x:
        case Square():
            return describe(Square(1.0))
        case Middle():
            return step(Square(3.0), unused)
        case Start() as start:
            return step(Middle(start.n), unused)


def main():
    print(step(Start(1), 1.0))
";
    // The arm for a `Square`; no `Circle` is made.
    assert_eq!(arms(main), Ok(1));
}

/// The code that draws a second axis of a plot is compiled only into a program that attaches one
/// with `twinx` or `twiny` (decision 0046): any other plot does not pay for it.
#[test]
fn a_plot_without_a_second_axis_leaves_its_drawing_out() -> Result<(), String> {
    let plain = "import byplot as plt\n\n\ndef main() -> Raises[None, OSError | ValueError]:\n    \
                 ax = plt.axes()\n    ax.savefig(\"plot.svg\")\n";
    let second = plain.replace("    ax.savefig", "    ax.twiny(plt.axes())\n    ax.savefig");
    let drawing = ["_joint_range", "_draw_top", "_draw_right", "_twin_view"];
    for (program, compiled) in [(plain, false), (second.as_str(), true)] {
        let mut session = Session::new();
        session
            .add_file("main.byn", program)
            .map_err(|error| format!("{error:?}"))?;
        let module = session
            .compile(None, Profile::Debug)
            .map_err(|errors| format!("{errors:?}"))?;
        for name in drawing {
            assert_eq!(module.contains(name), compiled, "{name}");
        }
    }
    Ok(())
}
