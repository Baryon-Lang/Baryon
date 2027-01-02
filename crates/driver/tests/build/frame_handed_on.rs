//! Frames whose columns move on, or are freed early, where nothing reads the old frame again
//! (roadmap 3.13.48), built and run under Valgrind: the values are those of the copies, a frame that
//! is read again keeps its columns, and every column is freed once.

use super::time_columns::run;
use std::io;

/// Fills, rounds, sorts and chooses rows of frames that are replaced, read again, read in the next
/// pass of a loop, lent, moved into a function and left by an error, with columns of numbers,
/// text and times and missing values.
const PROGRAM: &str = r#"
from math import nan

from astrobaryon import units as u
from astrobaryon.time import Time


class Shot(Struct):
    flux: f64
    kind: int
    name: str
    gain: f64 | None
    note: str | None
    when: Time


def shots(n: int) -> Raises[DataFrame[Shot], ValueError]:
    start = Time("2024-01-01", scale="utc")
    rows: list[Shot] = []
    for i in range(n):
        gain: f64 | None = None if i % 3 == 0 else f64(i) + 0.25
        note: str | None = None if i % 2 == 0 else f"note {i}"
        flux = nan if i % 4 == 1 else f64(i) * 1.26
        rows.append(Shot(flux, i % 2, f"shot {i}", gain, note, start + f64(i) * u.day))
    return DataFrame(rows)


def bright(shots: Owned[DataFrame[Shot]]) -> DataFrame[Shot]:
    return shots[shots.flux > 2.0]


def checked(shots: DataFrame[Shot], most: int) -> Raises[int, ValueError]:
    if len(shots) > most:
        raise ValueError(f"{len(shots)} shots")
    return len(shots)


def main() -> Raises[None, ValueError]:
    df = shots(7)
    kept = df.fillna({"flux": 0.0})  # `df` is read again
    print(kept.flux, df.flux, df.name[6])
    df = df.round(1)  # text, times and whole numbers move on
    df = df.sort_values("kind").reset_index(drop=True)
    for turn in range(3):
        df = df.head(7 - turn) if turn != 1 else df[df.kind < 2]
        again = df.copy()  # read in the next pass as well
        again.kind[0] = turn
        print(turn, len(again), again.kind[0], df.kind[0])
    try:
        small = df[df.kind == 0]
        print(checked(small, 9), checked(df, 2), small.name)
    except ValueError as error:
        print(error, df.when[0].isot)
    filled = df.fillna({"gain": 9.0, "note": "-"})
    print(filled[["name", "gain", "note", "when"]].tail(2))
    first, second = bright(shots(5)), shots(9).tail(3)
    print(len(first if len(first) > len(second) else second))
    print(first.name)
    print(second.dropna())

    # A column of one value with each NaN in a block of its own.
    level = Array.fill((200000,), 1.5)
    level[70000] = nan
    level[199999] = nan
    table = DataFrame({"level": level, "row": Array.arange(200000)}).fillna(0.5)
    print(table.level.sum(), table.level[70000], table.level[199999])
    grid = Array([[1.0, 2.0], [3.0, 4.0]])
    turned = grid.T.copy()
    own = turned.copy()
    own[0, 1] = 9.0
    print(own, grid)
"#;

/// What the program printed when every column was copied.
const PRINTED: &str = "\
[0.   0.   2.52 3.78 5.04 0.   7.56] [0.    nan 2.52 3.78 5.04  nan 7.56] shot 6
0 7 0 0
1 7 1 0
2 5 2 0
5 shots 2024-01-01T00:00:00.000
     name  gain    note                    when
0  shot 6   9.0       - 2024-01-07 00:00:00.000
1  shot 1   1.2  note 1 2024-01-02 00:00:00.000
3
['shot 2' 'shot 3' 'shot 4']
   flux  kind    name  gain    note                    when
0  8.82     1  shot 7  7.25  note 7 2024-01-08 00:00:00.000
299998.0 0.5 0.5
[[1. 9.]
 [2. 4.]] [[1. 2.]
 [3. 4.]]
";

#[test]
fn columns_move_on_where_the_old_frame_is_not_read_again() -> io::Result<()> {
    let (printed, _) = run("frame-handed-on", PROGRAM, &[], &[])?;
    assert_eq!(printed, PRINTED);
    Ok(())
}
