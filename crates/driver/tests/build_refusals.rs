//! The list of everything that lowering and the LLVM backend refuse to build, with the reason no
//! program that passes `baryon check` gets there (row 1.9.2288).
//!
//! A program that the check accepts and the build then refuses tells its author too late, and in
//! the compiler's words. `fixtures/build_refusals.txt` lists each text of such a refusal, as the
//! source writes it, under the reason it cannot be reached: the check refuses each program below
//! the text, an earlier stage has replaced the form, or the backend alone could ask for it. The
//! tests here hold the list to the source in both directions, so a new refusal needs its reason,
//! and hold the check to the programs.

use driver::Session;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::{fs, io};

/// The list.
const LIST: &str = include_str!("fixtures/build_refusals.txt");

/// The heading of the texts whose programs still pass the check.
const OPEN: &str = "## Open:";

/// The places a refusal is made at, for each crate that makes one: the text follows in the call.
const REFUSALS: [(&str, &[&str]); 2] = [
    ("lowering", &[".unsupported(", "Diagnostic::error("]),
    ("llvm_backend", &["Unsupported::new("]),
];

/// One text of the list, with its programs.
struct Entry<'a> {
    /// Whether it stands under [`OPEN`].
    open: bool,
    /// The text, as the source writes it between the quotes.
    text: &'a str,
    /// The programs written below it.
    programs: Vec<String>,
}

/// The entries of the list, in its order.
fn entries() -> Vec<Entry<'static>> {
    let mut open = false;
    let mut entries: Vec<Entry> = Vec::new();
    for line in LIST.lines() {
        if line.starts_with("##") {
            open = line.starts_with(OPEN);
        } else if let Some(written) = line.strip_prefix("    ") {
            let Some(entry) = entries.last_mut() else {
                continue;
            };
            if written == "---" || entry.programs.is_empty() {
                entry.programs.push(String::new());
            }
            if written != "---"
                && let Some(program) = entry.programs.last_mut()
            {
                program.push_str(written);
                program.push('\n');
            }
        } else if !line.is_empty() {
            entries.push(Entry {
                open,
                text: line,
                programs: Vec::new(),
            });
        } else if let Some(program) = entries.last_mut().and_then(|last| last.programs.last_mut()) {
            program.push('\n');
        }
    }
    entries
}

/// The Rust files below `directory`, its unit tests left out.
fn rust_files(directory: &Path, found: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let path = entry?.path();
        if path.file_stem().is_some_and(|name| name == "tests") {
            continue;
        }
        if path.is_dir() {
            rust_files(&path, found)?;
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
    Ok(())
}

/// The string literals of `source`, with each line that ends in `\` joined to the next, as the
/// compiler reads them.
fn literals(source: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut characters = source.chars().peekable();
    while let Some(character) = characters.next() {
        if character != '"' {
            continue;
        }
        let mut literal = String::new();
        while let Some(character) = characters.next().filter(|&character| character != '"') {
            match (character, characters.peek()) {
                ('\\', Some('\n')) => {
                    while characters.next_if(|next| next.is_whitespace()).is_some() {}
                }
                ('\\', Some(_)) => {
                    literal.push(character);
                    literal.extend(characters.next());
                }
                _ => literal.push(character),
            }
        }
        found.push(literal);
    }
    found
}

/// What stands between the bracket before `rest` and the one that closes it.
fn arguments(rest: &str) -> &str {
    let (mut depth, mut quoted, mut escaped) = (1_u32, false, false);
    for (position, character) in rest.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match character {
            '\\' => escaped = quoted,
            '"' => quoted = !quoted,
            '(' if !quoted => depth += 1,
            ')' if !quoted => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return &rest[..position];
        }
    }
    rest
}

/// The texts of the refusal whose arguments are `arguments`, in `source` after `before`: the first
/// literal among them, or the literals of the `let` that the last argument names. Empty for the
/// name of a built-in function, which the backend writes alone.
fn texts(before: &str, arguments: &str) -> Vec<String> {
    let written = literals(arguments);
    if let Some(text) = written.into_iter().next() {
        return vec![text];
    }
    let last = arguments.trim_end().trim_end_matches(',');
    let name = last.rsplit([' ', '&', '\n']).next().unwrap_or(last);
    before
        .rfind(&format!("let {name} ="))
        .map(|start| literals(&before[start..]))
        .unwrap_or_default()
}

/// Every refusal's text in the source, with the files that hold it.
fn refusals() -> io::Result<BTreeMap<String, BTreeSet<String>>> {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut found: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (name, calls) in REFUSALS {
        let mut files = Vec::new();
        rust_files(&crates.join(name).join("src"), &mut files)?;
        for file in files {
            let source = fs::read_to_string(&file)?;
            for call in calls {
                for (start, _) in source.match_indices(call) {
                    let (before, rest) = source.split_at(start + call.len());
                    for text in texts(before, arguments(rest)) {
                        let file = file.file_name().unwrap_or_default().to_string_lossy();
                        found.entry(text).or_default().insert(file.into_owned());
                    }
                }
            }
        }
    }
    Ok(found)
}

/// Every text of a refusal is on the list, and the list holds no other. A new one goes under the
/// reason no program reaches it, or gets a program that the check refuses.
#[test]
fn every_refusal_of_the_build_has_its_reason() -> io::Result<()> {
    let refusals = refusals()?;
    let listed: BTreeSet<&str> = entries().iter().map(|entry| entry.text).collect();
    let missing: Vec<_> = refusals
        .iter()
        .filter(|(text, _)| !listed.contains(text.as_str()))
        .collect();
    assert!(missing.is_empty(), "not on the list: {missing:#?}");
    let gone: Vec<_> = listed
        .iter()
        .filter(|&&text| !refusals.contains_key(text))
        .collect();
    assert!(gone.is_empty(), "no longer in the source: {gone:#?}");
    assert_eq!(listed.len(), entries().len(), "a text is listed twice");
    Ok(())
}

/// The program `written`, whole when it has a `main`, otherwise the statements of one below its
/// imports.
fn program(written: &str) -> String {
    if written.contains("def main()") {
        return written.to_owned();
    }
    let (imports, body): (Vec<&str>, Vec<&str>) = written
        .lines()
        .partition(|line| line.starts_with("import ") || line.starts_with("from "));
    let body: Vec<String> = (body.iter()).map(|line| format!("    {line}\n")).collect();
    let body = body.concat();
    format!("{}\n\n\ndef main():\n{body}", imports.join("\n"))
}

/// The check reports an error in each program of the list but the open ones.
#[test]
fn the_check_refuses_what_the_build_cannot_handle() {
    let mut accepted = Vec::new();
    for entry in entries().iter().filter(|entry| !entry.open) {
        for written in &entry.programs {
            let mut session = Session::new();
            let text = program(written);
            session.add_file("main.byn", &text).unwrap();
            let refused = session
                .check()
                .iter()
                .any(|found| found.severity() == diagnostics::Severity::Error);
            if !refused {
                accepted.push(format!("{}\n{text}", entry.text));
            }
        }
    }
    assert!(accepted.is_empty(), "{}", accepted.join("\n"));
}
