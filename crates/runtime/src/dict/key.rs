//! Reading, hashing and comparing a key the way its [`KeyPart`]s describe it.

use super::{KeyPart, STR_PART, offset};

/// The fixed seed every hash starts from (the fractional part of the golden ratio), so hashes,
/// and therefore probe sequences, are the same on every run.
const SEED: u64 = 0x9E37_79B9_7F4A_7C15;

/// A key the runtime reads: its bytes and the parts that say how to hash and compare them.
#[derive(Clone, Copy)]
pub(crate) struct Key<'a> {
    /// The key's bytes, as compiled code lays the key out.
    pub(super) bytes: &'a [u8],
    /// Its parts.
    pub(super) parts: &'a [KeyPart],
}

impl<'a> Key<'a> {
    /// The key in `bytes`, described by `parts`.
    ///
    /// # Safety
    ///
    /// Every [`STR_PART`] of `bytes` holds a pointer to as many readable bytes as its length word
    /// says, with the top bit masked off, that stay readable while the key is used.
    #[allow(unsafe_code, reason = "the caller vouches for the key's `str` parts")]
    pub(crate) unsafe fn new(bytes: &'a [u8], parts: &'a [KeyPart]) -> Self {
        Self { bytes, parts }
    }

    /// The key when it is one integer of 8 bytes, the commonest key, or `None`: such a key
    /// compares as one word.
    pub(super) fn word(self) -> Option<u64> {
        match self.parts {
            [part] if part.kind == 8 => Some(self.integer(*part)),
            _ => None,
        }
    }

    /// The hash of the key: each part mixed into a state that starts at [`SEED`], then
    /// finalized so every bit of the input moves the low bits a slot is picked with. The top bit
    /// is always clear, so the hash is never [`HOLE`](super::HOLE).
    pub(super) fn hash(self) -> u64 {
        let mut state = SEED;
        for part in self.parts {
            if part.kind == STR_PART {
                let text = self.text(*part);
                let (chunks, rest) = text.as_chunks::<8>();
                for &chunk in chunks {
                    state = mix(state, u64::from_le_bytes(chunk));
                }
                if !rest.is_empty() {
                    state = mix(state, short_word(rest));
                }
                state = mix(state, text.len() as u64);
            } else {
                state = mix(state, self.integer(*part));
            }
        }
        finish(state) >> 1
    }

    /// Whether this key equals `other`, part by part: integers bit for bit, `str`s by their
    /// characters.
    pub(super) fn equals(self, other: Key<'_>) -> bool {
        self.parts.iter().all(|&part| {
            if part.kind == STR_PART {
                self.text(part) == other.text(part)
            } else {
                self.integer(part) == other.integer(part)
            }
        })
    }

    /// The integer part `part`, zero-extended to 64 bits. Zero-extending a signed integer keeps
    /// equal values equal, which is all hashing and comparing need.
    fn integer(self, part: KeyPart) -> u64 {
        let bytes = self.bytes.get(offset(part.offset)..).unwrap_or(&[]);
        // One read of the part's own width: a copy of a length known only at run time is a call.
        let read = match part.kind {
            8 => bytes.first_chunk().copied().map(u64::from_ne_bytes),
            4 => bytes
                .first_chunk()
                .map(|&word| u32::from_ne_bytes(word).into()),
            2 => bytes
                .first_chunk()
                .map(|&word| u16::from_ne_bytes(word).into()),
            _ => bytes.first().map(|&byte| byte.into()),
        };
        read.unwrap_or(0)
    }

    /// The characters of the `str` part `part`, as UTF-8 bytes.
    fn text(self, part: KeyPart) -> &'a [u8] {
        let start = offset(part.offset);
        let Some(header) = self.bytes.get(start..start + 16) else {
            return &[];
        };
        let mut word = [0; 8];
        word.copy_from_slice(&header[8..]);
        // The top bit flags a literal's bytes as not owned (decision 0022).
        let length = offset(u64::from_ne_bytes(word) & (u64::MAX >> 1));
        if length == 0 {
            return &[];
        }
        // SAFETY: `header` holds 16 readable bytes, and the first 8 are the `str`'s pointer;
        // reading it unaligned keeps its provenance whatever the key's alignment.
        #[allow(unsafe_code, reason = "reads the pointer of a `str` key part")]
        let pointer = unsafe { header.as_ptr().cast::<*const u8>().read_unaligned() };
        // SAFETY: `Key::new`'s caller guarantees a `str` part points to `length` readable bytes
        // for as long as the key is used.
        #[allow(unsafe_code, reason = "reads the characters of a `str` key part")]
        unsafe {
            std::slice::from_raw_parts(pointer, length)
        }
    }
}

/// Mixes `word` into the hash `state`: the step of the Fx hash, which multiplies by an odd
/// constant so every input bit reaches the high bits.
fn mix(state: u64, word: u64) -> u64 {
    (state.rotate_left(5) ^ word).wrapping_mul(0x517C_C1B7_2722_0A95)
}

/// The 64-bit finalizer of `MurmurHash3`, which spreads the high bits [`mix`] fills into the low
/// bits the index is probed with.
fn finish(mut state: u64) -> u64 {
    state ^= state >> 33;
    state = state.wrapping_mul(0xFF51_AFD7_ED55_8CCD);
    state ^= state >> 33;
    state = state.wrapping_mul(0xC4CE_B9FE_1A85_EC53);
    state ^ (state >> 33)
}

/// The bytes of `rest`, fewer than 8, as the low bytes of a little-endian word whose others are
/// zero.
pub(super) fn short_word(rest: &[u8]) -> u64 {
    rest.iter()
        .rev()
        .fold(0, |word, &byte| word << 8 | u64::from(byte))
}
