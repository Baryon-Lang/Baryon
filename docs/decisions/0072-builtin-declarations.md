# 0072. The standard library declares the functions the runtime implements, with `@builtin`

Status: Accepted
Date: 2026-12-05
Roadmap: 1.13.21

## Context

[Decision 0038](0038-standard-library-in-baryon.md) put the standard library's classes in Baryon
source, but left every function the runtime implements built into the compiler: "any other
member, such as `os.getenv`, stays a built-in as today". Each such function's call is checked by
hand in `crates/checker/src/body/`. Checked on main d25c610:

- `clock.rs` (38 lines) checks that `time.perf_counter()`, `time.monotonic()` and `time.time()`
  take no arguments and return an `f64`, and writes the error for extra arguments itself.
- `process.rs` checks `os.getenv(name)` and `os.getenv(name, default)` by counting arguments.
- `netcdf_writing.rs` and `h5by_writing.rs` each allow one private method, `path._apply(line)`
  and `file._change(line)`, inside one library file only, by asking which file the call is in.
- `paths.rs` checks the directory functions of `os`, and `math.rs` the functions of `math`.

Every one of these says, in Rust, what a signature in a library file would say in Baryon: the
parameters, their types, the defaults and the errors. The ordinary call check already does all of
it for a function written in Baryon, including keyword arguments, defaults (decision 0027),
`Raises` and overloads (decision 0067). Idea I.501, from the checker hook audit, proposed letting
library files declare these functions instead.

The chief designer chose on 2026-12-05 to declare them, with the code built after the 0.4.0
release (card 80, "Declare them, after 0.4.0"). The card stated the eight points below as they
are written here, so the answer approves them.

## Decision

1. **Only the standard library.** In a standard-library file (`<std>/...`), `@builtin` before a
   `def` marks a function the compiler and the runtime implement. Its body is `...`, after a
   docstring if it has one. In a user's file, `@builtin` is a compile error at the decorator.
2. **The signature is the contract.** Parameter types, modes (`Owned`, `InOut`), defaults,
   keyword names, `Raises[...]` and type parameters with their bounds are written as for any
   function. A call is checked by the ordinary call check, as a call of any library function is:
   missing and extra arguments, keywords, defaults and error handling.
3. **Defaults are constants.** A default must be a literal or a `Final` constant, which the call
   writes itself ([decision 0027](0027-default-parameter-evaluation.md)). A computed default is
   an error at the default.
4. **Overloads.** A `@builtin` function may be one overload among others
   ([decision 0067](0067-library-overloading.md)). `os.getenv(name)`, which gives `str | None`,
   and `os.getenv(name, default)`, which gives `str`, become two overloads.
5. **Building a call.** A call builds as today's built-in call of the same name, such as
   `time.perf_counter` or `netCDF4.apply`. The runtime and the backend do not change, and no body
   is compiled.
6. **Private built-ins.** A name that starts with `_` is private to its module, as for any
   function. So `path._apply(line)` in `netCDF4.byn` and `file._change(line)` in
   `h5by_writing.byn` become ordinary private `@builtin` functions, not methods the checker allows
   in one file only.
7. **Not a value yet.** A `@builtin` function cannot be passed as a `Callable` value yet. Doing so
   is a compile error that says so.
8. **Module-level functions only.** The methods of the runtime-handle types that decision 0038
   keeps built in, `File` and `Philox`, stay built in for now.

This amends decision 0038. Its line "any other member, such as `os.getenv`, stays a built-in as
today" becomes: any other member stays a built-in, declared in the module's library file with
`@builtin`. Nothing a user writes changes.

For example, `<std>/time.byn` would hold:

```python
@builtin
def perf_counter() -> f64:
    """Seconds from a clock that never goes back, for timing a program's own phases."""
    ...
```

and `time.perf_counter(1)` is then reported by the same "takes 0 arguments" error every call
gets, which `clock.rs` writes by hand today.

## What it replaces, and what it does not

It replaces the hooks whose call is a plain typed signature:

- all of `clock.rs`;
- `os.getenv` in `process.rs`, as two overloads;
- the `_apply` hook in `netcdf_writing.rs` and the `_change` hook in `h5by_writing.rs`;
- the directory functions of `os` in `paths.rs` (`getcwd`, `listdir`, `mkdir`, `makedirs`,
  `remove`, `rename`), as a `str` and a `Path` overload each;
- the `math` functions of one argument, as an `int` overload that gives an `f64` beside one
  `T: Float` generic.

An estimate, not a measurement: 300 to 500 lines of checker code go in the first pass.

These stay hooks until other ideas land:

- mode strings such as `open(path, "rt")` and `method="RK45"` (I.502);
- returns typed by their context (I.503);
- computed attributes and subscripts, such as `Path.name` and `os.environ[...]` (I.504);
- method overloads, and `str | Path` parameters written without two overloads (I.505);
- `print`, `input` and the standard streams;
- `sys.exit`, which must stay an error inside `prange`;
- `subprocess.run`, whose keywords given as `None` count as left out, decided when compiling;
- `math` functions of two numbers, which mix their types as `x ** y` does.

## Alternatives

**Keep the hooks.** Nothing changes, and every new runtime function costs another check
written in Rust that repeats what a signature says. The audit counted about 35 of the 96 files
in `crates/checker/src/body/` as library-specific.

**Build it before 0.4.0.** The same rule, built in the week of the release freeze. It changes
nothing a user sees, so it would compete with release work for no benefit to the release.

## Consequences

- The checker gains one rule: a `@builtin` function's call is recorded as a built-in call. It
  also rejects `@builtin` outside `<std>/`. An estimate: 150 to 250 lines.
- Lowering learns to write the left-out defaults of a built-in call. It reports them as
  unsupported today. An estimate: about 50 lines.
- The work is two or three pull requests under row 1.13.21: the mechanism with `clock.rs` and
  the two private methods moved, then the rest file by file. Each moved function keeps its tests,
  which must pass unchanged, diagnostics included where the ordinary call check words them the
  same way. A changed message is stated in its pull request.
- The library files are already parsed and checked on every build, so declarations cost no
  measurable compile time.
- Go to definition and hover in the editor show a built-in function's signature and docstring,
  as they do for any library function.
- The differences-from-Python page lists `@builtin` as a decorator for the standard library only.

## Amendment of 2026-12-23: a function the compiler has never known

Status of this amendment: Accepted, settled by the coordinator as internal to the library, on two
conditions. A program that writes `@builtin` gets an error, which
`crates/driver/tests/builtin_functions.rs` checks. And because a declaration that does not match its
function would break memory safety without a word, `crates/driver/tests/builtin_signatures.rs`
compares the types of every declaration with the runtime's.

The record above moves functions the compiler already has a built-in call for. The `window` module
(roadmap 4.6.6) needs functions of the runtime that no part of the compiler knows, and one built-in
call each would put windows into the checker, the mid-level IR and the backend. So a `@builtin`
function without a built-in call of its own is an ordinary call:

1. It compiles to a call of `baryon_rt_`, the module's name, `_` and the function's name without
   leading underscores: `_open` in `<std>/window.byn` calls `baryon_rt_window_open`. No body is
   compiled, and only a program that calls it needs the runtime's part.
2. A parameter is an `int`, a `u64`, an `f64`, a `str` or an `Array`, by reference or `InOut`, and
   the result is one of the three numbers or `None`. Compiled code and Rust agree on how those
   travel. The checker reports any other type at the decorator.
3. `Raises` is refused for now. The function returns a number that says what failed, and a function
   in Baryon beside it raises.
4. Overloads and type parameters are refused for now, as is a call inside a loop on a GPU.

The runtime's functions of an existing built-in call, points 5 and 6 above, are not moved by this
amendment. They stay as they are until each is moved with its tests.

This gives library files a wider door to the runtime. The compiler takes a declaration at its word,
so a wrong type there is memory unsafety that only the test above finds.
