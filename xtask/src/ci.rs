//! `cargo xtask ci`: every check, cheapest first, stopping at the first failure.
//!
//! `cargo xtask ci --shard K/N` runs one of N parts instead, so CI can spread the tests over N
//! machines ([`crate::shards`]): part 1 runs every check with its share of the tests, and the
//! other parts run only their share of the tests. Together the N parts run exactly what
//! `cargo xtask ci` runs.

use crate::shards::{self, Shard};
use crate::{
    Outcome, architecture, cargo, conflicts, dependencies, examples, links, notices, roadmap,
    workspace_root,
};
use std::process::Command;

/// One check in the CI sequence.
enum Check {
    /// A `cargo` invocation that must succeed.
    Cargo {
        /// Short name printed before the check runs.
        name: &'static str,
        /// Arguments passed to `cargo`.
        arguments: &'static [&'static str],
        /// Extra environment variables for the invocation.
        environment: &'static [(&'static str, &'static str)],
    },
    /// No file holds a leftover merge-conflict marker.
    Conflicts,
    /// The crate dependency rules in `docs/architecture.md`.
    Architecture,
    /// Every relative link in the Markdown documentation resolves.
    Links,
    /// `THIRD-PARTY-NOTICES.md` names every file that points to it, and no file that is gone.
    Notices,
    /// `ROADMAP.md` is well formed and updated by the current change.
    Roadmap,
    /// Every example program is valid Python syntax.
    Examples,
    /// Every external crate passes the license, advisory, ban and source rules in `deny.toml`.
    Dependencies,
    /// Every test in the workspace, or one part's share of them.
    Test,
}

/// The checks `cargo xtask ci` runs, in order. Fast checks come first so failures surface early.
/// Conflict markers come first of all: a marker in a Rust file would otherwise surface as a
/// confusing format or parse error.
const CHECKS: &[Check] = &[
    Check::Conflicts,
    Check::Cargo {
        name: "format",
        arguments: &["fmt", "--all", "--check"],
        environment: &[],
    },
    Check::Roadmap,
    Check::Architecture,
    Check::Links,
    Check::Notices,
    Check::Examples,
    Check::Dependencies,
    Check::Cargo {
        name: "lint",
        arguments: &[
            "clippy",
            "--workspace",
            "--all-targets",
            "--locked",
            "--",
            "--deny",
            "warnings",
        ],
        environment: &[],
    },
    Check::Test,
    Check::Cargo {
        name: "docs",
        arguments: &[
            "doc",
            "--workspace",
            "--no-deps",
            "--document-private-items",
            "--locked",
        ],
        environment: &[("RUSTDOCFLAGS", "--deny warnings")],
    },
];

/// Runs every check in [`CHECKS`], or one part's share of them, and stops at the first failure.
///
/// `arguments` are those after `ci`: nothing, or `--shard K/N`.
///
/// # Errors
///
/// Fails on unknown arguments and on the first check that fails.
pub(crate) fn run(arguments: &[String]) -> Outcome {
    let shard = match arguments {
        [] => None,
        [flag, value] if flag == "--shard" => Some(Shard::parse(value)?),
        _ => {
            return Err(format!(
                "`ci` takes no arguments or `--shard K/N`, not `{}`",
                arguments.join(" ")
            )
            .into());
        }
    };
    for check in CHECKS {
        // Only part 1 runs the checks other than the tests.
        if shard.is_some_and(|shard| shard.index > 1) && !matches!(check, Check::Test) {
            continue;
        }
        println!("==> {}", check.name());
        check.run(shard)?;
    }
    println!("==> all checks passed");
    Ok(())
}

impl Check {
    /// The name printed before the check runs.
    fn name(&self) -> &'static str {
        match self {
            Self::Cargo { name, .. } => name,
            Self::Conflicts => "conflicts",
            Self::Architecture => "architecture",
            Self::Links => "links",
            Self::Notices => "notices",
            Self::Roadmap => "roadmap",
            Self::Examples => "examples",
            Self::Dependencies => "dependencies",
            Self::Test => "test",
        }
    }

    /// Runs the check from the workspace root; the tests are `shard`'s share when there is one.
    fn run(&self, shard: Option<Shard>) -> Outcome {
        match self {
            Self::Cargo {
                name,
                arguments,
                environment,
            } => {
                let status = Command::new(cargo())
                    .args(*arguments)
                    .envs(environment.iter().copied())
                    .current_dir(workspace_root())
                    .status()?;
                if status.success() {
                    Ok(())
                } else {
                    Err(format!("check `{name}` failed ({status})").into())
                }
            }
            Self::Conflicts => conflicts::check(),
            Self::Architecture => architecture::check(),
            Self::Links => links::check(),
            Self::Notices => notices::check(),
            Self::Roadmap => roadmap::check(),
            Self::Examples => examples::check(),
            Self::Dependencies => dependencies::check(),
            Self::Test => match shard {
                Some(shard) => shards::run(shard),
                None => Self::Cargo {
                    name: "test",
                    arguments: &["test", "--workspace", "--locked"],
                    environment: &[],
                }
                .run(None),
            },
        }
    }
}
