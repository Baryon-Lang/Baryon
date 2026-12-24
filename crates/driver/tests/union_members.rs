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
    let mut session = Session::new();
    session
        .add_file("main.byn", format!("{SHAPES}\n\n{main}"))
        .map_err(|error| format!("{error:?}"))?;
    let module = session
        .compile(None, Profile::Debug)
        .map_err(|errors| format!("{errors:?}"))?;
    Ok(module
        .lines()
        .filter(|line| line.starts_with("define ") && line.contains("main.shown"))
        .count())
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

/// The arm left out ends the program with a message that names the fault as the compiler's, not
/// with the text of the `case`.
#[test]
fn an_arm_left_out_says_that_reaching_it_is_a_bug_in_baryon() {
    let mut session = Session::new();
    let main = "def main():\n    print(describe(Circle(1.0)))\n";
    session
        .add_file("main.byn", format!("{SHAPES}\n\n{main}"))
        .unwrap();
    let module = session.compile(None, Profile::Debug).unwrap();
    let message = "this value is of a struct that the compiler found nothing to make, which is a \
                   bug in baryon";
    assert!(module.contains(message), "{module}");
}
