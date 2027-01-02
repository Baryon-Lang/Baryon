//! The beginner's guide in `docs/guide/` (roadmap 0.8.3) and the book Baryon Basics in
//! `docs/guide/basics/` (roadmap 0.8.24) run as written: every program they show is written to
//! disk, every `baryon` command they show is run, and what the command prints must be what the
//! page says it prints. A guide whose examples stop working fails CI instead of misleading a
//! newcomer.
//!
//! A page marks its examples in three ways, all visible to the reader:
//!
//! - A line ``File `ball/main.byn`:`` followed by a ```` ```python ```` block writes the block to
//!   that path, relative to one scratch directory per page. A later block for the same path
//!   replaces the file, so a page can grow a program step by step. A data file a program
//!   reads, such as ``File `readings.csv`:``, is a ```` ```text ```` block after the same line.
//! - A ```` ```text ```` block whose first line is `$ baryon <command> <arguments>` runs that
//!   command in the scratch directory. The rest of the block is what it prints, standard output
//!   then standard error. The frames of a backtrace name the reader's own directory, so the guide
//!   writes them as one line `  ...`, and the run's frames are cut to that line before comparing.
//!   A block that starts `$ ./<program> <arguments>` runs a program an earlier `baryon build` of
//!   the page made.
//! - A line that starts ``Type ` `` and ends in a colon, such as ``Type `4`, then `2`:``, names what
//!   the reader types while the next command runs. The page shows each reply as a terminal does,
//!   after the program's question; the program itself never prints it, so it is taken out of the
//!   page's text before comparing.
//!
//! The book's comparisons with Python and Rust stand in quoted boxes, which this test leaves
//! alone; `crates/driver/tests/basics/check.py` runs them.

use super::{BACKTRACE, BARYON, build_runtime};
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// One example a guide page shows, in page order.
#[derive(Debug)]
enum Step {
    /// A file to write: its path relative to the scratch directory, and its text.
    File {
        /// Where the file goes, such as `ball/main.byn`.
        path: String,
        /// The file's text.
        text: String,
    },
    /// A command to run and what it must print.
    Command {
        /// `baryon`, or the path of a program the page built, such as `./celsius`.
        program: String,
        /// The arguments after the program, such as `["run", "ball"]`.
        arguments: Vec<String>,
        /// What the reader types while it runs, one line for each reply.
        typed: String,
        /// What the command prints, with backtrace frames written as `  ...`.
        expected: String,
        /// The line of the page the block starts on, to name it in a failure.
        line: usize,
    },
}

/// The steps of the guide page `text`, in order.
///
/// # Errors
///
/// Fails when a ``File `...`:`` line is not followed by a `python` or `text` block, or a block
/// is not closed: either is a mistake in the page that would otherwise be silently skipped.
fn steps(text: &str) -> Result<Vec<Step>, String> {
    let lines: Vec<&str> = text.lines().collect();
    let mut steps = Vec::new();
    let mut replies: Vec<&str> = Vec::new();
    let mut index = 0;
    while index < lines.len() {
        let line = lines[index];
        let is_command = |next: Option<&&str>| {
            next.is_some_and(|l| l.starts_with("$ baryon ") || l.starts_with("$ ./"))
        };
        if let Some(path) = line
            .strip_prefix("File `")
            .and_then(|rest| rest.strip_suffix("`:"))
        {
            let fence = lines[index + 1..]
                .iter()
                .position(|line| !line.is_empty())
                .map(|offset| index + 1 + offset)
                .filter(|&fence| matches!(lines[fence], "```python" | "```text"))
                .ok_or_else(|| format!("line {}: no python or text block follows", index + 1))?;
            let (text, end) = block(&lines, fence)?;
            steps.push(Step::File {
                path: path.to_owned(),
                text,
            });
            index = end + 1;
        } else if line == "```text" && is_command(lines.get(index + 1)) {
            let (body, end) = block(&lines, index)?;
            let (command, expected) = body.split_once('\n').unwrap_or((&body, ""));
            let mut words = command.split_whitespace().skip(1).map(str::to_owned);
            steps.push(Step::Command {
                program: words.next().unwrap_or_default(),
                arguments: words.collect(),
                typed: replies.iter().flat_map(|reply| [reply, "\n"]).collect(),
                expected: without_replies(expected, &replies)
                    .ok_or_else(|| format!("line {}: a reply is not shown", index + 1))?,
                line: index + 1,
            });
            replies.clear();
            index = end + 1;
        } else if line.starts_with("Type `") && line.ends_with(':') {
            // Splitting on backticks puts the replies at odd positions.
            replies = line.split('`').skip(1).step_by(2).collect();
            index += 1;
        } else {
            index += 1;
        }
    }
    Ok(steps)
}

/// The page's output `text` without the `replies` the reader types, each of which the page shows
/// at the end of the line of its question; `None` when one is not there.
fn without_replies(text: &str, replies: &[&str]) -> Option<String> {
    let mut printed = String::new();
    let mut rest = text;
    for reply in replies {
        let shown = format!("{reply}\n");
        let (before, after) = ["? ", ": "].iter().find_map(|end| {
            let at = rest.find(&format!("{end}{shown}"))? + end.len();
            Some((&rest[..at], &rest[at + shown.len()..]))
        })?;
        printed.push_str(before);
        rest = after;
    }
    Some(printed + rest)
}

/// The text of the fenced block opening at `lines[fence]`, each line ending in `\n`, and the
/// index of its closing fence.
///
/// # Errors
///
/// Fails when the block is never closed.
fn block(lines: &[&str], fence: usize) -> Result<(String, usize), String> {
    let end = lines[fence + 1..]
        .iter()
        .position(|line| *line == "```")
        .map_or_else(
            || Err(format!("line {}: the block is not closed", fence + 1)),
            |offset| Ok(fence + 1 + offset),
        )?;
    let body = lines[fence + 1..end]
        .iter()
        .fold(String::new(), |mut body, line| {
            body.push_str(line);
            body.push('\n');
            body
        });
    Ok((body, end))
}

/// `text` with the frame lines after each backtrace header cut to one line `  ...`.
fn without_frames(text: &str) -> String {
    let mut kept = String::new();
    let mut in_backtrace = false;
    for line in text.split_inclusive('\n') {
        if in_backtrace && line.starts_with("  ") {
            continue;
        }
        // A question the program asked may stand before it, since the reader's own Enter, which
        // ends that line on a screen, is not part of the output.
        in_backtrace = line.ends_with(BACKTRACE);
        kept.push_str(line);
        if in_backtrace {
            kept.push_str("  ...\n");
        }
    }
    kept
}

/// Runs every step of the guide page at `page` in a fresh scratch directory, and returns each
/// command whose output differs from the page's: where it is on the page, the command, what it
/// printed and what the page says.
///
/// # Errors
///
/// Fails when the page cannot be read or is malformed, a file cannot be written, or `baryon`
/// cannot be started.
fn run_page(page: &Path) -> Result<Vec<String>, String> {
    let fail = |error: std::io::Error| format!("{}: {error}", page.display());
    let name = page.file_stem().unwrap_or_default().to_string_lossy();
    let scratch = std::env::temp_dir().join(format!("baryon-guide-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&scratch);
    let steps = steps(&fs::read_to_string(page).map_err(fail)?)
        .map_err(|error| format!("{}: {error}", page.display()))?;
    if !steps
        .iter()
        .any(|step| matches!(step, Step::Command { .. }))
    {
        return Err(format!("{} runs no command", page.display()));
    }
    let mut mismatches = Vec::new();
    for step in steps {
        match step {
            Step::File { path, text } => {
                let path = scratch.join(path);
                if let Some(parent) = path.parent() {
                    fs::create_dir_all(parent).map_err(fail)?;
                }
                fs::write(path, text).map_err(fail)?;
            }
            Step::Command {
                program,
                arguments,
                typed,
                expected,
                line,
            } => {
                let executable = if program == "baryon" {
                    PathBuf::from(BARYON)
                } else {
                    scratch.join(&program)
                };
                let mut child = Command::new(executable)
                    .args(&arguments)
                    .current_dir(&scratch)
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped())
                    .spawn()
                    .map_err(fail)?;
                // Dropping the handle ends the program's input. A program that reads none may be
                // gone before the write, which is no failure of the page.
                if let Some(mut input) = child.stdin.take() {
                    let _ = input.write_all(typed.as_bytes());
                }
                let output = child.wait_with_output().map_err(fail)?;
                let printed = without_frames(&format!(
                    "{}{}",
                    String::from_utf8_lossy(&output.stdout),
                    String::from_utf8_lossy(&output.stderr)
                ));
                if printed != expected {
                    mismatches.push(format!(
                        "{}:{line}: `{program} {}` printed\n{printed}\nbut the page says\n{expected}",
                        page.display(),
                        arguments.join(" ")
                    ));
                }
            }
        }
    }
    let _ = fs::remove_dir_all(&scratch);
    Ok(mismatches)
}

/// The Markdown pages directly in `folder` of `docs/`, by name.
///
/// # Errors
///
/// Fails when the folder cannot be read or holds no page.
fn pages(folder: &str) -> Result<Vec<PathBuf>, String> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs")
        .join(folder);
    let mut pages: Vec<PathBuf> = fs::read_dir(&folder)
        .map_err(|error| format!("{}: {error}", folder.display()))?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "md"))
        .collect();
    pages.sort();
    if pages.is_empty() {
        return Err(format!("no pages in {}", folder.display()));
    }
    Ok(pages)
}

/// Runs each of `pages`, and returns every command that prints something else than its page says.
///
/// # Errors
///
/// Fails when a page cannot be run, as [`run_page`] does.
fn mismatches(pages: &[PathBuf]) -> Result<String, String> {
    let mut mismatches = Vec::new();
    for page in pages {
        mismatches.extend(run_page(page)?);
    }
    Ok(mismatches.join("\n\n"))
}

/// Every page of the guide runs as written.
#[test]
fn the_guide_runs_as_written() {
    build_runtime();
    let mismatches = mismatches(&pages("guide").unwrap()).unwrap();
    assert!(mismatches.is_empty(), "{mismatches}");
}

/// The programs that `docs/guide/worked-examples.md` shows and the ones that
/// `bench/worked_examples/run.py` times for it are the same (roadmap 0.8.11).
#[test]
fn the_timed_programs_are_the_ones_on_the_page() {
    let page = include_str!("../../../../docs/guide/worked-examples.md");
    for (path, program) in [
        (
            "planets/main.byn",
            include_str!("../../../../bench/worked_examples/planets/main.byn"),
        ),
        (
            "mandelbrot/main.byn",
            include_str!("../../../../bench/worked_examples/mandelbrot/main.byn"),
        ),
        (
            "stations/main.byn",
            include_str!("../../../../bench/worked_examples/stations/main.byn"),
        ),
    ] {
        let shown = format!("File `{path}`:\n\n```python\n{program}```\n");
        assert!(page.contains(&shown), "{path} is not on the page as timed");
    }
}

/// The pages of Baryon Basics that show no program: the contents and the lists at the back.
const LISTS: [&str; 3] = ["README.md", "error-messages.md", "glossary.md"];

/// Every chapter of Baryon Basics runs as written.
#[test]
fn baryon_basics_runs_as_written() {
    build_runtime();
    let mut chapters = pages("guide/basics").unwrap();
    chapters.retain(|page| !LISTS.iter().any(|list| page.ends_with(list)));
    let mismatches = mismatches(&chapters).unwrap();
    assert!(mismatches.is_empty(), "{mismatches}");
}

/// The page format is read as documented: program files, data files, commands with their
/// output, and other blocks left alone.
#[test]
fn guide_steps_are_read_from_the_page() {
    let page = "\
Some prose.

File `hello/main.byn`:

```python
def main():
    print(\"hi\")
```

```sh
cargo build
```

File `data.csv`:

```text
a,b
1,2
```

```text
$ baryon run hello
hi
```
";
    let steps = steps(page).unwrap();
    assert_eq!(steps.len(), 3, "{steps:?}");
    assert!(matches!(
        &steps[0],
        Step::File { path, text } if path == "hello/main.byn" && text == "def main():\n    print(\"hi\")\n"
    ));
    assert!(matches!(
        &steps[1],
        Step::File { path, text } if path == "data.csv" && text == "a,b\n1,2\n"
    ));
    assert!(matches!(
        &steps[2],
        Step::Command { arguments, expected, line: 21, .. } if arguments == &["run", "hello"] && expected == "hi\n"
    ));
}

/// Backtrace frames, which name the reader's directory, are cut to one line.
#[test]
fn backtrace_frames_are_cut() {
    let printed = format!(
        "panic: oops\n{BACKTRACE}  main.main at /home/ada/main.byn:2:5\n  main.f at /home/ada/main.byn:7:1\n\nafter\n"
    );
    assert_eq!(
        without_frames(&printed),
        format!("panic: oops\n{BACKTRACE}  ...\n\nafter\n")
    );
    let asked = format!("How old? {BACKTRACE}  main.main at /home/ada/main.byn:2:5\nerror: E\n");
    assert_eq!(
        without_frames(&asked),
        format!("How old? {BACKTRACE}  ...\nerror: E\n")
    );
}

/// What a page says the reader types is sent to the program and taken out of its output, and a
/// program the page built is run by its path.
#[test]
fn typed_replies_are_read_from_the_page() {
    let page = "\
Type `4,5`, then `2`:

```text
$ ./area wide
Width: 4,5
Not a number
Width: 2
4.0
```
";
    let steps = steps(page).unwrap();
    assert!(
        matches!(
            &steps[0],
            Step::Command { program, arguments, typed, expected, .. }
                if program == "./area"
                    && arguments == &["wide"]
                    && typed == "4,5\n2\n"
                    && expected == "Width: Not a number\nWidth: 4.0\n"
        ),
        "{steps:?}"
    );
    assert_eq!(without_replies("Width: 3\n", &["2"]), None);
}
