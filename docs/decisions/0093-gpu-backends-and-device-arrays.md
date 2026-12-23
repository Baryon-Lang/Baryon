# 0093. GPU arrays: Vulkan first, then Metal, then CUDA, on a device array type with visible copies

Status: Accepted (the chief designer, 2026-12-20)
Date: 2026-12-20
Roadmap: D.28, 4.5.2, 4.5.6, 4.5.7

## Context

Roadmap row 4.5 makes GPU computing a general capability of Baryon's arrays: one device and
kernel interface over several backends, so a program picks the GPU framework it needs and Baryon
is never tied to one GPU architecture (the chief designer, 2026-12-06). D.28 left open which
backends come first, how a program selects one, what happens to `f64` on a backend without it,
and whether device linear algebra and FFT use Baryon's own kernels or the vendors' libraries.

A first answer, [decision 0088](0088-gpu-backends.md), was withdrawn on 2026-12-13 so that study
4.5.1 could inform it. The study (`docs/design/gpu-study.md`, row 4.5.1) built a spike on Mesa's
lavapipe, a Vulkan driver that runs on the CPU, and found:

- Vulkan is the only GPU interface CI can test (card 171 chose lavapipe in CI and no paid GPU
  runner). It runs on NVIDIA, AMD and Intel cards on Linux and Windows, with `f64` where the
  hardware has it.
- Apple GPUs have no `f64`; AstroBaryon's astrometry needs it.
- A copy between host and card moves about 25 GB/s on PCIe 4.0 x16, about 40 ms per gigabyte
  each way, so a program that copies without meaning to loses the GPU's gain.
- A SPIR-V kernel written by hand ran an `f64` loop on lavapipe with results equal to the CPU's,
  bit for bit. LLVM's SPIR-V target has no `f64` buffers before LLVM 21 and cannot mark
  operations that a driver must not fuse.

The study's section 9 proposed an answer, and the chief designer answered cards 195 to 198 on
2026-12-20, each with the recommended option.

## Decision

1. **Vulkan first, then Metal, then CUDA** (card 195). Vulkan is the first backend (row 4.5.2),
   tested in CI on lavapipe. Metal on macOS is second (row 4.5.6), `f32` only, tested by the
   chief designer on his Mac before a GPU pull request merges (card 171). CUDA on Linux is third
   (row 4.5.7), and needs a card on how it is tested before it starts.
2. **Three ways to pick a device, automatic by default**, as decision 0088 proposed and card 195
   keeps. A program that names nothing runs on the best device present, which is never a driver
   that computes on the processor ([0099](0099-parallel-loops-on-a-gpu.md), point 7);
   `gpu.device(name)` picks one in code; `baryon build --gpu vulkan,metal` names the backends
   compiled in, and a build with no `--gpu` compiles in the backends the platform has.
3. **No silent `f64`** (kept from 0088). `f64` on a backend or device without it is a
   `DeviceError` when the array or kernel is made, naming the device. It is never done in `f32`
   and never emulated.
4. **Baryon's own kernels first** (kept from 0088). Array operations, linear algebra and FFT on
   the device are Baryon code compiled by Baryon. A vendor library such as cuBLAS or Metal
   Performance Shaders comes later only in a row of its own, with a benchmark that shows the
   gain.
5. **Device arrays are their own type, and every copy is a call** (card 196). A
   `DeviceArray[T, rank]` is made by a call such as `gpu.to_device(a, device)` and copied back by
   `d.to_host()`; no array moves between host and device by itself. Ownership, borrows and
   `InOut` work on it as on an `Array`. Reading one element of a device array in host code is a
   compile error that suggests `to_host()`.
6. **A GPU reduction uses its own fixed tree** (card 197). Blocks of 256 consecutive iterations
   are summed in a pairwise tree, then the block results in a pairwise tree. The grouping depends
   on the iteration count alone, so a GPU sum gives the same bits on every run and every card. It
   may differ from the CPU's sum in the last bits, as a `simd` sum already may.
7. **`accumulate=` on a device loop is a compile error** in the first backend (card 198). The
   error says it is not built yet and suggests computing each element in its own iteration. A
   later row may add private copies per block combined in a fixed tree, under a record of its
   own ([decision 0013](0013-parallel-accumulation.md) keeps run-to-run atomic order out).
8. **Baryon writes its own kernels' code** (card 198). Vulkan kernels come from a SPIR-V writer
   of Baryon's own, a new implementation crate reading `mir`, and Metal kernels from Metal
   Shading Language text written from the same kernel MIR. CUDA kernels come from the existing
   LLVM backend with its NVPTX target. Each writer's output is checked against the CPU loop's,
   bit for bit.

## Alternatives considered

- **Metal first.** Card 195's second option: the chief designer's Mac first, but nothing in CI
  would test the first backend, and Apple GPUs cannot run `f64` astrometry.
- **CUDA first.** Card 195's third option: NVIDIA only, with no CI test path.
- **One array type with a location, or arrays that move by themselves.** Card 196's other
  options. A location inside `Array` makes every operation check where the array lives and
  makes accidental copies easy; automatic movement hides the cost row 4.5 says users must see,
  and Vulkan does not offer it in general.
- **Exactly the CPU's bits on the GPU.** Card 197's other option: reproducible, but a sum runs
  at a few percent of the card's speed.
- **Waiting for LLVM 21's SPIR-V target.** Card 198's other option: no writer of our own, but
  Vulkan would wait for LLVM 21 on every build machine
  ([decision 0020](0020-llvm-backend-emits-text.md) promises LLVM 17 and up), and a driver
  could still fuse operations and change results.

## Consequences

- **What users get.** GPU arrays tested in CI from the first backend, with `f64` on cards that
  have it, results that repeat on every run and card, and every copy visible in the source.
- **On a Mac,** GPU arrays are `f32` until the hardware changes; `f64` work stays on the CPU
  there, and the GPU reference page says so plainly.
- **New code.** A SPIR-V writer and a Metal text writer, each an implementation crate reading
  `mir`, beside `llvm_backend`; the runtime's calls into the Vulkan, Metal and CUDA drivers come
  under [decision 0089](0089-system-libraries-hidden-from-users.md), whose three safety cards
  (declarations, boundary types, linking) are still owed before row 4.5.2 writes code.
- **Not decided here.** Whether the same backend draws for the graphics rows (4.6.7) stays with
  D.31. How CUDA is tested is a card before row 4.5.7 starts.
