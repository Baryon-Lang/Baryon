//! The reader and the writer of the YAML text at the top of an ECSV table (roadmap 4.2.6.1),
//! against what `AstroPy` 8.0.3 and `PyYAML` 6.0.5 recorded in `tests/fixtures/ecsv_headers/`.
//!
//! They are files of the standard library, `<std>/yaml_*.byn`, which no program can import. So the
//! test puts those same files into its package, where the program imports them as its own modules,
//! as the tests of `Time`'s engine do.

use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// The program, and the library files it is built with, by name.
const FILES: [(&str, &str); 5] = [
    (
        "main.byn",
        include_str!("../fixtures/ecsv_headers/headers.byn"),
    ),
    (
        "yaml_nodes.byn",
        include_str!("../../library/yaml_nodes.byn"),
    ),
    (
        "yaml_reader.byn",
        include_str!("../../library/yaml_reader.byn"),
    ),
    (
        "yaml_scanner.byn",
        include_str!("../../library/yaml_scanner.byn"),
    ),
    (
        "yaml_writer.byn",
        include_str!("../../library/yaml_writer.byn"),
    ),
];

/// 120 headers `AstroPy` wrote read as `PyYAML` reads them and are written again byte for byte, 4
/// headers with anchors read the same, 300 damaged ones read the same or are refused where
/// `PyYAML` refuses them, and 459 scalars get the types it gives them.
#[test]
fn headers_match_astropy() -> io::Result<()> {
    let directory = package("yaml-headers", &FILES)?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/ecsv_headers");
    for data in ["cases.txt", "kinds.txt"] {
        fs::copy(fixtures.join(data), directory.join(data))?;
    }
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout);
    let expected = fs::read_to_string(fixtures.join("expected.txt"))?;
    for (line, (got, wanted)) in printed.split('\n').zip(expected.split('\n')).enumerate() {
        assert_eq!(got, wanted, "line {}", line + 1);
    }
    assert_eq!(printed.len(), expected.len());
    Ok(())
}
