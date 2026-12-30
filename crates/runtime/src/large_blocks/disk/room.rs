//! How much memory is left: what Linux says of the whole computer, and of the limit that a
//! container sets.

use super::super::linux::PAGE;
use std::ffi::{c_int, c_void};
use std::fs;
use std::path::{Path, PathBuf};

/// How many pages of an array are looked at to see how much of it has been written.
const LOOKS: usize = 32;

/// The memory a program can use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Memory {
    /// All of it: that of the computer or the limit of the container, in bytes.
    whole: u64,
    /// What is left of it, counting what the system can take back at once.
    left: u64,
}

impl Memory {
    /// Whether `bytes` more fit, with an eighth of the whole to spare, once arrays of `promised`
    /// bytes that the program has made and not filled yet have theirs.
    pub(super) fn has_room(self, bytes: u64, promised: u64) -> bool {
        let needed = bytes
            .saturating_add(promised)
            .saturating_add(self.whole / 8);
        needed <= self.left
    }

    /// The smaller of the two in each: what holds when both limits do.
    fn within(self, whole: u64, used: u64) -> Self {
        Self {
            whole: self.whole.min(whole),
            left: self.left.min(whole.saturating_sub(used)),
        }
    }
}

/// How many bytes of the array of `bytes` at `address` have no memory yet, since the program has
/// not written to them; all of them for the address 0. It looks at [`LOOKS`] of its pages, evenly
/// spread, so it is off by a few hundredths of the array at most.
#[allow(unsafe_code, reason = "asks the system which pages have memory")]
pub(super) fn unfilled(address: usize, bytes: usize) -> u64 {
    unsafe extern "C" {
        /// `mincore(2)`: writes for each page whether it has memory, as the lowest bit.
        fn mincore(address: *mut c_void, length: usize, found: *mut u8) -> c_int;
    }
    let mut empty = 0;
    for look in 0..LOOKS {
        let place = address + bytes / LOOKS * look + bytes / (2 * LOOKS);
        let page = std::ptr::without_provenance_mut(place - place % PAGE);
        let mut found = 0;
        // SAFETY: the call reads no memory of the program, and refuses a page that is not there. It
        // writes one byte for the one page.
        let answer = unsafe { mincore(page, PAGE, &raw mut found) };
        if address == 0 || answer != 0 || found & 1 == 0 {
            empty += 1;
        }
    }
    (bytes / LOOKS * empty) as u64
}

/// The memory left now, or `None` where the system does not say.
pub(super) fn memory() -> Option<Memory> {
    let facts = fs::read_to_string("/proc/meminfo").ok()?;
    let mut memory = Memory {
        whole: kibibytes(&facts, "MemTotal:")?,
        left: kibibytes(&facts, "MemAvailable:")?,
    };
    let groups = fs::read_to_string("/proc/self/cgroup").unwrap_or_default();
    for group in folders(&groups, Path::new("/sys/fs/cgroup")) {
        if let Some((whole, used)) = limit_of(&group) {
            memory = memory.within(whole, used);
        }
    }
    Some(memory)
}

/// The number after `name` in the lines of `facts`, which count in KiB, in bytes.
fn kibibytes(facts: &str, name: &str) -> Option<u64> {
    let line = facts.lines().find_map(|line| line.strip_prefix(name))?;
    let count: u64 = line.split_whitespace().next()?.parse().ok()?;
    count.checked_mul(1024)
}

/// The folders under `root` that hold the limits of the groups this program is in, each with those
/// above it, as `groups`, the text of `/proc/self/cgroup`, lists them. Inside a container a path
/// may be that of the computer outside, which is not there; the root then holds the limit.
fn folders(groups: &str, root: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for line in groups.lines() {
        let mut parts = line.splitn(3, ':').skip(1);
        let (Some(kinds), Some(path)) = (parts.next(), parts.next()) else {
            continue;
        };
        // The second version has one tree and names no kind; the first has one for the memory.
        let tree = if kinds.is_empty() {
            root.to_owned()
        } else if kinds.split(',').any(|kind| kind == "memory") {
            root.join("memory")
        } else {
            continue;
        };
        let path = Path::new(path.trim_start_matches('/'));
        found.extend(
            path.ancestors()
                .map(|part| tree.join(part))
                .filter(|folder| folder.is_dir()),
        );
    }
    found
}

/// The limit of the group in `folder` and how much of it is used, less what the system can take
/// back at once; `None` when it has no limit.
fn limit_of(folder: &Path) -> Option<(u64, u64)> {
    let number = |name: &str| -> Option<u64> {
        let text = fs::read_to_string(folder.join(name)).ok()?;
        text.trim().parse().ok()
    };
    // Without a limit the second version says `max`, and the first a number past any memory.
    let whole = number("memory.max").or_else(|| number("memory.limit_in_bytes"))?;
    let used = number("memory.current").or_else(|| number("memory.usage_in_bytes"))?;
    let facts = fs::read_to_string(folder.join("memory.stat")).unwrap_or_default();
    let mut spare = 0;
    for line in facts.lines() {
        let mut words = line.split_whitespace();
        // The first version counts the groups below only in the names with `total_`.
        if matches!(words.next(), Some("inactive_file" | "total_inactive_file")) {
            let count = words.next().and_then(|count| count.parse().ok());
            spare = spare.max(count.unwrap_or(0));
        }
    }
    Some((whole, used.saturating_sub(spare)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One GiB.
    const GIB: u64 = 1 << 30;

    #[test]
    fn an_eighth_is_spared_and_unfilled_arrays_count() {
        let memory = Memory {
            whole: 16 * GIB,
            left: 10 * GIB,
        };
        assert!(memory.has_room(8 * GIB, 0));
        assert!(!memory.has_room(8 * GIB + 1, 0));
        assert!(memory.has_room(5 * GIB, 3 * GIB));
        assert!(!memory.has_room(5 * GIB + 1, 3 * GIB));
        assert!(!memory.has_room(u64::MAX, u64::MAX));
        let held = memory.within(8 * GIB, 6 * GIB);
        assert!(held.has_room(GIB, 0));
        assert!(!held.has_room(GIB + 1, 0));
    }

    /// Memory that is asked for has no pages until it is written.
    #[test]
    fn half_an_array_is_written() {
        let bytes = 64 << 20;
        let mut array: Vec<u8> = Vec::with_capacity(bytes);
        let address = array.as_ptr().addr();
        assert_eq!(unfilled(address, bytes), bytes as u64);
        array.resize(bytes / 2, 1);
        let half = unfilled(address, bytes);
        assert!((28 << 20..=36 << 20).contains(&half), "{half}");
        assert_eq!(unfilled(0, bytes), bytes as u64);
    }

    #[test]
    fn the_system_says_how_much_there_is() {
        let memory = memory().unwrap();
        assert!(memory.left <= memory.whole && memory.whole > 0);
        assert!(memory.has_room(0, 0) || memory.left < memory.whole / 8);
    }

    /// The limits of a group and of those above it are found in both versions, and pages of files
    /// that the system can take back count as free.
    #[test]
    fn a_container_sets_the_limit() {
        let root = std::env::temp_dir().join(format!("baryon-groups-{}", std::process::id()));
        let write = |folder: &str, files: &[(&str, &str)]| {
            fs::create_dir_all(root.join(folder)).unwrap();
            for (name, text) in files {
                fs::write(root.join(folder).join(name), text).unwrap();
            }
        };
        write(
            "work/job",
            &[("memory.max", "max\n"), ("memory.current", "7\n")],
        );
        write(
            "work",
            &[
                ("memory.max", "1000\n"),
                ("memory.current", "700\n"),
                ("memory.stat", "anon 100\ninactive_file 250\n"),
            ],
        );
        write(
            "memory",
            &[
                ("memory.limit_in_bytes", "2000\n"),
                ("memory.usage_in_bytes", "500\n"),
                ("memory.stat", "inactive_file 1\ntotal_inactive_file 100\n"),
            ],
        );
        let limits = |groups: &str| -> Vec<_> {
            let found = folders(groups, &root);
            found.iter().filter_map(|one| limit_of(one)).collect()
        };
        assert_eq!(limits("0::/work/job\n"), [(1000, 450)]);
        assert_eq!(
            limits("4:cpu:/\n9:memory,hugetlb:/outside/box\n"),
            [(2000, 400)]
        );
        assert!(limits("nothing\n0::/\n").is_empty());
        fs::remove_dir_all(root).unwrap();
    }
}
