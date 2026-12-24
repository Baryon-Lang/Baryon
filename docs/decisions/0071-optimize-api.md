# 0071. `optimize` keeps SciPy's names, root finders first, with `curve_fit`'s model taking numbers or an array

Status: Accepted
Date: 2026-12-05
Roadmap: 3.20

## Context

Row 3.20 ports `scipy.optimize` under SciPy's names
([decision 0054](0054-scipy-module-names.md)). It covers root finders, least squares and curve
fitting by Levenberg-Marquardt, Nelder-Mead and constrained minimization by SLSQP. AstroPy's
fitters rely on it. Every one of these functions takes a function, so the rules of
[decision 0026](0026-functions-as-arguments.md) apply:

- A function passed as an argument is compiled once for each function passed, with its call
  inlined. It must be a module-level function.
- `args=(a, b)` works through variadic generics, `*Ts`.
- A `Callable` cannot be stored in a struct field, list, array or dict.

Two facts, checked on main b0797bc on 2026-12-02, shape the plan:

- **SciPy's `curve_fit` model cannot be written yet.** SciPy calls the model as
  `f(xdata, *params)`, with the parameters as separate arguments. `*Ts` cannot be bounded
  (`def fit[*Ts: f64]` is a parse error), and `p0[0]` of a `tuple[*Ts]` has the type `*Ts`, not
  `f64`. `len(p0)` and `for v in p0` pass the checker but are not lowered. Only spreading works,
  so `curve_fit` cannot read, update or rebuild its parameters in that form.
- **SLSQP's constraints are dicts holding functions**, `{"type": "ineq", "fun": g}`, which
  0026 does not allow.

The chief designer chose on 2026-12-05 (card 77, "SciPy's names, smallest first").

## Decision

### 1. SciPy's names and calls, smallest first

The functions keep SciPy's names and calls, and come in this order:

1. The root finders: `brentq`, `brenth`, `ridder`, `bisect`, `newton`, `root_scalar` and
   `minimize_scalar`.
2. `least_squares` and `curve_fit`, by Levenberg-Marquardt with MINPACK's steps.
3. `minimize` with Nelder-Mead.
4. SLSQP.

### 2. `curve_fit`'s model takes its parameters as an array

`curve_fit` calls its model as `f(x, p)`, with `p` an `Array[f64, 1]`, where SciPy calls
`f(x, *p)`. SciPy's spread form follows once `*Ts` can be bounded to `f64`, which needs an
amendment to 0026 and its own card.

### 3. Results are structs with SciPy's field names

Results are structs with SciPy's fields, read as attributes, as `OdeResult` is
([decision 0065](0065-integrate-api.md) point 4).

### 4. Failure follows decision 0065

`minimize` reports a failure in its result, as SciPy does. `curve_fit` and `brentq` raise, as
SciPy does.

### 5. SLSQP's constraints wait for their own record

SLSQP's constraints need functions held in a container, which 0026 rules out. They wait for a
record of their own, so SLSQP comes last and blocks nothing before it.

## Alternatives considered

- **Amend 0026 first, so `*Ts` can be bounded to `f64`, and give `curve_fit` SciPy's spread
  form from the start.** Ported models would run unchanged, but `curve_fit` would wait on a
  language change of unknown size.
- **`curve_fit` and `least_squares` first, then the root finders.** This puts first what data
  fitting and AstroPy use most, but the largest piece lands first, and the small root finders
  wait weeks.
- **Hold row 3.20 until stored functions for SLSQP have a record.** One design would then cover
  all of `optimize`, and nothing would ship in the meantime.

## Consequences

- The root finders, a few days of work, are useful first.
- A SciPy `curve_fit` model is rewritten to take an array until the spread form lands (it did, for
  up to six parameters, with the amendment of 2026-12-24).
- `method=` of `root_scalar`, `minimize_scalar` and `minimize` is written as a literal and picks
  an overload, under [decision 0067](0067-library-overloading.md) as amended on 2026-12-05, so
  only the methods a program names are compiled.

## Amendment, 2026-12-05: a method's options are keyword arguments

The chief designer chose this on 2026-12-05 at 16:01 UTC (card 87, "Keyword arguments per
method"). SciPy's `minimize` and `minimize_scalar` take a method's settings as a dict,
`options={"xatol": 1e-5, "maxiter": 500}`, whose values have different types. A Baryon dict
holds one type of value, and `method=` already picks an overload (point 1's consequence above).

1. **Each method's options are typed keywords on its own overload.** The overload of
   `minimize` or `minimize_scalar` for a method takes that method's options as keyword
   arguments with SciPy's names and defaults: `minimize(f, x0, method="Nelder-Mead",
   xatol=1e-5, maxiter=500)`. A misspelled option or a wrong type is a compile error.
2. **The reference shows the rewrite.** SciPy's `options={...}` call is written as keywords,
   and the reference page says so where it lists each method's options.

### Consequences

- A SciPy call with `options=` is rewritten by hand, key for keyword.
- An option another method takes is a compile error, where SciPy warns that it is unknown.

## Amendment, 2026-12-06: SLSQP takes one function per kind of constraint

The chief designer chose this on 2026-12-06 at 17:35 UTC (card 88, "One function per kind of
constraint"). It settles point 5. SciPy 1.18 takes SLSQP's constraints as a list of dicts,
`{"type": "ineq" or "eq", "fun": g, "args": ...}`, or as `NonlinearConstraint` objects, and
[decision 0026](0026-functions-as-arguments.md) rules out storing a function in a struct, list
or dict.

1. **`minimize` takes `ineq=` and `eq=` functions.** With SLSQP, `minimize` takes an `ineq=`
   function and an `eq=` function, each returning an array of its constraints. The language
   does not change.
2. **SciPy's list of dicts is rewritten by hand.** The reference says so.

### Consequences

- A SciPy call with `constraints=[...]` is rewritten as one `ineq=` function and one `eq=`
  function.
- SciPy's dict form could be added beside it later, if stored functions are ever built.

## Amendment, 2026-12-24: a model of one to six parameters may take them one by one

The chief designer accepted this amendment on 2026-12-24.

Point 2 left SciPy's `f(x, a, b)` until `*Ts` can be bounded to `f64`. Most fitting scripts are
written that way, and it was the commonest reason one of 26 everyday physics scripts did not build.

1. **`curve_fit` has an overload for each number of parameters from one to six.** The model is a
   `Callable[[Array[f64, 1], f64, f64], Array[f64, 1]]`, for two, and `p0` may be left out, which
   starts the search from 1 for each, as in SciPy. `bounds=` works too. For one parameter the
   guess and the two bounds are plain numbers, `p0=1.0`; SciPy's other spelling, `p0=[1.0]`, is
   refused, and the error says what to write.
2. **The form that takes one array stays**, for more than six parameters or a number that is not
   fixed.
3. **One fitter serves both.** The overload of two hands on `lambda x, p: f(x, p[0], p[1])`, so the
   steps and the bits are the same. A lambda may read `f` since roadmap 1.7.136.

### Consequences

- A SciPy model of up to six parameters is copied with its types added, no longer rewritten.
- A general form, `*Ts` bounded to `f64`, may replace the six overloads later. It would take every
  model they take, so no program would change.
