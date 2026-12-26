//! The folder that holds the files of large arrays: which one can, how much is free there, and the
//! file of one array.
//!
//! A file has no name and only the user's own rights, so no other user can open it, and it is gone
//! when the program ends, however it ends. Its blocks are reserved before the array is used: a full
//! disk would otherwise end the program with a bus error at some later write.

#![allow(
    unsafe_code,
    reason = "asks the system about a disk and maps files of its own"
)]

use std::ffi::{CString, c_char, c_int, c_long, c_void};
use std::fs::{File, OpenOptions};
use std::io;
use std::mem::MaybeUninit;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::ptr::NonNull;

/// `struct statfs` of 64-bit Linux, the same on x86-64 and on ARM.
#[repr(C)]
struct DiskFacts {
    /// `f_type`: which file system it is.
    kind: c_long,
    /// `f_bsize`: the size of a block.
    block: c_long,
    /// `f_blocks` and `f_bfree`, which are not used.
    counts: [u64; 2],
    /// `f_bavail`: the blocks free for a user without special rights.
    available: u64,
    /// The rest: numbers of files, names and flags.
    rest: [u64; 10],
}

unsafe extern "C" {
    /// `statfs(2)`.
    fn statfs(path: *const c_char, facts: *mut DiskFacts) -> c_int;
    /// `fallocate(2)`, which fails where the blocks cannot be reserved. `posix_fallocate` would
    /// write zeros everywhere instead.
    fn fallocate(file: c_int, mode: c_int, start: i64, length: i64) -> c_int;
    /// `mmap(2)`.
    fn mmap(
        address: *mut c_void,
        length: usize,
        protection: c_int,
        flags: c_int,
        file: c_int,
        offset: i64,
    ) -> *mut c_void;
    /// `munmap(2)`.
    fn munmap(address: *mut c_void, length: usize) -> c_int;
    /// `getrlimit(2)`: writes the limit that holds now, and the most the program may raise it to.
    fn getrlimit(which: c_int, limits: *mut [u64; 2]) -> c_int;
    /// `mkostemp(3)`: makes and opens a file whose name nobody had, for its owner alone.
    fn mkostemp(template: *mut c_char, flags: c_int) -> c_int;
}

/// `O_TMPFILE` without `O_DIRECTORY`, which differs between processors and is added.
const NAMELESS: c_int = 0o20_000_000;
/// `O_DIRECTORY`.
const DIRECTORY: c_int = if cfg!(target_arch = "aarch64") {
    0o40_000
} else {
    0o200_000
};
/// `O_EXCL`, which here keeps the file from ever getting a name.
const NEVER_NAMED: c_int = 0o200;
/// `O_CLOEXEC`: programs that this one starts do not get the file.
const CLOSED_ON_START: c_int = 0o2_000_000;

/// `EINTR`: a signal came first.
const INTERRUPTED: i32 = 4;
/// `ENOTDIR`: it is something else.
const NOT_A_FOLDER: i32 = 20;
/// `ENOSPC`: the disk is full.
const FULL: i32 = 28;
/// `EDQUOT`: the user may take no more of it.
const QUOTA: i32 = 122;
/// `EOPNOTSUPP`: the file system cannot.
const NOT_SUPPORTED: i32 = 95;

/// The numbers of the file systems that are held in memory: tmpfs, ramfs and hugetlbfs.
const MEMORY: [c_long; 3] = [0x0102_1994, 0x8584_58f6, 0x9584_58f6];

/// Those of the file systems that lie on another computer, or may: NFS, SMB in its three forms, AFS
/// in two, Ceph, Lustre, GPFS, `BeeGFS`, `PanFS`, 9P, OCFS2, GFS2 and FUSE, which is `sshfs` and
/// many more.
const ELSEWHERE: [c_long; 15] = [
    0x6969,
    0x517b,
    0xff53_4d42,
    0xfe53_4d42,
    0x5346_414f,
    0x6b41_4653,
    0x00c3_6400,
    0x0bd0_0bd0,
    0x4750_4653,
    0x1983_0326,
    0xaad7_aaea,
    0x0102_1997,
    0x7461_636f,
    0x0116_1970,
    0x6573_5546,
];

/// A folder that can hold large arrays.
pub(super) struct Folder {
    /// Its path, from the root, so that it holds when the program changes its directory.
    path: PathBuf,
}

impl Folder {
    /// The folder at `path`, once a file in it has had a block reserved. One on another computer is
    /// taken only when a person named it, `by_person`: a program cannot know what the connection
    /// bears.
    ///
    /// # Errors
    ///
    /// Fails when it is no folder or cannot be written to, when it is held in memory, where an
    /// array would save nothing, when it is on another computer and no person named it, and when no
    /// block can be reserved.
    pub(super) fn open(path: &Path, by_person: bool) -> io::Result<Self> {
        let folder = Self {
            path: std::fs::canonicalize(path)?,
        };
        if !std::fs::metadata(&folder.path)?.is_dir() {
            return Err(io::Error::from_raw_os_error(NOT_A_FOLDER));
        }
        let kind = folder.facts()?.kind;
        if MEMORY.contains(&kind) {
            return Err(io::Error::other(
                "it is held in memory, so an array there would save none",
            ));
        }
        if ELSEWHERE.contains(&kind) && !by_person {
            return Err(io::Error::other(
                "it is on another computer; a program may use it only when the person running it \
                 names it, as in `BARYON_SCRATCH=/scratch ./program`",
            ));
        }
        folder.reserved(super::super::linux::PAGE)?;
        Ok(folder)
    }

    /// Its path.
    pub(super) fn path(&self) -> &Path {
        &self.path
    }

    /// The bytes free there for this user.
    ///
    /// # Errors
    ///
    /// Fails when the system does not say.
    pub(super) fn free(&self) -> io::Result<u64> {
        let facts = self.facts()?;
        let block = u64::try_from(facts.block).unwrap_or(0);
        Ok(facts.available.saturating_mul(block))
    }

    /// Memory of `bytes`, a multiple of a page, that lies in a file of its own there. All of it is
    /// zero.
    ///
    /// # Errors
    ///
    /// Fails when the file cannot be made, the disk is full, or the program has no addresses left.
    pub(super) fn place(&self, bytes: usize) -> io::Result<NonNull<u8>> {
        /// `PROT_READ | PROT_WRITE`.
        const READ_AND_WRITE: c_int = 3;
        /// `MAP_SHARED`: what is written goes to the file.
        const SHARED: c_int = 1;
        let file = self.reserved(bytes)?;
        // SAFETY: the kernel picks the address, so no memory of the program is touched. The file
        // has `bytes` bytes, and nothing else can open it to make it shorter.
        let address = unsafe {
            mmap(
                std::ptr::null_mut(),
                bytes,
                READ_AND_WRITE,
                SHARED,
                file.as_raw_fd(),
                0,
            )
        };
        // `MAP_FAILED` is the last address.
        if address.addr() == usize::MAX {
            return Err(io::Error::last_os_error());
        }
        NonNull::new(address.cast()).ok_or_else(|| io::Error::from(io::ErrorKind::OutOfMemory))
    }

    /// A new file of `bytes` bytes there, whose blocks are reserved and hold zeros.
    ///
    /// # Errors
    ///
    /// Fails when it cannot be made, the blocks cannot be reserved, or the program may not make a
    /// file that large.
    fn reserved(&self, bytes: usize) -> io::Result<File> {
        if bytes as u64 > longest_file() {
            return Err(io::Error::other(
                "your account may not make a file that large (`ulimit -f`)",
            ));
        }
        let file = self.file()?;
        let length = i64::try_from(bytes).map_err(|_| io::Error::from_raw_os_error(FULL))?;
        loop {
            // SAFETY: the descriptor is open, and the call touches no memory of the program.
            if unsafe { fallocate(file.as_raw_fd(), 0, 0, length) } == 0 {
                return Ok(file);
            }
            let error = io::Error::last_os_error();
            if error.raw_os_error() != Some(INTERRUPTED) {
                return Err(error);
            }
        }
    }

    /// A new, empty file there without a name. A file system that has no such files gives it a name
    /// that is removed at once.
    ///
    /// # Errors
    ///
    /// Fails when the folder cannot be written to.
    fn file(&self) -> io::Result<File> {
        let nameless = OpenOptions::new()
            .read(true)
            .write(true)
            .mode(0o600)
            .custom_flags(NAMELESS | DIRECTORY | NEVER_NAMED)
            .open(&self.path);
        match nameless {
            // An old kernel or a file system without such files takes it for a directory.
            Err(error)
                if error.kind() == io::ErrorKind::IsADirectory
                    || error.raw_os_error() == Some(NOT_SUPPORTED) => {}
            answer => return answer,
        }
        let mut name = c_path(&self.path.join("baryon-XXXXXX"))?.into_bytes_with_nul();
        // SAFETY: the name ends with six `X` and a zero, and the call writes only over the `X`.
        let descriptor = unsafe { mkostemp(name.as_mut_ptr().cast(), CLOSED_ON_START) };
        if descriptor < 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: the call just opened the descriptor, and nothing else has it.
        let file = File::from(unsafe { OwnedFd::from_raw_fd(descriptor) });
        name.pop();
        std::fs::remove_file(Path::new(std::ffi::OsStr::from_bytes(&name)))?;
        Ok(file)
    }

    /// What the system says about the disk the folder is on.
    ///
    /// # Errors
    ///
    /// Fails when it says nothing.
    fn facts(&self) -> io::Result<DiskFacts> {
        let path = c_path(&self.path)?;
        let mut facts = MaybeUninit::<DiskFacts>::zeroed();
        // SAFETY: `path` ends with a zero, and `facts` has the room the call writes to.
        if unsafe { statfs(path.as_ptr(), facts.as_mut_ptr()) } != 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: the call wrote it, and any bytes are such numbers.
        Ok(unsafe { facts.assume_init() })
    }
}

/// The largest file that the program may make, in bytes, as `ulimit -f` sets it. Asking for a
/// larger one would end the program with a signal, and without a word.
fn longest_file() -> u64 {
    /// `RLIMIT_FSIZE`.
    const FILE_SIZE: c_int = 1;
    let mut limits = [u64::MAX; 2];
    // SAFETY: `limits` has the two numbers that the call writes.
    let answer = unsafe { getrlimit(FILE_SIZE, &raw mut limits) };
    if answer == 0 { limits[0] } else { u64::MAX }
}

/// `path` as the C library takes it.
///
/// # Errors
///
/// Fails when it holds a zero.
fn c_path(path: &Path) -> io::Result<CString> {
    CString::new(path.as_os_str().as_bytes())
        .map_err(|_| io::Error::from(io::ErrorKind::InvalidInput))
}

/// Gives the memory of an array on disk back, and with it the blocks of its file.
///
/// # Safety
///
/// [`Folder::place`] made `bytes` bytes at `pointer`, and nothing uses them any more.
pub(super) unsafe fn unmap(pointer: NonNull<u8>, bytes: usize) {
    // SAFETY: the caller guarantees that the range is a whole mapping that is no longer used. The
    // call fails only for a range that is none.
    unsafe { munmap(pointer.as_ptr().cast(), bytes) };
}

/// Why a folder or a file in it could not be used, in words that need no number.
pub(super) fn reason(error: &io::Error) -> String {
    match error.raw_os_error() {
        Some(FULL) => "the disk is full".to_owned(),
        Some(QUOTA) => "you may use no more of this disk".to_owned(),
        Some(NOT_SUPPORTED) => {
            "its file system cannot reserve the room of a file before it is written".to_owned()
        }
        _ => crate::files::OsFailure::from_io(error, "").strerror,
    }
}
