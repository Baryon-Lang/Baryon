//! `cargo xtask check-notices`: `THIRD-PARTY-NOTICES.md` names every file that holds someone
//! else's work, and names no file that is gone.
//!
//! A file ported from another project says so at its top and sends the reader to
//! `THIRD-PARTY-NOTICES.md` for the license. [Rule 6](../../../CONTRIBUTING.md) asks for a row there
//! in the same pull request, and nothing noticed when the row was forgotten: when this check was
//! written, 25 library files had none.
//!
//! The check reads the files `git` knows under [`CHECKED_DIRECTORIES`]. One that holds the text
//! `THIRD-PARTY-NOTICES.md` must be named in the notices, by its path from the repository root or
//! by a directory above it written with a `/` at the end. Markdown pages are left out, because
//! they mention the notices to explain them. The other way round, every such path in the notices
//! must exist. A ported file that does not point to the notices is beyond this check, so review
//! still looks for one.

use crate::{Outcome, conflicts, workspace_root};
use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::Path;

/// The file that lists the third-party content, from the repository root.
const NOTICES: &str = "THIRD-PARTY-NOTICES.md";

/// The directories that hold third-party content. A path in the notices starts with one of these;
/// any other path there, such as `astropy/time/core.py`, is a file of the project it came from.
const CHECKED_DIRECTORIES: [&str; 2] = ["crates/", "data/"];

/// Checks both directions and reports each file without a row and each path that leads nowhere.
pub(crate) fn check() -> Outcome {
    let root = workspace_root();
    let notices = fs::read_to_string(root.join(NOTICES))
        .map_err(|error| format!("could not read `{NOTICES}`: {error}"))?;
    let listed = listed_paths(&notices);

    let mut problems = 0;
    for path in &listed {
        if !root.join(path).exists() {
            eprintln!("notices: `{NOTICES}` names `{path}`, which does not exist");
            problems += 1;
        }
    }

    let mut pointing = 0;
    for file in conflicts::files_to_check(&root)? {
        if !is_checked(&file) {
            continue;
        }
        let text = match fs::read_to_string(root.join(&file)) {
            Ok(text) => text,
            // A file deleted in the working tree needs no row, and one that is not UTF-8, such
            // as an image, cannot point to the notices.
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::NotFound | io::ErrorKind::InvalidData
                ) =>
            {
                continue;
            }
            Err(error) => return Err(format!("could not read `{file}`: {error}").into()),
        };
        if !text.contains(NOTICES) {
            continue;
        }
        pointing += 1;
        if !is_listed(&file, &listed) {
            eprintln!("notices: `{file}` points to `{NOTICES}`, which does not name it");
            problems += 1;
        }
    }

    if problems == 0 {
        println!("notices: all {pointing} files that point to `{NOTICES}` are named there");
        Ok(())
    } else {
        Err(format!("{problems} problem(s) with `{NOTICES}`; add or correct the rows").into())
    }
}

/// Whether `file` must be named in the notices when it points to them.
fn is_checked(file: &str) -> bool {
    CHECKED_DIRECTORIES
        .iter()
        .any(|directory| file.starts_with(directory))
        && Path::new(file).extension().is_none_or(|kind| kind != "md")
}

/// Every path of this repository that `notices` names, as code or as the target of a link.
fn listed_paths(notices: &str) -> BTreeSet<&str> {
    notices
        .split(|character: char| character.is_whitespace() || "`()[]|#".contains(character))
        .filter(|word| {
            CHECKED_DIRECTORIES
                .iter()
                .any(|directory| word.starts_with(directory))
        })
        .collect()
}

/// Whether `listed` holds `file` itself or a directory above it, written with a `/` at the end.
fn is_listed(file: &str, listed: &BTreeSet<&str>) -> bool {
    listed.contains(file)
        || file
            .match_indices('/')
            .any(|(index, _)| listed.contains(&file[..=index]))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Notices in the shapes the real file uses: a linked path, a short name whose link holds the
    /// path, a path without a link, a directory linked to a heading, and a foreign path.
    const EXAMPLE: &str = "\
| [`crates/a/one.byn`](crates/a/one.byn), [`two.byn`](crates/a/two.byn) | `lib/core.py` |
| `crates/a/three.byn` | Tables |
| [`crates/a/tests/`](crates/a/README.md#files) | Recorded results |
";

    #[test]
    fn reads_the_paths_of_every_shape_of_row() {
        let paths: Vec<&str> = listed_paths(EXAMPLE).into_iter().collect();
        assert_eq!(
            paths,
            [
                "crates/a/README.md",
                "crates/a/one.byn",
                "crates/a/tests/",
                "crates/a/three.byn",
                "crates/a/two.byn",
            ]
        );
    }

    #[test]
    fn a_file_is_listed_by_its_path_or_by_a_directory_above_it() {
        let listed = listed_paths(EXAMPLE);
        assert!(is_listed("crates/a/two.byn", &listed));
        assert!(is_listed("crates/a/tests/deep/record.py", &listed));
        assert!(!is_listed("crates/a/four.byn", &listed));
        // A listed file covers only itself, not one whose name starts the same way.
        assert!(!is_listed("crates/a/one.byn.old", &listed));
    }

    #[test]
    fn only_files_that_can_hold_ported_work_need_a_row() {
        assert!(is_checked("crates/a/one.byn"));
        assert!(is_checked("data/catalog/generate.py"));
        assert!(!is_checked("crates/a/README.md"));
        assert!(!is_checked("xtask/src/notices.rs"));
    }
}
