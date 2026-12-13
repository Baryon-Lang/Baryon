//! Lowering of `Array.frombuffer` and `a.tobytes()` (decision 0036 as amended, roadmap 1.14.6):
//! each is a call with no error edge into a local of its own.

use crate::lower;

/// `Array.frombuffer` borrows the bytes and passes the count, the offset and the stride, -1, 0
/// and 0 where left out, then whether the bytes are big-endian as a constant; `tobytes` borrows
/// the array.
#[test]
fn bytes_and_numbers_are_calls_that_cannot_fail() {
    let program = "\
        def swap(data: Array[u8, 1]) -> Array[u8, 1]:\n\
        \x20   field = Array.frombuffer(data, f32, offset=64, stride=12, byteorder=\">\")\n\
        \x20   return field.tobytes()\n";
    assert_eq!(
        lower(program, "swap"),
        "\
fn(_1: Array[u8, 1]) -> Array[u8, 1] {
    let _0: Array[u8, 1]; // return
    let _1: Array[u8, 1]; // parameter data
    let _2: Array[f32, 1]; // field
    let _3: Array[f32, 1];
    let _4: Array[f32, 1];
    let _5: Array[u8, 1];

    bb0: {
        _4 = call Array.frombuffer(_1, owned -1_i64, owned 64_i64, owned 12_i64, owned True) -> [return: bb1];
    }

    bb1: {
        _3 = move _4;
        drop(_2);
        _2 = move _3;
        _5 = call Array.tobytes(_2) -> [return: bb2];
    }

    bb2: {
        _0 = move _5;
        drop(_2);
        return;
    }
}
"
    );
}
