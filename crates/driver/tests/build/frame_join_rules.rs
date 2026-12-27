//! `validate=` of `merge` (roadmap 3.13.74): a key that repeats where the program says that none does
//! is a `ValueError` with pandas 3.1.2's words.

use super::time_columns::run;
use std::io;

/// Each rule with every join, on a key of whole numbers, of text, of floats with NaN, which equals
/// itself here, and of two columns, and on empty frames.
const PROGRAM: &str = r#"
from math import nan


class Trade(Struct):
    id: int
    code: str
    x: float
    size: int


class Lot(Struct):
    id: int
    code: str
    x: float
    lot: int


def tried(a: DataFrame[Trade], b: DataFrame[Lot]) -> None:
    """Prints the rows of each rule on keys of numbers, or what is wrong with them."""
    try:
        print(len(a.merge(b, on="id", validate="m:m")), end=" ")
        print(len(a.merge(b, on="id", how="left", validate="1:m")), end=" ")
        print(len(a.merge(b, on="id", how="outer", validate="many_to_one")), end=" ")
        print(len(a.merge(b, on="id", validate="one_to_one")))
    except ValueError as error:
        print(error.message)


def keyed(a: DataFrame[Trade], b: DataFrame[Lot]) -> Raises[int, ValueError]:
    """How many rows a one-to-one join on a text gives."""
    joined = a.merge(b, on="code", validate="1:1")
    return len(joined)


def main() -> None:
    a = DataFrame([Trade(7, "a", 1.0, 1), Trade(3, "b", nan, 2), Trade(5, "b", nan, 3)])
    b = DataFrame([Lot(3, "a", nan, 1), Lot(8, "b", 1.0, 2), Lot(5, "c", 2.0, 3)])
    twice = concat([a, a[1:2]])
    again = concat([b, b[:1]])
    tried(a, b)
    tried(twice, b)
    tried(a, again)
    tried(a[:0], b[:0])
    for rows in [3, 2, 1]:
        try:
            print(keyed(a[:rows], b), keyed(a[:rows], again))
        except ValueError as error:
            print(error.message)
    try:
        print(keyed(a, again))
    except ValueError as error:
        print(error.message)
    try:
        print(len(b.merge(a, on="x", validate="1:m")), len(a.merge(b, on="x", validate="1:m")))
    except ValueError as error:
        print(error.message)
    try:
        print(len(a.merge(b, left_on=["id", "code"], right_on=["id", "code"], validate="1:1")))
        print(len(twice.merge(b, on=["id", "code"], how="left_anti", validate="1:m")))
    except ValueError as error:
        print(error.message)
"#;

/// What [`PROGRAM`] prints: the number of rows that pandas gives, or its error's first line.
const PRINTED: &str = "2 3 4 2
3 Merge keys are not unique in left dataset; not a one-to-many merge
3 4 Merge keys are not unique in right dataset; not a many-to-one merge
0 0 0 0
Merge keys are not unique in left dataset; not a one-to-one merge
Merge keys are not unique in right dataset; not a one-to-one merge
Merge keys are not unique in right dataset; not a one-to-one merge
Merge keys are not unique in either left or right dataset; not a one-to-one merge
Merge keys are not unique in left dataset; not a one-to-many merge
0
Merge keys are not unique in left dataset; not a one-to-many merge
";

/// A join goes on when its keys follow the rule, and the error names the frame where they do not.
#[test]
fn a_join_refuses_keys_that_repeat_against_its_rule() -> io::Result<()> {
    let (printed, _) = run("frame-join-rules", PROGRAM, &[], &[])?;
    assert_eq!(printed, PRINTED);
    Ok(())
}
