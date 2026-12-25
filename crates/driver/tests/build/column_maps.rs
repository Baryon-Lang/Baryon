//! pandas's `Series.map` with a dict (roadmap 3.13.63), built and run: `codes.map({"a": 1.5})`,
//! and `shift`, `ffill` and `bfill` of a column of text (roadmap 3.13.67).

use super::time_columns::run;

/// The program of `each_element_is_looked_up_in_the_dict`.
const PROGRAM: &str = r#"def main() -> None:
    codes = Array(["b", "a", "zz", "", "a"])
    sizes = codes.map({"a": 1.5, "b": 2.0, "": 9.0})
    print(sizes)
    print(codes.map({"a": "ant", "b": "bee"}))
    print(codes.map({"a": True, "b": False}))
    print(sizes.fillna(0.0).sum())
    days = Array([3, 1, 7, 3])
    names = {1: "Monday", 3: "Wednesday"}
    print(days.map(names))
    print(days.map({1: 10, 3: 30}))
    print((days > 2).map({True: "yes", False: "no"}))
    gaps: Array[str | None, 1] = Array(["a", None, "", "b"])
    print(gaps.map({"a": 1, "": 5}))
    print(gaps.map({"a": "x", "": "y"}).fillna("?"))
    empty: dict[str, int] = {}
    print(codes.map(empty))
    df = DataFrame({"sex": Array(["male", "female", "male"]), "fare": Array([7.25, 71.5, 8.0])})
    print(df.assign(code=df["sex"].map({"male": 0, "female": 1})))
    small = Array([1, 2]).astype(i32)
    keyed: dict[i32, f64] = {i32(2): 0.5}
    print(small.map(keyed))
    print(Array(["q"])[0:0].map({"a": 1}))
    big: dict[u64, str] = {u64(9223372036854775807) + u64(9): "most", u64(1): "one"}
    print(Array([u64(1), u64(9223372036854775807) + u64(9), u64(9223372036854775807)]).map(big))
    print(Array([-9223372036854775807, 9223372036854775807, 0]).map({9223372036854775807: 1, -9223372036854775807: 2}))
    signs: Array[i64 | None, 1] = Array([0, None, 5])
    print(signs.map({0: "no", 5: "five"}))
"#;

/// What [`PROGRAM`] prints.
const PRINTED: &str = "[2.0 1.5 None 9.0 1.5]
['bee' 'ant' None None 'ant']
[False True None None True]
14.0
['Wednesday' 'Monday' None 'Wednesday']
[30 10 None 30]
['yes' 'no' 'yes' 'yes']
[1 None 5 None]
['x' '?' 'y' '?']
[None None None None None]
      sex   fare  code
0    male   7.25     0
1  female  71.50     1
2    male   8.00     0
[None 0.5]
[]
['one' 'most' None]
[2 1 None]
['no' None 'five']
";

/// Keys of text, whole numbers near and far apart, narrow and past `i64`, and `bool`s; values of
/// numbers, `bool` and text; elements that are no key, a column that may hold `None`, an empty
/// dict and an empty array; the dict stays the program's.
#[test]
fn each_element_is_looked_up_in_the_dict() {
    let (printed, _) = run("column_maps", PROGRAM, &[], &[]).unwrap();
    assert_eq!(printed, PRINTED);
}

/// The program of `texts_are_moved_and_carried_down_a_column`.
const TEXTS: &str = r#"def main() -> None:
    names = Array(["ant", "", "cat", "dåg", "eel"])
    print(names.shift(1), names.shift(-2), names.shift(), names.shift(0))
    print(names.shift(9), names.shift(-9), names.shift(periods=4))
    print(names.shift(9223372036854775807), names.shift(-9223372036854775807))
    gaps: Array[str | None, 1] = Array([None, "a", None, None, "b", None])
    print(gaps.shift(2))
    print(gaps.ffill())
    print(gaps.bfill())
    print(gaps.ffill().bfill())
    none = gaps[2:4].copy()
    print(none.ffill(), none.bfill())
    print(names[0:0].shift(1))
    print((names == names.shift(1).fillna("")).sum())
    df = DataFrame({"day": Array(["mon", "tue", "wed"]), "sold": Array([3, 5, 4])})
    print(df.assign(before=df["day"].shift(1)))
"#;

/// What [`TEXTS`] prints: pandas's texts, with `None` where pandas 3.1.2 has NaN.
const TEXTS_PRINTED: &str = "[None 'ant' '' 'cat' 'dåg'] ['cat' 'dåg' 'eel' None None] [None 'ant' '' 'cat' 'dåg'] ['ant' '' 'cat' 'dåg' 'eel']
[None None None None None] [None None None None None] [None None None None 'ant']
[None None None None None] [None None None None None]
[None None None 'a' None None]
[None 'a' 'a' 'a' 'b' 'b']
['a' 'a' 'b' 'b' 'b' None]
['a' 'a' 'a' 'a' 'b' 'b']
[None None] [None None]
[]
0
   day  sold before
0  mon     3   <NA>
1  tue     5    mon
2  wed     4    tue
";

/// Steps of either sign, past the ends and too large to add to a row; gaps at the ends and between,
/// a column of nothing but gaps, and an empty one.
#[test]
fn texts_are_moved_and_carried_down_a_column() {
    let (printed, _) = run("column_text_walks", TEXTS, &[], &[]).unwrap();
    assert_eq!(printed, TEXTS_PRINTED);
}
