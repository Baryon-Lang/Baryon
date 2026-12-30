//! Structs that go into a loop on a GPU whole, when it needs only some of their fields.

use super::prints;
use std::io;

/// A loop, and a function it calls, use the device array and the numbers of a struct that holds a
/// text, a list and a struct of its own too (issue #3398). The other fields are as they were.
#[test]
fn fields_a_loop_leaves_alone_may_be_of_any_type() -> io::Result<()> {
    prints(
        "gpu-struct-fields",
        r#"import gpu
from gpu import DeviceArray, DeviceError


class Held(Struct):
    name: str
    data: DeviceArray[f64, 1]
    notes: list[str]
    scale: f64


class Pair(Struct):
    title: str | None
    held: Held


def step(held: Held, i: int) -> f64:
    return held.scale * f64(i)


def main() -> Raises[None, DeviceError]:
    held = Held("a", gpu.zeros(5), ["x", "y"], 0.5)
    for i in prange(5):
        held.data[i] = f64(i)
    out = gpu.zeros(5)
    for i in prange(5):
        out[i] = step(held, i)
    print(held.data.to_host(), out.to_host(), held.name)
    pair = Pair(None, held)
    total = 0.0
    for i in prange(5):
        total += pair.held.data[i] * pair.held.scale
    print(total, pair.held.name, pair.held.notes)
"#,
        "\
[0. 1. 2. 3. 4.] [0.  0.5 1.  1.5 2. ] a
5.0 a ['x', 'y']
",
    )
}
