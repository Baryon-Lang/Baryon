//! Setting the elements of an array of text that a mask, positions, a list or a slice choose
//! (roadmap 3.24.3), built and run: `names[names == "?"] = "unknown"`, with one text for them
//! all, one for each, or `None` where the array may hold it.

use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::Command;

/// Builds `program` as the package `name`, runs it, and returns its exit code, standard output
/// and panic report.
fn run(name: &str, program: &str) -> io::Result<(Option<i32>, String, String)> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&executable).output()?;
    Ok((
        run.status.code(),
        String::from_utf8_lossy(&run.stdout).into_owned(),
        panic_report(&run),
    ))
}

/// Stores through every way to choose, from texts that are literals, new, borrowed from a list,
/// a variable or the array itself, in a variable, a parameter and a frame's column. A variable
/// stays usable after it, a position that repeats keeps the later text, an array with no
/// elements stays so, and a value that raises leaves the array as it was.
const STORES: &str = r#"
class Star(Struct):
    name: str
    mag: f64
    kind: str | None


def chosen(n: int) -> Raises[str, ValueError]:
    if n > 1:
        raise ValueError("no text")
    return f"p{n}"


def spell(n: int) -> str:
    return f"new {n}"


def clean(names: InOut[Array[str, 1]], known: list[str]) -> None:
    names[names == "?"] = known[0]


def main():
    names = Array(["Vega", "?", "Rigel", "?", "Deneb"])
    other = Array(["a", "bb", "ccc", "dddd", "eeeee"])
    mask = names == "?"
    names[mask] = other[mask]
    print(names)
    names[mask] = "?"
    clean(names, ["unknown star"])
    print(names)
    word = "long " * 3
    names[1:3] = word
    names[Array([4, 0, 4])] = ["x", "y", "z"]
    names[[0]] = spell(3)
    names[::2] = names[1]
    print(names, word)
    names[names == "none"] = "never"
    names[mask] = names[0]
    names[names != ""] = ""
    print(names, len(names), names.nunique())
    gaps = Array(["Vega", None, "Rigel", "?"])
    gaps[gaps == "?"] = None
    print(gaps)
    gaps[gaps.isna()] = "found"
    print(gaps)
    gaps[1:] = None
    maybe: str | None = "maybe"
    gaps[[3]] = maybe
    print(gaps, maybe, gaps.count())
    gaps[Array([0, 1])] = gaps[3]
    print(gaps)
    empty = Array(["a"])[1:]
    empty[empty == "a"] = "b"
    print(len(empty))
    stars = DataFrame([Star("Vega", 0.0, None), Star("?", 1.0, "B"), Star("Rigel", 0.1, "B")])
    stars.name[stars.name == "?"] = "unknown"
    stars["kind"][stars.kind.isna()] = "A"
    print(stars)
    try:
        names[1:] = chosen(1)
        names[mask] = chosen(2)
    except ValueError as error:
        print(error.message, names[4])
"#;

/// What [`STORES`] prints, as `NumPy` with arrays of objects gives it.
const STORED: &str = r"['Vega' 'bb' 'Rigel' 'dddd' 'Deneb']
['Vega' 'unknown star' 'Rigel' 'unknown star' 'Deneb']
['long long long ' 'long long long ' 'long long long ' 'unknown star'
 'long long long '] long long long 
['' '' '' '' ''] 5 1
['Vega' None 'Rigel' None]
['Vega' 'found' 'Rigel' 'found']
['Vega' None None 'maybe'] maybe 2
['maybe' 'maybe' None 'maybe']
0
      name  mag kind
0     Vega  0.0    A
1  unknown  1.0    B
2    Rigel  0.1    B
no text p1
";

/// The elements chosen change, the others stay, and nothing is lost or freed twice.
#[test]
fn chosen_elements_of_text_are_set() {
    let (code, stdout, report) = run("text-stores", STORES).unwrap();
    assert_eq!(stdout, STORED);
    assert_eq!((code, report.as_str()), (Some(0), ""));
}

/// One element set by its position: longer, shorter and as long, empty, first and last, through a
/// parameter and a frame's column, from another element of the same array and from a variable
/// that stays usable, and with `None`. The value is computed before the index.
const ELEMENTS: &str = r#"class Star(Struct):
    name: str
    kind: str | None


def place(i: int) -> int:
    print("index", i)
    return i


def label(text: str) -> str:
    print("value", text)
    return text + "!"


def rename(names: InOut[Array[str, 1]], i: int, name: str):
    names[i] = name


def main():
    names = Array(["vega", "", "rigel", "deneb"])
    names[0] = "Vega (α Lyrae)"
    names[1] = "new"
    names[2] = "Rigel"
    names[-1] = ""
    print(names, len(names))
    rename(names, 3, "x")
    names[0] = names[2]
    names[2] = names[2] + names[1]
    kept = "kept"
    names[1] = kept
    print(names, kept)
    names[place(3)] = label("last")
    print(names)
    gaps = Array(["a", None, "c"])
    gaps[1] = "there"
    gaps[0] = None
    gaps[2] = gaps[1]
    print(gaps, gaps.count())
    stars = DataFrame([Star("a", None), Star("b", "k")])
    stars.name[1] = "beta"
    stars.kind[0] = "found"
    stars.kind[1] = None
    print(stars)
    names[place(4)] = label("late")
"#;

/// One element changes and the others stay, an index outside the array stops the program before
/// anything changes, and nothing is lost or freed twice.
#[test]
fn one_element_of_text_is_set() {
    let (code, stdout, report) = run("text-element-stores", ELEMENTS).unwrap();
    assert_eq!(stdout, ELEMENTS_SET);
    assert_eq!(code, Some(101));
    assert_eq!(
        report,
        "panic: index 4 is out of range for dimension 0 of length 4\n  --> main.byn:45:11\n"
    );
}

/// What [`ELEMENTS`] prints.
const ELEMENTS_SET: &str = r"['Vega (α Lyrae)' 'new' 'Rigel' ''] 4
['Rigel' 'kept' 'Rigelnew' 'x'] kept
value last
index 3
['Rigel' 'kept' 'Rigelnew' 'last!']
[None 'there' 'there'] 2
   name   kind
0     a  found
1  beta   <NA>
value late
index 4
";

/// Another number of texts, a mask of another length and a position outside the array stop the
/// program.
#[test]
fn a_store_that_does_not_fit_panics() {
    let cases = [
        (
            r#"names[names != "a"] = ["x", "y", "z"]"#,
            "panic: array lengths differ in dimension 0: 2 and 3\n  --> main.byn:3:27\n",
        ),
        (
            r#"names[Array([True, False])] = "x""#,
            "panic: array lengths differ in dimension 0: 3 and 2\n  --> main.byn:3:11\n",
        ),
        (
            r#"names[Array([0, 3])] = "x""#,
            "panic: index 3 is out of range for dimension 0 of length 3\n  --> \
             <std>/frame_masks.byn:137:15\n",
        ),
    ];
    for (index, (store, expected)) in cases.into_iter().enumerate() {
        let program =
            format!("def main():\n    names = Array([\"a\", \"b\", \"c\"])\n    {store}\n");
        let (code, stdout, report) = run(&format!("text-store-{index}"), &program).unwrap();
        assert_eq!((code, stdout.as_str()), (Some(101), ""));
        assert_eq!(report, expected);
    }
}
