//! The value `fillna` writes in place of each `None` is borrowed, never moved (roadmap
//! 1.9.135): a variable keeps it and can be read after, and a computed text is dropped when
//! the statement ends. Before, the value moved into a temporary that was never dropped, so
//! `names.fillna(f"?{n}")` and `names.fillna(s)` each leaked the text. A field of a struct is
//! borrowed the same way (roadmap 1.9.1149).
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// Text fillers, computed, from a call, by keyword and in a variable, for an array with missing
/// values and for a frame, one value for every column and a dict of them. Under Valgrind, where
/// there is one, nothing is read after it is freed and nothing is lost.
#[test]
fn a_text_filler_is_borrowed() {
    assert_eq!(memchecked("borrowed-fillers", PROGRAM).unwrap(), PRINTED);
}

/// A filler read from a field of a narrowed optional struct is borrowed too (roadmap 1.9.1149,
/// Neon's issue #1567): lowering moved `box.s` out of the struct for the frame, dict and column
/// forms, so the struct freed the text a second time.
#[test]
fn a_filler_from_a_field_is_borrowed() {
    assert_eq!(
        memchecked("field-fillers", FIELD_PROGRAM).unwrap(),
        FIELD_PRINTED
    );
}

/// Builds `program` as package `name`, runs it under Valgrind where there is one, checks that
/// it ran cleanly and returns what it printed.
///
/// # Errors
///
/// When the package cannot be written or a program cannot be started.
fn memchecked(name: &str, program: &str) -> io::Result<String> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let there = Command::new("valgrind")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success());
    let ran = if there {
        Command::new("valgrind")
            .args([
                "--quiet",
                "--error-exitcode=99",
                "--leak-check=full",
                "--errors-for-leak-kinds=definite",
                "--show-leak-kinds=definite",
            ])
            .arg(&executable)
            .output()?
    } else {
        Command::new(&executable).output()?
    };
    assert_eq!(stderr(&ran), "");
    assert_eq!(ran.status.code(), Some(0));
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// The program of [`a_text_filler_is_borrowed`].
const PROGRAM: &str = r#"
class Star(Struct):
    name: str | None
    kind: str | None


def mk(n: int) -> str:
    return f"m{n}"


def main():
    names = Array(["Vega", None, "Deneb"])
    print(names.fillna(f"?{len(names)}"))
    s = f"!{len(names)}"
    print(names.fillna(s))
    print(s)
    stars: DataFrame[Star] = DataFrame({
        "name": Array(["Vega", None]),
        "kind": Array([None, "M"]),
    })
    print(stars.fillna(f"-{len(names)}"))
    print(stars.fillna(s))
    print(stars.fillna({"name": f"n{len(names)}", "kind": s}))
    print(s)
    print(names.fillna(value=mk(8)))
    print(stars.name.fillna(mk(7)))
    print(stars.fillna({"kind": mk(9)}))
"#;

/// What [`PROGRAM`] prints.
const PRINTED: &str = "\
['Vega' '?3' 'Deneb']
['Vega' '!3' 'Deneb']
!3
   name kind
0  Vega   -3
1    -3    M
   name kind
0  Vega   !3
1    !3    M
   name kind
0  Vega   !3
1    n3    M
!3
['Vega' 'm8' 'Deneb']
['Vega' 'm7']
   name kind
0  Vega   m9
1  <NA>    M
";

/// The program of [`a_filler_from_a_field_is_borrowed`].
const FIELD_PROGRAM: &str = r#"
class Star(Struct):
    name: str | None
    kind: str | None


class Box(Struct):
    s: str


def fill_from_a_field(stars: DataFrame[Star], box: Box | None):
    if box is not None:
        print(stars.fillna(box.s))
        print(stars.fillna({"kind": box.s}))
        print(stars.name.fillna(box.s))
        print(box.s)


def main():
    stars: DataFrame[Star] = DataFrame({
        "name": Array(["Vega", None]),
        "kind": Array([None, "M"]),
    })
    box: Box | None = Box(f"b{len(stars)}" + "_more_than_sixteen_bytes")
    fill_from_a_field(stars, box)
    if box is not None:
        print(box.s)
"#;

/// What [`FIELD_PROGRAM`] prints.
const FIELD_PRINTED: &str = "\
\x20                        name                        kind
0                        Vega  b2_more_than_sixteen_bytes
1  b2_more_than_sixteen_bytes                           M
   name                        kind
0  Vega  b2_more_than_sixteen_bytes
1  <NA>                           M
['Vega' 'b2_more_than_sixteen_bytes']
b2_more_than_sixteen_bytes
b2_more_than_sixteen_bytes
";
