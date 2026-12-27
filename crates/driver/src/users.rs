//! Which user this process works for, and which folders another user of the computer could change
//! under it.

use std::fs::{self, File};
use std::os::unix::fs::MetadataExt as _;
use std::path::Path;
use std::time::SystemTime;
use std::{env, process, thread};

/// The bit of a folder's mode that lets only the owner of a file in it rename or remove the file,
/// as in `/tmp`.
const STICKY: u32 = 0o1000;

/// The user that a container shows in place of every user it does not know, such as the root of the
/// machine around it, who owns `/home` there.
const NOBODY: u32 = 65534;

/// The user this process creates files as, which the standard library has no other way to say than
/// to create one. `create_new` refuses a link that somebody else put in its place, and the file
/// itself is asked, not its name.
pub(crate) fn user() -> Option<u32> {
    let probe = env::temp_dir().join(new_name("baryon-user"));
    let created = File::create_new(&probe).ok()?;
    let _ = fs::remove_file(&probe);
    Some(created.metadata().ok()?.uid())
}

/// Whether what `user` has in the folder `folder` stays there: no other user but root may rename
/// it, in that folder or in one above. One who could would put a file of their own in its place
/// after it was checked. `folder` has no links in it, as `fs::canonicalize` gives it.
pub(crate) fn stays_in(folder: &Path, user: u32) -> bool {
    folder.ancestors().all(|above| {
        fs::metadata(above).is_ok_and(|found| {
            [user, 0, NOBODY].contains(&found.uid())
                && (found.mode() & 0o022 == 0 || found.mode() & STICKY != 0)
        })
    })
}

/// A name for a new file or folder that nobody else uses: `start`, the process's number, the
/// thread's, and the time. The time tells apart two machines that share a home folder and a process
/// number, and keeps what a killed run left behind, or somebody who counted the process numbers
/// ahead put there, from being in the way. Two threads can read the same time, since a Mac's clock
/// counts microseconds.
pub(crate) fn new_name(start: &str) -> String {
    let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
    let moment = now.map_or(0, |since| since.as_nanos());
    let thread = format!("{:?}", thread::current().id());
    let thread: String = thread.chars().filter(char::is_ascii_digit).collect();
    format!("{start}-{}-{thread}-{moment}", process::id())
}
