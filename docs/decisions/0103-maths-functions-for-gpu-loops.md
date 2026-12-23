# 0103. The maths functions of GPU loops are one library file, written in Baryon

Status: Accepted (the chief designer, 2026-12-23, card 260)
Date: 2026-12-23
Roadmap: 4.5.8

## Context

A `prange` loop on a GPU cannot call `math.exp`, `math.sin` or `**` of floats yet. Vulkan has its
own `exp` and `sin`, but each driver may round them differently and many give only `f32`. A Baryon
program must give the same bits on the GPU as on the processor, sums aside
([decision 0093](0093-gpu-backends-and-device-arrays.md), point 6).

The runtime's correctly rounded functions (roadmap 1.13.25) make that possible. Each gives the one
float nearest the exact value, so any other correct method gives the same bits. They are Rust, which
a kernel cannot call, so a kernel needs a second copy. The question was where that copy lives.

Point 4 of decision 0093 makes the array operations, linear algebra and FFT of the device Baryon
code compiled by Baryon. It does not name the maths functions; this record extends the principle to
them. The chief designer chose so on card 260 ("Once, in Baryon").

A prototype of `exp` and `sin` for `f64` came first. On Mesa's software driver, both gave the
processor's bits for the 221 hardest inputs of the runtime's tests and for 12,000,000 others each.

## Decision

1. **One library file holds the functions kernels call,** `<std>/gpu_math.byn`, split into internal
   files where it grows past the size limit. When a loop on a GPU calls `math.exp(x)`, the driver
   gives the kernel writer the function of that file. A program cannot import it, as with every
   internal library file.
2. **The processor keeps the runtime's Rust functions.** The Baryon versions of the prototype were
   about 5 times slower there for `exp` and 10 for `sin`.
3. **The compiler gains three things for that file.** A user's program can write none of them.
   - **A float's bits.** Two built-ins, for library files only, give the bits of an `f64` as a
     `u64` and the `f64` that has given bits. In the mid-level IR both are one new `Rvalue`,
     `Reinterpret`, which changes the type of a value and none of its bits.
   - **Whole numbers that wrap.** Arithmetic on 128-bit numbers relies on sums and products that
     drop their upper bits, which a debug build stops as an overflow. The functions of these files
     are built without overflow checks in every build, as a release build builds every function
     ([decision 0030](0030-integer-overflow.md)). This needs no new operation.
   - **Tables in device memory.** A `Fixed` array whose elements are all constants, and which its
     function only reads by index, is stored once beside the loop's arguments instead of being
     built again by each iteration. The kernel writer decides this by itself, so it holds for a
     table in a user's loop too, where it changes the speed and nothing else.
4. **A test holds the two copies equal.** Because the file is ordinary Baryon, it also runs on the
   processor, so a test compares it with the runtime's functions without a GPU, on the runtime's
   own hardest inputs and on random ones. A second test does the same in a kernel.
5. **`exp` and `sin` of an `f64` come first,** with a timing run for a real graphics card. The other
   functions follow once that run shows whether exact functions are fast enough there.

## Limits

- **Ten functions stay refused in a loop on a GPU,** as they are today: `expm1`, `log1p`, `asinh`,
  `acosh`, `atanh`, `exp2`, `erf`, `erfc`, `gamma` and `lgamma`. The processor takes them from the C
  library, whose bits differ between systems, so there is nothing to match (idea I.96).
- **`f32` functions stay refused for now.** The runtime computes them in `f64`, which not every card
  has. How a card without it computes them is not decided here.
- **Metal needs another method.** Apple's GPUs have no `f64`, so row 4.5.6 cannot use these
  functions as they are.
- **No real card has been measured.** The prototype ran on the software driver only.

## Alternatives considered

- **The functions in Rust inside `spirv_backend`, instruction by instruction** (card 260's second
  option). It needs no change to `mir`. It is harder to read, can be tested only on a device, and
  would be written again for CUDA (4.5.7), which compiles through another backend.
- **Vulkan's own functions.** Fast, but their bits differ between cards and from the processor's.
- **New operations for wrapping arithmetic,** one per operator. They would say at each place that a
  result may wrap, but they are four more things in the compiler for what one existing switch does.
- **Tables as constants inside the kernel.** Tried in the prototype: the software driver still
  copied the whole table for every value. Four look-ups for 4,000,000 values took 0.51 s, and
  0.008 s from device memory.

## Consequences

- CUDA kernels can compile the same file.
- Each function exists twice, in Rust and in Baryon. A change to one must keep the test of point 4
  green, though the bits of a correctly rounded function never change.
- An overflow by mistake in the library file does not panic in a debug build. The comparison with
  the runtime's functions has to catch it.
- The tables are copied to the device each time a loop that uses them starts. Those of `sin` are
  about 8 KB.
- The change to `mir` is a pull request of its own.
