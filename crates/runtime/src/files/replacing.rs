//! Putting a new file in the place of an old one in one step, for the formats that write a whole
//! file again to change a part of it: `NetCDF` (decision 0047) and FITS (roadmap 4.2.19.16).

use std::ffi::OsString;
use std::fs;
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};

/// Makes what `contents` writes the file at `path` in one step: it is written to a new file beside
/// it, flushed to the disk, then renamed over it, so a program that stops partway, a crash or a
/// full disk leave the old file or the new one, never one cut short.
///
/// The new file, made by [`beside`], is in the same directory, since a rename is atomic only within
/// one file system, and it takes the old file's permissions before anything is written to it. It is
/// removed when anything fails; a process that is killed leaves it. It belongs to the user who runs
/// the program. A symbolic link at `path` is replaced by the file, not followed.
///
/// # Errors
///
/// The first error the operating system gives, or `contents` gives: making, writing or flushing
/// the new file, or renaming it.
pub(super) fn replace(
    path: &Path,
    contents: impl FnOnce(&mut fs::File) -> io::Result<()>,
) -> io::Result<()> {
    let (mut file, temporary) = beside(path, fs::File::options().write(true))?;
    let written = (|| {
        if let Ok(old) = fs::metadata(path) {
            file.set_permissions(old.permissions())?;
        }
        contents(&mut file)?;
        file.sync_all()?;
        fs::rename(&temporary, path)
    })();
    if written.is_err() {
        // The first error is the one to report.
        let _ = fs::remove_file(&temporary);
    }
    written
}

/// The most bytes of the old file's name that the new one's holds. File systems take 255.
const NAME: usize = 200;

/// Opens, with `options`, a file that is new beside the one at `path`, and gives its path:
/// `.<name>.baryon-<process>`, with `-1`, `-2` and so on after it while that is taken, by a program
/// that was killed or by another thread. A long name is cut. A file or link that is there already is
/// never opened, so nobody who can write to the folder can lead the bytes elsewhere.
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
        fs::remove_dir_all(&directory).unwrap();
    }
}
