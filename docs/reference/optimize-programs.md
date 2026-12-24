# Linear programs

A linear program looks for the least cost when the cost and every limit are sums: how much of each
product to make on the hours the machines have, how to blend at the least price. `linprog` and
`milp` in `optimize` solve them, with the second for values that must be whole numbers. Because
everything is a sum, the answer is the best of all points, not one near a start.

```python
from math import inf
from optimize import LinearConstraint, linprog, milp


def main():
    # Two products earn 3 and 5 each, on three machines with 4, 12 and 18 hours.
    hours = Array([[1.0, 0.0], [0.0, 2.0], [3.0, 2.0]])
    plan = linprog(Array([-3.0, -5.0]), A_ub=hours, b_ub=Array([4.0, 12.0, 18.0]))
    print(plan.x, -plan.fun, plan.message)
    print("one hour more changes the cost by", plan.ineqlin.marginals)

    # Which of eight things to take, each whole or not at all, up to a size of 100.
    sizes = Array([[21.0, 11.0, 15.0, 9.0, 34.0, 25.0, 41.0, 52.0]])
    values = Array([22.0, 12.0, 16.0, 10.0, 35.0, 26.0, 42.0, 53.0])
    taken = milp(
        -1.0 * values,
        integrality=Array.fill(8, 1),
        bounds=(Array([0.0]), Array([1.0])),
        constraints=LinearConstraint(sizes, Array([-inf]), Array([100.0])),
    )
    print(taken.x, -taken.fun)
```

```text
[2. 6.] 36.0 Optimization terminated successfully.
one hour more changes the cost by [ 0.  -1.5 -1. ]
[1. 1. 0. 1. 1. 1. 0. 0.] 105.0
```

## `linprog`

`linprog(c, A_ub, b_ub, A_eq, b_eq, bounds)` finds the `x` with the least `c @ x` for which
`A_ub @ x <= b_ub` and `A_eq @ x == b_eq`. Leave out the pair you do not need. For the greatest
`c @ x` give `-1.0 * c`, and for a `>=` change the sign of its row and right-hand side.

Every value is 0 or above unless you give `bounds`, a pair of arrays: the least values and the
greatest, `-inf` or `inf` where there is no limit. An array of one value is for every variable.

The `LinprogResult` has SciPy's fields. Look at `success` first: `status` is 2 when no point meets
the limits and 3 when the cost falls for ever, and `x` is NaN then. `slack` is the room each
inequality has left. `ineqlin`, `eqlin`, `lower` and `upper` are each a `Marginals`: `residual` is
the room left at each limit, and `marginals` how much the least cost changes for one unit more of
it; 0 means that the limit is not what stops you.

## `milp`

`milp(c, integrality=, bounds=, constraints=)` does the same with whole numbers wherever
`integrality` is 1. Its limits are one `LinearConstraint(A, lb, ub)`, `lb <= A @ x <= ub`, whose
`lb` and `ub` also take an array of one value for every row. It solves the program without the wish
for whole numbers and splits it at a value that is not whole, again and again. That is quick for
tens of variables and can double with each one more in the worst case; `node_limit` stops it, with
`status` 1, the best point so far in `x` and in `mip_dual_bound` a cost that no point can beat. The
result is a `MilpResult`, with `fun`, `success` and `message` as in `LinprogResult`.

## Speed

`linprog` keeps the whole table of the program, so a step costs its rows times its columns.
On random programs with as many limits as variables it takes 0.2 ms for 50, 6 ms for 200 and 0.29 s
for 500, where SciPy takes 14, 41 and 260 ms (one core of a 2.3 GHz Xeon, `--release`). For
thousands of both, most of them zeros, SciPy's sparse method is the better tool.

## Accuracy

The tests compare every field but the counts with SciPy 1.18.1, for the examples of SciPy's guide
and for programs of up to 60 limits and 40 variables: the points, costs and marginals agree to 8
decimals.

## Differences from SciPy

- A NaN or an infinity in `c`, a matrix, `b_ub` or `b_eq` stops the program with a message that
  names the argument, where SciPy raises `ValueError`. Leave out a row that sets no limit.
- `bounds` is a pair of arrays, not a list of pairs, as everywhere in `optimize`
  ([decision 0071](../decisions/0071-optimize-api.md)). `bounds=[(0, None), (-3, 5)]` becomes
  `bounds=(Array([0.0, -3.0]), Array([inf, 5.0]))`.
- The method is a simplex of our own, where SciPy calls the HiGHS library. `nit`, the words of
  `message` and `mip_node_count` differ. Where several points have the same least cost, the two can
  give different ones.
- `constraints` of `milp` is one `LinearConstraint`: put the rows of several into one matrix.
- `integrality` is 0 or 1 and belongs to `milp`; `linprog` has no `integrality`, `method`,
  `options`, `callback` or `x0`.
- `milp` has `node_limit` as a keyword and no `time_limit`, `mip_rel_gap`, `presolve` or `disp`. It
  goes on until no better point is possible.
