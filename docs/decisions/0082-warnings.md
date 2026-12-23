# 0082. Warnings follow Python's `warnings` module, with compile-time deprecations

Status: Accepted
Date: 2026-12-09
Roadmap: 1.7.21

Accepted by the chief designer 2026-12-09 15:43Z (card 138), every rule below.

## Context

A warning tells the user that a call returned a result it does not fully trust, without stopping
the call. Python's `warnings` module carries them, and the libraries Baryon ports use it heavily:
in library code AstroPy has 311 `warn` calls, Photutils 113 and SciPy 330, and their tests check
warnings about 1,500 times with `pytest.warns`. About one call in five is a deprecation.

Baryon has only a returned value, a raised error ([decision 0005](0005-error-handling.md)) and a
panic. Each port has filled the gap on its own: ERFA returns the result and documents where
`pyerfa` warns (card 135); `integrate.quad` raises where SciPy warns
([decision 0065](0065-integrate-api.md)); the Photutils plan returns `None`, sets a `flags` column
or panics. The PixInsight and GIMP ports will meet the same need.

The [warnings study](../design/warnings-study.md) measured the libraries, compared C, Fortran,
Rust, C++, Julia, R, MATLAB, NumPy and SciPy `special`, and timed the costs in release builds.
Its findings that shape this record:

- No library warns per element in a vectorised loop. They warn once per call, after the work;
  `pyerfa` counts each status over the array and warns once with the counts.
- Counting in a `simd` loop and warning once after it costs nothing measurable (1.05 to 1.07 ns
  per element against 1.06 with no check). A check that calls out per element halves a cheap
  kernel's speed and is already a compile error in a `simd` loop.
- A compiled `warn` costs 2 to 3 ns when every element warns, against 275 to 411 ns for Python's.
- Compiled languages and Python's own type checkers (PEP 702) report deprecations when
  compiling, at no run-time cost.

## Decision

Baryon gets a standard-library `warnings` module with Python's names, and these rules:

1. **Issuing.** `warn(message, category=UserWarning, stacklevel=1)` issues a warning. A category
   is a class with the base `Warning`, a marker as `Exception` is for errors; Python's built-in
   categories are provided. Categories do not inherit from one another
   ([decision 0015](0015-no-class-inheritance.md)).
2. **Where it goes.** To `stderr` by default, as `file:line: Category: message`, where the line
   is the one `stacklevel` points at. A function that passes `stacklevel` above 1 receives its
   caller's location from the compiler as a hidden argument. Inside
   `catch_warnings(record=True)` warnings go to a list of records the block can read instead.
   A record's `category` is a `str` holding the category's bare class name, such as
   `"ErfaWarning"`, and `warnings.is_category(w.category, ErfaWarning)` tests it against a class
   the compiler checks is a category, so a misspelt class is a compile error rather than a test
   that is quietly false (the chief designer, 2026-12-09).
3. **Filters and actions.** `simplefilter` and `filterwarnings` take Python's actions:
   `"default"` (the first time per location, the default), `"once"`, `"module"`, `"always"`,
   `"ignore"` and `"error"`. A filter matches one category, a tuple of categories, a module name
   prefix, or a message pattern.
4. **Promoting to an error panics.** The `"error"` action stops the program with the warning and
   the filter that promoted it. It cannot raise, because a filter set at run time cannot add a
   type to the `Raises` the compiler checked.
5. **Scope.** Filters belong to the thread. `catch_warnings` saves them and restores them on
   every exit from its block. `-W` on `baryon run` and `baryon test`, and the `BARYON_WARNINGS`
   environment variable read once when a program starts, set them for the whole run, with
   Python's `-W` syntax.
6. **Parallel loops.** A `prange` loop's workers start with the filters of the thread running the
   loop. A `warn` in a `prange` body is buffered by its worker with the iteration number and
   shown or recorded, in iteration order, when the loop ends, so the output does not depend on
   the thread count. A `simd` body cannot call `warn`: it counts with a reduction, and the code
   after the loop warns.
7. **Deprecations are compile-time.** `@deprecated(message)` on a function, method or class makes
   each use a compiler warning; `-W error` on `baryon build` makes it an error. It does nothing
   at run time.
8. **Libraries warn once per call.** The standard library's guide for ports says: count per
   element, warn once after the loop with the counts, as `pyerfa` does. A port adds warnings
   without changing any value it returns. A scalar routine cannot see the loop around it, so a
   standard-library warning about one of many values is issued in two parts around its number,
   and the runtime adds those of one `prange` loop up into one.

The departures from Python (panic on `"error"`, flat categories, module filters by prefix) are
listed in [Differences from Python](../reference/differences-from-python.md) when the module is
built. The filters are per-thread state in the runtime; the rule against global mutable state
binds the compiler's stages, not programs, and the runtime already keeps per-run state for its
thread pool.

## Consequences

- AstroBaryon, Photutils, ERFA and the image ports keep Python's warning text and names, and the
  transition guides gain little: `warnings.simplefilter` and `catch_warnings` work as users
  know them.
- A loop that issues no warning runs at today's speed. A library that warns per element in a
  scalar loop pays for it; the guide and the `simd` rules steer it to counting.
- Deprecations cost nothing at run time and are seen by the user before the program runs.
- A program cannot catch a promoted warning as an error. It records warnings and raises its own
  error, or checks the value the library returns. Tests that promote every warning, as
  `-W error` in pytest does, panic at the first one, which fails the test with the warning shown.
- Tests check a warning with `bytest.warns(Category, match=...)`, as `pytest.warns`, from a
  standard module named `bytest` for pytest's helpers, with no "py" in its name (the chief
  designer, 2026-12-09). The class is checked when compiling, `match=` is the start of the
  message, and a block with no matching warning fails its test with pytest's "DID NOT WARN"
  text.
- A filter on a base category such as `AstropyUserWarning` that relies on subclasses becomes a
  module filter or a tuple. The transition guides list each such case.
- Decision 0065 stands: `quad` keeps raising `IntegrationError`. Its silent `rtol` clamp can warn
  as SciPy does. Moving any raised case to a warning is a separate question.
- The build is about three weeks of one person (estimate): the checker's `Warning` marker and
  `@deprecated`, the runtime module, the hidden caller location, the `prange` buffers, and the
  command-line flags. Each piece gets its own roadmap row.

### Alternatives considered

- **Status flags per library**, as SciPy `special.errstate` and Fortran's IEEE flags: cheap and a
  good fit for ERFA, but every library invents its own table, there is no common way to silence
  or test them, and Python's names are lost.
- **Warnings as returned values** (`Warns[...]` beside `Raises`): explicit and free of shared
  state, but every function that may warn changes type, and so does every caller of `Time`
  conversions and every port's API.
- **No mechanism**, with today's conventions written down: no cost and no change, but the user
  never learns what ERFA, AstroPy and Photutils would have told them, and each port keeps
  deciding alone.
