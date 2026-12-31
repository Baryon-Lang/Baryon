//! A file written in parts, for `<std>/file_parts.byn` (roadmap 4.8.258): a picture with many
//! layers is never in memory a second time as a file. The parts go to a new file beside the one they will
//! replace, by [`write_after`](super::fits::write_after) and [`write_at`]. Each call opens the file
//! by its name, so nothing is kept between them. Until [`finish`] the old file is as it was.

use super::OsFailure;
use super::replacing::Replacement;
use std::fs::File;
use std::io::{self, BufWriter, Seek, SeekFrom, Write};
use std::path::Path;

/// How many bytes are gathered before they are written.
const BUFFER: usize = 64 * 1024;

/// Makes the empty file `temporary`, beside `path`, for [`finish`] to put there. It has the owner,
/// the permissions and the attributes of the file at `path` when there is one.
///
/// # Errors
///
/// Fails as the operating system does, with `AlreadyExists` when `temporary` is there, and with
/// `Unsupported` when what is at `path` is not a plain file of one name, or when the new file cannot
/// be like it. Writing into the old one is then the way that keeps what it has.
pub(crate) fn begin(temporary: &str, path: &str) -> Result<(), OsFailure> {
    Replacement::begin(Path::new(temporary), Path::new(path))
        .map_err(|error| OsFailure::from_io(&error, temporary))
}

/// Writes what `emit` writes into the file `temporary` from byte `offset` on, over what is there.
///
/// # Errors
///
/// Fails as the operating system does, and with `InvalidInput` when `offset` is not a number.
pub(crate) fn write_at(
    temporary: &str,
    offset: &str,
    emit: impl FnOnce(&mut dyn Write) -> io::Result<()>,
) -> Result<(), OsFailure> {
    let written = || {
        let start = offset
            .parse()
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "no offset"))?;
        let mut file = File::options().write(true).open(temporary)?;
        file.seek(SeekFrom::Start(start))?;
        let mut writer = BufWriter::with_capacity(BUFFER, file);
        emit(&mut writer)?;
        writer.flush()
    };
    written().map_err(|error| OsFailure::from_io(&error, temporary))
}

/// Puts the file `temporary`, which [`begin`] made for `path`, there. `temporary` is gone then,
/// also after a failure.
///
/// # Errors
///
/// Fails as the operating system does; the old file is then still there.
pub(crate) fn finish(temporary: &str, path: &str) -> Result<(), OsFailure> {
    Replacement::resumed(Path::new(temporary), Path::new(path))
        .and_then(Replacement::finish)
        .map_err(|error| OsFailure::from_io(&error, path))
}

#[cfg(test)]
mod tests {
    use super::{begin, finish, write_at};
    use crate::files::fits::write_after;
    use std::fs;
    use std::os::unix::fs::{MetadataExt, PermissionsExt, chown, symlink};
    use std::path::PathBuf;
    use std::process::Command;

    /// A new empty directory for one test, named after it and this process.
    fn directory(test: &str) -> PathBuf {
        let name = format!("baryon-parts-{}-{test}", std::process::id());
        let path = std::env::temp_dir().join(name);
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        path
    }

    /// The old file is whole until the end, and the new one then has its permissions.
    #[test]
    fn parts_become_the_file_at_the_end() {
        let directory = directory("whole");
        let (path, new) = (directory.join("a.xcf"), directory.join(".a.xcf.new"));
        fs::write(&path, b"old").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();
        let (path, new) = (path.to_str().unwrap(), new.to_str().unwrap());
        begin(new, path).unwrap();
        assert!(begin(new, path).is_err());
        write_after(new, |file| file.write_all(b"head....")).unwrap();
        write_after(new, |file| file.write_all(b" and body")).unwrap();
        write_at(new, "4", |file| file.write_all(b"1234")).unwrap();
        assert!(write_at(new, "four", |file| file.write_all(b"1234")).is_err());
        assert_eq!(fs::read(path).unwrap(), b"old");
        finish(new, path).unwrap();
        assert_eq!(fs::read(path).unwrap(), b"head1234 and body");
        let mode = fs::metadata(path).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o640);
        assert_eq!(fs::read_dir(&directory).unwrap().count(), 1);
        fs::remove_dir_all(&directory).unwrap();
    }

    /// A link, a second name, a folder and a missing folder are left as they are.
    #[test]
    fn what_cannot_be_replaced_is_refused() {
        let directory = directory("refused");
        let place = |name: &str| directory.join(name).to_str().unwrap().to_owned();
        fs::write(place("file"), b"old").unwrap();
        symlink("file", place("link")).unwrap();
        assert!(begin(&place("new"), &place("link")).is_err());
        assert!(begin(&place("new"), directory.to_str().unwrap()).is_err());
        assert!(begin(&place("no/new"), &place("no/file")).is_err());
        begin(&place("new"), &place("fresh")).unwrap();
        fs::remove_file(place("new")).unwrap();
        fs::hard_link(place("file"), place("second")).unwrap();
        assert!(begin(&place("new"), &place("file")).is_err());
        assert_eq!(fs::read_dir(&directory).unwrap().count(), 3);
        fs::remove_dir_all(&directory).unwrap();
    }

    /// Tags, and lists of who may use a file, would not be on a new one, so the old one is refused.
    #[test]
    fn a_file_with_attributes_is_refused() {
        let directory = directory("attributes");
        let place = |name: &str| directory.join(name).to_str().unwrap().to_owned();
        fs::write(place("file"), b"old").unwrap();
        begin(&place("new"), &place("file")).unwrap();
        fs::remove_file(place("new")).unwrap();
        let (command, arguments) = if cfg!(target_os = "macos") {
            ("chmod", ["+a", "everyone deny delete"].as_slice())
        } else {
            (
                "python3",
                [
                    "-c",
                    "import os, sys; os.setxattr(sys.argv[1], 'user.tag', b'red')",
                ]
                .as_slice(),
            )
        };
        // Not every system has the program, nor every file system attributes.
        let set = Command::new(command)
            .args(arguments)
            .arg(place("file"))
            .output();
        if set.is_ok_and(|output| output.status.success()) {
            assert!(begin(&place("new"), &place("file")).is_err());
        }
        assert_eq!(fs::read_dir(&directory).unwrap().count(), 1);
        fs::remove_dir_all(&directory).unwrap();
    }

    /// A folder that lets no file be made refuses, though the file in it may be written, and another
    /// user's file stays theirs. Root may do both, and then the owner is the same.
    #[test]
    fn a_closed_folder_and_another_owner_lose_nothing() {
        let directory = directory("closed");
        let place = |name: &str| directory.join(name).to_str().unwrap().to_owned();
        fs::write(place("file"), b"old").unwrap();
        let _ = chown(place("file"), Some(12345), Some(12346));
        let owner = |name: &str| {
            let about = fs::metadata(place(name)).unwrap();
            (about.uid(), about.gid())
        };
        let before = owner("file");
        fs::set_permissions(&directory, fs::Permissions::from_mode(0o555)).unwrap();
        if begin(&place("new"), &place("file")).is_ok() {
            finish(&place("new"), &place("file")).unwrap();
        }
        fs::set_permissions(&directory, fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(owner("file"), before);
        assert_eq!(fs::read_dir(&directory).unwrap().count(), 1);
        fs::remove_dir_all(&directory).unwrap();
    }

    /// A file that cannot take the place goes away.
    #[test]
    fn a_failed_end_leaves_no_new_file() {
        let directory = directory("failed");
        let place = |name: &str| directory.join(name).to_str().unwrap().to_owned();
        begin(&place("new"), &place("target")).unwrap();
        fs::create_dir(place("target")).unwrap();
        fs::write(place("target/inside"), b"kept").unwrap();
        assert!(finish(&place("new"), &place("target")).is_err());
        assert_eq!(fs::read_dir(&directory).unwrap().count(), 1);
        fs::remove_dir_all(&directory).unwrap();
    }
}
