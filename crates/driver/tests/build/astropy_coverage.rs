//! The transition guide from `AstroPy` (roadmap 4.2.11): its coverage list,
//! `docs/reference/astropy-coverage.md`, `astropy-coverage-stats-to-wcs.md` and
//! `astropy-coverage-table.md`, checked against the public names of `AstroPy` 8.0.3 that
//! `tests/fixtures/astropy_names/record.py` recorded from `AstroPy`'s source.
//!
//! A name `AstroPy` adds, or a name the list drops, fails the test, so the list stays whole as
//! `AstroPy` grows and as `AstroBaryon`'s rows add their entries.

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::Path;

/// The statuses an entry may have, as the coverage list defines them.
const STATUSES: [&str; 3] = ["Mapped", "Not provided", "Not yet built"];

#[test]
fn every_astropy_name_is_in_the_coverage_list() -> io::Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let recorded = fs::read_to_string(root.join("tests/fixtures/astropy_names/public_names.txt"))?;
    let expected: BTreeSet<String> = recorded.lines().map(str::to_owned).collect();
    assert_eq!(expected.len(), 919);
    let pages = root.join("../../docs/reference");
    let text = fs::read_to_string(pages.join("astropy-coverage.md"))?
        + &fs::read_to_string(pages.join("astropy-coverage-stats-to-wcs.md"))?
        + &fs::read_to_string(pages.join("astropy-coverage-table.md"))?;
    let mut listed = BTreeSet::new();
    let mut subpackage = String::new();
    for line in text.lines() {
        if let Some(heading) = line.strip_prefix("## ") {
            subpackage = heading.trim_matches('`').replace("astropy.", "");
            continue;
        }
        let Some(row) = line.strip_prefix("| `") else {
            continue;
        };
        let (name, rest) = row.split_once("` |").unwrap_or((row, ""));
        let status = rest.split(" | ").next().unwrap_or("").trim();
        assert!(STATUSES.contains(&status), "`{name}` has status `{status}`");
        let entry = format!("{subpackage} {name}");
        assert!(listed.insert(entry.clone()), "{entry} is listed twice");
    }
    let missing: Vec<&String> = expected.difference(&listed).collect();
    let extra: Vec<&String> = listed.difference(&expected).collect();
    assert!(
        missing.is_empty() && extra.is_empty(),
        "missing {missing:?}, extra {extra:?}"
    );
    Ok(())
}
