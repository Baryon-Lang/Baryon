# Functions of quantities

What `math`, the built-in functions, `%`, an array's methods and an f-string do with a value that
has a unit, and how a unit is brought to SI or CGS or written as LaTeX. The rules are AstroPy's,
and the unit of every result is worked out when the program is compiled
([Units of measure](units.md), [decision 0078](../decisions/0078-units-syntax.md)).

```python
import math

from astrobaryon import constants as const
from astrobaryon import units as u


def main():
    # The speed of a circular orbit 1 AU from the Sun.
    speed = math.sqrt(const.G * const.M_sun / (1.0 * u.au))
    print(speed.to(u.km / u.s))                       # 29.78469182967693 km / s
    print(speed.si)                                   # 29784.691829676933 m / s

    # How the energy of a photon compares with the heat of a cloud: h nu / (k T) has no unit left.
    nu = 115.27 * u.GHz
    heat = const.k_B * (10.0 * u.K)
    print(math.exp(-const.h * nu / heat))             # 0.5751014901984652

    height = 40.0 * u.pc * math.sin(30.0 * u.deg)
    print(f"{height:.1f}, {max(height, 1.0 * u.kpc)}")
    print(f"{speed.to(u.km / u.s):latex}")
```

The program prints:

```text
29.78469182967693 km / s
29784.691829676933 m / s
0.5751014901984652
20.0 pc, 1000.0 pc
$29.784692 \; \mathrm{\frac{km}{s}}$
```

## `math`

| Functions | Take | Give |
| --- | --- | --- |
| `sin`, `cos`, `tan`, `sinh`, `cosh`, `tanh` | An angle in any unit: `30.0 * u.deg` | A dimensionless quantity, as AstroPy |
| `asin`, `acos`, `atan`, `asinh`, `acosh`, `atanh` | A quantity whose unit reduces to a plain number | An angle in `rad` |
| `atan2` | Two quantities of one kind | An angle in `rad` |
| `exp`, `exp2`, `expm1`, `log`, `log2`, `log10`, `log1p`, `erf`, `erfc`, `gamma`, `lgamma` | A quantity whose unit reduces to a plain number, such as `x / y` of two lengths | A dimensionless quantity |
| `sqrt`, `cbrt` | Any quantity | The root of the number, in the root of the unit: `sqrt(3.0 * u.m)` is in `m(1/2)` |
| `pow` | A quantity and a power written out | As `q ** 2` |
| `hypot`, `fmod` | Two quantities of one kind | The first one's unit |
| `fabs`, `floor`, `ceil`, `trunc` | Any quantity | The same unit. The number stays a float, `math.floor(1.5 * u.km)` is `1.0 km` |
| `copysign` | Any two | The first one's unit |
| `isnan`, `isinf`, `isfinite` | Any quantity | A `bool`, or an array of them |
| `degrees`, `radians` | An angle | The angle in `deg` or `rad` |

Each takes a quantity that stores an array too. An argument is converted by one multiply, and the
function is then the one a plain number gets, at the same cost. A quantity of the wrong kind is a
compile error: ``error: `sin` takes an angle, not a quantity in `km` ``.

A dimensionless quantity goes wherever a plain number is added to it or compared with it,
`math.sin(a) + 1.0`. `f64(x)`, or `x.value`, makes it a plain number where one is asked for.

## Built-in functions and operators

| Form | Gives |
| --- | --- |
| `min(a, b)`, `max(a, b)`, `min(values)`, `max(values)` | The smallest or largest, in the unit of the first |
| `sum(values)`, `sum(values, 0.0 * u.s)` | The sum, in the unit of the values |
| `sorted(values)`, `values.sort()` | The quantities in order |
| `abs(q)`, `round(q)`, `round(q, 2)` | The same unit; `round(q)` keeps a float |
| `f64(q)`, `int(q)` | The number of a quantity whose unit reduces to a plain number, once it is reduced: `f64(3.0 * u.km / (4.0 * u.m))` is 750. For any other write `q.value` or `q.to_value(unit)` |
| `a % b` | In the unit of `a` |
| `a // b` | A dimensionless quantity |
| `divmod(a, b)` | Both |
| `2.0 ** q`, `p ** q` | For a `q`, and a `p`, whose units reduce to a plain number |

## Methods of an array

Besides [those that keep the unit](units.md#members-of-a-quantity):

| Method | Gives |
| --- | --- |
| `q.var()` | The variance, in the square of the unit |
| `q.dot(other)`, `q @ other` | In the product of the two units |
| `q.clip(low, high)` | The same unit; the bounds are quantities and convert |
| `q.round(digits)`, `q.unique()` | The same unit |
| `q.fill(value)` | Sets every element to a quantity, which converts |
| `q.dropna()`, `q.fillna(value)` | The same unit, without the elements that are NaN or with a quantity, which converts, in their place |
| `q.isna()`, `q.notna()` | `bool`s: which elements are NaN, and which are not |
| `q.argsort()`, `q.nunique()` | Plain integers |

## SI, CGS and base units

| Form | Gives |
| --- | --- |
| `q.si`, `u.Jy.si` | In SI units, as few as describe it: `(3.0 * u.J / u.mol / u.K).si` stays so, and an erg is in `J` |
| `q.cgs`, `u.Pa.cgs` | In CGS units |
| `q.decompose()`, `u.Ry.decompose()` | In base units: `m`, `s`, `kg`, `A`, `K`, `mol`, `cd`, `rad` |
| `q.decompose(bases=[u.cm, u.g, u.s])`, `u.Pa.decompose(bases=u.cgs.bases)` | In the base units named |
| `u.pc.to(u.m)`, `u.h.to(u.s, 2.0)`, `u.h.to(u.s, [1, 2])` | The number a unit is worth in another, times a value, an array or a list, which gives an array |
| `u.m.is_equivalent(u.pc)` | Whether the two are of one kind |
| `u.J == u.N * u.m`, `q.unit != u.m` | Whether one of each is the same amount, as AstroPy compares units |
| `u.m.find_equivalent_units()` | The [units of its kind](#the-units-of-one-kind), as a table |
| `u.m.physical_type` | The [kind](#the-kind-of-a-unit) of thing it measures: `length` |

Each of `bases` is a unit of one base kind, such as `u.cm` or `u.pc`, and `u.si.bases` and
`u.cgs.bases` are those of the two systems. A quantity with a base unit that none of them measures
is a compile error, and so is a unit made of several, `u.N`, which AstroPy can sometimes use.

An electric unit has no CGS form, since AstroPy keeps three CGS systems for charge; asking for one
is a compile error.

### The kind of a unit

`unit.physical_type` is AstroPy's `PhysicalType`. A kind may have several names, and equals each:

```python
energy = u.J.physical_type
print(energy)                                       # energy/torque/work
print(energy == "energy", energy == "work")         # True True
print("torque" in energy, len(energy))              # True 3
print(energy == (u.N * u.m).physical_type)          # True
```

A `for` loop over it gives each name. A kind AstroPy has no name for is `unknown`, and two of
those are equal when their units are of one kind. `str(energy)`, or an f-string, makes it a
`str`. `u.get_physical_type(x)` is the same for a unit, or for the unit of a quantity. AstroPy's
function also takes a plain number and the name of a kind; compare with the name instead.

### The units of one kind

`unit.find_equivalent_units()` lists AstroPy's units of the same kind, each with its size and its
other names, and prints as AstroPy's table:

```python
from astrobaryon import units as u


def main():
    print(u.K.find_equivalent_units())
    for unit in u.J.find_equivalent_units():
        print(unit)
```

```text
  Primary name | Unit definition | Aliases
[
  K            | irreducible     | Kelvin  ,
]
J
Ry
eV
erg
foe
```

Units with a prefix, such as `km`, are left out unless you ask for them with
`include_prefix_units=True`, written out. A loop or an index gives a unit's name as a `str`, where
AstroPy gives the unit: a unit is part of a type here, so none can be picked while the program
runs. `len` counts them, and `"pc" in lengths` looks for one by the name in the first column.
AstroPy lists `barn` as another name of itself, which Baryon leaves out. A magnitude of a
flux, such as `u.ABmag`, has no such list, as in AstroPy. A call takes about 6 milliseconds, and 19
with the prefixes.

## Units and quantities as text

| Form | Example |
| --- | --- |
| `unit.to_string(format)` | `"generic"`, `"console"`, `"unicode"`, `"latex"` or `"latex_inline"`, with `fraction=False`, `"inline"` or `"multiline"` |
| `unit.to_string("fits")` | `erg s-1 cm-2`, as a FITS header holds it. `ValueError` for a unit FITS cannot write |
| `unit.to_string("vounit")` | `erg.s**-1.cm**-2`, as a VOTable holds it, by the IVOA's VOUnits standard. `ValueError` for a unit that is a number alone |
| `unit.to_string("cds")` | `erg.s-1.cm-2`, as catalogs of the CDS in Strasbourg hold it. `ValueError` for a unit that is a number alone or has a power that is not whole |
| `unit.to_string("ogip")` | `erg / (s cm**2)`, as the FITS files of X-ray spectra hold it, by the OGIP standard. `ValueError` for a unit that it cannot write, such as `beam` |
| `q.to_string(precision=3)` | `1.235 km / s`: so many decimals, and a power of ten from 1e8 and below 1e-4, as NumPy writes a number |
| `q.to_string(format="latex", precision=4)` | `$1.248 \times 10^{12} \; \mathrm{\frac{pc}{Myr}}$` |
| `f"{unit:unicode}"`, `f"{q:latex}"` | The same formats in an f-string; a quantity takes `latex` and `latex_inline` |
| `f"{q:.2f}"` | The number so, then the unit: `2.35 km` |
| `f"{q:>20s}"`, `f"{unit:>20}"` | The whole text padded |

The text of a unit is made when compiling, so writing one costs nothing but the copy.

The FITS standard has its own list of units and lets a header hold no number but a power of ten,
so `to_string("fits")` turns a bar into `10**5 Pa` and raises `ValueError` for a week, which is 7
days. Its text is what the `BUNIT` card of an image wants:

```python
from astrobaryon import units as u
import fits


def main() -> Raises[None, KeyError | ValueError]:
    flux = 2.5 * u.mJy
    header = fits.Header()
    header["BUNIT"] = flux.unit.to_string("fits")
    unit: str = header["BUNIT"]
    print(unit)
    print((u.erg / u.s / u.cm**2).to_string("fits"))
    print(u.bar.to_string("fits"))
```

```text
mJy
erg s-1 cm-2
10**5 Pa
```

This text is made when the program runs, in about a microsecond, and so are those of `"vounit"`,
`"cds"`, `"ogip"` and of `precision=`.

## Where the answers differ from AstroPy's

- **`min` and `max` of quantities in two units** give the first one's unit. Python's functions give
  back the winner as it was written, `max(5.0 * u.m, 1.0 * u.km)` in `km`, which a compiled program
  cannot know before it runs. The values are equal.
- **`sum(values, start)`** is in the unit of the values, where Python starts from `start` and keeps
  its unit: `sum(lengths, 0.0 * u.m)` of kilometres is in `km`.
- **The last digit of a factor to CGS** can differ: of 925 products of up to four random units, 183
  factors to CGS did, by one unit in the last place, or up to four with a unit cubed, and none to
  SI.
- **Which of several equally short forms** `.si` and `.cgs` pick can differ for products of four
  unusual units, 3 of the 925. For a few, such as `u.Gy / u.K`, AstroPy's own answer changes from
  one run to the next.
- **`to_string("vounit")`** keeps every digit of a number in front of the unit, where AstroPy keeps
  eight, and quotes a unit the standard has no name for, `'electron'.s**-1`, as the standard asks,
  where AstroPy raises `ValueError`.
- **`to_string("cds")` and `to_string("ogip")`** keep every digit too, where AstroPy keeps eight and
  six: `u.solMass` is `1.988409870698051e+30 kg` to OGIP, and `1.98841e+30 kg` in AstroPy. What a
  reader of the format could not read raises `ValueError`: a number alone, and for the CDS
  `m+1/2`. A unit the CDS has no name for, such as `electron`, is written by its own, where AstroPy
  raises `ValueError`, and a gal with a prefix is so many `cm.s-2`. In the other texts of 1,700 units
  and products only `Hz s`, which is 1, was left out of one.
- **`numbers.dot(q)`**, a plain array times a quantity, keeps the unit, which AstroPy drops.

## Coming

- `prod`: its unit depends on how many elements the array holds when the program runs. AstroPy
  raises `UnitsError` for it.
- `equivalencies=` and `units=` of `find_equivalent_units`.
- `compose`, `to_system`, `get_converter`, arithmetic on a `physical_type`, and `<` between two
  units.
- `represents`, and `repr(q)` in AstroPy's form.
- `q << u.km`, and comparing or adding a plain zero, `q > 0`, which AstroPy allows for 0, infinity
  and NaN alone: write `q > 0.0 * u.km`, or `q.value > 0`.
- `unit=` of `to_string`, and an array as LaTeX.

The tests run the program above and 150 more lines, whose results AstroPy 8.0.3 gave, and compare
every digit.
