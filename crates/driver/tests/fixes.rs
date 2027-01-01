//! The fixes an editor offers: what each is called, the program it leaves, and that the program
//! has no error any more (roadmap 1.16.5).

use diagnostics::Diagnostic;
use driver::Session;

/// The diagnostics of the program `text`.
fn check(text: &str) -> Vec<Diagnostic> {
    let mut session = Session::new();
    assert!(session.add_file("main.byn", text).is_ok());
    session.check()
}

/// Makes the fix of the first diagnostic of `text` that has one. Returns the fix's title and the
/// program it leaves, or `None` when no diagnostic has a fix.
fn fixed(text: &str) -> Option<(String, String)> {
    let problems = check(text);
    let fix = problems.iter().find_map(Diagnostic::fix)?;
    let mut program = text.to_owned();
    for edit in fix.edits().iter().rev() {
        let place = edit.span().start() as usize..edit.span().end() as usize;
        program.replace_range(place, edit.text());
    }
    Some((fix.title().to_owned(), program))
}

/// Asserts that the editor offers `title` for the program `before`, that it leaves the program
/// `after`, and that `after` has no error.
#[track_caller]
fn assert_fix(before: &str, title: &str, after: &str) {
    let offered = Some((title.to_owned(), after.to_owned()));
    assert_eq!(fixed(before), offered);
    let left = check(after);
    assert!(left.is_empty(), "the fixed program has errors: {left:#?}");
}

#[test]
fn a_value_read_after_its_move_is_copied_where_it_moved() {
    assert_fix(
        "def main() -> None:\n    a = [1, 2]\n    b = a  # both lists\n    print(a, b)\n",
        "Write `b = a.copy()`",
        "def main() -> None:\n    a = [1, 2]\n    b = a.copy()  # both lists\n    print(a, b)\n",
    );
}

#[test]
fn an_element_and_a_borrowed_parameter_are_copied() {
    assert_fix(
        "def first(names: list[str]) -> str:\n    return names[0]\n\n\ndef main() -> None:\n    \
         print(first([\"a\"]))\n",
        "Write `return names[0].copy()`",
        "def first(names: list[str]) -> str:\n    return names[0].copy()\n\n\ndef main() -> None:\n    \
         print(first([\"a\"]))\n",
    );
    assert_fix(
        "def keep(names: list[str]) -> list[str]:\n    return names\n\n\ndef main() -> None:\n    \
         print(keep([\"a\"]))\n",
        "Write `return names.copy()`",
        "def keep(names: list[str]) -> list[str]:\n    return names.copy()\n\n\ndef main() -> None:\n    \
         print(keep([\"a\"]))\n",
    );
}

#[test]
fn a_loop_that_changes_its_list_goes_over_a_copy() {
    assert_fix(
        "def main() -> None:\n    values = [1, 2, 3]\n    for value in values:\n        \
         if value == 2:\n            values.remove(value)\n    print(values)\n",
        "Write `for value in values.copy():`",
        "def main() -> None:\n    values = [1, 2, 3]\n    for value in values.copy():\n        \
         if value == 2:\n            values.remove(value)\n    print(values)\n",
    );
}

#[test]
fn an_element_kept_from_a_loop_is_copied() {
    assert_fix(
        "def main() -> None:\n    kept: list[str] = []\n    for word in [\"a\", \"b\"]:\n        \
         kept.append(word)\n    print(kept)\n",
        "Write `kept.append(word.copy())`",
        "def main() -> None:\n    kept: list[str] = []\n    for word in [\"a\", \"b\"]:\n        \
         kept.append(word.copy())\n    print(kept)\n",
    );
}

#[test]
fn an_error_passes_on_through_raises() {
    // The type stays as it is written.
    assert_fix(
        "def read(text: str) -> float:\n    return float(text)\n\n\ndef main() -> None:\n    \
         try:\n        print(read(\"1\"))\n    except ValueError:\n        pass\n",
        "Declare `-> Raises[float, ValueError]`",
        "def read(text: str) -> Raises[float, ValueError]:\n    return float(text)\n\n\n\
         def main() -> None:\n    try:\n        print(read(\"1\"))\n    except ValueError:\n        pass\n",
    );
    // A second error joins the first.
    assert_fix(
        "def main() -> Raises[None, ValueError]:\n    print(int(\"1\"), open(\"a\").read())\n",
        "Declare `-> Raises[None, ValueError | OSError]`",
        "def main() -> Raises[None, ValueError | OSError]:\n    print(int(\"1\"), open(\"a\").read())\n",
    );
}

#[test]
fn a_class_that_raises_when_made_says_so() {
    assert_fix(
        "class Reading(Struct):\n    value: int\n\n    def __init__(self, text: str):\n        \
         self.value = int(text)\n\n\ndef main() -> Raises[None, ValueError]:\n    \
         print(Reading(\"1\").value)\n",
        "Declare `-> Raises[None, ValueError]`",
        "class Reading(Struct):\n    value: int\n\n    def __init__(self, text: str) -> Raises[None, ValueError]:\n        \
         self.value = int(text)\n\n\ndef main() -> Raises[None, ValueError]:\n    \
         print(Reading(\"1\").value)\n",
    );
}

#[test]
fn a_missing_import_is_added_after_the_documentation() {
    assert_fix(
        "\"\"\"Roots.\"\"\"\n\n\ndef main() -> None:\n    print(sqrt(2.0))\n",
        "Add `from math import sqrt`",
        "\"\"\"Roots.\"\"\"\n\nfrom math import sqrt\n\n\ndef main() -> None:\n    print(sqrt(2.0))\n",
    );
    assert_fix(
        "import sys\n\n\ndef main() -> None:\n    print(stats.median(Array([1.0])), len(sys.argv))\n",
        "Add `import stats`",
        "import stats\nimport sys\n\n\ndef main() -> None:\n    print(stats.median(Array([1.0])), len(sys.argv))\n",
    );
}

#[test]
fn a_name_of_numpy_is_written_as_it_is_here() {
    assert_fix(
        "def main() -> None:\n    print(np.sqrt(2.0))\n",
        "Add `from math import sqrt` and write `sqrt` for `np.sqrt`",
        "from math import sqrt\n\n\ndef main() -> None:\n    print(sqrt(2.0))\n",
    );
    assert_fix(
        "def main() -> None:\n    print(np.float32(2.0))\n",
        "Write `f32` for `np.float32`",
        "def main() -> None:\n    print(f32(2.0))\n",
    );
}

#[test]
fn equality_takes_the_place_of_identity() {
    assert_fix(
        "def main() -> None:\n    n = 2\n    print(n is not 3)\n",
        "Write `!=`",
        "def main() -> None:\n    n = 2\n    print(n != 3)\n",
    );
}

#[test]
fn a_typeset_character_becomes_the_keyboards() {
    assert_fix(
        "def main() -> None:\n    print(3 \u{2212} 1)\n",
        "Write `-`",
        "def main() -> None:\n    print(3 - 1)\n",
    );
}

/// Advice with something left to choose stays a note: a conditional copy needs an annotated
/// target, an `import` of a name its uses too, and a copy inside a lambda would still be made while
/// the call changes the value.
#[test]
fn advice_that_leaves_something_open_is_not_offered() {
    for program in [
        "def main() -> None:\n    a: str | None = \"x\"\n    b = a\n    print(a, b)\n",
        "from math import sqtr\n\n\ndef main() -> None:\n    print(sqtr(2.0))\n",
        "def main() -> None:\n    raise\n",
        "def main() -> None:\n    xs = [2, 1]\n    xs.sort(key=lambda x: xs[x - 1])\n",
    ] {
        assert_eq!(fixed(program), None, "{program}");
    }
}
