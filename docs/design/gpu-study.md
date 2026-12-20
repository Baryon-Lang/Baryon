# GPU arrays and kernels: a design study

Roadmap row 4.5.1. It ends with a proposal for decision D.28 and the questions it put to the
chief designer ([section 11](#11-questions-for-the-chief-designer)). He answered on 2026-12-20:
[decision 0093](../decisions/0093-gpu-backends-and-device-arrays.md) records what was decided,
and where it and this study differ, the decision holds.

A **GPU** (graphics processing unit) is a processor with thousands of small cores that run the
same code on different data at once. A **kernel** is the function each of those cores runs; a
**dispatch** starts one copy of it per data item. A GPU has its own memory, the **device**
memory, separate from the computer's main memory, the **host** memory, on most machines. Moving
data between the two costs time, so a program that copies an array to the card for one cheap
operation and back again is slower than one that never left the processor.

This study answers the questions row 4.5.1 asks:

1. Where does an array live, and how does a program move it?
2. How do ownership and borrows work across host and device memory?
3. Which loops and array operations become kernels?
4. How does this meet `prange` and `simd`?
5. How do errors from the device reach the program?

It then proposes an answer to D.28: which backend comes first, how kernels are produced, how a
program picks a device, and what happens to `f64` where a backend lacks it. The spike programs
behind [section 2](#2-what-the-spike-measured) are in the project files under `gpu-study/spike/`,
and [the appendix](#appendix-reproducing-the-spike) says how to run them.

## Summary

- **The language already has the hard part.** A `prange` body is checked so that its iterations
  can run in any order with no race ([Parallel loops](../reference/parallel-loops.md)). That is
  exactly what a GPU kernel needs. A device kernel is a `prange` loop whose body passes the
  `prange` rules plus a short list of device rules: numbers only, no allocation, no files.
- **Device arrays are a type of their own**, `DeviceArray[T, rank]`. Copies between host and
  device are calls a reader can see, never implicit. Ownership, borrows and `InOut` work on a
  device array exactly as on an `Array`.
- **Results stay reproducible.** Bounds checks stay on in kernels. Float operations are never
  fused behind the program's back. Reductions combine in a fixed tree, so a GPU sum gives the
  same bits on every run and every card.
- **Errors keep Baryon's split.** A bug in a kernel, such as an index out of range, is a panic
  with the source line, reported when the kernel ends. A failure of the device, such as running
  out of its memory, is a `DeviceError` the program can handle.
- **Vulkan first, with Baryon writing the SPIR-V itself** (recommended). Vulkan is the only GPU
  interface that CI can test, on Mesa's lavapipe driver, as card 171 chose. It runs on NVIDIA,
  AMD and Intel cards on Linux and Windows, with `f64` where the hardware has it. The spike ran
  an `f64` kernel on lavapipe with results equal to the CPU's, bit for bit. LLVM's own SPIR-V
  output is not ready for this yet. Metal comes second, from the same kernels, and CUDA third,
  through the LLVM backend Baryon already has.

## 1. What the roadmap and records already fix

The study works inside these, and changes none of them:

| Source | What it fixes |
| --- | --- |
| Row 4.5 (2026-12-06) | One device and kernel interface over several backends; a program is never tied to one GPU architecture; what a backend cannot give, such as `f64` on Apple GPUs, is reported, never silently changed; documentation thorough without being complicated |
| Card 171, row 4.5.2 | CI tests a Vulkan backend on lavapipe; the chief designer tests Metal by hand on his Mac; no paid or self-hosted GPU runner |
| [Decision 0089](../decisions/0089-system-libraries-hidden-from-users.md) | The standard library may call GPU drivers through a mechanism user code cannot name; the safety rules for those calls come by card before 4.5.2 writes code |
| [Decision 0012](../decisions/0012-no-ffi-in-mvp.md) | No foreign function interface for users |
| [Decision 0021](../decisions/0021-runtime-crate-and-unsafe-code.md) | `unsafe` Rust only in the runtime, each block explained |
| [Decision 0005](../decisions/0005-error-handling.md) | Failures are `Raises` values; bugs are panics that cannot be caught |
| [Decision 0010](../decisions/0010-bounds-checks.md) | Every array access is bounds-checked in every build |
| [Decision 0011](../decisions/0011-checked-simd.md) | `simd` is a checked request; it never gives a wrong result |
| [Decisions 0013](../decisions/0013-parallel-accumulation.md), [0024](../decisions/0024-compiling-accumulated-arrays.md) | Parallel sums combine in a fixed tree; unordered atomics need a record of their own |
| [Decision 0020](../decisions/0020-llvm-backend-emits-text.md) | The LLVM backend writes IR text and runs `clang`, any version from 17 up |
| [Decision 0028](../decisions/0028-philox-random-numbers.md) | Philox random numbers, one stream per iteration or chunk, which a GPU computes natively |

## 2. What the spike measured

The spike wrote the same kernel, `y[i] = 2 * x[i] + y[i]`, three ways and ran what could run on
this Linux machine (4 cores, no GPU) on 2026-12-19. Lavapipe is a Vulkan driver that runs on the
CPU: it checks that a kernel is correct, not how fast a card would run it.

| Path | Result |
| --- | --- |
| LLVM IR to SPIR-V with LLVM 20's `spirv` target (Ubuntu 24.04's newest LLVM) | Valid Vulkan 1.3 SPIR-V; ran on lavapipe for 1 and 64 million `f32` elements, every result within `f32` rounding (relative error 6e-8) |
| The same with `f64` | Not possible in LLVM 20: it gives Vulkan buffers only as *typed* buffers, which have no 64-bit float format. Plain storage buffers, which hold any type, arrive in LLVM 21 |
| SPIR-V written by hand, as a Baryon writer would write it, with `f64` storage buffers and a bounds test | Valid; ran on lavapipe for 1 and 64 million `f64` elements with every result equal to the CPU's, bit for bit |
| LLVM IR to NVIDIA PTX with LLVM 18's `nvptx64` target | Valid PTX with `f64` loads, `mul.rn.f64` and `add.rn.f64`; not run (no NVIDIA card) |
| Metal | Not run (no Mac). Apple documents compiling Metal Shading Language source at run time, which needs no Xcode on the user's machine |

Three more facts the spike turned up:

- **Fused multiply-add changes bits.** A GPU compiler may turn `a * b + c` into one fused
  operation, which rounds once instead of twice. SPIR-V allows a driver to fuse unless each
  operation carries the `NoContraction` mark. LLVM 20's SPIR-V output carries none (checked).
  LLVM's PTX output writes `mul.rn` and `add.rn`, which NVIDIA's assembler does not fuse.
- **Lavapipe has `f64`.** It reports `shaderFloat64`, `shaderInt64` and 64-bit buffer addresses,
  so CI can test `f64` kernels even though Apple GPUs will never run them.
- **Buffers have a size limit.** Vulkan caps one storage buffer at `maxStorageBufferRange`:
  128 MiB on lavapipe, often 4 GiB on desktop cards. Arrays past it need 64-bit buffer addresses
  (`bufferDeviceAddress`, a core Vulkan 1.2 feature), which also make device arrays plain
  pointers, as in CUDA. 4.5.2 starts by measuring that path.

## 3. Where an array lives

Three designs were compared:

| Design | How it reads | Cost |
| --- | --- | --- |
| **A. A device array type** (recommended): `DeviceArray[f64, 2]`, made by `gpu.to_device(a)` and copied back by `d.to_host()` | Every copy is a call in the source | One more type to learn; functions that should take either kind need a generic parameter |
| B. A placement inside `Array`: `Array[f64, 2, Device]` | Looks like one type | Every array operation must check placement; easy to write code that copies without meaning to |
| C. Unified memory: arrays move by themselves when touched | Simplest to write | Copies are invisible, which hides the cost the row says users must see; Apple and CUDA offer it, Vulkan does not in general, so behavior would differ by backend |

Design A follows the rule decision 0013 set for `accumulate=`: a cost that touches a whole array
is visible in the source, never inferred. It also matches what NumPy users know from CuPy,
where `cupy.asarray(a)` and `a.get()` are the copies. Example:

```python
import gpu


def smooth(u: Array[f64, 2], steps: i64) -> Raises[Array[f64, 2], DeviceError]:
    device = gpu.device()                 # the best device this machine has
    now = gpu.to_device(u, device)        # one copy to the card
    then = gpu.zeros_like(now)
    n, m = now.shape
    for _ in range(steps):
        for i in prange(1, n - 1):        # touches only device arrays: one kernel
            for j in range(1, m - 1):
                around = now[i - 1, j] + now[i + 1, j] + now[i, j - 1] + now[i, j + 1]
                then[i, j] = 0.25 * around
        now, then = then, now
    return now.to_host()                  # one copy back
```

What a `DeviceArray` supports in host code:

- making one: `gpu.to_device(a, device)`, `gpu.zeros(shape, device)`, `gpu.zeros_like(d)`;
- copying: `d.to_host()`, `d.copy()` (device to device), `gpu.copy_into(d, a)` and its reverse,
  to reuse memory;
- its `shape`, `dtype` and `device`;
- whole-array arithmetic and reductions (row 4.5.3), each one kernel;
- **not** element access from host code: `d[i]` outside a kernel is a compile error that
  suggests `d.to_host()`, since each element would be one round trip to the card.

## 4. Ownership across host and device

A `DeviceArray` is an owning handle to device memory, so it follows
[decision 0006](../decisions/0006-parameter-passing.md) unchanged:

- **Assignment moves.** `b = d` moves the handle; `d.copy()` copies on the device.
- **Read-only, `InOut` and `Owned` parameters** mean what they mean for an `Array`. A function
  that takes `d: DeviceArray[f64, 1]` cannot change it; one that takes `InOut[...]` can launch
  kernels that write it.
- **Borrows stay second-class**: a borrow of a device array cannot be stored or returned.
- **Dropping frees device memory**, at the same points an `Array` is dropped. Kernels run to
  completion before the call that launched them returns (section 7), so no kernel can still be
  using memory that is being freed.
- **Views** (`d[1:]`, `d.T`) are views of the device memory, with the same rules as array views:
  a view counts as its array for the `prange` checks.

Host and device memory never alias: a `DeviceArray` and an `Array` are always distinct storage,
so the exclusivity rule of [decision 0075](../decisions/0075-statement-level-exclusivity.md)
needs nothing new. The runtime's driver calls keep the safety argument of decision 0021: every
buffer the runtime hands a kernel is owned by a live `DeviceArray`, and the kernel ends before
the statement does.

The ownership sweep (`crates/driver/tests/build/ownership.rs`) gets `DeviceArray` as a new kind
of owned value, run under Valgrind on lavapipe.

## 5. Which loops become kernels

**A `prange` loop runs on the device when its body touches a device array.** The arrays it uses
decide where it runs, as Julia's KernelAbstractions decides from the array type. A loop that
touches no array, such as a reduction over `i` alone, can name the device:
`prange(n, device=d)`.

The body must pass every `prange` rule as it does today, and these device rules:

1. **Device arrays only.** Every array the body reads or writes is a `DeviceArray` on the same
   device. A host `Array` in the body is a compile error that names it and suggests
   `gpu.to_device`.
2. **Numbers and plain values only.** Local variables are numbers, `bool`, `Fixed` arrays, and
   structs and tuples of those. No `str`, `list`, `dict`, `Array` or optional is made, read or
   dropped in the body, since a kernel cannot allocate.
3. **No files, printing or processes.** `print`, `open` and `sys.exit` are compile errors in a
   device body.
4. **Calls only to device-ready functions.** A function the body calls is compiled for the
   device too, and must obey these rules itself; the error names the chain of calls that
   reached the line that broke one. No recursion, no functions passed as values.
5. **Shared scalars are copied in.** A number the body reads from before the loop is passed to
   the kernel by value when it starts.
6. **`f64` only where the backend has it.** On a backend without `f64`, an `f64` device array is
   an error when it is made, and an `f64` kernel when the kernel is built (section 7).
7. **`try` is not allowed in the body yet.** Nothing a device body can call raises, under rules
   2 to 4, so there is nothing to catch.

Each element access is bounds-checked, as everywhere ([decision
0010](../decisions/0010-bounds-checks.md)); `a.unchecked[i]` inside `with unsafe:` works on the
device as on the CPU. Integer overflow follows the same rule as on the CPU: a panic in debug
builds, wrapping in release builds.

**Whole-array operations** (`d * 2.0 + e`, `d.sum()`, row 4.5.3) are each a kernel the standard
library writes in Baryon, as the CPU's array functions are. Fusion of a whole expression into one
kernel, as array fusion does on the CPU, uses the same `Elementwise` tree the backend already
gets.

**Mathematical functions** (`sqrt`, `exp`, `sin`, ...) run Baryon's own implementations compiled
for the device, not the vendor's, whose accuracy varies by card. If the correctly rounded
functions of the [maths study](correctly-rounded-maths-study.md) are adopted, a kernel then gives
the same bits as the CPU for them too.

**Random numbers** use Philox with one stream per iteration, as `prange` does today
([decision 0028](../decisions/0028-philox-random-numbers.md)), so a Monte Carlo kernel gives the
same numbers as the same loop on the CPU.

## 6. `prange` and `simd` on the device

**Iterations to threads.** Each iteration of the device `prange` is one GPU thread. The
dimension the loop runs over is split into groups of 64 threads; the size is the backend's
choice and never changes a result.

**Writes at the loop index** need nothing new: rule 2 of `prange` already proves that no two
iterations write one element.

**Reductions** keep the language's promise of the same bits on every run. Today's tree is defined
by the iteration count alone: `min(n, 1024)` chunks, each reduced in order, then a pairwise tree
([Reproducible reductions](../reference/parallel-loops.md#reproducible-reductions)). On a GPU
that runs at most 1,024 threads, far too few to fill a card. Two answers keep results
reproducible:

| Choice | Result | Speed |
| --- | --- | --- |
| **A. The same tree as the CPU** | GPU and CPU give the same bits | Each of 1,024 threads sums `n / 1024` items in order: a few percent of a card's speed for large `n` |
| **B. A GPU tree, also fixed by `n` alone** (recommended): blocks of 256 consecutive iterations summed in a pairwise tree, then the block results in a pairwise tree | Same bits on every run and every card; may differ from the CPU in the last bits, as `prange` may differ from a serial loop today | Full speed |

Choice B is how `simd` already works: a fixed grouping that differs from the plain loop's in the
last bits and is the same everywhere. It is question 3.

**`accumulate=`** adds into one array from many iterations. On a GPU that is done with atomic
additions, whose order varies from run to run, which decision 0013 keeps out until a record of
its own. Recommended for 4.5.2: `accumulate=` on a device loop is a compile error that says it is
not built yet and suggests computing each element in its own iteration. A later row can add
private copies per block, combined in a fixed tree, which keeps results reproducible.

**`simd`** inside a device body runs as the plain loop inside each thread: a GPU thread is
already one lane of a wide vector. A `simd` sum keeps its 8-lane grouping, so its bits match the
CPU's.

## 7. Errors from the device

Baryon has two kinds of trouble ([decision 0005](../decisions/0005-error-handling.md)), and the
device keeps both:

**Panics in a kernel** (an index out of range, an integer overflow in a debug build, a failed
`assert`) cannot unwind on a GPU. Each kernel gets a small buffer holding a flag and the first
failure's source location, written once with an atomic compare-and-swap, and the thread that
failed stops. When the kernel ends, the runtime reads the flag and panics on the host with the
same message the CPU loop would give:

```text
panic: index 1000 is out of range for axis 0 of length 1000
  --> smooth.byn:13:28 (in a kernel on llvmpipe)
```

Other threads may have run on, so the array's contents after a panic are unspecified, as they are
when a CPU `prange` panics. The cost is one compare per check, which a correct program never
takes, and one small read after each kernel.

**Failures of the device** are errors, under one new error type `DeviceError` with these kinds:

| Kind | When |
| --- | --- |
| `NoDevice` | No GPU the build supports, or the device named does not exist |
| `OutOfMemory` | The device memory cannot hold a new array |
| `NotSupported` | The device lacks a feature the program uses, such as `f64` on an Apple GPU or a buffer past its size limit |
| `DeviceLost` | The driver reset the card, as Windows does after a kernel runs about 2 seconds on a display card |

Every call that can meet one is declared `Raises[..., DeviceError]`: `gpu.device()`,
`gpu.to_device`, `gpu.zeros`, `d.to_host()`, and **a device `prange` loop itself**, which the
checker treats as a call that can raise `DeviceError`. Its body still cannot raise (rule 5 of
`prange`); the loop as a whole can. The function holding the loop then declares `DeviceError`
or handles it with `try`, as for any call.

**Synchronous first.** Each kernel finishes before the statement that started it ends. Queuing
kernels to run while the CPU goes on, with errors reported later, is an optimization for a later
row, made with a benchmark that shows the gain.

## 8. How kernels are produced

The checked loop body is MIR (Baryon's mid-level IR), as for the CPU. Four ways to turn it into
device code were compared:

| Way | Backends | Finding |
| --- | --- | --- |
| LLVM's SPIR-V target, through the existing text backend | Vulkan | No `f64` buffers before LLVM 21; no `NoContraction` marks, so a driver may fuse and change bits; 0020 promises any LLVM from 17 up, and Ubuntu 24.04's newest is 20 |
| **A SPIR-V writer of Baryon's own** (recommended), a new implementation crate reading `mir`, like `llvm_backend` | Vulkan | SPIR-V is a documented binary format; the spike's hand-written kernel ran exactly. Baryon controls `NoContraction`, `f64` and 64-bit addresses. The hard part is SPIR-V's structured control flow, which needs each `if` and loop marked with its merge block; Baryon has no `goto`, so every loop and branch MIR holds has that shape. About 3 to 4 weeks for the subset kernels use |
| **Metal Shading Language source** (recommended for Metal) from the same kernel MIR | Metal | C++-like text, compiled by the driver at run time; no `f64` exists in it. About 2 weeks once the SPIR-V writer has fixed the kernel subset |
| **LLVM's NVPTX target** (recommended for CUDA), through the existing `llvm_backend` with a GPU triple | CUDA | Works in LLVM 17 to 20 today; `mul.rn`/`add.rn` keep bits |

SPIR-V can also reach Macs through MoltenVK, a library that runs Vulkan over Metal, or be
translated to Metal by SPIRV-Cross. Both are third-party C++ libraries Baryon would ship or ask
users to install; writing Metal source directly needs neither.

Every writer is checked the same way: each kernel's output against the CPU loop's, bit for bit,
in CI on lavapipe for SPIR-V, and SPIR-V passes `spirv-val` (a validator from the Khronos Group,
used in tests only, never shipped).

## 9. Proposal for D.28

D.28 has four open choices. The proposal, with the evidence above:

1. **Vulkan first, then Metal, then CUDA.** Vulkan (row 4.5.2) is the one backend CI can test, it
   runs on NVIDIA, AMD and Intel cards on Linux and Windows, and it gives `f64` where the
   hardware does. Metal (a new row, about 4 to 6 weeks on top of the shared kernel work) brings
   the chief designer's Mac, `f32` only, tested by hand. CUDA (a new row) brings NVIDIA's full
   speed and tools on Linux, with no CI test path, which needs its own card before it starts, as
   row 4.5.5 already says.
   - *Why not Metal first:* nothing in CI would test the first backend, and Apple GPUs cannot
     run the `f64` astrometry the 0.5.0 work needs.
   - *Why not CUDA first:* no CI path at all, and it ties the first backend to one vendor.
2. **Three ways to pick a device, automatic by default**, as decision 0088 proposed: a program
   that names nothing runs on the best device present; `gpu.device(name)` picks one in code;
   `baryon build --gpu vulkan,metal` names the backends compiled in. A build with no `--gpu`
   compiles in the backends the platform has.
3. **No silent `f64`.** `f64` on a backend or device without it is `DeviceError.NotSupported`
   when the array or kernel is made, naming the device. Never done in `f32`, never emulated.
4. **Baryon's own kernels first.** Array operations, linear algebra and FFT on the device are
   Baryon code compiled by Baryon. A vendor library (cuBLAS, Metal Performance Shaders) comes
   later only with a benchmark that shows the gain, in a row of its own.

And the part this study adds:

5. **Kernels come from `prange` loops over device arrays**, written by Baryon's own SPIR-V and
   Metal writers and by the existing LLVM backend for CUDA, with device arrays as their own type
   and every copy visible (sections 3 to 8).

## 10. Cost and documentation

What a user pays, stated on the reference page:

- **Copies.** A copy moves data at the speed of the link to the card, about 25 GB/s on PCIe 4.0
  x16 (its published rate), so a 1 GB array takes about 40 ms each way. A kernel that does a few
  operations per element is faster on the CPU than a round trip.
- **Starting a kernel** costs tens of microseconds on most drivers; a loop of a few thousand
  iterations stays faster on the CPU.
- **`f64`** runs at 1/64 of `f32` speed on consumer NVIDIA cards and is absent on Apple GPUs.

The documentation row 4.5 asks for: a reference page (`gpu.md`), a guide page with worked
examples run in CI on lavapipe, and a plain page on the backends and their limits. Row 4.5.4's
benchmarks show where the GPU pays off.

## 11. Questions for the chief designer

Each comes with a recommendation; the card carries them.

1. **D.28: which backends, in which order?** Recommended: Vulkan first, then Metal, then CUDA
   (section 9, point 1).
2. **Device arrays as their own type, every copy a visible call?** Recommended: yes (section 3,
   design A), rather than a placement inside `Array` or copies that happen by themselves.
3. **GPU reductions: same bits as the CPU, or the GPU's own fixed tree?** Recommended: the GPU's
   own tree, the same on every run and card, possibly differing from the CPU in the last bits
   (section 6, choice B).
4. **`accumulate=` on the device:** an error in the first backend, until a row adds
   reproducible private copies per block? Recommended: yes.
5. **How kernels are written:** Baryon's own SPIR-V and Metal writers, LLVM for CUDA?
   Recommended: yes (section 8), rather than waiting for LLVM 21 on every build machine.

Questions 1 and 2 decide what users see; 3 decides what results they get; 4 and 5 are
recommended as stated unless he wants another way. Decision 0089's three safety cards
(declarations, boundary types, linking) are still owed before 4.5.2 writes code, and come with
them.

## 12. What 4.5.2 builds first

In this order, each step tested on lavapipe in CI:

1. The runtime's Vulkan calls under decision 0089's rules: instance, device, buffers, one
   pipeline, one dispatch, the panic buffer (about 2 weeks).
2. `DeviceArray` in the type system and the ownership checker, with `to_device`, `to_host`,
   `zeros` and `DeviceError` (about 2 weeks).
3. The device rules in the `prange` checker, and the SPIR-V writer for the kernel subset
   (about 4 weeks).
4. Reductions in the GPU tree, bounds checks, Philox, and the maths functions (about 2 weeks).
5. Documentation and the ownership sweep's new kind (about 2 weeks).

That is about 12 weeks, the row's estimate. The Metal row reuses steps 2 to 4 and adds its writer
and runtime calls.

## Appendix: reproducing the spike

On Ubuntu 24.04, with the packages `mesa-vulkan-drivers`, `libvulkan-dev`, `spirv-tools`,
`vulkan-tools` and `llvm-20`, from the spike folder:

```text
gcc -O2 -o host host.c -lvulkan
llc-20 -O2 -filetype=obj saxpy.ll -o saxpy.spv         # LLVM 20, f32 typed buffers
spirv-val --target-env vulkan1.3 saxpy.spv
./host saxpy.spv texel 1000000
spirv-as --target-env vulkan1.3 saxpy64.spvasm -o saxpy64.spv   # f64, written by hand
./host saxpy64.spv storage64 1000000
llc -O2 -mcpu=sm_70 saxpy_nv.ll -o saxpy.ptx               # NVIDIA PTX, LLVM 18
```

`vulkaninfo --summary` should name `llvmpipe` as the device. The host program prints the device,
whether it has `f64`, and the worst relative error against the same sum computed on the CPU.
