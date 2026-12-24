//! `read_parquet` decodes several columns at once (roadmap 3.14.10), built and run: more
//! columns than one group holds come back in the frame's order, and a file with several
//! damaged columns gives the error of the frame's first one, as reading one after the other
//! does.

use super::examples::prints;

/// Writes ten columns of 5,000 rows, more than the reader decodes one at a time, and reads
/// them in another order. Then overwrites the front half of the file, which holds the first
/// columns, and reads a whole column before two damaged ones, and that column alone.
const PROGRAM: &str = r#"
class Ten(Struct):
    a: i64
    b: f64
    c: i64
    d: str
    e: i32 | None
    f: bool
    g: i64
    h: str | None
    i: f32
    j: i64


class Turned(Struct):
    j: i64
    i: f32
    h: str | None
    g: i64
    f: bool
    e: i32 | None
    d: str
    c: i64
    b: f64
    a: i64


class Hurt(Struct):
    j: i64
    c: i64
    a: i64


class Last(Struct):
    j: i64


def turned() -> Raises[None, OSError | ValueError]:
    df: DataFrame[Turned] = DataFrame.read_parquet("ten.parquet")
    print(df.tail(2))
    print(df["a"].sum(), df["c"].sum(), df["g"].sum(), df["j"].sum(), df["b"].sum())


def hurt() -> Raises[None, OSError | ValueError]:
    df: DataFrame[Hurt] = DataFrame.read_parquet("hurt.parquet")
    print(len(df))


def last() -> Raises[None, OSError | ValueError]:
    df: DataFrame[Last] = DataFrame.read_parquet("hurt.parquet")
    print(df["j"].sum())


def main() -> Raises[None, OSError | ValueError]:
    n = 5000
    ten: DataFrame[Ten] = DataFrame(
        {
            "a": Array([row for row in range(n)]),
            "b": Array([0.5 * float(row) for row in range(n)]),
            "c": Array([3 * row for row in range(n)]),
            "d": Array([f"d{row}" for row in range(n)]),
            "e": Array([None if row % 3 == 0 else i32(row) for row in range(n)]),
            "f": Array([row % 2 == 0 for row in range(n)]),
            "g": Array([7 * row for row in range(n)]),
            "h": Array([None if row % 4 == 3 else f"h{row}" for row in range(n)]),
            "i": Array([f32(row) for row in range(n)]),
            "j": Array([11 * row for row in range(n)]),
        }
    )
    ten.to_parquet("ten.parquet")
    turned()
    data = Array.fromfile("ten.parquet", u8)
    data[4 : len(data) // 2] = u8(255)
    data.tofile("hurt.parquet")
    try:
        hurt()
    except ValueError as error:
        print(error)
    last()
"#;

/// What `PROGRAM` prints: `c` is the first damaged column of `Hurt`, and `a` of the file.
const PRINTED: &str = "       j       i      h      g      f     e      d      c       b     a
0  54978  4998.0  h4998  34986   True  <NA>  d4998  14994  2499.0  4998
1  54989  4999.0   <NA>  34993  False  4999  d4999  14997  2499.5  4999
12497500 37492500 87482500 137472500 6248750.0
hurt.parquet: the pages of the column 'c' are damaged
137472500
";

#[test]
fn columns_decoded_at_once_keep_their_order_and_their_errors() {
    prints("parquet-ahead", PROGRAM, PRINTED).unwrap();
}
