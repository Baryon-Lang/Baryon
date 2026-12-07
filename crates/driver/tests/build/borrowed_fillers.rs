//! The value `fillna` writes in place of each `None` is borrowed, never moved (roadmap
//! 1.9.135): a variable keeps it and can be read after, and a computed text is dropped when
//! the statement ends. Before, the value moved into a temporary that was never dropped, so
//! `names.fillna(f"?{n}")` and `names.fillna(s)` each leaked the text.
use super::{baryon_build, package, stderr};
use std::process::Command;

/// Text fillers, computed, from a call, by keyword and in a variable, for an array with missing
/// values and for a frame, one value for every column and a dict of them. Under Valgrind, where
/// there is one, nothing is read after it is freed and nothing is lost.
#[test]
fn a_text_filler_is_borrowed() {
    let directory = package("borrowed-fillers", &[("main.byn", PROGRAM)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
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
            .output()
            .unwrap()
    } else {
        Command::new(&executable).output().unwrap()
    };
    assert_eq!(stderr(&ran), "");
    assert_eq!(ran.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), PRINTED);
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
