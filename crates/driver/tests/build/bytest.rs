//! The `bytest` module (decision 0082, roadmap 1.7.25), built and run by `baryon test`:
//! `bytest.warns` passes a test whose block issues a matching warning, keeps the block's
//! warnings, and fails one whose block does not, with pytest's "DID NOT WARN" text.

use super::{BARYON, build_runtime, package};
use std::process::Command;

/// One test passes, and three fail: no warning, a message that does not start as `match=`
/// says, and another category.
#[test]
fn warns_passes_and_fails_as_pytest_does() {
    build_runtime();
    let directory = package("bytest-warns", &[("main.byn", PROGRAM)]).unwrap();
    let tested = Command::new(BARYON)
        .arg("test")
        .arg(directory.join("package"))
        .env_remove("BARYON_WARNINGS")
        .output()
        .unwrap();
    assert_eq!(tested.status.code(), Some(1));
    let report = String::from_utf8_lossy(&tested.stdout);
    for line in [
        "test main.test_warns ... ok",
        "test main.test_no_warning ... FAILED",
        "panic: DID NOT WARN. No warnings of type ErfaWarning were emitted.",
        "panic: DID NOT WARN. No warnings of type ErfaWarning matching 'year' were emitted.",
        "panic: DID NOT WARN. No warnings of type RuntimeWarning were emitted.",
        "test result: FAILED. 1 passed; 3 failed",
    ] {
        assert!(report.contains(line), "{line} is missing from:\n{report}");
    }
}

/// The tests of `warns_passes_and_fails_as_pytest_does`.
const PROGRAM: &str = r#"import bytest
import warnings


class ErfaWarning(Warning):
    """A dubious ERFA result."""


def to_jd(year: int) -> float:
    if year > 2028:
        warnings.warn(f"dubious year {year}", ErfaWarning)
    return 2451545.0


@test
def test_warns():
    with bytest.warns(ErfaWarning, match="dubious"):
        jd = to_jd(2100)
    with bytest.warns(Warning) as record:
        jd = to_jd(2100)
        jd = to_jd(2101)
    assert len(record.records()) == 2
    assert record.records()[1].message == "dubious year 2101"


@test
def test_no_warning():
    with bytest.warns(ErfaWarning):
        jd = to_jd(2000)


@test
def test_wrong_match():
    with bytest.warns(ErfaWarning, match="year"):
        jd = to_jd(2100)


@test
def test_wrong_category():
    with bytest.warns(RuntimeWarning):
        jd = to_jd(2100)
"#;
