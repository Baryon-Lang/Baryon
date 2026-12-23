# 0099. A `prange` loop over device arrays runs on the GPU

Status: Accepted (the chief designer, 2026-12-23, cards 242, 245 and 246)
Date: 2026-12-23
Roadmap: 4.5.2

## Context

[Decision 0093](0093-gpu-backends-and-device-arrays.md) made `DeviceArray` a type of its own and
every copy between host and device a call. It did not say which loops run on the GPU, what their
bodies may hold, or what a program sees when a loop there goes wrong. The study
([`gpu-study.md`](../design/gpu-study.md), sections 5 to 7) proposed rules for each.

A loop on the GPU meets a failure that no loop on the host has: the device itself can fail. It may
lack `f64`, run out of memory, or be reset by its driver while the loop runs. Every other call on
a device already raises `DeviceError` for these.

## Decision

1. **A `prange` loop runs on the GPU when its body uses a device array.** No new word marks it.
   The arrays already say where the work is, and a word that could disagree with them would be a
   new mistake to make.
2. **A body uses arrays of one side only.** A device array and an ordinary `Array` in one body
   is a compile error that suggests `gpu.to_device`.
3. **The body holds numbers, `bool`, `Fixed` arrays, and structs and tuples of those.** Text,
   lists, dicts, making an array, printing and files are compile errors there. It may call
   functions that keep the same rules, with no recursion, no function passed as a value and no
   `try`. A number the body reads from before the loop is copied in when the loop starts.
4. **A bug in the body panics when the loop ends.** An index out of range, an overflow or a
   failed `assert` stops the program with the usual message and source line.
5. **`DeviceError` carries a `kind`**, as `OSError` does, with four values: no device, out of
   memory, not supported (such as `f64` on a device without it), and device lost.
6. **The loop can raise `DeviceError`.** It counts as a call that can raise, so the function that
   holds it declares `Raises[..., DeviceError]` or handles it with `try`.
   - When the loop could not start, for want of memory or of support, nothing ran and every array
     is as it was.
   - When the device was lost, everything on it is gone. Every later call on it, `to_host()`
     included, raises device lost. Dropping its arrays is still fine.

7. **A driver that computes on the processor is used only when asked for** (card 246). Point 2 of
   0093 gives a program that names nothing the best device present. Such a driver does not count
   as one: without a real GPU, that program gets a `DeviceError` of kind no device, whose message
   names the driver and says how to use it. That is `gpu.device(name)`, or the environment
   variable `BARYON_GPU`, which names the device of a program that names none.

Six details (card 245):

- **One loop uses the arrays of one device.** Arrays on two devices raise `DeviceError`, not
  supported, when the loop starts. Which device an array is on is known only at run time.
- **A device is asked for by its exact name.** The second of two equal cards has ` #2` at the end
  of its name, in the order the driver lists them, which Vulkan does not promise to keep.
- **Enums** are allowed as elements and as values in a body, beside what point 3 lists.
- **When several iterations fail, the panic names one of them,** and which may differ from run to
  run. Naming the first would mean finishing every iteration before it.
- **A long loop runs as many short pieces,** so that no driver resets the card. A piece is sized
  by how long the last one took, always a multiple of 256 iterations, and the result has the same
  bits however the loop is cut. One iteration that takes seconds can still lose the device.
- **Memory that runs out partway is a lost device.** The loop has all its own memory, its kernel
  and every feature it needs before its first piece runs, so this is left to a driver that runs
  out of memory of its own. The arrays are then half changed. The message names the cause, and
  the device is not used again, which is stricter than needed and can be loosened.

## Alternatives considered

- **Use a software driver when there is nothing better** (card 246's other option). Every program
  would run everywhere. But Mesa's comes in one package with the drivers of real cards, so it is
  on machines whose owner never asked for it, and a loop over pairs of particles ran about 13
  times slower on it than the same `prange` without a GPU (one rough measurement, 4 cores).

- **The program stops when the device fails** (card 242's second option). Signatures would be
  shorter, but a panic cannot be caught ([decision 0005](0005-error-handling.md)), so a lost card
  would end a run that has recent results on the host.
- **Mark such loops, `prange(n, device=d)`** (its third option). A reader would see the word, but
  the arrays already say it.

## Consequences

- One loop serves both sides: the same body over `Array` runs on the processor's cores, and over
  `DeviceArray` on the GPU.
- This is the first loop statement that can raise. A function that only holds such a loop has to
  declare it.
- A sum on the GPU has its own fixed order (0093, point 6), so it may differ from the processor's
  in the last bits. Everything else in a body gives the same bits, but for numbers smaller than
  the smallest normal one, which a GPU may round to zero
  ([the reference](../reference/gpu.md#exactness)).
- The rules can be loosened later without breaking a program: each says no to something.
- **Not decided here:** `prange(n, device=d)` for a loop that uses no array.
