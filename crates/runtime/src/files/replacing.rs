//! Putting a new file in the place of an old one in one step, for the formats that write a whole
//! file again to change a part of it: `NetCDF` (decision 0047) and FITS (roadmap 4.2.19.16).

use std::ffi::OsString;
use std::fs;
use std::io::{self, BufWriter, Write};
use std::path::Path;

/// Makes what `contents` writes the file at `path` in one step: it is written to a new file beside
/// it, flushed to the disk, then renamed over it, so a program that stops partway, a crash or a
/// full disk leave the old file or the new one, never one cut short.
///
/// The new file is `.<name>.baryon-<process>` in the same directory, since a rename is atomic
/// only within one file system, and it takes the old file's permissions before anything is written
/// to it. It is removed when anything fails; a process that is killed leaves it. A symbolic link at
/// `path` is replaced by the file, not followed.
///
/// # Errors
///
/// The first error the operating system gives, or `contents` gives: making, writing or flushing
/// the new file, or renaming it.
pub(super) fn replace(
    path: &Path,
    contents: impl FnOnce(&mut fs::File) -> io::Result<()>,
) -> io::Result<()> {
    let name = path
        .file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "the path names no file"))?;
    let mut temporary = OsString::from(".");
    temporary.push(name);
    temporary.push(format!(".baryon-{}", std::process::id()));
    let temporary = path.with_file_name(temporary);
    let written = (|| {
        let mut file = fs::File::create(&temporary)?;
        if let Ok(old) = fs::metadata(path) {
            file.set_permissions(old.permissions())?;
        }
        contents(&mut file)?;
        file.sync_all()?;
        fs::rename(&temporary, path)
    })();
    if written.is_err() {
        // The first error is the one to report; the new file may not exist at all.
        let _ = fs::remove_file(&temporary);
    }
    written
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
