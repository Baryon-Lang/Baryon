//! Programs that work on whole columns of text, `names.str.lower()` and the rest, and that put
//! one value in place of another with `replace` (roadmap 3.13.39), built and run. The results are
//! those pandas 3.1.2 gives, with `None` where it has NaN.

use super::examples::prints;
use std::io;

/// Each method of `names.str` gives what the method of that name gives for each element, as
/// pandas 3.1.2 does.
#[test]
fn the_text_methods_work_on_every_element() -> io::Result<()> {
    let program = "\
def main():
    print(\"every element\")
    a = Array([\"Braund, Mr. Owen\", \"Cumings, Mrs. John\", \"  x \"])
    print(a.str.lower(), a.str.upper(), a.str.title(), a.str.capitalize(), sep=\"\\n\")
    print(a.str.strip(), a.str.lstrip(), a.str.rstrip(), sep=\"\\n\")
    print(a.str.strip(\" x\"), a.str.lstrip(\" B\"), a.str.rstrip(\"nx \"), sep=\"\\n\")
    print(a.str.replace(\"Mr\", \"M\"), a.str.replace(pat=\".\", repl=\"\", regex=False), sep=\"\\n\")
    print(a.str.contains(\"Mrs\"), a.str.contains(\"Mr.\", regex=False), sep=\"\\n\")
    print(a.str.startswith(\"B\"), a.str.endswith(pat=\"n\"), sep=\"\\n\")
    print(a.str.len(), a.str.count(\"m\"), a.str.find(\"M\"), sep=\"\\n\")
";
    let expected = "\
every element
['braund, mr. owen' 'cumings, mrs. john' '  x ']
['BRAUND, MR. OWEN' 'CUMINGS, MRS. JOHN' '  X ']
['Braund, Mr. Owen' 'Cumings, Mrs. John' '  X ']
['Braund, mr. owen' 'Cumings, mrs. john' '  x ']
['Braund, Mr. Owen' 'Cumings, Mrs. John' 'x']
['Braund, Mr. Owen' 'Cumings, Mrs. John' 'x ']
['Braund, Mr. Owen' 'Cumings, Mrs. John' '  x']
['Braund, Mr. Owen' 'Cumings, Mrs. John' '']
['raund, Mr. Owen' 'Cumings, Mrs. John' 'x ']
['Braund, Mr. Owe' 'Cumings, Mrs. Joh' '']
['Braund, M. Owen' 'Cumings, Ms. John' '  x ']
['Braund, Mr Owen' 'Cumings, Mrs John' '  x ']
[False  True False]
[ True False False]
[ True False False]
[ True  True False]
[16 18  4]
[0 1 0]
[ 8  9 -1]
";
    prints("the_text_methods_work_on_every_element", program, expected)
}

/// `get` and `split(...).str.get` give `None` for an element with nothing at that position, as
/// pandas gives NaN; the position may count from the end, or be worked out.
#[test]
fn a_piece_that_is_not_there_is_none() -> io::Result<()> {
    let program = "\
def main():
    print(\"pieces\")
    a = Array([\"Braund, Mr. Owen\", \"Cumings, Mrs. John\", \"x\"])
    print(a.str.get(0), a.str.get(-2), a.str.get(40), sep=\"\\n\")
    print(a.str.split(\",\").str.get(0), a.str.split(\",\").str.get(1).str.strip(), sep=\"\\n\")
    print(a.str.split().str.get(i=1), a.str.split(pat=\", \").str.get(-1), sep=\"\\n\")
    for at in range(-3, 3):
        print(at, a.str.split(\" \").str.get(at))
";
    let expected = "\
pieces
['B' 'C' 'x']
['e' 'h' None]
[None None None]
['Braund' 'Cumings' 'x']
['Mr. Owen' 'Mrs. John' None]
['Mr.' 'Mrs.' None]
['Mr. Owen' 'Mrs. John' 'x']
-3 ['Braund,' 'Cumings,' None]
-2 ['Mr.' 'Mrs.' None]
-1 ['Owen' 'John' 'x']
0 ['Braund,' 'Cumings,' 'x']
1 ['Mr.' 'Mrs.' None]
2 ['Owen' 'John' None]
";
    prints("a_piece_that_is_not_there_is_none", program, expected)
}

/// An array with missing values keeps each `None` where it is under every method, and `replace`
/// changes whole elements, by a pair or by a dict, of numbers too.
#[test]
fn a_missing_text_stays_missing() -> io::Result<()> {
    let program = "\
from math import nan


def main():
    print(\"missing values\")
    o = Array([\"Ada B\", None, \"é, c\"])
    print(o.str.lower(), o.str.len(), o.str.contains(\"c\"), o.str.get(3), sep=\"\\n\")
    print(o.str.split(pat=\",\").str.get(1), o.replace(\"Ada B\", \"z\"), o.replace({\"é, c\": \"q\"}), sep=\"\\n\")
    sex = Array([\"male\", \"female\", \"male\"])
    print(sex.replace({\"male\": \"M\", \"female\": \"F\"}), sex.replace(\"male\", \"M\"), sex, sep=\"\\n\")
    print(Array([1, 2, 1]).replace(1, 9), Array([1.5, nan, -999.0]).replace(nan, 0.0), sep=\"\\n\")
    print(Array([1, None, -999]).replace(-999, 0))
";
    let expected = "\
missing values
['ada b' None 'é, c']
[5 None 4]
[False None True]
[' ' None 'c']
[None None ' c']
['z' None 'é, c']
['Ada B' None 'q']
['M' 'F' 'M']
['M' 'female' 'M']
['male' 'female' 'male']
[9 2 9]
[   1.5    0.  -999. ]
[1 None 0]
";
    prints("a_missing_text_stays_missing", program, expected)
}

/// The lines of pandas's tutorial on text: rows chosen by a word, a new column from a piece of
/// another, the longest name, and a column of codes.
#[test]
fn a_column_of_text_makes_new_columns() -> io::Result<()> {
    let program = "\
def main():
    print(\"passengers\")
    names = [\"Braund, Mr. Owen\", \"Cumings, Mrs. John\", \"Rothes, the Countess. of\"]
    titanic = DataFrame({\"Name\": names, \"Sex\": [\"male\", \"female\", \"female\"]})
    print(titanic[titanic[\"Name\"].str.contains(\"Countess\")])
    print(titanic[\"Name\"][titanic[\"Name\"].str.len().argmax()])
    more = titanic.assign(
        Surname=titanic[\"Name\"].str.split(\",\").str.get(0),
        Sex_short=titanic[\"Sex\"].replace({\"male\": \"M\", \"female\": \"F\"}),
    )
    print(more)
    print(more[more[\"Surname\"].str.startswith(\"C\")][\"Name\"])
";
    let expected = "\
passengers
                       Name     Sex
0  Rothes, the Countess. of  female
Rothes, the Countess. of
                       Name     Sex  Surname Sex_short
0          Braund, Mr. Owen    male   Braund         M
1        Cumings, Mrs. John  female  Cumings         F
2  Rothes, the Countess. of  female   Rothes         F
['Cumings, Mrs. John']
";
    prints("a_column_of_text_makes_new_columns", program, expected)
}

/// `split` takes its separator as written, which pandas 3.1.2 does with `regex=False` or for
/// one character, and a mask of a column with gaps has them too.
#[test]
fn a_separator_is_no_pattern_and_a_mask_keeps_its_gaps() -> io::Result<()> {
    let program = "\
def main():
    print(\"split\")
    a = Array([\"Mr. Owen B\", \"x. y. z\", \"Dr No\", \"a||b||c\", \"a.b\"])
    bars = \"||\"
    print(a.str.split(\". \", regex=False).str.get(0), a.str.split(pat=bars, regex=False).str.get(1))
    print(a.str.split(\"|\").str.get(2), a.str.split(\".\").str.get(1), a.str.split(\"r N\").str.get(0))
    c = Array([\"Mr. Owen B\", None, \"x\"])
    print(c[~c.str.contains(\"x\")], c[~c.str.contains(\"x\").fillna(False)])
";
    let expected = "\
split
['Mr' 'x' 'Dr No' 'a||b||c' 'a.b'] [None None None 'b' None]
[None None None 'b' None] [' Owen B' ' y' None None 'b'] ['Mr. Owen B' 'x. y. z' 'D' 'a||b||c' 'a.b']
['Mr. Owen B'] ['Mr. Owen B' None]
";
    prints(
        "a_separator_is_no_pattern_and_a_mask_keeps_its_gaps",
        program,
        expected,
    )
}
