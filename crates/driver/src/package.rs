//! Finding a package's files on disk, for `baryon check` and `baryon lsp` alike.
//!
//! A package is every `.byn` file under one root directory, at any depth. Each file's name in
//! the [`Session`](driver::Session) is its path relative to that root, which decides its module
//! name, so both commands must name files the same way.

use crate::usage;
use std::collections::HashSet;
use std::fs;
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

/// The extension of a source file.
pub(crate) const EXTENSION: &str = "byn";

/// How many times a package may reach a folder it has reached before, through links. A folder of
/// shared modules linked in a few places stays far below it, and a linked folder of data counts
/// only from the second link on.
const MOST_REPEATS: usize = 10_000;

/// Every `.byn` file under `root`, at any depth, sorted so the order is the same on every
/// machine.
///
/// # Errors
///
/// Fails when a directory cannot be listed, and when links lead to the same folders more than
/// [`MOST_REPEATS`] times.
pub(crate) fn files(root: &Path) -> io::Result<Vec<PathBuf>> {
    let mut paths = Vec::new();
    collect(root, &mut Walk::default(), &mut paths)?;
    paths.sort();
    Ok(paths)
}

/// The text of the source file at `path`.
///
/// # Errors
///
/// Fails as the operating system does, for text that is not UTF-8, and for what is no plain file,
/// such as a pipe or a link to `/dev/zero`: a package from elsewhere can hold one, and reading it
/// would never end.
pub(crate) fn read(path: &Path) -> io::Result<String> {
    if fs::metadata(path)?.is_file() {
        String::from_utf8(fs::read(path)?)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, no_utf8(&error)))
    } else {
        Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "not a plain file",
        ))
    }
}

/// What to say of a file whose bytes are not UTF-8: where the first wrong one is, and what to do.
fn no_utf8(error: &std::string::FromUtf8Error) -> String {
    let bytes = error.as_bytes();
    if bytes.starts_with(&[0xFF, 0xFE]) || bytes.starts_with(&[0xFE, 0xFF]) {
        return "the file is UTF-16 text; save it as UTF-8 in your editor".to_owned();
    }
    let at = error.utf8_error().valid_up_to();
    let line = 1 + bytes[..at].iter().filter(|&&byte| byte == b'\n').count();
    format!(
        "line {line} has the byte 0x{:02X}, which is not UTF-8 text there; save the file as UTF-8 in \
         your editor",
        bytes[at]
    )
}

/// [`files`], with the message a command prints when `root` is a file or cannot be listed.
///
/// # Errors
///
/// Fails with that message: for a file it says to name the folder that holds it, and for a folder
/// that does not exist which one is close. Fails too when
/// `root` holds no source file but one like `main.byn.txt`, and says to rename it.
pub(crate) fn list(root: &Path) -> Result<Vec<PathBuf>, String> {
    let paths = files(root).map_err(|error| {
        if root.is_file() {
            usage::not_a_directory(root)
        } else if !root.exists() {
            usage::no_directory(root)
        } else {
            format!("{}: {error}", root.display())
        }
    })?;
    // An editor or a browser may add an ending of its own, which a Mac or a desktop then hides.
    let misnamed = ["main.byn.txt", "main.txt", "main.py", "main"]
        .into_iter()
        .find(|name| paths.is_empty() && root.join(name).is_file());
    match misnamed {
        Some(name) => Err(format!(
            "{} holds `{name}` but no `main.byn`, where a program starts; rename the file: \
             `mv {} {}`",
            root.display(),
            root.join(name).display(),
            root.join("main.byn").display()
        )),
        None => Ok(paths),
    }
}

/// Whether the package rooted at `root` may have a program, asked by the commands that build one.
/// Anything wrong with `root` itself is left to [`list`] to say.
///
/// # Errors
///
/// Fails with a message for a folder that has no `main.byn` while folders in it do: the command was
/// given the folder around the program's.
pub(crate) fn may_start(root: &Path) -> Result<(), String> {
    if !root.is_dir() || root.join("main.byn").is_file() {
        return Ok(());
    }
    let inner = files(root)
        .unwrap_or_default()
        .into_iter()
        .find_map(|path| {
            let main = path.file_name().is_some_and(|name| name == "main.byn");
            main.then(|| path.parent().map(Path::to_path_buf)).flatten()
        });
    match inner {
        Some(folder) => Err(format!(
            "{} holds no `main.byn`, where a program starts, but `{}` does; name that folder",
            root.display(),
            folder.display()
        )),
        None => Ok(()),
    }
}

/// Whether a build may write its executable to `output`, asked before anything is compiled: the
/// linker's own message would come last, and says nothing about what to type.
///
/// # Errors
///
/// Fails with a message for a folder, such as the package's own in `baryon build hello hello`, for a
/// file in a folder that does not exist, and for a source file, which the executable would
/// replace.
pub(crate) fn may_write(output: &Path) -> Result<(), String> {
    let shown = output.display();
    if output.is_dir() {
        return Err(format!(
            "{shown} is a folder; name a file for the program, such as `{}`",
            output.join("program").display()
        ));
    }
    // The parent of a bare name is empty: the current folder.
    let folder = output
        .parent()
        .filter(|folder| !folder.as_os_str().is_empty());
    match folder {
        Some(folder) if !folder.is_dir() => Err(format!(
            "there is no folder {} to write {shown} in; make it first: `mkdir -p {}`",
            folder.display(),
            folder.display()
        )),
        _ if output.extension().is_some_and(|ending| ending == EXTENSION) && output.is_file() => {
            Err(format!(
                "{shown} is a source file, which the program would replace; name another file"
            ))
        }
        _ => Ok(()),
    }
}

/// Every source file of the package rooted at `root`, as its name in the package
/// ([`module_path()`]) and its text.
///
/// # Errors
///
/// Fails with a message when a directory cannot be listed or a file cannot be read as text.
pub(crate) fn read_all(root: &Path) -> Result<Vec<(String, String)>, String> {
    list(root)?
        .iter()
        .map(|path| {
            let text = read(path).map_err(|error| format!("{}: {error}", path.display()))?;
            Ok((module_path(root, path), text))
        })
        .collect()
}

/// The folders a walk through a package has come by, each by its device and number.
#[derive(Default)]
struct Walk {
    /// Those around the folder being listed, itself included.
    around: Vec<(u64, u64)>,
    /// All of them.
    seen: HashSet<(u64, u64)>,
    /// How many times one was reached again.
    repeats: usize,
}

/// Appends every `.byn` file under `directory`, at any depth, to `paths`.
///
/// A linked folder counts as a folder. One that leads back to a folder it lies in is left out: two
/// such links would otherwise be followed in every order, which never ends. Folders that link to
/// each other in other ways can still be reached by more paths than anyone could wait for, so
/// repeats are counted.
///
/// # Errors
///
/// Fails when a directory cannot be listed, and past [`MOST_REPEATS`].
fn collect(directory: &Path, walk: &mut Walk, paths: &mut Vec<PathBuf>) -> io::Result<()> {
    let found = fs::metadata(directory)?;
    let identity = (found.dev(), found.ino());
    if walk.around.contains(&identity) {
        return Ok(());
    }
    if !walk.seen.insert(identity) {
        walk.repeats += 1;
        if walk.repeats > MOST_REPEATS {
            return Err(io::Error::other(format!(
                "links lead to the same folders over and over, last at `{}`",
                directory.display()
            )));
        }
    }
    walk.around.push(identity);
    for entry in fs::read_dir(directory)? {
        let path = entry?.path();
        if path.is_dir() {
            collect(&path, walk, paths)?;
        } else if path
            .extension()
            .is_some_and(|extension| extension == EXTENSION)
        {
            paths.push(path);
        }
    }
    walk.around.pop();
    Ok(())
}

/// The name a file gets in the package: its path relative to `root`, with `/` between
/// directories on every operating system, which is what decides its module name.
pub(crate) fn module_path(root: &Path, path: &Path) -> String {
    let relative = path.strip_prefix(root).unwrap_or(path);
    relative
        .components()
        .map(|component| component.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_paths_are_relative_with_forward_slashes() {
        let root = Path::new("/work/sim");
        let path = root.join("physics").join("nbody.byn");
        assert_eq!(module_path(root, &path), "physics/nbody.byn");
    }

    #[test]
    fn files_are_found_at_any_depth_in_sorted_order() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/package");
        let names: Vec<String> = files(&root)
            .unwrap()
            .iter()
            .map(|path| module_path(&root, path))
            .collect();
        assert_eq!(names, ["main.byn", "physics/nbody.byn"]);
    }

    #[test]
    fn links_back_to_a_folder_around_them_are_not_followed() {
        let root = std::env::temp_dir().join(format!("baryon-links-{}", std::process::id()));
        fs::create_dir_all(root.join("physics")).unwrap();
        fs::write(root.join("physics/nbody.byn"), "").unwrap();
        for link in ["here", "again", "physics/up"] {
            std::os::unix::fs::symlink(&root, root.join(link)).unwrap();
        }
        std::os::unix::fs::symlink(root.join("physics"), root.join("shared")).unwrap();
        let names: Vec<String> = files(&root)
            .unwrap()
            .iter()
            .map(|path| module_path(&root, path))
            .collect();
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(names, ["physics/nbody.byn", "shared/nbody.byn"]);
    }

    #[test]
    fn folders_that_link_to_each_other_in_every_order_are_an_error() {
        let root = std::env::temp_dir().join(format!("baryon-mesh-{}", std::process::id()));
        let names: Vec<String> = (0..9).map(|index| format!("d{index}")).collect();
        for name in &names {
            fs::create_dir_all(root.join(name)).unwrap();
            for other in &names {
                let link = root.join(name).join(format!("to_{other}"));
                std::os::unix::fs::symlink(root.join(other), link).unwrap();
            }
        }
        let error = files(&root).unwrap_err().to_string();
        fs::remove_dir_all(&root).unwrap();
        assert!(
            error.starts_with("links lead to the same folders over and over, last at `"),
            "{error}"
        );
    }

    #[test]
    fn only_plain_files_are_read() {
        let error = read(Path::new("/dev/zero")).unwrap_err();
        assert_eq!(error.to_string(), "not a plain file");
    }
}
