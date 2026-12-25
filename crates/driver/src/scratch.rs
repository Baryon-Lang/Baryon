//! The folders a build works in: `/tmp/baryon-run-4711-1798111111222333444/` and the like.
//!
//! On a computer that several people share, `/tmp` is one folder for all of them. A build puts its
//! LLVM text, its object files and the program that `baryon run` starts into a folder there, so
//! that folder must be this user's alone: whoever could write to it could have any program of
//! their own started in this user's name.
//!
//! **Where others can rename it.** In `/tmp` nobody can rename another user's folder. In a folder
//! that is open to all without `/tmp`'s sticky bit, another user could rename the new folder and
//! put their own in its place (issue #3167). A volume that Kubernetes mounts at `/tmp` is such a
//! folder, with one user in it, so a build there must work. Linux then reaches the new folder
//! through the open handle of this process, `/proc/4711/fd/5/`, which is the same folder whatever
//! happens to its name. macOS has no such path, and no such volumes: there it is an error.

use crate::users;
use std::fs::{self, DirBuilder, File};
use std::os::fd::AsRawFd as _;
use std::os::unix::fs::{DirBuilderExt as _, MetadataExt as _};
use std::path::{Path, PathBuf};
use std::{env, process};

/// A folder for one build, which is removed with all that is in it when this value goes.
pub(crate) struct Scratch {
    /// The path to reach it by, for this process and those it starts.
    path: PathBuf,
    /// Where it was created. The same as `path`, unless that goes through `_held`.
    place: PathBuf,
    /// The open folder that `path` goes through.
    _held: Option<File>,
}

impl Scratch {
    /// The path of the folder. It leads there for as long as this value lives.
    pub(crate) fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        if self.path == self.place {
            let _ = fs::remove_dir_all(&self.place);
            return;
        }
        for entry in fs::read_dir(&self.path).into_iter().flatten().flatten() {
            let path = entry.path();
            let _ = fs::remove_file(&path).or_else(|_| fs::remove_dir_all(&path));
        }
        // Whatever has taken its place by now is only removed when it is empty.
        let _ = fs::remove_dir(&self.place);
    }
}

/// Creates a new, empty folder for `work`, `run`, `test` or `build`, in the system's folder for
/// temporary files, which is made when `TMPDIR` names one that is not there.
///
/// # Errors
///
/// Fails with a message when the folder cannot be created, or when another user could put a folder
/// in its place and there is no way to hold on to it.
pub(crate) fn create(work: &str) -> Result<Scratch, String> {
    let outer = env::temp_dir();
    let failed = |error| format!("{}: {error}", outer.display());
    fs::create_dir_all(&outer).map_err(failed)?;
    // A link on the way could be led elsewhere later.
    let outer = fs::canonicalize(&outer).map_err(failed)?;
    create_in(&outer, &users::new_name(&format!("baryon-{work}")))
}

/// Creates the folder `name` in `outer`, a path without links ([`create_private`]), and holds on to
/// it when another user could rename it there.
///
/// # Errors
///
/// Fails with a message as [`create`] does.
fn create_in(outer: &Path, name: &str) -> Result<Scratch, String> {
    let place = outer.join(name);
    let user = users::user();
    create_private(&place)?;
    if user.is_some_and(|user| users::stays_in(outer, user)) {
        return Ok(Scratch {
            path: place.clone(),
            place,
            _held: None,
        });
    }
    let held = File::open(&place).ok();
    let reached = held
        .as_ref()
        .and_then(|held| Some((held, through(held, user?)?)));
    let Some((_, path)) = reached else {
        let _ = fs::remove_dir(&place);
        return Err(format!(
            "another user may rename folders in {}, and so put a program of their own in place of \
             yours: set `TMPDIR` to a folder that only you can write to",
            outer.display()
        ));
    };
    Ok(Scratch {
        path,
        place,
        _held: held,
    })
}

/// The path that leads to the open folder `held` by its handle, or `None` where the system has no
/// such path, and when `held` is not a new folder of `user`'s own: another user's may have taken
/// its place before it was opened.
fn through(held: &File, user: u32) -> Option<PathBuf> {
    let opened = held.metadata().ok()?;
    let path = PathBuf::from(format!("/proc/{}/fd/{}", process::id(), held.as_raw_fd()));
    let reached = fs::metadata(&path).ok()?;
    let same = (reached.dev(), reached.ino()) == (opened.dev(), opened.ino());
    let own = opened.is_dir() && opened.uid() == user && opened.mode() & 0o777 == 0o700;
    let empty = fs::read_dir(&path).ok()?.next().is_none();
    (same && own && empty).then_some(path)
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
    use super::{Scratch, create, create_in, create_private};
    use std::fs::{self, Permissions};
    use std::os::unix::fs::{PermissionsExt as _, symlink};
    use std::path::PathBuf;

    /// A folder open to all in `within`, without the sticky bit, as a volume of Kubernetes is.
    fn open_to_all(within: &Scratch) -> PathBuf {
        let open = fs::canonicalize(within.path()).unwrap().join("open");
        fs::create_dir(&open).unwrap();
        fs::set_permissions(&open, Permissions::from_mode(0o777)).unwrap();
        open
    }

    #[test]
    fn a_new_folder_is_for_this_user_alone_and_goes_with_its_value() {
        let (one, two) = (create("test-new").unwrap(), create("test-new").unwrap());
        assert_ne!(one.path(), two.path());
        for folder in [one, two] {
            let mode = fs::metadata(folder.path()).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o700);
            fs::write(folder.path().join("module0.ll"), "").unwrap();
            let place = folder.place.clone();
            drop(folder);
            assert!(!place.exists());
        }
    }

    #[test]
    fn a_folder_or_link_that_is_there_already_is_refused() {
        let outer = create("test-taken").unwrap();
        let (folder, link) = (outer.path().join("folder"), outer.path().join("link"));
        fs::create_dir(&folder).unwrap();
        symlink(&folder, &link).unwrap();
        for taken in [&folder, &link] {
            let error = create_private(taken).unwrap_err();
            assert_eq!(
                error,
                format!("{}: File exists (os error 17)", taken.display())
            );
        }
    }

    /// The new folder is renamed and another put in its place, as somebody else could do there.
    #[test]
    #[cfg(target_os = "linux")]
    fn a_folder_that_others_can_rename_is_reached_all_the_same() {
        let outer = create("test-open").unwrap();
        let open = open_to_all(&outer);
        let scratch = create_in(&open, "new").unwrap();
        fs::write(scratch.path().join("program"), "mine").unwrap();
        fs::rename(open.join("new"), open.join("aside")).unwrap();
        fs::create_dir(open.join("new")).unwrap();
        fs::write(open.join("new/program"), "theirs").unwrap();
        let read = fs::read_to_string(scratch.path().join("program")).unwrap();
        assert_eq!(read, "mine");
        drop(scratch);
        assert_eq!(fs::read_dir(open.join("aside")).unwrap().count(), 0);
        assert!(open.join("new/program").exists());
        // Left alone, it is removed whole, folders in it too.
        let scratch = create_in(&open, "other").unwrap();
        fs::create_dir_all(scratch.path().join("program.dSYM/Contents")).unwrap();
        drop(scratch);
        assert!(!open.join("other").exists());
    }

    #[test]
    #[cfg(target_os = "macos")]
    fn a_folder_that_others_can_rename_is_an_error() {
        let outer = create("test-open").unwrap();
        let open = open_to_all(&outer);
        let error = create_in(&open, "new").err().unwrap();
        assert!(error.contains("set `TMPDIR` to a folder"), "{error}");
        assert_eq!(fs::read_dir(&open).unwrap().count(), 0);
    }
}
