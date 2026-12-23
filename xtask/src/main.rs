//! Repository automation. Run `cargo xtask help` for the commands.
//!
//! Every check CI runs lives here, so `cargo xtask ci` on a laptop and the CI workflow run
//! exactly the same steps.

#![allow(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "xtask is a command-line tool that reports to the terminal"
)]

mod architecture;
mod bug_notes;
mod ci;
mod conflicts;
mod crate_licenses;
mod dependencies;
mod examples;
mod learn_site;
mod links;
mod roadmap;
mod shards;

use std::error::Error;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Help text printed by `cargo xtask help` and on a missing or unknown command.
const USAGE: &str = "\
Usage: cargo xtask <command>

Commands:
  ci                   Run every check CI runs: conflicts, format, roadmap, architecture, links,
                       examples, dependencies, lint, test, docs
  ci --shard K/N       Run part K of N: part 1 runs every check with its share of the tests,
                       the others only their share; CI runs the parts on N machines at once
  bug-notes [--list] <version> <after> <issues.json>...
                       Write the \"Bugs fixed\" part of a release's notes from closed bug
                       issues: counts by kind and finder, or with --list every fix by kind
                       with its labels
  check-architecture   Verify crate dependencies follow docs/architecture.md
  check-conflicts      Verify no file holds a leftover merge-conflict marker
  check-dependencies   Verify external crates pass the license, advisory, ban and source rules
                       in deny.toml (needs cargo-deny)
  check-examples       Verify every example program is valid Python 3.12 syntax
  check-links          Verify every relative link in the Markdown documentation resolves
  check-roadmap        Verify ROADMAP.md is well formed and updated by the current change
  crate-licenses <out> Write the licenses of every external crate linked into baryon and
                       libruntime.a to <out>, for the release archives
  learn-site [<out>]   Build the Learn site, docs/ as HTML, into <out> or target/learn-site
                       (needs mdbook)
  help                 Show this message";

/// Directories never searched for files: version-control data, build output, and the
/// third-party JavaScript packages `npm install` puts in `editors/vscode/node_modules/`, whose
/// Markdown is not ours to check.
const SKIPPED_DIRECTORIES: [&str; 3] = [".git", "target", "node_modules"];

/// The result type for every xtask command.
type Outcome = Result<(), Box<dyn Error>>;

/// Runs the command named by the first argument and exits non-zero if it fails.
fn main() -> ExitCode {
    let outcome = match std::env::args().nth(1).as_deref() {
        Some("ci") if cfg!(target_os = "macos") => std::process::Command::new("probe/run.sh")
            .status()
            .map_err(Into::into)
            .and_then(|status| Err(format!("probe only, never merge: {status}").into())),
        Some("ci") => Err("probe only, never merge".into()),
        Some("bug-notes") => bug_notes::write(&std::env::args().skip(2).collect::<Vec<_>>()),
        Some("check-architecture") => architecture::check(),
        Some("check-conflicts") => conflicts::check(),
        Some("check-dependencies") => dependencies::check(),
        Some("check-examples") => examples::check(),
        Some("check-links") => links::check(),
        Some("check-roadmap") => roadmap::check(),
        Some("crate-licenses") => {
            crate_licenses::write(&std::env::args().skip(2).collect::<Vec<_>>())
        }
        Some("learn-site") => learn_site::build(std::env::args().nth(2).as_deref()),
        Some("help" | "--help" | "-h") => {
            println!("{USAGE}");
            Ok(())
        }
        Some(unknown) => Err(format!("unknown command `{unknown}`\n\n{USAGE}").into()),
        None => Err(USAGE.into()),
    };
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

/// The repository root: the parent of this crate's directory.
fn workspace_root() -> PathBuf {
    let manifest_directory = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest_directory
        .parent()
        .map_or(manifest_directory.clone(), PathBuf::from)
}

/// The `cargo` that invoked xtask, so every step uses the pinned toolchain.
fn cargo() -> String {
    std::env::var("CARGO").unwrap_or_else(|_| String::from("cargo"))
}

/// Adds every file under `directory` whose extension is `extension` to `files`, at any depth,
/// skipping [`SKIPPED_DIRECTORIES`]. Files are added in directory order; callers sort.
fn collect_files(directory: &Path, extension: &str, files: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            let skipped = SKIPPED_DIRECTORIES
                .iter()
                .any(|name| entry.file_name() == *name);
            if !skipped {
                collect_files(&path, extension, files)?;
            }
        } else if path.extension().is_some_and(|found| found == extension) {
            files.push(path);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collects_files_in_subdirectories_by_extension() {
        let root = workspace_root();
        let mut files = Vec::new();
        collect_files(&root.join("docs"), "byn", &mut files).unwrap();
        assert!(files.contains(&root.join("docs/examples/heat_equation.byn")));
        assert!(files.iter().all(|file| file.extension().unwrap() == "byn"));
    }
}
