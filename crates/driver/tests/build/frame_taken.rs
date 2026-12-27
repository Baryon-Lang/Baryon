//! Columns picked from a frame that nothing else holds, `df[mask][["a", "b"]]`, and copies of one,
//! `df[mask].copy()`, which move the columns instead of copying them (roadmap 3.13.48), built and
//! run under Valgrind: the values are those of the copies, the frame they came from stays as it
//! was, and every column is freed once.

use super::time_columns::run;
use std::io;

/// Picks columns of rows chosen by masks and slices, of sorted frames, of calls and of a frame in a
/// list, which must keep its columns, with columns of numbers, text and times and missing values.
const PROGRAM: &str = r#"
from astrobaryon import units as u
from astrobaryon.time import Time


class Shot(Struct):
    kind: int
    name: str
    flux: f64 | None
    note: str | None
    when: Time


def shots(n: int) -> Raises[DataFrame[Shot], ValueError]:
    start = Time("2024-01-01", scale="utc")
    rows: list[Shot] = []
    for i in range(n):
        flux: f64 | None = None if i % 3 == 0 else f64(i)
        note: str | None = None if i % 2 == 0 else f"note {i}"
        rows.append(Shot(i % 2, f"shot {i}", flux, note, start + f64(i) * u.day))
    return DataFrame(rows)


def main() -> Raises[None, ValueError]:
    df = shots(6)
    print(df[df.kind == 1][["name", "when"]])
    print(df[df.flux > 1.0][["note", "flux"]])
    print(df[-2:][["flux", "kind"]])
    print(df.sort_values(["kind", "name"], ascending=[False, True])[["note", "name"]])
    print(df[["name", "note", "kind"]][["kind", "name"]].tail(1))
    print(shots(2)[["when", "note"]])
    kept = [shots(1), shots(2)]
    print(len(kept[1][["name", "when"]]), kept[1].name, kept[1].when[1].isot)
    odd = df[df.kind == 1].copy()
    odd.kind[0] = 9
    print(odd.kind, df.kind)
    print(df.sort_values("name", ascending=False).reset_index(drop=True)[["name"]].head(1))
    for kind, group in df.groupby("kind"):
        print(kind, group[group.flux > 1.0][["name"]].copy().name)
        assert len(group.copy()) == 3
    print(df)
"#;

/// The frames above, as the version that copied every column printed them.
const PRINTED: &str = r"     name                    when
0  shot 1 2024-01-02 00:00:00.000
1  shot 3 2024-01-04 00:00:00.000
2  shot 5 2024-01-06 00:00:00.000
     note  flux
0    <NA>   2.0
1    <NA>   4.0
2  note 5   5.0
   flux  kind
0   4.0     0
1   5.0     1
     note    name
0  note 1  shot 1
1  note 3  shot 3
2  note 5  shot 5
3    <NA>  shot 0
4    <NA>  shot 2
5    <NA>  shot 4
   kind    name
0     1  shot 5
                     when    note
0 2024-01-01 00:00:00.000    <NA>
1 2024-01-02 00:00:00.000  note 1
2 ['shot 0' 'shot 1'] 2024-01-02T00:00:00.000
[9 1 1] [0 1 0 1 0 1]
     name
0  shot 5
0 ['shot 2' 'shot 4']
1 ['shot 5']
   kind    name  flux    note                    when
0     0  shot 0  <NA>    <NA> 2024-01-01 00:00:00.000
1     1  shot 1   1.0  note 1 2024-01-02 00:00:00.000
2     0  shot 2   2.0    <NA> 2024-01-03 00:00:00.000
3     1  shot 3  <NA>  note 3 2024-01-04 00:00:00.000
4     0  shot 4   4.0    <NA> 2024-01-05 00:00:00.000
5     1  shot 5   5.0  note 5 2024-01-06 00:00:00.000
";

#[test]
fn columns_move_out_of_a_frame_nothing_holds() -> io::Result<()> {
    let (printed, _) = run("frame-taken", PROGRAM, &[], &[])?;
    assert_eq!(printed, PRINTED);
    Ok(())
}
