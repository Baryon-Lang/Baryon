//! `baryon run`'s finished programs, kept so that a second run of an unchanged package starts at
//! once instead of building again (roadmap 2.40), as Go keeps the programs of `go run`.
//!
//! A program is kept under the user's own cache folder, `$XDG_CACHE_HOME` where that is set, and
//! otherwise `~/.cache` on Linux and `~/Library/Caches` on macOS:
//!
//! ```text
//! ~/.cache/baryon/run/8f1d03c2a97be645/program    the executable
//! ~/.cache/baryon/run/8f1d03c2a97be645/inputs     everything it was built from
//! ```
//!
//! `inputs` holds the text of every source file and everything else the build read ([`Inputs`]). A
//! kept program is used only when its `inputs` are, byte for byte, those of the build that would
//! otherwise run. The name of its folder is a hash of them, which only says where to look: two
//! packages whose hashes agree still differ in their `inputs`.
//!
//! **Nothing here can fail a run.** Whatever goes wrong, a full or read-only disk, a folder that
//! belongs to another user, a damaged file, the answer is that no program is kept, and `baryon run`
//! builds one as if this module did not exist.
//!
//! **Several runs at once.** A program is written into a folder of its own and moved into place in
//! one step, so an interrupted run leaves no half of a program where a later one looks. A run holds
//! a shared lock on `inputs` while its program runs, and [`Programs::make_room`] removes only a
//! program it can lock alone, since a panic reads the running program's file for its line numbers.
//! Some network disks have no locks. Nothing is kept there, as nothing could be used or removed.
//!
//! **Nobody else's files.** A program is used only when it, its folders and the cache folder
//! belong to this user and no other user may write to them ([`Programs::is_private`]), and when no
//! other user may put another folder in the place of one above them ([`Programs::stays`]).

mod inputs;

pub(crate) use inputs::Inputs;

use std::fs::{self, DirBuilder, File, Permissions};
use std::io;
use std::os::unix::fs::{DirBuilderExt as _, MetadataExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use std::{env, process, thread};

/// How many bytes of programs are kept: about 100 debug builds of 5 MB. The ones used longest ago
/// go first.
const LIMIT: u64 = 512 << 20;

/// How old a folder that an interrupted run left half written is when it is removed.
const ABANDONED: Duration = Duration::from_hours(24);

/// The name of the executable in its folder, which is also what `argparse` calls it in its help, so
/// it is the name `baryon run` gives a program it has just built.
pub(crate) const PROGRAM: &str = "program";

/// The name of the file that says what a program was built from.
const INPUTS: &str = "inputs";

/// The bit of a folder's mode that lets only the owner of a file in it rename or remove the file,
/// as in `/tmp`.
const STICKY: u32 = 0o1000;

/// The user that a container shows in place of every user it does not know, such as the root of the
/// machine around it, who owns `/home` there.
const NOBODY: u32 = 65534;

/// The folder of kept programs, found to belong to this user alone.
pub(crate) struct Programs {
    /// The folder, `baryon/run` in the user's cache folder.
    folder: PathBuf,
    /// The user every file in it must belong to, the one this process creates files as.
    user: u32,
    /// How many bytes of programs to keep.
    limit: u64,
}

/// A kept program that is safe to start, and stays in place as long as this value lives.
pub(crate) struct Kept {
    /// The executable.
    pub(crate) program: PathBuf,
    /// The open `inputs` file, whose shared lock keeps another run from removing the program.
    _lock: File,
}

impl Programs {
    /// The programs of this user, or `None` where there is no cache folder that is theirs alone.
    pub(crate) fn open() -> Option<Self> {
        let absolute = |name: &str| {
            let path = PathBuf::from(env::var_os(name)?);
            path.is_absolute().then_some(path)
        };
        let home = if cfg!(target_os = "macos") {
            "Library/Caches"
        } else {
            ".cache"
        };
        let cache =
            absolute("XDG_CACHE_HOME").or_else(|| absolute("HOME").map(|path| path.join(home)))?;
        Self::within(&cache, LIMIT)
    }

    /// The programs in the cache folder `cache`, which is created if it is missing, keeping at most
    /// `limit` bytes of them. Nothing is created where the folder to create it in is another
    /// user's, so `sudo baryon run` leaves nothing of root's in the home of the user who ran it.
    fn within(cache: &Path, limit: u64) -> Option<Self> {
        let user = user()?;
        let existing = cache.ancestors().find(|folder| folder.exists())?;
        if fs::metadata(existing).ok()?.uid() != user {
            return None;
        }
        create(cache)?;
        // The cache folder may be a link to a larger disk. What counts is where it leads.
        let cache = fs::canonicalize(cache).ok()?;
        let parent = cache.join("baryon");
        let programs = Self {
            folder: parent.join("run"),
            user,
            limit,
        };
        if !cache.ancestors().skip(1).all(|above| programs.stays(above)) {
            return None;
        }
        // Each is checked before anything is created in it.
        for folder in [&cache, &parent, &programs.folder] {
            create(folder)?;
            if !programs.is_private(folder) {
                return None;
            }
        }
        Some(programs)
    }

    /// Whether `path` is a file or folder of this user's own, not a link, that no other user may
    /// write to.
    fn is_private(&self, path: &Path) -> bool {
        fs::symlink_metadata(path).is_ok_and(|found| {
            !found.is_symlink() && found.uid() == self.user && found.mode() & 0o022 == 0
        })
    }

    /// Whether what this user has in the folder `above` stays there: no other user but root may
    /// rename it. One who could would put a folder of their own in its place after it was checked.
    fn stays(&self, above: &Path) -> bool {
        fs::metadata(above).is_ok_and(|found| {
            [self.user, 0, NOBODY].contains(&found.uid())
                && (found.mode() & 0o022 == 0 || found.mode() & STICKY != 0)
        })
    }

    /// The folder of the program built from `inputs`, whether or not there is one.
    fn place(&self, inputs: &Inputs) -> PathBuf {
        self.folder.join(inputs.name())
    }

    /// The program built from exactly `inputs`, marked as used now, or `None` when there is none
    /// that is safe to start.
    pub(crate) fn find(&self, inputs: &Inputs) -> Option<Kept> {
        let place = self.place(inputs);
        let (program, listed) = (place.join(PROGRAM), place.join(INPUTS));
        if ![&place, &program, &listed]
            .iter()
            .all(|path| self.is_private(path))
        {
            return None;
        }
        let lock = File::open(&listed).ok()?;
        lock.try_lock_shared().ok()?;
        // Another run may have removed the program before the lock was held, not after.
        if fs::read(&listed).ok()? != inputs.bytes() || !program.is_file() {
            return None;
        }
        // The oldest go first when there is no room. A time that cannot be set costs only that.
        let _ = lock.set_modified(SystemTime::now());
        Some(Kept {
            program,
            _lock: lock,
        })
    }

    /// Keeps the program `built`, just built from `inputs`, and removes the ones used longest ago
    /// when there are too many. It is copied, about 5 ms, so `built` can run and be removed as if
    /// nothing were kept.
    pub(crate) fn keep(&self, inputs: &Inputs, built: &Path) {
        let writing = self.folder.join(new_name("writing"));
        let place = self.place(inputs);
        let kept = self.write(inputs, built, &writing).is_ok()
            // Another run may have kept the same program first. What is there and cannot be used is
            // damaged, and makes way.
            && self.find(inputs).is_none()
            && (!place.exists() || remove_unused(&place))
            && fs::rename(&writing, &place).is_ok();
        if !kept {
            let _ = fs::remove_dir_all(&writing);
        }
        self.make_room();
    }

    /// Writes the folder `writing` with the program `built` and its `inputs`, all of it on the disk
    /// when this returns, so a power cut cannot leave a folder in place whose files are empty.
    ///
    /// # Errors
    ///
    /// Fails when anything cannot be written, when the program alone would take a quarter of the
    /// space there is for all, or when the disk has no locks.
    fn write(&self, inputs: &Inputs, built: &Path, writing: &Path) -> io::Result<()> {
        if fs::metadata(built)?.len() > self.limit / 4 {
            return Err(io::ErrorKind::FileTooLarge.into());
        }
        DirBuilder::new().mode(0o700).create(writing)?;
        copy(built, &writing.join(PROGRAM))?;
        // macOS keeps the line numbers of a panic in a folder beside the program.
        let lines = built.with_extension("dSYM");
        if lines.is_dir() {
            copy(&lines, &writing.join(PROGRAM).with_extension("dSYM"))?;
        }
        let listed = writing.join(INPUTS);
        fs::write(&listed, inputs.bytes())?;
        // Where this lock fails, no later run could use the program or remove it.
        lock_alone(&listed)?.sync_all()?;
        // `umask` may let a group write to new files; only this user may.
        for path in [writing.join(PROGRAM), listed] {
            let mode = fs::metadata(&path)?.mode() & 0o755;
            fs::set_permissions(&path, Permissions::from_mode(mode))?;
        }
        Ok(())
    }

    /// Removes the programs used longest ago until the rest take at most `limit` bytes, but none
    /// that is running, and the folders that runs interrupted a day ago left behind.
    fn make_room(&self) {
        let Ok(entries) = fs::read_dir(&self.folder) else {
            return;
        };
        let mut programs = Vec::new();
        for entry in entries.flatten() {
            let path = entry.path();
            let used = |path: &Path| fs::metadata(path).and_then(|found| found.modified());
            if let Ok(used) = used(&path.join(INPUTS))
                && !entry.file_name().to_string_lossy().contains('-')
            {
                programs.push((used, size(&path), path));
            } else if used(&path).is_ok_and(|used| used.elapsed().is_ok_and(|age| age > ABANDONED))
            {
                let _ = fs::remove_dir_all(&path);
            }
        }
        programs.sort();
        let mut total: u64 = programs.iter().map(|(_, size, _)| size).sum();
        for (_, size, path) in programs {
            if total <= self.limit {
                break;
            }
            if remove_unused(&path) {
                total -= size;
            }
        }
    }
}

/// A name for a new file or folder that nobody else uses: `start`, the process's number, the
/// thread's, and the time, which tells apart two machines that share a home folder and a process
/// number. Two threads can read the same time, since a Mac's clock counts microseconds.
fn new_name(start: &str) -> String {
    let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
    let moment = now.map_or(0, |since| since.as_nanos());
    let thread = format!("{:?}", thread::current().id());
    let thread: String = thread.chars().filter(char::is_ascii_digit).collect();
    format!("{start}-{}-{thread}-{moment}", process::id())
}

/// The user this process creates files as, which the standard library has no other way to say than
/// to create one. `create_new` refuses a link that somebody else put in its place.
fn user() -> Option<u32> {
    let probe = env::temp_dir().join(new_name("baryon-user"));
    let created = File::create_new(&probe).ok()?;
    let _ = fs::remove_file(&probe);
    Some(created.metadata().ok()?.uid())
}

/// Creates the folder `path`, and those it is in, for this user alone, unless it is there already.
fn create(path: &Path) -> Option<()> {
    if path.is_dir() {
        return Some(());
    }
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(path)
        .ok()
}

/// Opens the file `path` and locks it for this process alone, until the file is closed. It is
/// opened for writing too, though nothing is written: on NFS such a lock needs that.
///
/// # Errors
///
/// Fails when the file cannot be opened, when another process holds a lock on it, and on a disk
/// without locks.
fn lock_alone(path: &Path) -> io::Result<File> {
    let file = File::options().read(true).write(true).open(path)?;
    file.try_lock()?;
    Ok(file)
}

/// Removes the kept program in the folder `path` unless a run holds its lock, and says whether it
/// did. One without a file to lock is damaged, and in use by nobody.
fn remove_unused(path: &Path) -> bool {
    let listed = path.join(INPUTS);
    let lock = lock_alone(&listed);
    if lock.is_err() && listed.is_file() {
        return false;
    }
    // Moved aside first, so no run finds a folder with only some of its files.
    let aside = path.with_extension(format!("removing-{}", process::id()));
    fs::rename(path, &aside).is_ok() && fs::remove_dir_all(&aside).is_ok()
}

/// The bytes the files under `path` hold, at any depth.
fn size(path: &Path) -> u64 {
    let Ok(entries) = fs::read_dir(path) else {
        return fs::symlink_metadata(path).map_or(0, |found| found.len());
    };
    entries.flatten().map(|entry| size(&entry.path())).sum()
}

/// Copies the file or folder `from` to `to`, and waits until the copy is on the disk.
///
/// # Errors
///
/// Fails when anything cannot be read or written.
fn copy(from: &Path, to: &Path) -> io::Result<()> {
    if !from.is_dir() {
        fs::copy(from, to)?;
        return File::open(to)?.sync_all();
    }
    fs::create_dir(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        copy(&entry.path(), &to.join(entry.file_name()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
