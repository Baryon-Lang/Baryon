//! pandas's `Series.map` with a dict (roadmap 3.13.63), built and run: `codes.map({"a": 1.5})`.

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
