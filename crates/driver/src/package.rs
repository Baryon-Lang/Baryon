//! Finding a package's files on disk, for `baryon check` and `baryon lsp` alike.
//!
//! A package is every `.byn` file under one root directory, at any depth. Each file's name in
//! the [`Session`](driver::Session) is its path relative to that root, which decides its module
//! name, so both commands must name files the same way.

use crate::usage;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// The extension of a source file.
pub(crate) const EXTENSION: &str = "byn";

/// Every `.byn` file under `root`, at any depth, sorted so the order is the same on every
/// machine.
///
/// # Errors
///
/// Fails when a directory cannot be listed.
pub(crate) fn files(root: &Path) -> io::Result<Vec<PathBuf>> {
    let mut paths = Vec::new();
    collect(root, &mut paths)?;
    paths.sort();
    Ok(paths)
}

/// [`files`], with the message a command prints when `root` is a file or cannot be listed.
///
/// # Errors
///
/// Fails with that message: for a file it says to name the folder that holds it. Fails too when
/// `root` holds no source file but one like `main.byn.txt`, and says to rename it.
pub(crate) fn list(root: &Path) -> Result<Vec<PathBuf>, String> {
    let paths = files(root).map_err(|error| {
        if root.is_file() {
            usage::not_a_directory(root)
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

/// Every source file of the package rooted at `root`, as its name in the package
/// ([`module_path()`]) and its text.
///
/// # Errors
///
/// Fails with a message when a directory cannot be listed or a file cannot be read as text.
pub(crate) fn read(root: &Path) -> Result<Vec<(String, String)>, String> {
    list(root)?
        .iter()
        .map(|path| {
            let text =
                fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
            Ok((module_path(root, path), text))
        })
        .collect()
}

/// Appends every `.byn` file under `directory`, at any depth, to `paths`.
///
/// # Errors
///
/// Fails when a directory cannot be listed.
fn collect(directory: &Path, paths: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let path = entry?.path();
        if path.is_dir() {
            collect(&path, paths)?;
        } else if path
            .extension()
            .is_some_and(|extension| extension == EXTENSION)
        {
            paths.push(path);
        }
    }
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
}
