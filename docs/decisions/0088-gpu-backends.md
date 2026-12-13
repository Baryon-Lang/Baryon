# 0088. GPU arrays run on Metal and CUDA first, then Vulkan, chosen automatically by default

Status: Accepted
Date: 2026-12-13
Roadmap: D.28, 4.5.2, 4.5.5

## Context

Roadmap row 4.5 makes GPU computing a general capability of Baryon's arrays: one device and
kernel interface over several backends, so a program picks the GPU framework it needs and Baryon
is never tied to one GPU architecture (the chief designer, 2026-12-06). D.28 left four choices
open: which backends come first, how a program selects one, what happens to `f64` on a backend
without it, and whether device linear algebra and FFT use Baryon's own kernels or the vendors'
libraries.

The black hole study behind rows 4.6 recommended an answer to each. The facts it rests on:

- Apple GPUs have no `f64`: the Metal Shading Language has no `double` type. WebGPU's shader
  language has none either. Vulkan has `f64` as an optional feature.
- AstroBaryon's astrometry needs `f64`: in `f32`, a frame transform errs by about 10
  milliarcseconds.
- Consumer NVIDIA cards run `f64` at about 1/64 of their `f32` speed; data-centre cards run it
  at full rate.
- Julia's KernelAbstractions.jl, the closest model for a compiled language with one LLVM
  pipeline per backend, selects the backend from the array type and a backend object.

On 2026-12-13 the chief designer put the first GPU rows into release 0.5.0 and answered card 172
with "Accept the study's plan now", deciding D.28 before the GPU study (4.5.1) runs. The card
stated the four points below as they are written here, so the answer approves them.

## Decision

1. **Metal and CUDA first, then Vulkan.** Metal on macOS arm64 is the first backend (row 4.5.2,
   in 0.5.0). CUDA on Linux x86_64 is the second (row 4.5.5, after 0.5.0). Vulkan follows, with
   a row of its own.
2. **Three ways to select a backend, automatic by default.** A program that names nothing runs
   on the best device the machine has. A build flag names the backends compiled in, and code
   can name a device. All three work together.
3. **No silent `f64`.** An `f64` array or kernel on a backend without `f64`, such as Metal, is
   an error that names the backend. It is never quietly done in `f32` or emulated.
4. **Baryon's own kernels first.** Device array operations, linear algebra and FFT are Baryon
   kernels compiled by Baryon. Vendor libraries such as cuBLAS or Metal Performance Shaders may
   come later, each in a row of its own with a benchmark that shows the gain.

How the GPU backends are tested is card 171's answer (2026-12-13), recorded in row 4.5.2: CI
tests any Vulkan backend on Mesa's lavapipe, a Vulkan driver that runs on the CPU, and the chief
designer runs the Metal tests on his Mac before a GPU pull request merges. No paid or
self-hosted GPU runner is used.

## Consequences

- On a Mac, GPU arrays are `f32`. Astrometry and other `f64` work stays on the CPU there, and
  the GPU reference page says so plainly.
- The Metal backend generates Metal Shading Language source, or Apple's LLVM-based AIR format,
  which Apple does not document. CUDA uses LLVM's NVPTX target, and Vulkan SPIR-V, an LLVM
  target since 2025. The GPU study (4.5.1) chooses among these without changing this record.
- CI checks no GPU backend until Vulkan lands: Metal is tested by hand, and CUDA has no test path
  yet. Row 4.5.5 says so, and a test path for CUDA is a decision for the chief designer.
- The study 4.5.1 still runs, for where arrays live, ownership across host and device, and which
  loops become kernels. Any change it proposes to the four points above comes back by card.
- The runtime's calls into the Metal and CUDA drivers come under
  [decision 0089](0089-system-libraries-hidden-from-users.md).
