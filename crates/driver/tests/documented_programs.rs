//! Every whole program in the language reference passes the compiler's checks, so a reader who
//! copies one never meets an error the page does not mention (roadmap 0.8.35).
//!
//! A whole program is a Python block with a `main`. A line whose comment says that it is a
//! compile error is left out before the program is checked. The guide's programs are built and
//! run by `build/guide.rs`.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;
use std::{fs, io, panic::resume_unwind, path::Path, thread};

/// Programs that go on from the text or the code above them, which gives the names they use: the
/// page and a line of the program.
const PARTS: [(&str, &str); 5] = [
    (
        "csv-files.md",
        "    trades.to_csv(\"trades.tsv\", sep=\"\\t\", na_rep=\"NA\")",
    ),
    ("differential-equations.md", "    sol = result.sol"),
    ("errors.md", "        x = solve(matrix, b, 1e-10, 1000)"),
    ("syntax.md", "class EnergyAudit(Struct):"),
    ("syntax.md", "class Samples(Struct):"),
];

/// How a line of a program says that the compiler refuses it.
const REFUSED: [&str; 2] = ["# compile error", "# error:"];

/// How a block that runs under Python alone begins one of its lines.
const PYTHON: [&str; 9] = [
    "import astropy",
    "from astropy",
    "import numpy",
    "from numpy",
    "import pandas",
    "import scipy",
    "from scipy",
    "import photutils",
    "from photutils",
];

/// The whole programs of the page `text`, each with the line its block starts on.
fn programs(text: &str) -> Vec<(usize, String)> {
    let mut found = Vec::new();
    let mut block: Option<(usize, String)> = None;
    for (index, line) in text.lines().enumerate() {
        match &mut block {
            None if line == "```python" => block = Some((index + 1, String::new())),
            Some(_) if line == "```" => found.extend(block.take()),
            Some((_, program)) if !REFUSED.iter().any(|mark| line.contains(mark)) => {
                program.push_str(line);
                program.push('\n');
            }
            None | Some(_) => {}
        }
    }
    found.retain(|(_, program)| {
        program.lines().any(|line| line.starts_with("def main("))
            && !program
                .lines()
                .any(|line| PYTHON.iter().any(|start| line.starts_with(start)))
    });
    found
}

/// Checks `program` and returns every error, rendered and joined by blank lines.
fn errors(program: &str) -> String {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", program) {
        return error.to_string();
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .filter(|text| text.starts_with("error"))
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// The pages are checked by four threads, since they hold a few hundred programs.
#[test]
fn the_reference_programs_pass_the_checks() -> io::Result<()> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/reference");
    let mut all = Vec::new();
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        let page = path.file_name().unwrap_or_default().to_string_lossy();
        let text = fs::read_to_string(&path)?;
        for (line, program) in programs(&text) {
            if !program
                .lines()
                .any(|text| PARTS.contains(&(page.as_ref(), text)))
            {
                all.push((format!("{page}:{line}"), program));
            }
        }
    }
    assert!(all.len() > 300, "only {} programs were found", all.len());
    let refused: Vec<String> = thread::scope(|scope| {
        let workers: Vec<_> = (0..4)
            .map(|worker| {
                let share = all.iter().skip(worker).step_by(4);
                scope.spawn(move || {
                    share
                        .map(|(place, program)| (place, errors(program)))
                        .filter(|(_, errors)| !errors.is_empty())
                        .map(|(place, errors)| format!("{place}\n{errors}"))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|worker| worker.join().unwrap_or_else(|panic| resume_unwind(panic)))
            .collect()
    });
    assert_eq!(refused.join("\n\n"), "");
    Ok(())
}
