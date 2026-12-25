# Correctly rounded mathematics functions: a study

Roadmap row 1.13.24. The [AstroBaryon performance target](astrobaryon-performance-target.md)
raised the question, and the chief designer answered "Study it first" (card 156, 2026-12-09).
This study answers it with measurements. AstroBaryon's validation rule stays as it is until the
chief designer decides the questions at the end.

**Correctly rounded** means a function returns the floating-point number nearest to the exact
mathematical result. There is only one such number, so every correctly rounded implementation,
on every processor and operating system, returns the same bits. A **ulp** (unit in the last place)
is the gap between two neighbouring floating-point numbers; glibc's and Apple's functions are
accurate to within about one ulp, but not always the nearest one.

## Summary

- **The platform's maths already gives different bits on different machines.** glibc picks
  faster code on processors with fused multiply-add (FMA), and that code rounds differently for
  0.03 to 0.08% of inputs. NumPy uses its own AVX-512 routines for `exp`, `arcsin`, `arccos`,
  `arctan2` and `power` where the processor has AVX-512, and those differ from glibc for 4 to 9%
  of inputs. Apple's functions differ again: the ERFA port's tests already allow 2 ulps on macOS.
  So "bit for bit with AstroPy on Linux" holds only when the test machine has the same processor
  features as the one that recorded the reference.
- **Correct rounding makes results the same everywhere**, and costs little. LLVM's C library has
  correctly rounded `sin`, `cos`, `atan2`, `exp`, `log`, `pow`, `asin` and `atan`, verified here
  against MPFR on 200,000 inputs each. With FMA they are faster than glibc for `sin`, `cos`,
  `atan2`, `exp`, `asin` and `atan` (0.54 to 0.75 of glibc's time) and slower for `log` (1.3) and
  `pow` (1.8). In a Baryon loop of sines, cosines and arctangents the whole loop took 1.35 times
  as long; ERFA's large routines took the same time within the machine's noise. These figures are
  for random arguments; [the corrected ones](#corrected-figures-2026-12-23) are less kind.
- **Exact validation survives.** pyerfa, run with the correctly rounded functions loaded in place
  of glibc's, gives the same bits as ERFA built against them, for every routine tested. Recording
  AstroPy's reference values that way keeps the bit-for-bit check and makes it independent of the
  machine.
- **What changes**: 0.1 to 1.5% of ERFA calls give a result that differs in the last bit or two
  from stock pyerfa, never by more than about 10⁻¹⁵ of the value. That is the accuracy gain too:
  it is real but tiny. The gain that matters is reproducibility.
- **Recommendation**: make Baryon's mathematics functions correctly rounded by default, through a
  Rust port of LLVM libc's functions in the runtime (row 1.13.25), and re-record AstroBaryon's
  reference values with correctly rounded maths (row 3.31.3). Build vectorised versions (row
  1.13.26) only when a benchmark shows a stage bound by them.

## What was measured

One shared Linux x86-64 cloud container: 4 cores of an Intel Xeon with AVX-512, glibc 2.39,
Python 3.13.18, NumPy 2.5.5, pyerfa 2.0.1.5, clang, ERFA 2.0.1 from source, LLVM libc from the
`llvm-project` repository at commit `29eda89` (2026-12-09), MPFR through `gmpy2` as the exact
reference. Timings move 10 to 20% from run to run on this machine. The scripts are in the
project files under `astrobaryon-performance/correct-rounding/`. Apple's library was not
measured: no macOS machine was available.

### How often results are not correctly rounded

200,000 random inputs per function. "glibc" is Python's `math` module, which calls glibc.

| Function | Inputs | glibc wrong | NumPy wrong (AVX-512) |
| --- | --- | --- | --- |
| `sin` | −10 to 10 | 260 (0.13%) | 260, the same as glibc |
| `cos` | −10 to 10 | 302 (0.15%) | 302, the same as glibc |
| `tan` | −1.5 to 1.5 | 499 (0.25%) | 769 |
| `asin` | −1 to 1 | 322 (0.16%) | 16,798 (8.4%) |
| `acos` | −1 to 1 | 140 (0.07%) | 18,848 (9.4%) |
| `atan` | normal, σ = 3 | 203 (0.10%) | 126 |
| `atan2` | normal, σ = 3 | 189 (0.09%) | 14,663 (7.3%) |
| `exp` | −700 to 700 | 166 (0.08%) | 9,198 (4.6%) |
| `log` | e⁻⁵⁰ to e⁵⁰ | 4 | 7 |
| `log10` | e⁻⁵⁰ to e⁵⁰ | 4,151 (2.1%) | 21 |
| `pow` | 0.1 to 10, power −20 to 20 | 157 (0.08%) | 10,692 (5.3%) |
| `sinh` | −5 to 5 | 52,290 (26%) | 2,031 |
| `cbrt` | −1000 to 1000 | 89,834 (45%) | 1,170 |

Every wrong result is one ulp away from the right one. With NumPy's AVX-512 routines turned off
(`NPY_DISABLE_CPU_FEATURES`), NumPy gives glibc's results exactly, so NumPy's answers depend on
the processor. With glibc's FMA code turned off (`GLIBC_TUNABLES=glibc.cpu.hwcaps=-FMA,-AVX2`),
glibc changes 55 to 155 of 200,000 results for `sin`, `cos`, `exp`, `atan2`, `pow`, `asin` and
`atan`, so glibc's answers depend on the processor too.

LLVM libc gave the correctly rounded result for all 200,000 inputs of `sin`, `cos`, `exp`,
`log`, `asin`, `atan`, `atan2` and `pow` when compiled for plain x86-64. Compiled with FMA
(`-march=x86-64-v3`), its `atan` was wrong for 11,052 inputs (5.5%), so that function is not
correctly rounded in this snapshot; every other function stayed exact. A port must test every
function against MPFR on both kinds of processor, not take the library's word.

### Speed of one call

Nanoseconds per call over 20 million inputs, best of 3.

| Function | glibc | LLVM libc, plain x86-64 | LLVM libc with FMA |
| --- | --- | --- | --- |
| `sin`, 0 to 2π | 19.0 | 20.8 (1.09) | 14.6 (0.71) |
| `cos`, 0 to 2π | 18.9 | 21.0 (1.12) | 11.5 (0.60) |
| `atan2` | 33.3 | 28.5 (0.86) | 17.6 (0.54) |
| `exp` | 10.5 | 8.5 (0.80) | 7.9 (0.57) |
| `log` | 5.2 | 9.4 (1.80) | 10.8 (1.30) |
| `pow` | 19.3 | 47.4 (2.45) | 26.7 (1.80) |
| `asin` | 20.7 | 25.9 (1.26) | 14.8 (0.65) |
| `atan` | 14.9 | 24.8 (1.67) | 13.9 (0.75) |

glibc chooses its FMA code at run time; Baryon compiles for plain x86-64, so a correctly rounded
runtime needs the same run-time choice to reach the last column. On arm64, including Apple's
processors, FMA is always present.

### In whole programs

- **A Baryon loop**: ICRS to Galactic for a million positions in one fused pass (two sines, two
  cosines, two arctangents and a square root each), with the correctly rounded functions loaded
  in place of glibc's: 0.077 to 0.108 s with glibc, 0.110 to 0.137 s with FMA (about 1.35
  times), 0.175 to 0.185 s without (about 2.2 times). The checksum was the same.
- **ERFA's routines**, built once against glibc and once against the correctly rounded functions
  with FMA: `nut00a`, `epv00`, `pnm06a`, `dtdb` and `apco13` took the same time within the
  machine's noise. Without FMA they took 1.5 to 2 times as long.
- **Bits changed** by correct rounding, over 100,000 calls of each ERFA routine: `nut00a` 0.26%,
  `epv00` 0.53%, `pnm06a` 0.99%, `dtdb` 0.13%, `apco13` 1.53%, `atco13` 1.32%, `c2s` 0.47%,
  `sepp` 0.49% of calls had an output that changed. The largest change on an output near 1 was
  about 10⁻¹⁵ of its value.
- **Validation**: pyerfa run under `LD_PRELOAD` of a library exporting the correctly rounded
  functions under libm's names gave exactly the bits of ERFA built against them, for `nut00a`,
  `epv00`, `pnm06a`, `dtdb` and `c2s`, and differed from stock pyerfa in 134 to 3,272 values.

### Corrected figures, 2026-12-23

The runtime's own functions (row 1.13.25), timed in Baryon release programs over 100,000
elements on a Xeon at 2.10 GHz, show that the figures above flatter the new functions in three
ways.

- **The study timed random arguments only.** glibc's trigonometric functions branch on the
  argument, so they are up to three times faster when it rises smoothly, as a time series or a
  grid does. The new functions take the same time for both.
- **`exp` was timed over -700 to 700.** Over -10 to 10 glibc takes 5.4 ns and not 10.5.
- **`f32` was not timed.** glibc has shorter functions for it. With short steps of their own the
  new `sin` takes 1.6 times as long, `exp` and `pow` 2.0, `log` 2.4 and `atan2` 0.86.

New time over glibc's, with FMA; below 1 is faster:

| Function | Study | Random arguments | Rising arguments |
| --- | --- | --- | --- |
| `sin` | 0.71 | 0.50 | 1.31 |
| `cos` | 0.60 | 0.55 | 1.26 |
| `atan2` | 0.54 | 0.60 | 1.13 |
| `exp` | 0.57 | 1.12 | 1.10 |
| `log` | 1.30 | 1.14 | 1.12 |
| `pow` | 1.80 | 1.28 | 1.29 |
| `asin` | 0.65 | 0.72 | 1.92 |
| `atan` | 0.75 | 1.09 | 2.07 |

`hypot`, which the study left out, takes 0.35 times as long as glibc's for random arguments and 1.54
for rising ones, with FMA. glibc's is wrong in the last place for 0.6% of random arguments. Python's
own `math.hypot` was right for all of 100,000, so here Baryon comes to agree with Python.

In whole programs, with FMA: the ERFA routines take 0.82 to 1.04 times as long, ICRS to AltAz 1.10
and ICRS to Galactic 1.18. The survey catalog pipeline takes the same time. The time series
pipeline takes 1.21 times as long on one core and 1.13 on four, nearly all of it in UTC to TDB, a
sum of 787 sines a row at times that rise smoothly. Without FMA the ERFA routines take 1.14 to 1.54
times as long and the time series 1.71. LLVM also stops vectorising the arithmetic around a call of
`exp`, since it does not know the new function: such a loop took 1.31 to 1.42 times as long.

Row 1.13.26 wins both back. The compiler calls functions of eight numbers in loops of `exp`, `sin`
and `cos`, whose results have the same bits: the prototype gave no different result in 3.7 billion
comparisons with the functions of one number. On one core of a 2.3 GHz Xeon with FMA, in
nanoseconds a value:

| | glibc | Row 1.13.25 | With row 1.13.26 |
| --- | ---: | ---: | ---: |
| A Gaussian, `exp` in light arithmetic | 3.97 | 5.22 | 1.64 |
| `exp` in heavy arithmetic | 3.98 | 5.84 | 2.16 |
| A sum of `exp`, added in order | 3.97 | 4.69 | 1.53 |
| `sin` | 4.82 | 7.38 | 2.43 |

The time series pipeline, 200,000 rows on one core, takes 1.55 s with glibc, 1.77 with row 1.13.25
and 1.18 with both; 500,000 rows on four cores take 1.11, 1.25 and 0.87.

Row 1.13.28 adds `pow`, measured on the same processor: a constant power takes 7.4 nanoseconds in a
loop and 13 one at a time, and `exp` of a power 9.4 to 11 against 24 to 37.

Row 1.13.42 adds `atan`, `atan2` and `hypot`, in nanoseconds a value for loops of 16 to a million
values on the same kind of processor:

| | One at a time | Eight at a time |
| --- | --- | --- |
| `atan(y)` | 10.4 to 11.8 | 3.9 to 4.1 |
| `atan2(y, x)` | 12.7 to 14.3 | 4.2 to 4.5 |
| `hypot(y, x)` | 5.7 to 6.1 | 1.8 to 2.2 |

Row 1.13.44 adds `log`, `log2` and `log10`: 2.1 to 2.3 nanoseconds in a loop over a thousand values
and 4.0 to 4.5 one at a time.

Row 4.7.48 adds `asin`: 4.3 to 5.1 nanoseconds eight at a time and 7.4 to 10.5 one at a time.

## What it buys and what it costs

| | Today | Correctly rounded |
| --- | --- | --- |
| Linux and macOS give the same bits | No: macOS tests allow 2 ulps | Yes |
| Two Linux machines give the same bits | Only with the same FMA support | Yes |
| Bit for bit with stock AstroPy | Only on a machine like the recorder's | No, for 0.1 to 1.5% of ERFA calls |
| Bit for bit with AstroPy recorded under correctly rounded maths | — | Yes, shown above for pyerfa |
| Speed, ERFA's large routines | glibc | The same, with FMA chosen at run time |
| Speed, a loop of trigonometry | glibc | About 1.35 times as long with FMA |
| Results from SIMD lanes equal the scalar ones | No | Yes, by definition |

The last row matters for speed later. NumPy's `arctan2` takes 5.0 ns per value with AVX-512 and
38.7 ns without, against 33 ns for glibc's scalar `atan2`. That is the likely reason Baryon's sky
separations, which call `atan2` once per pair, ran at 0.6 times AstroPy's speed on one core, as
the coordinates thread measured. NumPy's `sin` and `cos` are glibc's own, about 20 ns. A
vectorised routine closes that gap only if its lanes give the scalar routine's bits. Correct
rounding guarantees that. Without it the vector and scalar paths would disagree, as NumPy's do.
The scalar correctly rounded `atan2` with FMA, at 17.6 ns, halves Baryon's cost per pair
already.

## Routes and licences

| Route | Licence | Fit |
| --- | --- | --- |
| **LLVM libc's functions, ported to Rust in the runtime** (recommended) | Apache-2.0 WITH LLVM-exception, read from the cloned repository | Compatible with Apache-2.0 and MIT: the exception only drops attribution for compiled code. A port lists it in [`THIRD-PARTY-NOTICES.md`](../../THIRD-PARTY-NOTICES.md). No `unsafe` is needed: Rust has `mul_add` and bit casts |
| LLVM libc ported to Baryon library code | The same | Works, but each function carries large tables, which compile slowly until rows 2.8 to 2.10 land, and FMA cannot yet be chosen at run time from Baryon code |
| CORE-MATH, the INRIA project whose algorithms several libraries adopted | Not checked: its repository's host is blocked from this container, so neither the licence nor the code was read | Must be read before it is proposed |
| glibc's own code | LGPL-2.1 | Not compatible with vendoring into an Apache-2.0 OR MIT runtime, and not correctly rounded |
| NumPy's AVX-512 routines, or Rust's `libm` crate (a musl port) | — | Not correctly rounded, so they do not solve the problem; not proposed |

The compiler today emits calls to libm's `sin`, `cos` and the rest, and links `-lm`. Row 1.13.25
makes it call the runtime's functions instead, so the change reaches every program, the standard
library and ERFA without touching their source.

## Recommendation

1. **Row 1.13.25**: correctly rounded `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`,
   `exp`, `log`, `log10`, `log2`, `pow`, `sinh`, `cosh`, `tanh` and `cbrt` in the runtime, ported
   from LLVM libc, with FMA chosen at run time on x86-64, each tested against MPFR on both kinds
   of processor. About 5 weeks.
2. **Row 3.31.3**: re-record the ERFA and AstroBaryon reference values with the correctly rounded
   functions preloaded and NumPy's AVX-512 routines off, and drop the macOS tolerance from those
   tests. About 1 week.
3. **Row 1.13.26**: vectorised correctly rounded `sin`, `cos` and `atan2`, about 6 weeks, built
   only when a benchmark shows a stage bound by them; sky separations are the first candidate.

On the [performance target](astrobaryon-performance-target.md): the verdicts do not change. The
stages bound by ERFA's series keep their speed, and the stage bound by trigonometry, ICRS to
Galactic, was small in every pipeline.

## Questions for the chief designer

The chief designer answered all three on 2026-12-10, each with the recommended option (cards
160 to 162): correctly rounded by default on every platform (row 1.13.25); validation bit for
bit against references re-recorded with correctly rounded maths (row 3.31.3); vectorised
functions when a benchmark shows the need (row 1.13.26). The questions stay below as asked.

On 2026-12-23, with the slowdowns of the finished functions measured, the chief designer chose to
switch the compiler to them at once, `hypot` included, rather than wait for row 1.13.26 (card
244).

1. **Should Baryon's mathematics functions be correctly rounded by default?**
   - **Yes, by default, on every platform** (recommended). Why I recommend: the same bits on
     every processor and operating system, measured at about the same speed for ERFA and 1.35
     times for a loop of trigonometry, and exact validation stays possible.
   - Only when a program asks for it. Why I don't recommend: the default stays machine-dependent,
     and the project keeps two sets of reference values.
   - No, keep the platform's functions. Why I don't recommend: the bit-for-bit check keeps
     depending on the test machine's processor, and macOS keeps its tolerance.
2. **How should AstroBaryon be validated against AstroPy afterwards?**
   - **Bit for bit against AstroPy recorded with correctly rounded maths** (recommended). Why I
     recommend: the exact check stays, and it no longer depends on the machine; shown to work for
     pyerfa.
   - Within 2 ulps of stock AstroPy. Why I don't recommend: a tolerance hides the small porting
     mistakes the exact check has caught, such as an operation done in a different order.
3. **When should vectorised correctly rounded functions be built?**
   - **When a benchmark shows a stage bound by them** (recommended). Why I recommend: the only
     such stage measured so far, sky separations, is a small part of the pipelines.
   - Now, with row 1.13.25. Why I don't recommend: six weeks before any measured pipeline needs
     them.
