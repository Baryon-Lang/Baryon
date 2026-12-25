# Functions as values

How functions meet the type system, continuing [Types](types.md): default parameter values,
functions passed as arguments, and library functions with more than one signature.
[What works and what is coming](status.md#types) says which parts of this page the compiler builds
into programs yet.

## Default parameter values

A parameter may have a default value, written after its type as in Python. A call that leaves the
argument out gets the default:

```python
DT: Final = 0.25


def drift(position: f64, velocity: f64, dt: f64 = DT, steps: i64 = 8) -> f64:
    """Where a particle moving at a constant `velocity` is after `steps` steps of length `dt`."""
    for step in range(steps):
        position += velocity * dt
    return position


def main():
    print(drift(0.0, 2.0))               # 4.0: dt = 0.25, steps = 8
    print(drift(0.0, 2.0, 0.5))          # 8.0: steps = 8
    print(drift(0.0, 2.0, steps=2))      # 1.0: dt = 0.25
    print(drift(0.0, 2.0, 0.5, steps=3)) # 3.0
```

- The default has the parameter's type, and the compiler checks it as it would an argument: in
  `steps: i64 = 8` the literal is an `i64`, and in `dt: f64 = 1` the `1` is an `f64`. A default
  of the wrong type, such as `dt: f64 = "fast"`, is a compile error at the default.
- Once a parameter has a default, every parameter after it must have one too, as in Python, so
  a call that leaves arguments out leaves out the last ones. An argument after one left out is
  passed by name: `drift(0.0, 2.0, steps=3)`.
- A default may use literals, `Final` constants, arithmetic and calls, but not the function's
  other parameters, which do not exist yet when the default is needed: `dt: f64 = 1.0 / steps`
  is an error that names `steps`.
- In a generic function or a generic class's `__init__`, a parameter of a type parameter's type
  may default to a number literal or the type parameter's conversion of one, as in
  `def scaled[T: Number](x: T, k: T = T(1)) -> T`. A call that leaves `k` out gets the number at
  the type that call gives `T`: `scaled(2.0)` passes `1.0`, and `scaled(3)` passes `1`. Leaving
  out a default of a generic function in any other form, such as `k: T = T(1) + x`, is a
  [listed limit](status.md) of building today. So is leaving out a default of a generic class's
  method that names the class's type parameter, `x: i64 = Holder[V]().count()`, whatever its
  type.
- A `Callable` parameter may default to the name of a module-level function that fits it, as
  Photutils writes `centroid_func=centroid_com`
  ([decision 0026](../decisions/0026-functions-as-arguments.md), amended 2026-12-20). A call
  that leaves the argument out passes that function, as if it had written it, so the call inside
  is still direct (see [Functions as arguments](#functions-as-arguments)):

  ```python
  def com(data: Array[f64, 1]) -> f64:
      return data.sum()


  def first(data: Array[f64, 1]) -> f64:
      return data[0]


  def centroid(data: Array[f64, 1], func: Callable[[Array[f64, 1]], f64] = com) -> f64:
      return func(data)


  a = Array([1.0, 2.0, 3.0])
  print(centroid(a), centroid(a, first))   # 6.0 1.0
  ```

  A default that does not fit the `Callable` is a compile error at the default.
- A struct's fields may have defaults too, under these same rules: see
  [Field defaults](field-defaults.md).

A default is evaluated at each call that leaves the argument out, so every such call gets a value
of its own ([decision 0027](../decisions/0027-default-parameter-evaluation.md)). Python instead
evaluates a default once, when the `def` runs, and shares that one value between every call: a
default list that one call appends to keeps the item for the next call. Here, a default of
`Array.zeros(3)` gives each call a fresh array of zeros. The default is evaluated after the
arguments that were passed, in the order the parameters are declared, and it sees the names of the
function's own module, never the caller's: a default may call a private `_helper` of its module
even when the caller cannot name it. A default that can raise raises from the call, so the function
declares the error in its `Raises[...]` and the caller handles it as one the call raised.

## Parameters passed only by position or only by name

As in Python, a `/` in the parameter list ends the parameters that are passed by position only, and
a `*` starts those that are passed by name only
([decision 0117](../decisions/0117-parameters-passed-in-one-way.md)). Any other may be passed either
way:

```python
def resized(image: Array[f64, 1], /, width: i64, *, smooth: bool = False) -> Array[f64, 1]:
    """The first `width` values of `image`, halved when `smooth`."""
    return image[:width] * (0.5 if smooth else 1.0)


def main():
    row = Array([2.0, 4.0, 6.0])
    print(resized(row, 2, smooth=True))         # [1. 2.]
    print(resized(row, width=1))                # [2.]
```

- `resized(image=row, width=2)` is an error, "`image` of `resized` is passed by position only", so
  the name can change later without breaking a program that calls the function.
- `resized(row, 2, True)` is an error, "`smooth` of `resized` is passed by name only", so a call
  shows what the `True` is for. A parameter after `*` needs no default. The error shows the call
  with the name put in: write `resized(row, 2, smooth=True)`.
- A library function that leaves out an argument of the Python function it follows takes the ones
  after it by name only, so a call copied from Python never means something else. In SciPy's
  `cumulative_trapezoid(y, x, 1.0, 0)` the 0 is the axis, and here it is an error that shows
  `cumulative_trapezoid(y, x, 1.0, initial=0)`
  ([decision 0123](../decisions/0123-arguments-after-a-left-out-one.md)).
- Methods follow the same rule. A method that implements a trait's must take every call the
  trait's takes, so one with a parameter after `*` needs the `*` in the trait too.
- A call of a [function kept as a value](#functions-as-arguments) passes every argument by position.
  It leaves out the parameters after `*`, which get their defaults, and a function that needs one
  of them cannot be a value.

## Functions as arguments

A parameter of type `Callable[[f64, Vec3], Vec3]` takes a function with that signature: the name of
a module-level function, a function of `math`, or a [`lambda`](#a-lambda) written in the call. The
compiler generates one copy of the receiving function per function passed to it, so the passed
function is inlined and the call costs nothing ([decision
0026](../decisions/0026-functions-as-arguments.md)).

- **Passing it on.** The receiving function may pass the parameter on to another `Callable`
  parameter or copy it into a local.
- **A local may hold a module-level function too**, `f = sq`, with or without an annotation:
  `f: Callable[[f64], f64] = sq` checks `sq`'s signature, and `f` is still `sq`, so `f(2.0)` is
  a direct call of `sq`, and a function that raises raises through it.
- **The functions of `math` are values too**: `applied(math.cos)`, `f = math.sqrt`, or a default
  `f: Callable[[f64], f64] = math.exp`. Each takes and gives `f64`, or `f32` where the `Callable`
  takes `f32`; `floor`, `ceil` and `trunc` give an `int`, and `isnan`, `isinf` and `isfinite` a
  `bool`, as their calls do. `math.log` takes one number here, without Python's optional base, and
  `math.fsum` is not a value yet. The other built-in functions, such as `abs`, are not values
  either: write a function around the call.
- **Which function a name holds must be known when compiling.** A conditional expression that
  chooses between two, `applied(sq if k > 0 else cube)`, is an error; call each in its own branch,
  `applied(sq) if k > 0 else applied(cube)`. So is a variable declared `f: Callable[...]` without
  its function. A variable, a tuple or a struct given one `Callable` parameter and then another, in
  an `if` statement or by a second assignment, is reported when building, and so is any assignment
  to a `Callable` parameter, `f = g`: the parameter holds the function passed for the whole call.
  That report comes from the backend, which "does not compile" a `Callable` value yet.
- **In a tuple**, a function keeps its own type, so `t = (sq, 2.0)` and then `t[0](t[1])` is a
  direct call of `sq`. A list may hold such tuples when they all hold one function, and so may a
  struct's generic field: with `b = Box((sq, 2.0))`, `b.value[0](3.0)` calls `sq`. A `Callable`
  parameter in a list's tuples can be called too, `xs = [(f, 1)]` and then `xs[0][0](3.0)` or
  `for h, n in xs`. Read straight out of a struct, `b.value[0](3.0)`, it is an error: write
  `t = b.value` and then `t[0](3.0)`. So is one that a loop, a comprehension or a `match` unpacks
  straight from a struct and then uses, `for h, n in b.items`: write `items = b.items` and then
  `for h, n in items`. So is `(f, 1) if k > 0 else (g, 1)`, or both tuples in one list, for two
  parameters. Two `Callable`
  parameters of one signature that receive different functions are reported when building if either
  is put in a tuple, `t = (f, 1)` or `t = (f, g)`, even one that is never put in a list or a struct;
  call each by its own name instead. A list or a `dict` of functions themselves, `[sq]`, a `dict` of
  such tuples, and an annotation such as `list[Callable[[f64], f64]]` or
  `Callable[[f64], f64] | None` are errors
  ([decision 0095](../decisions/0095-functions-handed-on-to-function-values.md)).
- **A plain type parameter takes no function**: for `def first[T](x: T, y: T) -> T`, `first(sq, sq)`
  is an error, and so is `Box(sq)` for a struct with a field `value: T`. Declare the parameter as a
  `Callable` instead.
- **In a `prange` loop**, a `Callable` parameter or such a local may be called; each iteration
  calls the function directly.

### A `lambda`

A small function can be written where it is passed, as in Python: `lambda star: star[1]` is a
function of one value, `star`, that gives `star[1]`. It is one expression, it may read the variables
of the function around it, and it is written as an argument of a call
([decision 0026](../decisions/0026-functions-as-arguments.md), amended 2026-12-23).

```python
from integrate import IntegrationError, quad


def total(xs: list[f64], f: Callable[[f64], f64]) -> f64:
    out = 0.0
    for x in xs:
        out += f(x)
    return out


def main() -> Raises[None, ValueError | IntegrationError]:
    masses = [2.0, 3.0]
    g = 9.81
    print(total(masses, lambda m: m * g))         # 49.05
    stars = [("Vega", 0.03), ("Sirius", -1.46)]
    stars.sort(key=lambda star: star[1])
    print(stars[0])                               # ('Sirius', -1.46)
    area, error = quad(lambda x: g * x, 0.0, 2.0)
    print(area)                                   # 19.62
```

- **Types** come from the call: `total` takes a `Callable[[f64], f64]`, so `m` is an `f64` and
  `m * g` must be one. A call that says nothing about them, `print(lambda x: x)`, is an error. The
  parameters are plain names, with no default, `*` or `/`.
- **It reads, and never changes.** The variables around it are borrowed while the call runs, so a
  list of a million values is read in place, not copied. A lambda that changes or moves one is an
  error, and so is a call that changes a variable its lambda reads,
  `xs.sort(key=lambda i: xs[i])`: in Python, `xs` is empty while it is sorted, so that raises
  `IndexError`.
- **It is not kept.** `f = lambda x: x`, a lambda in a list and one that is returned are errors, so
  a lambda can never outlive what it reads. Define a function with `def` for those.
- **Its result is new.** Where the call wants a `str` or a list, give a new one: `lambda w: w + "!"`
  is new, and `lambda w: w` is `w` itself, which belongs to the caller, so write
  `lambda w: w.copy()`.
- **An error** the expression raises goes through the call when the `Callable` declares it,
  `Raises[f64, ValueError]`, as a named function's does.
- **Overloads** that take different functions are told apart by what the lambda gives, as
  [Overloaded functions and methods](overloads.md) says.
- **Cost:** what a named function costs there. The call is direct, and the compiler writes a small
  lambda into the loop that calls it. A lambda that reads variables is passed them by reference; one
  that reads none is passed nothing.

A lambda may read a variable that holds a function, so a function turns the one it was given into
the shape another call wants. The call of `model` below is as direct as the rest:

```python
def misfit(model: Callable[[f64, f64], f64], xs: list[f64], ys: list[f64], slope: f64) -> f64:
    return total(xs, ys, lambda x, y: (model(x, slope) - y) ** 2)
```

Not built yet, each an error that says so: a lambda inside a `prange` or `simd` loop, one that reads
the struct an `__init__` is building or a tuple of functions, one that is itself given a function,
and one in the default of a parameter or a field.

### A function with defaulted extra parameters

As in Python, a function fits a `Callable` that takes fewer parameters when every parameter past
the `Callable`'s has a default ([decision 0026](../decisions/0026-functions-as-arguments.md),
amended 2026-12-20). A call through the `Callable` passes those defaults, each computed for that
call as any default is, and the call is still direct:

```python
def com(data: Array[f64, 1], mask: Array[bool, 1] | None = None) -> f64:
    if mask is not None:
        return 0.0
    return data.sum()


def centroid(data: Array[f64, 1], func: Callable[[Array[f64, 1]], f64]) -> f64:
    return func(data)               # calls com(data, None)


print(centroid(Array([1.0, 2.0, 3.0]), com))   # 6.0
```

A left-out parameter that is itself a `Callable` passes the function it defaults to. A local
that holds a function keeps its defaults too: after `f = com`, whether or not `f` is annotated
with such a `Callable`, the call `f(a)` is `com(a)`.

A function that can raise fits a `Callable` that raises the same, `Callable[[f64], Raises[f64,
ValueError]]`, and an error in one of the defaults reaches the caller as the function's own do.
It does not fit a `Callable` that says nothing of errors, `Callable[[f64], T]` with a type
parameter `T` included: `T` stands for the value alone.

The parameters left out must not be `InOut`, since the caller could never see the change, and a
generic function passed with its type arguments written (decision 0092) must take exactly the
`Callable`'s parameters. Each of these is the usual error that shows both signatures.

### Modes in a `Callable`

A `Callable` writes how each parameter takes its argument the way a `def` does: `InOut[T]` for
one the function may change, `Owned[T]` for one it takes over, and a bare `T` for a read-only
borrow ([decision 0077](../decisions/0077-callable-modes.md)). The modes are part of the type, so a
function fits a `Callable` only when every parameter's mode matches, and a call through the
`Callable` is checked and passed exactly as a direct call is: an `Owned` argument moves, and an
`InOut` argument follows the [exclusivity check](values-and-references.md#the-exclusivity-check)
and its statement rule.

```python
def grow(xs: InOut[list[i64]]) -> i64:
    xs.append(7)
    return len(xs)


def apply(f: Callable[[InOut[list[i64]]], i64], xs: InOut[list[i64]]) -> i64:
    return f(xs)


ys = [1, 2]
print(apply(grow, ys))              # 3
print(ys)                           # [1, 2, 7]
```

Passing `grow` where a `Callable[[list[i64]], i64]` is expected is an error that shows both
types, `Callable[[list[i64]], i64]` and `Callable[[InOut[list[i64]]], i64]`. A tuple spread with
`*` into an `InOut` or `Owned` parameter is not built yet; pass that argument by position.

These forms need a function value at run time, which version 0 leaves out. Each is a checker
error that names decision 0026, at the expression or annotation:

- a method read as a value, bound (`s.at`) or through its class (`Scale.double`);
- a generic function read as a value (`twice` in `apply(twice, 1.0)`), except in the
  [standard library](#a-generic-function-in-the-standard-library) with its type arguments written;
- a `Callable` in a struct field, a return type, or inside a parameter's type, such as
  `Callable[[f64], f64] | None` or `list[Callable[[f64], f64]]`: a `Callable` must be a
  parameter's whole type;
- showing a function, `print(f)`, `str(f)` or `f"{f}"`, or a tuple that holds one, and comparing
  two with `==` or `!=`; call the function and show or compare what it computes;
- a struct value with a `__call__` method passed to a `Callable` parameter. The struct can be
  called, `p(3.0)`, but it carries data, so passing it would make it a closure.

Nested functions and module-level variables are errors of their own. To pass a method or a generic
function, wrap it in a module-level function:

```python
def apply(f: Callable[[f64], f64], x: f64) -> f64:
    return f(x)


def twice[T: Float](x: T) -> T:
    return x + x


def twice_f64(x: f64) -> f64:
    return twice(x)


print(apply(twice_f64, 1.5))        # 3.0
```

A function with an optional callback, such as SciPy's `jac=None`, is two functions in version 0:
one that takes the callback and one that does not.

### A generic function in the standard library

The standard library may pass a generic function with every type argument written out, one per
type parameter, `residuals[M]` ([decision 0092](../decisions/0092-generic-functions-as-values.md)).
The value is one instance of the function, and its signature, with the type arguments put in, is
what must fit the `Callable`. A type argument may name the enclosing function's own type
parameter, so each instance of a model fitter passes the residual function made for its model,
and the call is direct, as for any function passed:

```python
def scaled[T: Float](x: T, factor: T) -> T:
    return x * factor


def apply_to[T: Float](f: Callable[[T, T], T], x: T) -> T:
    return f(x, x)


def squared[T: Float](x: T) -> T:
    return apply_to(scaled[T], x)       # squared(3.0) is 9.0
```

The form is for library code only. In a program's own file it is an error, because Python cannot
run `scaled[T]` on a plain function; a program calls the library function, `squared(3.0)`, and
the library passes the instance inside. A generic function whose type parameters include a
`*Ts` cannot be passed this way.

### Extra arguments for a callback

SciPy's solvers take a callback and a tuple `args` of extra values to pass it, as
`solve_ivp(fun, ..., args=(k, m))`. Baryon writes this with a *variadic type parameter*, a type
parameter that stands for a list of types instead of one type. It is written `*Ts` in the type
parameter list; `tuple[*Ts]` is a tuple of those types, and `Callable[[f64, *Ts], f64]` a function
that takes an `f64` and then one argument of each. A call spreads a tuple into separate
arguments with `*`, `f(x, *args)` ([decision 0026](../decisions/0026-functions-as-arguments.md),
amended).

```python
def apply[*Ts](f: Callable[[f64, *Ts], f64], x: f64, args: tuple[*Ts] = ()) -> f64:
    return f(x, *args)


def double(x: f64) -> f64:
    return 2.0 * x


def line(x: f64, slope: f64, offset: f64) -> f64:
    return slope * x + offset


print(apply(double, 2.0))               # 4.0, Ts is empty
print(apply(line, 2.0, (3.0, 1.0)))     # 7.0, Ts is f64, f64
```

The compiler finds `Ts` from the tuple passed as `args`, or from the function when `args` is
left out, and the two must agree: `apply(line, 2.0)` is an error, since `line` needs two more
`f64` values. Like any generic, `apply` is compiled once per set of types, so the spread costs
nothing at run time. The rules in version 0:

- a function has at most one variadic type parameter, and a class has none;
- `*Ts` comes last, in the type parameter list, in `tuple[...]` and in a `Callable`'s parameters;
- `Ts` alone, without `*`, is an error: it is a list of types, not one type;
- a `tuple[*Ts]` parameter defaults only to `()`;
- an index into a `tuple[*Ts]`, or a tuple with such a part, counts from the start: a negative
  index cannot count from the end, since the length is known only per instance;
- a `tuple[*Ts]` value moves, since `*Ts` may stand for a `str` or a list: a generic body that
  keeps it twice is refused, as for an unbounded `T`, and no copy of it can be written;
- `*` in a call unpacks a tuple, as the last argument, with no keyword arguments, into a call of
  a `Callable` parameter or local. A tuple of known length spreads the same way,
  `f(1.0, *t)` with `t: tuple[f64, f64]`. A list does not, since its length is not known when
  compiling. The spread elements are arguments like the others, so `f(t, *t)` is an error when
  `f` moves or changes `t`, and fine when it only reads both.

### A function in the extra arguments

A tuple may hold a module-level function, and the function in it is still known when compiling:
the item takes no bytes, and calling it, `t[0](3.0)` or through a spread `f(x, *args)`, is a
direct call. A function passed as a value may itself take a `Callable`; the function it gets
there is the one the call through the value passes, so each one compiles a copy of its own, as a
direct call does ([decision 0095](../decisions/0095-functions-handed-on-to-function-values.md)).
Together they let a function received by one call reach a callback that a solver calls with
extra arguments, as a model fitter hands a parameter tie to its minimizer:

```python
def drive[*Ts](fun: Callable[[f64, *Ts], f64], args: tuple[*Ts]) -> f64:
    return fun(2.0, *args)


def residual(x: f64, scale: f64, tie: Callable[[f64], f64]) -> f64:
    return tie(x) * scale


def square(x: f64) -> f64:
    return x * x


def fit(scale: f64, tie: Callable[[f64], f64]) -> f64:
    return drive(residual, (scale, tie))


print(fit(3.0, square))                 # 12.0
```

`Ts` is `f64` and `square` here, found from the tuple, which names the function where `residual`'s
signature says only `Callable[[f64], f64]`. In the standard library, a generic residual passed as
`residual[M]` works the same way: its `Callable` parameter's type is not written, and is filled
where the value is called. The tuple's type names the function it holds, so `(sq, 1.0)` and
`(cube, 2.0)` are different types: a variable that held one cannot hold the other, one list
cannot hold both, and no function may return either; each is an error that names the functions.
Still not built: a parameter whose written type holds a `Callable`, such as
`args: tuple[f64, Callable[[f64], f64]]`, and a generic body that puts two of its `Callable`
parameters of one signature in one tuple when they received different functions, which the build
reports.

## Overloaded library functions

Some functions of the standard library have more than one *overload*: one name defined more than
once, for different argument types or for different literal options, as SciPy's `loggamma`
takes a real or a complex number. A call runs the overload its arguments fit. The rules are on
their own page, [Overloaded library functions](overloads.md).
