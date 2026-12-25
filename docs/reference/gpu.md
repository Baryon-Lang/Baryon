# Arrays and loops on a GPU

The standard `gpu` module puts arrays in a graphics card's memory, and a `prange` loop over them
runs there. The loop is written as one over ordinary arrays, and its results are checked the same
way. What moves between the processor and the card is always a call you can see.

This chapter is a preview: it works on Linux with a Vulkan driver, and it may change in any
release, outside [what 1.0.0 promises](README.md#what-100-promises). So far it has been tested on
Mesa's software driver only, not on a graphics card. [What works and what is
coming](status.md#arrays-and-loops-on-a-gpu) lists what is left out. The choices behind it are
decisions [0093](../decisions/0093-gpu-backends-and-device-arrays.md) and
[0099](../decisions/0099-parallel-loops-on-a-gpu.md).

```python
import gpu
from gpu import DeviceArray, DeviceError


def smooth(old: DeviceArray[f64, 1], new: InOut[DeviceArray[f64, 1]]) -> Raises[f64, DeviceError]:
    change = 0.0
    n = len(old)
    for i in prange(1, n - 1):
        value = 0.25 * (old[i - 1] + 2.0 * old[i] + old[i + 1])
        change = max(change, abs(value - old[i]))
        new[i] = value
    return change


def main() -> Raises[None, DeviceError]:
    host = Array.zeros(1_000_000)
    host[500_000] = 1.0
    old = gpu.to_device(host)
    new = old.copy()
    change = 0.0
    for step in range(100):
        change = smooth(old, new)
        old, new = new, old
    print(change, old.to_host().sum())
```

The host is the processor and its memory; a device is a GPU and its memory. A copy between the
two costs about 40 ms per gigabyte each way, while the card reads its own memory ten times faster
or more. So a program gains when it copies once, runs many loops, and copies back once, as above.

## What you need

A program that uses `gpu` needs the Vulkan loader, `libvulkan.so.1`, and a driver for Vulkan 1.2
or later, when it runs. NVIDIA's, AMD's and Intel's Linux drivers bring both; on Ubuntu the loader
is the package `libvulkan1`. Nothing is needed to build it, and a program starts on a machine
without a GPU: the first use of `gpu` raises `DeviceError` there.

### Trying a program without a GPU

Ubuntu's `mesa-vulkan-drivers` includes a driver that computes on the processor. It is for trying
or testing a program where there is no GPU, and is slower than the same loop over an `Array`, for
some loops ten times. So Baryon never picks it by itself: the `DeviceError` you get without a GPU
says what it is called, and you ask for it by that name.

```text
$ baryon run simulation
backtrace, most recent call last:
  ...
error: DeviceError(kind=DeviceErrorKind.NO_DEVICE, message='this machine has no GPU; to compute on
the processor with the driver `llvmpipe (LLVM 20.1.2, 256 bits)`, which is slow, give that name to
`gpu.device` or set the environment variable BARYON_GPU to it')
$ BARYON_GPU="llvmpipe (LLVM 20.1.2, 256 bits)" baryon run simulation
```

## Picking a device

| Written | Gives |
| --- | --- |
| nothing | The best GPU of the machine: a graphics card before a GPU in the processor, then a virtual machine's. If the environment variable `BARYON_GPU` is set, the device it names instead |
| `gpu.device()` | That same GPU, as a `gpu.Device`, whose `name` is a `str` |
| `gpu.device(name)` | The GPU with exactly that name. Of two equal cards, the second one's name ends in ` #2`, in the order the driver lists them, which may change when the driver does |

A `Device` goes to the `device=` of `gpu.to_device` and `gpu.zeros`.

## Making and copying arrays

`DeviceArray[T, rank]` is an array in a GPU's memory: as in `Array[T, rank]`, `T` is the element
type and `rank` the number of dimensions.

| Written | Gives |
| --- | --- |
| `gpu.to_device(a, device=None)` | A new device array holding a copy of the array `a`, which may be a slice |
| `gpu.zeros(shape, dtype=f64, device=None)` | A new device array of zeros; `shape` is a length or a tuple of lengths |
| `gpu.zeros_like(d)` | A new one of `d`'s shape and element type, on `d`'s device |
| `d.to_host()` | A new `Array` holding a copy of `d` |
| `d.copy()` | A new device array on the same device |
| `gpu.copy_into(to, a)` | Nothing: copies `a` into `to`, which already exists. Either may be a device array, or both |
| `d.shape`, `d.size`, `len(d)` | What they give for an `Array`. They stay on the host and cost nothing |

Every call that copies or allocates can raise `DeviceError`. `gpu.copy_into` allocates nothing, so
it is the one to use inside a loop over time steps. It panics when the two shapes differ.

A device array is owned, moved, borrowed and passed as `InOut` as an `Array` is, it can be a
struct's field, and its memory is freed when its owner ends ([values and
references](values-and-references.md)). Each one is an allocation of its own, and many drivers
allow only about 4,000 at a time, so prefer one array of two dimensions to a list of thousands.

**A slice is a view of the card's memory**, as a [slice of an
`Array`](arrays.md#slicing) is of the host's: `d[1:n]`, `d[:, 0]`, `d[i, ::2]`, `d[None, :]`. It
goes wherever a call only reads a device array, and it is what `gpu.copy_into` writes to, so only
the part a program needs crosses the bus:

```python
import gpu
from gpu import DeviceArray, DeviceError


def total(d: DeviceArray[f64, 1]) -> Raises[f64, DeviceError]:
    s = 0.0
    for i in prange(len(d)):
        s += d[i]
    return s


def main() -> Raises[None, DeviceError]:
    grid = gpu.zeros((1000, 1000))
    gpu.copy_into(grid[0, :], Array.zeros(1000) + 1.0)
    edge = grid[:, 0].to_host()
    print(total(grid[0, 1:]), edge.sum())
```

A run of whole rows is one copy, as a whole array is. The elements of a column lie apart, so the
card is told where each one goes, which takes 24 bytes for each: copy many columns as one slice
rather than one at a time. A slice cannot be passed as `InOut`, be assigned to, since a copy can
fail and an assignment does not say so, or be taken inside a `prange` loop.

**Elements** are the number types, complex numbers included, `bool`, `Fixed` arrays, enums, and
`Copy` structs of those. A whole array of floats can have [a unit](#numbers-with-units).

**One element at a time stays on the device.** `d[i]` outside a `prange` loop is a compile error,
because each one would be a copy across the bus that takes thousands of times longer than reading
memory. Copy the array back with `to_host()` and index that.

## Loops on the GPU

A `prange` loop runs on the GPU when its body uses a device array. It keeps [every rule of a
`prange` loop](parallel-loops.md#what-a-prange-body-may-do), and these:

1. **Every array in the body is a device array.** An `Array` there is a compile error that
   suggests `gpu.to_device`. All of them must be on one device; two devices in one loop raise
   `DeviceError` with kind `NOT_SUPPORTED`.
2. **The body computes.** It holds numbers, [with units](#numbers-with-units) or without, `bool`,
   `Fixed` arrays, enums, and tuples and structs of those, and it reads device arrays that are
   fields of a struct. Text, lists, dicts, making an array, `print`, files and `try` are compile
   errors.
3. **It may call functions** that keep the same rules, but not ones that call themselves or that
   can raise, nor a function held in a variable.
4. **Numbers from before the loop are copied in** when it starts.
5. **Reductions work**: `+=`, `-=`, `*=`, `min` and `max`, and of complex numbers `+=` and `-=`, as
   on the host. `accumulate=` is not built: compute each element's whole sum in its own iteration,
   as below, reading what it needs from the others.

```python
for i in prange(n):
    total = 0.0
    for j in range(n):
        if j != i:
            total += mass[j] / distance(position[i], position[j])
    potential[i] = total
```

[Complex numbers](types.md#complex-numbers) work there as on the host, but for `**` and `abs(z)`,
which are not built: compare `z.real * z.real + z.imag * z.imag` with the square of a size
instead. A picture of the Mandelbrot set counts how long each point stays near zero:

```python
import gpu
from gpu import DeviceError


def main() -> Raises[None, DeviceError]:
    width, height = 60, 40
    steps: gpu.DeviceArray[i64, 2] = gpu.zeros((height, width))
    for i in prange(height):
        for j in range(width):
            c = complex(-2.0 + 0.05 * j, -1.0 + 0.05 * i)
            z = c
            while steps[i, j] < 100 and z.real * z.real + z.imag * z.imag <= 4.0:
                z = z * z + c
                steps[i, j] += 1
    print(steps.to_host()[20, ::10])
```

### Numbers with units

A [quantity](units.md) is its number once the program is built, so a loop on the GPU computes with
units as one on the host does: at the cost of plain numbers, and as [exactly](#exactness). A
quantity can be a variable, an argument, a field of a struct that a device array holds, or a
reduction:

```python
import gpu
from astrobaryon import units as u
from gpu import DeviceArray, DeviceError


class Body(Struct, Copy):
    height: Quantity[u.km]
    mass: Quantity[u.kg]


def energy(bodies: DeviceArray[Body, 1]) -> Raises[Quantity[u.MJ], DeviceError]:
    g = 9.81 * u.m / u.s**2
    total = 0.0 * u.MJ
    for i in prange(len(bodies)):
        total += bodies[i].mass * g * bodies[i].height
    return total


def main() -> Raises[None, DeviceError]:
    bodies = Array.zeros(3, dtype=Body)
    for i in range(3):
        bodies[i] = Body(100.0 * u.m, f64(i + 1) * u.kg)
    print(energy(gpu.to_device(bodies)))    # 0.005886000000000001 MJ
```

**An array with a unit keeps it on the GPU.** `gpu.to_device(a)` of a
`Quantity[Array[f64, 1], u.km]` gives a `Quantity[DeviceArray[f64, 1], u.km]`, whose elements are
quantities in the loop. One that is stored is converted to the array's unit, and `to_host()` gives
the array back with it:

```python
import gpu
from astrobaryon import units as u
from gpu import DeviceArray, DeviceError


def fall(
    height: InOut[Quantity[DeviceArray[f64, 1], u.km]],
    speed: Quantity[DeviceArray[f64, 1], u.m / u.s], step: Quantity[u.s],
) -> Raises[None, DeviceError]:
    for i in prange(len(height)):
        height[i] -= speed[i] * step


def main() -> Raises[None, DeviceError]:
    height = gpu.to_device(Array([12.0, 8.0, 3.0]) * u.km)
    speed = gpu.to_device(Array([250.0, 100.0, 50.0]) * u.m / u.s)
    fall(height, speed, 10.0 * u.s)
    print(height.to_host())    # [9.5 7.  2.5] km
```

- `gpu.zeros_like(d)` and `d.copy()` keep the unit. `gpu.zeros` makes plain numbers; for an array of
  zeros in a unit write `gpu.to_device(Array.zeros(n) * u.J)`.
- `gpu.copy_into(to, a)` moves the numbers as they are, so both have the same unit.
- `d.value`, `d.to(u.m)` and a parameter in another unit would each make a new array on the GPU,
  which can fail with nothing in the source to say so. They are compile errors: read `d[i].value`
  or `d[i].to(u.m)` in the loop.
- In a `DeviceArray` of plain numbers, say which unit they are in: `d[i] * u.km` to read one,
  `d[i] = distance.to_value(u.km)` to store one.

A loop on the GPU can fail with the device, so it can raise `DeviceError`, as a call can. The
function around it declares `Raises[..., DeviceError]` or puts the loop in a `try`.

### What goes wrong, and when you hear of it

**A bug in the body** panics as on the host, with the same message and source line: an index out of
range, a failed `assert`, whole-number overflow in a debug build, division of whole numbers by
zero. The message of an `assert` prints its value only when it is plain text: an f-string, say, is
[shown as its source](errors.md#the-message-of-an-assert). The panic comes when the loop ends
rather than at once. When several iterations fail, the one reported may differ from run to run.

**A failure of the device** raises `DeviceError`, whose `message` names the device and whose
`kind` says what happened:

| `DeviceErrorKind` | When | What is left |
| --- | --- | --- |
| `NO_DEVICE` | No GPU, no driver, or none of the name asked for | Everything as it was |
| `OUT_OF_MEMORY` | The device has no room for an array, or for a loop's own storage | Everything as it was |
| `NOT_SUPPORTED` | The device lacks something, such as `f64` | Everything as it was |
| `DEVICE_LOST` | The driver stopped the device, or, which is rare, ran out of its own memory partway through a loop; the message says which | Every array on it is gone, and every later use of one raises `DEVICE_LOST` again. What `to_host()` brought back before is safe |

```python
try:
    step(position, velocity)
except DeviceError as error:
    print(f"going on without the GPU: {error.message}")
```

`f64` is never computed in `f32` or emulated: on a GPU without it, making the array or running the
loop is `NOT_SUPPORTED`. Almost every NVIDIA and AMD card has `f64`, at a fraction of its `f32`
speed on cards made for games; many Intel GPUs have none. A comparison of an `i32`, `i64`, `u32` or
`u64` with an `f32` is worked out in `f64` ([Number mixing](types.md#number-mixing)), so it needs such
a GPU too; `f32(n) < x` does not.

### Long loops

Most drivers stop a loop that keeps the card busy for more than a few seconds, and the device is
lost. Baryon avoids that by running a long loop as many short pieces, sized as it goes; how it is
cut never changes the result. One iteration cannot be cut. **A single iteration that takes seconds
by itself can still lose the device**, so put the long loop on the outside: a million iterations
of a thousand steps, not a thousand iterations of a million.

## Exactness

A loop on the GPU gives the bits the same loop gives on the host, on every card, but for four
things:

- **A sum or product of floats** has its own fixed order. Blocks of 256 consecutive iterations
  are combined in a pairwise tree, then the blocks in another. The result is the same on every
  run and every card, and may differ from the host's in the last bits, since the host's `prange`
  groups its iterations another way ([reproducible
  reductions](parallel-loops.md#reproducible-reductions)). Sums of whole numbers, `min` and `max`
  are the host's.
- **Numbers too small to be normal**, below about 1e-308 in `f64` and 1e-38 in `f32`, may become
  zero in `+`, `-`, `*`, `//` and `%`, where the card does so.
- **The sign of a zero** that a loop makes by adding to, or subtracting from, a `0.0` written in
  the loop, `0.0 - x` or `x + 0.0`. A driver may drop such an addition: Mesa's llvmpipe gives
  `-0.0` for `0.0 - x` when `x` is `0.0`. It matters only to `1.0 / x`, `math.copysign` and
  `math.atan2`. For the same reason `abs(x * 0.0)` and `abs(-0.0)`, with the zero written in the
  loop, can give `-0.0` there. `-x`, and `abs(x)` of any other `x`, are the host's.
- **The sign of a NaN**, which only `math.copysign` shows: `math.copysign(1.0, x // x)` for an
  `x` of 0.

Division, of complex numbers too, `//`, `%`, `math.fmod` and `math.sqrt` give the host's result on
every card. Vulkan lets a card be off in the last bits of these, so Baryon computes them itself,
which costs more than the card's own: where a loop divides many times by one number, multiply by
`1.0 / x` instead if the last bit does not matter.

`math.exp` and `math.sin` of an `f64` give the host's result on every card too, from code of
Baryon's own ([decision 0103](../decisions/0103-maths-functions-for-gpu-loops.md)). The other
functions of `math` that a card may round its own way, such as `math.log`, and `**` of floats are
not built yet: the build stops at the call.

```python
import gpu
import math
from gpu import DeviceError


def main() -> Raises[None, DeviceError]:
    time = gpu.to_device(Array([0.0, 0.5, 1.0, 1.5]))
    signal = gpu.zeros_like(time)
    for i in prange(len(time)):
        signal[i] = math.exp(-time[i]) * math.sin(6.0 * time[i])
    print(signal.to_host())
```

**A `Fixed` array of constants is a table.** When a loop, or a function it calls, holds 16 or more
constants in a `Fixed` array and only reads single elements of it, they are stored once on the
card, so a look-up costs one read of memory however long the array is.
