//! Checking `comment=`, `thousands=` and `decimal=` of `DataFrame.read_csv` (roadmap 1.14.42), end
//! to end: a program goes through the parser, the resolver and the checker, and the rendered
//! diagnostics are compared in full.

use driver::Session;

/// Checks a package of one file, `main.byn`, and returns every diagnostic, rendered and joined
/// by blank lines. The program's first newline, which only lets a test start it on its own
/// line, is dropped.
fn check_one(text: &str) -> String {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", text.strip_prefix('\n').unwrap_or(text)) {
        return error.to_string();
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// The calls checked: the first two are right, a space for `thousands` included, and each of the
/// others has one mistake.
const PROGRAM: &str = r##"
class Trade(Struct):
    symbol: str
    price: f64 | None


def main() -> Raises[None, OSError | ValueError]:
    a: DataFrame[Trade] = DataFrame.read_csv("a.csv", sep="\t", comment="#", thousands=" ", decimal=",")
    b: DataFrame[Trade] = DataFrame.read_csv("a.csv", thousands=",", comment=";")
    mark = "#"
    c0: DataFrame[Trade] = DataFrame.read_csv("a.csv", comment="//")
    c1: DataFrame[Trade] = DataFrame.read_csv("a.csv", comment=mark)
    c2: DataFrame[Trade] = DataFrame.read_csv("a.csv", comment="x")
    c3: DataFrame[Trade] = DataFrame.read_csv("a.csv", thousands="+")
    c4: DataFrame[Trade] = DataFrame.read_csv("a.csv", thousands=1)
    c5: DataFrame[Trade] = DataFrame.read_csv("a.csv", decimal="")
    c6: DataFrame[Trade] = DataFrame.read_csv("a.csv", comment=" ")
    c7: DataFrame[Trade] = DataFrame.read_csv("a.csv", comment=",")
    c8: DataFrame[Trade] = DataFrame.read_csv("a.csv", sep=";", comment=";")
    c9: DataFrame[Trade] = DataFrame.read_csv("a.csv", comment="#", thousands="#")
    c10: DataFrame[Trade] = DataFrame.read_csv("a.csv", comment=".")
    c11: DataFrame[Trade] = DataFrame.read_csv("a.csv", thousands=".")
    c12: DataFrame[Trade] = DataFrame.read_csv("a.csv", sep=";", decimal=",", thousands=",")
    c13: DataFrame[Trade] = DataFrame.read_csv("a.csv", decimal="\"")
"##;

/// What the checker says of `PROGRAM`.
const REPORTS: &str = r##"error: `comment` of `DataFrame.read_csv` is one mark of punctuation, written out
  --> main.byn:10:64
   |
10 |     c0: DataFrame[Trade] = DataFrame.read_csv("a.csv", comment="//")
   |                                                                ^^^^ not one mark
   = note: for example `comment="#"`

error: `comment` of `DataFrame.read_csv` is one mark of punctuation, written out
  --> main.byn:11:64
   |
11 |     c1: DataFrame[Trade] = DataFrame.read_csv("a.csv", comment=mark)
   |                                                                ^^^^ not one mark
   = note: for example `comment="#"`

error: `comment` of `DataFrame.read_csv` is one mark of punctuation, written out
  --> main.byn:12:64
   |
12 |     c2: DataFrame[Trade] = DataFrame.read_csv("a.csv", comment="x")
   |                                                                ^^^ not one mark
   = note: for example `comment="#"`

error: `thousands` of `DataFrame.read_csv` is one mark of punctuation, written out
  --> main.byn:13:66
   |
13 |     c3: DataFrame[Trade] = DataFrame.read_csv("a.csv", thousands="+")
   |                                                                  ^^^ not one mark
   = note: for example `thousands=","`, or `thousands=" "` for a space; a digit, a letter and a sign are part of numbers

error: `thousands` of `DataFrame.read_csv` is one mark of punctuation, written out
  --> main.byn:14:66
   |
14 |     c4: DataFrame[Trade] = DataFrame.read_csv("a.csv", thousands=1)
   |                                                                  ^ not one mark
   = note: for example `thousands=","`, or `thousands=" "` for a space; a digit, a letter and a sign are part of numbers

error: `decimal` of `DataFrame.read_csv` is one mark of punctuation, written out
  --> main.byn:15:64
   |
15 |     c5: DataFrame[Trade] = DataFrame.read_csv("a.csv", decimal="")
   |                                                                ^^ not one mark
   = note: for example `decimal=","`; a digit, a letter and a sign are part of numbers

error: `comment` of `DataFrame.read_csv` is one mark of punctuation, written out
  --> main.byn:16:64
   |
16 |     c6: DataFrame[Trade] = DataFrame.read_csv("a.csv", comment=" ")
   |                                                                ^^^ not one mark
   = note: for example `comment="#"`

error: `comment` and `sep` are the same character, `,`
  --> main.byn:17:64
   |
17 |     c7: DataFrame[Trade] = DataFrame.read_csv("a.csv", comment=",")
   |                                                                ^^^ the file uses it for both?
   = note: `sep` is `","` when it is not written: say which character the file has

error: `comment` and `sep` are the same character, `;`
  --> main.byn:18:73
   |
18 |     c8: DataFrame[Trade] = DataFrame.read_csv("a.csv", sep=";", comment=";")
   |                                                                         ^^^ the file uses it for both?

error: `comment` and `thousands` are the same character, `#`
  --> main.byn:19:64
   |
19 |     c9: DataFrame[Trade] = DataFrame.read_csv("a.csv", comment="#", thousands="#")
   |                                                                ^^^ the file uses it for both?

error: `comment` and `decimal` are the same character, `.`
  --> main.byn:20:65
   |
20 |     c10: DataFrame[Trade] = DataFrame.read_csv("a.csv", comment=".")
   |                                                                 ^^^ the file uses it for both?
   = note: `decimal` is `"."` when it is not written: say which character the file has

error: `thousands` and `decimal` are the same character, `.`
  --> main.byn:21:67
   |
21 |     c11: DataFrame[Trade] = DataFrame.read_csv("a.csv", thousands=".")
   |                                                                   ^^^ the file uses it for both?
   = note: `decimal` is `"."` when it is not written: say which character the file has

error: `thousands` and `decimal` are the same character, `,`
  --> main.byn:22:89
   |
22 |     c12: DataFrame[Trade] = DataFrame.read_csv("a.csv", sep=";", decimal=",", thousands=",")
   |                                                                                         ^^^ the file uses it for both?

error: `decimal` of `DataFrame.read_csv` is one mark of punctuation, written out
  --> main.byn:23:65
   |
23 |     c13: DataFrame[Trade] = DataFrame.read_csv("a.csv", decimal="\"")
   |                                                                 ^^^^ not one mark
   = note: for example `decimal=","`; a digit, a letter and a sign are part of numbers"##;

/// Each of the three is one mark of punctuation, written out: a text of two characters, a
/// variable, a letter, a sign, a number, an empty text, a space for `comment` and a quote are
/// reported at the value. Two that are the same character, or `comment` and `sep`, are reported
/// too, with a note where one of them was not written.
#[test]
fn the_marks_of_a_file_are_different_characters_written_out() {
    assert_eq!(check_one(PROGRAM), REPORTS);
}
