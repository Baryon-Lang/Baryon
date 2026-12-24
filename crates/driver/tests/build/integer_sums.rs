//! Sums of integers narrower than 64 bits, which add in 64 bits as `NumPy`'s do (decision 0122).

use super::examples::prints;
use std::io;

/// Sums, products, running sums and running products of `u8`, `u16`, `i16` and `i32` images, whole,
/// along axes, of slices, of chosen elements and of expressions, print what `NumPy` 2.5.5 prints.
/// Added in the element type every one of them would wrap.
#[test]
fn sums_of_narrow_integers_are_numpys() -> io::Result<()> {
    prints(
        "integer-sums",
        include_str!("../fixtures/integer_sums/sums.byn"),
        include_str!("../fixtures/integer_sums/sums.txt"),
    )
}

/// The built-in `sum` of a list, an array and a generator of narrow integers adds in 64 bits too, as
/// Python's `int`s never wrap, and from a float start gives a float.
#[test]
fn the_built_in_sum_adds_narrow_integers_in_64_bits() -> io::Result<()> {
    let program = "\
def main():
    counts = Array([60000, 60001, 60002]).astype(u16)
    listed = [count for count in counts]
    print(sum(counts), sum(listed), sum(count for count in counts), sum(counts, 0.5))
    signed = Array([-30000, -30001, -30002]).astype(i16)
    print(sum(signed), sum([value for value in signed]))
";
    let expected = "180003 180003 180003 180003.5\n-90003 -90003\n";
    prints("integer-sums-built-in", program, expected)
}

/// The sum of an array of narrow integers with missing values adds in 64 bits, as pandas 3.1.2's
/// `Int8`, `UInt16` and `Int32` columns do, and is 0 when every element is missing.
#[test]
fn sums_of_optional_narrow_integers_are_pandas() -> io::Result<()> {
    let program = "\
def main():
    counts: Array[u16 | None, 1] = Array([u16(60000), None, u16(60000)])
    small: Array[i8 | None, 1] = Array([i8(100), None, i8(100)])
    wide: Array[i32 | None, 1] = Array([i32(2147483647), i32(5), None])
    none: Array[u8 | None, 1] = Array([None, None])
    unsigned: u64 = counts.sum()
    signed: int = small.sum()
    print(unsigned, signed, wide.sum(), none.sum())
";
    prints(
        "integer-sums-optional",
        program,
        "120000 200 2147483652 0\n",
    )
}
