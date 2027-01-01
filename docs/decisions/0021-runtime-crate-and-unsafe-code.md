# 0021. The runtime is one Rust crate of its own kind, the only one outside a backend allowed `unsafe`

Status: Accepted
Date: 2026-11-07
Roadmap: 1.12

## Context

Roadmap item 1.12 is the runtime: the code linked into every compiled program, beside the
program's own. The design plan asks for "an allocator shim over the system `malloc`, a panic
handler with backtraces in debug builds, bounds-check and overflow-trap intrinsics, and a thread
pool for `prange`, started on first use", in a runtime "as small as C's".

Three things about it are hard to change once the backend (1.10) and the driver (1.11) are built
around it, and they cross crates, so they get a record (`CONTRIBUTING.md` rule 7). None of them
changes what a user writes.

1. **`unsafe` code.** The workspace forbids `unsafe` in every crate, and `CONTRIBUTING.md` rule 4
   says the runtime is a crate that gets an exception through a decision record. It cannot avoid
   one: functions called from machine code take raw pointers, exporting a function under a fixed
   C name is itself an `unsafe` attribute in Rust 2024, the system allocator is an `unsafe`
   interface, and a thread pool that runs a body on threads that outlive one call must assert
   that the body may be shared. The question is how to allow it without weakening the rule for
   every other crate.
2. **Where the runtime sits in the crate architecture.** It is not part of the compiler: it ends
   up in the user's program, not in `baryon`. None of the five kinds in
   [`docs/architecture.md`](../architecture.md) fits. A `foundation` crate may be used by every
   compiler crate, so the compiler could come to depend on the runtime, and the runtime could
   come to depend on `source` or `diagnostics`, putting compiler code into every program.
3. **How compiled code reaches it, and in what language it is written.** Options considered:
   - **C**, compiled by the driver with the system C compiler. Small, and the natural language
     for a `malloc` shim, but it brings a second language, a second toolchain on every machine
     that builds the compiler, and no thread pool or tests without writing them from nothing.
   - **LLVM IR emitted by the backend** for every program. No library to link, but the thread
     pool and the panic printer would be written as code that writes code, untested by
     `cargo test`, and duplicated again for the Cranelift backend (2.1).
   - **A Rust crate built as a static library**, exporting C functions. One language and one
     toolchain, `cargo test` and doc tests for every function, and the standard library's
     threads, locks and system allocator.

## Decision

### A Rust static library, called through C functions

The runtime is the crate `runtime`, built as a static library (`libruntime.a`) as well as a Rust
library for its own tests. The driver links the archive into each program (1.11). Compiled code
calls it only through functions exported with C names and the C calling convention, every name
starting `baryon_rt_`; the backend declares each with the signature the crate documents and calls
it by name. The first set:

| Function | Job |
| --- | --- |
| `baryon_rt_allocate(bytes, align, location)`, `baryon_rt_deallocate(pointer, bytes, align)` | Heap memory from the system allocator. Zero bytes allocate nothing |
| `baryon_rt_allocate_array(count, element_size, align, location)` | An IR `NewArray`: checks the length is not negative and the size fits, then allocates |
| `baryon_rt_allocate_zeroed_array(count, element_size, align, location)` | The same for an IR `ZeroedArray`, with every byte zero (added 2026-12-23 with roadmap 1.13.33) |
| `baryon_rt_panic(message, length, location)` | A panic whose message compiled code wrote: overflow, division by zero, a failed `assert` |
| `baryon_rt_panic_index(index, dimension, length, location)` | An `IndexInBounds` check that failed (decision 0010) |
| `baryon_rt_panic_length_mismatch(dimension, expected, found, location)` | A `SameLength` check that failed |
| `baryon_rt_panic_slice(start, stop, dimension, length, location)` | A `SliceInBounds` check that failed (added 2026-11-09 with roadmap 1.9.16) |
| `baryon_rt_panic_reshape(size, elements, location)` | A `ReshapeSize` check that failed (added 2026-12-05 with roadmap 1.14.8) |
| `baryon_rt_panic_unpack(expected, found, location)` | An `UnpackLength` check that failed (added 2026-12-23 with roadmap 1.9.428) |
| `baryon_rt_panic_stepped_slice(expected, found, location)` | A `SteppedSliceLength` check that failed (added 2026-12-23 with roadmap 1.7.55) |
| `baryon_rt_panic_item(value, length, location)` | An `ItemPresent` check that failed: a value that `xs.remove` or `xs.index` did not find (added 2026-12-23 with roadmap 1.7.58) |
| `baryon_rt_panic_element(element, length, location)` | An `ElementPresent` check that failed (added 2026-12-23 with roadmap 1.7.97) |
| `baryon_rt_chunk_count(iterations)`, `baryon_rt_parallel_for(iterations, body, context)` | A `prange` loop on the thread pool, in fixed chunks |
| `baryon_rt_sort_keys_piece(text, start)`, `baryon_rt_sort_keys_alike(first, second, most)` | Six bytes of a text as a number, and how many bytes two texts begin with that are the same, for the library's sort of many texts (added 2026-12-24 with roadmap 1.7.140) |
| `baryon_rt_datetime_iso_letter(text, at)` | One byte of a text, for the library's reading of dates (added 2026-12-24 with roadmap 1.7.145) |
| `baryon_rt_sin_f64(x)`, `baryon_rt_sin_f32(x)` and the same for 16 more mathematical functions, and `baryon_rt_sin_and_cos_f64(x)` | Correctly rounded mathematics, the same bits on every platform (added 2026-12-23 with roadmap 1.13.25). The one `unsafe` in it calls the copy of a function compiled for fused multiply-add, after checking that the processor has it |
| `baryon_rt_exp_f64x8(results, first, second, third, fourth, needed)` and the same for `log`, `log2`, `log10`, `sin`, `cos`, `sin_and_cos`, `asin` and `atan`, and `baryon_rt_pow_f64x8`, `baryon_rt_atan2_f64x8` and `baryon_rt_hypot_f64x8` with four more registers for the second numbers before `needed` | The function of eight numbers, two in each register, for a loop compiled code runs eight iterations of at once: the same bits as eight calls, for the numbers whose bit `needed` has set (added 2026-12-23 with roadmap 1.13.26; `needed` and the sine with the cosine with 1.13.31; `pow` with 1.13.28; `atan`, `atan2` and `hypot` with 1.13.42; the logarithms with 1.13.44). Its `unsafe` blocks call code compiled for AVX2, after checking that the processor has it, or for NEON, which every arm64 processor has, and move eight floats between registers and an array |
| `baryon_rt_hashlib_sha256(state, data, start, blocks)` | Blocks of `hashlib.sha256` by the processor's own SHA-256 instructions, or 0 where it has none and the library does the rounds in Baryon (added 2026-12-24 with roadmap 1.7.138). Its `unsafe` blocks read the two array headers and the bytes they describe, after checking their lengths, and call code compiled for the instructions, after checking that the processor has them |
| `baryon_rt_hashlib_sha1(state, data, start, blocks)`, `baryon_rt_hashlib_sha512(state, constants, data, start, blocks)` | The same for `hashlib.sha1`, and for `hashlib.sha512` on every processor, as Baryon has no sum of two `u64`s that may pass their range (added 2026-12-24 with roadmap 1.7.146) |

A `location` is a pointer to a constant the backend emits per check: file name, line and column,
in C layout. The success path of a check carries no location work.

The exported functions are an internal interface between two parts of one compiler release, not
a stable ABI. They change with the backend in the same pull request when they need to.

### Panics print, then exit with status 101

A panic prints `panic: <message>` and `  --> <file>:<line>:<column>`, the form compiler
diagnostics use, to standard error, and exits with status 101. Status 1 is already taken by an
error that reaches the end of `main` (the reference, "Errors"), and 101 is what Rust programs use
for a panic, so scripts can tell a bug from a reported failure. The runtime never unwinds:
panics cannot be caught (decision 0005), so there is nothing to unwind to. When threads of a
parallel loop panic at once, the first prints and exits; the rest stop where they are.

Backtraces in debug builds are a later slice (1.12.3). They need the debug information the
backend does not emit yet.

### `prange` chunks depend only on the iteration count

A loop of `n` iterations is split into `min(n, 1024)` contiguous chunks, as evenly as integers
allow. The thread pool runs them in any order, but their boundaries never depend on the number
of threads, which is what makes a parallel floating-point reduction give the same bits on every
machine (the reference, "Reproducible reductions"). Compiled code keeps one partial result per
chunk and combines them in a fixed tree after the loop. The pool has one worker per core but one,
started by the first loop with more than one chunk; the calling thread works too, and runs every
chunk itself when there are no workers. 1024 chunks is eight per thread on a 128-core machine,
for load balance, at one atomic addition per chunk. The number changes the last bits of
reductions, so it changes only with a benchmark that justifies it (roadmap 0.3).

### A new crate kind, `runtime`

`docs/architecture.md` gains a sixth kind. A `runtime` crate may depend only on other `runtime`
crates; only `application` crates (the driver, to find the archive) and `tooling` may depend on
one. `cargo xtask check-architecture` enforces both directions. The backend, an implementation,
cannot depend on the runtime: it knows the functions by their documented names, and a test in
an application crate will check that the two agree once the backend exists.

### `unsafe` is denied, not forbidden, in the runtime, and allowed one item at a time

The runtime does not inherit the workspace lint table, because `forbid` cannot be relaxed by an
attribute. It copies the table with `unsafe_code = "deny"` instead, plus three lints of its own:

- each item that uses `unsafe` allows it with `#[allow(unsafe_code, reason = "...")]`, so a
  reader sees the reason where the code is, and `clippy::allow_attributes_without_reason`
  rejects an allow without one;
- `clippy::undocumented_unsafe_blocks`: every `unsafe` block and `unsafe impl` carries a
  `// SAFETY:` comment saying why it is sound;
- `clippy::multiple_unsafe_ops_per_block`: each block does one unsafe thing, so each comment
  justifies one thing.

The logic lives in safe functions: chunk geometry, layout arithmetic and message formatting have
no `unsafe` at all. The exported functions are thin wrappers that turn raw pointers into
references under the promise in their `# Safety` section. Every other crate keeps
`unsafe_code = "forbid"`. A backend that needs `unsafe` (the LLVM bindings, 1.10) gets its own
record, not this one.

### The runtime is the one place with global state

`CONTRIBUTING.md` rule 1 forbids global mutable state. The runtime holds exactly one piece: the
thread pool, started once and shared by every loop, because a program has one set of cores and
a pool per loop would start threads on every loop. A panic also uses one flag so that two
threads panicking at once print one message. Both are documented where they are declared.

**Amended 2026-12-23** (card 241, roadmap 4.5.2). There is a second piece: the opened GPU driver,
with its devices, and on each device the kernels already built. A program has one driver, opening
it takes tens of milliseconds and building a kernel takes several, so neither can be done per
loop. It holds nothing more than that and the memory it copies through, and
`crates/runtime/src/gpu/open.rs` documents it.

**Accepted 2026-12-23** by the chief designer, for the preview in 1.0.0 (D.30, roadmap 4.6.6).
Windows add one shared state: the table of open windows by number, behind a lock, in
`crates/runtime/src/window/open.rs`. A `Window` in Baryon holds only its number, because a program
can write any number into one, and an address there would be memory unsafety. (The table came from
the review of the same day; the accepted text had no shared state.) Opening the first one changes
two settings that Xlib and C keep for the whole process: a request the X server refuses no longer
ends the program, and `LC_CTYPE`, the language of typed text, is the person's.
`crates/runtime/src/window/x11.rs` documents both.

**Proposed 2027-01-01** (roadmap 3.30.5), for the chief designer to accept. Connections to other
computers add a table of their own, in the same form as that of windows and for the same reason:
the open connections by number, behind a lock, in `crates/runtime/src/net/open.rs`, with a lock for
each connection, so that a thread that waits for one holds up no other. Beside it lies the system's
OpenSSL ([0060](0060-tls-from-the-operating-system.md)) with the authorities
it trusts, opened when a program makes its first encrypted connection and never before, as the GPU
driver is, because reading some hundred certificates takes about ten milliseconds.
`crates/runtime/src/net/openssl.rs` documents it, and why its `unsafe` blocks are sound.

**Amended 2026-12-24** (roadmap 1.9.2177 and 1.9.2178). The C `main` calls `baryon_rt_start()`
first, which installs the runtime's one signal handler, for the fault that ends a full stack. It
reports calls that went too deep as a panic does, and leaves every other fault to the system. For
its report the runtime's own allocations, not the program's, go through an allocator that
gives the reporting thread memory apart from `malloc`'s. `crates/runtime/src/deep_calls.rs` documents both, and why
a call costs nothing.

## Consequences

- The runtime is tested like the rest of the compiler: unit tests for chunks, layouts and
  messages, a test that runs a panic in a child process and checks its full output and exit
  status, and doc tests that call each exported function. A C program links the archive and
  runs a `prange`-style loop through it today.
- `unsafe` is contained: one crate, each use visible, explained and lint-checked. A reviewer can
  find every unsafe line with one search for `allow(unsafe_code`.
- The size goal is not met yet. Built with the standard library, a stripped C program that
  allocates an array and runs a parallel loop through the runtime is about 380 KB, against the
  design plan's 100 KB for a program that prints a number; most of it is the standard library's
  formatting and thread code. Roadmap 1.12.4 measures it once the driver links real programs and
  decides, with that measurement, between building the standard library with `panic = "abort"`
  and optimizing for size, and a `no_std` runtime over the C library. The interface above does
  not change either way.
- The runtime's lint table is a copy and can drift from the workspace's. The comment above it in
  `crates/runtime/Cargo.toml` says to change both together.
- The thread count follows the machine's cores; there is no setting yet. A way to choose it,
  such as an environment variable, is user-visible, so it is an idea on the roadmap (I.17), not
  part of this record.
- Accumulated arrays in `prange` (1.12.1) build on the same chunks: each chunk adds into its
  blocked private buffer, combined in a fixed tree, as decision 0013 describes.
