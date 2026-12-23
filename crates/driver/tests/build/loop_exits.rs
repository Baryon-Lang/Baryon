//! Variables first assigned in a `while True:` loop and read after it (roadmap 1.7.81), built and
//! run under Valgrind: numbers, text and lists, with a `break` in a branch, a `try` and a `with`,
//! and a loop inside another. Each value is dropped once, on every path.

use super::wider_counters::prints_cleanly;
use std::io;

/// The program, whose functions each read what the loop left.
const PROGRAM: &str = r#"def pick(limit: int) -> str:
    n = 0
    while True:
        n += 1
        word = f"word {n}"
        if n > limit:
            break
    return word


def nested(limit: int) -> list[int]:
    n = 0
    while True:
        items = [n]
        for i in range(10):
            if i == n:
                break
            items.append(i)
        if n == 3:
            tail = "three"
            break
        elif n > limit:
            tail = "limit " + f"{n}"
            break
        n += 1
    print(tail)
    return items


def caught(words: list[str]) -> int:
    i = 0
    while True:
        try:
            number = int(words[i])
            break
        except ValueError:
            i += 1
            continue
    return number


def structs(limit: int) -> Raises[None, OSError]:
    n = 0
    while True:
        a, b = f"{n}", [f"{n}"]
        with open("/dev/null") as f:
            text = f.read()
            if n >= limit:
                break
        n += 1
    b.append(a + "!")
    print(b, a, text)
    kept = b
    print(kept)


def main() -> Raises[None, OSError]:
    print(pick(3), nested(7), nested(1), caught(["a", "b", "12"]))
    structs(0)
    structs(3)
    for k in range(3):
        while True:
            name = f"{k}!"
            if len(name) > 1:
                break
        print(name)
"#;

/// Every value read after the loop is the last one assigned.
#[test]
fn values_assigned_before_every_break_outlive_the_loop() -> io::Result<()> {
    prints_cleanly(
        "loop-exits",
        PROGRAM,
        "three\n\
         limit 2\n\
         word 4 [3, 0, 1, 2] [2, 0, 1] 12\n\
         ['0', '0!'] 0 \n\
         ['0', '0!']\n\
         ['3', '3!'] 3 \n\
         ['3', '3!']\n\
         0!\n1!\n2!\n",
    )
}

/// The reference page's example prints what it says.
#[test]
fn the_reference_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/types.md");
    let example = page
        .split("```python\n")
        .find(|block| block.starts_with("def first_square_above("))
        .and_then(|block| block.split("```").next())
        .unwrap_or_default();
    prints_cleanly("loop-exits-page", example, "64\n")
}
