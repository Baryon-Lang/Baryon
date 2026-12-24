//! Tests of `path.glob` against what CPython 3.13's `pathlib` finds in the same directory.

use super::*;
use std::os::unix::fs::symlink;

/// The files made in the scratch directory, their directories first where they need one.
const FILES: [&str; 14] = [
    "a.fits",
    "b.fits",
    "c.txt",
    ".dot.fits",
    "x[1].fits",
    "é.fits",
    "a-1.fits",
    "night1/m31.fits",
    "night1/raw/1.fits",
    "night2/raw/2.fits",
    "night2/raw/deep/3.fits",
    ".hidden/h.fits",
    "empty/gone",
    "gone",
];

/// A pattern, and what `sorted(set(Path(".").glob(pattern)))` gives in CPython 3.13.
const FOUND: &[(&str, &str)] = &[
    (
        "*.fits",
        ".dot.fits a-1.fits a.fits b.fits broken.fits x[1].fits é.fits",
    ),
    (
        "*",
        ".dot.fits .hidden a-1.fits a.fits b.fits broken.fits c.txt empty night1 night2 x[1].fits é.fits",
    ),
    ("?.fits", "a.fits b.fits é.fits"),
    ("[ab].fits", "a.fits b.fits"),
    ("[!a-c].fits", "é.fits"),
    ("[]x]*", "x[1].fits"),
    ("x[[]1].fits", "x[1].fits"),
    ("a[-0]1.fits", "a-1.fits"),
    ("[c-a]*", ""),
    ("[!c-a].fits", "a.fits b.fits é.fits"),
    ("night?/*.fits", "night1/m31.fits"),
    ("*/raw/*.fits", "night1/raw/1.fits night2/raw/2.fits"),
    (
        "**/*.fits",
        ".dot.fits .hidden/h.fits a-1.fits a.fits b.fits broken.fits night1/m31.fits night1/raw/1.fits night2/raw/2.fits night2/raw/deep/3.fits x[1].fits é.fits",
    ),
    (
        "**",
        ". .dot.fits .hidden .hidden/h.fits a-1.fits a.fits b.fits broken.fits c.txt empty night1 night1/m31.fits night1/raw night1/raw/1.fits night2 night2/link night2/raw night2/raw/2.fits night2/raw/deep night2/raw/deep/3.fits x[1].fits é.fits",
    ),
    (
        "**/",
        ". .hidden empty night1 night1/raw night2 night2/raw night2/raw/deep",
    ),
    ("night1/", "night1"),
    ("*/", ".hidden empty night1 night2"),
    ("a.fits/", ""),
    ("a.fits", "a.fits"),
    ("none.fits", ""),
    ("broken.fits", "broken.fits"),
    (
        "**/raw/**/*.fits",
        "night1/raw/1.fits night2/raw/2.fits night2/raw/deep/3.fits",
    ),
    ("**/raw", "night1/raw night2/raw"),
    ("night1/../*.txt", "night1/../c.txt"),
    (
        "night2/**/*.fits",
        "night2/raw/2.fits night2/raw/deep/3.fits",
    ),
    ("**/**/3.fits", "night2/raw/deep/3.fits"),
    ("*/..", ".hidden/.. empty/.. night1/.. night2/.."),
    ("./*.txt", "c.txt"),
    ("no/*", ""),
    ("a.fits/*", ""),
    ("a.fits/**", ""),
    ("[a", ""),
    ("*[", ""),
    ("**.txt", "c.txt"),
    ("night2/link/*.fits", "night2/link/m31.fits"),
];

/// Every kind of pattern, from a directory given by its path, whose own part is taken off again.
#[test]
fn finds_what_cpython_finds() {
    let root = std::env::temp_dir().join(format!("baryon-globs-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    for file in FILES {
        let file = root.join(file);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, "").unwrap();
        if file.ends_with("gone") {
            fs::remove_file(&file).unwrap();
        }
    }
    symlink("../night1", root.join("night2/link")).unwrap();
    symlink("nowhere", root.join("broken.fits")).unwrap();
    let root = root.to_str().unwrap();
    for (pattern, expected) in FOUND {
        let found = Pattern::new(pattern).unwrap().search(root).unwrap();
        let found: Vec<&str> = found
            .iter()
            .map(|path| match path.strip_prefix(root).unwrap() {
                "" => ".",
                below => &below[1..],
            })
            .collect();
        assert_eq!(found.join(" "), *expected, "{pattern}");
    }
    fs::remove_dir_all(root).unwrap();
}

/// Python refuses these with a `ValueError` or a `NotImplementedError`.
#[test]
fn an_empty_pattern_and_one_from_the_root_are_refused() {
    for pattern in ["", ".", "./", "/", "/data/*.fits"] {
        assert!(Pattern::new(pattern).is_none(), "{pattern:?}");
    }
}

/// A `*` tried at many places does not take time without end.
#[test]
fn many_stars_match_in_little_time() {
    let name = "a".repeat(2_000);
    assert!(!matches(&tokens(&format!("{}b", "a*".repeat(20))), &name));
    assert!(matches(&tokens(&"a*".repeat(20)), &name));
}
