//! Putting a new file in the place of an old one in one step, for the formats that write a whole
//! file again to change a part of it, `NetCDF` (decision 0047) and FITS (roadmap 4.2.19.16), and
//! for files written in parts (roadmap 4.8.258).

use super::attributes;
use std::ffi::OsString;
use std::fs;
use std::io::{self, BufWriter, Write};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt, fchown};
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
    /// Whether its bytes are copied into the old file when the system does not let it take the
    /// place.
    may_copy: bool,
}

impl Replacement {
    /// A new file beside the one at `path`, made by [`beside`] in the same directory, since a
    /// rename is atomic only within one file system. It has the old file's owner and permissions
    /// before anything is written to it, as [`like`] says. A symbolic link at `path` is replaced by
    /// the file, not followed.
    ///
    /// # Errors
    ///
    /// Fails as the operating system does.
    fn beside(path: &Path) -> io::Result<Self> {
        let old = fs::metadata(path).ok();
        let mut options = fs::File::options();
        options.write(true);
        if let Some(old) = &old {
            // Nobody else can open it even for a moment; `like` then lets in whom the old one did.
            options.mode(old.mode() & 0o700);
        }
        let (file, temporary) = beside(path, &mut options)?;
        let new = Self {
            file,
            places: Some((temporary, path.to_owned())),
            may_copy: false,
        };
        if let Some(old) = old {
            like(&new.file, &old)?;
        }
        Ok(new)
    }

    /// The file to write what `path` is to hold from now on, whatever it held. A plain file is
    /// replaced, through a symbolic link too. What cannot be replaced is emptied and written to: a
    /// device, a file with a second hard link, which would be parted from it, one that is
    /// read-only, which then fails, one in a folder that lets no file be made, or, once the new
    /// file is whole, another user's file in a shared folder such as `/tmp`. A path that names
    /// nothing is a new file there.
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
                Err(error) => return Err(error),
                Ok(mut new) => {
                    new.may_copy = true;
                    return Ok(new);
                }
            }
        }
        Ok(Self {
            file: fs::File::create(path)?,
            places: None,
            may_copy: false,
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
            may_copy: false,
        })
    }

    /// Makes the empty file `temporary` for [`Replacement::resumed`] to put at `path`, in the same
    /// directory, like the file there in all that writing into that one would keep: owner, group,
    /// permissions and [`attributes`].
    ///
    /// # Errors
    ///
    /// Fails as the operating system does, with `AlreadyExists` when `temporary` is there. Also
    /// with `Unsupported` when `path` is a link, a device or a file with a second hard link, when
    /// the new file cannot be like the old one, and when the old one may not be written, which a
    /// rename would not ask. No new file is left then.
    pub(super) fn begin(temporary: &Path, path: &Path) -> io::Result<()> {
        let old = match fs::symlink_metadata(path) {
            Ok(old) if old.is_file() && old.nlink() == 1 => {
                Some((fs::File::options().write(true).open(path)?, old))
            }
            Ok(_) => return Err(io::ErrorKind::Unsupported.into()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => None,
            Err(error) => return Err(error),
        };
        let mut options = fs::File::options();
        options.write(true).create_new(true);
        if let Some((_, old)) = &old {
            options.mode(old.mode() & 0o700);
        }
        let mut new = Self {
            file: options.open(temporary)?,
            places: Some((temporary.to_owned(), path.to_owned())),
            may_copy: false,
        };
        if let Some((file, old)) = old {
            like(&new.file, &old)?;
            let made = new.file.metadata()?;
            let is_like = (made.uid(), made.gid()) == (old.uid(), old.gid())
                && attributes::are_same(&new.file, &file)?;
            if !is_like {
                return Err(io::ErrorKind::Unsupported.into());
            }
        }
        new.places = None;
        Ok(())
    }

    /// The file `temporary`, which [`Replacement::begin`] made for `path` and which is whole now.
    ///
    /// # Errors
    ///
    /// Fails as the operating system does.
    pub(super) fn resumed(temporary: &Path, path: &Path) -> io::Result<Self> {
        Ok(Self {
            file: fs::File::options().write(true).open(temporary)?,
            places: Some((temporary.to_owned(), path.to_owned())),
            may_copy: true,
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
    /// Fails as the operating system does; the old file is then still there, but for the one that
    /// the bytes are copied into.
    pub(super) fn finish(mut self) -> io::Result<()> {
        if let Some((temporary, path)) = &self.places {
            match fs::rename(temporary, path) {
                Err(error) if self.may_copy && error.kind() == io::ErrorKind::PermissionDenied => {
                    // Dropping `self` then removes the new file.
                    return copy_into(temporary, path);
                }
                renamed => renamed?,
            }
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

/// Gives `file`, which is new, the owner, the group and the permissions of `old`.
///
/// Only root can give a file away, and other users only to a group they are in. Where the owner
/// stays the user who runs the program, that is all. Where the group does, its members may do no
/// more than everybody could with `old`, or they would read what was kept from them. The bits that
/// let a program run as its file's owner or group are left out, as the system clears them when a
/// file is written to: another user could have set them on a file of their own, for the new one to
/// run as whoever replaced it.
///
/// # Errors
///
/// Fails as the operating system does.
fn like(file: &fs::File, old: &fs::Metadata) -> io::Result<()> {
    let new = file.metadata()?;
    let mut mode = old.mode() & 0o777;
    if (new.uid(), new.gid()) != (old.uid(), old.gid())
        && fchown(file, Some(old.uid()), Some(old.gid())).is_err()
        && new.gid() != old.gid()
        && fchown(file, None, Some(old.gid())).is_err()
    {
        mode = for_another_group(mode);
    }
    file.set_permissions(fs::Permissions::from_mode(mode))
}

/// The permissions `mode` for a file whose group is another than the one they were meant for: the
/// group's are those that everybody has as well.
fn for_another_group(mode: u32) -> u32 {
    mode & (0o707 | (mode & 0o007) << 3)
}

/// Makes the file at `path`, which is there, hold the bytes of the one at `from`. A failure can
/// leave a part of them.
///
/// It is opened without leave to make it, which Linux refuses for another user's file in a shared
/// folder.
///
/// # Errors
///
/// Fails as the operating system does.
fn copy_into(from: &Path, path: &Path) -> io::Result<()> {
    let mut from = fs::File::open(from)?;
    let mut file = fs::File::options().write(true).truncate(true).open(path)?;
    io::copy(&mut from, &mut file).map(|_| ())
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

/// The most bytes of the old file's name that the new one's holds. File systems take 255.
const NAME: usize = 200;

/// Opens, with `options`, a file that is new beside the one at `path`, and gives its path:
/// `.<name>.baryon-<process>`, with `-1`, `-2` and so on after it while that is taken, by a program
/// that was killed or by another thread. A long name is cut. A file or link that is there already
/// is never opened, so nobody who can write to the folder can lead the bytes elsewhere.
///
/// # Errors
///
/// Fails as the operating system does, and for a path that names no file.
fn beside(path: &Path, options: &mut fs::OpenOptions) -> io::Result<(fs::File, PathBuf)> {
    let name = path
        .file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "the path names no file"))?;
    let mut start = OsString::from(".");
    if name.len() <= NAME {
        start.push(name);
    } else {
        let whole = name.to_string_lossy();
        start.push(&whole[..whole.floor_char_boundary(NAME)]);
    }
    start.push(format!(".baryon-{}", std::process::id()));
    let mut temporary = start.clone();
    let mut count = 0_u64;
    loop {
        let place = path.with_file_name(&temporary);
        match options.create_new(true).open(&place) {
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                count += 1;
                temporary.clone_from(&start);
                temporary.push(format!("-{count}"));
            }
            made => return made.map(|file| (file, place)),
        }
    }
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
    use super::{copy_into, for_another_group, replace};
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

    /// The way out when a new file may not take the place of the old one, which the root user of a
    /// test machine never meets.
    #[test]
    fn the_new_bytes_are_copied_into_a_file_that_stays() {
        let directory = directory("copied");
        let (new, old) = (directory.join("new"), directory.join("old"));
        fs::write(&new, b"new").unwrap();
        assert!(copy_into(&new, &old).is_err());
        fs::write(&old, b"old bytes, longer than the new").unwrap();
        copy_into(&new, &old).unwrap();
        assert_eq!(fs::read(&old).unwrap(), b"new");
        fs::remove_dir_all(&directory).unwrap();
    }

    /// A name as long as the file system takes, in letters of two bytes, is written too, and what
    /// lies under the new file's name already, here a link to another file, is not touched.
    #[cfg(unix)]
    #[test]
    fn long_names_and_names_that_are_taken_are_written() {
        let directory = directory("names");
        let long = format!("a{}.nc", "\u{e9}".repeat(125));
        assert_eq!(long.len(), 254);
        fs::write(directory.join(&long), b"old").unwrap();
        replace(&directory.join(&long), |file| file.write_all(b"new")).unwrap();
        assert_eq!(fs::read(directory.join(&long)).unwrap(), b"new");
        fs::remove_file(directory.join(&long)).unwrap();
        fs::write(directory.join("other"), b"kept").unwrap();
        let taken = format!(".out.nc.baryon-{}", std::process::id());
        std::os::unix::fs::symlink("other", directory.join(&taken)).unwrap();
        replace(&directory.join("out.nc"), |file| file.write_all(b"new")).unwrap();
        assert_eq!(fs::read(directory.join("other")).unwrap(), b"kept");
        assert_eq!(names(&directory), [&taken, "other", "out.nc"]);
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
        // The second write has nothing to run as this user.
        fs::set_permissions(&path, fs::Permissions::from_mode(0o6755)).unwrap();
        replace(&path, |file| file.write_all(b"newer")).unwrap();
        let mode = fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(mode & 0o7777, 0o755);
        fs::remove_dir_all(&directory).unwrap();
    }

    #[test]
    fn root_gives_the_new_file_to_the_old_ones_owner() {
        use std::os::unix::fs::{MetadataExt, chown};
        let directory = directory("owner");
        let path = directory.join("out.nc");
        fs::write(&path, b"old").unwrap();
        // Only root can set the test up; other users' files stay theirs.
        if chown(&path, Some(12345), Some(12346)).is_ok() {
            replace(&path, |file| file.write_all(b"new")).unwrap();
            let new = fs::metadata(&path).unwrap();
            assert_eq!((new.uid(), new.gid()), (12345, 12346));
        }
        fs::remove_dir_all(&directory).unwrap();
    }

    #[test]
    fn another_group_may_do_no_more_than_everybody() {
        for (old, new) in [
            (0o640, 0o600),
            (0o664, 0o644),
            (0o755, 0o755),
            (0o606, 0o606),
        ] {
            assert_eq!(for_another_group(old), new, "{old:o}");
        }
    }
}
