//! SHA-256 by the processor's own instructions (FIPS 180-4, section 6.2; roadmap 1.7.138).
//!
//! The rounds of `hashlib` are written in Baryon, in the library's `hashlib_rounds` file. Most
//! processors sold since about 2017 can do them several times faster: x86 ones with the SHA
//! extensions (AMD since Zen, Intel since Ice Lake) and arm64 ones with the SHA-2 extension (every
//! Apple one). Baryon has no way to write those instructions, so this module does, and answers
//! `false` on any other processor, where the caller does the rounds itself. Which way was taken
//! never shows in a digest.
//!
//! Both kinds of processor work on four 32-bit words at once, so the 64 rounds of a block are 16
//! groups of four. Each group past the
//! fourth first works out the next four words of the 64 the rounds use, from the last 16.

/// The bytes in a block.
pub(crate) const BLOCK: usize = 64;

/// The constant each round adds: the first 32 bits after the point of the cube roots of the first
/// 64 primes, four to a group.
static CONSTANTS: [[u32; 4]; 16] = [
    [0x428a_2f98, 0x7137_4491, 0xb5c0_fbcf, 0xe9b5_dba5],
    [0x3956_c25b, 0x59f1_11f1, 0x923f_82a4, 0xab1c_5ed5],
    [0xd807_aa98, 0x1283_5b01, 0x2431_85be, 0x550c_7dc3],
    [0x72be_5d74, 0x80de_b1fe, 0x9bdc_06a7, 0xc19b_f174],
    [0xe49b_69c1, 0xefbe_4786, 0x0fc1_9dc6, 0x240c_a1cc],
    [0x2de9_2c6f, 0x4a74_84aa, 0x5cb0_a9dc, 0x76f9_88da],
    [0x983e_5152, 0xa831_c66d, 0xb003_27c8, 0xbf59_7fc7],
    [0xc6e0_0bf3, 0xd5a7_9147, 0x06ca_6351, 0x1429_2967],
    [0x27b7_0a85, 0x2e1b_2138, 0x4d2c_6dfc, 0x5338_0d13],
    [0x650a_7354, 0x766a_0abb, 0x81c2_c92e, 0x9272_2c85],
    [0xa2bf_e8a1, 0xa81a_664b, 0xc24b_8b70, 0xc76c_51a3],
    [0xd192_e819, 0xd699_0624, 0xf40e_3585, 0x106a_a070],
    [0x19a4_c116, 0x1e37_6c08, 0x2748_774c, 0x34b0_bcb5],
    [0x391c_0cb3, 0x4ed8_aa4a, 0x5b9c_ca4f, 0x682e_6ff3],
    [0x748f_82ee, 0x78a5_636f, 0x84c8_7814, 0x8cc7_0208],
    [0x90be_fffa, 0xa450_6ceb, 0xbef9_a3f7, 0xc671_78f2],
];

/// Whether this processor has the instructions, so that [`work`] does something.
///
/// Cost: a read of a number that the first call fills in.
pub(crate) fn available() -> bool {
    #[cfg(target_arch = "x86_64")]
    let found =
        std::arch::is_x86_feature_detected!("sha") && std::arch::is_x86_feature_detected!("sse4.1");
    #[cfg(target_arch = "aarch64")]
    let found = std::arch::is_aarch64_feature_detected!("sha2");
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    let found = false;
    found
}

/// Works `blocks`, one after another, into the eight words `state`. Gives `false`, and leaves
/// `state` as it was, on a processor without the instructions.
///
/// Cost: under a millisecond for each million bytes.
pub(crate) fn work(state: &mut [u32; 8], blocks: &[[u8; BLOCK]]) -> bool {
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

/// The rounds by the SHA extensions of x86.
#[cfg(target_arch = "x86_64")]
mod x86 {
    use super::{BLOCK, CONSTANTS};
    use std::arch::x86_64::{
        __m128i, _mm_add_epi32, _mm_alignr_epi8, _mm_extract_epi32, _mm_set_epi8, _mm_set_epi32,
        _mm_sha256msg1_epu32, _mm_sha256msg2_epu32, _mm_sha256rnds2_epu32, _mm_shuffle_epi8,
        _mm_shuffle_epi32,
    };

    /// Four words in a register, the first in its low bits.
    #[target_feature(enable = "sse4.1")]
    fn register(words: [u32; 4]) -> __m128i {
        let [first, second, third, fourth] = words.map(u32::cast_signed);
        _mm_set_epi32(fourth, third, second, first)
    }

    /// [`work`](super::work) on a processor that has the instructions.
    #[target_feature(enable = "sha,sse4.1,ssse3")]
    #[allow(clippy::many_single_char_names, reason = "the names of FIPS 180-4")]
    pub(super) fn work(state: &mut [u32; 8], blocks: &[[u8; BLOCK]]) {
        // The instructions want the eight words `a` to `h` in this order, `f` and `h` lowest.
        let [a, b, c, d, e, f, g, h] = *state;
        let mut front = register([f, e, b, a]);
        let mut back = register([h, g, d, c]);
        // The bytes of each word turned round, as a block has its big end first.
        let turned = _mm_set_epi8(12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3);
        for block in blocks {
            let (front_before, back_before) = (front, back);
            let mut words = [front; 4];
            for (four, bytes) in words
                .iter_mut()
                .zip(block.as_chunks::<4>().0.chunks_exact(4))
            {
                let mut read = [0; 4];
                for (word, bytes) in read.iter_mut().zip(bytes) {
                    *word = u32::from_le_bytes(*bytes);
                }
                *four = _mm_shuffle_epi8(register(read), turned);
            }
            for (group, constants) in CONSTANTS.iter().enumerate() {
                if group >= 4 {
                    let [first, second, third, fourth] = words;
                    let sum = _mm_sha256msg1_epu32(first, second);
                    let sum = _mm_add_epi32(sum, _mm_alignr_epi8::<4>(fourth, third));
                    words = [second, third, fourth, _mm_sha256msg2_epu32(sum, fourth)];
                }
                let sum = _mm_add_epi32(words[group.min(3)], register(*constants));
                // Two rounds each: from the low two sums, then from the high two.
                back = _mm_sha256rnds2_epu32(back, front, sum);
                front = _mm_sha256rnds2_epu32(front, back, _mm_shuffle_epi32::<0b1110>(sum));
            }
            front = _mm_add_epi32(front, front_before);
            back = _mm_add_epi32(back, back_before);
        }
        *state = [
            _mm_extract_epi32::<3>(front),
            _mm_extract_epi32::<2>(front),
            _mm_extract_epi32::<3>(back),
            _mm_extract_epi32::<2>(back),
            _mm_extract_epi32::<1>(front),
            _mm_extract_epi32::<0>(front),
            _mm_extract_epi32::<1>(back),
            _mm_extract_epi32::<0>(back),
        ]
        .map(i32::cast_unsigned);
    }
}

/// The rounds by the SHA-2 extension of arm64.
#[cfg(target_arch = "aarch64")]
mod arm {
    use super::{BLOCK, CONSTANTS};
    use std::arch::aarch64::{
        uint32x4_t, vaddq_u32, vdupq_n_u32, vgetq_lane_u32, vsetq_lane_u32, vsha256h2q_u32,
        vsha256hq_u32, vsha256su0q_u32, vsha256su1q_u32,
    };

    /// Four words in a register, the first in its low bits.
    #[target_feature(enable = "neon")]
    fn register(words: [u32; 4]) -> uint32x4_t {
        let all = vdupq_n_u32(words[0]);
        let all = vsetq_lane_u32::<1>(words[1], all);
        let all = vsetq_lane_u32::<2>(words[2], all);
        vsetq_lane_u32::<3>(words[3], all)
    }

    /// The four words in a register.
    #[target_feature(enable = "neon")]
    fn words(register: uint32x4_t) -> [u32; 4] {
        [
            vgetq_lane_u32::<0>(register),
            vgetq_lane_u32::<1>(register),
            vgetq_lane_u32::<2>(register),
            vgetq_lane_u32::<3>(register),
        ]
    }

    /// [`work`](super::work) on a processor that has the instructions.
    #[target_feature(enable = "neon,sha2")]
    pub(super) fn work(state: &mut [u32; 8], blocks: &[[u8; BLOCK]]) {
        let (halves, _) = state.as_chunks_mut();
        let [first, last] = halves else { return };
        let mut front = register(*first);
        let mut back = register(*last);
        for block in blocks {
            let (front_before, back_before) = (front, back);
            let mut schedule = [front; 4];
            for (four, bytes) in schedule
                .iter_mut()
                .zip(block.as_chunks::<4>().0.chunks_exact(4))
            {
                let mut read = [0; 4];
                for (word, bytes) in read.iter_mut().zip(bytes) {
                    *word = u32::from_be_bytes(*bytes);
                }
                *four = register(read);
            }
            for (group, constants) in CONSTANTS.iter().enumerate() {
                if group >= 4 {
                    let [first, second, third, fourth] = schedule;
                    let sum = vsha256su0q_u32(first, second);
                    schedule = [second, third, fourth, vsha256su1q_u32(sum, third, fourth)];
                }
                let sum = vaddq_u32(schedule[group.min(3)], register(*constants));
                let front_now = front;
                front = vsha256hq_u32(front, back, sum);
                back = vsha256h2q_u32(back, front_now, sum);
            }
            front = vaddq_u32(front, front_before);
            back = vaddq_u32(back, back_before);
        }
        *first = words(front);
        *last = words(back);
    }
}

#[cfg(test)]
mod tests {
    use super::{BLOCK, available, work};

    /// SHA-256's first eight words (FIPS 180-4, section 5.3.3).
    const START: [u32; 8] = [
        0x6a09_e667,
        0xbb67_ae85,
        0x3c6e_f372,
        0xa54f_f53a,
        0x510e_527f,
        0x9b05_688c,
        0x1f83_d9ab,
        0x5be0_cd19,
    ];

    /// `text` with the byte 128, zeros and its length in bits after it, in whole blocks.
    fn padded(text: &[u8]) -> Vec<[u8; BLOCK]> {
        let mut bytes = text.to_vec();
        bytes.push(128);
        while bytes.len() % BLOCK != BLOCK - 8 {
            bytes.push(0);
        }
        bytes.extend((text.len() as u64 * 8).to_be_bytes());
        bytes.as_chunks().0.to_vec()
    }

    /// The published digests of texts of one and of two blocks (NIST's examples for FIPS 180-4).
    #[test]
    fn published_digests() {
        let two = b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq";
        for (text, digest) in [
            (
                &b"abc"[..],
                [
                    0xba78_16bf,
                    0x8f01_cfea,
                    0x4141_40de,
                    0x5dae_2223,
                    0xb003_61a3,
                    0x9617_7a9c,
                    0xb410_ff61,
                    0xf200_15ad,
                ],
            ),
            (
                &two[..],
                [
                    0x248d_6a61,
                    0xd206_38b8,
                    0xe5c0_2693,
                    0x0c3e_6039,
                    0xa33c_e459,
                    0x64ff_2167,
                    0xf6ec_edd4,
                    0x19db_06c1,
                ],
            ),
        ] {
            let mut state = START;
            assert_eq!(work(&mut state, &padded(text)), available());
            assert_eq!(state, if available() { digest } else { START });
        }
    }

    /// Blocks worked in one call and one by one give the same words, and no block changes none.
    #[test]
    fn one_call_or_many() {
        let blocks = padded(&[7; 300]);
        let (mut together, mut apart) = (START, START);
        work(&mut together, &blocks);
        for block in &blocks {
            work(&mut apart, std::slice::from_ref(block));
            work(&mut apart, &[]);
        }
        assert_eq!(together, apart);
    }
}
