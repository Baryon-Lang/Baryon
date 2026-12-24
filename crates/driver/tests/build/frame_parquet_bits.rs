//! `to_parquet` and `read_parquet` move a column's numbers as bytes (roadmap 1.14.6), built
//! and run: every bit of a float comes back, a NaN's sign and payload and a zero's sign
//! included.

use super::{baryon_build, package};
use std::process::Command;

/// Three `f64` and three `f32` made from their bytes: a NaN with a payload, a NaN below zero
/// and a zero below zero. Each goes into a column that may hold `None` and one that may not,
/// is written and read back, and its bytes are compared with those it was made from.
const PROGRAM: &str = "\
class Row(Struct):
    gaps: f64 | None
    wide: f64
    holes: f32 | None
    narrow: f32


def main() -> Raises[None, OSError | ValueError]:
    eight = Array.zeros(24, dtype=u8)
    eight[0] = u8(1)
    eight[6] = u8(248)
    eight[7] = u8(127)
    eight[14] = u8(248)
    eight[15] = u8(255)
    eight[23] = u8(128)
    four = Array.zeros(12, dtype=u8)
    four[0] = u8(1)
    four[2] = u8(192)
    four[3] = u8(127)
    four[6] = u8(192)
    four[7] = u8(255)
    four[11] = u8(128)
    wide = Array.frombuffer(eight, f64)
    narrow = Array.frombuffer(four, f32)
    made = DataFrame(
        {\"gaps\": wide.copy(), \"wide\": wide, \"holes\": narrow.copy(), \"narrow\": narrow}
    )
    made.to_parquet(\"bits.parquet\")
    back: DataFrame[Row] = DataFrame.read_parquet(\"bits.parquet\")
    gaps = Array([0.0 if value is None else value for value in back[\"gaps\"]]).tobytes()
    holes = Array([f32(0.0) if value is None else value for value in back[\"holes\"]]).tobytes()
    print((back[\"wide\"].tobytes() == eight).all(), (gaps == eight).all())
    print((back[\"narrow\"].tobytes() == four).all(), (holes == four).all())
";

/// The bytes read back are the bytes written, in all four columns.
#[test]
fn every_bit_of_a_float_comes_back() {
    let directory = package("frame_parquet_bits", &[("main.byn", PROGRAM)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{output:?}");
    let ran = Command::new(&executable)
        .current_dir(&*directory)
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&ran.stderr), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "True True\nTrue True\n"
    );
}
