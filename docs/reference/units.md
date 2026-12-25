# Units of measure

A number can carry a unit of measure, such as kilometres or seconds, in its type. A number with
a unit is a *quantity*. The compiler checks every unit when it checks the program, so adding a
distance to a time does not compile, and then removes them: the compiled program holds plain
numbers and costs what plain numbers cost
([decision 0059](../decisions/0059-units-compile-time-first.md),
[decision 0078](../decisions/0078-units-syntax.md)). Units are written as AstroPy writes them,
and a quantity prints as AstroPy prints it.

```python
from astrobaryon import units as u   # AstroPy's units: astrobaryon-units.md


def travel_time(distance: Quantity[u.pc], speed: Quantity[u.km / u.s]) -> Quantity[u.Myr]:
    return distance / speed             # pc s / km: a time, converted to Myr on return


def main():
    d = 8.2 * u.kpc                     # Quantity[f64, kpc]
    v = 220.0 * u.km / u.s
    t = travel_time(d, v)               # kpc becomes pc at the call: one multiply
    print(t)                            # 36.44498280810214 Myr
    print(d.to(u.pc), d.value, d.unit)  # 8200.0 pc 8.2 kpc
    print(1.0 * u.km + 1.0 * u.m)       # 1.001 km
    e = d + v                           # compile error: `km / s` and `kpc` are different kinds
```

The worked example is [`galactic_year.byn`](../examples/galactic_year.byn).

## Quantities and their types

`number * unit` makes a quantity: `5.0 * u.km`, `x * u.km / u.s`, or an array times a unit,
`Array([1.0, 2.0]) * u.m`. An integer becomes a float, as in AstroPy: `5 * u.km` is `5.0 km`.

A list of numbers times or divided by a unit makes an array too, as in AstroPy
([decision 0112](../decisions/0112-a-list-beside-a-unit.md)):

```python
from astrobaryon import units as u


def main():
    print([1, 2.5] * u.km)              # [1.  2.5] km
    print([[1, 2], [3, 4]] / u.s)       # an array of two rows, in 1 / s
    speeds = [220, 230]
    print(speeds * (u.km / u.s))        # [220. 230.] km / s
    print(speeds * 2)                   # [220, 230, 220, 230]: a number repeats the list
```

The list may be written in place, held in a variable, which keeps its list, or returned by a
function. It holds numbers, which become floats; text, `None` or a `bool` in it is a compile error,
and a missing number is written `nan`. A list written in place is stored straight into the array,
so it costs less than `Array([1, 2.5]) * u.km`.

The type is written `Quantity[unit]` for an `f64`, or `Quantity[T, unit]` for another float type
or an array of floats: `Quantity[u.km / u.s]`, `Quantity[f32, u.K]`,
`Quantity[Array[f64, 1], u.m]`. The unit in a type is a constant expression: unit constants
combined with `*`, `/` and `**`.

A quantity keeps the unit it was given, as in AstroPy: `8.2 * u.kpc` stores `8.2`, not a number
of metres, so `.value` and `print` show what the program wrote.

A quantity is copied or moved as its number is: a scalar quantity is a copy type, so it may be
a field of a `Copy` struct or the type argument of a `[T: Copy]` function, and an array
quantity moves as its array does.

## What units allow

| Operation | Rule |
| --- | --- |
| `a * b`, `a / b` | Units multiply and divide. The same unit cancels, `km / km`; two units of one kind stay as written, `km / m`, until the quantity is converted |
| `a ** n` | The power is a number the compiler knows, a literal or a `Final`: a whole number or a simple fraction such as `0.5` |
| `a + b`, `a - b`, comparisons | Both sides are the same kind of unit. The right side is converted to the left side's unit: `1.0 * u.km + 1.0 * u.m` is `1.001 km` |
| `a += b`, `a -= b`, `xs[i] = b` | The value is converted to the target's unit |
| `-a`, `+a`, `abs(a)` | Keep the unit |
| A number and a quantity | `*` and `/` only. `d + 1.0` is a compile error: one side has no unit |
| A number and a quantity whose unit reduces to a plain number | Also `+`, `-` and the comparisons, the quantity first made a plain number: `5.0 * u.km / u.m + 3` is `5003.0` |

Two units are the same *kind* when they reduce to the same base units: kilometres and parsecs
are both lengths, and `pc / (km / s)` is a time. A different kind is always a compile error, and
the message says what each unit reduces to.

A unit can reduce to a plain number: `km / m` is the number 1000, and `km / km` is the number
one, which prints as nothing, so `(1.0 * u.km) / (1.0 * u.km)` prints `1.0`. Such a quantity
adds to, subtracts from and compares with a plain number, as AstroPy lets it (decision 0078,
point 3), and AstroPy's result: the quantity is converted to the plain number first, by one
multiply, and the result is a quantity whose unit is the plain number one. So `5.0 * u.km / u.m
+ 3` is `5003.0`, `3 - 5.0 * u.km / u.m` is `-4997.0`, and `5.0 * u.km / u.m > 3` is `True`.
An angle is not a plain number here, as in AstroPy: `u.rad` is a base unit. Where a plain `f64`
is wanted, take `.value` or `.to_value(...)`.

## Where a unit is converted for you

Where the program names a unit in a type, a quantity of the same kind is converted to it
(decision 0078, point 4):

- a parameter: `travel_time(d, v)` above converts `d` from kiloparsecs to parsecs, and so does a
  generic function's parameter whose type names a unit;
- a return type: `return distance / speed` converts to `Myr`;
- a struct's field: `Star(8.2 * u.kpc)` with `distance: Quantity[u.pc]` stores `8200.0`;
- an annotation: `span: Quantity[u.m] = 3.0 * u.km` stores `3000.0`;
- a place in a tuple written out where one of these names a tuple type: `size=(1.0 * u.arcmin,
  30.0 * u.arcsec)` for `size: tuple[Quantity[u.deg], Quantity[u.deg]]`. A tuple held in a
  variable is not converted;
- a parameter of a method, `__init__`, operator method or library function defined more than once:
  a quantity in another unit of the kind fits a definition, after one in exactly its unit, and
  is converted once that definition is chosen, so `trip += 500.0 * u.m` runs `__iadd__(self, d:
  Quantity[u.km])`.

Each of these places may name an optional quantity, `Quantity[u.pc] | None`, as a keyword
parameter with a `None` default does: a quantity of the kind is converted to the unit inside,
so `distance=770.0 * u.kpc` arrives as `770000.0 pc`, and `None` stays `None`.

`.to(...)` given where another unit is named converts once from where it started: `a +=
a.to(u.km)` on an array in metres adds `a` to itself.

Each conversion is one multiply by a constant the compiler computes. For an array it is one
pass over the array, folded into the loop that uses the result where there is one. AstroPy's
`@u.quantity_input` checks the kind of unit and does not convert; a Baryon function receives
its parameter in the unit it names.

A variable without an annotation keeps the unit it first held. `d = 2.0 * u.km` then
`d = 500.0 * u.m` is a compile error; write `d = (500.0 * u.m).to(u.km)`.

Unpacking and a loop's target do not convert either. With `distance: Quantity[u.km]`,
`star.distance = 3000.0 * u.m` stores 3 km, but `star.distance, star.count = 3000.0 * u.m, 7` and
`for star.distance in [3000.0 * u.m]:` are compile errors, and so are list items, array elements
and dictionary values given that way. Convert the value first, `(3000.0 * u.m).to(u.km)`. A value in
the same unit spelled another way, such as `u.N * u.m` for `u.J`, needs no conversion.

## Members of a quantity

| Member | Gives |
| --- | --- |
| `q.to(unit)` | The quantity in another unit of the same kind |
| `q.to_value(unit)` | Its number in that unit, without a unit |
| `q.to(unit, equivalencies=e)`, `q.to_value(unit, equivalencies=e)` | The quantity, or its number, in a unit of any kind, through AstroPy's equivalencies, checked when the program runs ([decision 0094](../decisions/0094-unit-equivalencies.md), [Equivalencies](astrobaryon-units.md#equivalencies)) |
| `q.value` | Its number in its own unit. For an array, a copy of the numbers: `q.value[0] = 9.0` is a compile error, as the change would be lost ([Changing an element](#changing-an-element)) |
| `q.unit` | Its unit, which prints as its name: `km / s`. A call in `q` still runs: `items.pop().unit` takes the last item |

A quantity that stores an array also has the array's indexing and slices, `len`, a `for` loop
over its elements, `shape`, `size`, and the methods whose result is in the array's unit: `sum`,
`mean`, `min`, `max`, `std`, `cumsum`, `copy`, `reshape`, `transpose`, `flatten`, `round`, `clip`,
`unique` and `fill`. `argmin`, `argmax`, `argsort` and `nunique` give plain integers. `value` and
`unit` cannot be assigned.

### Changing an element

An element or a slice of an array quantity is changed through the quantity itself, with a value
that has a unit:

```python
import astrobaryon.units as u


def main():
    q = Array([1.0, 2.0]) * u.m
    q[0] = 9.0 * u.m
    q[1] = 3.0 * u.km
    print(q)
```

```text
[   9. 3000.] m
```

`q.value[0] = 9.0` does not do this. In AstroPy `q.value` of an array shares its numbers with `q`,
so that line changes `q`. In Baryon `q.value` is a new array of numbers, so the change would be lost,
and the line is a compile error. So are `q.to_value(u.m)[0] = 9.0`, `q.value.fill(0.0)`, lending
`q.value` to a function that changes it, and changing what `to_value` of an `Angle` gives. A copy
that has a name is an array like any other: `numbers = q.value`, then `numbers[0] = 9.0`.

What `math`, `min`, `round`, `%`, `var` and `dot` give, `q.si`, `q.cgs` and `q.decompose()`, and a
unit as LaTeX are in [Functions of quantities](quantity-functions.md).

`print` and an f-string write a quantity as its number, a space and its unit, and a format
specification applies to the number: `f"{v:.1f}"` is `220.0 km / s`, and `f"{v:latex}"` is
AstroPy's LaTeX. A specification a float does not take, such as `f"{v:x}"`, is a compile error, and
so is any specification on a quantity that stores an array, as on an array. A
`Quantity[u.pc] | None` prints the same way when it holds a quantity, `1.5 pc`, and `None` when it
holds none.

### Making one with `Quantity`

`Quantity(value, unit)`, AstroPy's `u.Quantity(value, unit)`, is another way to write
`value * unit`, and a way to convert:

```python
print(u.Quantity(5.0, u.km))                    # 5.0 km, as 5.0 * u.km
print(u.Quantity(Array([1, 2]), unit=u.m))      # [1. 2.] m: whole numbers become floats
print(u.Quantity(3.0 * u.km, u.m))              # 3000.0 m, as (3.0 * u.km).to(u.m)
print(u.Quantity([1, 2.5], u.m))                # [1.  2.5] m, as [1, 2.5] * u.m
print(u.Quantity([60.0 * u.s, 1.0 * u.min]))    # [60. 60.] s
```

An array is copied. With no unit, a number has the unit one, and a quantity keeps its own. A list
of numbers, or of lists of them, makes an array. So does a list of quantities, one number each:
they are converted to the unit of the first, or to the unit given. The items of a list held in a
variable have one unit already, `list[Quantity[u.s]]`.

### Units written as text

A unit may be written as text, as in AstroPy, wherever the text is in the program itself:

```python
v = 5.0 * u.km / u.s
print(v.to("m / s"), v.to_value("cm/s"))        # 5000.0 m / s 500000.0
print(5 * u.Unit("erg / (s cm2)"))              # 5.0 erg / (s cm2)
print(u.Quantity("3 km / s", "m / s"))          # 3000.0 m / s
print(2.0 * u.Unit("1e-17 erg / (s cm2 AA)"))   # 2.0 1e-17 erg / (Angstrom s cm2)
```

The text is read while the program is compiled, so `u.Unit("km / s")` is `u.km / u.s`: the same
type, checked the same way, at no cost when the program runs. A name that is no unit's, or a unit
of another kind, is a compile error at the text. The same text works in a type,
`Quantity[u.Unit("km / s")]`, and in a constant, `REST: Final = u.Quantity("21.1 cm")`.

| Written | Means |
| --- | --- |
| `"kg m"`, `"kg*m"`, `"kg.m"` | A product |
| `"J / kg K"` | `u.J / (u.kg * u.K)`: `/` divides by the whole product after it |
| `"m2"`, `"s-1"`, `"m**2"`, `"m^2"`, `"Hz(1/2)"`, `"Hz(0.5)"` | A power |
| `"erg / (s cm2)"` | Parentheses hold a product, with no `/` inside |
| `"mag(AB)"`, `"dex(cm / s2)"`, `"dB(mW)"` | [A magnitude and its reference](astrobaryon-units.md#magnitudes-of-a-flux), `u.mag(u.AB)` |
| `"sqrt(m)"`, `"km / sqrt(s)"` | A square root |
| `"1000 m"`, `"1e-17 erg"`, `"10**-17 erg"` | A scaled unit, which only text and `def_unit` write |

The names are those of [`astrobaryon.units`](astrobaryon-units.md), and AstroPy's `%`, `µm`, `Å` and
`kΩ`. An empty text is the unit of a plain number, `u.dimensionless_unscaled`, and so is `u.Unit(1)`.
Text that only the running program knows, `v.to(name)`, is a compile error, since a unit is
part of the type (roadmap 4.2.3). Also not built: `format=`, and a name defined with `def_unit`, which the text cannot see.

## Defining units

A unit is made by `def_unit`, most often as a module-level constant:

```python
m: Final = def_unit("m")                        # a base unit: the name alone
s: Final = def_unit("s")
km: Final = def_unit("km", 1000.0 * m)          # any other unit says what it stands for
h: Final = def_unit("h", 3600.0 * s)
knot: Final = def_unit("knot", 1852.0 * m / h)
```

The base units are the ones AstroPy treats as irreducible: the SI base units `m`, `s`, `kg`,
`A`, `K`, `mol` and `cd`, the radian `rad`, and its counting and detector units. A number may
scale a unit only inside `def_unit`; anywhere else a number times a unit is a quantity.

A function may define units for itself, one from another:

```python
from astrobaryon import units as u


def main():
    kmph = def_unit("kmph", u.km / u.h)
    print((10.0 * u.m / u.s).to(kmph))          # 36.0 kmph
```

The unit is still known when the program is compiled, so its scale is made of numbers and
constants, never of a variable that holds a number.

## A class or function that leaves its unit open

A class may leave the unit of its quantities to whoever builds one. It takes a type parameter bound
by `Unit`, and writes that parameter where a unit goes
([decision 0124](../decisions/0124-a-class-may-leave-its-unit-open.md)):

```python
from astrobaryon import units as u


class Position[V, U: Unit](Struct):
    """One position, or many, in any one unit."""

    x: Quantity[V, U]
    y: Quantity[V, U]

    def norm(self: Position[f64, U]) -> Quantity[f64, U]:
        return (self.x ** 2 + self.y ** 2) ** 0.5

    def norm(self: Position[Array[f64, 1], U]) -> Quantity[Array[f64, 1], U]:
        return (self.x ** 2 + self.y ** 2) ** 0.5

    def dot[W: Unit](self: Position[f64, U], other: Position[f64, W]) -> Quantity[f64, U * W]:
        return self.x * other.x + self.y * other.y


def speed[L: Unit, T: Unit](distance: Quantity[f64, L], time: Quantity[f64, T]) -> Quantity[f64, L / T]:
    return distance / time


def main():
    star = Position(3.0 * u.kpc, 4000.0 * u.pc)      # a Position[f64, kpc]
    print(star)                                      # Position(x=3.0 kpc, y=4.0 kpc)
    print(star.norm())                               # 5.0 kpc
    many = Position(Array([3.0, 6.0]) * u.km, Array([4.0, 8.0]) * u.km)
    print(many.norm())                               # [ 5. 10.] km
    force = Position(1.0 * u.N, 2.0 * u.N)
    print(force.dot(Position(3.0 * u.m, 4.0 * u.m)))  # 11.0 N m
    print(speed(10.0 * u.km, 2.0 * u.s))             # 5.0 km / s
```

- **The arguments decide the unit**, the first that names it: `star` is in `kpc`, and its second
  argument, in `pc`, is converted. A unit in a type is written as a type argument,
  `p: Position[f64, u.kpc]`, and `u.one` is the unit of plain numbers.
- **Powers and products are found too.** Given `9.0 * u.km ** 2`, a parameter
  `area: Quantity[f64, U ** 2]` makes `U` `km`. A product of two units neither of which is known,
  `Quantity[f64, L * T]`, decides nothing.
- **Another unit is another type.** A `Position[f64, u.pc]` does not take a `Position` in `kpc`:
  convert the quantities and build the position again. Quantities alone convert by themselves.
- **Inside, nothing is known of the unit.** `U` may stand for any unit, so `self.x + 1.0 * u.km`,
  `self.x.to(u.km)`, `self.x.si`, `self.x.unit == u.m` and `math.sin(self.x)` are errors in the class.
  So is its text: `print(self.x)` and `f"{self.x}"` stand outside the class, where the unit is known,
  and `self.x.value` is the number alone. `0.0 * U` makes a quantity in the unit.
- **It costs nothing.** The class is compiled once for all its units, since the compiled program
  holds plain numbers.

A bound is needed: with `T` alone, `Quantity[f64, T]` is an error that says to write `T: Unit`.
`u.Unit` is the same bound. A class or trait of your own named `Unit` is still yours.

## Constants with units

A quantity may be a module-level constant, as `astropy.constants` gives `G` and `c`:

```python
G: Final = 6.6743e-11 * u.m ** 3 / (u.kg * u.s ** 2)
c: Final = 299792.458 * u.km / u.s
GM_sun: Final = G * 1.988409870698051e30 * u.kg
c_si: Final[Quantity[u.m / u.s]] = 299792.458 * u.km / u.s   # stored as 299792458.0
```

The compiler computes it as it computes a number constant, left to right as Python does, so it
keeps the unit it was written in, `299792.458 km / s`, and prints what AstroPy prints. It is
built from numbers, units and other quantity constants with `*`, `/`, `**` by a number and `-`,
and an annotation that names another unit of the same kind converts it. A body reads it as a
quantity of its type: `c.to(u.m / u.s)`, `c.value`, and a parameter that names another unit
converts it. In another constant expression it is never a plain number, so `G + 1.0` is a
compile error.

AstroPy's own table of units, `km`, `Mpc`, `solMass`, `Jy` and the 4,290 others, is the
module `astrobaryon.units` ([AstroPy's units](astrobaryon-units.md)): `from astrobaryon import
units as u`. A program defines its own units only for what the table does not hold. AstroPy's
constants, `G`, `c`, `M_sun` and the 34 others, are the module `astrobaryon.constants`
([AstroPy's constants](astrobaryon-constants.md)): `from astrobaryon import constants as const`.

The compiler provides `Quantity` and `def_unit`, so they need no import. `u.Quantity` and
`u.def_unit`, as AstroPy spells them, are the same two names, and so are
`from astrobaryon.units import Quantity` and `def_unit`.

## Coming

Each of these is a compile error that says so, never a number without its unit
(roadmap 3.35.7):

- a unit of a new kind, `def_unit("smoot")` with no definition;
- the array method `prod`, whose unit depends on how many elements there are, and what
  [Functions of quantities](quantity-functions.md#coming) lists;
- a tuple beside a unit, `(1, 2) * u.m`, a list beside a quantity, `[1, 2] * (3.0 * u.m)`, and a unit
  divided by a list: write `Array([1, 2])`;
- an array quantity borrowed from the caller, returned where another unit is named: write
  `return x.to(unit)`;
- a quantity of `f32` numbers, `Quantity[f32, u.km]`: `f32(1.5) * u.km` is "`*` cannot mix
  `f32` and `f64`".

A quantity keeps its unit inside a list, a tuple, a dictionary or a struct:
`print([3.0 * u.km])` writes `[3.0 km]`, and a struct writes `Star(name='Vega', away=7.68 pc)`.
AstroPy writes `[<Quantity 3. km>]`; Baryon writes the same text inside a list as outside it.
A struct writes its units inside a generic function too, `print(value)` with `value: T`, and so
does one that holds structs of its own class, such as a tree. In a generic function a list, tuple
or dictionary of quantities writes the numbers alone, `print(values)` with `values: list[T]` or a
`T` that is a `list[Quantity[u.km]]`, and so does a generic struct given a quantity, `Box[T]` with
`T` a `Quantity[u.km]`, there and inside a tree.

An array with a unit is written in a parallel loop as a plain array is, `total[i] = apart[i]` in
`for i in prange(n)`, converted to the array's unit ([rules](parallel-loops.md)). A quantity is a
reduction there as a number is, `total += mass * g * height`, and a loop [on a
GPU](gpu.md#numbers-with-units) computes with units too.

A quantity given for a type parameter prints with its unit: `print(x)` and `f"{x}"` with `x: T`
in a generic function write `2.0 km` when the call gives a `Quantity[u.km]`. Each unit makes an
instance of its own, as each number type does. A unit alone, `u.km`, given to such a function is a
compile error.

A table's column whose unit is known only when the program runs is converted to the unit its field
names, by [`Table.read`](astrobaryon-table.md). Other values read from files are roadmap 4.2.3.
