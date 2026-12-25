//! The fewest decimal digits that read back as a float, in a few multiplications of whole numbers.
//!
//! This is the method of Raffaele Giulietti's paper "The Schubfach way to render doubles" (2020). A
//! float `whole * 2^power` is what every number between the midpoints to its two neighbours reads
//! back as. The method picks the power of ten `10^k` that is just small enough for that interval to
//! hold a multiple of it, whatever the float. Of the multiples of `10^(k + 1)` at most one lies in
//! the interval, and it then has the fewest digits. If none does, the nearer of the two multiples
//! of `10^k` around the float is the answer, the even one at a tie, as in Python's `repr`.
//!
//! So only the float and the interval's two ends are needed in units of `10^k`, each times four
//! with its last bit set when something was cut off, which is enough for every comparison to be
//! exact. Each takes one product with the 128 leading bits of a power of ten, from the table
//! [`POWERS`], which the compiler works out.

/// A finite float other than zero, without its sign.
#[derive(Clone, Copy)]
pub(crate) struct Parts {
    /// The significand as a whole number, below `2^53`.
    pub(crate) whole: u64,
    /// The float is `whole * 2^power`.
    pub(crate) power: i32,
    /// Whether the float below lies only half as far away as the one above: at a power of two,
    /// but for the smallest.
    pub(crate) uneven: bool,
}

/// A decimal number, `digits * 10^exponent`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Decimal {
    /// The digits as a whole number, at most seventeen of them, the last one not zero.
    pub(crate) digits: u64,
    /// The power of ten the last digit stands for.
    pub(crate) exponent: i32,
}

impl Decimal {
    /// The power of ten the first digit stands for: 2 for `123.4`.
    pub(crate) fn first_exponent(self) -> i32 {
        let after = self.digits.checked_ilog10().unwrap_or(0);
        self.exponent + i32::try_from(after).unwrap_or(0)
    }
}

/// The smallest power of ten in [`POWERS`]: that of the largest `f64`.
const LOWEST: i32 = -292;

/// How many powers of ten [`POWERS`] holds: up to `10^324`, that of the smallest `f64`.
const COUNT: usize = 617;

/// The 128 leading bits of `10^LOWEST` and each power of ten after it, rounded up.
static POWERS: [u128; COUNT] = powers();

/// How many 64-bit words the whole numbers have that [`powers`] works with: enough for `10^324`,
/// and for `2^2496 / 10^292` to keep far more bits than the table needs.
const WORDS: usize = 40;

/// Works out [`POWERS`]: the powers from 1 on by multiplying by ten, and those below it by dividing
/// a large power of two by ten again and again.
const fn powers() -> [u128; COUNT] {
    let ones = LOWEST.unsigned_abs() as usize;
    let mut table = [0; COUNT];
    let mut words = [0_u64; WORDS];
    words[0] = 1;
    let mut at = ones;
    while at < COUNT {
        table[at] = leading(&words);
        let mut carry = 0;
        let mut word = 0;
        while word < WORDS {
            let product = words[word] as u128 * 10 + carry;
            words[word] = low(product);
            carry = product >> 64;
            word += 1;
        }
        at += 1;
    }
    words = [0; WORDS];
    words[WORDS - 1] = 1;
    at = ones;
    while at > 0 {
        at -= 1;
        let mut rest = 0;
        let mut word = WORDS;
        while word > 0 {
            word -= 1;
            let value = (rest << 64) | words[word] as u128;
            words[word] = low(value / 10);
            rest = value % 10;
        }
        table[at] = leading(&words);
    }
    table
}

/// The 128 leading bits of the whole number whose words are `words`, the lowest first, one more in
/// the last place when a bit below them is set.
const fn leading(words: &[u64; WORDS]) -> u128 {
    let mut top = WORDS - 1;
    while words[top] == 0 {
        top -= 1;
    }
    let shift = words[top].leading_zeros();
    // The words from `top` down, zeros below the last one, moved up until the first bit is set.
    let mut bits = 0;
    let mut below = false;
    let mut place = 0;
    while place <= top {
        let word = words[top - place];
        match place {
            0 => bits = (word as u128) << (64 + shift),
            1 => bits |= (word as u128) << shift,
            2 => {
                let word = (word as u128) << shift;
                bits |= word >> 64;
                below = low(word) != 0;
            }
            _ => below |= word != 0,
        }
        place += 1;
    }
    if below { bits + 1 } else { bits }
}

/// The low 64 bits of `value`.
#[allow(
    clippy::cast_possible_truncation,
    reason = "the bits above are the ones to leave out"
)]
const fn low(value: u128) -> u64 {
    value as u64
}

/// The 64 bits of `power * value` above its lowest 128, the last bit set when more than one of
/// the bits below was cut off. One bit there can come from `power` having been rounded up.
fn product(power: u128, value: u64) -> u64 {
    let value = u128::from(value);
    let sum = (power >> 64) * value + ((u128::from(low(power)) * value) >> 64);
    low(sum >> 64) | u64::from(low(sum) > 1)
}

/// The number of the fewest digits that reads back as the float `parts`, the nearest to it of
/// those, and of two equally near the one whose last digit is even.
pub(crate) fn fewest(parts: Parts) -> Decimal {
    let Parts {
        whole,
        power,
        uneven,
    } = parts;
    if whole == 0 {
        return Decimal {
            digits: 0,
            exponent: 0,
        };
    }
    let held = whole >> power.unsigned_abs().min(63);
    if (-52..=0).contains(&power) && held << power.unsigned_abs() == whole {
        // A whole number below 2^53, where floats lie at most 1 apart: its own digits.
        return without_zeros(held, 0);
    }
    // The largest `k` for which `10^k` is at most the width of the interval, `2^power` or three
    // quarters of it: `log10(2)` is 1262611 / 2^22 and `log10(4/3)` 524031 / 2^22, near enough for
    // every power a float has.
    let k = (power * 1_262_611 - if uneven { 524_031 } else { 0 }) >> 22;
    // The place of the first bit of `10^-k`, from `log2(10)` as 1741647 / 2^19.
    let shift = power + ((-k * 1_741_647) >> 19) + 1;
    let ten = POWERS[(-k - LOWEST).unsigned_abs() as usize];
    // The float and the midpoints to its neighbours, four times each, in units of `10^k`.
    let value = product(ten, (4 * whole) << shift);
    let lower = product(ten, (4 * whole - 2 + u64::from(uneven)) << shift);
    let upper = product(ten, (4 * whole + 2) << shift);
    // A midpoint reads back as the neighbour with the even significand.
    let odd = whole & 1;
    let (lower, upper) = (lower + odd, upper - odd);
    let below = value / 4;
    let tens = below / 10;
    let (under, over) = (lower <= 40 * tens, 40 * tens + 40 <= upper);
    if tens > 0 && under != over {
        return without_zeros(tens + u64::from(over), k + 1);
    }
    let (under, over) = (lower <= 4 * below, 4 * below + 4 <= upper);
    // Past the middle of the two, or on it and `below` odd: written as one comparison, since a
    // branch on it would go the wrong way half the time.
    let nearer = value + (below & 1) > 4 * below + 2;
    let up = if under == over { nearer } else { over };
    without_zeros(below + u64::from(up), k)
}

/// `digits * 10^exponent`, not zero, with the zeros at the end of `digits` counted in the exponent
/// instead.
fn without_zeros(mut digits: u64, mut exponent: i32) -> Decimal {
    for (ten, zeros) in [(100_000_000, 8), (10_000, 4), (100, 2), (10, 1)] {
        while digits.is_multiple_of(ten) {
            digits /= ten;
            exponent += zeros;
        }
    }
    Decimal { digits, exponent }
}

/// The digits of a whole number as text, on the stack.
pub(crate) struct Digits {
    /// The digits, at the end.
    bytes: [u8; 20],
    /// Where the first one is.
    start: usize,
}

impl Digits {
    /// The digits of `value`, `0` for zero.
    pub(crate) fn of(value: u64) -> Self {
        let mut bytes = [b'0'; 20];
        let mut start = bytes.len();
        let mut rest = value;
        while rest >= 100 {
            start -= 2;
            bytes[start..start + 2].copy_from_slice(&PAIRS[(rest % 100) as usize]);
            rest /= 100;
        }
        let first = PAIRS[(rest % 100) as usize];
        start -= 2;
        bytes[start..start + 2].copy_from_slice(&first);
        // The first pair of an odd number of digits starts with a zero.
        start += usize::from(rest < 10);
        Self { bytes, start }
    }

    /// The digits as text.
    pub(crate) fn text(&self) -> &str {
        std::str::from_utf8(&self.bytes[self.start..]).unwrap_or("")
    }
}

/// The two digits of each number below 100.
static PAIRS: [[u8; 2]; 100] = pairs();

/// Works out [`PAIRS`].
const fn pairs() -> [[u8; 2]; 100] {
    let mut table = [[b'0'; 2]; 100];
    let mut value: u8 = 0;
    while value < 100 {
        table[value as usize] = [b'0' + value / 10, b'0' + value % 10];
        value += 1;
    }
    table
}

#[cfg(test)]
mod tests {
    use super::{COUNT, Decimal, Digits, LOWEST, POWERS, Parts, fewest};

    /// `10^exponent` as [`POWERS`] holds it.
    fn power(exponent: i32) -> u128 {
        POWERS[usize::try_from(exponent - LOWEST).unwrap()]
    }

    #[test]
    fn the_powers_of_ten_are_their_leading_bits_rounded_up() {
        assert_eq!(power(0), 1 << 127);
        assert_eq!(power(1), 10 << 124);
        // The largest power of ten with no more than 128 bits, and so exact.
        assert_eq!(power(38), 10_u128.pow(38) << 1);
        // A tenth is 0.000110011... in binary.
        assert_eq!(power(-1), 0xcccc_cccc_cccc_cccc_cccc_cccc_cccc_cccd);
        // Each times ten is the next, but for the bits that rounding took.
        for pair in POWERS.windows(2) {
            let (this, next) = ((pair[0] >> 64) + 1, pair[1] >> 64);
            let ten = (this * 10) >> if (this * 10) >> 67 == 0 { 3 } else { 4 };
            assert!(next.abs_diff(ten) <= 2, "{this:#x} {next:#x}");
        }
        assert_eq!(COUNT, usize::try_from(324 - LOWEST).unwrap() + 1);
    }

    #[test]
    fn a_float_below_a_power_of_two_is_nearer_than_the_one_above() {
        // 2^-44, whose interval reaches down only half as far as up.
        let parts = Parts {
            whole: 1 << 52,
            power: -96,
            uneven: true,
        };
        let expected = format!("{:e}", 2.0_f64.powi(-44));
        let found = fewest(parts);
        let (mantissa, exponent) = expected.split_once('e').unwrap();
        assert_eq!(found.digits.to_string(), mantissa.replace('.', ""));
        assert_eq!(found.first_exponent().to_string(), exponent);
    }

    #[test]
    fn whole_numbers_keep_their_own_digits() {
        let largest = Parts {
            whole: (1 << 53) - 1,
            power: 0,
            uneven: false,
        };
        assert_eq!(fewest(largest).digits, 9_007_199_254_740_991);
        let thousand = Parts {
            whole: 1000 << 43,
            power: -43,
            uneven: false,
        };
        let expected = Decimal {
            digits: 1,
            exponent: 3,
        };
        assert_eq!(fewest(thousand), expected);
        assert_eq!(expected.first_exponent(), 3);
    }

    #[test]
    fn digits_are_the_number_as_text() {
        for value in [
            0,
            7,
            10,
            99,
            100,
            101,
            98_765,
            17_976_931_348_623_157,
            u64::MAX,
        ] {
            assert_eq!(Digits::of(value).text(), value.to_string());
        }
    }
}
