//! The characters a loop over a text gives, kept without `.copy()` (roadmap 1.7.120): each is a
//! new `str`, whatever keeps it, and the text is left as it was.

use super::class_aliases::valgrind;
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// Characters of a loop, a comprehension, `enumerate`, `zip` and `reversed` kept in a list, a
/// `dict`, a `set`, a tuple, a variable from outside the loop and a result.
const KEEPERS: &str = r#"
def digits(text: str) -> list[str]:
    found: list[str] = []
    for c in text:
        if c.isdigit():
            found.append(c)
    return found


def first(text: str) -> str:
    for c in text:
        if c != " ":
            return c
    return ""


def main():
    text = "a1 b22 é9"
    print(digits(text), first("  xyz") + first(text), "".join([c for c in text if c.isalpha()]))
    seen: dict[str, int] = {}
    for c in text:
        seen[c] = seen.get(c, 0) + 1
    print(seen, sorted({c: 1 for c in text}))
    pairs: list[tuple[str, int]] = []
    for i, c in enumerate(text):
        pairs.append((c, i))
    print(pairs, [c for c in reversed(text)], [(a, b) for a, b in zip(text, "wxyz")])
    last = ""
    for c in text + "!":
        last = c
    print(last)
    kept = ""
    for c in "aeiou":
        last += c
        kept = c
    print(last, kept)
    rows = [[c for c in row] for row in ["ab", "cd"]]
    print(rows)
    c = "long enough to be on the heap, surely"
    names = [c]
    for c in text:
        names.append(c.upper())
        d = c
        names.append(d)
    print(names)
    c = "again and again and again"
    names.append(c)
    print(names[-1])
    letters: set[str] = set()
    for c in text:
        letters.add(c)
    print(sorted(letters), sorted({c for c in text}) == sorted(letters))
"#;

/// What Python prints for `KEEPERS`, written as a Python program.
const KEPT: &str = r"['1', '2', '2', '9'] xa abé
{'a': 1, '1': 1, ' ': 2, 'b': 1, '2': 2, 'é': 1, '9': 1} [' ', '1', '2', '9', 'a', 'b', 'é']
[('a', 0), ('1', 1), (' ', 2), ('b', 3), ('2', 4), ('2', 5), (' ', 6), ('é', 7), ('9', 8)] ['9', 'é', ' ', '2', '2', 'b', ' ', '1', 'a'] [('a', 'w'), ('1', 'x'), (' ', 'y'), ('b', 'z')]
!
!aeiou u
[['a', 'b'], ['c', 'd']]
['long enough to be on the heap, surely', 'A', 'a', '1', '1', ' ', ' ', 'B', 'b', '2', '2', '2', '2', ' ', ' ', 'É', 'é', '9', '9']
again and again and again
[' ', '1', '2', '9', 'a', 'b', 'é'] True
";

/// It runs under Valgrind where there is one, since a character kept without a copy of its own
/// would be freed twice.
#[test]
fn a_character_of_a_loop_is_kept_without_a_copy() -> io::Result<()> {
    let directory = package("text-letters", &[("main.byn", KEEPERS)])?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = match valgrind() {
        Some(mut valgrind) => valgrind.arg(&program).output()?,
        None => Command::new(&program).output()?,
    };
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), KEPT);
    Ok(())
}
