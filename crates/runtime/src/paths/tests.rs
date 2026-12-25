//! Tests of paths and directories: the text functions against what CPython 3.13's
//! `pathlib.PurePosixPath` gives, and the file-system functions in a scratch directory.

use super::*;

/// A text, then what `Path(text)` gives in CPython 3.13: `str(path)`, `path.name`,
/// `path.stem`, `path.suffix` and `str(path.parent)`.
const PARTS: [(&str, &str, &str, &str, &str, &str); 29] = [
    ("", ".", "", "", "", "."),
    (".", ".", "", "", "", "."),
    ("..", "..", "..", "..", "", "."),
    ("/", "/", "", "", "", "/"),
    ("//", "//", "", "", "", "//"),
    ("///", "/", "", "", "", "/"),
    ("a", "a", "a", "a", "", "."),
    ("a/", "a", "a", "a", "", "."),
    ("./a", "a", "a", "a", "", "."),
    ("a/.", "a", "a", "a", "", "."),
    ("a//b/", "a/b", "b", "b", "", "a"),
    ("a/./b", "a/b", "b", "b", "", "a"),
    ("a/..", "a/..", "..", "..", "", "a"),
    ("/a", "/a", "a", "a", "", "/"),
    ("//a", "//a", "a", "a", "", "//"),
    ("///a", "/a", "a", "a", "", "/"),
    ("/a/b.c", "/a/b.c", "b.c", "b", ".c", "/a"),
    (
        "runs/out.csv",
        "runs/out.csv",
        "out.csv",
        "out",
        ".csv",
        "runs",
    ),
    ("a.tar.gz", "a.tar.gz", "a.tar.gz", "a.tar", ".gz", "."),
    (".bashrc", ".bashrc", ".bashrc", ".bashrc", "", "."),
    ("a.", "a.", "a.", "a.", "", "."),
    (".a.", ".a.", ".a.", ".a.", "", "."),
    ("...", "...", "...", "...", "", "."),
    ("a..b", "a..b", "a..b", "a.", ".b", "."),
    ("a. ", "a. ", "a. ", "a", ". ", "."),
    ("dir.d/file", "dir.d/file", "file", "file", "", "dir.d"),
    ("é/ü.txt", "é/ü.txt", "ü.txt", "ü", ".txt", "é"),
    ("/.", "/", "", "", "", "/"),
    ("../x", "../x", "x", "x", "", ".."),
];

/// A path, a text, and what `str(Path(path) / text)` gives in CPython 3.13.
const JOINS: [(&str, &str, &str); 14] = [
    ("runs", "out.csv", "runs/out.csv"),
    (".", "a", "a"),
    ("/", "a", "/a"),
    ("//", "a", "//a"),
    ("a", "/b", "/b"),
    ("a", "", "a"),
    ("a", ".", "a"),
    (".", ".", "."),
    ("a", "b//c/", "a/b/c"),
    ("a", "../b", "a/../b"),
    ("/a", "b", "/a/b"),
    ("a", "//b", "//b"),
    ("a", "///b", "/b"),
    (".", "", "."),
];

/// A new empty directory for one test, named after it, and its path as text.
fn scratch(test: &str) -> String {
    let directory =
        std::env::temp_dir().join(format!("baryon-paths-{test}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).unwrap();
    directory.to_str().unwrap().to_owned()
}

#[test]
fn the_parts_of_a_path_match_cpython() {
    for (text, path, expected_name, expected_stem, expected_suffix, expected_parent) in PARTS {
        let normal = normalize(text);
        assert_eq!(normal, path, "Path({text:?})");
        assert_eq!(normalize(&normal), path, "Path({path:?}) is already normal");
        assert_eq!(name(&normal), expected_name, "Path({text:?}).name");
        assert_eq!(stem(&normal), expected_stem, "Path({text:?}).stem");
        assert_eq!(suffix(&normal), expected_suffix, "Path({text:?}).suffix");
        assert_eq!(parent(&normal), expected_parent, "Path({text:?}).parent");
    }
}

#[test]
fn joining_matches_cpython() {
    for (path, other, expected) in JOINS {
        assert_eq!(join(path, other), expected, "Path({path:?}) / {other:?}");
    }
}

#[test]
fn asks_the_file_system_what_a_path_names() {
    let directory = scratch("asks");
    let file = join(&directory, "data.txt");
    fs::write(&file, "1\n").unwrap();
    let missing = join(&directory, "missing");

    assert!(exists(&directory) && is_directory(&directory) && !is_file(&directory));
    assert!(exists(&file) && is_file(&file) && !is_directory(&file));
    assert!(!exists(&missing) && !is_file(&missing) && !is_directory(&missing));
    // A file used as a directory is an error to the operating system and `False` here.
    assert!(!exists(&join(&file, "below")));
    fs::remove_dir_all(&directory).unwrap();
}

#[test]
fn lists_a_directory_by_name_or_joined() {
    let directory = scratch("lists");
    for name in ["b.txt", "a.txt"] {
        fs::write(join(&directory, name), "").unwrap();
    }
    fs::create_dir(join(&directory, "sub")).unwrap();

    let mut names = list_directory(&directory, false).unwrap();
    names.sort();
    assert_eq!(names, ["a.txt", "b.txt", "sub"]);
    let mut paths = list_directory(&directory, true).unwrap();
    paths.sort();
    let expected = ["a.txt", "b.txt", "sub"].map(|name| format!("{directory}/{name}"));
    assert_eq!(paths, expected);

    let file = join(&directory, "a.txt");
    let failure = list_directory(&file, false).unwrap_err();
    assert_eq!(
        (failure.kind, failure.errno, failure.filename.as_str()),
        (ErrorKind::NotADirectory, 20, file.as_str())
    );
    let missing = join(&directory, "missing");
    let failure = list_directory(&missing, true).unwrap_err();
    assert_eq!(
        (failure.kind, failure.strerror.as_str()),
        (ErrorKind::FileNotFound, "No such file or directory")
    );
    fs::remove_dir_all(&directory).unwrap();
}

#[cfg(unix)]
#[test]
fn marks_directories_and_links_to_them() {
    let directory = scratch("marks");
    fs::write(join(&directory, "file"), "").unwrap();
    fs::create_dir(join(&directory, "folder")).unwrap();
    for (target, link) in [
        ("folder", "to-folder"),
        ("file", "to-file"),
        ("none", "to-none"),
    ] {
        std::os::unix::fs::symlink(target, join(&directory, link)).unwrap();
    }
    let mut names = marked_entries(&directory).unwrap();
    names.sort();
    let expected = ["file", "folder/", "to-file", "to-folder//", "to-none"];
    assert_eq!(names, expected);
    let failure = marked_entries(&join(&directory, "none")).unwrap_err();
    assert_eq!(failure.kind, ErrorKind::FileNotFound);
    fs::remove_dir_all(&directory).unwrap();
}

#[cfg(unix)]
#[test]
fn a_name_that_is_not_utf8_fails_the_listing() {
    use std::os::unix::ffi::OsStrExt;

    let directory = scratch("bytes");
    let bad = Path::new(&directory).join(std::ffi::OsStr::from_bytes(b"caf\xe9"));
    // A file system that stores only UTF-8 names, as macOS's does, refuses the name; then
    // there is nothing to list wrongly.
    if fs::write(bad, "").is_ok() {
        let failure = list_directory(&directory, false).unwrap_err();
        assert_eq!(
            failure,
            OsFailure::new(
                ErrorKind::InvalidData,
                "a name in the directory is not UTF-8",
                &directory
            )
        );
    }
    fs::remove_dir_all(&directory).unwrap();
}

#[test]
fn removes_and_renames_files() {
    let directory = scratch("removes");
    let (old, new) = (join(&directory, "old.txt"), join(&directory, "new.txt"));
    fs::write(&old, "kept").unwrap();
    fs::write(&new, "replaced").unwrap();

    rename(&old, &new).unwrap();
    assert!(!exists(&old));
    assert_eq!(fs::read_to_string(&new).unwrap(), "kept");
    let failure = rename(&old, &new).unwrap_err();
    assert_eq!(
        (failure.kind, failure.errno, failure.filename.as_str()),
        (ErrorKind::FileNotFound, 2, old.as_str())
    );

    remove(&new).unwrap();
    assert!(!exists(&new));
    let failure = remove(&new).unwrap_err();
    assert_eq!(
        (failure.kind, failure.errno, failure.filename.as_str()),
        (ErrorKind::FileNotFound, 2, new.as_str())
    );
    // Removing a directory fails: `IS_A_DIRECTORY` on Linux and `PERMISSION` on macOS, as
    // Python's `os.remove` does on each.
    assert!(remove(&directory).is_err());
    fs::remove_dir_all(&directory).unwrap();
}

#[test]
fn gives_the_size_of_a_file() {
    let directory = scratch("sizes");
    let (empty, full) = (join(&directory, "empty"), join(&directory, "full"));
    fs::write(&empty, "").unwrap();
    fs::write(&full, "énergie\n").unwrap();
    assert_eq!(file_fact(&empty, 0).unwrap(), 0);
    assert_eq!(file_fact(&full, 0).unwrap(), 9);
    assert!(file_fact(&directory, 0).is_ok());
    let none = join(&directory, "none");
    let failure = file_fact(&none, 0).unwrap_err();
    assert_eq!(
        (failure.kind, failure.errno, failure.filename.as_str()),
        (ErrorKind::FileNotFound, 2, none.as_str())
    );
    fs::remove_dir_all(&directory).unwrap();
}

#[test]
fn makes_one_directory_or_every_missing_one() {
    let directory = scratch("makes");
    let one = join(&directory, "one");
    make_directory(&one).unwrap();
    assert!(is_directory(&one));
    let failure = make_directory(&one).unwrap_err();
    assert_eq!(
        (failure.kind, failure.errno, failure.filename.as_str()),
        (ErrorKind::FileExists, 17, one.as_str())
    );
    let deep = join(&directory, "a/b/c");
    let failure = make_directory(&deep).unwrap_err();
    assert_eq!((failure.kind, failure.errno), (ErrorKind::FileNotFound, 2));

    make_directories(&deep, false).unwrap();
    assert!(is_directory(&deep));
    let failure = make_directories(&deep, false).unwrap_err();
    assert_eq!(
        (failure.kind, failure.filename.as_str()),
        (ErrorKind::FileExists, deep.as_str())
    );
    make_directories(&deep, true).unwrap();
    // A path written with a `/` at its end names the same directory.
    make_directories(&format!("{directory}/x/y/"), false).unwrap();
    assert!(is_directory(&join(&directory, "x/y")));
    // `new/.` makes `new`, its parents first, and then exists (roadmap 1.9.916).
    make_directories(&format!("{directory}/dot/sub/."), true).unwrap();
    assert!(is_directory(&join(&directory, "dot/sub")));
    make_directories(&format!("{directory}/dot/sub/./"), true).unwrap();
    let failure = make_directories(&format!("{directory}/dot/sub/."), false).unwrap_err();
    assert_eq!(failure.kind, ErrorKind::FileExists);

    // `exist_ok` forgives a directory, never a file.
    let file = join(&directory, "file");
    fs::write(&file, "").unwrap();
    let failure = make_directories(&file, true).unwrap_err();
    assert_eq!(failure.kind, ErrorKind::FileExists);
    // A file on the way is not a directory to make one in.
    let failure = make_directories(&join(&file, "below/deeper"), true).unwrap_err();
    assert_eq!(failure.kind, ErrorKind::NotADirectory);
    fs::remove_dir_all(&directory).unwrap();
}

/// `mkdir(exist_ok=True)` forgives a directory, never a file or a missing parent.
#[test]
fn makes_a_directory_that_may_exist() {
    let directory = scratch("missing");
    let new = join(&directory, "new");
    make_missing_directory(&new).unwrap();
    make_missing_directory(&new).unwrap();
    let file = join(&directory, "file");
    fs::write(&file, "").unwrap();
    let failure = make_missing_directory(&file).unwrap_err();
    assert_eq!(failure.kind, ErrorKind::FileExists);
    let failure = make_missing_directory(&join(&directory, "a/b")).unwrap_err();
    assert_eq!(failure.kind, ErrorKind::FileNotFound);
    fs::remove_dir_all(&directory).unwrap();
}

/// The order CPython 3.13 sorts the same `Path`s in.
#[test]
fn paths_are_ordered_part_by_part() {
    let mut paths = [
        "a-b", "a/c", "a", "B", "a/b/c", "/a", "..", "a b", "é", "a.fits",
    ];
    paths.sort_by(|a, b| order(a.as_bytes(), b.as_bytes()));
    let expected = [
        "/a", "..", "B", "a", "a/b/c", "a/c", "a b", "a-b", "a.fits", "é",
    ];
    assert_eq!(paths, expected);
}

#[test]
fn gives_the_current_directory() {
    let expected = std::env::current_dir().unwrap();
    assert_eq!(current_directory().unwrap(), expected.to_str().unwrap());
}

/// A private folder is its owner's alone, and is never one that was there, by a link either.
#[test]
fn a_private_folder_is_new_and_closed_to_others() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let scratch = std::env::temp_dir().join(format!("baryon-private-{}", std::process::id()));
    fs::create_dir_all(&scratch).unwrap();
    let path = |name: &str| scratch.join(name).to_str().unwrap().to_owned();
    copy("", &path("new"), COPY_PRIVATE_FOLDER).unwrap();
    let made = fs::metadata(path("new")).unwrap();
    assert_eq!(made.permissions().mode() & 0o777, 0o700);
    symlink("nowhere", path("link")).unwrap();
    for taken in ["new", "link"] {
        let failure = copy("", &path(taken), COPY_PRIVATE_FOLDER).unwrap_err();
        assert_eq!(failure.kind, ErrorKind::FileExists);
    }
    assert!(!scratch.join("nowhere").exists());
    fs::remove_dir_all(&scratch).unwrap();
}

/// `copy` copies the bytes, permissions and times asked for, or a link itself, refuses a file onto
/// itself without emptying it, and `remove_tree` leaves what a link inside names.
#[test]
fn files_and_trees_are_copied_and_removed() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let scratch = std::env::temp_dir().join(format!("baryon-copies-{}", std::process::id()));
    fs::create_dir_all(scratch.join("tree/inner")).unwrap();
    let path = |name: &str| scratch.join(name).to_str().unwrap().to_owned();
    fs::write(path("run.sh"), "echo\n").unwrap();
    fs::set_permissions(path("run.sh"), fs::Permissions::from_mode(0o750)).unwrap();
    let long_ago = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000);
    let times = fs::FileTimes::new().set_modified(long_ago);
    let file = fs::File::open(path("run.sh")).unwrap();
    file.set_times(times).unwrap();

    copy(&path("run.sh"), &path("bytes"), COPY_BYTES).unwrap();
    assert_eq!(fs::read_to_string(path("bytes")).unwrap(), "echo\n");
    assert_ne!(
        fs::metadata(path("bytes")).unwrap().modified().unwrap(),
        long_ago
    );
    let everything = COPY_BYTES + COPY_PERMISSIONS + COPY_TIMES;
    copy(&path("run.sh"), &path("tree/inner/all"), everything).unwrap();
    let copied = fs::metadata(path("tree/inner/all")).unwrap();
    assert_eq!(copied.permissions().mode() & 0o777, 0o750);
    assert_eq!(copied.modified().unwrap(), long_ago);

    assert!(copy(&path("run.sh"), &path("run.sh"), COPY_BYTES).is_err());
    assert_eq!(fs::read_to_string(path("run.sh")).unwrap(), "echo\n");
    assert!(copy(&path("tree"), &path("other"), COPY_BYTES).is_err());
    assert!(copy(&path("missing"), &path("other"), COPY_BYTES).is_err());

    symlink(path("run.sh"), path("tree/link")).unwrap();
    symlink("nowhere", path("lost")).unwrap();
    copy(&path("lost"), &path("tree/lost"), COPY_LINK).unwrap();
    let named = fs::read_link(path("tree/lost")).unwrap();
    assert_eq!(named, Path::new("nowhere"));
    assert!(copy(&path("lost"), &path("bytes"), COPY_LINK).is_err());
    let refused = copy(&path("run.sh"), &path("other"), COPY_LINK).unwrap_err();
    assert_eq!(refused.errno, 22);
    symlink(path("tree"), path("shortcut")).unwrap();
    assert!(remove_tree(&path("shortcut")).is_err());
    for name in [
        "shortcut/",
        "shortcut/.",
        "shortcut/./",
        "tree/.",
        "tree/..",
    ] {
        assert!(remove_tree(&path(name)).is_err());
    }
    assert!(scratch.join("tree/inner/all").exists());
    assert!(remove_tree(&path("run.sh")).is_err());
    assert!(remove_directory(&path("tree")).is_err());
    remove_tree(&path("tree")).unwrap();
    assert!(!scratch.join("tree").exists() && scratch.join("run.sh").exists());
    fs::remove_dir_all(&scratch).unwrap();
}

/// Before a move to another disk, a link where a file goes is removed and what it names stays, and
/// a directory that would land inside itself is refused, by its own path or through a link.
#[test]
fn a_move_replaces_a_link_and_stays_out_of_itself() {
    use std::os::unix::fs::symlink;
    let scratch = std::env::temp_dir().join(format!("baryon-moves-{}", std::process::id()));
    fs::create_dir_all(scratch.join("tree/inner")).unwrap();
    let path = |name: &str| scratch.join(name).to_str().unwrap().to_owned();
    fs::write(path("new"), "new").unwrap();
    fs::write(path("kept"), "kept").unwrap();
    symlink("kept", path("link")).unwrap();
    symlink("tree/inner", path("shortcut")).unwrap();

    copy(&path("new"), &path("link"), COPY_MOVING).unwrap();
    assert!(fs::symlink_metadata(path("link")).is_err());
    copy(&path("new"), &path("kept"), COPY_MOVING).unwrap();
    assert_eq!(fs::read_to_string(path("kept")).unwrap(), "kept");

    for inside in ["tree/tree", "tree/inner/tree", "shortcut/tree"] {
        let refused = copy(&path("tree"), &path(inside), COPY_MOVING).unwrap_err();
        assert_eq!(refused.strerror, "cannot move a directory into itself");
    }
    copy(&path("tree"), &path("tree2"), COPY_MOVING).unwrap();
    fs::remove_dir_all(&scratch).unwrap();
}

/// The times of a file count nanoseconds since 1970, and only the link itself is a link.
#[test]
fn gives_the_times_of_a_file_and_whether_it_is_a_link() {
    let directory = scratch("facts");
    let (file, link) = (join(&directory, "file"), join(&directory, "link"));
    fs::write(&file, "x").unwrap();
    std::os::unix::fs::symlink(&file, &link).unwrap();
    for what in 1..=3 {
        // 2026-01-01 00:00:00 UTC.
        assert!(file_fact(&file, what).unwrap() > 1_767_225_600_000_000_000);
    }
    assert_eq!(file_fact(&file, 1).unwrap(), file_fact(&link, 1).unwrap());
    assert_eq!(file_fact(&file, 4).unwrap(), 0);
    assert_eq!(file_fact(&link, 4).unwrap(), 1);
    fs::remove_dir_all(&directory).unwrap();
}
