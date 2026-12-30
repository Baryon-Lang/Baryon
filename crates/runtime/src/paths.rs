//! Paths and directories (decision 0036, parts 1 and 7): the parts of a `pathlib.Path`, what it
//! asks the file system, and the directory functions of `os`, in safe code the exported
//! functions in `abi::paths` call.
//!
//! A `Path` holds its text in the form Python's `pathlib` keeps on Linux and macOS: components
//! separated by one `/`, no empty or `.` component, no `/` at the end, and `.` for the empty
//! path. [`normalize`] and [`join`] make that form; [`name`], [`stem`], [`suffix`] and
//! [`parent`] read it and never touch the file system. Each gives what `pathlib.PurePosixPath`
//! gives for the same text, which the tests pin against values CPython 3.13 printed.
//!
//! The functions that touch the file system use Rust's standard library, and every failure is
//! an [`OsFailure`], which compiled code receives as an `OSError`.

use crate::files::{ErrorKind, OsFailure};
use std::cmp::Ordering;
use std::os::unix::fs::{DirBuilderExt, FileTypeExt, MetadataExt, OpenOptionsExt};
use std::path::Path;
use std::{fs, io};

/// The operating system's number for "No such file or directory", on Linux and macOS alike.
const NOT_FOUND: i32 = 2;

/// What to say under an uncaught `OSError` with the number `errno` about `path`: the folder of
/// `path` that is not there, or the folder a relative `path` was looked for in, which is where the
/// program was started and not where its source is. `None` for any other error, for no path, and
/// for a file missing from a folder named from the root, which the path says already. A bare name
/// with no extension, such as `git`, gets none either: it is most likely a program `subprocess`
/// looked for in the folders of `PATH`, and the error does not say which of the two it was.
pub(crate) fn missing_note(errno: i32, path: &str) -> Option<String> {
    if errno != NOT_FOUND || path.is_empty() {
        return None;
    }
    let path = Path::new(path);
    let folder = path.parent().filter(|folder| folder.as_os_str() != "");
    let started = std::env::current_dir().ok()?;
    if let Some(folder) = folder.filter(|folder| !folder.exists()) {
        let place = if folder.is_relative() {
            format!(" in {}, where the program was started", started.display())
        } else {
            String::new()
        };
        return Some(format!("there is no folder {}{place}", folder.display()));
    }
    let program = folder.is_none() && path.extension().is_none();
    (path.is_relative() && !program).then(|| {
        format!(
            "there is no such file in {}, where the program was started",
            started.display()
        )
    })
}

/// How many bytes at the start of `text` are its root: 2 for exactly two slashes, which POSIX
/// lets a system give a meaning of its own and `pathlib` therefore keeps, 1 for one slash or
/// for three and more, which mean one, and 0 for a relative path.
fn root_length(text: &str) -> usize {
    let slashes = text.bytes().take_while(|&byte| byte == b'/').count();
    match slashes {
        0 => 0,
        2 => 2,
        _ => 1,
    }
}

/// The components of `text` that `pathlib` keeps: every piece between slashes that is not empty
/// and not `.`.
fn components(text: &str) -> impl Iterator<Item = &str> {
    text.split('/')
        .filter(|component| !component.is_empty() && *component != ".")
}

/// The path with the root `root` and the components `kept`, in the form `pathlib` keeps.
fn build<'a>(root: &str, kept: impl Iterator<Item = &'a str>) -> String {
    let mut path = root.to_owned();
    for component in kept {
        if path.len() > root.len() {
            path.push('/');
        }
        path.push_str(component);
    }
    if path.is_empty() {
        path.push('.');
    }
    path
}

/// `Path(text)`: `text` in the form `pathlib` keeps, so `runs//out/` gives `runs/out`, `./a`
/// gives `a` and the empty text gives `.`. `..` is kept, since removing it would change what a
/// path through a symbolic link names.
pub(crate) fn normalize(text: &str) -> String {
    build(&text[..root_length(text)], components(text))
}

/// `path / other`: the two joined, in the form `pathlib` keeps. An `other` that starts with `/`
/// replaces `path`, as in Python. `path` is in that form already.
pub(crate) fn join(path: &str, other: &str) -> String {
    if other.starts_with('/') {
        return normalize(other);
    }
    let root = &path[..root_length(path)];
    build(root, components(path).chain(components(other)))
}

/// `path.name`: the last component, or the empty text for `.` and for a root.
pub(crate) fn name(path: &str) -> &str {
    let rest = &path[root_length(path)..];
    if rest == "." {
        return "";
    }
    rest.rsplit('/').next().unwrap_or("")
}

/// Where the suffix of the file name `name` starts: its last `.`, unless that is the first
/// character, as in `.bashrc`, or the last, as in `a.`; `None` when there is no suffix.
fn suffix_start(name: &str) -> Option<usize> {
    name.rfind('.')
        .filter(|&dot| dot > 0 && dot + 1 < name.len())
}

/// `path.suffix`: the name's last `.` and what follows, such as `.csv`, or the empty text.
pub(crate) fn suffix(path: &str) -> &str {
    let name = name(path);
    suffix_start(name).map_or("", |dot| &name[dot..])
}

/// `path.stem`: the name without its suffix.
pub(crate) fn stem(path: &str) -> &str {
    let name = name(path);
    suffix_start(name).map_or(name, |dot| &name[..dot])
}

/// `path.parent`: the path without its last component. A single name gives `.`, and `.` and a
/// root give themselves.
pub(crate) fn parent(path: &str) -> &str {
    let root = root_length(path);
    let rest = &path[root..];
    if rest.is_empty() || rest == "." {
        return path;
    }
    match rest.rfind('/') {
        Some(slash) => &path[..root + slash],
        None if root > 0 => &path[..root],
        None => ".",
    }
}

/// How Python orders two paths: part by part, so `a/b` comes before `a-b`, though `-` comes
/// before `/` in a text. `a` and `b` are the bytes of two paths in the form `pathlib` keeps.
pub(crate) fn order(a: &[u8], b: &[u8]) -> Ordering {
    // The end of a part comes before any character.
    let rank = |&byte: &u8| if byte == b'/' { 0 } else { u16::from(byte) + 1 };
    a.iter().map(rank).cmp(b.iter().map(rank))
}

/// `path.exists()`: whether `path` names anything, following symbolic links. Any failure to
/// find out, such as a directory that may not be searched, is `false`, as in Python.
pub(crate) fn exists(path: &str) -> bool {
    fs::metadata(path).is_ok()
}

/// `path.is_file()`: whether `path` names a regular file, following symbolic links.
pub(crate) fn is_file(path: &str) -> bool {
    fs::metadata(path).is_ok_and(|metadata| metadata.is_file())
}

/// `path.is_dir()`: whether `path` names a directory, following symbolic links.
pub(crate) fn is_directory(path: &str) -> bool {
    fs::metadata(path).is_ok_and(|metadata| metadata.is_dir())
}

/// `os.listdir(path)`, or `path.iterdir()` when `joined`: the name of every entry of the
/// directory `path` but `.` and `..`, in the order the operating system gives, each joined to
/// `path` when `joined`. Cost: one allocation per entry.
///
/// # Errors
///
/// Fails when the directory cannot be read, and with the kind `INVALID_DATA`, naming the
/// directory, when an entry's name is not UTF-8: a program could not open that name again
/// (decision 0036, part 7).
pub(crate) fn list_directory(path: &str, joined: bool) -> Result<Vec<String>, OsFailure> {
    entries(
        path,
        |_, name| if joined { join(path, &name) } else { name },
    )
}

/// `os._entries(path)`: the names [`list_directory`] gives, with `/` after that of a directory and
/// `//` after that of a symbolic link to one. The directory itself says what most entries are, so
/// only a link costs a system call.
///
/// # Errors
///
/// Fails as [`list_directory`] does.
pub(crate) fn marked_entries(path: &str) -> Result<Vec<String>, OsFailure> {
    entries(path, |entry, mut name| {
        let kind = entry.file_type();
        if kind.as_ref().is_ok_and(fs::FileType::is_dir) {
            name.push('/');
        } else if !kind.is_ok_and(|kind| kind.is_file()) && is_directory(&join(path, &name)) {
            name.push_str("//");
        }
        name
    })
}

/// What `shown` makes of each entry of the directory `path` and its name, in the order the
/// operating system gives.
///
/// # Errors
///
/// Fails as [`list_directory`] does.
fn entries(
    path: &str,
    shown: impl Fn(&fs::DirEntry, String) -> String,
) -> Result<Vec<String>, OsFailure> {
    let failed = |error| OsFailure::from_io(&error, path);
    let mut names = Vec::new();
    for entry in fs::read_dir(path).map_err(failed)? {
        let entry = entry.map_err(failed)?;
        let Ok(name) = entry.file_name().into_string() else {
            let message = "a name in the directory is not UTF-8";
            return Err(OsFailure::new(ErrorKind::InvalidData, message, path));
        };
        names.push(shown(&entry, name));
    }
    Ok(names)
}

/// `os.remove(path)`: removes the file `path`.
///
/// # Errors
///
/// Fails when there is no such file, when `path` is a directory, or when the operating system
/// refuses.
pub(crate) fn remove(path: &str) -> Result<(), OsFailure> {
    fs::remove_file(path).map_err(|error| OsFailure::from_io(&error, path))
}

/// `os.rename(source, destination)`: moves `source` to `destination`, replacing a file there.
///
/// # Errors
///
/// Fails, naming `source`, when it does not exist, when the two are on different file systems,
/// or when the operating system refuses.
pub(crate) fn rename(source: &str, destination: &str) -> Result<(), OsFailure> {
    fs::rename(source, destination).map_err(|error| OsFailure::from_io(&error, source))
}

/// `os.mkdir(path)`: makes the directory `path`.
///
/// # Errors
///
/// Fails with the kind `FILE_EXISTS` when `path` exists, with `FILE_NOT_FOUND` when its parent
/// does not, or when the operating system refuses.
pub(crate) fn make_directory(path: &str) -> Result<(), OsFailure> {
    fs::create_dir(path).map_err(|error| OsFailure::from_io(&error, path))
}

/// `path.mkdir(exist_ok=True)`: makes the directory `path`, or leaves the one that is there.
///
/// # Errors
///
/// Fails as [`make_directory`] does, but not when `path` is a directory already.
pub(crate) fn make_missing_directory(path: &str) -> Result<(), OsFailure> {
    match make_directory(path) {
        Err(_) if is_directory(path) => Ok(()),
        other => other,
    }
}

/// `os.makedirs(path, exist_ok=exist_ok)`: makes the directory `path` and every missing
/// directory on the way to it, as Python's does: the parents first, then `path` itself.
///
/// # Errors
///
/// Fails with the kind `FILE_EXISTS` when `path` exists, unless `exist_ok` and it is a
/// directory, and when the operating system refuses to make any directory on the way.
pub(crate) fn make_directories(path: &str, exist_ok: bool) -> Result<(), OsFailure> {
    // `new/.` is made by making `new`, as Python's `makedirs` does: made as written, its
    // parent was taken from the normal form, `new`'s own, and `new` was never made (roadmap
    // 1.9.916).
    let written = path.trim_end_matches('/');
    if let Some(head) = written
        .strip_suffix("/.")
        .map(|head| head.trim_end_matches('/'))
        && !head.is_empty()
        && !exists(head)
    {
        return match make_directories(head, exist_ok) {
            Err(failure) if failure.kind == ErrorKind::FileExists => Ok(()),
            other => other,
        };
    }
    let normal = normalize(path);
    let above = parent(&normal);
    if above != normal && !exists(above) {
        match make_directories(above, exist_ok) {
            // Another process made it first, which is what was wanted.
            Err(failure) if failure.kind == ErrorKind::FileExists => {}
            other => other?,
        }
    }
    if exist_ok {
        make_missing_directory(path)
    } else {
        make_directory(path)
    }
}

/// `os.rmdir(path)`: removes the empty directory `path`.
///
/// # Errors
///
/// Fails when `path` is not a directory, when it holds anything, or when the operating system
/// refuses.
pub(crate) fn remove_directory(path: &str) -> Result<(), OsFailure> {
    fs::remove_dir(path).map_err(|error| OsFailure::from_io(&error, path))
}

/// `shutil.rmtree(path)`: removes the directory `path` and everything in it. Of a symbolic link
/// inside, the link goes and what it names stays.
///
/// # Errors
///
/// Fails, removing nothing, when `path` is not a directory or is a symbolic link to one, as
/// Python's does, since what a link names may be anywhere. A `/` after the link, `link/`, changes
/// nothing: the system would follow the link there, and Python's removes what it names. Nor is
/// anything removed for a path that ends in `.` or `..`: the system removes no directory by such a
/// name, so Python's empties it, or what the link in `link/.` names, and then fails. Fails
/// with part of the tree removed when the operating system refuses on the way.
pub(crate) fn remove_tree(path: &str) -> Result<(), OsFailure> {
    let failed = |error| OsFailure::from_io(&error, path);
    let named = match path.trim_end_matches('/') {
        "" => path,
        named => named,
    };
    if matches!(named.rsplit('/').next(), Some("." | "..")) {
        let message = "a directory is not removed by a name that ends in `.` or `..`";
        return Err(OsFailure::new(ErrorKind::Other, message, path));
    }
    let metadata = fs::symlink_metadata(named).map_err(failed)?;
    if metadata.is_symlink() {
        let message = "it is a symbolic link, whose directory is not removed through it";
        return Err(OsFailure::new(ErrorKind::Other, message, path));
    }
    if !metadata.is_dir() {
        return Err(OsFailure::new(
            ErrorKind::NotADirectory,
            "not a directory",
            path,
        ));
    }
    fs::remove_dir_all(named).map_err(failed)
}

/// What [`copy`] copies, added up: the bytes of a file.
const COPY_BYTES: i64 = 1;
/// What [`copy`] copies, added up: who may read, write and run it.
const COPY_PERMISSIONS: i64 = 2;
/// What [`copy`] copies, added up: when it was last read and changed.
const COPY_TIMES: i64 = 4;
/// What [`copy`] copies, alone: a symbolic link itself, rather than what it names.
const COPY_LINK: i64 = 8;
/// What [`copy`] does, alone: nothing but make sure that a move to another disk may copy.
const COPY_MOVING: i64 = 16;
/// What [`copy`] does, alone: make a new, empty directory that its owner alone may enter.
const COPY_PRIVATE_FOLDER: i64 = 32;
/// What [`copy`] does, alone: let large arrays lie on disk, in the folder `source`.
const COPY_LARGE_ARRAYS: i64 = 64;

/// `shutil.copyfile(source, destination)`, `copy` and `copy2`, by what `what` adds up. Links are
/// followed, and a file at `destination` is replaced. [`COPY_LINK`] makes `destination` a link to
/// what the link `source` names, which need not exist, and replaces nothing. [`COPY_MOVING`] is
/// [`prepare_move`]. [`COPY_PRIVATE_FOLDER`] makes the directory `destination`, for
/// `tempfile.mkdtemp`, and does not look at `source`: made for its owner alone from the start, no
/// other user can enter it before its permissions are set. [`COPY_LARGE_ARRAYS`] is
/// `scratch.allow`: it copies nothing, and an empty `source` stands for the usual folder. It comes
/// here because a library file can call only functions that the compiler knows, and this one has
/// its arguments and its error.
///
/// # Errors
///
/// Fails, naming the path at fault, when `source` cannot be read or `destination` written. Before
/// anything is written it fails when the two are one file, which opening it to write would
/// empty, and when the bytes of a directory or a named pipe are asked for: reading a pipe waits
/// for another program to write to it. A link is refused when `source` is
/// none, with the system's number `EINVAL`, or when something is at `destination`, and so is a
/// new directory.
pub(crate) fn copy(source: &str, destination: &str, what: i64) -> Result<(), OsFailure> {
    let unread = |error| OsFailure::from_io(&error, source);
    let unwritten = |error| OsFailure::from_io(&error, destination);
    if what == COPY_LINK {
        let named = fs::read_link(source).map_err(unread)?;
        return std::os::unix::fs::symlink(named, destination).map_err(unwritten);
    }
    if what == COPY_MOVING {
        return prepare_move(source, destination);
    }
    if what == COPY_PRIVATE_FOLDER {
        let mut folder = fs::DirBuilder::new();
        return folder.mode(0o700).create(destination).map_err(unwritten);
    }
    if what == COPY_LARGE_ARRAYS {
        return crate::large_blocks::allow_disk(source).map_err(unread);
    }
    let from = fs::metadata(source).map_err(unread)?;
    if what & COPY_BYTES != 0 {
        if from.is_dir() {
            let message = "is a directory";
            return Err(OsFailure::new(ErrorKind::IsADirectory, message, source));
        }
        let to = fs::metadata(destination).ok();
        for (found, path) in [(Some(&from), source), (to.as_ref(), destination)] {
            if found.is_some_and(|found| found.file_type().is_fifo()) {
                return Err(OsFailure::new(ErrorKind::Other, "is a named pipe", path));
            }
        }
        if to.is_some_and(|to| same_file(&from, &to)) {
            let message = "the source and the destination are the same file";
            return Err(OsFailure::new(ErrorKind::Other, message, destination));
        }
        let mut reader = fs::File::open(source).map_err(unread)?;
        let mut options = fs::File::options();
        options.write(true).create(true).truncate(true);
        if what & COPY_PERMISSIONS != 0 {
            // A copy of a private file is private from its first byte on.
            options.mode(from.mode() & 0o777 | 0o600);
        }
        let mut writer = options.open(destination).map_err(unwritten)?;
        io::copy(&mut reader, &mut writer).map_err(unwritten)?;
    }
    if what & COPY_TIMES != 0 {
        let read = from.accessed().map_err(unread)?;
        let changed = from.modified().map_err(unread)?;
        let times = fs::FileTimes::new()
            .set_accessed(read)
            .set_modified(changed);
        let copied = fs::File::open(destination).map_err(unwritten)?;
        copied.set_times(times).map_err(unwritten)?;
    }
    if what & COPY_PERMISSIONS != 0 {
        fs::set_permissions(destination, from.permissions()).map_err(unwritten)?;
    }
    Ok(())
}

/// Whether the two are what the system keeps of one file or directory.
fn same_file(one: &fs::Metadata, other: &fs::Metadata) -> bool {
    (one.dev(), one.ino()) == (other.dev(), other.ino())
}

/// Before `shutil.move` copies `source` to `destination` on another disk and removes it, sees that
/// this does what a rename on one disk does. A symbolic link at `destination` goes, unless
/// `source` is a directory: written through, the file would land where the link leads.
///
/// # Errors
///
/// Fails when `destination` is inside the directory `source`, which another disk mounted there
/// makes possible: the copy would be removed with `source`. Fails when the system refuses.
fn prepare_move(source: &str, destination: &str) -> Result<(), OsFailure> {
    let from = fs::symlink_metadata(source).map_err(|error| OsFailure::from_io(&error, source))?;
    let unwritten = |error| OsFailure::from_io(&error, destination);
    if !from.is_dir() {
        let link = fs::symlink_metadata(destination).is_ok_and(|found| found.is_symlink());
        return if link {
            fs::remove_file(destination).map_err(unwritten)
        } else {
            Ok(())
        };
    }
    let folder = match Path::new(destination).parent() {
        Some(folder) if folder != Path::new("") => folder,
        _ => Path::new("."),
    };
    let folder = fs::canonicalize(folder).map_err(unwritten)?;
    let inside = folder
        .ancestors()
        .any(|above| fs::metadata(above).is_ok_and(|above| same_file(&from, &above)));
    if inside {
        let message = "cannot move a directory into itself";
        return Err(OsFailure::new(ErrorKind::Other, message, destination));
    }
    Ok(())
}

/// `os.getcwd()`: the directory the program runs in.
///
/// # Errors
///
/// Fails when the directory is gone or may not be read, and with the kind `INVALID_DATA` when
/// its path is not UTF-8.
pub(crate) fn current_directory() -> Result<String, OsFailure> {
    let directory = std::env::current_dir().map_err(|error| OsFailure::from_io(&error, ""))?;
    directory.into_os_string().into_string().map_err(|_| {
        let message = "the current directory's path is not UTF-8";
        OsFailure::new(ErrorKind::InvalidData, message, "")
    })
}

/// What the file system keeps of what `path` names, by the number `what`, following symbolic links:
/// 0 is its size in bytes, `os.path.getsize`; 1 to 3 are when it was changed, last read, and had
/// its permissions or contents changed, in nanoseconds since 1970 began in UTC,
/// `os.path.getmtime`, `getatime` and `getctime`. 4 is 1 when `path` itself is a symbolic link and
/// 0 otherwise, `os.path.islink`. It reads nothing of the file. A directory has a size too, the one
/// the system keeps for it, as in Python.
///
/// # Errors
///
/// Fails when `path` names nothing or the operating system refuses.
pub(crate) fn file_fact(path: &str, what: i64) -> Result<i64, OsFailure> {
    let metadata = if what == 4 {
        fs::symlink_metadata(path)
    } else {
        fs::metadata(path)
    };
    let metadata = metadata.map_err(|error| OsFailure::from_io(&error, path))?;
    // An `i64` of nanoseconds reaches the year 2262.
    let moment =
        |seconds: i64, rest: i64| seconds.saturating_mul(1_000_000_000).saturating_add(rest);
    Ok(match what {
        // No file is as large as the greatest `i64`.
        0 => i64::try_from(metadata.len()).unwrap_or(i64::MAX),
        1 => moment(metadata.mtime(), metadata.mtime_nsec()),
        2 => moment(metadata.atime(), metadata.atime_nsec()),
        3 => moment(metadata.ctime(), metadata.ctime_nsec()),
        _ => i64::from(metadata.is_symlink()),
    })
}

#[cfg(test)]
mod tests;
