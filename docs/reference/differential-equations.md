# Solving differential equations

`solve_ivp` of the `integrate` module solves an ordinary differential equation from its starting
value, as `scipy.integrate.solve_ivp` does (roadmap 3.19.7,
[decision 0065](../decisions/0065-integrate-api.md)). This page continues
[Numerical integration](integration.md), which covers the rest of the module, how it is
validated and how it differs from SciPy.

## `solve_ivp`: solving an ODE

`solve_ivp(fun, t_span, y0)` solves the initial value problem `dy/dt = fun(t, y)` with
`y(t_span[0]) = y0`, from `t_span[0]` to `t_span[1]`, as `scipy.integrate.solve_ivp` does with
its default method, RK45. RK45 is the Dormand-Prince pair of explicit Runge-Kutta formulas, of
orders 5 and 4: each step calls `fun` six times, and the difference between the two orders
estimates the step's error. A step whose error is too large is retried shorter; a good step
makes the next one longer. The state `y` may be an `f64`, for one equation, or a `Fixed` vector or
an `Array[f64, 1]`, for a system:

```python
from math import cos
from integrate import solve_ivp

State = Fixed[f64, (2,)]


def spring(t: f64, y: State, omega: f64) -> State:
    # y[0] is the position in metres and y[1] the velocity in metres per second.
    return State(y[1], -omega * omega * y[0])


def main():
    result = solve_ivp(spring, (0.0, 10.0), State(1.0, 0.0), args=(2.0,), rtol=1e-8, atol=1e-10)
    last = len(result.t) - 1
    print(f"{result.message} {len(result.t)} steps, {result.nfev} calls of spring")
    print(f"x(10) = {result.y[0, last]:.8f}, exact {cos(20.0):.8f}")
```

This prints `251 steps, 1604 calls of spring` and `x(10) = 0.40808205, exact 0.40808206`, the
step counts SciPy gives for the same call.

| Parameter | Meaning | Default |
| --- | --- | --- |
| `fun` | The right-hand side, `fun(t, y, *args)`, returning `dy/dt` as the same type as `y` | |
| `t_span` | `(t0, t_bound)`, a `tuple[f64, f64]`; `t_bound < t0` integrates backwards | |
| `y0` | The starting state, an `f64`, a `Fixed` vector of `f64` or an `Array[f64, 1]` | |
| `method` | The integrator, in SciPy's spelling: `"RK45"` or `"DOP853"` (see below), or `"Radau"` or `"BDF"` for a stiff equation (see [Stiff equations](#stiff-equations-radau-and-bdf)) | `"RK45"` |
| `t_eval` | The times to report the state at, an `Array[f64, 1]` within `t_span` and in the run's direction; `None` reports every step | `None` |
| `dense_output` | Whether to keep each step's interpolant, so `sol(t)` gives the state at any time (see below) | `False` |
| `args` | A tuple passed on to `fun` after `t` and `y` | `()` |
| `events` | A function `events(t, y, *args)` whose zero crossings to find, passed by keyword (see [Events](#events)) | none |
| `jac` | With `"Radau"` or `"BDF"`, a function `jac(t, y, *args)` giving the Jacobian, passed by keyword (see [Stiff equations](#stiff-equations-radau-and-bdf)) | finite differences |
| `first_step` | The size of the first step; `None` picks it by SciPy's rule | `None` |
| `max_step` | The longest step allowed | `inf` |
| `rtol`, `atol` | Each step keeps its error in each element below `atol + rtol * abs(y)`; `rtol` below 2.2e-14 is raised to it | `1e-3`, `1e-6` |
| `terminal`, `direction` | With `events`, which events stop the run and which crossings count (see [Events](#events)) | `None` |

The result is an `OdeResult` with SciPy's 11 fields, read as attributes:

| Field | Value |
| --- | --- |
| `t` | The times of the steps, an `Array[f64, 1]`, from `t0` to where the run stopped; with `t_eval`, the times of `t_eval` the run reached |
| `y` | The state at each time, an `Array[f64, 2]` of shape `(len(y0), len(t))`; an `f64` state has length 1 |
| `nfev` | How many times `fun` was called |
| `njev`, `nlu` | Jacobians computed and LU factorizations made by Radau and BDF: 0 for RK45 and DOP853 |
| `status`, `success`, `message` | 0, `True` and SciPy's text when the run reached `t_bound`; 1, `True` and `A termination event occurred.` when a terminal event stopped it; -1 and `False` when it failed |
| `sol` | The continuous solution, an `OdeSolution` with `dense_output=True` and `None` without |
| `t_events`, `y_events` | With `events`, a list with one entry for each event: its times, an `Array[f64, 1]`, and its states, an `Array[f64, 2]` with one row an occurrence; `None` without `events` |

With `t_eval`, the run takes the same steps, and the state at each time asked for comes from
the step that covers it, through RK45's fourth-order interpolant, as in SciPy. A `t_span` with
no length reports none of them, as SciPy does. A time outside `t_span`, or times out of order,
panic with SciPy's message.

`method=` is chosen when compiling
([decision 0065](../decisions/0065-integrate-api.md#2-method-is-a-string-chosen-when-compiling-when-it-is-a-literal)).
Written as a literal, or left out, it picks the integrator at compile time, and only that one is
compiled: `solve_ivp` has an overload for each method, whose `method` parameter lists it as a
literal ([decision 0067](../decisions/0067-library-overloading.md), amendment of 2026-12-05). A
literal that names no method built, such as `"RK54"`, is a compile error that lists the methods:

```text
error: `"RK54"` is not a `method` that `solve_ivp` takes
 --> main.byn:9:55
  |
9 |     result = solve_ivp(decay, (0.0, 1.0), 1.0, method="RK54")
  |                                                       ^^^^^^ not one of the listed values
  = note: `method` takes "RK45", "DOP853", "Radau", "BDF"
```

A method held in a variable is picked at run time: the call then raises
`ValueError` for an unknown name, so it needs a `try` or a `Raises` like any call that raises.
All four methods are then compiled for `fun`.

`method="DOP853"` is Dormand and Prince's method of order 8, SciPy's choice for tight
tolerances. Each step calls `fun` twelve times, twice RK45's six, but its steps are far longer
when `rtol` is small. For the spring above with `rtol=1e-10` and `atol=1e-12`,

```python
result = solve_ivp(
    spring, (0.0, 10.0), State(1.0, 0.0), "DOP853", args=(2.0,), rtol=1e-10, atol=1e-12
)
```

takes 66 steps and 782 calls of `spring` to reach `x(10) = 0.4080820619`, where RK45 takes 635
steps and 3878 calls for `0.4080820617`; the exact value is `0.4080820618`. Both counts are
SciPy's. With `t_eval`, a step that covers a time asked for calls `fun` three more times to
build DOP853's seventh-order interpolant, as SciPy's does.

With `dense_output=True`, `sol` is an `OdeSolution`, SciPy's continuous solution: called as
`sol(t)`, it gives the state at the time `t` as an `Array[f64, 1]` of `len(y0)` elements, read
from the interpolant of the step that covers `t`, and `sol.ts` holds the times between the steps.
A time outside the run is read from the nearest step's interpolant, so it extrapolates, as
SciPy's does. `sol` may be `None`, so give it a name and check it before calling it:

```python
def main():
    result = solve_ivp(spring, (0.0, 10.0), State(1.0, 0.0), dense_output=True, args=(2.0,))
    sol = result.sol
    if sol is not None:
        x = sol(2.5)[0]
        print(f"x(2.5) = {x:.6f}, exact {cos(5.0):.6f}, from {len(sol.ts) - 1} steps")
```

This prints `x(2.5) = 0.284806, exact 0.283662, from 25 steps`, SciPy's numbers: RK45's
interpolant at the default tolerances is as accurate as its steps. Dense output keeps
`(terms + 1) * len(y0)` numbers a step, 4 for Radau, 5 for RK45 and 8 for DOP853 and BDF,
and with DOP853 it costs three more calls of `fun` a step, to build each interpolant.

### Stiff equations: Radau and BDF

An equation is **stiff** when some part of its solution settles far faster than the rest changes,
as in a chemical reaction whose rates are a billion apart. RK45 and DOP853 are explicit: they
must keep every step as short as the fastest part, even long after it has settled, so they crawl
or fail. `method="Radau"` and `method="BDF"` are implicit: each step solves an equation for the
new state, which costs more, and its length then depends only on the accuracy asked for.

- **Radau** is the Radau IIA method, a Runge-Kutta method of order 5 with three stages. It suits
  tight tolerances.
- **BDF** is the backward differentiation formula of order 1 to 5, chosen as it goes. It fits the
  last few steps, so a step costs less than Radau's but there are more of them.

Both solve their equation by Newton's method, which needs the Jacobian of `fun`: the matrix whose
element `[i, j]` is the derivative of `fun(t, y)[i]` by `y[j]`. Left out, it comes from finite
differences, at `len(y0)` calls of `fun` each time, or a few more. Passed as `jac=`, a function of
`fun`'s arguments that returns an `Array[f64, 2]`, it saves those calls:

```python
from integrate import solve_ivp


def reactions(t: f64, y: Array[f64, 1]) -> Array[f64, 1]:
    # The amounts of three substances; the rates 0.04, 1e4 and 3e7 are a billion apart.
    slow = 0.04 * y[0]
    back = 1e4 * y[1] * y[2]
    fast = 3e7 * y[1] * y[1]
    return Array([back - slow, slow - back - fast, fast])


def jacobian(t: f64, y: Array[f64, 1]) -> Array[f64, 2]:
    # Row i holds the derivatives of the i-th rate by y[0], y[1] and y[2].
    return Array([
        [-0.04, 1e4 * y[2], 1e4 * y[1]],
        [0.04, -1e4 * y[2] - 6e7 * y[1], -1e4 * y[1]],
        [0.0, 6e7 * y[1], 0.0],
    ])


def main():
    y0 = Array([1.0, 0.0, 0.0])
    radau = solve_ivp(reactions, (0.0, 100.0), y0, method="Radau")
    bdf = solve_ivp(reactions, (0.0, 100.0), y0, method="BDF", jac=jacobian)
    print(f"Radau: {radau.nfev} calls, {radau.njev} Jacobians, {radau.nlu} factorizations")
    print(f"BDF:   {bdf.nfev} calls, {bdf.njev} Jacobians, {bdf.nlu} factorizations")
```

```text
Radau: 208 calls, 11 Jacobians, 50 factorizations
BDF:   123 calls, 5 Jacobians, 19 factorizations
```

Both counts are SciPy's. RK45 cannot solve this at the same tolerances: its state blows up and the
run stops with `status` -1 before t = 2, in SciPy as here.

Each factorization costs about `n³` multiplications for a state of `n` elements, and each Jacobian
holds `n²` numbers, so these methods suit up to about a thousand equations. From 100 equations on,
Radau brings a Jacobian that has served two step lengths to Hessenberg form, in which a new length
costs `n²` (roadmap 3.10.50). `nlu` counts as SciPy's does, whichever way a length was prepared. A small `Fixed` state
is passed to `fun` without allocating, as with the other methods; the Newton steps work on arrays
either way.

`jac=` needs the method written in the call as `method="Radau"` or `method="BDF"`; with RK45 or
DOP853, which use no Jacobian, it is a compile error, where SciPy warns. As `events=`, it is
passed by keyword, and with it so are `method` and the arguments after it. `jac=` and `events=`
together are not built yet, so with `events=` the Jacobian comes from finite differences. A
Jacobian that is not `len(y0)` by `len(y0)` panics.

### Events

An event is a time where a function of the solution crosses zero, such as a ball reaching the
ground. `events=` takes one function that gives every event's value at once (card 73): an
`f64` for one event, or a `Fixed` vector or `Array[f64, 1]` whose element `i` is event `i`.
After each step, an event whose value changed sign is located on the step's interpolant by
Brent's method, as SciPy's `brentq` with tolerances of 4 × 2.2e-16, and its time and state
are kept in `t_events[i]` and `y_events[i]`.

Two lists on the call say how each event behaves, one entry an event:

- `terminal[i]` of `k` above 0 stops the run at event `i`'s `k`-th occurrence, with `status`
  1. The last time in `t` is then the event's, and the last state is read from the interpolant
  there. 0, the default, never stops it.
- `direction[i]` above 0 counts only crossings from below zero to above, below 0 only crossings
  from above to below, and 0, the default, both.

```python
from integrate import solve_ivp

State = Fixed[f64, (2,)]


def thrown(t: f64, y: State) -> State:
    # y[0] is the height in metres and y[1] the vertical speed in metres per second.
    return State(y[1], -9.81)


def ground_and_top(t: f64, y: State) -> State:
    # Event 0 is the height, zero at the ground; event 1 the speed, zero at the top.
    return State(y[0], y[1])


def main():
    result = solve_ivp(
        thrown, (0.0, 10.0), State(1.5, 12.0), events=ground_and_top, terminal=[1, 0],
        direction=[-1.0, 0.0]
    )
    times = result.t_events
    if times is not None:
        print(f"top at {times[1][0]:.4f} s, ground at {times[0][0]:.4f} s")
```

This prints `top at 1.2232 s, ground at 2.5657 s` and stops there with `status` 1, as SciPy
does. A single event returns an `f64` and may write its settings as single values:
`events=height, terminal=True, direction=-1.0` is `terminal=[1], direction=[-1.0]`. For now
the compiler picks this form only when `terminal=` is written as `True` or `False` or
`direction=` as a number, a current limit of version 0, which has no union of `bool` and
`list`: a `terminal=` held in a `bool` variable is not accepted, so write it as a list then.

The event function takes `args` as `fun` does. It is called once a step, once at `t0`, and
about ten more times for each event located; these calls are not counted in `nfev`. With
DOP853, a step where an event occurs builds the interpolant, three more calls of `fun`, as in
SciPy. With `dense_output`, a run stopped by an event keeps the last step's whole interpolant,
and `sol.ts` ends at the event's time.

`events` is passed by keyword, and with it so are `method` and the arguments after it: a
fourth argument by position beside `events=` is a compile error. A `terminal` or `direction`
of other than one entry an event, a negative `terminal`, or an event that is NaN where it is
located panics with SciPy's message where SciPy has one. The root finder is SciPy's `brentq`
to the bit, so on the same interpolant it finds SciPy's time; but a step's interpolant differs
from SciPy's in its last bits, as the steps do, so an event's time agrees with SciPy's to
about ten digits with RK45, as every other result does.

`t_events` and `y_events` may be `None`, so give each a name and check it, as `sol`. A result
can hand out only one of its fields this way, since taking a field moves it out; to read both,
pass `result.t_events` and `result.y_events` to a function that takes them as parameters.

A run fails, as SciPy's does, when a step would have to be shorter than ten times the spacing of
floats at `t`, as near a singularity: `dy/dt = y * y` from `y(0) = 1` stops just before
`t = 1` with `status` -1 and the message `Required step size is less than spacing between
numbers.`, keeping the steps it took. It never raises. A `max_step` or `first_step` that is not
positive, a negative `atol`, or a `first_step` longer than `t_span` is a mistake in the program
and panics with SciPy's message, where SciPy raises `ValueError`. So is a `t_span` holding a NaN
or an infinite time, which panics with `` `t_span` must hold finite times.``, where SciPy's run
never ends (roadmap 1.9.918). The one exception is an infinite end with a terminal event, which
runs until the event, as in SciPy: `solve_ivp(fall, (0.0, inf), y0, events=height,
terminal=True)`. If the event never comes, neither does the end of the run (roadmap 1.9.2096).

`solve_ivp` takes SciPy's steps and calls `fun` as many times. SciPy forms its sums with BLAS,
whose rounding depends on the processor, so a step's size can differ from SciPy's in its last
bits; over a run the results agree with SciPy's to about ten significant digits, fewer near a
singularity. DOP853's error estimate is a sum of thirteen terms that nearly cancel, so its
rounding moves a step's size more: its results agree to about eight digits. Radau and BDF divide
small differences of large terms, so the times they step to can move in the sixth digit, while
the state at a given time agrees to about eight; where a solution jumps, as van der Pol's does,
rounding can add or drop a step, in SciPy as here. Each step keeps one state; the result stores
`len(t)` states.
