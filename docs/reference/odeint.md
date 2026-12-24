# `odeint`, SciPy's older solver

`odeint` of the `integrate` module solves ordinary differential equations as
`scipy.integrate.odeint` does (roadmap 3.19.12). SciPy keeps it for the many programs that use it
and points new ones to [`solve_ivp`](differential-equations.md); so does Baryon.

```python
from integrate import odeint
from math import pi, sin


def pendulum(y: Array[f64, 1], t: f64, b: f64, c: f64) -> Array[f64, 1]:
    # y[0] is the angle in radians and y[1] how fast it changes.
    return Array([y[1], -b * y[1] - c * sin(y[0])])


def main() -> Raises[None, ValueError]:
    t = Array.linspace(0.0, 10.0, 5)
    sol = odeint(pendulum, Array([pi - 0.1, 0.0]), t, args=(0.25, 5.0))
    for i in range(len(t)):
        print(f"{t[i]:5.1f} s {sol[i, 0]:8.4f} {sol[i, 1]:8.4f}")
```

```text
  0.0 s   3.0416   0.0000
  2.5 s  -1.4281  -2.2067
  5.0 s   1.1661  -1.6438
  7.5 s   0.8338   1.0195
 10.0 s   0.0200   1.5678
```

The function takes the state first and the time second, the other way round from `solve_ivp`'s;
`tfirst=True` takes `func(t, y, *args)`, so that one function serves both. The state is an
`Array[f64, 1]`, or an `f64` for a single equation. The first of the times is where `y0` holds, and
the others go up from it, or down. The result has a row for each time and a column for each
equation.

## Stiff equations

`odeint` is LSODA, from ODEPACK. It starts with a method for easy equations, looks as it goes
whether they have turned stiff, and then changes to one that needs the Jacobian: the derivative of
every rate with respect to every component. Without `Dfun` it finds the Jacobian by calling `func`
once more for each component. `Dfun(y, t, *args)` gives it as an `Array[f64, 2]`, a row for each
rate; with `col_deriv=True`, a column for each.

In a line of cells that touch only their neighbours most of the Jacobian is zero. `ml` and `mu` say
how many diagonals below and above the main one are not. A step then costs of the order of `n`
instead of `n` cubed, and finding the Jacobian takes `ml + mu + 1` calls instead of `n`:

```python
from integrate import odeint


def heat(y: Array[f64, 1], t: f64, rate: f64) -> Array[f64, 1]:
    n = len(y)
    dydt = Array.zeros(n)
    for i in range(1, n - 1):
        dydt[i] = rate * (y[i - 1] - 2.0 * y[i] + y[i + 1])
    return dydt


def main() -> Raises[None, ValueError]:
    # A rod of 2,000 cells whose left end is kept hot.
    rod = Array.zeros(2000)
    rod[0] = 100.0
    t = Array([0.0, 1.0, 10.0])
    # The first second takes 807 steps, more than the 500 allowed without `mxstep`.
    sol = odeint(heat, rod, t, args=(5000.0,), ml=1, mu=1, mxstep=9000)
    print(f"{sol[1, 50]:.3f} {sol[2, 50]:.3f}")
```

```text
61.707 87.437
```

With a band, `Dfun` gives one row for each diagonal: entry `(i, j)` stands in row `mu + i - j`,
column `j`.

## Arguments

| Argument | Meaning |
| --- | --- |
| `func`, `y0`, `t` | The rates, the state at `t[0]` and the times wanted |
| `args=()` | What `func` and `Dfun` take after the state and the time |
| `Dfun=`, `col_deriv=False` | The Jacobian, and whether it is given by columns |
| `ml=None`, `mu=None` | Diagonals of the Jacobian below and above the main one |
| `rtol=1.49012e-8`, `atol=1.49012e-8` | Allowed error of a step, relative to the state and absolute |
| `tcrit=None` | Times no step may cross, where the rates jump; list them among `t` |
| `h0=0.0`, `hmax=0.0`, `hmin=0.0` | The first, longest and shortest step; 0.0 leaves it to the solver |
| `mxstep=0` | The most steps between two of the times; 0 for 500 |
| `mxordn=0`, `mxords=0` | The highest order of the two methods; 0 for 12 and 5 |
| `tfirst=False` | Whether the functions take the time first |

Everything after `args` is passed by keyword. A solver that stops early, as when `mxstep` is too
small, warns with `ODEintWarning` in SciPy's words. The row it stopped before holds the last state it
reached, and the rows after that hold `nan`. Times that turn round, and a negative tolerance, `hmax`,
`hmin`, `mxstep`, `mxordn` or `mxords`, raise `ValueError`. A `func` that does not give one rate for
each value of the state stops the program.

## How it differs from SciPy

- The steps are SciPy 1.18.1's, translated from its C. On the pendulum, Van der Pol's oscillator
  at `mu = 1000` and the guide's reaction and diffusion, the results agree to 9 digits or more,
  far closer than either is to the true solution.
- `full_output=True` is not taken: its second value is a dict of values of different types.
- `rtol` and `atol` are one number each. Scale the equations if they need different ones.
- `y0` and `t` are arrays, not lists, and `func` returns an array.
- After a failure SciPy leaves whatever the memory held in the rows it did not reach.
- SciPy 1.18.1 ignores `hmin`; here it holds.
- `solve_ivp` does not take `method="LSODA"` yet; its `"Radau"` and `"BDF"` are for stiff equations.
