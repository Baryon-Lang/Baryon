//! `Final` constants of text and of truth values, `MEAN: Final = "mean"`, built and run
//! (roadmap 1.9.3). Before, each was reported as a constant whose value is not a number.

use super::{baryon_build, package, program_command, stderr};
use std::io;

/// Constants of the program's own module and of another, given to parameters of every mode,
/// used as defaults, stored in structs, lists, tuples and dictionaries, joined, compared,
/// returned and raised. `out.txt` is what Python prints for the same program; a constant keeps
/// its text after a copy of it has grown.
#[test]
fn text_and_truth_constants_are_values_everywhere() -> io::Result<()> {
    let files = [
        (
            "main.byn",
            include_str!("../fixtures/text_constants/main.byn"),
        ),
        (
            "names.byn",
            include_str!("../fixtures/text_constants/names.byn"),
        ),
    ];
    let directory = package("text-constants", &files)?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&program).output()?;
    assert_eq!(stderr(&ran), "");
    let expected = include_str!("../fixtures/text_constants/out.txt");
    assert_eq!(String::from_utf8_lossy(&ran.stdout), expected);
    assert_eq!(ran.status.code(), Some(0));
    Ok(())
}
