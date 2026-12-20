//! `cargo xtask bug-notes [--list] <version> <after> <issues.json>...`: writes the "Bugs fixed"
//! part of a release's notes from the GitHub issues closed since the last release.
//!
//! Every bug is a GitHub issue labelled `bug`, with a kind label, a release label and a
//! found-by label ([the labels](../../docs/agent-lanes.md#bug-labels)), so the release notes can
//! show each fix with its labels (the chief designer, 2026-12-15). From 0.4.2 on the notes name
//! each fix once (the chief designer, 2026-12-20): every entry under "Fixed" ends with the issues
//! it closes and who found them, and "Bugs fixed" is one paragraph of counts by kind and by
//! finder, which this command prints. That keeps the notes free of a second copy of every fix
//! and leaves room for the known-issues lists under GitHub's 125,000-character limit on a
//! release's text. With `--list`, it prints instead every fix grouped by kind with its labels,
//! the list the release pull request reads to end each "Fixed" entry, and the form the notes
//! used up to 0.4.1. The release pull request pastes the counts into the release's section of
//! `CHANGELOG.md` ([release checklist](../../docs/releasing.md)).
//!
//! The command reads issues from files rather than from GitHub, so it needs no network and no
//! token, and its tests run on fixed data. Each file is one page of
//! `gh api "repos/Baryon-Lang/Baryon/issues?state=closed&labels=bug&per_page=100&page=N"`, a
//! JSON array of issues. An issue is listed when it is labelled `bug`, was closed after `<after>`
//! (the previous release's tag time, such as `2026-12-13T04:26:00Z`) and was closed as done:
//! one closed as not planned, or labelled `duplicate`, `invalid` or `wontfix`, is left out.
//!
//! A listed issue with no kind label stops the command, naming it, so a release never ships a fix
//! the notes cannot place. Issues whose release label is not `release: <version>` are named on
//! standard error, so the release pull request can relabel them to the release that holds them.

use crate::Outcome;
use serde_json::Value;
use std::fmt::Write as _;
use std::fs;

/// The kind labels in the order the notes list them, most severe first, each with its heading.
/// An issue with more than one kind is listed once, under the first of its kinds here.
const KINDS: [(&str, &str); 6] = [
    ("memory-safety", "Memory safety"),
    ("wrong-result", "Wrong results"),
    ("crash-or-leak", "Crashes, hangs and leaks"),
    ("compile-error", "Compile errors and messages"),
    ("documentation", "Documentation"),
    ("tooling", "Tests and tools"),
];

/// Labels that mark a closed issue as not a fix, so the notes leave it out.
const NOT_FIXED: [&str; 3] = ["duplicate", "invalid", "wontfix"];

/// The widest line the notes write, as in the rest of `CHANGELOG.md`.
const WIDTH: usize = 100;

/// One issue the notes list.
#[derive(Debug, PartialEq, Eq)]
struct Fixed {
    /// The issue's number.
    number: u64,
    /// Its title.
    title: String,
    /// Its web address.
    url: String,
    /// Its labels, in GitHub's order.
    labels: Vec<String>,
}

/// Reads the issue files named after `<version> <after>`, prints the counts (or, after
/// `--list`, the list), and names issues whose release label is not this release's on standard
/// error.
///
/// # Errors
///
/// A missing argument, a file that cannot be read or is not a JSON array, a malformed `<after>`,
/// or a listed issue without a kind label.
pub(crate) fn write(arguments: &[String]) -> Outcome {
    let (list, arguments) = match arguments {
        [flag, rest @ ..] if flag == "--list" => (true, rest),
        _ => (false, arguments),
    };
    let [version, after, files @ ..] = arguments else {
        return Err(
            "usage: cargo xtask bug-notes [--list] <version> <after> <issues.json>...".into(),
        );
    };
    if files.is_empty() {
        return Err("bug-notes needs at least one file of issues".into());
    }
    let mut issues = Vec::new();
    for file in files {
        let text = fs::read_to_string(file).map_err(|error| format!("{file}: {error}"))?;
        match serde_json::from_str::<Value>(&text)? {
            Value::Array(page) => issues.extend(page),
            _ => return Err(format!("{file}: not a JSON array of issues").into()),
        }
    }
    let (fixed, relabel) = fixes(&issues, version, after)?;
    if list {
        print!("{}", listing(&fixed));
    } else {
        print!("{}", counts(&fixed));
    }
    if !relabel.is_empty() {
        let numbers: Vec<String> = relabel.iter().map(|number| format!("#{number}")).collect();
        eprintln!(
            "label `release: {version}` not yet on: {}",
            numbers.join(" ")
        );
    }
    Ok(())
}

/// The fixes in `issues` closed after `after`, in number order, and the numbers of those whose
/// release label is not `release: <version>`. An issue that appears twice, from overlapping
/// pages, is listed once.
fn fixes(issues: &[Value], version: &str, after: &str) -> Result<(Vec<Fixed>, Vec<u64>), String> {
    if !is_timestamp(after) {
        return Err(format!(
            "`{after}` is not a time such as 2026-12-13T04:26:00Z"
        ));
    }
    let mut fixed: Vec<Fixed> = issues
        .iter()
        .filter_map(|issue| listed(issue, after))
        .collect();
    fixed.sort_by_key(|issue| issue.number);
    fixed.dedup_by_key(|issue| issue.number);
    let without_kind: Vec<String> = fixed
        .iter()
        .filter(|issue| kind_of(issue).is_none())
        .map(|issue| format!("#{}", issue.number))
        .collect();
    if !without_kind.is_empty() {
        return Err(format!(
            "these bugs have no kind label: {}",
            without_kind.join(" ")
        ));
    }
    let release = format!("release: {version}");
    let relabel = fixed
        .iter()
        .filter(|issue| !issue.labels.contains(&release))
        .map(|issue| issue.number)
        .collect();
    Ok((fixed, relabel))
}

/// The "Bugs fixed" part as from 0.4.2: one paragraph with the number of fixes of each kind, in
/// [`KINDS`] order and separated by semicolons, since a kind's name may hold a comma, and of
/// each finder, from the `found-by:` labels in the order first met.
fn counts(fixed: &[Fixed]) -> String {
    let kinds: Vec<String> = KINDS
        .iter()
        .filter_map(|(kind, heading)| {
            let count = fixed
                .iter()
                .filter(|issue| kind_of(issue) == Some(kind))
                .count();
            (count > 0).then(|| format!("{} {count}", heading.to_lowercase()))
        })
        .collect();
    let mut finders: Vec<(String, usize)> = Vec::new();
    for issue in fixed {
        for label in &issue.labels {
            if let Some(finder) = label.strip_prefix("found-by: ") {
                match finders.iter_mut().find(|(name, _)| name == finder) {
                    Some((_, count)) => *count += 1,
                    None => finders.push((finder.to_owned(), 1)),
                }
            }
        }
    }
    let found: Vec<String> = finders
        .iter()
        .map(|(finder, count)| format!("{} {count}", capitalized(finder)))
        .collect();
    let mut paragraph = format!(
        "This release fixes {} bugs, each named with who found it at the end of its entry under \
         Fixed: {}.",
        fixed.len(),
        kinds.join("; ")
    );
    if !found.is_empty() {
        let _ = write!(paragraph, " Found by {}.", found.join(", "));
    }
    format!("### Bugs fixed\n\n{}", paragraph_wrapped(&paragraph))
}

/// `name` with its first letter in upper case, as the notes write a finder: `neon` as Neon.
fn capitalized(name: &str) -> String {
    let mut letters = name.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}

/// The fixes grouped by kind, each with its labels: what the release pull request reads to end
/// each "Fixed" entry, and the notes' form up to 0.4.1.
fn listing(fixed: &[Fixed]) -> String {
    let mut text = String::from(
        "### Bugs fixed\n\nEach fix names its issue, with its labels: the kind of bug and who \
         found it.\n",
    );
    for (kind, heading) in KINDS {
        let group: Vec<&Fixed> = fixed
            .iter()
            .filter(|issue| kind_of(issue) == Some(kind))
            .collect();
        if group.is_empty() {
            continue;
        }
        let _ = write!(text, "\n#### {heading} ({})\n\n", group.len());
        for issue in group {
            text.push_str(&wrapped(&line(issue)));
        }
    }
    text
}

/// The issue as the notes list it, or None when it is not a bug closed as done after `after`.
fn listed(issue: &Value, after: &str) -> Option<Fixed> {
    let labels: Vec<String> = issue["labels"]
        .as_array()?
        .iter()
        .filter_map(|label| label["name"].as_str().map(String::from))
        .collect();
    let closed = issue["closed_at"].as_str()?;
    let is_fix = labels.iter().any(|label| label == "bug")
        && !labels
            .iter()
            .any(|label| NOT_FIXED.contains(&label.as_str()))
        && issue["state_reason"].as_str() != Some("not_planned")
        && issue.get("pull_request").is_none()
        && closed > after;
    is_fix.then(|| Fixed {
        number: issue["number"].as_u64().unwrap_or_default(),
        title: issue["title"].as_str().unwrap_or_default().to_owned(),
        url: issue["html_url"].as_str().unwrap_or_default().to_owned(),
        labels,
    })
}

/// The first of [`KINDS`] the issue carries.
fn kind_of(issue: &Fixed) -> Option<&'static str> {
    KINDS
        .iter()
        .map(|(kind, _)| *kind)
        .find(|kind| issue.labels.iter().any(|label| label == kind))
}

/// One line of the notes: the linked number, the title, then the kind and found-by labels as
/// code, so they read as tags.
fn line(issue: &Fixed) -> String {
    let tags: Vec<String> = issue
        .labels
        .iter()
        .filter(|label| {
            KINDS.iter().any(|(kind, _)| kind == label) || label.starts_with("found-by: ")
        })
        .map(|label| format!("`{label}`"))
        .collect();
    format!(
        "- [#{}]({}) {} {}",
        issue.number,
        issue.url,
        issue.title.trim(),
        tags.join(" ")
    )
}

/// `text` as a paragraph wrapped at [`WIDTH`] columns.
fn paragraph_wrapped(text: &str) -> String {
    wrapped(text).replace("\n  ", "\n")
}

/// `text` as a Markdown list item wrapped at [`WIDTH`] columns, continuation lines indented two
/// spaces, never breaking inside a code span.
fn wrapped(text: &str) -> String {
    let mut words: Vec<String> = Vec::new();
    for word in text.split(' ') {
        match words.last_mut() {
            Some(last) if last.matches('`').count() % 2 == 1 => {
                last.push(' ');
                last.push_str(word);
            }
            _ => words.push(word.to_owned()),
        }
    }
    let mut out = String::new();
    let mut current = String::new();
    for word in words {
        if !current.is_empty() && current.len() + 1 + word.len() > WIDTH {
            out.push_str(&current);
            out.push('\n');
            current = format!("  {word}");
        } else {
            if !current.is_empty() {
                current.push(' ');
            }
            current.push_str(&word);
        }
    }
    out.push_str(&current);
    out.push('\n');
    out
}

/// Whether `text` is a UTC time as GitHub writes one, `YYYY-MM-DDTHH:MM:SSZ`, which compares in
/// time order as text.
fn is_timestamp(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() == 20
        && bytes.iter().enumerate().all(|(index, byte)| match index {
            4 | 7 => *byte == b'-',
            10 => *byte == b'T',
            13 | 16 => *byte == b':',
            19 => *byte == b'Z',
            _ => byte.is_ascii_digit(),
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// A closed issue with these labels, closed at `closed`.
    fn issue(number: u64, labels: &[&str], closed: &str) -> Value {
        json!({
            "number": number,
            "title": format!("[1.9.{number}] bug {number}"),
            "html_url": format!("https://github.com/Baryon-Lang/Baryon/issues/{number}"),
            "labels": labels.iter().map(|name| json!({"name": name})).collect::<Vec<_>>(),
            "closed_at": closed,
            "state_reason": "completed",
        })
    }

    const AFTER: &str = "2026-12-13T04:26:00Z";
    const LATER: &str = "2026-12-14T10:00:00Z";

    #[test]
    fn groups_fixes_by_kind_with_their_labels() {
        let issues = [
            issue(
                3,
                &["bug", "wrong-result", "found-by: neon", "release: 0.4.1"],
                LATER,
            ),
            issue(
                2,
                &["bug", "memory-safety", "found-by: claude", "release: 0.4.1"],
                LATER,
            ),
        ];
        let (fixed, relabel) = fixes(&issues, "0.4.1", AFTER).unwrap();
        let text = listing(&fixed);
        assert_eq!(
            text,
            "### Bugs fixed\n\nEach fix names its issue, with its labels: the kind of bug and who \
             found it.\n\n#### Memory safety (1)\n\n- \
             [#2](https://github.com/Baryon-Lang/Baryon/issues/2) [1.9.2] bug 2 `memory-safety`\n  \
             `found-by: claude`\n\n#### Wrong results (1)\n\n- \
             [#3](https://github.com/Baryon-Lang/Baryon/issues/3) [1.9.3] bug 3 `wrong-result` \
             `found-by: neon`\n"
        );
        assert!(relabel.is_empty());
    }

    #[test]
    fn leaves_out_earlier_unfixed_and_non_bug_issues() {
        let mut not_planned = issue(5, &["bug", "wrong-result"], LATER);
        not_planned["state_reason"] = json!("not_planned");
        let issues = [
            issue(4, &["bug", "wrong-result"], "2026-12-12T00:00:00Z"),
            not_planned,
            issue(6, &["bug", "wrong-result", "duplicate"], LATER),
            issue(7, &["enhancement"], LATER),
            issue(8, &["bug", "tooling"], LATER),
            issue(8, &["bug", "tooling"], LATER),
        ];
        let (fixed, relabel) = fixes(&issues, "0.4.1", AFTER).unwrap();
        let text = listing(&fixed);
        assert!(text.contains("#### Tests and tools (1)"));
        for number in ["#4]", "#5]", "#6]", "#7]"] {
            assert!(!text.contains(number), "{number} listed");
        }
        assert_eq!(relabel, vec![8]);
    }

    #[test]
    fn lists_an_issue_of_two_kinds_under_the_more_severe() {
        let issues = [issue(9, &["bug", "crash-or-leak", "memory-safety"], LATER)];
        let (fixed, _) = fixes(&issues, "0.4.1", AFTER).unwrap();
        let text = listing(&fixed);
        assert!(text.contains("#### Memory safety (1)"));
        assert!(!text.contains("#### Crashes"));
    }

    #[test]
    fn refuses_a_bug_without_a_kind_and_a_malformed_time() {
        let issues = [issue(10, &["bug", "release: 0.4.1"], LATER)];
        assert_eq!(
            fixes(&issues, "0.4.1", AFTER).map(|_| ()),
            Err(String::from("these bugs have no kind label: #10"))
        );
        assert!(fixes(&[], "0.4.1", "2026-12-13").is_err());
    }

    #[test]
    fn counts_fixes_by_kind_and_by_finder() {
        let issues = [
            issue(11, &["bug", "wrong-result", "found-by: neon"], LATER),
            issue(12, &["bug", "memory-safety", "found-by: neon"], LATER),
            issue(13, &["bug", "memory-safety", "found-by: claude"], LATER),
        ];
        let (fixed, _) = fixes(&issues, "0.4.2", AFTER).unwrap();
        assert_eq!(
            counts(&fixed),
            "### Bugs fixed\n\nThis release fixes 3 bugs, each named with who found it at the end \
             of its entry under Fixed: memory\nsafety 2; wrong results 1. Found by Neon 2, Claude \
             1.\n"
        );
    }

    #[test]
    fn wraps_long_lines_outside_code_spans() {
        let text = format!("- {} `found-by: neon`", "word ".repeat(15).trim_end());
        assert_eq!(wrapped(&text), format!("{text}\n"));
        let long = format!("- {} `found-by: neon`", "word ".repeat(19).trim_end());
        let out = wrapped(&long);
        assert!(out.lines().all(|line| line.len() <= WIDTH));
        assert!(out.ends_with("\n  `found-by: neon`\n"));
    }
}
