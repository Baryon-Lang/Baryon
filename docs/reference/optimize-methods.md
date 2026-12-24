# Gradients, equations and assignment

This page has the parts of `optimize` that work in many variables: `minimize` by methods that use
the gradient, with constraints too, `root` and `fsolve` for systems of equations, `nnls`, and
`linear_sum_assignment` for the cheapest pairing. They have SciPy's names, arguments, results and
steps. Root finders, curve fitting and `minimize` by Nelder-Mead and L-BFGS-B are on [Root finding
and curve fitting](optimize.md).

```python
from math import cos
from optimize import linear_sum_assignment, minimize, root, rosen, rosen_der, rosen_hess


def pair(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([x[0] * cos(x[1]) - 4.0, x[1] * x[0] - x[1] - 5.0])


def main() -> Raises[None, ValueError]:
    x0 = Array([1.3, 0.7, 0.8, 1.9, 1.2])
    best = minimize(rosen, x0)  # BFGS, with the gradient by differences
    print(best.success, best.nit, best.nfev)
    best = minimize(rosen, x0, jac=rosen_der)
    print(best.success, best.nit, best.nfev)
    newton = minimize(rosen, x0, method="Newton-CG", jac=rosen_der, hess=rosen_hess, xtol=1e-8)
    print(newton.message)

    found = root(pair, Array([1.0, 1.0]))
    print(f"{found.x[0]:.6f} {found.x[1]:.6f}", found.message)

    cost = Array([[4.0, 1.0, 3.0], [2.0, 0.0, 5.0], [3.0, 2.0, 2.0]])
    workers, jobs = linear_sum_assignment(cost)
    print(jobs, sum(cost[i, j] for i, j in zip(workers, jobs)))
```

```text
True 25 180
True 25 30
Optimization terminated successfully.
6.504097 0.908414 The solution converged.
[1 0 2] 5.0
```

## Which method

| Call | Method | Use it |
| --- | --- | --- |
| `minimize(fun, x0)`, `method="BFGS"` | Learns the curvature from the gradients | First, for a smooth function without bounds |
| `minimize(fun, x0, method="CG")` | Conjugate gradients, which keep no matrix | For thousands of variables |
| `minimize(fun, x0, method="Newton-CG", jac=jac, hess=hess)` | Newton's steps with the Hessian, the matrix of second derivatives | When you have second derivatives |
| `minimize(fun, x0, ineq=room, eq=line)`, `method="SLSQP"` | [Sequential least squares](#constraints) | With constraints |
| `method="L-BFGS-B"`, `bounds=` | [L-BFGS-B](optimize.md#l-bfgs-b-methodl-bfgs-b) | With bounds |
| `method="Nelder-Mead"` | [A simplex](optimize.md#nelder-mead-methodnelder-mead), no gradient | For a function with noise or corners |

## Gradients

`jac(x, *args)` returns the gradient, an array as long as `x`. Without it BFGS and CG find each
gradient by differences, a call of `fun` for every variable, and reach fewer digits. Newton-CG needs
`jac`; `hess(x, *args)` returns the Hessian and `hessp(x, p, *args)` its product with `p`, which
saves building the matrix. With neither, it takes differences of the gradient.

BFGS gives a `BfgsResult` and the others a `GradientResult`, with SciPy's fields: `x`, `fun`, `jac`,
`success`, `status`, `message`, `nit`, `nfev` and `njev`, then `hess_inv` for BFGS and `nhev` for
the others. A search that fails says so there and never raises, so look at `success`. `gtol` ends
BFGS and CG and `xtol` ends Newton-CG; `tol` sets either.

`rosen`, `rosen_der`, `rosen_hess` and `rosen_hess_prod` are Rosenbrock's function, the usual test
of a method, with its derivatives.

## Constraints

`minimize` by SLSQP keeps every value that `ineq(x, *args)` returns at 0 or above, and every value
of `eq(x, *args)` at 0. Each is one function that returns an array, so SciPy's list of constraints
becomes at most two functions ([decision 0071](../decisions/0071-optimize-api.md)):

```python
from optimize import minimize, rosen, rosen_der


def room(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([1.0 - x[0] - 2.0 * x[1], 1.0 - x[0] ** 2 - x[1], 1.0 - x[0] ** 2 + x[1]])


def line(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([2.0 * x[0] + x[1] - 1.0])


def main():
    bounds = (Array([0.0, -0.5]), Array([1.0, 2.0]))
    found = minimize(
        rosen, Array([0.5, 0.0]), jac=rosen_der, ineq=room, eq=line, bounds=bounds, ftol=1e-9
    )
    print(f"{found.x[0]:.6f} {found.x[1]:.6f}", found.nit, found.message)
```

```text
0.414945 0.170111 4 Optimization terminated successfully
```

`ineq_jac` and `eq_jac` give the constraints' Jacobians, a row for each value, for all of the
constraints or none, and with `jac`. `bounds` hold at every call of a function; the other
constraints hold at the end and can be broken on the way, so a function that fails outside them
needs bounds.

`multipliers` in the `SlsqpResult` say what each constraint costs, those of `eq` first: how much
the least value would fall for each unit of room more. 0 means the constraint does not matter there.

`nnls(A, b)` solves one common case at once: the values, none below zero, that make `A @ x` closest
to `b`. A NaN or an infinity in either stops the program.

## Systems of equations

`root(fun, x0)` finds where every value of `fun(x, *args)` is zero, by Powell's hybrid method. `fun`
returns as many values as there are variables. Give the Jacobian, a row for each function and a
column for each variable, as `jac=` if you have it. The `RootResult` has SciPy's fields.
`fsolve(func, x0, fprime=...)` gives the point alone, with a `RuntimeWarning` if the search failed.

The answer depends on `x0`, and a system can have many roots or none. For one equation in one
variable a bracket is safer: [`brentq`](optimize.md).

## Assignment

`linear_sum_assignment(cost)` pairs each row with a column of its own so that the sum of
`cost[i, j]` is least, or greatest with `maximize=True`, and returns the rows and their columns. A
matrix need not be square. An infinite cost forbids a pair. The time grows as the cube of the size.

## Accuracy

The tests compare every call with SciPy 1.18.1. The searches take the same steps: the counts are
equal, and the points agree to 5 decimals for `minimize` and 12 for `root`. Of several assignments
that cost the same you get SciPy's.

## Differences from SciPy

- Options are keyword arguments, not an `options` dict
  ([decision 0071](../decisions/0071-optimize-api.md)).
- `method` is a literal in the call, not a variable. `callback`, `disp`, `return_all`, `jac=True`
  and the names of difference schemes, such as `jac="3-point"`, are not built.
- With `bounds` write `method="L-BFGS-B"`; SciPy chooses it for you.
- `nfev` and `njev` count the calls Baryon makes. SciPy's `root` adds two that look at the
  function's shape, and its Newton-CG without a Hessian asks again for a gradient it already has, so
  its `njev` is larger.
- `root` has the method `"hybr"` alone, without `band` and `diag`; for more equations than
  variables take [`least_squares`](optimize.md#least-squares).
- SLSQP takes `ineq=` and `eq=` in place of `constraints=[...]`. For constraints that no point can
  meet both report a failure, but `status` can be 4, 8 or 9 where SciPy has another of them.
- Not built: the methods Powell, TNC, COBYLA, COBYQA and the trust regions.
