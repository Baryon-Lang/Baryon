//! The `xml.etree.ElementTree` module (roadmap 3.28.1), built and run: 1,500 documents, most of
//! them malformed, are read and written back, or refused, as Python 3.13 does; trees are built,
//! searched, written to a file and read back whole and one element at a time; and a crafted
//! document meets a limit. `fixtures/xml/record.py` records what Python gives.

use super::examples::prints;
use super::{BARYON, build_runtime, package, stderr};
use std::io;
use std::process::Command;

/// How many of the recorded documents are written by hand. The rest are random changes of them.
const BY_HAND: usize = 42;

/// Runs `program`, with `files` beside it, in its own directory and gives what it prints.
fn output(name: &str, program: &str, files: &[(&str, &str)]) -> io::Result<String> {
    build_runtime();
    let directory = package(name, &[("main.byn", program)])?;
    let package = directory.join("package");
    for (file, text) in files {
        std::fs::write(package.join(file), text)?;
    }
    let ran = Command::new(BARYON)
        .args(["run", "."])
        .current_dir(&package)
        .output()?;
    assert_eq!(stderr(&ran), "");
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// Every document is accepted or refused as by Python, and an accepted one written back the same.
/// The messages for the documents written by hand are Python's; one that is broken in two places
/// at random may be refused for the other.
#[test]
fn documents_are_read_as_by_python() -> io::Result<()> {
    let printed = output(
        "xml-documents",
        include_str!("../fixtures/xml/documents.byn"),
        &[(
            "documents.txt",
            include_str!("../fixtures/xml/documents.txt"),
        )],
    )?;
    let python = include_str!("../fixtures/xml/python.txt");
    assert_eq!(printed.lines().count(), python.lines().count());
    for (index, (ours, theirs)) in printed.lines().zip(python.lines()).enumerate() {
        let both_refuse = ours.starts_with("! ") && theirs.starts_with("! ");
        assert!(
            ours == theirs || index >= BY_HAND && both_refuse,
            "document {index}: `{ours}`, and Python gives `{theirs}`"
        );
    }
    Ok(())
}

/// Trees are built, written, read and searched, and the limits and the writer's refusals hold.
#[test]
fn trees_are_written_and_read_back() -> io::Result<()> {
    let printed = output("xml-trees", include_str!("../fixtures/xml/trees.byn"), &[])?;
    assert_eq!(printed, include_str!("../fixtures/xml/trees.txt"));
    Ok(())
}

/// `findtext` with `.`, `*` and `//` finds what Python 3.13 finds in the same document, and a
/// name that is not there still gives the default (roadmap 1.9.2124).
#[test]
fn paths_find_what_python_finds() -> io::Result<()> {
    let program = r#"import xml.etree.ElementTree as ET


def main() -> Raises[None, ValueError]:
    root = ET.fromstring("<c>T<s><n>1</n></s><s><n>2</n><m a='x'><n>3</n></m></s></c>")
    first = [".", "./s/n", ".//n", "*/n", "s//n", "././/n", "s/*", ".//*/n", "s/./n", "s/"]
    third = ["s/m//n", "s//m/n", ".//m//n", "s/*/n"]
    empty = ["s", "s/.", "./", ".//", "*", ".//m"]
    missing = ["", "n", ".//z", "z//n", "s/z", "*/*/*/*", "{a/b}s/n"]
    for paths in [first, third, empty, missing]:
        for path in paths:
            print(root.findtext(path, "-"), end=";")
        print()
    space = ET.fromstring("<a xmlns='http://x/y'><b><c>1</c></b></a>")
    print(space.findtext(".//{http://x/y}c"), space.findtext(".//c") is None)
    print(ET.fromstring("<?xml version='1.0' encoding='utf8'?><a>é</a>".encode()).text)
"#;
    let printed = output("xml-paths", program, &[])?;
    let expected = "T;1;1;1;1;1;1;1;1;1;\n3;3;3;3;\n;;;;;;\n-;-;-;-;-;-;-;\n1 True\né\n";
    assert_eq!(printed, expected);
    Ok(())
}

/// A path of a form not built stops the program, where giving the default would hide the value
/// that is in the document.
#[test]
fn a_path_not_built_stops_the_program() -> io::Result<()> {
    build_runtime();
    for (index, path) in ["s[2]/n", "s/..", "{*}s", "p:s", "//n", "s///n"]
        .iter()
        .enumerate()
    {
        let program = format!(
            "import xml.etree.ElementTree as ET\n\n\ndef main():\n    \
             print(ET.Element(\"a\").findtext(\"{path}\", \"-\"))\n"
        );
        let directory = package(&format!("xml-path-{index}"), &[("main.byn", &program)])?;
        let ran = Command::new(BARYON)
            .args(["run", "."])
            .current_dir(directory.join("package"))
            .output()?;
        assert_eq!(ran.status.code(), Some(101), "{path}");
        assert!(stderr(&ran).contains("path"), "{path}: {}", stderr(&ran));
        assert!(ran.stdout.is_empty(), "{path}");
    }
    Ok(())
}

/// The reference page's first example prints what the page says.
#[test]
fn the_reference_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/xml.md");
    let block = |fence: &str| {
        let after = page.split(fence).nth(1).unwrap_or_default();
        after.split("```").next().unwrap_or_default()
    };
    prints("xml-example", block("```python\n"), block("```text\n"))
}
