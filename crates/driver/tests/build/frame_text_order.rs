//! `sort_values` of texts that begin alike, such as file paths (roadmap 3.13.70), built and run
//! under Valgrind, since the texts are compared eight bytes at a time.

use super::time_columns::run;
use std::io;

/// Tables of texts from a few beginnings, one of which is the start of another, with endings of up
/// to eleven bytes, among them zero bytes and letters of two bytes. Each is sorted by `sort_values`
/// and by `sorted`, which compares the texts, and then a few texts of 5,000 bytes that differ at
/// their ends, equal ones, and one that holds all of another.
const PROGRAM: &str = r#"
from random import Random


def check(texts: list[str]):
    df = DataFrame({"path": texts.copy(), "row": [row for row in range(len(texts))]})
    ordered = df.sort_values("path")
    expected = sorted(texts)
    for at in range(len(texts)):
        assert ordered.path[at] == expected[at], "order"
        assert texts[ordered.row[at]] == expected[at], "row"
        if at > 0 and expected[at] == expected[at - 1]:
            assert ordered.row[at - 1] < ordered.row[at], "stable"


def main():
    random = Random(3)
    stems = ["", "a", "aaaaaaaa", "aaaaaaaaaaaaaaaaaaab", "https://example.org/data/", "ab" * 30]
    for turn in range(300):
        texts: list[str] = []
        for row in range(random.randrange(1, 60)):
            text = stems[random.randrange(6)].copy()
            for letter in range(random.randrange(0, 12)):
                text += "ab\0é"[random.randrange(4)] if random.randrange(3) == 0 else "a"
            texts.append(text)
        check(texts)
    long = "x" * 5000
    texts = [long + str(row * 7 % 20) for row in range(40)]
    check(texts + ["y" + long, long + "", "", long + "é"])
    check([long + "" for row in range(3)])
    check(["/data/field2/b.fits", "/data/field1/b.fits", "/data/field1/a.fits", "/data/"])
    print("done")
"#;

/// Texts that begin alike come in the order of Python's `<`, equal ones in the order of the rows.
#[test]
fn texts_that_begin_alike_sort_in_order() -> io::Result<()> {
    assert_eq!(run("frame-text-order", PROGRAM, &[], &[])?.0, "done\n");
    Ok(())
}
