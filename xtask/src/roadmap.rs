//! `cargo xtask check-roadmap`: keeps `ROADMAP.md`, the project's source of truth, valid and
//! current.
//!
//! It runs three checks:
//!
//! 1. **Every row is well formed.** Each item has a unique id, a known status, an owner once
//!    work starts, a link once it is done, and dependencies that exist.
//! 2. **No row is lost.** The file has rows, no table of items is empty, and every id on the base
//!    branch is still there, since finished and dropped items are the project's history. A badly
//!    joined merge drops rows without a conflict, and once emptied the whole file.
//! 3. **Every change updates the roadmap.** When the working tree differs from where it branched
//!    off its base branch, `ROADMAP.md` must be among the changed files. Contributors mark items
//!    `In progress` and `Done` as they work, so the roadmap never falls behind the code. The base
//!    is the pull request's base branch in CI and `origin/main` everywhere else; see [`base`].

use crate::{Outcome, workspace_root};
use std::collections::HashSet;
use std::fs;
use std::process::Command;

/// The roadmap's path, relative to the repository root.
const ROADMAP: &str = "ROADMAP.md";

/// The branch a change is compared against when no pull request names one.
const DEFAULT_BASE: &str = "main";

/// The header every work-item table uses. Rows of tables with any other header are ignored.
const HEADER: [&str; 7] = [
    "ID",
    "Item",
    "Weeks",
    "Depends on",
    "Status",
    "Owner",
    "Link",
];

/// What an empty cell holds. Writing it explicitly tells readers the cell was not forgotten.
const EMPTY: &str = "—";

/// Where an item stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Status {
    /// Proposed; not yet accepted into a phase.
    Idea,
    /// Accepted and waiting for an owner.
    Planned,
    /// Someone is working on it.
    InProgress,
    /// Started, but waiting on something named in the description.
    Blocked,
    /// Finished and merged.
    Done,
    /// Decided against.
    Dropped,
}

impl Status {
    /// The status as written in the roadmap, or `None` if the text is not a status.
    fn parse(text: &str) -> Option<Self> {
        match text {
            "Idea" => Some(Self::Idea),
            "Planned" => Some(Self::Planned),
            "In progress" => Some(Self::InProgress),
            "Blocked" => Some(Self::Blocked),
            "Done" => Some(Self::Done),
            "Dropped" => Some(Self::Dropped),
            _ => None,
        }
    }

    /// Whether an item in this status must name its owner.
    fn needs_owner(self) -> bool {
        matches!(self, Self::InProgress | Self::Blocked | Self::Done)
    }
}

/// Checks the roadmap's rows, that the current change loses none, and that it updates the roadmap.
pub(crate) fn check() -> Outcome {
    let root = workspace_root();
    let text = fs::read_to_string(root.join(ROADMAP))?;
    let base = base(std::env::var("GITHUB_BASE_REF").ok().as_deref());
    let mut problems = problems(&text);
    problems.extend(empty_tables(&text));
    if let Some(before) = roadmap_on(&base)? {
        problems.extend(lost_rows(&before, &text));
    }
    for problem in &problems {
        eprintln!("roadmap: {ROADMAP}:{problem}");
    }
    if !problems.is_empty() {
        return Err(format!("{} roadmap problem(s)", problems.len()).into());
    }

    match changed_files(&base)? {
        None => println!("roadmap: `{base}` not found; skipped the check that {ROADMAP} changed"),
        Some(files) if files.is_empty() || files.iter().any(|file| file == ROADMAP) => {}
        Some(files) => {
            return Err(format!(
                "this change touches {} file(s) but not {ROADMAP}; mark the item you are \
                 working on as described in its \"How to use it\" section",
                files.len()
            )
            .into());
        }
    }
    println!("roadmap: every item is well formed and the roadmap is current");
    Ok(())
}

/// Every problem in the roadmap's work-item tables, in line order, each prefixed with its
/// 1-based line number.
fn problems(text: &str) -> Vec<String> {
    let rows = item_rows(text);
    let mut problems: Vec<(usize, String)> = Vec::new();
    let mut ids = HashSet::new();
    for (line, cells) in &rows {
        if cells.len() != HEADER.len() {
            problems.push((
                *line,
                format!("row has {} cells; expected {}", cells.len(), HEADER.len()),
            ));
        } else if !ids.insert(cells[0]) {
            problems.push((*line, format!("id `{}` is used more than once", cells[0])));
        }
    }
    for (line, cells) in rows.iter().filter(|(_, cells)| cells.len() == HEADER.len()) {
        let [id, _, _, depends_on, status, owner, link] = cells[..] else {
            continue;
        };
        if let Some(column) = cells.iter().position(|cell| cell.is_empty()) {
            problems.push((
                *line,
                format!(
                    "item `{id}` has an empty {} cell; write `{EMPTY}`",
                    HEADER[column]
                ),
            ));
        }
        match Status::parse(status) {
            None => problems.push((*line, format!("item `{id}` has unknown status `{status}`"))),
            Some(status) => {
                if status.needs_owner() && owner == EMPTY {
                    problems.push((*line, format!("item `{id}` has started but has no owner")));
                }
                if status == Status::Done && link == EMPTY {
                    problems.push((
                        *line,
                        format!("item `{id}` is done but links to no pull request"),
                    ));
                }
            }
        }
        let dependencies = depends_on.split(',').map(str::trim);
        for dependency in dependencies.filter(|&dependency| dependency != EMPTY) {
            if !ids.contains(dependency) {
                problems.push((
                    *line,
                    format!("item `{id}` depends on unknown item `{dependency}`"),
                ));
            }
        }
    }
    problems.sort_by_key(|&(line, _)| line);
    problems
        .into_iter()
        .map(|(line, message)| format!("{line}: {message}"))
        .collect()
}

/// A problem for each table of items without a row, or one for the file when it has no table of
/// items at all, each prefixed with its 1-based line number.
fn empty_tables(text: &str) -> Vec<String> {
    let rows: HashSet<usize> = item_rows(text).iter().map(|&(line, _)| line).collect();
    let headers: Vec<usize> = (1..)
        .zip(text.lines())
        .filter(|(_, line)| table_cells(line).is_some_and(|cells| cells == HEADER))
        .map(|(number, _)| number)
        .collect();
    if headers.is_empty() {
        return vec!["1: the roadmap has no table of items".to_owned()];
    }
    headers
        .into_iter()
        .filter(|header| !rows.contains(&(header + 2)))
        .map(|header| format!("{header}: this table of items has no rows"))
        .collect()
}

/// A problem for each item of `before`, the roadmap on the base branch, that `after` no longer has.
/// They name line 1, since the row has no line of its own any more.
fn lost_rows(before: &str, after: &str) -> Vec<String> {
    let kept: HashSet<&str> = item_rows(after).iter().map(|(_, cells)| cells[0]).collect();
    item_rows(before)
        .iter()
        .map(|(_, cells)| cells[0])
        .filter(|id| !kept.contains(id))
        .map(|id| {
            format!("1: item `{id}` is on the base branch and missing here; rows are never deleted")
        })
        .collect()
}

/// The cells of every row in a table whose header is [`HEADER`], with 1-based line numbers.
fn item_rows(text: &str) -> Vec<(usize, Vec<&str>)> {
    let mut rows = Vec::new();
    let mut in_item_table = false;
    let mut lines = text.lines().enumerate();
    while let Some((index, line)) = lines.next() {
        let Some(cells) = table_cells(line) else {
            in_item_table = false;
            continue;
        };
        if cells == HEADER {
            in_item_table = true;
            lines.next();
        } else if in_item_table {
            rows.push((index + 1, cells));
        }
    }
    rows
}

/// The trimmed cells of a Markdown table row, or `None` if the line is not one.
fn table_cells(line: &str) -> Option<Vec<&str>> {
    let inner = line.trim().strip_prefix('|')?.strip_suffix('|')?;
    Some(inner.split('|').map(str::trim).collect())
}

/// The remote branch a change is compared against: the pull request's base branch when GitHub
/// Actions names one in `GITHUB_BASE_REF`, otherwise [`DEFAULT_BASE`].
///
/// A stacked pull request targets another pull request's branch, not `main`. Comparing it with
/// `main` would let the parent's roadmap edit satisfy the check for a child that never touched
/// the roadmap.
fn base(github_base_ref: Option<&str>) -> String {
    let branch = github_base_ref
        .filter(|branch| !branch.is_empty())
        .unwrap_or(DEFAULT_BASE);
    format!("origin/{branch}")
}

/// The roadmap where the working tree branched off `base`, or `None` if `base` does not exist
/// locally.
fn roadmap_on(base: &str) -> Result<Option<String>, Box<dyn std::error::Error>> {
    let Some(merge_base) = git(&["merge-base", base, "HEAD"])? else {
        return Ok(None);
    };
    git(&["show", &format!("{}:{ROADMAP}", merge_base.trim())])
}

/// Files changed since the working tree branched off `base`, or `None` if `base` does not exist
/// locally. Uncommitted changes and new, untracked files count.
fn changed_files(base: &str) -> Result<Option<Vec<String>>, Box<dyn std::error::Error>> {
    let Some(merge_base) = git(&["merge-base", base, "HEAD"])? else {
        return Ok(None);
    };
    let changed = git(&["diff", "--name-only", merge_base.trim()])?
        .ok_or("`git diff` failed against the merge base")?;
    let untracked =
        git(&["ls-files", "--others", "--exclude-standard"])?.ok_or("`git ls-files` failed")?;
    Ok(Some(
        changed
            .lines()
            .chain(untracked.lines())
            .map(str::to_owned)
            .collect(),
    ))
}

/// Runs `git` in the repository root and returns its output, or `None` if it fails.
fn git(arguments: &[&str]) -> Result<Option<String>, Box<dyn std::error::Error>> {
    let output = Command::new("git")
        .args(arguments)
        .current_dir(workspace_root())
        .output()?;
    Ok(output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).into_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Wraps item rows in a table with the work-item header.
    fn table(rows: &str) -> String {
        format!(
            "# Roadmap\n\n| ID | Item | Weeks | Depends on | Status | Owner | Link |\n\
             | --- | --- | --- | --- | --- | --- | --- |\n{rows}"
        )
    }

    #[test]
    fn accepts_well_formed_items() {
        let text = table(
            "| 0.1 | Spec | 3 | — | Done | Chief designer | [#1](https://example.com/1) |\n\
             | 1.1 | Lexer | 1 | 0.1 | In progress | Claude | — |\n\
             | I.1 | Idea | — | 0.1, 1.1 | Idea | — | — |\n",
        );
        assert_eq!(problems(&text), Vec::<String>::new());
    }

    #[test]
    fn ignores_tables_with_other_headers() {
        let text = "| Status | Meaning |\n| --- | --- |\n| `Idea` | Proposed |\n";
        assert_eq!(problems(text), Vec::<String>::new());
    }

    #[test]
    fn reports_unknown_status_and_duplicate_ids() {
        let text = table(
            "| 1.1 | Lexer | 1 | — | Started | — | — |\n\
             | 1.1 | Parser | 3 | — | Planned | — | — |\n",
        );
        assert_eq!(
            problems(&text),
            [
                "5: item `1.1` has unknown status `Started`",
                "6: id `1.1` is used more than once",
            ]
        );
    }

    #[test]
    fn requires_owner_once_started_and_link_once_done() {
        let text = table(
            "| 1.1 | Lexer | 1 | — | In progress | — | — |\n\
             | 1.2 | Parser | 3 | — | Done | Claude | — |\n",
        );
        assert_eq!(
            problems(&text),
            [
                "5: item `1.1` has started but has no owner",
                "6: item `1.2` is done but links to no pull request",
            ]
        );
    }

    #[test]
    fn reports_empty_cells_and_unknown_dependencies() {
        let text = table("| 1.1 | Lexer |  | 0.9 | Planned | — | — |\n");
        assert_eq!(
            problems(&text),
            [
                "5: item `1.1` has an empty Weeks cell; write `—`",
                "5: item `1.1` depends on unknown item `0.9`",
            ]
        );
    }

    #[test]
    fn reports_rows_with_the_wrong_number_of_cells() {
        let text = table("| 1.1 | Lexer | Planned |\n");
        assert_eq!(problems(&text), ["5: row has 3 cells; expected 7"]);
    }

    #[test]
    fn reports_a_roadmap_without_items() {
        let missing = ["1: the roadmap has no table of items"];
        assert_eq!(empty_tables(""), missing);
        assert_eq!(empty_tables("# Roadmap\n\nSee below.\n"), missing);
    }

    #[test]
    fn reports_a_table_without_rows() {
        let text = format!(
            "{}\n## Phase 2\n\n{}\n## Phase 3\n\n{}",
            table("| 1.1 | Lexer | 1 | — | Planned | — | — |\n"),
            table(""),
            table("| 3.1 | Arrays | 1 | — | Planned | — | — |\n"),
        );
        assert_eq!(empty_tables(&text), ["11: this table of items has no rows"]);
    }

    #[test]
    fn reports_rows_the_base_branch_has() {
        let before = table(
            "| 1.1 | Lexer | 1 | — | Done | Claude | [#1](https://example.com/1) |\n\
             | 1.2 | Parser | 3 | — | Planned | — | — |\n",
        );
        let after = table(
            "| 1.2 | Parser | 3 | — | In progress | Claude | — |\n\
             | 1.3 | Checker | 5 | — | Planned | — | — |\n",
        );
        assert_eq!(
            lost_rows(&before, &after),
            ["1: item `1.1` is on the base branch and missing here; rows are never deleted"]
        );
        assert_eq!(lost_rows(&after, &after), Vec::<String>::new());
        assert_eq!(lost_rows(&before, "").len(), 2);
    }

    #[test]
    fn compares_against_the_pull_request_base_when_named() {
        assert_eq!(base(None), "origin/main");
        assert_eq!(base(Some("")), "origin/main");
        assert_eq!(
            base(Some("docs/core-language-decisions")),
            "origin/docs/core-language-decisions"
        );
    }
}
