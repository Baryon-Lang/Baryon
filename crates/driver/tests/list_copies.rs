//! Slices, `+` and `*` of lists whose elements own memory (roadmap 1.7.83): an error that shows
//! the copies to write, since Python's shared elements do not exist in Baryon and copying them
//! unasked would hide the cost.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001). The programs the errors show
//! run in `build/list_slices.rs`.

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines.
fn check_one(text: &str) -> String {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", text) {
        return error.to_string();
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// The hint of the only error of a program that prints `expression`, where `stars` is a list of
/// structs, `pairs` of tuples with a text, `gaps` of optional structs and `n` a number.
fn hint(expression: &str) -> String {
    let report = check_one(&format!(
        "\
class Star(Struct):
    flux: f64
    name: str = \"\"


def main():
    n = 2
    stars = [Star(1.0), Star(2.0)]
    pairs = [(1, \"a\")]
    gaps = [Star(1.0), None]
    print(n, len(stars), len(pairs), len(gaps))
    print({expression})
"
    ));
    assert_eq!(
        report.matches("error:").count(),
        1,
        "{expression}: {report}"
    );
    let hint = report.split("= note: ").nth(1).unwrap_or(&report);
    hint.lines().map(str::trim).collect::<Vec<_>>().join(" ")
}

/// Each form names itself and the list's type, and shows its own way to write the copies.
#[test]
fn each_form_shows_the_copies_to_write() {
    let program = "\
class Star(Struct):
    name: str


def main():
    stars = [Star(\"a\"), Star(\"b\")]
    print(stars[1:])
    print(stars + stars)
    print(stars * 2)
    for star in stars[:-1]:
        print(star.name)
    stars += stars
    stars.extend(stars)
    print([[0] * 3] * 2)
";
    assert_eq!(
        check_one(program),
        "\
error: a slice of a `list[Star]` would copy elements that own memory
 --> main.byn:7:11
  |
7 |     print(stars[1:])
  |           ^^^^^^^^^ not copied unasked
  = note: write the copies out: `[stars[i].copy() for i in range(1, len(stars))]`; to copy nothing, loop over the positions

error: `+` of a `list[Star]` would copy elements that own memory
 --> main.byn:8:11
  |
8 |     print(stars + stars)
  |           ^^^^^^^^^^^^^ not copied unasked
  = note: write the copies out: `stars.copy() + stars.copy()`

error: `*` of a `list[Star]` would copy elements that own memory
 --> main.byn:9:11
  |
9 |     print(stars * 2)
  |           ^^^^^^^^^ not copied unasked
  = note: write the copies out: `[value.copy() for _ in range(2) for value in stars]`

error: a slice of a `list[Star]` would copy elements that own memory
  --> main.byn:10:17
   |
10 |     for star in stars[:-1]:
   |                 ^^^^^^^^^^ not copied unasked
   = note: loop over the positions, `for i in range(len(stars) - 1)`, and read `stars[i]`, which copies nothing

error: `+=` of a `list[Star]` would copy elements that own memory
  --> main.byn:12:5
   |
12 |     stars += stars
   |     ^^^^^^^^^^^^^^ not copied unasked
   = note: write the copies out: `stars += stars.copy()`

error: `extend` of a `list[Star]` would copy elements that own memory
  --> main.byn:13:5
   |
13 |     stars.extend(stars)
   |     ^^^^^^^^^^^^^^^^^^^ not copied unasked
   = note: write the copies out: `stars.extend(stars.copy())`

error: `*` of a `list[list[i64]]` would copy elements that own memory
  --> main.byn:14:11
   |
14 |     print([[0] * 3] * 2)
   |           ^^^^^^^^^^^^^ not copied unasked
   = note: make each element anew: `[[0] * 3 for _ in range(2)]`"
    );
}

/// The positions of a slice are written out as `range` counts them, under a name the slice does
/// not use. A slice too long for one line has general advice.
#[test]
fn a_slice_is_written_out_by_its_positions() {
    let copies = |copy: &str, index: &str, positions: &str| {
        format!(
            "write the copies out: `[{copy} for {index} in {positions}]`; to copy nothing, loop \
             over the positions"
        )
    };
    let star = "stars[i].copy()";
    for (slice, positions) in [
        ("stars[:]", "range(len(stars))"),
        ("stars[::2]", "range(0, len(stars), 2)"),
        ("stars[::-1]", "range(len(stars) - 1, -1, -1)"),
        ("stars[-2:n]", "range(len(stars) - 2, n)"),
        ("stars[0:2:n]", "range(0, 2, n)"),
    ] {
        assert_eq!(hint(slice), copies(star, "i", positions), "{slice}");
    }
    let pair = "pairs[i].copy()";
    assert_eq!(hint("pairs[n:]"), copies(pair, "i", "range(n, len(pairs))"));
    assert_eq!(
        hint("[[stars[i:] for i in range(1)] for _ in range(1)]"),
        copies("stars[j].copy()", "j", "range(i, len(stars))")
    );
    assert_eq!(
        hint("gaps[1:]"),
        copies("gaps[i].copy()", "i", "range(1, len(gaps))")
    );
    for slice in ["stars[::n]", "[Star(1.0)][1:]"] {
        assert_eq!(
            hint(slice),
            "loop over the positions, and copy only the elements the new list needs",
            "{slice}"
        );
    }
}

/// Only the side a variable holds needs a copy, and a repeated element is written once.
#[test]
fn a_new_list_gives_its_elements_up() {
    for (expression, written) in [
        (
            "stars + [Star(3.0)]",
            "write the copies out: `stars.copy() + [Star(3.0)]`",
        ),
        (
            "[Star(3.0)] + stars",
            "write the copies out: `[Star(3.0)] + stars.copy()`",
        ),
        (
            "n * [Star(3.0)]",
            "make each element anew: `[Star(3.0) for _ in range(n)]`",
        ),
        (
            "[stars] * n",
            "make each element anew: `[stars.copy() for _ in range(n)]`",
        ),
        (
            "gaps * 2",
            "write the copies out: `[value.copy() for _ in range(2) for value in gaps]`",
        ),
    ] {
        assert_eq!(hint(expression), written, "{expression}");
    }
    let fine = "\
class Star(Struct):
    flux: f64
    name: str = \"\"


def rest[T](values: list[T]) -> list[T]:
    return values[1:]


def main():
    stars = [Star(1.0)] + [Star(2.0)]
    stars += [Star(3.0)]
    stars[0] = Star(4.0)
    print(len(stars), rest([1, 2]), [\"a\"] * 2, [\"a\", \"b\"][1:])
";
    assert_eq!(check_one(fine), "");
}

/// A list that a conditional chooses keeps its parentheses, without which `.copy()` would copy
/// one of the two lists alone.
#[test]
fn a_chosen_list_keeps_its_parentheses() {
    for (expression, written) in [
        (
            "(stars if n > 1 else more) + [Star(3.0)]",
            "write the copies out: `(stars if n > 1 else more).copy() + [Star(3.0)]`",
        ),
        (
            "(stars if n > 1 else more) * n",
            "write the copies out: \
             `[value.copy() for _ in range(n) for value in (stars if n > 1 else more)]`",
        ),
        (
            "[stars if n > 1 else more] * n",
            "make each element anew: `[(stars if n > 1 else more).copy() for _ in range(n)]`",
        ),
    ] {
        let report = check_one(&format!(
            "\
class Star(Struct):
    flux: f64
    name: str = \"\"


def shown(stars: list[Star], more: list[Star], n: int):
    print({expression})
"
        ));
        assert!(report.contains(written), "{expression}: {report}");
    }
}

/// Elements with no copy say why, as `.copy()` does.
#[test]
fn elements_without_a_copy_say_so() {
    let report = check_one("def rest(files: list[File]) -> int:\n    return len(files[1:])\n");
    assert!(
        report.contains("= note: a `File` cannot be copied, so neither can a value that holds one"),
        "{report}"
    );
}

/// A struct whose fields all copy, and which has no `copy` or `__del__` of its own, could name
/// `Copy`, after which its lists are sliced and joined as lists of numbers are. The hint says so,
/// and the program it leads to passes the check. A library's struct cannot be changed.
#[test]
fn a_struct_of_numbers_may_name_copy() {
    let program = |bases: &str, body: &str| {
        format!(
            "\
class Pixel({bases}):
    x: int
    y: int
{body}

def main():
    pixels = [Pixel(1, 2), Pixel(3, 4)]
    print(pixels[1:])
"
        )
    };
    let copies = "write the copies out: `[pixels[i].copy() for i in range(1, len(pixels))]`; to \
                  copy nothing, loop over the positions";
    assert_eq!(
        check_one(&program("Struct", "")),
        format!(
            "\
error: a slice of a `list[Pixel]` would copy elements that are not `Copy`
 --> main.byn:8:11
  |
8 |     print(pixels[1:])
  |           ^^^^^^^^^^ not copied unasked
  = note: {copies}. Or let every copy be made unasked, as a number's is: `class Pixel(Struct, Copy)`"
        )
    );
    assert_eq!(check_one(&program("Struct, Copy", "")), "");
    let own_copy = "
    def copy(self) -> Pixel:
        return Pixel(self.x, 0)
";
    let report = check_one(&program("Struct", own_copy));
    assert!(report.ends_with(&format!("= note: {copies}")), "{report}");
}

/// A `Path` is its text, so a list of them is sliced and joined as a list of texts is.
#[test]
fn a_list_of_paths_is_copied_as_texts_are() {
    let program = "\
from pathlib import Path


def main():
    paths = [Path(\"a\"), Path(\"b\")]
    paths = paths[1:] + paths * 2
    paths.extend(paths[:1])
    print(len(paths))
";
    assert_eq!(check_one(program), "");
}
