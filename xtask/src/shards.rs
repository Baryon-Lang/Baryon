//! `cargo xtask ci --shard K/N`: one of N parts of the workspace's tests, so CI can run the
//! tests on N machines at once instead of one after another on a single machine.
//!
//! `cargo test --workspace` runs each test executable in turn, and the slowest few take most of
//! the time: the end-to-end `build` tests of the driver (about 950 programs compiled and run,
//! over half an hour on a four-core runner) and the hundred or so other driver test targets,
//! each of which builds the runtime before its first test. Spread over N machines, the run
//! takes about one Nth as long. Every part runs on its own machine with its own build, so the
//! parts share nothing and can run in any order.
//!
//! The parts split the work this way, so that together they run every test
//! `cargo test --workspace` runs, each exactly once:
//!
//! - Part 1 runs the unit tests of every library and executable, and every doc test.
//! - Every integration-test target of every workspace crate, as `cargo metadata` lists them,
//!   goes to one part, taken in turn in name order.
//! - The targets in [`SPLIT_TARGETS`] are split further, by test name: their tests are dealt
//!   out to the parts in turn, in name order, and each part runs its own by exact name.

use crate::{Outcome, cargo, workspace_root};
use serde_json::Value;
use std::collections::BTreeMap;
use std::process::Command;

/// Integration-test targets, as package and target name, whose tests are dealt out to every
/// part one by one instead of the whole target going to one part. Only a target that takes
/// much longer than the rest belongs here: each part pays a target's start-up once, so
/// splitting a quick target costs more than it saves.
const SPLIT_TARGETS: &[(&str, &str)] = &[("driver", "build")];

/// One part of N, numbered from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Shard {
    /// This part's number, from 1 to `count`.
    pub(crate) index: usize,
    /// How many parts the tests are split into.
    pub(crate) count: usize,
}

impl Shard {
    /// Reads `K/N`, as `--shard` takes it.
    ///
    /// # Errors
    ///
    /// Fails unless the text is two whole numbers with `1 <= K <= N`.
    pub(crate) fn parse(text: &str) -> Result<Self, String> {
        let invalid = || format!("`--shard` takes K/N with 1 <= K <= N, not `{text}`");
        let (index, count) = text.split_once('/').ok_or_else(invalid)?;
        let index: usize = index.parse().map_err(|_| invalid())?;
        let count: usize = count.parse().map_err(|_| invalid())?;
        if index == 0 || index > count {
            return Err(invalid());
        }
        Ok(Self { index, count })
    }

    /// Whether the item at `position` in a name-ordered list belongs to this part.
    fn takes(self, position: usize) -> bool {
        position % self.count == self.index - 1
    }
}

/// Runs this part's tests and stops at the first failure.
pub(crate) fn run(shard: Shard) -> Outcome {
    if shard.index == 1 {
        cargo_test(&["--workspace", "--lib", "--bins"], &[])?;
        cargo_test(&["--workspace", "--doc"], &[])?;
    }
    for (package, targets) in whole_targets(shard)? {
        let mut arguments = vec!["--package", package.as_str()];
        for target in &targets {
            arguments.extend(["--test", target.as_str()]);
        }
        cargo_test(&arguments, &[])?;
    }
    for &(package, target) in SPLIT_TARGETS {
        let selection = ["--package", package, "--test", target];
        let names = test_names(&selection)?;
        let mine: Vec<&str> = names
            .iter()
            .enumerate()
            .filter(|&(position, _)| shard.takes(position))
            .map(|(_, name)| name.as_str())
            .collect();
        if !mine.is_empty() {
            let mut filter = vec!["--exact"];
            filter.extend(mine);
            cargo_test(&selection, &filter)?;
        }
    }
    Ok(())
}

/// This part's integration-test targets, by package, leaving out [`SPLIT_TARGETS`].
fn whole_targets(
    shard: Shard,
) -> Result<BTreeMap<String, Vec<String>>, Box<dyn std::error::Error>> {
    let mut targets = integration_targets()?;
    targets
        .retain(|(package, target)| !SPLIT_TARGETS.contains(&(package.as_str(), target.as_str())));
    let mut mine: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (position, (package, target)) in targets.into_iter().enumerate() {
        if shard.takes(position) {
            mine.entry(package).or_default().push(target);
        }
    }
    Ok(mine)
}

/// Every integration-test target in the workspace, as package and target name, in name order.
fn integration_targets() -> Result<Vec<(String, String)>, Box<dyn std::error::Error>> {
    let output = Command::new(cargo())
        .args(["metadata", "--format-version", "1", "--no-deps", "--locked"])
        .current_dir(workspace_root())
        .output()?;
    if !output.status.success() {
        return Err(format!(
            "`cargo metadata` failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    let metadata: Value = serde_json::from_slice(&output.stdout)?;
    let packages = metadata["packages"]
        .as_array()
        .ok_or("`cargo metadata` output has no `packages` list")?;
    let mut targets = Vec::new();
    for package in packages {
        let name = package["name"].as_str().unwrap_or_default();
        for target in package["targets"].as_array().into_iter().flatten() {
            let is_test = target["kind"]
                .as_array()
                .is_some_and(|kinds| kinds.iter().any(|kind| kind == "test"));
            if is_test && let Some(target) = target["name"].as_str() {
                targets.push((name.to_owned(), target.to_owned()));
            }
        }
    }
    targets.sort();
    Ok(targets)
}

/// The names of the tests in the target `selection` picks, in name order, from libtest's
/// `--list`.
fn test_names(selection: &[&str]) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let output = Command::new(cargo())
        .args(["test", "--locked", "--quiet"])
        .args(selection)
        .args(["--", "--list", "--format", "terse"])
        .current_dir(workspace_root())
        .output()?;
    if !output.status.success() {
        return Err(format!(
            "listing the tests of `{}` failed:\n{}",
            selection.join(" "),
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    let mut names: Vec<String> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| line.strip_suffix(": test"))
        .map(str::to_owned)
        .collect();
    names.sort();
    Ok(names)
}

/// Runs `cargo test --locked` with `arguments`, passing `filter` to the test executables.
fn cargo_test(arguments: &[&str], filter: &[&str]) -> Outcome {
    let mut command = Command::new(cargo());
    command
        .args(["test", "--locked"])
        .args(arguments)
        .current_dir(workspace_root());
    if !filter.is_empty() {
        command.arg("--").args(filter);
    }
    let status = command.status()?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("`cargo test {}` failed ({status})", arguments.join(" ")).into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_shard() {
        assert_eq!(Shard::parse("2/4"), Ok(Shard { index: 2, count: 4 }));
        assert!(Shard::parse("0/4").is_err());
        assert!(Shard::parse("5/4").is_err());
        assert!(Shard::parse("2").is_err());
        assert!(Shard::parse("a/4").is_err());
    }

    #[test]
    fn every_position_belongs_to_exactly_one_part() {
        let count = 4;
        for position in 0..20 {
            let owners = (1..=count)
                .filter(|&index| Shard { index, count }.takes(position))
                .count();
            assert_eq!(owners, 1);
        }
    }
}
