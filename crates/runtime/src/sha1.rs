//! SHA-1 by the processor's own instructions (FIPS 180-4, section 6.1; roadmap 1.7.146), beside
//! the rounds in Baryon in the library's `hashlib_rounds` file, for the reasons and in the way of
//! the `sha256` module. Every processor with instructions for SHA-256 has these too.
//!
//! The 80 rounds of a block are 20 groups of four, and every five groups choose in another way.
//! Each group past the fourth first works out the next four words of the 80 the rounds use, from
//! the last 16.

pub(crate) use crate::sha256::{BLOCK, available};

/// Works `blocks`, one after another, into the five words `state`. Gives `false`, and leaves
/// `state` as it was, on a processor without the instructions.
///
/// Cost: under a millisecond for each million bytes.
pub(crate) fn work(state: &mut [u32; 5], blocks: &[[u8; BLOCK]]) -> bool {
    if !available() {
        return false;
    }
    #[cfg(target_arch = "x86_64")]
    #[allow(
        unsafe_code,
        reason = "calls code for processor features it checked for"
    )]
    // SAFETY: the processor has every feature the function needs.
    unsafe {
        x86::work(state, blocks);
    }
    #[cfg(target_arch = "aarch64")]
    #[allow(
        unsafe_code,
        reason = "calls code for a processor feature it checked for"
    )]
    // SAFETY: the processor has the feature the function needs.
    unsafe {
        arm::work(state, blocks);
    }
    true
}

/// The 16 words of `block`, four to a group, as a block has their big ends first.
fn words(block: &[u8; BLOCK]) -> [[u32; 4]; 4] {
    let mut words = [[0; 4]; 4];
    let bytes = block.as_chunks::<4>().0;
    for (word, bytes) in words.iter_mut().flatten().zip(bytes) {
        *word = u32::from_be_bytes(*bytes);
    }
    words
}

/// The rounds by the SHA extensions of x86.
#[cfg(target_arch = "x86_64")]
mod x86 {
    use super::{BLOCK, words};
    use std::arch::x86_64::{
        __m128i, _mm_add_epi32, _mm_extract_epi32, _mm_set_epi32, _mm_sha1msg1_epu32,
        _mm_sha1msg2_epu32, _mm_sha1nexte_epu32, _mm_sha1rnds4_epu32, _mm_xor_si128,
    };

    /// Four words in a register, the first in its high bits, as these instructions want them.
    #[target_feature(enable = "sse4.1")]
    fn register(words: [u32; 4]) -> __m128i {
        let [first, second, third, fourth] = words.map(u32::cast_signed);
        _mm_set_epi32(first, second, third, fourth)
    }

    /// [`work`](super::work) on a processor that has the instructions.
    #[target_feature(enable = "sha,sse4.1")]
    #[allow(clippy::many_single_char_names, reason = "the names of FIPS 180-4")]
    pub(super) fn work(state: &mut [u32; 5], blocks: &[[u8; BLOCK]]) {
        let [a, b, c, d, e] = *state;
        let mut front = register([a, b, c, d]);
        let mut last = register([e, 0, 0, 0]);
        for block in blocks {
            let (front_before, last_before) = (front, last);
            let mut schedule = words(block).map(|four| register(four));
            // The four words before the group before, whose first is this group's fifth word once
            // it is turned.
            let mut earlier = front;
            for group in 0..20 {
                if group >= 4 {
                    let [first, second, third, fourth] = schedule;
                    let mixed = _mm_xor_si128(_mm_sha1msg1_epu32(first, second), third);
                    schedule = [second, third, fourth, _mm_sha1msg2_epu32(mixed, fourth)];
                }
                let four = schedule[group.min(3)];
                let sum = if group == 0 {
                    _mm_add_epi32(last, four)
                } else {
                    _mm_sha1nexte_epu32(earlier, four)
                };
                earlier = front;
                front = match group / 5 {
                    0 => _mm_sha1rnds4_epu32::<0>(front, sum),
                    1 => _mm_sha1rnds4_epu32::<1>(front, sum),
                    2 => _mm_sha1rnds4_epu32::<2>(front, sum),
                    _ => _mm_sha1rnds4_epu32::<3>(front, sum),
                };
            }
            last = _mm_sha1nexte_epu32(earlier, last_before);
            front = _mm_add_epi32(front, front_before);
        }
        *state = [
            _mm_extract_epi32::<3>(front),
            _mm_extract_epi32::<2>(front),
            _mm_extract_epi32::<1>(front),
            _mm_extract_epi32::<0>(front),
            _mm_extract_epi32::<3>(last),
        ]
        .map(i32::cast_unsigned);
    }
}

/// The rounds by the SHA-2 extension of arm64, which holds SHA-1's too.
#[cfg(target_arch = "aarch64")]
mod arm {
    use super::{BLOCK, words};
    use std::arch::aarch64::{
        uint32x4_t, vaddq_u32, vdupq_n_u32, vgetq_lane_u32, vsetq_lane_u32, vsha1cq_u32,
        vsha1h_u32, vsha1mq_u32, vsha1pq_u32, vsha1su0q_u32, vsha1su1q_u32,
    };

    /// The constant each round adds, one for every five groups.
    const CONSTANTS: [u32; 4] = [0x5a82_7999, 0x6ed9_eba1, 0x8f1b_bcdc, 0xca62_c1d6];

    /// Four words in a register, the first in its low bits.
    #[target_feature(enable = "neon")]
    fn register(words: [u32; 4]) -> uint32x4_t {
        let all = vdupq_n_u32(words[0]);
        let all = vsetq_lane_u32::<1>(words[1], all);
        let all = vsetq_lane_u32::<2>(words[2], all);
        vsetq_lane_u32::<3>(words[3], all)
    }

    /// [`work`](super::work) on a processor that has the instructions.
    #[target_feature(enable = "neon,sha2")]
    #[allow(clippy::many_single_char_names, reason = "the names of FIPS 180-4")]
    pub(super) fn work(state: &mut [u32; 5], blocks: &[[u8; BLOCK]]) {
        let [a, b, c, d, mut last] = *state;
        let mut front = register([a, b, c, d]);
        for block in blocks {
            let (front_before, last_before) = (front, last);
            let mut schedule = words(block).map(|four| register(four));
            for group in 0..20 {
                if group >= 4 {
                    let [first, second, third, fourth] = schedule;
                    let mixed = vsha1su0q_u32(first, second, third);
                    schedule = [second, third, fourth, vsha1su1q_u32(mixed, fourth)];
                }
                let choice = group / 5;
                let sum = vaddq_u32(schedule[group.min(3)], vdupq_n_u32(CONSTANTS[choice]));
                let next = vsha1h_u32(vgetq_lane_u32::<0>(front));
                front = match choice {
                    0 => vsha1cq_u32(front, last, sum),
                    2 => vsha1mq_u32(front, last, sum),
                    _ => vsha1pq_u32(front, last, sum),
                };
                last = next;
            }
            front = vaddq_u32(front, front_before);
            last = last.wrapping_add(last_before);
        }
        *state = [
            vgetq_lane_u32::<0>(front),
            vgetq_lane_u32::<1>(front),
            vgetq_lane_u32::<2>(front),
            vgetq_lane_u32::<3>(front),
            last,
        ];
    }
}

#[cfg(test)]
mod tests {
    use super::{available, work};

    /// SHA-1's first five words (FIPS 180-4, section 5.3.1).
    const START: [u32; 5] = [
        0x6745_2301,
        0xefcd_ab89,
        0x98ba_dcfe,
        0x1032_5476,
        0xc3d2_e1f0,
    ];

    /// The published digest of `abc` (NIST's example for FIPS 180-4), the empty call, and two
    /// blocks in one call or in two.
    #[test]
    fn published_digest_in_one_call_or_many() {
        let mut block = [0; 64];
        block[..4].copy_from_slice(b"abc\x80");
        block[63] = 24;
        let digest = [
            0xa999_3e36,
            0x4706_816a,
            0xba3e_2571,
            0x7850_c26c,
            0x9cd0_d89d,
        ];
        let mut state = START;
        assert_eq!(work(&mut state, &[]), available());
        assert_eq!(state, START);
        assert_eq!(work(&mut state, &[block]), available());
        assert_eq!(state, if available() { digest } else { START });
        work(&mut state, &[[7; 64]]);
        let mut together = START;
        work(&mut together, &[block, [7; 64]]);
        assert_eq!(together, state);
    }
}
