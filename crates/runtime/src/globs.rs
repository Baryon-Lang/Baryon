//! `path.glob(pattern)` (roadmap 1.7.107): the paths below a directory that match a pattern of
//! shell wildcards, in safe code the exported function in `abi::paths` calls.
//!
//! A pattern is split at `/` and each piece names one step down, as in Python 3.13's
//! `Path.glob`: a name, a name with wildcards (`*`, `?`, `[a-c]`, `[!a-c]`), `..`, or `**`, which
//! is any number of directories, none included. Three rules are Python's too: a wildcard matches
//! a name that starts with `.`, `**` does not follow symbolic links, and a directory that cannot
//! be read holds nothing.
//!
//! Python gives the paths in the order the system lists them, and one path twice when a pattern
//! with two `**` reaches it two ways. Here they are sorted as [`order`] says and each is given
//! once, so a program does the same on every machine.

use crate::files::{ErrorKind, OsFailure};
use crate::paths::{normalize, order};
use std::fs;
use std::path::{Path, PathBuf};

/// One piece of a pattern: one step from a directory to what is in it.
enum Step {
    /// A name with no wildcard, or `..`, joined as it is.
    Name(String),
    /// A name with wildcards, matched against each entry.
    Wildcard(Vec<Token>),
    /// `**`: the directory itself and every directory below it, or everything below it when it
    /// is the last piece.
    Tree,
    /// A `/` at the end of the pattern: only directories match.
    Directory,
}

/// One part of a name with wildcards.
enum Token {
    /// `*`: any number of characters.
    Many,
    /// `?`: any one character.
    One,
    /// A character that stands for itself.
    Character(char),
    /// `[a-cx]`: one character of the ranges, or, when `negated`, one of none of them.
    Set {
        /// Whether the set starts with `!`.
        negated: bool,
        /// The first and the last character of each range; a lone character is both.
        ranges: Vec<(char, char)>,
    },
}

/// A pattern that `path.glob` takes, read once for the whole search.
pub(crate) struct Pattern(Vec<Step>);

impl Pattern {
    /// Reads `text`. `None` when Python refuses it: an empty pattern, and one that starts at the
    /// root.
    pub(crate) fn new(text: &str) -> Option<Self> {
        if text.starts_with('/') {
            return None;
        }
        let mut steps = Vec::new();
        for piece in text.split('/') {
            match piece {
                "" | "." => {}
                // A second `**` right after one adds nothing.
                "**" if matches!(steps.last(), Some(Step::Tree)) => {}
                "**" => steps.push(Step::Tree),
                _ if piece.contains(['*', '?', '[']) => steps.push(Step::Wildcard(tokens(piece))),
                _ => steps.push(Step::Name(piece.to_owned())),
            }
        }
        if steps.is_empty() {
            return None;
        }
        if text.ends_with('/') {
            steps.push(Step::Directory);
        }
        Some(Self(steps))
    }

    /// The paths below `directory` that match, sorted by their parts, each joined to
    /// `directory`. Cost: every directory the pattern reaches is read once for each way it is
    /// reached, with one allocation for each entry.
    ///
    /// # Errors
    ///
    /// Fails with the kind `INVALID_DATA`, naming `directory`, when a path that matches is not
    /// UTF-8, since a program could not open it again (decision 0036, part 7).
    pub(crate) fn search(&self, directory: &str) -> Result<Vec<String>, OsFailure> {
        let mut found = Vec::new();
        select(Path::new(directory), &self.0, &mut found);
        let mut paths = Vec::with_capacity(found.len());
        for path in found {
            let Some(path) = path.to_str() else {
                let message = "a name that matches the pattern is not UTF-8";
                return Err(OsFailure::new(ErrorKind::InvalidData, message, directory));
            };
            paths.push(normalize(path));
        }
        paths.sort_unstable_by(|a, b| order(a.as_bytes(), b.as_bytes()));
        paths.dedup();
        Ok(paths)
    }
}

/// Adds to `found` what `steps` reach from `path`.
fn select(path: &Path, steps: &[Step], found: &mut Vec<PathBuf>) {
    let Some((step, rest)) = steps.split_first() else {
        if path.symlink_metadata().is_ok() {
            found.push(path.to_owned());
        }
        return;
    };
    match step {
        Step::Name(name) => select(&path.join(name), rest, found),
        // With a `/` at its end, only a directory can be asked about.
        Step::Directory => select(&path.join(""), rest, found),
        Step::Wildcard(tokens) => {
            for entry in entries(path) {
                if !matches(tokens, &entry.file_name().to_string_lossy()) {
                    continue;
                }
                let entry = entry.path();
                if rest.is_empty() {
                    found.push(entry);
                } else if entry.is_dir() {
                    select(&entry, rest, found);
                }
            }
        }
        Step::Tree => {
            // With a `/` at its end, a file is not taken for the directory itself.
            select(&path.join(""), rest, found);
            let mut waiting = vec![path.to_owned()];
            while let Some(directory) = waiting.pop() {
                for entry in entries(&directory) {
                    let below = entry.file_type().is_ok_and(|kind| kind.is_dir());
                    let entry = entry.path();
                    if rest.is_empty() {
                        found.push(entry.clone());
                    } else if below {
                        select(&entry, rest, found);
                    }
                    if below {
                        waiting.push(entry);
                    }
                }
            }
        }
    }
}

/// The entries of `directory`; none when it cannot be read, as in Python.
fn entries(directory: &Path) -> impl Iterator<Item = fs::DirEntry> {
    fs::read_dir(directory).into_iter().flatten().flatten()
}

/// The parts of `piece`, a name with wildcards. A `[` with no `]` stands for itself.
fn tokens(piece: &str) -> Vec<Token> {
    let characters: Vec<char> = piece.chars().collect();
    let mut tokens = Vec::with_capacity(characters.len());
    let mut at = 0;
    while let Some(&character) = characters.get(at) {
        at += 1;
        match character {
            '*' if matches!(tokens.last(), Some(Token::Many)) => {}
            '*' => tokens.push(Token::Many),
            '?' => tokens.push(Token::One),
            '[' => {
                if let Some((set, after)) = set(&characters, at) {
                    tokens.push(set);
                    at = after;
                } else {
                    tokens.push(Token::Character('['));
                }
            }
            _ => tokens.push(Token::Character(character)),
        }
    }
    tokens
}

/// The set whose characters start at `start`, after its `[`, and where the pattern goes on after
/// its `]`; `None` when no `]` closes it. A `]` that comes first is one of its characters, and so
/// is a `-` that comes first or last. A range that runs backwards holds nothing.
fn set(characters: &[char], start: usize) -> Option<(Token, usize)> {
    let negated = characters.get(start) == Some(&'!');
    let first = start + usize::from(negated);
    let length = characters
        .get(first + 1..)?
        .iter()
        .position(|&character| character == ']')?;
    let end = first + 1 + length;
    let mut inside = &characters[first..end];
    let mut ranges = Vec::new();
    while let [low, after @ ..] = inside {
        if let ['-', high, after @ ..] = after {
            if low <= high {
                ranges.push((*low, *high));
            }
            inside = after;
        } else {
            ranges.push((*low, *low));
            inside = after;
        }
    }
    Some((Token::Set { negated, ranges }, end + 1))
}

/// Whether `tokens` match the whole of `name`. Cost: at most the product of the two lengths.
fn matches(tokens: &[Token], name: &str) -> bool {
    let name: Vec<char> = name.chars().collect();
    let (mut token, mut at) = (0, 0);
    // The last `*` met, and where in the name what follows it was last tried.
    let mut retry: Option<(usize, usize)> = None;
    while at < name.len() {
        match tokens.get(token) {
            Some(Token::Many) => {
                token += 1;
                retry = Some((token, at));
                continue;
            }
            Some(one) if takes(one, name[at]) => {
                token += 1;
                at += 1;
                continue;
            }
            _ => {}
        }
        // What follows the last `*` did not match here, so the `*` takes one character more.
        let Some((after, tried)) = retry else {
            return false;
        };
        retry = Some((after, tried + 1));
        (token, at) = (after, tried + 1);
    }
    tokens[token..]
        .iter()
        .all(|token| matches!(token, Token::Many))
}

/// Whether `token`, any but a `*`, matches `character`.
fn takes(token: &Token, character: char) -> bool {
    match token {
        Token::Many | Token::One => true,
        Token::Character(own) => *own == character,
        Token::Set { negated, ranges } => {
            let inside = ranges
                .iter()
                .any(|(low, high)| (low..=high).contains(&&character));
            inside != *negated
        }
    }
}

#[cfg(test)]
mod tests;
