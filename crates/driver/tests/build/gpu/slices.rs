//! Slices of device arrays: views of memory on the GPU, copied and read without passing the rest
//! of the array through the host.

use super::prints;
use std::io;

/// A slice of a device array is copied to the host, copied on the device, written with
/// `gpu.copy_into`, passed to a function whose loop reads it, and measured, with ranges, steps
/// forwards and backwards, single indices, a new axis and no elements.
#[test]
fn slices_of_device_arrays_match_the_host() -> io::Result<()> {
    prints(
        "gpu-slices",
        r"import gpu
from gpu import DeviceArray, DeviceError


def total(d: DeviceArray[f64, 2]) -> Raises[f64, DeviceError]:
    s = 0.0
    for i in prange(d.shape[0]):
        for j in range(d.shape[1]):
            s += d[i, j]
    return s


def main() -> Raises[None, DeviceError]:
    host = Array.zeros((4, 5))
    for i in range(4):
        for j in range(5):
            host[i, j] = 10.0 * i + j
    d = gpu.to_device(host)
    print(d[1:3, ::2].to_host())
    print(d[:, 3].to_host(), d[2, ::-1].to_host())
    part = d[1:, 1:3].copy()
    print(part.shape, len(d[:, 1:]), d[::2, 0].size)
    gpu.copy_into(d[0, :], Array([9.0, 8.0, 7.0, 6.0, 5.0]))
    gpu.copy_into(d[1:, 0], part[:, 1])
    print(d.to_host())
    print(total(d[1:, ::2]), total(d[2:2, :]), gpu.zeros_like(d[1:, 2]).to_host())
    print(d[None, 0, :].to_host().shape, d[2:2, :].to_host().shape)
",
        "\
[[10. 12. 14.]
 [20. 22. 24.]]
[ 3. 13. 23. 33.] [24. 23. 22. 21. 20.]
(3, 2) 4 2
[[ 9.  8.  7.  6.  5.]
 [12. 11. 12. 13. 14.]
 [22. 21. 22. 23. 24.]
 [32. 31. 32. 33. 34.]]
204.0 0.0 [0. 0. 0.]
(1, 5) (0, 5)
",
    )
}
