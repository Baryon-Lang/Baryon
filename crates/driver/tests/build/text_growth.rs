//! Text built piece by piece (roadmap 1.13.37), `s += piece` and `s = s + piece`, built and run:
//! the text grows where it is, so a long one takes time in proportion to its length.

use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// Every way a text grows, beside the pieces joined: the characters, the length and the literal
/// it started from are right. `CPython` prints the same lines.
const PROGRAM: &str = r#"
class Report(Struct):
    text: str


def grown(n: int) -> str:
    s = ""
    for i in range(n):
        s += f"{i} "
    return s


def main():
    pieces = [f"{i} " for i in range(5000)]
    print(grown(5000) == "".join(pieces))
    start = "ab"
    other = start.copy()
    other += "é"
    other = other + "-" + start + "!"
    print(start, other, len(other))
    other += other
    other = other + other
    print(other, len(other))
    report = Report("x")
    for i in range(3):
        report.text += report.text
        report.text = report.text + ","
    print(report.text)
    rows = ["", "b"]
    for i in range(3):
        rows[0] += rows[1]
        rows[1] += rows[0]
    print(rows[0], rows[1])
    # Two million additions: a copy of the text for each would take minutes.
    long = ""
    for i in range(2000000):
        long += "ab"
        long = long + "c"
    print(len(long), long[-3], long[-1])
"#;

/// The program prints what Python prints, and ends in seconds.
#[test]
fn text_grows_where_it_is() -> io::Result<()> {
    let directory = package("text-growth", &[("main.byn", PROGRAM)])?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let quadruple = "abé-ab!".repeat(4);
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        format!(
            "True\nab abé-ab! 7\n{quadruple} 28\nxx,xx,,xx,xx,,,\nbbbbbbbb bbbbbbbbbbbbb\n\
             6000000 a c\n"
        )
    );
    Ok(())
}
