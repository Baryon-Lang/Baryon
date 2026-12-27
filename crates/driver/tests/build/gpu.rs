//! Arrays and loops on a GPU (roadmap 4.5.2, decisions 0093 and 0099), run from Baryon programs:
//! the visible copies, `prange` loops over device arrays, their reductions, and what they
//! report when an iteration or the device fails.
//!
//! They use the machine's best GPU, or else a Vulkan driver that computes on the processor, as
//! CI's is, Mesa's lavapipe, which a program gets only by asking for it. On a machine with no
//! device each program still builds, and its run is checked to end with the `DeviceError` that
//! says so, unless `BARYON_REQUIRE_GPU` is set, as it is in CI.

mod complex;
mod failures;
mod math;
mod slices;
mod structs;
mod units;

use super::{baryon_build, error_report, package, stderr};
use std::io;
use std::process::Command;
use std::sync::OnceLock;

/// The start of what a program prints to standard error on a machine with no device.
const NO_DEVICE: &str = "error: DeviceError(kind=DeviceErrorKind.NO_DEVICE";

/// What running a program gave.
struct Run {
    /// Whether it ended without a panic or an error.
    success: bool,
    /// Its standard output.
    output: String,
    /// Its standard error.
    error: String,
}

/// Builds `main` as the program of the package `name` and runs it; `None` when it could not run
/// for want of a device.
fn run(name: &str, main: &str) -> io::Result<Option<Run>> {
    let directory = package(name, &[("main.byn", main)])?;
    let (built, program) = baryon_build(&directory)?;
    assert!(built.status.success(), "{}", stderr(&built));
    let output = on_device(Command::new(program))?.output()?;
    let error = error_report(&output);
    if error.starts_with(NO_DEVICE) {
        assert!(std::env::var_os("BARYON_REQUIRE_GPU").is_none(), "{error}");
        return Ok(None);
    }
    Ok(Some(Run {
        success: output.status.success(),
        output: String::from_utf8_lossy(&output.stdout).into_owned(),
        error,
    }))
}

/// `command`, set to use a driver that computes on the processor when the machine has no GPU but
/// has such a driver.
pub(super) fn on_device(mut command: Command) -> io::Result<Command> {
    /// The driver's name, once one test has asked a program for it; the others wait.
    static SOFTWARE: OnceLock<io::Result<Option<String>>> = OnceLock::new();
    match SOFTWARE.get_or_init(software) {
        Ok(Some(name)) => {
            command.env("BARYON_GPU", name);
        }
        Ok(None) => {}
        Err(error) => return Err(io::Error::new(error.kind(), error.to_string())),
    }
    Ok(command)
}

/// A program that prints why it gets no device, if it gets none.
const ASKING: &str = r"import gpu
from gpu import DeviceError


def main() -> None:
    try:
        gpu.device()
    except DeviceError as error:
        print(error.message)
";

/// The driver that computes on the processor, by the name [`ASKING`] says to ask for it by;
/// `None` when the machine has a GPU, or no driver at all.
fn software() -> io::Result<Option<String>> {
    let directory = package("gpu-software", &[("main.byn", ASKING)])?;
    let (built, program) = baryon_build(&directory)?;
    assert!(built.status.success(), "{}", stderr(&built));
    let output = Command::new(program).env_remove("BARYON_GPU").output()?;
    let message = String::from_utf8_lossy(&output.stdout).into_owned();
    Ok(message.split('`').nth(1).map(str::to_owned))
}

/// Runs `main` and checks that it ends well and prints `expected`.
fn prints(name: &str, main: &str, expected: &str) -> io::Result<()> {
    if let Some(run) = run(name, main)? {
        assert!(run.success, "{}", run.error);
        assert_eq!(run.output, expected);
    }
    Ok(())
}

/// Runs `main` and checks that it panics with the text `expected`, before the backtrace.
fn panics(name: &str, main: &str, expected: &str) -> io::Result<()> {
    if let Some(run) = run(name, main)? {
        assert!(!run.success, "{}", run.output);
        assert!(run.error.starts_with(expected), "{}", run.error);
    }
    Ok(())
}

/// The copies: `to_device`, `to_host`, `copy`, `zeros`, `zeros_like` and `copy_into`, of one and
/// of two dimensions, of a view with gaps, and of an array of nothing.
#[test]
fn every_copy_gives_the_same_elements() -> io::Result<()> {
    prints(
        "gpu-copies",
        r"import gpu
from gpu import DeviceError


def main() -> Raises[None, DeviceError]:
    a = Array.zeros((3, 4))
    for i in range(3):
        for j in range(4):
            a[i, j] = 10.0 * i + j
    d = gpu.to_device(a)
    print(d.shape, d.size, len(d))
    print(d.to_host())
    column = gpu.to_device(a[:, 1])
    print(column.to_host(), column.shape)
    e = d.copy()
    zeros = gpu.zeros_like(d)
    gpu.copy_into(d, zeros)
    print(d.to_host()[2, 3], e.to_host()[2, 3])
    gpu.copy_into(a[1, :], gpu.to_device(Array([1.0, 2.0, 3.0, 4.0])))
    print(a)
    gpu.copy_into(d, a)
    print(d.to_host()[1, 3])
    empty = gpu.to_device(Array.zeros(0, dtype=i64))
    print(empty.shape, empty.to_host().size, empty.copy().size)
    flags = gpu.zeros(3, dtype=bool, device=gpu.device())
    print(flags.to_host())
",
        "\
(3, 4) 12 3
[[ 0.  1.  2.  3.]
 [10. 11. 12. 13.]
 [20. 21. 22. 23.]]
[ 1. 11. 21.] (3,)
0.0 23.0
[[ 0.  1.  2.  3.]
 [ 1.  2.  3.  4.]
 [20. 21. 22. 23.]]
4.0
(0,) 0 0
[False False False]
",
    )
}

/// A loop over structs with a function call and an inner loop gives the bits the same loop
/// gives on the host.
#[test]
fn a_force_loop_matches_the_host() -> io::Result<()> {
    prints(
        "gpu-forces",
        r"import gpu
import math
from gpu import DeviceArray, DeviceError


class Vec(Struct, Copy):
    x: f64
    y: f64


class Atoms(Struct):
    position: DeviceArray[Vec, 1]
    mass: DeviceArray[f64, 1]


def pull(a: Vec, b: Vec, mass: f64) -> Vec:
    dx = b.x - a.x
    dy = b.y - a.y
    r2 = dx * dx + dy * dy + 0.01
    scale = mass / (r2 * math.sqrt(r2))
    return Vec(dx * scale, dy * scale)


def device_forces(atoms: Atoms, out: InOut[DeviceArray[Vec, 1]]) -> Raises[None, DeviceError]:
    n = len(out)
    for i in prange(n):
        x = 0.0
        y = 0.0
        for j in range(n):
            if i != j:
                force = pull(atoms.position[i], atoms.position[j], atoms.mass[j])
                x += force.x
                y += force.y
        out[i] = Vec(x, y)


def host_forces(position: Array[Vec, 1], mass: Array[f64, 1], out: InOut[Array[Vec, 1]]) -> None:
    n = len(out)
    for i in prange(n):
        x = 0.0
        y = 0.0
        for j in range(n):
            if i != j:
                force = pull(position[i], position[j], mass[j])
                x += force.x
                y += force.y
        out[i] = Vec(x, y)


def main() -> Raises[None, DeviceError]:
    n = 300
    position = Array.zeros(n, dtype=Vec)
    mass = Array.zeros(n)
    for i in range(n):
        position[i] = Vec(math.sin(1.0 * i), math.cos(3.0 * i))
        mass[i] = 1.0 + i
    atoms = Atoms(gpu.to_device(position), gpu.to_device(mass))
    out = gpu.zeros(n, dtype=Vec)
    device_forces(atoms, out)
    device = out.to_host()
    host = Array.zeros(n, dtype=Vec)
    host_forces(position, mass, host)
    same = 0
    for i in range(n):
        if device[i].x == host[i].x and device[i].y == host[i].y:
            same += 1
    print(same)
",
        "300\n",
    )
}

/// Reductions of a loop combine with the value the variable held before it, for every operator;
/// a loop of no iterations leaves that value alone. A sum of numbers that need no rounding is
/// the host's.
#[test]
fn reductions_combine_with_the_value_before() -> io::Result<()> {
    prints(
        "gpu-reductions",
        r"import gpu
from gpu import DeviceError


def main() -> Raises[None, DeviceError]:
    n = 100_000
    a = Array.zeros(n)
    for i in range(n):
        a[i] = (i * 7919) % 10_007 - 5000.0
    d = gpu.to_device(a)
    total = 0.5
    low = 0.0
    high = 0.0
    count = 10
    for i in prange(n):
        total += d[i]
        low = min(low, d[i])
        high = max(high, d[i])
        if d[i] > 0.0:
            count += 1
    host = 0.5
    positive = 10
    for i in range(n):
        host += a[i]
        if a[i] > 0.0:
            positive += 1
    print(total == host, low, high, count == positive)
    product = 3
    for i in prange(1, 11):
        product *= i64(d[0]) // -5000 + i - 1
    print(product)
    for i in prange(0):
        total += d[i]
    print(total == host)
",
        "True -5000.0 5006.0 True\n10886400\nTrue\n",
    )
}

/// Every kind of element, a generic function, a heat step in two dimensions of `f32`, and a
/// `Fixed` array and tuple in the body.
#[test]
fn every_kind_of_element_runs() -> io::Result<()> {
    prints(
        "gpu-elements",
        r"import gpu
from gpu import DeviceArray, DeviceError


class Phase(Enum):
    SOLID = 0
    LIQUID = 1


def scale[T: Number](d: InOut[DeviceArray[T, 1]], k: T) -> Raises[None, DeviceError]:
    for i in prange(len(d)):
        d[i] *= k


def heat(u: DeviceArray[f32, 2], v: InOut[DeviceArray[f32, 2]]) -> Raises[f32, DeviceError]:
    nx, ny = u.shape
    top: f32 = 0.0
    for i in prange(1, nx - 1):
        for j in range(1, ny - 1):
            around = u[i - 1, j] + u[i + 1, j] + u[i, j - 1] + u[i, j + 1]
            v[i, j] = u[i, j] + 0.25 * (around - 4.0 * u[i, j])
            top = max(top, v[i, j])
    return top


def ends(x: i64) -> tuple[i64, bool]:
    return x * x, x % 2 == 0


def main() -> Raises[None, DeviceError]:
    whole = gpu.to_device(Array([1, 2, 3]))
    scale(whole, 7)
    print(whole.to_host())
    small = gpu.to_device(Array([1, 2, 3]).astype(u8))
    scale(small, 80)
    print(small.to_host())
    u = Array.zeros((6, 5), dtype=f32)
    u[2, 2] = 16.0
    step = gpu.to_device(u)
    print(heat(gpu.to_device(u), step))
    print(step.to_host())
    phases = gpu.zeros(4, dtype=Phase)
    even = gpu.zeros(4, dtype=bool)
    squares = gpu.zeros(4, dtype=i32)
    for i in prange(4):
        square, flag = ends(i)
        phases[i] = Phase.LIQUID if i > 1 else Phase.SOLID
        even[i] = flag
        squares[i] = i32(square)
    host = phases.to_host()
    print(host[0], host[3], even.to_host(), squares.to_host())
",
        "\
[ 7 14 21]
[ 80 160 240]
4.0
[[0. 0. 0. 0. 0.]
 [0. 0. 4. 0. 0.]
 [0. 4. 0. 4. 0.]
 [0. 0. 4. 0. 0.]
 [0. 0. 0. 0. 0.]
 [0. 0. 0. 0. 0.]]
Phase.SOLID Phase.LIQUID [ True False  True False] [0 1 4 9]
",
    )
}

/// `//`, `%`, `math.fmod` and `math.copysign` of floats give the host's bits, for pairs of like
/// size, pairs hundreds of powers of two apart, subnormal numbers, zeros, infinities and NaN.
#[test]
fn float_remainders_match_the_host() -> io::Result<()> {
    let compare = r"
def same_KIND(a: KIND, b: KIND) -> bool:
    if a != a or b != b:
        return a != a and b != b
    return a == b and math.copysign(KIND(1.0), a) == math.copysign(KIND(1.0), b)


def compare_KIND(values: Array[KIND, 1]) -> Raises[None, DeviceError]:
    n = len(values)
    on_device = gpu.to_device(values)
    results: gpu.DeviceArray[KIND, 2] = gpu.zeros((n * n, 4))
    for i in prange(n * n):
        a = on_device[i // n]
        b = on_device[i % n]
        results[i, 0] = a // b
        results[i, 1] = a % b
        results[i, 2] = math.fmod(a, b)
        results[i, 3] = math.copysign(a, b)
    host = results.to_host()
    wrong = 0
    for i in range(n * n):
        a = values[i // n]
        b = values[i % n]
        right = (
            same_KIND(host[i, 0], a // b)
            and same_KIND(host[i, 1], a % b)
            and same_KIND(host[i, 2], math.fmod(a, b))
            and same_KIND(host[i, 3], math.copysign(a, b))
        )
        if not right:
            wrong += 1
    print(n * n, wrong)
";
    let main = r"def main() -> Raises[None, DeviceError]:
    nan = math.nan
    inf = math.inf
    wide: Array[f64, 1] = Array.zeros(198)
    wide[:18] = Array([0.0, -0.0, 1.0, -1.0, 0.1, -0.3, 3.0, -7.0, 1e308, -1e-308, 5e-324,
        1e-310, 2.5, 1e17, 123456789.125, inf, -inf, nan])
    for k in range(180):
        wide[18 + k] = 1.7 ** f64(k - 90) * f64(1 - k % 3)
    compare_f64(wide)
    narrow: Array[f32, 1] = Array.zeros(len(wide))
    for i in range(len(wide)):
        narrow[i] = f32(wide[i])
    narrow[8] = f32(3e38)
    narrow[9] = f32(-1e-38)
    narrow[10] = f32(1e-45)
    narrow[11] = f32(-3e-41)
    compare_f32(narrow)
";
    let program = format!(
        "import gpu\nimport math\nfrom gpu import DeviceError\n\n{}\n{}\n\n{main}",
        compare.replace("KIND", "f64"),
        compare.replace("KIND", "f32"),
    );
    prints("gpu-remainders", &program, "39204 0\n39204 0\n")
}

/// `abs` and `-x` give the host's zeros, whose sign `1.0 / x` shows, for both widths of float
/// (roadmap 1.9.2123).
#[test]
fn the_sign_of_a_zero_is_the_host_s() -> io::Result<()> {
    let program = r"import gpu
from gpu import DeviceArray, DeviceError


def inverse(a: DeviceArray[f64, 1], sizes: InOut[DeviceArray[f64, 1]],
            others: InOut[DeviceArray[f64, 1]]) -> Raises[None, DeviceError]:
    for i in prange(len(a)):
        sizes[i] = 1.0 / abs(a[i])
        others[i] = 1.0 / -a[i]


def narrow_inverse(a: DeviceArray[f32, 1], sizes: InOut[DeviceArray[f32, 1]],
                  others: InOut[DeviceArray[f32, 1]]) -> Raises[None, DeviceError]:
    for i in prange(len(a)):
        sizes[i] = f32(1.0) / abs(a[i])
        others[i] = f32(1.0) / -a[i]


def main() -> Raises[None, DeviceError]:
    host = Array([0.0, -0.0, 2.0, -4.0])
    sizes = gpu.zeros(4)
    others = gpu.zeros(4)
    inverse(gpu.to_device(host), sizes, others)
    print(sizes.to_host(), others.to_host())
    narrow = gpu.zeros(4, dtype=f32)
    narrow_others = gpu.zeros(4, dtype=f32)
    narrow_inverse(gpu.to_device(host.astype(f32)), narrow, narrow_others)
    print(narrow.to_host(), narrow_others.to_host())
";
    let line = "[ inf  inf 0.5  0.25] [ -inf   inf -0.5   0.25]\n";
    prints("gpu-signs", program, &line.repeat(2))
}

/// Device arrays move, live in structs, lists and unions with `None`, and are freed where their
/// owner ends; the ones a loop reads through a struct's field are those of the struct.
#[test]
fn device_arrays_are_owned_like_arrays() -> io::Result<()> {
    prints(
        "gpu-owned",
        r"import gpu
from gpu import DeviceArray, DeviceError


class Grid(Struct):
    old: DeviceArray[f64, 1]
    new: DeviceArray[f64, 1]


def filled(n: i64, value: f64) -> Raises[DeviceArray[f64, 1], DeviceError]:
    d = gpu.zeros(n)
    for i in prange(n):
        d[i] = value + i
    return d


def total(d: DeviceArray[f64, 1]) -> Raises[f64, DeviceError]:
    s = 0.0
    for i in prange(len(d)):
        s += d[i]
    return s


def main() -> Raises[None, DeviceError]:
    grid = Grid(filled(3, 1.0), filled(3, 10.0))
    for step in range(3):
        for i in prange(3):
            grid.new[i] = grid.old[i] * 2.0
        gpu.copy_into(grid.old, grid.new)
    old = grid.old.copy()
    new = gpu.zeros_like(old)
    for step in range(2):
        for i in prange(3):
            new[i] = old[i] + 1.0
        old, new = new, old
    print(grid.old.to_host(), old.to_host(), new.to_host())
    many = [filled(2, 0.0), filled(4, 0.0)]
    many.append(filled(5, 1.0))
    print(total(many[2]), total(many[0]))
    maybe: DeviceArray[f64, 1] | None = None
    print(maybe is None)
    maybe = filled(2, 5.0)
    if maybe is not None:
        print(total(maybe))
    many.pop()
    print(len(many))
",
        "[ 8. 16. 24.] [10. 18. 26.] [ 9. 17. 25.]\n15.0 1.0\nTrue\n11.0\n2\n",
    )
}
