//! Large arrays that lie in a file when they do not fit in memory, on Linux (roadmap 4.8.105,
//! [decision 0126](../../../../docs/decisions/0126-large-arrays-on-disk.md)).
//!
//! It is off until the program calls `scratch.allow()` or the person running it sets
//! `BARYON_SCRATCH`. A program that does neither pays some 20 ns for an array of 64 MiB or more,
//! for comparisons and reads of a flag, and nothing for a smaller one.
//!
//! Once it is on, each such array is looked at: when it is larger than what is left of the memory
//! ([`room`]), it lies in a file without a name ([`folder`]), which the system maps into the
//! program's memory. The system reads a page of it when the program uses it, and writes it back
//! when it needs the memory for something else. No other part of the runtime knows the difference,
//! except where an array is freed: [`free`] unmaps the file, and its blocks are free at once.
//!
//! The arrays that stay in memory are remembered too. Linux counts memory as used only once it is
//! written, so two arrays made one after the other and filled later would each seem to fit.
//!
//! **What it costs.** A few small files of the system are read for each large array, 0.3 ms, beside
//! the 20 ms that filling 64 MiB takes.

mod folder;
mod room;

use crate::panic::Failure;
use folder::Folder;
use std::alloc::Layout;
use std::io;
use std::path::Path;
use std::ptr::NonNull;
use std::sync::PoisonError;
use std::sync::atomic::{AtomicBool, Ordering};
// A race-check build uses POSIX thread locks, which Helgrind follows (`parallel/pthread.rs`).
#[cfg(feature = "race-check")]
use crate::parallel::pthread::{Mutex, MutexGuard};
#[cfg(not(feature = "race-check"))]
use std::sync::{Mutex, MutexGuard};

/// The folder when nobody names one. Linux keeps `/var/tmp` on a disk; `/tmp` is held in memory on
/// some systems.
const USUAL: &str = "/var/tmp";

/// The variable that names the folder, or forbids the disk when it is empty.
const VARIABLE: &str = "BARYON_SCRATCH";

/// Whether arrays may lie on disk. It never goes back, so an array that is freed while this is
/// `false` is in no file.
static ALLOWED: AtomicBool = AtomicBool::new(false);

/// What is known while arrays may lie on disk.
static STORE: Mutex<Store> = Mutex::new(Store {
    folder: None,
    is_settled: false,
    limit: None,
    on_disk: 0,
    arrays: Vec::new(),
});

/// The large arrays of the program and where the next goes.
struct Store {
    /// The folder of the files, once there is one.
    folder: Option<Folder>,
    /// Whether the person running the program chose, so that the program no longer can.
    is_settled: bool,
    /// The most bytes that all arrays on disk take together: half of what was free there before the
    /// first.
    limit: Option<u64>,
    /// The bytes they take now.
    on_disk: u64,
    /// The large arrays made since the disk was allowed.
    arrays: Vec<Array>,
}

/// A large array.
struct Array {
    /// The address of its first element, or 0 while the system is being asked for its memory.
    address: usize,
    /// Its bytes; for one on disk, those of its file.
    bytes: usize,
    /// Whether it lies in a file.
    is_on_disk: bool,
}

/// The store, whichever thread held it last.
fn store() -> MutexGuard<'static, Store> {
    STORE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Reads `BARYON_SCRATCH`, before the program starts: it names the folder, or forbids the disk when
/// it is empty.
///
/// # Errors
///
/// The message for the person, when the folder cannot be used.
pub(crate) fn start() -> Result<(), String> {
    let Some(named) = std::env::var_os(VARIABLE) else {
        return Ok(());
    };
    let mut store = store();
    store.is_settled = true;
    if named.is_empty() {
        return Ok(());
    }
    let path = Path::new(&named);
    let folder = Folder::open(path, true).map_err(|error| {
        format!(
            "{VARIABLE}: cannot keep arrays in `{}`: {}",
            path.display(),
            folder::reason(&error)
        )
    })?;
    store.folder = Some(folder);
    ALLOWED.store(true, Ordering::Relaxed);
    Ok(())
}

/// `scratch.allow(path)`: from now on a large array that does not fit in memory lies in a file in
/// the folder at `path`, or in the usual one when that is empty. It changes nothing when the person
/// running the program chose already. A second call moves no array that is there.
///
/// # Errors
///
/// Fails when the folder is none, cannot be written to, or cannot hold such files.
pub(crate) fn allow(path: &str) -> io::Result<()> {
    let mut store = store();
    if store.is_settled {
        return Ok(());
    }
    let folder = Folder::open(Path::new(if path.is_empty() { USUAL } else { path }), false)?;
    if store
        .folder
        .as_ref()
        .is_none_or(|known| known.path() != folder.path())
    {
        // While arrays are on disk their limit holds on, and less when little is free in the new
        // folder: all of them together keep to one.
        store.limit = match store.limit {
            Some(limit) if store.on_disk > 0 => {
                let free = folder.free().unwrap_or(0);
                Some(limit.min(store.on_disk + free / 2))
            }
            _ => None,
        };
        store.folder = Some(folder);
    }
    ALLOWED.store(true, Ordering::Relaxed);
    Ok(())
}

/// Memory for the large array of `layout`, all zeros, in a file; `None` when it fits in memory or
/// may not lie on disk, and is to be made there.
///
/// # Errors
///
/// [`Failure::Message`] when it fits neither in memory nor on disk.
#[cold]
#[inline(never)]
pub(crate) fn allocate(layout: Layout) -> Option<Result<NonNull<u8>, Failure<'static>>> {
    if !ALLOWED.load(Ordering::Relaxed) {
        return None;
    }
    let mut store = store();
    // The blocks kept for later arrays (`kept.rs`) may make the difference.
    if store.fits_in_memory(layout.size())
        || super::kept::release() && store.fits_in_memory(layout.size())
    {
        // Threads that make arrays at once each see those of the others.
        store.arrays.push(Array {
            address: 0,
            bytes: layout.size(),
            is_on_disk: false,
        });
        return None;
    }
    Some(store.place(layout.size()).map_err(|text| {
        // The program ends with this message, so it is given up to it.
        Failure::Message(Box::leak(text.into_boxed_str()))
    }))
}

/// Remembers where the large array of `layout` is that [`allocate`] left to the memory, or forgets
/// it when the system had none and `pointer` is null.
#[cold]
#[inline(never)]
pub(crate) fn in_memory(pointer: *mut u8, layout: Layout) {
    if !ALLOWED.load(Ordering::Relaxed) {
        return;
    }
    let mut store = store();
    let place = store
        .arrays
        .iter()
        .position(|one| one.address == 0 && one.bytes == layout.size());
    match place {
        Some(place) if pointer.is_null() => {
            store.arrays.swap_remove(place);
        }
        Some(place) => store.arrays[place].address = pointer.addr(),
        // The disk was allowed since, by another thread.
        None => {}
    }
}

/// Frees the large array at `pointer` if it lies on disk. Whether it does.
///
/// # Safety
///
/// `pointer` is that of an array or a text that is freed now and has not been before.
#[allow(unsafe_code, reason = "gives the file's memory back")]
#[cold]
#[inline(never)]
pub(crate) unsafe fn free(pointer: NonNull<u8>) -> bool {
    if !ALLOWED.load(Ordering::Relaxed) {
        return false;
    }
    let mut store = store();
    let address = pointer.addr().get();
    let Some(place) = store.arrays.iter().rposition(|one| one.address == address) else {
        return false;
    };
    let array = store.arrays.swap_remove(place);
    if array.is_on_disk {
        store.on_disk -= array.bytes as u64;
        // SAFETY: `Folder::place` made the file's memory of these bytes at `pointer`, and the
        // caller guarantees that nothing uses it any more.
        unsafe { folder::unmap(pointer, array.bytes) };
    }
    array.is_on_disk
}

impl Store {
    /// Whether an array of `bytes` fits in what is left of the memory once the arrays that are made
    /// but not filled yet have theirs, with an eighth of the whole to spare.
    fn fits_in_memory(&self, bytes: usize) -> bool {
        let promised: u64 = self
            .arrays
            .iter()
            .filter(|one| !one.is_on_disk)
            .map(|one| room::unfilled(one.address, one.bytes))
            .sum();
        room::memory().is_none_or(|memory| memory.has_room(bytes as u64, promised))
    }

    /// Puts an array of `bytes` into a file.
    ///
    /// # Errors
    ///
    /// The message the program ends with, when the limit is reached or the disk is full.
    fn place(&mut self, bytes: usize) -> Result<NonNull<u8>, String> {
        let Some(folder) = &self.folder else {
            return Err(format!("out of memory: could not allocate {bytes} bytes"));
        };
        let on_disk = self.on_disk;
        let limit = match self.limit {
            Some(limit) => limit,
            None => folder.free().map_or(0, |free| on_disk + free / 2),
        };
        self.limit = Some(limit);
        let bytes = bytes.next_multiple_of(super::linux::PAGE);
        let left = limit.saturating_sub(on_disk);
        let refused = |why: &str| {
            format!(
                "out of memory: an array of {} does not fit, and `{}`, the folder for large \
                 arrays, cannot hold it: {why}. {} are left of the most that arrays may take \
                 there, half of what was free; {VARIABLE} names another folder",
                size(bytes as u64),
                folder.path().display(),
                size(left),
            )
        };
        if bytes as u64 > left {
            return Err(refused("it is larger than what is left"));
        }
        let pointer = folder
            .place(bytes)
            .map_err(|error| refused(&folder::reason(&error)))?;
        self.on_disk += bytes as u64;
        self.arrays.push(Array {
            address: pointer.addr().get(),
            bytes,
            is_on_disk: true,
        });
        Ok(pointer)
    }
}

/// `bytes` as a person reads it: `"12.4 GiB"`.
#[allow(
    clippy::cast_precision_loss,
    reason = "one digit after the point is written"
)]
fn size(bytes: u64) -> String {
    let mega = bytes as f64 / f64::from(1 << 20);
    if mega < 1024.0 {
        format!("{mega:.1} MiB")
    } else {
        format!("{:.1} GiB", mega / 1024.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A store of its own whose files lie in the usual folder.
    fn store_with(limit: u64) -> Store {
        Store {
            folder: Some(Folder::open(Path::new(USUAL), false).unwrap()),
            is_settled: false,
            limit: Some(limit),
            on_disk: 0,
            arrays: Vec::new(),
        }
    }

    /// An array on disk is zeros, holds what is written, and leaves no name in the folder.
    #[test]
    fn an_array_lies_in_a_file() {
        let bytes = (1 << 20) + 5;
        let mut store = store_with(3 << 20);
        let pointer = store.place(bytes).unwrap();
        assert_eq!(store.on_disk, (1 << 20) + 4096);
        // SAFETY: the array has `bytes` bytes, all zeros, and nothing else refers to them.
        #[allow(unsafe_code, reason = "views the array under test as a slice")]
        let array = unsafe { std::slice::from_raw_parts_mut(pointer.as_ptr(), bytes) };
        assert!(array.iter().all(|&byte| byte == 0));
        array.fill(7);
        assert!(array.iter().all(|&byte| byte == 7));
        // What the system says lies there: a file that has been removed.
        let maps = std::fs::read_to_string("/proc/self/maps").unwrap();
        let start = format!("{:x}-", pointer.addr());
        let line = maps.lines().find(|line| line.starts_with(&start)).unwrap();
        assert!(
            line.contains(USUAL) && line.ends_with("(deleted)"),
            "{line}"
        );
        // SAFETY: `place` made the array with this size, and it is not used any more.
        #[allow(unsafe_code, reason = "frees the array under test")]
        unsafe {
            folder::unmap(pointer, (1 << 20) + 4096);
        }
    }

    /// The message says how much was asked for, where, and how much is left.
    #[test]
    fn the_limit_is_kept() {
        let mut store = store_with((2 << 30) + (512 << 20));
        store.on_disk = 1 << 30;
        assert_eq!(
            store.place(3 << 30).unwrap_err(),
            "out of memory: an array of 3.0 GiB does not fit, and `/var/tmp`, the folder for large \
             arrays, cannot hold it: it is larger than what is left. 1.5 GiB are left of the most \
             that arrays may take there, half of what was free; BARYON_SCRATCH names another folder"
        );
        assert_eq!(store.on_disk, 1 << 30);
        assert_eq!(size(100 << 20), "100.0 MiB");
    }

    /// The first array sets the limit, and a full disk is refused before anything is written.
    #[test]
    fn half_of_the_free_disk_is_the_limit() {
        let mut store = store_with(0);
        let free = store.folder.as_ref().unwrap().free().unwrap();
        store.limit = None;
        let pointer = store.place(4096).unwrap();
        // Other programs write to the disk meanwhile.
        let limit = store.limit.unwrap();
        assert!(limit > free / 4 && limit < free, "{limit} of {free}");
        // SAFETY: `place` made the array with this size, and nothing uses it.
        #[allow(unsafe_code, reason = "frees the array under test")]
        unsafe {
            folder::unmap(pointer, 4096);
        }
        store.limit = Some(u64::MAX);
        let message = store.place(1 << 46).unwrap_err();
        assert!(message.contains("cannot hold it: "), "{message}");
        assert_eq!(store.on_disk, 4096);
    }

    /// A folder that is none, or is held in memory, is refused in words.
    #[test]
    fn a_folder_that_cannot_hold_arrays_is_refused() {
        let refused = |path: &str| {
            let error = Folder::open(Path::new(path), true).err().unwrap();
            folder::reason(&error)
        };
        assert_eq!(refused("/no/such/folder"), "No such file or directory");
        assert_eq!(refused("/proc/self/status"), "Not a directory");
        if Path::new("/dev/shm").is_dir() {
            assert!(refused("/dev/shm").starts_with("it is held in memory"));
        }
    }
}
