//! The folders a build works in: `/tmp/baryon-run-4711-1798111111222333444/` and the like.
//!
//! On a computer that several people share, `/tmp` is one folder for all of them. A build puts its
//! LLVM text, its object files and the program that `baryon run` starts into a folder there, so
//! that folder must be this user's alone: whoever could write to it could have any program of
//! their own started in this user's name.

use std::fs::{self, DirBuilder};
use std::os::unix::fs::DirBuilderExt as _;
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use std::{env, process};

/// Creates a new, empty folder for `work`, `run`, `test` or `build`, in the system's folder for
/// temporary files, which is made when `TMPDIR` names one that is not there. The caller removes the
/// new folder.
///
/// # Errors
///
/// Fails with a message when the folder cannot be created.
pub(crate) fn create(work: &str) -> Result<PathBuf, String> {
    let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
    let moment = now.map_or(0, |since| since.as_nanos());
    // The time keeps a folder left by a killed build, or put there by somebody who counted the
    // process numbers ahead, from being in the way.
    let name = format!("baryon-{work}-{}-{moment}", process::id());
    create_in(&env::temp_dir(), &name)
}

/// Creates the folder `name` in `outer` ([`create_private`]), and `outer` first when it is missing.
///
/// # Errors
///
/// Fails with a message when either cannot be created, or something is at the place of the new one.
fn create_in(outer: &Path, name: &str) -> Result<PathBuf, String> {
    fs::create_dir_all(outer).map_err(|error| format!("{}: {error}", outer.display()))?;
    let folder = outer.join(name);
    create_private(&folder)?;
    Ok(folder)
}

/// Creates the folder `folder`, which only this user may read or write. One that is there already
/// is refused, never used: it may be another user's, or a link that leads to a folder of theirs.
///
/// # Errors
///
/// Fails with a message when there is anything at `folder`, or it cannot be created.
fn create_private(folder: &Path) -> Result<(), String> {
    DirBuilder::new()
        .mode(0o700)
        .create(folder)
        .map_err(|error| format!("{}: {error}", folder.display()))
}

#[cfg(test)]
mod tests {
    use super::{create, create_in, create_private};
    use std::fs;
    use std::os::unix::fs::{PermissionsExt as _, symlink};

    #[test]
    fn a_new_folder_is_for_this_user_alone() {
        let (one, two) = (create("test-new").unwrap(), create("test-new").unwrap());
        assert_ne!(one, two);
        for folder in [one, two] {
            let mode = fs::metadata(&folder).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o700);
            fs::remove_dir(&folder).unwrap();
        }
    }

    #[test]
    fn a_missing_folder_for_temporary_files_is_made() {
        let outer = create("test-missing").unwrap();
        let folder = create_in(&outer.join("not/there"), "new").unwrap();
        assert!(folder.is_dir());
        fs::remove_dir_all(&outer).unwrap();
    }

    #[test]
    fn a_folder_or_link_that_is_there_already_is_refused() {
        let outer = create("test-taken").unwrap();
        let (folder, link) = (outer.join("folder"), outer.join("link"));
        fs::create_dir(&folder).unwrap();
        symlink(&folder, &link).unwrap();
        for taken in [&folder, &link] {
            let error = create_private(taken).unwrap_err();
            assert_eq!(
                error,
                format!("{}: File exists (os error 17)", taken.display())
            );
        }
        fs::remove_dir_all(&outer).unwrap();
    }
}
