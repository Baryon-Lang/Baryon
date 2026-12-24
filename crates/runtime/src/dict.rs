//! The hash table behind `dict` (decision 0035): CPython's compact layout, with a fixed hash seed
//! so the same program stores and iterates its keys the same way on every run.
//!
//! A table is two arrays. The **entries** hold the keys and values in insertion order, each
//! entry laid out by the compiler as the record `(u64 hash, K, V)`, so an entry is a whole number
//! of 64-bit words and the `(K, V)` pair starts 8 bytes in. The **index** is an open-addressing
//! hash table of positions into the entries, probed linearly from the key's hash. Each
//! slot also holds 24 bits of the hash, so a probe reads an entry only when it is almost surely the
//! one wanted: in a large table every entry read is a trip to memory. Iterating is a walk over the
//! dense entries array, and the index, 8 bytes a slot, stays small.
//!
//! Removing a key leaves a hole: its entry's hash becomes [`HOLE`], which iteration skips, and its
//! index slot becomes [`DELETED`], which probing steps over. Holes are reclaimed when the entries
//! array is full and the table is rebuilt, so removing never moves an entry and positions stay
//! valid until the next insertion. Holes at the end go at once, so the last entry always holds a
//! key and taking the newest key out, again and again, costs the same at any size.
//!
//! The runtime does not know the key type. The compiler describes it with a [`DictLayout`]: the
//! size of an entry and of the key, and the key's [`KeyPart`]s, each an integer of 1, 2, 4 or 8
//! bytes or a `str`. Keys hash and compare part by part, so padding inside a tuple key is never
//! read, and a `str` part compares its characters, not its address. Floats are never keys, so
//! comparing integers bit for bit is exact equality.
//!
//! Moving a key or value is a byte copy, as it is everywhere in compiled code. The runtime never
//! drops a key or value: compiled code drops what an entry owns before it removes the entry or
//! frees the table.

mod key;

pub(crate) use self::key::Key;

use self::key::short_word;
use crate::panic::Failure;

/// The hash word of an entry that was removed. Real hashes have their top bit clear, so no key
/// hashes to it.
pub(crate) const HOLE: u64 = u64::MAX;

/// An index slot that never held a position: probing stops here.
const EMPTY: u64 = u64::MAX;

/// An index slot whose entry was removed: probing steps over it, and an insertion may reuse it.
const DELETED: u64 = u64::MAX - 1;

/// How many low bits of an index slot hold the position: enough for a million million entries,
/// more than any machine has memory for. The 24 bits above them are the top bits of the hash,
/// the **tag**.
const POSITION_BITS: u32 = 40;

/// The smallest index, in slots. A power of two, so a hash picks a slot with a mask.
const MINIMUM_SLOTS: usize = 8;

/// The [`KeyPart::kind`] of a `str` part: 16 bytes, a pointer and a length word whose top bit is
/// the "not owned" flag of decision 0022.
pub const STR_PART: u64 = 0;

/// How the compiler describes one `dict` type to the runtime: a constant it emits once per type
/// and passes to every call.
///
/// # Example
///
/// The layout of a `dict[i64, f64]`: an entry is the hash, the key and the value, 24 bytes, and
/// the key is one 8-byte integer at its start.
///
/// ```
/// use runtime::{DictLayout, KeyPart};
///
/// static PARTS: [KeyPart; 1] = [KeyPart { offset: 0, kind: 8 }];
/// let layout = DictLayout { entry_size: 24, key_size: 8, part_count: 1, parts: PARTS.as_ptr() };
/// assert_eq!(layout.key_size, 8);
/// ```
#[repr(C)]
#[derive(Debug)]
pub struct DictLayout {
    /// The size of an entry in bytes, a multiple of 8: the record `(u64, K, V)`.
    pub entry_size: u64,
    /// The size of the key in bytes. The key starts 8 bytes into an entry.
    pub key_size: u64,
    /// How many parts `parts` points to, at least 1.
    pub part_count: u64,
    /// The key's parts, in order.
    pub parts: *const KeyPart,
}

/// One part of a key that hashes and compares: an integer, `bool` or enum tag, or a `str`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyPart {
    /// Where the part starts, in bytes from the start of the key.
    pub offset: u64,
    /// The part's size in bytes for an integer, 1, 2, 4 or 8; [`STR_PART`] for a `str`.
    pub kind: u64,
}

/// A `dict`'s table. Compiled code holds a pointer to one, null while the `dict` is empty, and
/// reads one field itself: `entries`, the first word, to reach an entry by its position. The rest
/// is the runtime's alone.
#[repr(C)]
#[derive(Debug)]
pub struct Table {
    /// The first word of the entries array: `storage`'s buffer, read by compiled code.
    entries: *mut u64,
    /// The number of keys, `len(d)`.
    live: i64,
    /// The entries written so far, with memory reserved for `capacity` of them, so adding one
    /// never moves the others.
    storage: Vec<u64>,
    /// How many entries have been written since the last rebuild, holes included.
    used: usize,
    /// How many entries `storage` has room for: two thirds of the slots, rounded down.
    capacity: usize,
    /// The index: for each slot, an entry's tag and position ([`slot_word`]), [`EMPTY`] or
    /// [`DELETED`].
    index: Vec<u64>,
}

impl Table {
    /// A new empty table with room for a few entries of `layout`'s size.
    ///
    /// # Errors
    ///
    /// Fails when the memory cannot be allocated.
    pub(crate) fn new(layout: &DictLayout) -> Result<Self, Failure<'static>> {
        let mut table = Self {
            entries: std::ptr::null_mut(),
            live: 0,
            storage: Vec::new(),
            used: 0,
            capacity: 0,
            index: Vec::new(),
        };
        table.rebuild(layout, MINIMUM_SLOTS)?;
        Ok(table)
    }

    /// The number of keys.
    pub(crate) fn len(&self) -> i64 {
        self.live
    }

    /// The position of the entry whose key equals `key`, or -1 when there is none.
    ///
    /// Cost: one hash of the key, then one comparison per entry in its probe sequence that has
    /// the same tag; constant time on average.
    pub(crate) fn find(&self, layout: &DictLayout, key: Key<'_>) -> i64 {
        let hash = key.hash();
        let words = words_per_entry(layout);
        if let Some(word) = key.word() {
            return self.probe(hash, |at| self.storage.get(at * words + 1) == Some(&word));
        }
        self.probe(hash, |at| {
            self.storage[at * words] == hash
                && self.key_at(layout, position_of(at), key.parts).equals(key)
        })
    }

    /// The first position in `hash`'s probe sequence that has its tag and passes `matches`, or
    /// -1 when an empty slot comes first.
    fn probe(&self, hash: u64, matches: impl Fn(usize) -> bool) -> i64 {
        let mask = self.index.len() - 1;
        let mut slot = slot_of(hash, mask);
        loop {
            let word = self.index[slot];
            // An empty or deleted slot can share the tag, so both are told apart first.
            if word == EMPTY {
                return -1;
            }
            if word ^ slot_word(hash, 0) < 1 << POSITION_BITS && word != DELETED {
                let at = position_in(word);
                if matches(at) {
                    return position_of(at);
                }
            }
            slot = (slot + 1) & mask;
        }
    }

    /// Adds `key`, which must not be in the table yet, as the last entry, copying its bytes in,
    /// and returns the new entry's position. Its value is left for compiled code to write.
    ///
    /// When the entries array is full the table is rebuilt first, dropping the holes and
    /// doubling when needed, so positions from before the call may change.
    ///
    /// # Errors
    ///
    /// Fails when the table must grow and the memory cannot be allocated.
    pub(crate) fn insert(
        &mut self,
        layout: &DictLayout,
        key: Key<'_>,
    ) -> Result<i64, Failure<'static>> {
        if self.used == self.capacity {
            let wanted = usize::try_from(self.live).unwrap_or(0).saturating_mul(3);
            let slots = wanted.next_power_of_two().max(MINIMUM_SLOTS);
            self.rebuild(layout, slots)?;
        }
        let hash = key.hash();
        let position = self.used;
        let words = words_per_entry(layout);
        // Within the memory `rebuild` reserved, so the entries stay where they are.
        self.storage.push(hash);
        let (key_words, rest) = key.bytes.as_chunks::<8>();
        for &word in key_words {
            self.storage.push(u64::from_ne_bytes(word));
        }
        if !rest.is_empty() {
            self.storage.push(u64::from_le(short_word(rest)));
        }
        self.storage.resize((position + 1) * words, 0);
        self.used += 1;
        self.live += 1;
        self.place(hash, position);
        Ok(position_of(position))
    }

    /// Removes the entry at `position`, which holds a key: marks the entry a hole and its slot
    /// deleted. Compiled code has already moved the value out and dropped the key.
    ///
    /// Holes at the end of the entries are dropped. Their index slots stay deleted, so the room
    /// they took goes with them: the table is rebuilt after as many insertions as if they were
    /// still there, and the index always keeps an empty slot for probing to stop at.
    ///
    /// Cost: one lookup, and each hole is dropped once.
    pub(crate) fn remove(&mut self, layout: &DictLayout, position: i64) {
        let hash = self.hash_at(layout, position);
        let mask = self.index.len() - 1;
        let mut slot = slot_of(hash, mask);
        let wanted = slot_word(hash, at(position));
        while self.index[slot] != wanted {
            if self.index[slot] == EMPTY {
                return;
            }
            slot = (slot + 1) & mask;
        }
        self.index[slot] = DELETED;
        let words = words_per_entry(layout);
        self.storage[at(position) * words] = HOLE;
        self.live -= 1;
        while self.used > 0 && self.storage[(self.used - 1) * words] == HOLE {
            self.used -= 1;
            self.capacity -= 1;
        }
        self.storage.truncate(self.used * words);
    }

    /// The position of the newest key, the last in insertion order, or -1 when there is none.
    pub(crate) fn last(&self) -> i64 {
        position_of(self.used) - 1
    }

    /// A new table with the same entries at the same positions, their bytes copied as they are.
    /// What a key or a value owns is still the original's, for compiled code to replace.
    ///
    /// Cost: one allocation and one copy of bytes for the entries and as much for the index;
    /// nothing is hashed again.
    ///
    /// # Errors
    ///
    /// Fails when the memory cannot be allocated.
    pub(crate) fn duplicate(&self) -> Result<Self, Failure<'static>> {
        // The same room too, so a key added to the copy moves no entry.
        let mut storage = same_words(&self.storage, self.storage.capacity())?;
        Ok(Self {
            entries: storage.as_mut_ptr(),
            live: self.live,
            used: self.used,
            capacity: self.capacity,
            index: same_words(&self.index, self.index.len())?,
            storage,
        })
    }

    /// The first position at or after `position` that holds a key, or -1 when none does.
    pub(crate) fn next(&self, layout: &DictLayout, position: i64) -> i64 {
        let Ok(start) = usize::try_from(position) else {
            return -1;
        };
        let words = words_per_entry(layout);
        (start..self.used)
            .find(|&at| self.storage[at * words] != HOLE)
            .map_or(-1, position_of)
    }

    /// The entries that hold keys, in insertion order, each as the `words` 64-bit words of its
    /// record: the hash, then the key and the value as compiled code lays them out. For the
    /// runtime's own reads of a whole `dict`, such as the `env=` of `subprocess.run`.
    pub(crate) fn entries(&self, words: usize) -> impl Iterator<Item = &[u64]> {
        self.storage
            .chunks_exact(words.max(1))
            .take(self.used)
            .filter(|entry| entry[0] != HOLE)
    }

    /// Rebuilds the table with an index of `slots` slots, copying the entries that hold keys
    /// across in order and leaving the holes behind.
    ///
    /// Cost: one pass over the entries and one insertion into the new index per key.
    fn rebuild(&mut self, layout: &DictLayout, slots: usize) -> Result<(), Failure<'static>> {
        let words = words_per_entry(layout);
        let capacity = slots * 2 / 3;
        let total = capacity.saturating_mul(words);
        let mut index = same_words(&[], slots)?;
        // With no holes every entry stays at its position, and the array grows where it is when
        // the system can do that.
        if at(self.live) == self.used {
            let more = total.saturating_sub(self.storage.len());
            self.storage
                .try_reserve_exact(more)
                .map_err(|_| Failure::OutOfMemory {
                    bytes: total.saturating_mul(8),
                })?;
        } else {
            let mut storage = same_words(&[], total)?;
            for entry in self.entries(words) {
                storage.extend_from_slice(entry);
            }
            self.storage = storage;
        }
        let used = self.storage.len() / words;
        index.resize(slots, EMPTY);
        self.index = index;
        self.used = used;
        self.capacity = capacity;
        self.entries = self.storage.as_mut_ptr();
        for position in 0..used {
            let hash = self.storage[position * words];
            self.place(hash, position);
        }
        Ok(())
    }

    /// Puts `position` in the first empty or deleted slot of `hash`'s probe sequence. There is
    /// always one: at most two thirds of the slots hold a position or are deleted.
    fn place(&mut self, hash: u64, position: usize) {
        let mask = self.index.len() - 1;
        let mut slot = slot_of(hash, mask);
        while self.index[slot] < DELETED {
            slot = (slot + 1) & mask;
        }
        self.index[slot] = slot_word(hash, position);
    }

    /// The hash word of the entry at `position`.
    fn hash_at(&self, layout: &DictLayout, position: i64) -> u64 {
        self.storage[at(position) * words_per_entry(layout)]
    }

    /// The key of the entry at `position`.
    fn key_at<'a>(&'a self, layout: &DictLayout, position: i64, parts: &'a [KeyPart]) -> Key<'a> {
        let words = words_per_entry(layout);
        let start = at(position) * words + 1;
        let bytes = bytes_of(&self.storage[start..start + words - 1]);
        Key {
            bytes: &bytes[..offset(layout.key_size).min(bytes.len())],
            parts,
        }
    }
}

/// A new vector of the same `words`, each 8 bytes, with room for `capacity` of them.
///
/// # Errors
///
/// Fails when the memory cannot be allocated.
fn same_words<Word: Copy>(words: &[Word], capacity: usize) -> Result<Vec<Word>, Failure<'static>> {
    let mut same = Vec::new();
    same.try_reserve_exact(capacity)
        .map_err(|_| Failure::OutOfMemory {
            bytes: capacity.saturating_mul(8),
        })?;
    same.extend_from_slice(words);
    Ok(same)
}

/// The first slot `hash` probes in an index of `mask + 1` slots.
fn slot_of(hash: u64, mask: usize) -> usize {
    offset(hash) & mask
}

/// The index slot of the entry at `position` with `hash`: the hash's top 24 bits, the tag, above
/// the position. A hash's top bit is clear, so the tag is the 24 bits below that one.
fn slot_word(hash: u64, position: usize) -> u64 {
    (hash << 1 >> POSITION_BITS << POSITION_BITS) | position as u64
}

/// The position an index slot holds that is neither [`EMPTY`] nor [`DELETED`].
fn position_in(word: u64) -> usize {
    offset(word & ((1 << POSITION_BITS) - 1))
}

/// The position `at` as compiled code holds it, an `i64`. A table never has more entries than
/// fit in memory, so the conversion never saturates in practice.
fn position_of(at: usize) -> i64 {
    i64::try_from(at).unwrap_or(i64::MAX)
}

/// The index into the entries of `position`, which is not negative.
fn at(position: i64) -> usize {
    usize::try_from(position).unwrap_or(usize::MAX)
}

/// The number of 64-bit words in one entry of `layout`.
fn words_per_entry(layout: &DictLayout) -> usize {
    offset(layout.entry_size) / 8
}

/// `value` as a `usize`. Every target is 64-bit, so nothing is lost.
fn offset(value: u64) -> usize {
    usize::try_from(value).unwrap_or(usize::MAX)
}

/// The bytes of `words`, in memory order.
fn bytes_of(words: &[u64]) -> &[u8] {
    // SAFETY: a `u64` slice is readable as bytes: `u8` has alignment 1, every byte of an
    // initialized `u64` is initialized, and the length is the same memory's size in bytes.
    #[allow(unsafe_code, reason = "views an entry's words as bytes")]
    unsafe {
        std::slice::from_raw_parts(words.as_ptr().cast::<u8>(), size_of_val(words))
    }
}

#[cfg(test)]
mod tests;
