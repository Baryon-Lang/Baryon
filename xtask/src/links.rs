//! `cargo xtask check-links`: every relative link in the repository's Markdown files must point
//! at a file or directory that exists, and at a heading of it when the link names one.
//!
//! Broken links are the most common way documentation rots, so CI catches them. Links with a
//! URL scheme (`https://`, `mailto:`) are not fetched: CI must not depend on the network.
//! What stands after `#` must be a heading of the Markdown file, written as GitHub and the Learn site
//! write it; after another kind of file, as in `links.rs#L10`, it is not checked. A link that starts
//! with `/` is resolved from the repository root, as GitHub resolves it.

use crate::{Outcome, collect_files, workspace_root};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

/// A link in a Markdown file, with where it was found.
#[derive(Debug, PartialEq, Eq)]
struct Link<'a> {
    /// The 1-based line the link is on.
    line: usize,
    /// The link target as written, without any `#heading`: nothing for a link within the file.
    target: &'a str,
    /// What stands after the `#`, if the link has one.
    heading: Option<&'a str>,
}

/// Checks every Markdown file in the repository and reports each broken link.
pub(crate) fn check() -> Outcome {
    let root = workspace_root();
    let mut files = Vec::new();
    collect_files(&root, "md", &mut files)?;
    files.sort();

    let mut broken = 0;
    let mut known: HashMap<PathBuf, HashSet<String>> = HashMap::new();
    for file in &files {
        let text = fs::read_to_string(file)?;
        let directory = file.parent().unwrap_or(&root);
        for link in relative_links(&text) {
            let shown = file.strip_prefix(&root).unwrap_or(file).display();
            let path = if link.target.is_empty() {
                file.clone()
            } else {
                resolve(&root, directory, link.target)
            };
            if !path.exists() {
                eprintln!(
                    "links: {shown}:{}: `{}` does not exist",
                    link.line, link.target
                );
                broken += 1;
                continue;
            }
            let Some(heading) = link.heading else {
                continue;
            };
            if path.extension().is_none_or(|extension| extension != "md") {
                continue;
            }
            if !known.contains_key(&path) {
                known.insert(path.clone(), headings(&fs::read_to_string(&path)?));
            }
            if !known[&path].contains(heading) {
                eprintln!(
                    "links: {shown}:{}: `{}` has no heading `#{heading}`",
                    link.line, link.target
                );
                broken += 1;
            }
        }
    }
    if broken == 0 {
        println!(
            "links: every relative link in {} Markdown files resolves, headings included",
            files.len()
        );
        Ok(())
    } else {
        Err(format!("{broken} broken documentation link(s)").into())
    }
}

/// The file a link target names: from the repository `root` when the target starts with `/`,
/// otherwise from the `directory` of the file that holds the link.
fn resolve(root: &Path, directory: &Path, target: &str) -> PathBuf {
    match target.strip_prefix('/') {
        Some(from_root) => root.join(from_root),
        None => directory.join(target),
    }
}

/// The lines of `text` outside code blocks, each with its 1-based number.
///
/// A code block opens with a fence of three backticks or three tildes and closes with a fence of
/// the same character, so a block fenced with tildes may contain backtick fences and the reverse.
fn prose_lines(text: &str) -> Vec<(usize, &str)> {
    let mut lines = Vec::new();
    let mut open_fence: Option<&str> = None;
    for (index, line) in text.lines().enumerate() {
        let fence = ["```", "~~~"]
            .into_iter()
            .find(|fence| line.trim_start().starts_with(fence));
        match (open_fence, fence) {
            (None, Some(opened)) => open_fence = Some(opened),
            (Some(open), Some(closed)) if open == closed => open_fence = None,
            _ => {}
        }
        if open_fence.is_none() && fence.is_none() {
            lines.push((index + 1, line));
        }
    }
    lines
}

/// What a link writes after `#` for each heading of the Markdown `text`: the heading in lower case,
/// a `-` for each space and other signs left out. A heading that repeats gets `-1`, then `-2`.
fn headings(text: &str) -> HashSet<String> {
    let mut found = HashSet::new();
    let mut seen: HashMap<String, usize> = HashMap::new();
    for (_, line) in prose_lines(text) {
        let title = line.trim_start_matches('#');
        let level = line.len() - title.len();
        if !(1..=6).contains(&level) || !title.starts_with(' ') {
            continue;
        }
        let name: String = without_targets(title.trim())
            .to_lowercase()
            .chars()
            .filter(|&sign| sign.is_alphanumeric() || matches!(sign, '-' | '_' | ' '))
            .map(|sign| if sign == ' ' { '-' } else { sign })
            .collect();
        let count = seen.entry(name.clone()).or_default();
        found.insert(if *count == 0 {
            name
        } else {
            format!("{name}-{count}")
        });
        *count += 1;
    }
    found
}

/// `title` with the text of each link in it, and not where the link goes.
fn without_targets(title: &str) -> String {
    let mut shown = String::new();
    let mut rest = title;
    while let Some((before, after)) = rest.split_once("](") {
        shown.push_str(before);
        rest = after.split_once(')').map_or("", |(_, behind)| behind);
    }
    shown.push_str(rest);
    shown
}

/// Every relative inline link `[text](target)` outside code blocks and inline code, those to a
/// heading of the same file included.
fn relative_links(text: &str) -> Vec<Link<'_>> {
    let mut links = Vec::new();
    for (number, line) in prose_lines(text) {
        // Splitting on backticks puts inline code at odd positions; only prose is scanned.
        for prose in line.split('`').step_by(2) {
            let mut rest = prose;
            while let Some(start) = rest.find("](") {
                let after = &rest[start + 2..];
                let Some(end) = after.find(')') else {
                    break;
                };
                let target = after[..end].split_whitespace().next().unwrap_or_default();
                let (file_part, heading) = match target.split_once('#') {
                    Some((file_part, heading)) => (file_part, Some(heading)),
                    None => (target, None),
                };
                if is_relative(file_part) || (file_part.is_empty() && heading.is_some()) {
                    links.push(Link {
                        line: number,
                        target: file_part,
                        heading,
                    });
                }
                rest = &after[end + 1..];
            }
        }
    }
    links
}

/// Whether a link target names a local file, rather than a URL or nothing at all.
fn is_relative(target: &str) -> bool {
    !target.is_empty() && !target.contains("://") && !target.starts_with("mailto:")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn targets(text: &str) -> Vec<&str> {
        relative_links(text)
            .into_iter()
            .map(|link| link.target)
            .collect()
    }

    #[test]
    fn finds_relative_links_and_their_lines() {
        let links = relative_links("Intro\nSee [rules](CONTRIBUTING.md) and [plan](docs/plan.md).");
        assert_eq!(
            links,
            [
                Link {
                    line: 2,
                    target: "CONTRIBUTING.md",
                    heading: None,
                },
                Link {
                    line: 2,
                    target: "docs/plan.md",
                    heading: None,
                },
            ]
        );
    }

    #[test]
    fn skips_urls() {
        let text = "[a](https://example.com/#top) [b](mailto:x@example.com)";
        assert!(targets(text).is_empty());
    }

    #[test]
    fn keeps_the_heading_a_link_names() {
        let text = "[a](docs/x.md#two-words) [b](#layout) [c](docs/x.md)";
        let named: Vec<_> = relative_links(text)
            .into_iter()
            .map(|link| (link.target, link.heading))
            .collect();
        assert_eq!(
            named,
            [
                ("docs/x.md", Some("two-words")),
                ("", Some("layout")),
                ("docs/x.md", None)
            ]
        );
    }

    #[test]
    fn writes_headings_as_links_name_them() {
        let text = "# Files, data & plots\n## `a_b` in [the *guide*](x.md)\n### Über uns\n\
                    ## Coming\n```text\n# a comment\n```\n## Coming\n#no-heading";
        let mut found: Vec<_> = headings(text).into_iter().collect();
        found.sort();
        assert_eq!(
            found,
            [
                "a_b-in-the-guide",
                "coming",
                "coming-1",
                "files-data--plots",
                "über-uns"
            ]
        );
    }

    #[test]
    fn drops_anchors_and_titles_from_targets() {
        let text = r#"[a](README.md#layout) [b](docs/x.md "Title")"#;
        assert_eq!(targets(text), ["README.md", "docs/x.md"]);
    }

    #[test]
    fn ignores_link_syntax_inside_inline_code() {
        let text = "Generics: `def f[T](x: T)` and [rules](CONTRIBUTING.md)";
        assert_eq!(targets(text), ["CONTRIBUTING.md"]);
    }

    #[test]
    fn ignores_links_inside_fenced_code() {
        let text = "```markdown\n[a](missing.md)\n```\n[b](present.md)";
        assert_eq!(targets(text), ["present.md"]);
    }

    #[test]
    fn ignores_links_inside_tilde_fences_holding_backtick_fences() {
        let text = "~~~markdown\n```\n[a](missing.md)\n~~~\n[b](present.md)";
        assert_eq!(targets(text), ["present.md"]);
    }

    #[test]
    fn resolves_root_absolute_links_from_the_repository_root() {
        let root = Path::new("/repo");
        let directory = Path::new("/repo/docs/decisions");
        assert_eq!(
            resolve(root, directory, "/ROADMAP.md"),
            Path::new("/repo/ROADMAP.md")
        );
        assert_eq!(
            resolve(root, directory, "0001-modular-crate-architecture.md"),
            Path::new("/repo/docs/decisions/0001-modular-crate-architecture.md")
        );
    }
}
