//! Shared `KNOWN` mismatch table verification for the oracle suites (`docs/agent-lanes.md`).
//!
//! When a differential test discovers a mismatch against a reference library, the mismatch is not
//! hidden or loosened: it is listed in the suite's `KNOWN` slice with its roadmap bug row
//! (`1.9.500`–`1.9.999`) so CI remains green while tracking the open bug. When a fix lands and
//! the case passes, this helper fails and reminds the fixer to delete the `KNOWN` entry.

use std::collections::{BTreeMap, BTreeSet};

/// One known differential mismatch awaiting a fix in Claude's lane.
pub(crate) struct KnownMismatch {
    /// Unique identifier of the oracle case that fails today.
    pub(crate) case: &'static str,
    /// Roadmap bug row tracking the fix (for example `"1.9.500"`).
    pub(crate) roadmap: &'static str,
    /// Short summary of what diverges from the oracle.
    pub(crate) summary: &'static str,
}

/// Checks every executed oracle case outcome against `known`.
///
/// # Panics
///
/// Panics if:
/// - `known` lists the same `case` more than once;
/// - any entry in `known` does not match an executed case in `results`;
/// - any executed case not in `known` returns `Err`; or
/// - any executed case listed in `known` now returns `Ok(())` (meaning its `KNOWN` entry must
///   be removed).
pub(crate) fn assert_oracle_results(
    suite: &str,
    known: &[KnownMismatch],
    results: &[(String, Result<(), String>)],
) {
    let mut known_map: BTreeMap<&str, &KnownMismatch> = BTreeMap::new();
    for entry in known {
        assert!(
            known_map.insert(entry.case, entry).is_none(),
            "duplicate KNOWN entry `{}` in oracle suite `{suite}`",
            entry.case
        );
    }

    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut unexpected_failures: Vec<String> = Vec::new();
    let mut newly_passing: Vec<String> = Vec::new();

    for (case, outcome) in results {
        assert!(
            seen.insert(case.as_str()),
            "duplicate executed oracle case `{case}` in suite `{suite}`"
        );
        match (known_map.get(case.as_str()), outcome) {
            (None, Ok(())) => {}
            (None, Err(message)) => {
                unexpected_failures.push(format!("  - {case}: {message}"));
            }
            (Some(entry), Err(_)) => {
                let _ = (entry.roadmap, entry.summary);
            }
            (Some(entry), Ok(())) => {
                newly_passing.push(format!(
                    "  - {} (roadmap {}): {}",
                    entry.case, entry.roadmap, entry.summary
                ));
            }
        }
    }

    let missing: Vec<String> = known_map
        .keys()
        .filter(|&&case| !seen.contains(case))
        .map(|&case| format!("  - {case}"))
        .collect();

    assert!(
        missing.is_empty() && unexpected_failures.is_empty() && newly_passing.is_empty(),
        "oracle suite `{suite}` check failed:\n\
         missing KNOWN cases ({}):\n{}\n\
         unexpected failures ({}):\n{}\n\
         newly passing KNOWN cases — delete their KNOWN entries ({}):\n{}",
        missing.len(),
        missing.join("\n"),
        unexpected_failures.len(),
        unexpected_failures.join("\n"),
        newly_passing.len(),
        newly_passing.join("\n")
    );
}
