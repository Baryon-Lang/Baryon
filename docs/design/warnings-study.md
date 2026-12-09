# Warnings: a design study for every library port

Roadmap row 1.7.21. Proposed answer: [decision 0082](../decisions/0082-warnings.md), which waits
for the chief designer.

A **warning** is a message a library gives when it returns a result it does not fully trust: a
date outside the range a table covers, a fit that stopped early, a search that found nothing.
Unlike an error, it does not stop the call. Python has a `warnings` module for this. Baryon has
two ways to report trouble today, returning a value and raising an error
([decision 0005](../decisions/0005-error-handling.md)), and a panic for bugs. Every library port
so far has met the gap and worked around it on its own:

- **ERFA** (row 3.31.1) returns ERFA's result and documents in each function where `pyerfa`
  warns (card 135).
- **`integrate.quad`** raises `IntegrationError` where SciPy warns
  ([decision 0065](../decisions/0065-integrate-api.md), point 3), and `rtol` is raised to
  2.2e-14 silently where SciPy also warns.
- **Photutils** (row 4.7) plans a returned `None`, a `flags` column or a panic
  ([Photutils roadmap](photutils-roadmap.md#how-photutils-python-maps-onto-baryon)).
- **PixInsight and GIMP** (rows 4.9, 4.8) will meet it again in image readers and fits.

This study measures how much the libraries being ported lean on warnings, looks at what other
compiled languages do, prototypes the costs that matter, and compares four designs. The
measuring scripts and prototypes are in the project files under `warnings-study/`.

## 1. What Python's `warnings` module offers

Checked against the current Python documentation on 2026-12-09.

| Part | What it does |
| --- | --- |
| `warn(message, category, stacklevel)` | Issues a warning. `category` is a class derived from `Warning`; `stacklevel=2` blames the caller's line instead of the library's |
| Categories | `UserWarning` (the default), `DeprecationWarning`, `RuntimeWarning`, `FutureWarning` and others; libraries derive their own, and a filter on a class also matches its subclasses |
| Filters | An ordered list of (action, message pattern, category, module pattern, line). The first match decides |
| Actions | `"default"` (print the first time per location), `"error"` (raise it as an exception), `"ignore"`, `"always"`, `"module"` (once per module), `"once"` (once in all) |
| Default filters | Print each location's first warning; ignore `DeprecationWarning` outside `__main__` |
| `catch_warnings(record=True)` | A `with` block that saves the filters, restores them on exit, and can collect warnings into a list instead of printing them |
| `-W` and `PYTHONWARNINGS` | Set filters for the whole run from the command line or the environment |
| `@deprecated` (3.13, PEP 702) | Marks a function or class deprecated; type checkers flag every use when checking, and a call warns at run time |
| Threads | Until 3.14 the filters were one global list and `catch_warnings` was not safe across threads. 3.14 added `context_aware_warnings`, which keeps the filters in a context variable, and `thread_inherit_context`, which lets threads a block starts see its filters. Both are on by default only in free-threaded builds |

What a warning goes to is `stderr` by default, or a list the caller holds inside
`catch_warnings(record=True)`. Promoting to an error happens at any scope a filter covers: the
whole run (`-W error`), a block (`catch_warnings` plus `simplefilter("error")`), or one category.

## 2. How the libraries being ported use it

Counted with `count_warnings.py`, which parses every Python file and splits library code from test
code by path. Sources are each project's main branch, cloned 2026-12-09: AstroPy `eebbbf3`,
Photutils `2dd2ac9`, pyerfa `e987ea4`, SciPy `6e2455d`, ERFA `1a8044c`.

### Warnings the library issues

| | AstroPy | Photutils | pyerfa | SciPy |
| --- | --- | --- | --- | --- |
| `warn` calls in library code | 311 | 113 | 7 | 330 |
| Files with a `warn` call | 105 | 45 | 2 | 120 |
| Of those calls, deprecations (`*DeprecationWarning`, `FutureWarning`) | 47 | 36 | 0 | 63 |
| Calls that pass `stacklevel` | 35 | 37 | 0 | 278 |
| Calls inside a Python loop | 66 | 13 | 0 | 33 |
| Warning classes the library defines | 121 | 3 | 1 | 25 |
| `warn` sites in compiled code (C, Cython) | 9 | 0 | 0 | 23 |

AstroPy's 121 classes are mostly VOTable's numbered `W01` to `W55` and `E` codes. Its most used
categories are `AstropyUserWarning` (114 calls), plain `UserWarning` (54) and
`AstropyDeprecationWarning` (44). Photutils uses `AstropyUserWarning` (67),
`PhotutilsDeprecationWarning` (36) and `NoDetectionsWarning` (8). SciPy's are `UserWarning`
(121), `RuntimeWarning` (64), `DeprecationWarning` (60) and `OptimizeWarning` (28).

ERFA itself returns a status: negative is an error, positive a warning. Of the 97 ERFA functions
that return a status, 15 document a positive one (`dat`, `dtf2d`, `starpv`, `starpm`, `pmsafe`,
`epv00`, `plan94`, `af2a`, `tf2a`, `tf2d`, `jdcalf`, `tpors`, `tpxes`, `tporv`, `tpxev`), and
every time-scale function built on `dat` passes "dubious year" on. `pyerfa` runs the C function
over the whole array, then makes one warning per call that names each status and how many
elements had it:
`ERFA function "dat" yielded 3 of "dubious year (Note 1)"`.

### Warnings the library silences

| | AstroPy | Photutils | SciPy |
| --- | --- | --- | --- |
| `catch_warnings` blocks in library code | 38 | 43 | 20 |
| `simplefilter` and `filterwarnings` in library code | 36 | 44 | 29 |
| `np.errstate` blocks in library code | 47 | 34 | 170 |

Most of this silencing is aimed at NumPy, not at other libraries. 30 of Photutils' 44 library
filters ignore `RuntimeWarning`, which NumPy gives for `nanmean` of an empty slice or a division
by zero, and every `np.errstate` block exists to quiet NumPy's floating-point warnings. Baryon's
arithmetic never warns: it returns IEEE results, and an empty reduction is defined. So about 280
of these 460 library sites have nothing to do in Baryon.

### Warnings in tests

| | AstroPy | Photutils | SciPy |
| --- | --- | --- | --- |
| `pytest.warns` checks | 699 | 561 | 269 |
| `filterwarnings` marks and calls | 484 | 9 | 1,031 |

Photutils tests about 360 of its 561 `pytest.warns` against `PhotutilsDeprecationWarning`, and
about 165 against `AstropyUserWarning`, a base class that matches its subclasses. A port that
keeps the tests needs a way to say "this call warns with this category".

### What this means

1. Warnings are common: about 750 library call sites across the three big libraries.
2. About one in five is a deprecation. Those are known when the program is compiled.
3. Run-time warnings are issued once per call, after the work, not per element: the 112 calls
   inside loops are Python loops over files, columns or fits, and `pyerfa` counts statuses and
   warns once. No library warns per element in a vectorised loop.
4. `stacklevel` matters to SciPy (278 of 330 calls): the message must point at the user's line.
5. Tests check warnings by category, often by a base category.

## 3. What other compiled languages do

| Language | Mechanism | Where it goes | Silence, once, or promote |
| --- | --- | --- | --- |
| C | `errno`; `<fenv.h>` sticky floating-point flags | A value the caller reads | Clear and test the flags around a block; nothing prints |
| Fortran 2003 | `ieee_exceptions`: sticky flags per exception | A value the caller reads | `ieee_set_halting_mode` stops the program at the first one; a procedure that uses the module starts with quiet flags and restores the caller's on return, so the scope is the procedure |
| GSL (C) | A replaceable error handler | `stderr`, then abort | `gsl_set_error_handler_off()` for the whole program |
| Rust | None at run time. `#[deprecated]` and `#[must_use]` are compile-time lints; the `log` and `tracing` crates log with levels | Compiler output; a logger | Lint levels per item, module or crate; `#![deny(deprecated)]` promotes |
| C++ | None at run time. `[[deprecated]]`, `[[nodiscard]]` | Compiler output | Compiler flags; `-Werror` promotes |
| Go, Swift, Zig | None at run time; logging packages. Zig filters log levels when compiling | A logger | Logger level |
| Julia | `@warn` logging macros; `maxlog=1` prints once per site; `Base.depwarn` for deprecations | The task's current logger, `stderr` by default | `with_logger` for a block, inherited by tasks it starts; `--depwarn=error` promotes deprecations |
| R | `warning()` signals a condition | Collected, printed when the top-level call ends | `suppressWarnings(expr)`, `withCallingHandlers`; `options(warn = 2)` makes every warning an error |
| MATLAB | `warning(id, message)` | Command window; `lastwarn` | `warning("off", id)`, `warning("error", id)` |
| NumPy (C inside Python) | `np.errstate`: per category of floating-point trouble, ignore, warn, raise, call or print | `warnings` | A `with` block, context-safe since NumPy 2.0 |
| SciPy `special` (C++) | `special.errstate`: a thread-local action per error code (`singular`, `overflow`, `loss`, `no_result`, `domain` and others) | `warnings` | A `with` block; all codes ignored by default |

Three lessons carry over:

- **Compiled languages move deprecation to compile time.** Rust, C++ and Python's own type
  checkers (PEP 702) flag a deprecated name where it is used, with no run-time cost.
- **The fast languages report numeric trouble with sticky flags or counts read after the work,**
  never with a call per element. That is what Fortran, C, NumPy and `pyerfa` all do.
- **Scoped silencing is the norm, and it is per thread or per task:** Fortran per procedure,
  Julia per task with inheritance, SciPy `special` per thread, Python 3.14 per context.

## 4. What it costs in a compiled loop

Measured on 2026-12-09 on the shared cloud machine (Intel Xeon at 2.1 GHz, 4 cores), with
Baryon built by `cargo build --release` and the programs by `baryon build --release`. Each figure
is the best of 7 timed runs over 10 million elements; the range across three repeats is shown
where it was wide. The prototype is `warnings-study/wloop/main.byn` in the project files.

The kernel is `y[i] = sqrt(x[i]) * 2.0 + 1.0`, cheap enough that any added work shows. No element
ever warns, which is the case that matters for speed.

| Form | 4,000 elements, in cache | 10 million, from memory |
| --- | --- | --- |
| No check, `simd` loop (today's ports) | 1.06 ns per element | 1.44 to 1.70 |
| Count the elements that would warn, `bad += i64(x[i] < 0.0)`, `simd` loop; warn once after | 1.05 to 1.07 | 1.53 to 1.62 |
| A check per element that calls a recording function when it fires | 2.13 to 2.18 | 2.27 to 2.38 |
| No check, `prange` on 4 threads | | 0.62 to 0.69 |
| Count with a reduction, `prange` on 4 threads | | 0.67 to 0.90 |
| `special.gamma` per element, no check | 13.93 to 14.65 | 14.18 to 14.29 |
| `special.gamma` per element, check and call per element | 14.17 to 15.93 | 14.77 to 15.52 |

What it shows:

- **Counting costs nothing measurable** in a vector loop: the count is one more vector reduction.
- **A call per element halves the speed of a cheap kernel**, because the call stops LLVM from
  vectorising the loop. Baryon's `simd` rules already refuse it: a `simd` body writes a shared
  value only as a reduction
  ([What a `simd` body may do](../reference/parallel-loops.md#what-a-simd-body-may-do)), so
  `note(log, i)` there is a compile error today. For a costly element such as `gamma` the check
  is lost in the noise (2% on the best runs).
- **A parallel count is an ordinary reduction** and costs about what the serial one does.

The runtime side was prototyped in C (`warnings-study/storm.c`, `clang -O3`), as Baryon's
runtime would be. It models a thread-local table of actions per category, a per-site "already
shown" flag and a thread-local counter. With no element warning the loop runs at 2.13 to 2.22 ns
per element whatever the action. With **every** element warning, the cost per warning is:

| Action when every element warns | ns per element | Python 3.13 `warnings.warn`, per call |
| --- | --- | --- |
| Ignore: read the thread's action table | 2.62 | 411 |
| Show once per site: a relaxed atomic read of the site's flag | 2.19 | 275 (already shown) |
| Record: count it in the thread's collector | 3.19 | |

So a compiled `warn` is about 100 times cheaper than Python's even in a warning storm, and free
when nothing warns. The cost question is not the mechanism; it is where the library puts the
call.

## 5. Designs

Each design is judged on the questions the chief designer asked: where a warning goes, how a
caller silences it, shows it once or makes it an error and at what scope, its cost when nothing
warns, parallel code, and how today's ports adopt it without changing results.

### Design A: Python's `warnings` module, compiled (recommended)

A `warnings` module in the standard library with Python's names:

```python
from warnings import warn


class ErfaWarning(Warning):
    """A status ERFA marks as a warning: the result is returned but may be inaccurate."""


def dat(iy: i64, im: i64, id: i64, fd: f64) -> f64:
    status, delta = _dat(iy, im, id, fd)
    if status > 0:
        warn(f'ERFA function "dat" yielded 1 of "{DAT_STATUS[status]}"', ErfaWarning, stacklevel=2)
    return delta
```

```python
import warnings

with warnings.catch_warnings(record=True) as caught:
    warnings.simplefilter("always")
    t = Time(dates, scale="utc").tai
for w in caught:
    print(w.category, w.message)
```

- **Where it goes:** `stderr` by default, in Python's form
  `orbit.byn:12: ErfaWarning: ERFA function "dat" yielded 1 of "dubious year (Note 1)"`. Inside
  `catch_warnings(record=True)` it goes to a list of records the block's code can inspect
  instead.
- **Categories** are classes with the base `Warning`, a marker as `Exception` is for errors. As
  classes have no inheritance ([decision 0015](../decisions/0015-no-class-inheritance.md)), a
  filter names one category or a tuple of them, as `except` does, or every category from a
  module with `module="astropy"`. Python's built-in categories exist. A filter on
  `AstropyUserWarning` that relies on subclasses becomes a module filter or a tuple; the
  transition guides list each.
- **Silence, once, always:** `simplefilter` and `filterwarnings` with Python's actions. The
  default is Python's: show each location's first warning. "Location" is the line `stacklevel`
  points at: a function that passes `stacklevel=2` gets its caller's line from the compiler as a
  hidden argument, as Rust's `#[track_caller]` does for panics. Only functions that pass
  `stacklevel` pay for it (one pointer argument; estimate).
- **Promote to an error:** the `"error"` action **panics** with the warning and a note naming the
  filter that promoted it. It cannot raise, because errors in Baryon are checked when compiling
  ([decision 0005](../decisions/0005-error-handling.md)): a filter set at run time cannot add a
  type to every `Raises`. A program that wants to handle a warned case as an error records the
  warnings and raises its own error, or checks the value the library returns.
- **Scope:** `catch_warnings` saves the thread's filters and restores them on every exit from the
  block. `baryon run -W error`, `baryon test -W error` and the `BARYON_WARNINGS` environment
  variable, read once when a program starts, set the whole run, as `-W` and `PYTHONWARNINGS` do.
- **Deprecations are compile-time.** `@deprecated("use x")` on a library function or class makes
  every use a compiler warning, as PEP 702 type checkers and Rust do; `baryon build -W error`
  promotes them. Nothing happens at run time. That covers 146 of the 754 library warnings counted
  above with no cost at all.
- **Cost when nothing warns:** none beyond the library's own test. The library guide's rule is
  the measured one: count per element, warn once after the loop, as `pyerfa` does. In a `simd`
  loop that is the only form the compiler accepts: `warn` is a call with no vector form, which
  fails a `simd` loop ([decision 0011](../decisions/0011-checked-simd.md)).
- **Parallel code:** filters live per thread. A `prange` loop's workers start with the filters of
  the thread that runs the loop, as Python 3.14's `thread_inherit_context` gives. A `warn` inside
  a `prange` body is allowed: each worker keeps its warnings in its own buffer with the
  iteration number, and when the loop ends they are shown or recorded in iteration order, so the
  output is the same on every run and thread count. "Once" uses an atomic flag per site.
- **Tests:** `with warnings.catch_warnings(record=True)` works in `baryon test`; a
  `warns(Category)` helper beside the test module's checks gives `pytest.warns`.
- **How the ports adopt it, results unchanged:**
  - ERFA: each array function already holds the status per element; it counts each positive
    status (a reduction) and warns once after the loop with `pyerfa`'s text. Returned values do
    not change.
  - Photutils: `NoDetectionsWarning` is added beside the `None` the plan already returns, as
    Photutils does both; the `flags` column stays. Deprecations become `@deprecated`.
  - `integrate.quad` keeps raising `IntegrationError`: decision 0065 is accepted, and moving it to
    a warning changes its type. The `rtol` clamp can warn, as SciPy does, with no other change.
    Any further move is a separate question for the chief designer.
  - PixInsight and GIMP readers warn where a file is read with a fix-up, as `FITSFixedWarning`
    does in AstroPy.
- **What it costs to build (estimate):** a `Warning` marker in the checker, the `warnings`
  module over thread-local runtime state, `@deprecated` in the checker, the hidden caller
  location, the `prange` buffers, `-W` and `BARYON_WARNINGS`. About 3 weeks of one person.

The rule against global mutable state ([CONTRIBUTING.md](../../CONTRIBUTING.md), rule 1) binds
the compiler's stages, not programs. The filters are per-thread state in the runtime, the same
kind the runtime already keeps for its thread pool; the record says so.

### Design B: status flags per library

Each library keeps a fixed set of codes, as SciPy `special.errstate` and Fortran's IEEE flags
do: `with erfa.errstate(dubious_year="ignore")`. Each code has an action (ignore, print, panic)
in a thread-local table, and a code that fires is counted, with one message per call.

- **Where it goes:** `stderr`, or a count the caller reads.
- **Silence, promote:** per code, per block, per thread. No "once per location".
- **Cost:** the same as design A when nothing warns.
- **Parallel:** counts are reductions; the order of messages is natural.
- **Adoption:** ERFA fits it exactly. AstroPy's 121 classes and free-text messages do not: each
  library invents its own table, there is no common way to silence all of them or to test one,
  and Python's names (`warnings.simplefilter`, `catch_warnings`) are gone, which works against
  AstroBaryon keeping AstroPy's names
  ([decision 0039](../decisions/0039-astrobaryon-keeps-astropy-names.md)).

### Design C: warnings returned as values

A function that may warn returns `Warned[T, W]`, or declares `Warns[W]` beside `Raises`, and the
compiler makes each caller handle or pass it on.

- **Where it goes:** always to the caller; nothing prints unless someone prints it.
- **Silence:** by not reading it; promote by raising.
- **Cost:** one more word returned per call; nothing per element.
- **Parallel:** values, so nothing shared.
- **Adoption:** every warning-capable function changes type, so every caller changes. A
  `Time` conversion that might warn "dubious year" would need handling on every call in every
  program. Results stay, but every call site does not: it breaks AstroPy's names and the
  transition guides.

### Design D: no mechanism; write down the conventions

Keep return or raise. Write today's practice into one rule: return the result and document the
warning (ERFA); return `None` or a flag where the library's API already has one (Photutils);
raise where a failure would be silent (`quad`); panic for bad input. Deprecations could still
become compile-time.

- **Where it goes:** nowhere; the reader learns it from the documentation.
- **Cost:** none.
- **Adoption:** nothing changes, which is its strength. But the information ERFA, AstroPy and
  Photutils give the user is lost: a program that converts dates past the leap-second table
  gets a value and no hint, where Python tells the user. Each port keeps deciding the same
  question alone.

## 6. Comparison

| | A: `warnings`, compiled | B: flags per library | C: returned values | D: none |
| --- | --- | --- | --- | --- |
| User sees the warning by default | Yes, once per place | Yes, once per call | Only if the caller prints it | No |
| Python's names kept | Yes | No | No | Not applicable |
| Silence per block, per category | Yes | Yes, per code | By ignoring the value | Not applicable |
| Promote to error | Panic, per block or run | Panic, per code | The caller raises | Not applicable |
| Deprecations | Compile time | Compile time | Compile time | Compile time, if added |
| Cost when nothing warns | None measured | None measured | One word per call | None |
| Parallel loops | Per-thread filters, buffered in iteration order | Reductions | Values | Not applicable |
| Ports change results | No | No | No, but every caller changes | No |
| Build effort (estimate) | About 3 weeks | About 1 week per library | About 4 weeks, plus every port | None |

## 7. Recommendation

Design A, Python's `warnings` module compiled, with three Baryon rules: deprecations are
compile-time, the `"error"` action panics, and libraries count in loops and warn once after. It
keeps the names that AstroPy, Photutils and SciPy users already know, it costs nothing when
nothing warns, and it fits the parallel rules Baryon already has. The departures from Python are
the panic on `"error"`, flat categories, and module filters by prefix rather than regular
expression, and each is listed in [Differences from Python](../reference/differences-from-python.md)
when it is built.

What happens next if the chief designer accepts it: decision 0082 becomes `Accepted`, the build
gets its own roadmap rows (the checker's `Warning` and `@deprecated`, the runtime module, the
`prange` buffers, the test helper), and ERFA, Photutils and the PixInsight and GIMP plans each
gain a line that says which of their documented warnings start to warn. Until then the ports keep
today's conventions, which design A does not contradict.
