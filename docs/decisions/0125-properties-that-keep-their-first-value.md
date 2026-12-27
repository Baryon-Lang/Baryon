# 0125. A `@cached_property` keeps the value of its first read

Status: Accepted (the chief designer, 2026-12-27)
Date: 2026-12-25
Roadmap: 1.7.168

## Context

A `@property` stores nothing: each read runs the method again
([decision 0083](0083-read-only-properties.md), point 3). So a class with many expensive measurements
has two bad choices. It can measure everything when it is made, which is what `SourceCatalog` and
`ApertureStats` of Photutils-Baryon do, or measure again at every read.

Photutils does neither. It marks 95 properties of its `ApertureStats` file, and 144 of its catalog
file, as computed at the first read and then kept. A program that reads three of them pays for
three. In Baryon it pays for all: with 18,000 sources on one core `SourceCatalog` takes 0.65 s
where Photutils takes 0.40. Six attempts to make the measurements themselves faster gained nothing
that can be told from noise. The 29 adaptive moments Photutils 3.2.0 adds would make every catalog
about 30% slower, read or not.

Baryon cannot do the same with what it has. A property that fills a field needs
`self: InOut[Self]`, and then a catalog that is only borrowed cannot be asked.

Python spells it `functools.cached_property`. Its value goes stale when another attribute changes,
and it has no lock: four threads that read it first at the same time compute it four times.

## Decision

1. **Writing one.** A method of a struct decorated `@cached_property`, taking only `self` and
   declaring its return type, is a property that runs at its first read, or never. The struct keeps
   the value. The name comes from Python's import, `from functools import cached_property`.

   ```python
   class Spectrum(Struct):
       flux: Array[f64, 1]

       @cached_property
       def cleaned(self) -> Array[f64, 1]:
           return self.flux - self.flux.mean()
   ```

2. **Who may read it.** Whoever may read a field: a read needs only a borrow, also while others
   borrow the same struct. Filling the slot is the one write that goes through a shared borrow.
   Nobody can see it, but for the time it takes and what the method prints. Each slot is memory of
   its own beside the struct, so the compiler may still assume that a borrowed struct does not
   change.

3. **A read lends the value.** It is part of the struct, as a field is, and copies nothing. It
   cannot be changed or moved out; `.copy()` gives one to keep. While it is lent, no field of the
   struct can be changed: the compiler refuses the call or the loop that would.

4. **A change drops it.** Changing any field of the struct, or part of one, empties every slot, and
   the next read computes again. The value is never out of date. This differs from Python on
   purpose.

5. **Threads.** In a `prange` any thread may read it. Those that find the slot empty at the same
   time each compute the value; the first to finish is kept and the others drop theirs. No thread
   waits for another, so a property that runs a `prange` of its own cannot deadlock. Reading it
   once before the loop computes it once.

6. **`copy()` starts empty**, and so does a struct the constructor makes. `print` leaves kept
   values out, so what it writes does not depend on what was read before; a struct's `==` is a
   method its author writes, and compares what that method names.

7. **One that raises** follows [decision 0098](0098-properties-that-raise.md). An error is not
   kept, and the next read tries again.

8. **Not on a `Copy` struct**: a compile error, since two copies made bit by bit would own one
   value.

## What it costs

Measured with the prototype of [#2583](https://github.com/Baryon-Lang/Baryon/pull/2583):

| Who pays | What |
| --- | --- |
| A program with no kept property | Nothing: a program of thirteen kinds of aperture compiles to the same 284,839 instructions |
| Each kept property of a struct | 24 bytes in the struct, and about 10 ns for a small allocation when it is made |
| A read | One test: an element of a kept array in a loop takes 1.0 ns, of a field 0.6 |
| A write to a field of such a struct | One test for each write: `s.data[i] += 1.0` in a loop takes 1.9 ns, without a kept property 0.2. Filling a local array first and storing it once avoids it |
| Memory | The value, from its first read until the struct changes or goes away |

And what `SourceCatalog` gains with four of its measurements kept (Kron, flags, windowed and
quadratic centroids), 18,000 sources, the same numbers printed:

| A program that reads | 1.0.0, 1 core | Kept, 1 core | Photutils 3.2.0 | 1.0.0, 4 cores | Kept, 4 cores |
| --- | --- | --- | --- | --- | --- |
| Kron flux, centroid, width | 0.69 s | 0.41 s | 0.40 s | 0.26 s | 0.19 s |
| Thirteen measurements | 0.83 s | 0.84 s | | 0.31 s | 0.32 s |

## Alternatives considered

- **`@property` with `self: InOut[Self]`**, filling a field by hand. No new rule about borrows, but
  a catalog could then be read only where it may be changed: not through a plain parameter, and
  not in a `prange`. Every class would need a field and code for each property.
- **The caller names what to measure**, `SourceCatalog(..., measure=["flux"])`. It needs no change
  to the language. But no Photutils program says so, so each stays slow until someone edits it, and
  a property that was not named has to fail.
- **Python's rule, where a kept value goes stale.** Writes to a field would cost nothing more. But a
  wrong number that nobody sees is what this language is meant to prevent.
- **A lock around the first computation**, so it runs once whatever the threads do. A property that
  starts a `prange` while other threads of the pool wait on its lock can then stop the program
  for good.

## Consequences

- **A program written for Photutils pays only for what it reads**, without a change.
- **A read may take long**, and the constructor less: the time moves to the first read. A method
  that prints or warns does it then, and in a `prange` perhaps more than once.
- **Memory.** A value once read stays until the struct changes or goes away.
- **Programs for 1.0.0 keep their meaning.** `@cached_property` is a compile error there. The
  catalog's public properties go on giving copies.
- **Later work.** Data frames and arrays of text as kept values, and
  emptying the slots once before a loop that writes a field rather than at each element.
