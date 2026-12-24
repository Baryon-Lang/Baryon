//! The errors a Python programmer meets in the first hour, because a Baryon value has one owner
//! and keeps one type (roadmap 0.8.36). Each program below is a small one as Python would have
//! it; each note says why, and shows the program's own line corrected.

use driver::Session;

/// The notes of the errors in `text`, in order; none when it checks.
fn notes(text: &str) -> Vec<String> {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", text) {
        return vec![error.to_string()];
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n")
        .lines()
        .filter_map(|line| line.trim_start().strip_prefix("= note: "))
        .map(str::to_owned)
        .collect()
}

/// Asserts that `wrong` gives the one note `note`, and that the program with its line `line`
/// replaced by `right`, the line the note shows, has no error.
fn corrects(wrong: &str, line: &str, right: &str, note: &str) {
    assert_eq!(notes(wrong), [note]);
    assert!(wrong.contains(line), "{line}");
    assert_eq!(notes(&wrong.replace(line, right)), [""; 0], "{right}");
}

/// A list put into another list, and a list that a second name took.
#[test]
fn a_moved_value_shows_the_copy_in_its_own_line() {
    corrects(
        "def main():
    stars = [\"Vega\"]
    nights: list[list[str]] = []
    nights.append(stars)
    print(stars, nights)
",
        "nights.append(stars)",
        "nights.append(stars.copy())",
        "a value has one owner, so once it is moved `stars` no longer holds it; to keep both, move a copy: `nights.append(stars.copy())`",
    );
}

/// A text taken from a list that has no name of its own: the list still owns it.
#[test]
fn a_text_kept_from_a_list_is_copied() {
    corrects(
        "def main():
    line = \"Vega,0.03\"
    first = line.split(\",\")[0]
    print(first)
",
        "[0]",
        "[0].copy()",
        "move a copy instead: `first = line.split(\",\")[0].copy()`",
    );
}

/// A line too long to repeat, or a call spread over lines, shows the copy alone.
#[test]
fn a_long_line_shows_the_copy_alone() {
    let program = "def main():
    stars = [\"Vega\"]
    nights = [
        stars,
        stars,
    ]
    print(nights)
";
    assert_eq!(
        notes(program),
        [
            "a value has one owner, so once it is moved `stars` no longer holds it; to keep both, move a copy: `stars.copy()`"
        ]
    );
}

/// A call cannot leave out an `InOut` argument, so a parameter with a default is offered a copy
/// only.
#[test]
fn a_parameter_with_a_default_is_offered_a_copy() {
    corrects(
        "def add(xs: list[int] = [1]) -> int:
    xs.append(2)
    return len(xs)


def main():
    print(add())
",
        "    xs.append(2)
    return len(xs)",
        "    work = xs.copy()
    work.append(2)
    return len(work)",
        "change a copy: start with `work = xs.copy()`",
    );
}

/// A `dict` has no indices, so a loop that changes it goes over a copy, whatever it reads.
#[test]
fn a_dict_changed_in_its_loop_is_looped_over_as_a_copy() {
    corrects(
        "def main():
    ages = {\"Ada\": 36}
    for name, age in ages.items():
        ages[name] = age + 1
    print(ages)
",
        "for name, age in ages.items():",
        "for name, age in ages.copy().items():",
        "loop over a copy instead: `for name, age in ages.copy().items():`",
    );
}

/// A sum started at `0`, a whole number, and an index divided with `/`.
#[test]
fn whole_numbers_and_floats_say_where_to_change() {
    corrects(
        "def main():
    total = 0
    for x in [1.5, 2.5]:
        total += x
    print(total)
",
        "total = 0\n",
        "total = 0.0\n",
        "`total` started as a whole number; start it as a float: `total = 0.0`",
    );
    corrects(
        "def main():
    xs = [1, 2, 3]
    print(xs[len(xs) / 2])
",
        "len(xs) / 2",
        "len(xs) // 2",
        "`/` always gives a float; `//` divides whole numbers",
    );
}

/// A function with several errors joins them with `|`, where Python's habit is a comma.
#[test]
fn several_errors_are_joined() {
    let program = "def main() -> Raises[None, OSError, ValueError]:
    print(1)
";
    assert_eq!(
        notes(program),
        ["join the error types with `|`: `Raises[f64, SolverError | ValueError]`"]
    );
}

/// A list that every iteration of a parallel loop appends to is told what to use instead.
#[test]
fn a_list_filled_in_a_parallel_loop_becomes_an_array() {
    let program = "def main():
    squares: list[int] = []
    for i in prange(4):
        squares.append(i * i)
    print(squares)
";
    assert_eq!(
        notes(program),
        [
            "several iterations run at once, so none may add to a shared collection; make an array before the loop, `results = Array.zeros(n)`, and let each iteration write its own element, `results[i] = ...`",
            "to keep a value for one iteration, assign a new variable inside the loop",
        ]
    );
}
