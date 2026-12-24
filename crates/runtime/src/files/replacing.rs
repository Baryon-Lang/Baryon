//! Putting a new file in the place of an old one in one step, for the formats that write a whole
//! file again to change a part of it: `NetCDF` (decision 0047) and FITS (roadmap 4.2.19.16).

use std::ffi::OsString;
use std::fs;
use std::io::{self, BufWriter, Write};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

/// A file being written that takes the place of another when [`Replacement::finish`] says it is
/// whole, so a program that stops partway, a crash or a full disk leave the old file or the new
/// one, never one cut short. Dropped before that, the new file is removed; a process that is killed
/// leaves it.
#[derive(Debug)]
pub(super) struct Replacement {
    /// The file to write to.
    file: fs::File,
    /// Its path and the one it takes, or `None` when it is written where it stays, and once it has
    /// taken its place.
    places: Option<(PathBuf, PathBuf)>,
}

impl Replacement {
    /// A new file beside the one at `path`, `.<name>.baryon-<process>` in the same directory, since
    /// a rename is atomic only within one file system. It has the old file's permissions before
    /// anything is written to it. A symbolic link at `path` is replaced by the file, not followed.
    ///
    /// # Errors
    ///
    /// Fails as the operating system does.
    fn beside(path: &Path) -> io::Result<Self> {
        let name = path
            .file_name()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "the path names no file"))?;
        let mut temporary = OsString::from(".");
        temporary.push(name);
        temporary.push(format!(".baryon-{}", std::process::id()));
        let temporary = path.with_file_name(temporary);
        let old = fs::metadata(path).ok();
        let mut options = fs::File::options();
        options.write(true).create(true).truncate(true);
        if let Some(old) = &old {
            // Made with the old permissions, so nobody else can open it even for a moment; the
            // second step gives back what the process's own mask took away.
            options.mode(old.mode());
        }
        let new = Self {
            file: options.open(&temporary)?,
            places: Some((temporary, path.to_owned())),
        };
        if let Some(old) = old {
            new.file.set_permissions(old.permissions())?;
        }
        Ok(new)
    }

    /// The file to write what `path` is to hold from now on, whatever it held. A plain file is
    /// replaced, through a symbolic link too. What cannot be replaced is emptied and written to: a
    /// device, a file with a second hard link, which would be parted from it, one that is read-only,
    /// which then fails, or one in a folder that lets no file be made. A path that names nothing is
    /// a new file there.
    ///
    /// # Errors
    ///
    /// Fails as the operating system does.
    pub(super) fn over(path: &Path) -> io::Result<Self> {
        let plain = fs::metadata(path)
            .is_ok_and(|old| old.is_file() && old.nlink() == 1 && !old.permissions().readonly());
        if plain {
            match Self::beside(&fs::canonicalize(path)?) {
                Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {}
                made => return made,
            }
        }
        Ok(Self {
            file: fs::File::create(path)?,
            places: None,
        })
    }

    /// A new file at `path`, where nothing may be yet.
    ///
    /// # Errors
    ///
    /// Fails as the operating system does, with `AlreadyExists` when something is there.
    pub(super) fn fresh(path: &Path) -> io::Result<Self> {
        Ok(Self {
            file: fs::File::create_new(path)?,
            places: None,
        })
    }

    /// The file to write to.
    pub(super) fn file(&mut self) -> &mut fs::File {
        &mut self.file
    }

    /// Puts the file in the place of the old one; one written where it stays is done already.
    ///
    /// The bytes may not be on the disk yet: whoever changes a part of a file, whose rest a loss of
    /// power must not take, sends them there first, as [`replace`] does. Waiting for the disk costs
    /// a program that writes many small files most of its time.
    ///
    /// # Errors
    ///
    /// Fails as the operating system does; the old file is then still there.
    pub(super) fn finish(mut self) -> io::Result<()> {
        if let Some((temporary, path)) = &self.places {
            fs::rename(temporary, path)?;
            self.places = None;
        }
        Ok(())
    }
}

impl Drop for Replacement {
    /// Removes a file that never took its place. The error that kept it from that is the one to
    /// report, not one from here.
    fn drop(&mut self) {
        if let Some((temporary, _)) = &self.places {
            let _ = fs::remove_file(temporary);
        }
    }
}

/// Makes what `contents` writes the file at `path` in one step, through [`Replacement::beside`],
/// once all of it is on the disk.
///
/// # Errors
///
/// The first error the operating system gives, or `contents` gives: making, writing or flushing
/// the new file, or renaming it.
pub(super) fn replace(
    path: &Path,
    contents: impl FnOnce(&mut fs::File) -> io::Result<()>,
) -> io::Result<()> {
    let mut new = Replacement::beside(path)?;
    contents(new.file())?;
    new.file().sync_all()?;
    new.finish()
}

/// [`replace`] for `contents` that writes a little at a time, through a buffer of `size` bytes.
///
/// # Errors
///
/// As [`replace`].
pub(super) fn replace_buffered(
    path: &Path,
    size: usize,
    contents: impl FnOnce(&mut dyn Write) -> io::Result<()>,
) -> io::Result<()> {
    replace(path, |file| {
        let mut writer = BufWriter::with_capacity(size, file);
        contents(&mut writer)?;
        writer.flush()
    })
}

#[cfg(test)]
mod tests {
    use super::replace;
    use std::fs;
    use std::io::Write;
    use std::path::PathBuf;

    /// A new empty directory for one test, named after it and this process.
    fn directory(test: &str) -> PathBuf {
        let name = format!("baryon-replacing-{}-{test}", std::process::id());
        let path = std::env::temp_dir().join(name);
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        path
    }

    /// The names of the files in `directory`, sorted.
    fn names(directory: &PathBuf) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(directory)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn a_file_is_replaced_whole_and_nothing_is_left_beside_it() {
        let directory = directory("replaced");
        let path = directory.join("out.nc");
        fs::write(&path, b"old bytes, longer than the new").unwrap();
        replace(&path, |file| file.write_all(b"new")).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"new");
        replace(&directory.join("fresh.nc"), |file| file.write_all(b"made")).unwrap();
        assert_eq!(names(&directory), ["fresh.nc", "out.nc"]);
        fs::remove_dir_all(&directory).unwrap();
    }

    #[test]
    fn a_failed_replace_leaves_the_old_file_and_no_new_one() {
        let directory = directory("failed");
        // A rename cannot put a file over a directory, so the new file is written and then
        // the rename fails.
        let target = directory.join("data.nc");
        fs::create_dir(&target).unwrap();
        fs::write(target.join("inside"), b"kept").unwrap();
        assert!(replace(&target, |file| file.write_all(b"new")).is_err());
        assert_eq!(names(&directory), ["data.nc"]);
        assert_eq!(fs::read(target.join("inside")).unwrap(), b"kept");
        let missing = directory.join("missing").join("data.nc");
        assert!(replace(&missing, |file| file.write_all(b"new")).is_err());
        assert_eq!(names(&directory), ["data.nc"]);
        fs::remove_dir_all(&directory).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn the_new_file_keeps_the_old_ones_permissions() {
        use std::os::unix::fs::PermissionsExt;
        let directory = directory("permissions");
        let path = directory.join("out.nc");
        fs::write(&path, b"old").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();
        replace(&path, |file| file.write_all(b"new")).unwrap();
        let mode = fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o640);
        fs::remove_dir_all(&directory).unwrap();
    }
}
