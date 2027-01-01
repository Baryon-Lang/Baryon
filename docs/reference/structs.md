# Structs, enums and unions

The types a program declares, continuing [Types](types.md): structs with their fields,
`__init__` and layout, enums, and unions of structs, which `match` takes apart.
[What works and what is coming](status.md#types) says which parts of this page the compiler builds
into programs yet.

## Structs

A struct is a record type: named fields, stored together, with value semantics.

```python
class Particle(Struct):
    """A point mass."""

    position: Fixed[f64, (3,)]
    velocity: Fixed[f64, (3,)]
    mass: f64

    def kinetic_energy(self) -> f64:
        return 0.5 * self.mass * self.velocity.dot(self.velocity)
```

- A class with the base `Struct` is a struct. It lists every field with a type annotation, and
  may give a field a [default](field-defaults.md).
- `Particle(p, v, 1.0)` builds one, with arguments in field order, by position or by name.
- Methods are `def` inside the class, with `self` first. How `self` is passed is in
  [Values and references](values-and-references.md#methods).
- A field and a method, or two methods, never share a name: a second `def f` in the class is an
  error, as a second `def f` in a module is. Methods are not overloaded.
- A method called through its class, as Python calls a function found on a class, takes no receiver:
  each argument goes to the parameter at its position. A `def` whose first parameter is not the
  class is a function of the class, called only through it, and `Particle.kinetic_energy(p)` is
  `p.kinetic_energy()`. A [generic](generics.md#generics) struct's methods are called through its
  class the same way, `Pair.both(1.5)`.

  ```python
  class Point(Struct):
      x: f64
      y: f64

      def origin() -> Point:
          return Point(0.0, 0.0)

      def on_axis(x: f64) -> Point:
          return Point(x, 0.0)


  start = Point.origin()
  end = Point.on_axis(2.5)
  ```
- A field is read off any expression that gives a struct, a call's result included:
  `fitted().slope`. The rest of the result is dropped when the statement ends. Each such read
  makes the call again, so name the result to read two of its fields:

  ```python
  class Line(Struct):
      slope: f64
      intercept: f64


  def fitted() -> Line:
      return Line(2.0, 1.0)


  print(fitted().slope)                    # 2.0
  line = fitted()                          # one call for both fields
  print(line.slope, line.intercept)        # 2.0 1.0
  ```

  A field that owns memory moves out, `names = result().names`, unless the struct's class has
  [`__del__`](values-and-references.md#code-that-runs-when-a-value-is-dropped-__del__), which needs
  the whole value; keep a copy there, `result().names.copy()`. A slice of an array field is a
  view of the result's memory, so it is copied to be kept, as any slice is.
- A struct answers `+`, `==`, `+=` and the other operators by defining `__add__`, `__eq__`,
  `__iadd__` and the rest: see [Operators on structs](operators.md). It answers `x[i]`, `len(x)`,
  `in` and `for` by defining `__getitem__` and the rest: see
  [Indexing, length and loops on classes](class-indexing.md). It says how it prints by defining
  [`__str__` and `__repr__`](#how-a-class-prints-__str__-and-__repr__). A few that Python calls
  by itself, `__post_init__` first of all, are
  [never called here](#methods-that-python-calls-and-baryon-does-not).
- A method decorated `@property` is read as an attribute, without parentheses: see
  [Properties](properties.md).
- A struct that defines `__call__` can be called like a function, as a Python object can:
  `p(3.0)` is `p.__call__(3.0)`, with `p` passed as `self`
  ([decision 0058](../decisions/0058-operators-are-dunder-methods.md)). It costs what the
  method call costs, and a `__call__` defined more than once is picked by its arguments, as
  `p.__call__(...)` picks it. The struct can be any expression, not only a name: a field,
  `result.sol(0.5)`, or the result of a call, `p.derivative()(2.0)`. A struct without `__call__`
  cannot be called.

  ```python
  class Line(Struct, Copy):
      slope: f64
      intercept: f64

      def __call__(self, x: f64) -> f64:
          return self.slope * x + self.intercept


  f = Line(2.0, 1.0)
  print(f(3.0))       # 7.0
  ```
- Structs have no inheritance
  ([decision 0015](../decisions/0015-no-class-inheritance.md)): no base besides `Struct` and,
  optionally, `Copy`. Types share behavior through traits and generic functions, and share data
  by holding one another as fields.
- A struct moves when assigned, unless it is declared `class Particle(Struct, Copy)`; see
  [copy types](values-and-references.md#copy-types).

Python programmers will recognize this as a `@dataclass`. It is written as a class with a base
rather than a decorator so that the base, not a convention, is what changes the semantics.

### How a class prints: `__str__` and `__repr__`

A struct prints as its class and its fields, `Point(x=1.0, y=2.0)`. A class that defines `__str__` or
`__repr__` says how its values are written instead, as in Python
([decision 0108](../decisions/0108-a-class-writes-itself.md)).

```python
class Star(Struct):
    name: str
    magnitude: f64

    def __str__(self) -> str:
        return f"{self.name} ({self.magnitude:.1f} mag)"

    def __repr__(self) -> str:
        return f"Star({self.name!r}, {self.magnitude})"


def main() -> None:
    vega = Star("Vega", 0.03)
    print(vega)                      # Vega (0.0 mag)
    print(f"{vega} and {vega!r}")    # Vega (0.0 mag) and Star('Vega', 0.03)
    print([vega])                    # [Star('Vega', 0.03)]
```

- **`print(x)`, `str(x)` and `f"{x}"`** write what `__str__` returns, or `__repr__` when the class
  has no `__str__`.
- **Inside a list, a tuple, a dict or another class's fields**, and for `repr(x)`, `{x!r}` and
  `{x=}`, it is `__repr__`. `{x!s}` is `str(x)`. A class with only `__str__` is written there as its
  fields. So is a class with neither, everywhere.
- **`f"{x:.2f}"`** calls `__format__`, which gets the text after the colon and returns what to
  write: `def __format__(self, specification: str) -> str`. A class that defines it writes `f"{x}"`
  with it too, given `""`. Without it a specification is a compile error. In a generic function,
  and for a `T | None`, `f"{x}"` writes what `print` does.
- **The signature is `def __str__(self) -> str`.** Neither method may take anything else or raise.
  A field that is a `str` is returned as a copy, `return self.name.copy()`.
- **An error that ends the program** is printed with its class and what its `__str__` returns,
  `error: Unstable: diverged at step 4`, or without one as its `__repr__` writes it
  ([What an error prints](errors.md#what-an-error-prints)).
- **An error class, a generic class and a `Copy` class** define them the same way. An embedded
  struct's are not taken over: the outer class defines its own.
- **A method that writes its own value**, `f"{self}"` inside `__str__`, would never end. The program
  stops with a message after 1000 calls inside one another.
- **Cost**: one direct call, and the text it returns.

### `__init__`

A struct that defines `__init__` is built by calling the class with `__init__`'s arguments,
as in Python ([decision 0068](../decisions/0068-struct-init.md)). It is how a type computes its
fields from other inputs and keeps its own name, as SciPy's `CubicSpline(x, y)` does.

```python
class Line(Struct):
    slope: f64
    offset: f64
    side: str

    def __init__(self, x0: f64, y0: f64, x1: f64, y1: f64):
        self.slope = (y1 - y0) / (x1 - x0)
        self.offset = y0 - self.slope * x0
        if x0 < 0.0:
            self.side = "left"
            return
        self.side = "right"


line = Line(0.0, 1.0, 2.0, 5.0)
print(line.slope, line.offset, line.side)   # 2.0 1.0 right
```

- `__init__` replaces the field constructor: `Line(0.0, 1.0, 2.0, 5.0)` calls it, and
  `Line(2.0, 1.0, "right")` is no longer a way to build a `Line`. A struct without `__init__`
  is built from its fields, as above.
- It sets every field on every path that reaches its end or a `return`. A path that misses one
  is an error that names the field:

  ```text
  error: `__init__` can end without setting `side`
  ```

- Inside it, `self` is the struct being built. `self.slope = v` sets a field, and `self.slope`
  reads one already set on every path to that point. A field changes in place once set:
  `self.points[0] = x0` and `self.count += 1` work. Setting a field twice drops its first
  value, and follows the rules of any change: `self.points = []` inside a loop over it errs.
- `self` is used only through its fields: `self.method()`, `f(self)`, `print(self)` and
  `return self` are errors, because the struct is not whole until `__init__` ends. Compute what
  a method would give from the arguments first. Moving a field back out, `kept = self.points`,
  is an error too; keep a copy with `.copy()`.
- It returns nothing: `return` takes no value. A bad argument panics, as an `assert` does, or
  raises: see [A constructor that raises](errors.md#a-constructor-that-raises).
- Its parameters are passed as any function's are: a `str`, list or array argument is
  borrowed, so keeping it in a field needs `name.copy()` or the parameter written
  `Owned[str]`.
- Only the class calls it: `line.__init__(...)` is an error.
- A `Copy` struct can have one, and so can a struct with `__del__`, which runs once, for the
  struct `__init__` built.
- A generic struct's `__init__` is generic in the class's type parameters. Calling the class
  finds them from the arguments, as a generic function's call does, or takes them written on
  the class:

  ```python
  class Grid[T: Number](Struct):
      values: list[T]
      total: T

      def __init__(self, values: list[T], scale: T):
          self.values = []
          self.total = T(0)
          for v in values:
              self.values.append(v * scale)
              self.total = self.total + v * scale


  g = Grid([1.0, 2.0], 10.0)  # a Grid[f64], T found from the arguments
  e = Grid[f32]([], 1)        # a Grid[f32], T written; the 1 becomes an f32
  ```

  A class type parameter no argument fixes is an error that asks for it to be written: for
  `class Holder[T]` whose `__init__` takes only `self`, `Holder()` is an error and
  `Holder[f64]()` builds one.
- Not built yet: setting a field of `self` inside a `prange` loop, and leaving out an
  argument whose default's type names a type parameter, such as `scale: T = T(1)`, as for any
  generic function (roadmap 1.7.18).

### Methods that Python calls and Baryon does not

Python calls a method such as `__post_init__` by itself, without the program naming it. Most of
these methods work here too: `__init__`, `__eq__`, `__len__`, `__str__`, the operators and the
rest of the pages linked above. The ones in this table do not. A class may define them, since a
method may have any name, but **nothing calls them**, and a program that counts on one builds and
gives another result than it does in Python. `baryon check`
[warns at each](warnings.md#methods-that-are-never-called). Write what the right column says.

| Never called | Write instead |
| --- | --- |
| `__post_init__` | [`__init__`](#__init__), which can check the values and compute others |
| `__new__` | `__init__`, or a function that returns the value |
| `__setattr__`, `__delattr__` | A method that checks the value and sets the field; `x.mass = m` sets it directly |
| `__getattr__`, `__getattribute__` | A method, or a [`@property`](properties.md) for each name |
| `__get__`, `__set__`, `__delete__`, `__set_name__` | A `@property` or a method in the class that holds the value |
| `__hash__` | A method that gives a tuple of the fields, `seen[star.key()]`; a class cannot be the key of a dict or an element of a set yet |
| `__copy__`, `__deepcopy__` | A method with a name of its own; `x.copy()` copies every field |
| `__reversed__`, `__round__`, `__floor__`, `__ceil__`, `__trunc__`, `__index__`, `__complex__`, `__bytes__`, `__divmod__`, `__fspath__` | A method with a name of its own; `round(x)`, `reversed(x)` and the like of a class are errors |
| Any special method of an [enum](#enums), `__str__` too | A function that takes a member, `def label(phase: Phase) -> str` |

A class that checks its values as they come in, which a `@dataclass` does in `__post_init__`,
does it in `__init__` here, and the caller sees in its type that it can fail:

```python
class Sample(Struct):
    name: str
    mass: f64

    def __init__(self, name: str, mass: f64) -> Raises[None, ValueError]:
        if mass <= 0.0:
            raise ValueError(f"{name}: a mass of {mass}")
        self.name = name.strip()
        self.mass = mass


def main() -> Raises[None, ValueError]:
    print(Sample(" quartz ", 2.65))     # Sample(name='quartz', mass=2.65)
    print(Sample("dust", -1.0))         # error: ValueError: dust: a mass of -1.0
```

`__bool__` is called by `bool(x)` alone: write `if bool(x):`, since `if x:` takes a `bool`.

### Structs that hold themselves

A struct may hold values of its own type through a `list`, a `dict` or a `T | None`, directly or
through other structs ([decision 0076](../decisions/0076-structs-that-hold-themselves.md)). That
is how a tree or a linked list is written:

```python
class Node(Struct):
    """A tree: each node keeps its children."""

    value: f64
    kids: list[Node]


class Link(Struct):
    """A linked list: each link keeps the next one, or `None` at the end."""

    name: str
    next: Link | None


def total(node: Node) -> f64:
    result = node.value
    for kid in node.kids:
        result += total(kid)
    return result


def main():
    tree = Node(1.0, [Node(2.0, []), Node(3.0, [Node(4.0, [])])])
    print(total(tree))  # 10.0
    head = Link("c", None)
    head = Link("b", head)
    head = Link("a", head)
    print(head)  # Link(name='a', next=Link(name='b', next=Link(name='c', next=None)))
```

Two structs may hold each other the same way, such as a `Team` with `members: list[Person]` and
a `Person` with `team: Team | None`. Dropping the outermost value frees every value inside it,
and `print` writes the whole structure, as a dataclass's `repr` does. A chain of links through
`T | None` fields, such as a linked list, is freed in a loop, so a list of a million links drops
as safely as one of three. The chain may go through any of the struct's own fields, in turn or
not, through structs that hold each other, `A.b: B | None` and `B.a: A | None`, through any
number of types, or through a struct, a tuple, a union member or a `T | None` held by value on
the way, such as `rest: tuple[int, Tup | None]` or an expression tree's `Neg | Num`. A tree of
`T | None` fields, such as a node with `left` and `right`, is freed in a loop too, whatever its
shape. Nesting through a `list` or a `dict` takes one stack frame per level to drop, and `print`
takes one per level of any structure, a chain of links too: a few hundred thousand levels can
overflow the stack, where a few thousand are fine. Python's `repr` stops at about a thousand
levels with `RecursionError`.

The loop drops in Python's order: a value's `__del__` runs first, on the whole value, then its
fields are dropped in the order they are declared, and a link's whole chain is dropped where
the link is declared, before the fields after it. To come back to those fields, the loop keeps
16 bytes for each value whose link is declared before a field that runs a `__del__`, such as
`next` before a `log` field with `__del__`: a million such links take 16 MB more to drop. With
the link declared last, or no `__del__` in the fields after it, a chain takes none. A `__del__`
that sets its own link to `None` drops the rest of the chain from inside itself, one stack
frame per link, as Python's does, so on an 8 MB stack about 40,000 links drop in a debug build
and 250,000 in a release one; leave the links alone, since the drop frees them in a loop.

A struct cannot hold itself by value, as a field, a tuple's item, a `Fixed` array's element or
a union's member: it would contain a whole copy of itself, which contains another, without end.
Python allows any attribute to refer to any object, because every attribute is a reference;
here a struct's fields are stored inside it. The error is at the class:

```text
error: `Node` contains itself, so it would be infinitely large
 --> main.byn:1:7
  |
1 | class Node(Struct):
  |       ^^^^
  = note: through the field `next`; hold it through a `list`, a `dict` or `Node | None` instead
```

A `list` or a `dict` already keeps its elements on the heap. A `T | None` keeps its `T` inline
everywhere else, but when `T` is a struct that holds itself, the `T` goes on the heap and the
optional is one pointer, null for `None`. Building a `Link(...)` where a `Link | None` is
expected therefore allocates once, and a link takes 8 bytes for its `next` whatever the size of
a `Link`. For the same reason a struct declared `Copy`, which is copied by its bits, cannot hold
itself: two copies would free the same allocation twice, and the checker says so at the class,
also for `next: Node[i64] | None` in a generic `class Node[T](Struct, Copy)`.

### Field layout

A struct stores its fields in the order they are declared, each at the next offset its alignment
allows, as a C struct does. The compiler never reorders them. An array of structs is therefore laid
out exactly as its author wrote it, and can be shared byte for byte with C, a NumPy structured
array or a binary file format.

Alignment can leave gaps. A field of 8 bytes starts at a multiple of 8, so a 1-byte `bool` before
it is followed by 7 unused bytes. Declaring fields from largest to smallest keeps the gaps
smallest:

```python
class Sample(Struct):
    """24 bytes: 7 unused after `valid`, 4 more at the end to keep the next element aligned."""

    valid: bool
    value: f64
    count: i32


class PackedSample(Struct):
    """16 bytes: the same fields, largest first, with 3 unused at the end."""

    value: f64
    count: i32
    valid: bool
```

Rust reorders fields to save space unless told not to; this language keeps the declared order
because data shared with other programs must match a layout someone wrote down, and a struct whose
size changes when the compiler improves would break every file written before. When another order
would save space, the compiler warns at the class name and names that order:

```text
warning: reordering the fields of `Sample` would save 8 bytes
 --> main.byn:1:7
  |
1 | class Sample(Struct):
  |       ^^^^^^ 24 bytes as declared, 16 reordered
  = note: declare the fields in the order `value, count, valid`; the compiler keeps the order written, so the layout matches C and `numpy`
  = note: if the order is fixed by a file format or a C library, decorate the struct `@layout("C")` to keep it without this warning
```

The order it names sorts the fields by alignment, largest first, keeping the written order among
fields of equal alignment; no order takes fewer bytes. A generic struct is checked through each
non-generic struct that holds an instance of it.

When the order is fixed on purpose, because the struct mirrors a record in a file format or a C
library, say so with `@layout("C")` ([decision 0017](../decisions/0017-layout-decorator.md)). The
struct keeps its fields and padding exactly as written, and the compiler does not warn:

```python
@layout("C")
class Header(Struct, Copy):
    """The 16-byte header of a trajectory file: 7 bytes of padding follow `version`."""

    version: u8
    frames: u64
```

`"C"` is the only layout, and `@layout` applies only to structs; anything else is a compile error.

## Enums

```python
class Boundary(Enum):
    PERIODIC = 1
    REFLECTING = 2
    ABSORBING = 3
```

A class with the base `Enum` is an enumeration of named constants, as in Python. Enums are `Copy`
and can be compared with `==` and `!=`, but not ordered with `<`. A member compares only with a
member of its own enum: `Boundary.PERIODIC == 1` is a compile error, where Python answers `False`
(roadmap 1.9.424). A value that is one of several
kinds, each with its own data, is a [union of structs](#unions-of-structs) instead.

A member's `name` is a `str`, the name it has in its class: `boundary.name` is `"REFLECTING"`
where `boundary` is `Boundary.REFLECTING`. A member's `value` is what is written after it: the `int`
`2`. Both are computed on every read, by a switch on the member, so neither can be assigned.
`print(boundary)` writes the class too, `Boundary.REFLECTING`.

Calling the class with a value gives the member that has it, and raises `ValueError` when none
does, as in Python, so a number or a word read from a file becomes a member in one step:

```python
from enum import Enum, auto


class Filter(Enum):
    BLUE = "B"
    VISUAL = "V"


class Stage(Enum):
    RAW = auto()        # 1
    REDUCED = auto()    # 2


def main():
    print(Filter.VISUAL.value, Stage.REDUCED.value)  # V 2
    try:
        print(Filter("B"))                           # Filter.BLUE
        print(Filter("Z"))
    except ValueError as error:
        print(error.message)                         # 'Z' is not a valid Filter
```

- **The values of a class share one type:** `int`, `f64`, `bool` or `str`. A class may mix them, as
  in Python, but then reading a `value` or looking one up is a compile error, since the result
  would have no one type. The same holds for a value of any other kind, such as a tuple, and for
  a text with a prefix, a backslash, three quotes or several parts. A number may be computed, as
  `WRITE = 1 << 1` and `BOTH = READ | WRITE` are, from constants and the members before it.
- **`auto()`** is one more than the highest value before it, and 1 for the first member. After a
  value that is not a whole number it is a compile error: write the value out.
- **Cost.** A class whose values nobody reads costs nothing for having them. A lookup is a switch
  on an integer, and one comparison per member, in order, for the other types.

`Enum` is built in, so a program needs no import for it; `auto` needs its import. The line a Python
program has, `from enum import Enum`, is accepted and changes nothing. The base of the class must be written
`Enum`: after `import enum`, or `from enum import Enum as Base`, a class with the base `enum.Enum`
or `Base` is a compile error that says so.

Give each member its own value. Two members with one value, `RED = 1` and `CRIMSON = 1`, are a
compile error for now; Python makes `CRIMSON` a second name of `RED`. Values compare as in Python,
so `1`, `1.0` and `True` are one value, and so are `3` and `READ | WRITE` after `READ = 1` and
`WRITE = 1 << 1`. Tuples compare item by item. A value that the check does not compute, such as a
call, `abs(-1)`, is not compared, and a text with a prefix, a backslash, three quotes or several
parts, such as `"\n"`, is compared only with one written the same way (roadmap 1.9.2157).

A `match` must handle every value of its subject. Over an enum, that means a `case` for each
member or a final `case _:`; the compiler names a member that is missing, so adding a member to an
enum points at every `match` that needs a new case. The same holds for `bool` (`True` and `False`),
`T | None` (`None` and the values of `T`), [unions](#unions-of-structs) (each member), structs
taken apart by class patterns, and tuples of these, taken apart item by item. A number
or a string has too many values to list, so a `match` on one needs `case _:` or a capture. So
does a value of a [type parameter](generics.md), `T`, which may stand for any of them, wherever it
sits in the subject: `match self.top:` on a `T | None` field needs `case None:` and a capture or
`case _:` (roadmap 1.9.437). A `case`
with an `if` guard may not match, so it does not count towards handling every value.

```python
def wrap(boundary: Boundary, index: i64, n: i64) -> i64:
    match boundary:
        case Boundary.PERIODIC:
            return index % n
        case Boundary.REFLECTING | Boundary.ABSORBING:
            return min(index, n - 1)
```

## Unions of structs

A value that is exactly one of several kinds, each kind with its own data, is a *union*: each kind
is an ordinary struct, and the union joins them with `|`, usually under a [type
alias](types.md#type-aliases) ([decision
0032](../decisions/0032-sum-types-are-unions-of-structs.md)). Rust calls this an enum with data;
typed Python writes it the same way as here.

The example program [`rod_boundaries.byn`](../examples/rod_boundaries.byn) puts these boundary
conditions to work on a heated rod.

```python
class Periodic(Struct, Copy):
    pass


class Dirichlet(Struct, Copy):
    value: f64


class Neumann(Struct, Copy):
    flux: f64


class Robin(Struct, Copy):
    a: f64
    b: f64
    g: f64


Boundary = Periodic | Dirichlet | Neumann | Robin
```

- A union's members are structs, error types, enums and `None`. A number, string, array or type
  parameter is not a member in version 0, and neither is a generic struct used with a type
  parameter. `T | None` with one `T` of any type is the [optional
  value](collection-types.md#optional-values) it always was.
- Order and repeats do not matter, and a union inside a union is flattened:
  `Dirichlet | Periodic` is the same type as `Periodic | Dirichlet`, and `Hit | None` with
  `Hit = Wall | Side` is `Wall | Side | None`.
- A kind with no data is a struct with no fields, made with `Periodic()`.
- A wide union costs a program only the members it uses. An arm of a `match`, or of a method called
  on the union, for a struct that no compiled code makes is left out of the program, with
  whatever only that arm calls. Every function of the program itself is compiled, called or not,
  so a struct that any of them makes counts.

A member's value is accepted wherever its union is expected:

```python
def solve(left: Boundary, right: Boundary) -> Array[f64, 1]: ...

temperature = solve(Dirichlet(300.0), Neumann(0.0))
```

The reverse needs a check: a `Boundary` is never used as a `Dirichlet` until a `match` has shown
it is one. A union is not accepted where a wider union is expected yet, such as a
`Periodic | Dirichlet` passed as a `Boundary`, except where the wider union is the same one with
`None`: a `Wall | Side` goes where a `Wall | Side | None` is expected.

`match` takes a union apart with class patterns. A class pattern names a struct and matches its
fields by position, in declaration order, or by keyword; fields it does not name match anything.
An alias of a generic struct with its type arguments, `PI = Pair[i64]`, names that struct with
those arguments, so `case PI(a=x):` picks the `Pair[i64]` member of a union (roadmap 1.9.366).
The plain name, `case Pair(a=x):`, matches a `Pair` with any type argument. On a union of two of
them, `Pair[i64] | Pair[str]`, it is a compile error, since `x` would have two types: name each
with an alias (roadmap 1.7.30).
A capture binds the field's value. A field of a copy type is copied; any other field, such as text
or a list, is borrowed, whoever owns the subject: a parameter, a local variable, or a value made
for the `match`, `match line.split():`. The capture can be read in its case but not moved or
changed, and `name.copy()` keeps it (decision 0032, roadmap 1.7.63). The subject is whole after the
`match`; inside a case that borrows from it, it cannot be moved or changed. The capture's name is
not stored in the variable yet, so using that name anywhere outside the cases that capture it,
before or after the `match`, is a compile error, also for a variable declared with a wider type,
`last: Cat | None` (roadmap 1.9.329, 1.9.358). A later
`case` may bind the same name again, `case Cat(name=n):` then `case Dog(name=n):`, as Python
allows: each binds afresh, and the name keeps one type, so both fields must have it. So may a
later `match`. A `match` nested in a case cannot yet capture the name that case captured; give
the inner capture its own name (roadmap 1.9.338). A copy
capture of a narrower type goes into a variable of a wider one wrapped, as an assignment does:
`case x:` on an `f64` with `x: f64 | None`. With `as`,
`case Dirichlet(v) as d:` binds `d` to the matched member, a `Dirichlet`, so `d.value` reads its
field. A field cannot be read from a union that no `match` has narrowed: `boundary.value` is a
compile error, since a `Periodic` has none.

```python
def ghost_value(boundary: Boundary, inside: f64, dx: f64) -> f64:
    """The temperature one cell outside the edge that enforces `boundary`."""
    match boundary:
        case Periodic():
            return inside
        case Dirichlet(value=v):
            return 2.0 * v - inside
        case Neumann(flux):
            return inside + flux * dx
        case Robin(a, b, g):
            return (g * dx + (b - 0.5 * a * dx) * inside) / (b + 0.5 * a * dx)
```

The `match` must have a case for each member, or a final `case _:`. Leaving out `Robin` is a
compile error that names it, so adding a kind to `Boundary` points at every `match` that must
handle it:

```text
error: this `match` does not handle `Robin()`
```

On a union with an enum member, `case Side.LEFT:` matches that member of the enum, and on one with
`None`, `case None:` matches `None`. Class patterns work on a plain struct too, such as
`match wall: case Dirichlet(value=v): ...`. A union with `None` also takes `x is None`,
`x is not None`, `x == None` and `x != None`, as Python does, and the check narrows `x` to the
union of its other members as it narrows a [`T | None`](collection-types.md#optional-values):
inside `if hit is not None:`, a `Hit | None` is a `Hit`. Every rule listed there holds for such a
union: assigning a member, `x = Wall()`, narrows `x` too, and after `case None:` the later cases,
a capture `case h:` and the subject itself are a `Hit`. A union of 256 or more members besides
`None` is not narrowed, since its tag is wider than that of their union alone; take it apart with
class patterns, which name each member. For the same reason such a union does not go where its
union with `None` is expected; wrap each member instead, through a `match`.

A union has no methods of its own, but it reaches its members' methods in two ways, each a
branch on the member the union holds, never a table of functions:

- **A shared method.** `x.m(...)` on a union compiles when every member defines `m` with the same
  parameters, modes, defaults written alike and return type, `Raises` included, and it runs the
  member's `m`. A member without `m`, or with a different one, is an error that names it.
- **A shared trait.** A union satisfies a bound `[T: Body]` when every member names `Body` as a
  base and no method of `Body`, or of a trait `Body` requires, takes `Self` past its receiver or
  returns it, since that `Self` could be another member. The function is compiled once for the
  union, and each `body.energy()` inside it calls the method of the member each value holds.

```python
class Atom(Struct, Copy, Body):
    m: f64
    v: f64

    def energy(self) -> f64:
        return 0.5 * self.m * self.v * self.v


class Dimer(Struct, Copy, Body):
    first: Atom
    second: Atom

    def energy(self) -> f64:
        return self.first.energy() + self.second.energy()


Molecule = Atom | Dimer

molecules: list[Molecule] = [Atom(1.0, 2.0), Dimer(Atom(1.0, 1.0), Atom(2.0, 1.0))]
print(molecules[0].energy())        # 2.0, Atom's energy
print(total_energy(molecules))      # 3.5, with total_energy[T: Body] from "Traits"
```

A union of `Copy` members is `Copy`; otherwise it moves, as a struct does. A union value is a tag
followed by room for its largest member, so an `Array` of a union stores every element at the
size of the largest kind: a `Periodic` in a `Boundary` array takes 32 bytes, 24 for the fields of a
`Robin` and 8 for the tag and its padding.
A hot loop over millions of values of one kind is faster with its own array of that kind.
An array of a union is built from members the program names, with `Array.fill` or from a list;
`Array.zeros` and `Array.ones` of a union are errors, since a union has no zero
([Creating arrays](arrays.md#creating-arrays)).

What a union can do, and what it will do later, is in [What works and what is
coming](status.md#types).
