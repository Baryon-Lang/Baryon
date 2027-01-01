//! What the call being written shows, for each kind of thing a program calls.

use super::*;

/// What the call at the end of `before` shows: each signature, with the parameter that comes
/// next in `<` and `>`. `after` is the rest of the program.
fn help(before: &str, after: &str) -> Vec<String> {
    let mut session = Session::new();
    let file = session
        .add_file("main.byn", format!("{before}{after}"))
        .unwrap();
    let offset = u32::try_from(before.len()).unwrap();
    let signatures = session.signatures(file, offset);
    let marked = signatures.iter().map(|signature| {
        let mut label = signature.label.clone();
        if let Some(active) = signature.active {
            let place = signature.parameters[active].clone();
            label.insert(place.end, '>');
            label.insert(place.start, '<');
        }
        label
    });
    marked.collect()
}

/// The program around the calls of the tests below.
const CALLED: &str = "class Body(Struct):
    mass: f64
    name: str = \"\"

    def push(self, force: f64, time: f64) -> None:
        print(force * time / self.mass)


class Reading(Struct):
    value: f64

    def __init__(self, text: str, scale: f64 = 1.0) -> Raises[None, ValueError]:
        self.value = float(text) * scale


@overload
def size(x: f64) -> f64:
    return x


@overload
def size(x: Array[f64, 1], axis: i64) -> f64:
    return x.sum()


def main() -> None:
    body = Body(1.0)
    ";

#[test]
fn a_call_shows_its_signature_while_it_is_written() {
    // With the closing parenthesis and without, and with lines after it.
    for after in [
        ")\n",
        "\n",
        "\n    print(body.mass)\n\n\ndef last() -> None:\n    pass\n",
    ] {
        let shown = help(&format!("{CALLED}body.push(1.0, "), after);
        assert_eq!(
            shown,
            ["def push(force: f64, <time: f64>) -> None"],
            "{after}"
        );
    }
}

#[test]
fn a_class_shows_what_makes_one_of_it() {
    assert_eq!(
        help(&format!("{CALLED}other = Body("), ")\n"),
        ["Body(<mass: f64>, name: str = ...)"]
    );
    assert_eq!(
        help(&format!("{CALLED}other = Reading(scale="), ")\n"),
        ["Reading(text: str, <scale: f64 = ...>)"]
    );
}

#[test]
fn overloads_that_take_the_argument_come_first() {
    let first = "def size(<x: f64>) -> f64";
    let second = "def size(<x: Array[f64, 1]>, axis: i64) -> f64";
    assert_eq!(help(&format!("{CALLED}size("), ")\n"), [first, second]);
    assert_eq!(
        help(&format!("{CALLED}size(a, "), ")\n"),
        [
            "def size(x: Array[f64, 1], <axis: i64>) -> f64",
            "def size(x: f64) -> f64"
        ]
    );
}

#[test]
fn a_call_of_the_library_shows_its_signature_and_a_built_in_name_nothing() {
    let imported = "from stats import median\n\n\ndef main() -> None:\n    median(";
    assert_eq!(
        help(imported, ")\n")[..2],
        [
            "def median(<a: Array[f64, 1]>) -> f64",
            "def median(<a: Array[f64, 2]>) -> f64"
        ]
    );
    let module = "import math\n\n\ndef main() -> None:\n    math.sqrt(";
    assert_eq!(help(module, ")\n"), Vec::<String>::new());
    let element = "def main() -> None:\n    a = Array([1.0])\n    a.sum(";
    assert_eq!(help(element, ")\n"), Vec::<String>::new());
    assert_eq!(
        help(&format!("{CALLED}print("), ")\n"),
        Vec::<String>::new()
    );
}
