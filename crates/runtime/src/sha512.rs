//! SHA-512 (FIPS 180-4, section 6.4; roadmap 1.7.146), for bytes that lie side by side.
//!
//! The library's `hashlib_rounds` file has the same rounds in Baryon, where a sum of two `u64`s
//! past their range is an error in a debug build, so each of the dozen sums of a round takes five
//! steps. Here it takes one.

/// The bytes in a block.
pub(crate) const BLOCK: usize = 128;

/// How many rounds a block takes.
const ROUNDS: usize = 80;

/// Works `blocks`, one after another, into the eight words `state`, each round adding one of
/// `constants`.
///
/// Cost: about two milliseconds for each million bytes.
pub(crate) fn work(state: &mut [u64; 8], constants: &[u64; ROUNDS], blocks: &[[u8; BLOCK]]) {
    #[cfg(target_arch = "x86_64")]
    if std::arch::is_x86_feature_detected!("bmi1") && std::arch::is_x86_feature_detected!("bmi2") {
        #[allow(
            unsafe_code,
            reason = "calls code for processor features it checked for"
        )]
        // SAFETY: the processor has both features the function needs.
        unsafe {
            work_turned(state, constants, blocks);
        }
        return;
    }
    work_plain(state, constants, blocks);
}

/// [`work_plain`], compiled for BMI2, whose rotations leave the number they turn as it was, and
/// for BMI1, which chooses bits in one step.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "bmi1,bmi2")]
fn work_turned(state: &mut [u64; 8], constants: &[u64; ROUNDS], blocks: &[[u8; BLOCK]]) {
    work_plain(state, constants, blocks);
}

/// [`work`] on any processor.
#[inline(always)]
#[allow(
    clippy::inline_always,
    reason = "compiled again inside `work_turned` for its processor"
)]
#[allow(clippy::many_single_char_names, reason = "the names of FIPS 180-4")]
fn work_plain(state: &mut [u64; 8], constants: &[u64; ROUNDS], blocks: &[[u8; BLOCK]]) {
    for block in blocks {
        let words = schedule(constants, block);
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *state;
        // After eight rounds each of the eight words has its own name again, so none is moved.
        for eight in words.as_chunks::<8>().0 {
            round([a, b, c, e, f, g], &mut d, &mut h, eight[0]);
            round([h, a, b, d, e, f], &mut c, &mut g, eight[1]);
            round([g, h, a, c, d, e], &mut b, &mut f, eight[2]);
            round([f, g, h, b, c, d], &mut a, &mut e, eight[3]);
            round([e, f, g, a, b, c], &mut h, &mut d, eight[4]);
            round([d, e, f, h, a, b], &mut g, &mut c, eight[5]);
            round([c, d, e, g, h, a], &mut f, &mut b, eight[6]);
            round([b, c, d, f, g, h], &mut e, &mut a, eight[7]);
        }
        for (word, now) in state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
            *word = word.wrapping_add(now);
        }
    }
}

/// The sum of the word of `block` and the constant that each round adds.
#[inline(always)]
#[allow(clippy::inline_always, reason = "as `work_plain`")]
fn schedule(constants: &[u64; ROUNDS], block: &[u8; BLOCK]) -> [u64; ROUNDS] {
    let mut words = [0; ROUNDS];
    for (word, bytes) in words.iter_mut().zip(block.as_chunks::<8>().0) {
        *word = u64::from_be_bytes(*bytes);
    }
    for round in 16..ROUNDS {
        let (early, late) = (words[round - 15], words[round - 2]);
        words[round] = words[round - 16]
            .wrapping_add(early.rotate_right(1) ^ early.rotate_right(8) ^ (early >> 7))
            .wrapping_add(words[round - 7])
            .wrapping_add(late.rotate_right(19) ^ late.rotate_right(61) ^ (late >> 6));
    }
    for (word, constant) in words.iter_mut().zip(constants) {
        *word = word.wrapping_add(*constant);
    }
    words
}

/// One round: `added` is the round's word and constant, and the words that change are the fourth,
/// `d`, and the eighth, `h`, which is the first of the next round.
#[inline(always)]
#[allow(clippy::inline_always, reason = "as `work_plain`")]
#[allow(clippy::many_single_char_names, reason = "the names of FIPS 180-4")]
fn round([a, b, c, e, f, g]: [u64; 6], d: &mut u64, h: &mut u64, added: u64) {
    let turned = e.rotate_right(14) ^ e.rotate_right(18) ^ e.rotate_right(41);
    // The two halves of the choice share no bit, so each can be added apart.
    let first = h
        .wrapping_add(added)
        .wrapping_add(!e & g)
        .wrapping_add(e & f)
        .wrapping_add(turned);
    let turned = a.rotate_right(28) ^ a.rotate_right(34) ^ a.rotate_right(39);
    *d = d.wrapping_add(first);
    *h = first
        .wrapping_add(b & c)
        .wrapping_add(a & (b ^ c))
        .wrapping_add(turned);
}

#[cfg(test)]
mod tests {
    use super::{BLOCK, ROUNDS, work, work_plain};

    /// Blocks worked in one call, one by one, and without the processor's extra instructions give
    /// the same words. The digests are checked in `crates/driver/tests/build/hashlib.rs`.
    #[test]
    fn every_way_gives_the_same_words() {
        let mut constants = [0; ROUNDS];
        for (constant, at) in constants.iter_mut().zip(1_u64..) {
            *constant = at.wrapping_mul(0x9e37_79b9_7f4a_7c15);
        }
        let blocks = [[1; BLOCK], [200; BLOCK], [7; BLOCK]];
        let (mut together, mut apart, mut plain) = ([1; 8], [1; 8], [1; 8]);
        work(&mut together, &constants, &blocks);
        for block in &blocks {
            work(&mut apart, &constants, std::slice::from_ref(block));
        }
        work_plain(&mut plain, &constants, &blocks);
        assert_eq!(together, apart);
        assert_eq!(together, plain);
        assert_ne!(together, [1; 8]);
    }
}
