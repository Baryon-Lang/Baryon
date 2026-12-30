//! Tables of many rows, whose cells `Table.write` and `to_csv` turn into text on every core.

use super::examples::prints;
use std::io;

/// A frame of 5,000 rows is written as its first 2,000 are, which one core writes, and the rest
/// after them, in ECSV, `VOTable` and CSV: numbers, NaN, missing values, and texts that need
/// quotes or an escape. A character that a `VOTable` cannot hold is named with its column,
/// the first of two.
#[test]
fn many_rows_are_written_as_few_are() -> io::Result<()> {
    let program = r##"
from astrobaryon import units as u
from astrobaryon.table import Table


class Star(Struct):
    """A row of a table."""

    id: i64
    seen: bool
    name: str
    ra: Quantity[u.deg]
    flux: f64
    note: str | None
    size: i64 | None


def stars(first: int, last: int, odd: list[int]) -> Raises[DataFrame[Star], ValueError]:
    """The rows `first` up to `last`; those of `odd` have names no VOTable can hold."""
    kinds = ["Vega", "alpha Cen", "a \"b\" c", "x < y & z", "#1", "a,b", "", " end "]
    rows: list[Star] = []
    for k in range(first, last):
        name = f"{kinds[k % 8]}{k // 8}" if k % 8 != 6 else ""
        if k in odd:
            name = chr(1 + odd.index(k))
        rows.append(Star(
            i64(k) * 7919, k % 3 == 0, name, (f64(k * 7919 % 1000003) / 2777.8) * u.deg,
            float("nan") if k % 11 == 0 else f64(k) * 1e-7 / 3.0,
            None if k % 5 == 0 else kinds[k % 8].copy(), None if k % 7 == 0 else i64(k),
        ))
    return DataFrame(rows)


def write(frame: DataFrame[Star], path: str) -> Raises[None, OSError | ValueError]:
    """Writes the file `path`, plain CSV by its name."""
    if path.endswith(".csv"):
        frame[["id", "seen", "name", "flux", "note", "size"]].to_csv(path)
    else:
        Table.write(frame, path, overwrite=True)


def lines(path: str) -> Raises[list[str], OSError | ValueError]:
    """The lines of the file `path`."""
    with open(path) as file:
        return file.read().split("\n")


def main() -> Raises[None, OSError | ValueError | IndexError | KeyError]:
    many = stars(0, 5000, [])
    parts = [stars(0, 2000, []), stars(2000, 3500, []), stars(3500, 5000, [])]
    # How many lines of a file are before its first row, after its last, and in one row.
    for kind, row in [("ecsv", 1), ("vot", 9), ("csv", 1)]:
        write(many, f"many.{kind}")
        whole = lines(f"many.{kind}")
        after = 6 if kind == "vot" else 1
        before = len(whole) - after - 5000 * row
        joined: list[str] = []
        for part in range(3):
            write(parts[part], f"part.{kind}")
            some = lines(f"part.{kind}")
            joined.extend(some[before:len(some) - after])
        print(kind, len(joined), whole[before:len(whole) - after] == joined)
    try:
        Table.write(stars(0, 3000, [2900, 2100]), "odd.vot", overwrite=True)
    except ValueError as error:
        print(error)
"##;
    prints(
        "table-many-rows",
        program,
        "ecsv 5000 True\nvot 45000 True\ncsv 5000 True\n\
         odd.vot: the column 'name' has a text with the character 2, which a VOTable cannot hold; \
         an ECSV file can\n",
    )
}
