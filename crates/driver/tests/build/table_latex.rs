//! Tables for a paper, written as LaTeX by `Table.write` of `astrobaryon.table` (roadmap 4.2.6.32,
//! decision 0100).

use super::time_columns::run;
use std::io;

/// Writes a table with units and one without in both formats, and prints the messages for a column
/// of times and for reading such a file.
const PROGRAM: &str = r#"
from math import nan

from astrobaryon import units as u
from astrobaryon.table import Table
from astrobaryon.time import Time


class Star(Struct):
    name: str
    mag: Quantity[u.mag]
    parallax: Quantity[u.mas]
    speed: Quantity[u.km / u.s]
    visits: i64
    good: bool


class Plain(Struct):
    a: i64
    b_c: f64 | None


class When(Struct):
    seen: Time


def main() -> Raises[None, OSError | ValueError]:
    stars: DataFrame[Star] = DataFrame({
        "name": Array(["a_1", "$\\alpha$ Cen", "", "b & 50% #3"]),
        "mag": Array([1.5, 2.0, nan, 1e-20]) * u.mag,
        "parallax": Array([1.0, 2.0, 3.0, 4.0]) * u.mas,
        "speed": Array([1.0, 2.0, 3.0, 4.0]) * u.km / u.s,
        "visits": Array([1, 2, 3, 4]),
        "good": Array([True, False, True, False]),
    })
    plain: DataFrame[Plain] = DataFrame({"a": Array([1, 2]), "b_c": [1.5, None]})
    for format in ["ascii.latex", "ascii.aastex"]:
        Table.write(stars, "stars.tex", format=format, overwrite=True, columns={"parallax": "$\\pi$"})
        with open("stars.tex") as file:
            print(file.read(), end="")
        Table.write(plain, "plain.tex", format=format, overwrite=True)
        with open("plain.tex") as file:
            print(file.read(), end="")
    try:
        again: DataFrame[Plain] = Table.read("plain.tex", format="ascii.latex")
    except ValueError as error:
        print(error.message)
    times: DataFrame[When] = DataFrame({"seen": Time(["2026-01-01"])})
    try:
        Table.write(times, "times.tex", format="ascii.latex")
    except ValueError as error:
        print(error.message)
"#;

/// What [`PROGRAM`] prints. The tables are the bytes `AstroPy` 8.0.3 writes for the same columns,
/// but for the `\` before `_`, `&`, `%` and `#` in a text or a name that is not LaTeX itself.
const PRINTED: &str = r"\begin{table}
\begin{tabular}{cccccc}
name & mag & $\pi$ & speed & visits & good \\
 & $\mathrm{mag}$ & $\mathrm{mas}$ & $\mathrm{km\,s^{-1}}$ &  &  \\
a\_1 & 1.5 & 1.0 & 1.0 & 1 & True \\
$\alpha$ Cen & 2.0 & 2.0 & 2.0 & 2 & False \\
 & nan & 3.0 & 3.0 & 3 & True \\
b \& 50\% \#3 & 1e-20 & 4.0 & 4.0 & 4 & False \\
\end{tabular}
\end{table}
\begin{table}
\begin{tabular}{cc}
a & b\_c \\
1 & 1.5 \\
2 &  \\
\end{tabular}
\end{table}
\begin{deluxetable}{cccccc}
\tablehead{\colhead{name} & \colhead{mag} & \colhead{$\pi$} & \colhead{speed} & \colhead{visits} & \colhead{good}\\ \colhead{ } & \colhead{$\mathrm{mag}$} & \colhead{$\mathrm{mas}$} & \colhead{$\mathrm{km\,s^{-1}}$} & \colhead{ } & \colhead{ }}
\startdata
a\_1 & 1.5 & 1.0 & 1.0 & 1 & True \\
$\alpha$ Cen & 2.0 & 2.0 & 2.0 & 2 & False \\
 & nan & 3.0 & 3.0 & 3 & True \\
b \& 50\% \#3 & 1e-20 & 4.0 & 4.0 & 4 & False
\enddata
\end{deluxetable}
\begin{deluxetable}{cc}
\tablehead{\colhead{a} & \colhead{b\_c}}
\startdata
1 & 1.5 \\
2 & 
\enddata
\end{deluxetable}
plain.tex: `Table` writes 'ascii.latex' files and does not read them
times.tex: the column 'seen' holds times, which `Table` reads and writes in ECSV, FITS and VOTable files, not in ascii.latex files
";

/// Both formats have `AstroPy`'s bytes, with text that LaTeX shows as it stands in the frame.
#[test]
fn tables_are_written_as_latex() -> io::Result<()> {
    let (printed, _) = run("table_latex", PROGRAM, &[], &[])?;
    assert_eq!(printed, PRINTED);
    Ok(())
}
