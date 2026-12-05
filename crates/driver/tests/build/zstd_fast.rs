//! The fast paths of `compression.zstd`'s decoder (roadmap 3.27.14), built and run: four
//! Huffman-coded literal streams decoded in lockstep and bits read through a window of 7
//! bytes give back what was compressed, for every split of the literals among the four
//! streams and for frames large enough to hold many blocks.

use super::{baryon_build, package};
use std::process::Command;

/// A program compresses a stream of numbers and text at levels 1, 3 and 19 and decompresses
/// it, at every length from 1,020 to 1,060 bytes, where the literals first go into four
/// streams of unequal length, and at 300,000 bytes, which takes several blocks. Every frame,
/// whose checksum `decompress` checks, gives the bytes back.
#[test]
fn fast_paths_give_the_bytes_back() {
    let program = "\
from compression import zstd


def same(a: Array[u8, 1], b: Array[u8, 1]) -> bool:
    if len(a) != len(b):
        return False
    for i in range(len(a)):
        if a[i] != b[i]:
            return False
    return True


def main() -> Raises[None, OSError | ValueError]:
    data = Array.zeros(300000, u8)
    state = 12345
    for i in range(len(data)):
        state = (state * 1103515245 + 12345) & 0x7FFFFFFF
        if (state >> 16) % 4 == 0:
            data[i] = u8((state >> 8) & 255)
        else:
            data[i] = u8(97 + (i // 7) % 5)
    for level in [1, 3, 19]:
        short = True
        for size in range(1020, 1061):
            part = data[0:size].copy()
            if not same(zstd.decompress(zstd.compress(part, level)), part):
                short = False
        print(level, short, same(zstd.decompress(zstd.compress(data, level)), data))
";
    let directory = package("zstd_fast", &[("main.byn", program)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{output:?}");
    let run = Command::new(&executable)
        .current_dir(&directory)
        .output()
        .unwrap();
    assert!(run.status.success(), "{run:?}");
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        "1 True True\n3 True True\n19 True True\n"
    );
}
