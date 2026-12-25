//! Sums of integers of 8 and 16 bits, which are added a block at a time (roadmap 3.13.54): each
//! is compared with the sum of the same numbers as `int`s.

use super::examples::prints;
use std::io;

/// The largest and smallest numbers of each type, so that a block holds the largest sum it can, at
/// the lengths where a row starts to be cut into blocks and where a block ends; views with steps,
/// and rows of a matrix.
const PROGRAM: &str = "\
def check(numbers: Array[i64, 1]):
    signed = numbers - 32768
    a = signed.astype(i16)
    b = numbers.astype(u16)
    c = (numbers // 256 - 128).astype(i8)
    d = (numbers // 256).astype(u8)
    assert a.sum() == signed.sum() and b.sum() == u64(numbers.sum())
    assert c.sum() == (numbers // 256 - 128).sum() and d.sum() == u64((numbers // 256).sum())
    assert a[::3].sum() == signed[::3].sum() and b[1:].sum() == u64(numbers[1:].sum())
    assert a.mean() == f64(signed.sum()) / f64(len(numbers))


def main():
    for length in [1, 7, 63, 64, 65, 200, 32767, 32768, 32769, 65536, 100000]:
        check(Array.zeros(length, dtype=i64))
        check(Array.zeros(length, dtype=i64) + 65535)
        check(Array([i * 7919 % 65536 for i in range(length)]))
    grid = Array([[i * 100 + j for j in range(90)] for i in range(300)])
    short = grid.astype(i16)
    assert short.sum() == grid.sum() and short[:, 3:80].sum() == grid[:, 3:80].sum()
    assert short.T.sum() == grid.sum() and short[:0].sum() == 0 and short[:, :0].sum() == 0
    print(short.sum(), Array.zeros(0, dtype=u8).sum())
";

/// A debug build stops at an overflow, so it shows that no block has one.
#[test]
fn short_integers_add_up_as_ints_do() -> io::Result<()> {
    prints("short-sums", PROGRAM, "404851500 0\n")
}
