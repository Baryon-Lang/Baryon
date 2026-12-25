//! Complex numbers in device arrays and in the loops over them.

use super::prints;
use std::io;

/// `+`, `-`, `*`, `/`, `==`, `!=` and negation of complex numbers give the host's bits, for
/// pairs of like size, pairs hundreds of powers of two apart, zeros of both signs, infinities
/// and NaN in either part.
#[test]
fn complex_arithmetic_matches_the_host() -> io::Result<()> {
    let compare = r"
def same_PART(a: PART, b: PART) -> bool:
    if a != a or b != b:
        return a != a and b != b
    return a == b and math.copysign(PART(1.0), a) == math.copysign(PART(1.0), b)


def same_KIND(a: KIND, b: KIND) -> bool:
    return same_PART(a.real, b.real) and same_PART(a.imag, b.imag)


def compare_KIND(values: Array[KIND, 1]) -> Raises[None, DeviceError]:
    n = len(values)
    on_device = gpu.to_device(values)
    results: gpu.DeviceArray[KIND, 2] = gpu.zeros((n * n, 5))
    equal: gpu.DeviceArray[bool, 2] = gpu.zeros((n * n, 2))
    for i in prange(n * n):
        a = on_device[i // n]
        b = on_device[i % n]
        results[i, 0] = a + b
        results[i, 1] = a - b
        results[i, 2] = a * b
        results[i, 3] = a / b
        results[i, 4] = -a
        equal[i, 0] = a == b
        equal[i, 1] = a != b
    host = results.to_host()
    flags = equal.to_host()
    wrong = 0
    for i in range(n * n):
        a = values[i // n]
        b = values[i % n]
        right = (
            same_KIND(host[i, 0], a + b)
            and same_KIND(host[i, 1], a - b)
            and same_KIND(host[i, 2], a * b)
            and same_KIND(host[i, 3], a / b)
            and same_KIND(host[i, 4], -a)
            and flags[i, 0] == (a == b)
            and flags[i, 1] == (a != b)
        )
        if not right:
            wrong += 1
    print(n * n, wrong)
";
    let main = r"def main() -> Raises[None, DeviceError]:
    parts: Array[f64, 1] = Array([0.0, -0.0, 1.0, -0.3, 7.0, 1e30, -3e-30, math.inf, -math.inf,
        math.nan])
    m = len(parts)
    wide: Array[complex128, 1] = Array.zeros(m * m + 100)
    for i in range(m * m):
        wide[i] = complex(parts[i // m], parts[i % m])
    for i in range(100):
        wide[m * m + i] = complex(math.sin(1.0 * i), math.cos(3.0 * i) * 1.3 ** f64(i - 50))
    compare_complex128(wide)
    compare_complex64(wide.astype(complex64))
";
    let program = format!(
        "import gpu\nimport math\nfrom gpu import DeviceError\n\n{}\n{}\n\n{main}",
        compare.replace("KIND", "complex128").replace("PART", "f64"),
        compare.replace("KIND", "complex64").replace("PART", "f32"),
    );
    prints("gpu-complex", &program, "40000 0\n40000 0\n")
}

/// Complex numbers as elements of a copy and a slice, a struct's field, items of a `Fixed`
/// array, arguments and results of a function, constants, and values from before the loop; and
/// their parts, conjugates and conversions.
#[test]
fn complex_numbers_go_everywhere_a_number_goes() -> io::Result<()> {
    prints(
        "gpu-complex-places",
        r"import gpu
from gpu import DeviceArray, DeviceError

Pair = Fixed[complex128, (2,)]


class Mode(Struct, Copy):
    weight: f32
    amplitude: complex128


def turned(z: complex128, k: i64) -> complex128:
    return z * 1j if k % 2 == 1 else z


def scale[T: Number](d: InOut[DeviceArray[T, 1]], k: T) -> Raises[None, DeviceError]:
    for i in prange(len(d)):
        d[i] *= k


def main() -> Raises[None, DeviceError]:
    a = Array([1.0 + 2.0j, 3.0 - 4.0j, -0.5j, 2.0 + 0.0j])
    d = gpu.to_device(a)
    print(d.to_host(), d[1::2].to_host())
    scale(d, 2.0 + 0.0j)
    print(d.to_host())
    shift = 0.5 - 1.0j
    modes = gpu.zeros(4, dtype=Mode)
    narrow = gpu.zeros((4, 2), dtype=complex64)
    sizes = gpu.zeros(4)
    for i in prange(4):
        both = Pair(d[i], shift) * 1.0j
        z = turned(both[0], i) + both[1]
        modes[i] = Mode(f32(i), z.conjugate())
        narrow[i, 0] = complex64(z)
        narrow[i, 1] = narrow[i, 0] + 1
        sizes[i] = z.real * z.real + z.imag * z.imag + complex(i, 1).real
    host = modes.to_host()
    for i in range(4):
        print(host[i].weight, host[i].amplitude)
    print(narrow.to_host())
    print(sizes.to_host())
",
        "\
[ 1.+2.j   3.-4.j  -0.-0.5j  2.+0.j ] [3.-4.j 2.+0.j]
[2.+4.j 6.-8.j 0.-1.j 4.+0.j]
0.0 (-3-2.5j)
1.0 (-5-8.5j)
2.0 (2-0.5j)
3.0 (-3-0.5j)
[[-3.+2.5j -2.+2.5j]
 [-5.+8.5j -4.+8.5j]
 [ 2.+0.5j  3.+0.5j]
 [-3.+0.5j -2.+0.5j]]
[15.25 98.25  6.25 12.25]
",
    )
}

/// A complex sum on the device is the sums there of its parts, bit for bit, for one block of
/// iterations and for many, and beside other reductions; of numbers that need no rounding it is
/// the host's. A loop of no iterations leaves the variable as it was.
#[test]
fn complex_sums_are_the_sums_of_their_parts() -> io::Result<()> {
    prints(
        "gpu-complex-sums",
        r"import gpu
import math
from gpu import DeviceArray, DeviceError


def total[T: Number](d: DeviceArray[T, 1], start: T) -> Raises[T, DeviceError]:
    sum = start
    for i in prange(len(d)):
        sum += d[i]
    return sum


def check(n: int) -> Raises[None, DeviceError]:
    uneven: Array[complex128, 1] = Array.zeros(n)
    whole: Array[complex128, 1] = Array.zeros(n)
    for i in range(n):
        uneven[i] = complex(math.sin(1.0 * i) / 3.0, math.cos(0.7 * i) * 1e3)
        whole[i] = complex((i * 7919) % 1000, -0.25 * f64(i % 77))
    d = gpu.to_device(uneven)
    real = 0.0
    imaginary = 0.0
    count = 0
    largest = -math.inf
    turned = 0.5 + 0.0j
    for i in prange(n):
        real += d[i].real
        count += 1
        turned -= d[i] * 1j
        imaginary += d[i].imag
        largest = max(largest, d[i].real)
    on_host = 1.0 - 2.0j
    for i in prange(n):
        on_host += whole[i]
    print(
        total(d, 0.0j) == complex(real, imaginary),
        turned == complex(0.5 + imaginary, -real),
        total(gpu.to_device(whole), 1.0 - 2.0j) == on_host,
        total(gpu.to_device(whole.astype(complex64)), complex64(1.0 - 2.0j)) == complex64(on_host),
        count,
        largest == uneven.real.max(),
    )


def main() -> Raises[None, DeviceError]:
    check(1)
    check(256)
    check(1000)
    check(70_000)
    d: DeviceArray[complex128, 1] = gpu.zeros(0)
    print(total(d, complex(-0.0, 1.5)))
",
        "\
True True True True 1 True
True True True True 256 True
True True True True 1000 True
True True True True 70000 True
(-0+1.5j)
",
    )
}
