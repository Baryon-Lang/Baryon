# 0067. Library functions may share a name, chosen by argument type

Status: Accepted, amended 2026-12-05; point 6 amended by [decision 0110](0110-what-json-loads-gives.md)
Date: 2026-11-21
Roadmap: 1.7.16

## Context

SciPy's `jv(v, z)` takes a real or a complex `z`, and the result's type follows `z`. Baryon's
`jv`, `yv`, `iv` and `kv` take and return `f64` (row 3.18.5). A complex form under the same name
needs two functions that share a name. Today the resolver rejects a top-level name defined twice
in one module ("`jv` is defined twice in this module"). A generic `jv[T: Number]` cannot do the
job either: `int` satisfies `Number` too, and a generic body cannot choose the real or the
complex algorithm by `T`. Decisions 0042 and 0046 say other element types "come with overloading
or generic functions", but neither decides overloading.

Checked on main with `baryon check`: an int literal is accepted where `f64` or `complex128` is
expected; an `i32` variable is not accepted where `f64` is; a user function can be bound to a
name (`k = g`) and called through it; a member of a standard module cannot (`f = math.sqrt` is a
compile error).

The chief designer chose on 2026-11-19 at 02:13 UTC (card 46, "Overload, library only"): library
functions may share a name, picked by argument type, so `jv(v, 1+2j)` works as in SciPy. On
2026-11-20 at 04:00 UTC the chief designer accepted the four details below (card 54, "Accept all
four") and one exception for generic functions (card 53, "Overloads, complex128 first").

## Decision

Points 1 to 3 are card 46's rule. Points 4 to 7 are card 54's, and the exception in point 6 is
card 53's.

1. **Only the standard library defines overloads.** A module under `<std>` may define two or
   more top-level functions with one name: the name's overloads. Everywhere else a name defined
   twice stays the error it is today. User code calls an overloaded name like any function.
2. **A call picks by argument types.** Each overload is checked against the call's arguments,
   positional and keyword, as an ordinary call is, and the one that accepts them runs. The return
   type plays no part in the choice, so overloads may return different types: `jv` of an `f64`
   gives an `f64`, and of a `complex128` a `complex128`. Rank is part of an array's type, so
   `Array[f64, 1]` and `Array[f64, 2]` are different argument types.
3. **No overload accepts the call.** That is a compile error listing each overload's signature,
   in the form of the ordinary argument-type error.
4. **Literals and ties.** An int literal fits `f64` and `complex128` alike, so `jv(1.0, 2)` fits
   both overloads. The overload that takes each literal at its nearest type wins: for an int
   literal an integer type, then `f64`, then `complex128`; for a float literal `f64`, then
   `complex128`. So `jv(1.0, 2)` is the real `jv`, as SciPy gives a float. Any other tie is a
   compile error naming both overloads. The library's tests make sure no call of non-literal
   arguments fits two overloads.
5. **An overloaded name as a value.** Where a `Callable[...]` is expected, an overloaded name
   stands for the one overload whose signature equals it. Anywhere else, and where none or more
   than one fits, it is a compile error. Standard-module members as values stay as they are.
6. **Concrete overloads, with one exception.** Every overload is a concrete, non-generic
   signature, except that a generic function may share a name with concrete overloads when its
   bound excludes every concrete overload's argument types, as `[T: Float]` excludes
   `complex128`. Any overlap between the generic's bound and a concrete overload is a compile
   error where the library defines them, so no call ever fits both.
7. **Re-exports.** `from special_bessel import jv as jv` re-exports every overload of `jv`
   together ([decision 0062](0062-standard-library-reexports.md)); a module cannot re-export only
   some of them.

The reference lists each overload of a name on its own line.

## Alternatives

- **New names such as `jv_complex`** (card 46's second option): 3.18.6 could start at once, but
  it breaks the rule that `special` keeps SciPy's names.
- **Overloading open to user code:** about 4 to 6 weeks of compiler work against 2 to 3, and a
  program's readers would have to find every overload of a name to know what a call does.
- **Generic functions that branch on `T`:** needs compile-time type tests, a larger change, and
  still lets `int` in through `Number`.

## Consequences

- 3.18.6 gives `jv`, `yv`, `iv` and `kv` their complex forms under SciPy's names.
- Array forms of `special` functions (row 3.18.13, idea I.61) and linear algebra by rank or
  element type can use the same dispatch.
- The checker resolves each call, and each overloaded name used as a value, to one overload.
  Later stages see only that function, so lowering and the backends do not change, apart from
  giving each overload a symbol of its own.

## Amendment, 2026-12-05: literal parameter types

The chief designer chose this on 2026-12-05 at 04:53 UTC (card 79, "Literal types, before
3.20"), from idea I.502, and it is built in roadmap row 1.7.19. Library functions that take an
option as a string, such as `solve_ivp`'s `method="RK45"`, used to be routed by a checker hook
written for each function ([decision 0065](0065-integrate-api.md) point 2). This amendment
lets the library say the same thing in its signatures, with overloads, so a new option or a
new function that takes one needs no change to the checker.

1. **Only `<std>` writes `Literal[...]`.** A parameter of a standard-library function may be
   typed `Literal[...]` with `str`, `int` or `bool` values:
   `method: Literal["RK45"] = "RK45"`. Inside the function's body the parameter has its plain
   type, here `str`.
2. **A literal argument fits a literal parameter.** An argument fits a `Literal` parameter only
   when it is written as one of the listed literals; an argument left out fits through the
   parameter's default. A variable never fits, even one of type `str`; an overload whose
   parameter is a plain `str` takes it.
3. **A literal type is nearer than its plain type.** This extends point 4's ties: a call with
   `method="RK45"` fits both `method: Literal["RK45"]` and `method: str`, and the `Literal`
   overload wins.
4. **An unknown literal is a compile error.** When the overloads of a name list literals for a
   parameter and a call writes a literal that none lists, it is a compile error naming the
   listed values, even where an overload with a plain `str` parameter would take it. So
   `method="RK54"` stays the compile error decision 0065 point 2 makes it.
5. **Functions only.** `Literal` parameters apply to top-level functions, as overloads do.
   Methods and `__init__` wait for overloads of their own (idea I.505).
6. **Literals separate generic overloads.** Overloads may be generic when each lists literals
   for the same parameter and no literal appears twice. At most one more overload may take
   that parameter as its plain type, as the fallback for a variable. The library checks this
   where it defines the overloads, as the decision's own point 6 does. The chief designer chose
   this on 2026-12-05 at 12:21 UTC (card 83, "Literals separate generics"): `solve_ivp`,
   `quad` and the functions of row 3.20 are generic, since they pass `args` through, and point
   6 of the decision alone allows one generic overload among concrete ones.

A signature reads:

```python
def solve_ivp(fun, t_span, y0, method: Literal["RK45"] = "RK45", ...) -> OdeResult
def solve_ivp(fun, t_span, y0, method: Literal["DOP853"], ...) -> OdeResult
def solve_ivp(fun, t_span, y0, method: str, ...) -> Raises[OdeResult, ValueError]
```

The first two run one integrator each, so only that integrator is compiled for the call; the
third picks one by name at run time and raises `ValueError` for a name it does not know.

### What moves onto it

- `solve_ivp`'s `method=`, which the checker routes in `crates/checker/src/body/integrate.rs`.
  Its `events=`, `terminal=` and `direction=` forms stay there until a `Callable` parameter can
  be left out (idea I.505).
- `quad`'s `weight=`, routed in the same file ([decision 0065](0065-integrate-api.md),
  amendment of 2026-12-02). A weight in a variable stays a compile error, since no overload
  takes a plain `str` weight.
- `gzip.open` and `lzma.open` with a text mode such as `"rt"`, routed by `text_mode_open` in
  `crates/checker/src/body/library.rs`.
- The `method=` of `root_scalar`, `least_squares` and `minimize` (row 3.20) is written this way
  from the start.

### Alternatives considered

- **Adopt after row 3.20.** Row 3.20 would add a checker hook like `solve_ivp`'s for each of
  three functions, to be moved later.
- **Keep a checker hook for each function.** Library-specific code stays in the checker, which
  rule 1 of [`CONTRIBUTING.md`](../../CONTRIBUTING.md) asks to avoid.

### Consequences

- The checker's overload chooser gains one kind of parameter type and one rank, and loses the
  hooks above.
- An error is plainer where a hook wrote its own: `quad` with `points=` beside `weight=`, or
  without `wvar=`, becomes the error for a call no overload accepts, which lists each overload.
- `Literal` is the spelling of Python's `typing.Literal`, so a signature reads as SciPy's stubs
  do. User code cannot write it, as it cannot write overloads.

## Amendment, 2026-12-05: required keywords separate generic overloads

The chief designer chose this on 2026-12-05 at 16:00 UTC (card 86, "Required keywords
separate"). SciPy's `newton` is one function that runs the secant method, Newton's method or
Halley's method, according to whether `fprime` and `fprime2` are given. Those are functions,
and a `Callable` parameter cannot be left out, so each method needs an overload of its own
(row 3.20.1). The overloads are generic, since they pass `args` through, and the amendment
above separates generic overloads only by literals.

1. **Required keywords separate generic overloads.** Generic overloads may share a name when,
   of any two of them, one has a required keyword parameter that the other lacks. A required
   keyword parameter is keyword-only and has no default. The library checks this where it
   defines the overloads, as point 6 of the decision does.

The card said each overload has a required keyword the others lack. The rule is written
pairwise because that is the only reading under which the card's three `newton` overloads,
which it approved, can share the name: Halley's overload has `fprime` too.

So `newton` reads:

```python
def newton[*Ts](func, x0, args, ...) -> ...                          # secant
def newton[*Ts](func, x0, args, ..., *, fprime) -> ...               # Newton
def newton[*Ts](func, x0, args, ..., *, fprime, fprime2) -> ...      # Halley
```

A call that names `fprime2` fits only Halley's overload, one that names `fprime` alone only
Newton's, and one that names neither only the secant's, since a keyword the call does not name
leaves an overload that requires it unfit, and a keyword it names leaves one without it unfit.

### Consequences

- `fprime` and `fprime2` must be passed by keyword, where SciPy also takes `fprime` third by
  position.
- A program that holds `fprime` in a variable that may be None cannot pick a method at run
  time; it calls the overload it means.

## Amendment, 2026-12-25: an overload with defaults as a value

Roadmap row 1.7.159. STATUSLINE

Point 5 lets an overloaded name stand for the overload whose signature equals the `Callable`. A
function without overloads fits more: a `Callable` that takes fewer parameters, when each parameter
past the `Callable`'s has a default (decision 0026, amended 2026-12-20). So a function that gained
an overload stopped fitting where it had fitted. Of 0.5.0's functions, `fft`, `ifft`, `trapezoid`,
`splev`, `interpn` and `subplots` had.

1. **An overload with exactly the `Callable`'s parameters is chosen first**, as before.
2. **When there is none, an overload whose further parameters all have defaults fits**, on the terms
   decision 0026 sets for a function without overloads: none of them is `InOut`, and a call through
   the `Callable` passes the defaults. The parameters and the result keep their exact types.
3. **When several fit so, it is a compile error.** A call with the `Callable`'s arguments alone would
   fit the same overloads, so it would be ambiguous too. An overload added to a function therefore
   cannot take a value's place from it unless it makes plain calls ambiguous, which a 1.x release
   never does.

A name read where no `Callable` is expected, `f = trapezoid`, stays an error that lists the
overloads. The rule accepts programs that were refused, and changes none that built.
