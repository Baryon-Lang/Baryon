# AstroPy's units: `astrobaryon.units`

`astrobaryon.units` is AstroPy's table of units: every unit `astropy.units` names, under every
name AstroPy gives it, for the compile-time quantities of [Units of measure](units.md)
(roadmap 4.2.3.1). [What works and what is coming](status.md#fundamental-astronomy) lists what is in
and what is not.

```python
from astrobaryon import units as u


def main():
    print((1.0 * u.Mpc).to(u.lyr))                              # 3261563.7771674334 lyr
    flux = (250.0 * u.mJy).to(u.erg / u.s / u.cm ** 2 / u.Hz)
    print(flux)                             # 2.5000000000000003e-24 erg / (Hz s cm2)
    print((1.0 * u.keV).to(u.erg))                              # 1.6021766339999998e-09 erg
    print((5.0 * u.arcsec).to(u.deg))                           # 0.001388888888888889 deg
    print(2.0 * u.solMass, (2.0 * u.solMass).to_value(u.kg))    # 2.0 solMass 3.976819741396102e+30
    print(1.0 * u.meter, 3.0 * u.parsec, 1.0 * u.μm)            # 1.0 m 3.0 pc 1.0 um
```

Every line prints what AstroPy 8.0.3 prints. The module may also be imported as
`import astrobaryon.units as u`, or a unit taken by name, `from astrobaryon.units import Mpc`.

## What it holds

- **4,330 names for 1,763 units**, everything `astropy.units` names, its
  [magnitudes of a flux](#magnitudes-of-a-flux) among them.
  [The names of AstroPy's units](astrobaryon-units-names.md) has each, with the prefixes it takes.
- **AstroPy's irreducible units**, from which every other unit is made: `m`, `kg`, `s`, `A`,
  `K`, `mol`, `cd`, `rad`, `bit`, `ct`, `ph`, `electron`, `pix`, `vox`, `chan`, `bin`, `beam`,
  `adu`, `DN`, `mgy`, `Sun`, `deg_C` and `dex`.
- **SI units and CGS units**, from `N`, `J`, `W`, `Pa`, `Hz`, `V` and `T` to `erg`, `dyn`, `G`
  and `Ba`.
- **Astronomical units**: `AU`, `pc`, `lyr`, `solMass`, `solRad`, `solLum`, `earthMass`,
  `jupiterRad`, `Jy`, `R` (rayleigh), `yr`, `deg`, `arcmin`, `arcsec`, `hourangle`, `sday`,
  `ph`, `chan`, `beam` and the rest of AstroPy's astrophysical and photometric units.
- **Every prefixed form AstroPy makes**: `km`, `Mpc`, `Gyr`, `mJy`, `keV`, `GHz`, `mas`,
  `uas`, with both spellings of micro, `um` and `μm`, and AstroPy's long names, `kilometer`.
- **Every alias**: `meter` is `m`, `parsec` is `pc`; an alias prints the unit's own name.
- **The dimensionless units** `dimensionless_unscaled`, its alias `one`, `percent` and its
  alias `pct`. `dimensionless_unscaled` is a unit divided by itself, which cancels to the plain
  number and prints no unit, as in AstroPy; `percent` is `0.01` of it and prints `%`. A plain
  number adds to, subtracts from and compares with either, converted to the plain number
  first: `2.0 * u.percent + 1.0` is `1.02` ([Units of measure](units.md)).

Each unit is defined by AstroPy's own decomposition into its irreducible units, so a
conversion's factor is AstroPy's and its result has AstroPy's bits. A unit's name, the text a
quantity prints, is AstroPy's.

The table is one generated file, `crates/driver/library/astrobaryon.units.byn`, written from
AstroPy by
[`record.py`](../../crates/driver/tests/fixtures/astrobaryon_units/record.py). The test
`crates/driver/tests/build/astrobaryon_units.rs` checks every name, printed and converted, and
1,000 conversions between random pairs of units of one kind, against AstroPy, to the last bit.

## Equivalencies

An equivalency joins units of different kinds for one purpose: a wavelength and a frequency
for light, a parallax and a distance. Pass one to `to` or `to_value` with `equivalencies=`,
or second without the name, `q.to(u.pc, u.parallax())`, as in AstroPy
([decision 0094](../decisions/0094-unit-equivalencies.md)):

```python
from astrobaryon import units as u


def main() -> Raises[None, u.UnitConversionError]:
    wavelength = 500.0 * u.nm
    print(wavelength.to(u.THz, equivalencies=u.spectral()))        # 599.5849159999999 THz
    rest = 1420.405751768 * u.MHz
    line = 1420.0 * u.MHz
    print(line.to(u.km / u.s, equivalencies=u.doppler_radio(rest)))  # 85.63... km / s
    print((2.0 * u.mas).to(u.pc, equivalencies=u.parallax()))      # 500.0 pc
    try:
        print(wavelength.to(u.s, equivalencies=u.spectral()))
    except u.UnitConversionError as error:
        print(error.message)    # 'nm' (length) and 's' (time) are not convertible
```

- **The equivalencies**: `u.spectral()`, `u.parallax()`, `u.temperature()` between kelvins and
  degrees Celsius and [Fahrenheit](#imperial-units), `u.temperature_energy()`,
  `u.mass_energy()` and `u.dimensionless_angles()`;
  `u.doppler_radio(rest)`, `u.doppler_optical(rest)` and `u.doppler_relativistic(rest)` from a
  rest frequency, wavelength or energy; `u.spectral_density(wav)` at a wavelength or frequency;
  and `u.brightness_temperature(frequency)` with or without a beam's solid angle. Each gives an
  `Equivalencies` value, and `+` joins two, `u.spectral() + u.parallax()`, as AstroPy's lists
  join.
- **Any target compiles**: with `equivalencies=`, the target unit may be of any kind. When the
  program runs, the first pair that joins the two units converts the value, with AstroPy's
  arithmetic, so the result has AstroPy's bits. Two units of one kind convert by their scales.
- **No pair raises**: when no pair joins the units, the call raises `u.UnitConversionError` with
  AstroPy's message, so it needs a `try` or a `Raises` that lists it. Without `equivalencies=`,
  `q.to(unit)` stays checked when the program is compiled.
- **Arrays**: a quantity of an `Array[f64, 1]` converts every element, in parallel, after the
  pair is found once. The numbers must be `f64`: a quantity of `f32` numbers with
  `equivalencies=` is a compile error.
- **The rest's unit**: a rest frequency, wavelength or energy is taken in Hz, kHz, MHz, GHz or
  THz; Å, nm, µm, mm, cm or m; or eV or keV. One given in Hz, Å or eV gives AstroPy's bits
  exactly; one in another unit is converted to those first, which can change the last bit of
  about one conversion in five. Convert a rest in any other unit first:
  `u.doppler_radio(rest.to(u.GHz))`.

### Scales of a telescope, and constants

These take what an instrument or an observation fixes, and join units through it
(roadmap 4.2.18.4):

```python
from astrobaryon import units as u


def main() -> Raises[None, u.UnitConversionError]:
    pixels = u.pixel_scale(0.396 * u.arcsec / u.pix)
    print((240.0 * u.pix).to(u.arcmin, equivalencies=pixels))
    plate = u.plate_scale(67.0 * u.arcsec / u.mm)
    print((1.5 * u.arcmin).to(u.mm, equivalencies=plate))
    beam = u.beam_angular_area(120.0 * u.arcsec**2)
    print((3.0 * u.mJy / u.beam).to(u.MJy / u.sr, equivalencies=beam))
    planck = u.thermodynamic_temperature(143.0 * u.GHz)
    print((100.0 * u.uK).to(u.MJy / u.sr, equivalencies=planck))
    zero = u.zero_point_flux(3631.1 * u.Jy)
    print((1.2 * u.nmgy).to(u.uJy, equivalencies=zero))
    print((100.0 * u.dimensionless_unscaled).to(u.mag, equivalencies=u.logarithmic()))
    shift = 0.0045 * u.dimensionless_unscaled
    print(shift.to(u.km / u.s, equivalencies=u.doppler_redshift()))
    print((0.5 * u.G).to(u.A / u.m, equivalencies=u.magnetic_flux_field()))
    print((18.015 * u.g / u.mol).to(u.u, equivalencies=u.molar_mass_amu()))
```

It prints what AstroPy 8.0.3 prints:

```text
1.584 arcmin
1.3432835820895521 mm
1.0636292574038049 MJy / sr
0.0379931973947546 MJy / sr
4.3573200000000005 uJy
-5.0 mag
1346.0306929581484 km / s
39.78873577822725 A / m
18.015 u
```

| Function | Joins | From |
| --- | --- | --- |
| `u.beam_angular_area(beam_area)` | Jy / beam and Jy / sr; beams and solid angles | The beam's solid angle |
| `u.pixel_scale(pixscale)` | Pixels and angles, lengths or speeds | The angle, length or speed per pixel, or pixels per angle or length |
| `u.plate_scale(platescale)` | Lengths in the focal plane and angles | The angle per length, or the length per angle |
| `u.zero_point_flux(flux0)` | Maggies, `u.mgy` and `u.nmgy`, and fluxes | The flux of magnitude 0, per unit frequency or wavelength |
| `u.thermodynamic_temperature(frequency, T_cmb=None)` | Jy / sr and K of the cosmic microwave background | The frequency or wavelength; `T_cmb` is 2.7255 K unless given |
| `u.magnetic_flux_field(mu_r=1.0)` | The flux density B, T or G, and the field strength H, A / m | The medium's relative permeability |
| `u.doppler_redshift()` | A redshift caused by motion and the radial velocity | |
| `u.logarithmic()` | A ratio and dex, dB or magnitudes | |
| `u.molar_mass_amu()` | g / mol and atomic mass units | |

A ratio or a redshift is a quantity with no unit, `0.0045 * u.dimensionless_unscaled`, since a
plain number has no `to`. AstroPy's `beam_angular_area` also takes a unit, and its `pixel_scale` any
unit per pixel, such as Hz; here a scale of another kind is a compile error.

### Where they are and how they are checked

The pairs live in `crates/driver/library/astrobaryon_units_equivalencies.byn`,
`astrobaryon_units_equivalency_scales.byn` and
`astrobaryon_units_equivalency_kinds.byn`. The tests
`crates/driver/tests/build/astrobaryon_equivalencies.rs` check 2,510 conversions of the library and
872 through these names, single values and arrays, and AstroPy's message for 167 pairs of units no
pair joins, against AstroPy 8.0.3, to the last bit, and `unit_scales.rs` there 470 more through the
nine of the table above.

## Cost

A unit costs nothing when the program runs: units live in types, and the compiled program
holds plain numbers and one multiply for each conversion ([Units of
measure](units.md)). Importing the table adds no time a build can measure: `baryon check` of a
program that uses it takes 0.22 s, the same as one that does not.

## Comparing within a tolerance

```python
from astrobaryon import units as u


def main():
    measured = Array([1.0, 2.0, 3.0]) * u.pc
    listed = Array([3.26156378, 6.6, 9.78469133]) * u.lyr
    print(u.isclose(measured, listed))                       # [ True False  True]
    print(u.allclose(measured, listed, atol=0.1 * u.lyr))    # True
    print(u.isclose(1.0 * u.km, 1000.02 * u.m, rtol=1e-4))   # True
```

- **`u.isclose(a, b, rtol=1e-5, atol=0, equal_nan=False)`** says whether `a` and `b` agree: a
  `bool` for two numbers, and an array of them for two arrays of one shape or an array and a
  number. **`u.allclose`** takes the same and says whether all of them do.
- Two values are close when they are within `atol + rtol * abs(b)` of each other. `b` and `atol`
  are converted to the unit of `a` first. `atol` is zero unless given, and has a unit: NumPy's
  `1e-8` would mean nothing without one. Zero is then close to nothing but zero.
- Two infinities of one sign are close. NaN is close to nothing, unless `equal_nan=True`, which
  makes two NaNs close.
- Units of different kinds, or a plain number beside a quantity with a unit, are refused when the
  program is compiled, where AstroPy raises `UnitConversionError` when it runs. Plain numbers and
  ratios such as `u.percent` compare with each other.
- They take numbers and arrays of one or two dimensions of `f64`. Two arrays of different shapes
  panic, where AstroPy stretches a length of one. `a` is the array when one of the two is a number.

## Magnitudes

AstroPy's logarithmic units are in the table as AstroPy's plain units are (roadmap 4.2.3.2,
card 179): `dex`, an irreducible unit, `dB = 0.1 dex`, and `mag = -0.4 dex` with its prefixed
forms such as `mmag`. A plain magnitude is a quantity like any other: magnitudes add, subtract and
compare, and divide by an area of sky, with AstroPy's results. One that says which flux it is
counted from, `20.0 * u.ABmag`, is [below](#magnitudes-of-a-flux).

```python
from astrobaryon import units as u


def main():
    peak = 22.4 * u.mag
    modulus = 42.326635333167445 * u.mag
    print(peak - modulus)                          # -19.926635333167447 mag
    print((1.0 * u.mag).to(u.dex))                 # -0.4 dex
    print(2.0 * u.mag / u.arcsec ** 2)             # 2.0 mag / arcsec2
    print((0.65 * u.mag).to(u.mmag))               # 650.0 mmag
```

A magnitude's scale is negative, -0.4 dex, since a brighter source has a smaller magnitude; a
fractional power of a magnitude, which has no real value, is a compile error, where AstroPy
gives a complex scale. A fractional power of a unit whose negative scales cancel, such as
`(u.mag / u.mmag) ** 0.5`, has a real scale and is a unit, as in AstroPy.

### Magnitudes of a flux

A magnitude is the logarithm of a flux against a reference: 20 AB magnitudes are 36.3 µJy. Called
with a unit, `u.mag`, `u.dex` and `u.dB` are counted from it, and the reference is part of the
type, so an AB magnitude cannot be taken for an ST one
([decision 0119](../decisions/0119-magnitudes-of-a-physical-unit.md), roadmap 4.2.3.5):

```python
from astrobaryon import units as u


def flux(magnitude: Quantity[u.ABmag]) -> Quantity[u.uJy]:
    return magnitude.to(u.uJy)


def main():
    star = 20.0 * u.ABmag
    print(star, "is", round(flux(star), 3))        # 20.0 mag(AB) is 36.308 uJy
    print(round((3631.0 * u.Jy).to(u.ABmag), 3))   # -0.0 mag(AB)
    print(star - 0.12 * u.mag)                     # 19.88 mag(AB)
    print(star - 18.0 * u.ABmag)                   # 2.0 mag
    seen = u.Magnitude(10.0 * u.ct / u.s)
    print(seen)                                    # -2.5 mag(ct / s)
    zero = star - seen
    print(zero)                                    # 22.5 mag(AB s / ct)
    print(u.Magnitude(1000.0 * u.ct / u.s) + zero)  # 15.0 mag(AB)
    print((star + 21.0 * u.ABmag) / 2.0)           # 20.5 mag(AB)
    gravity = 4.4 * u.dex(u.cm / u.s ** 2)
    print(round(gravity.to(u.m / u.s ** 2), 2))    # 251.19 m / s2
```

| Written | What it is |
| --- | --- |
| `u.ABmag`, `u.STmag` | `u.mag(u.AB)` and `u.mag(u.ST)`: flux per frequency and per wavelength |
| `u.M_bol`, `u.m_bol` | `u.mag(u.Bol)` and `u.mag(u.bol)`: absolute and apparent bolometric magnitudes, a power and a power per area |
| `u.mag(u.ct / u.s)`, `u.dex(u.cm / u.s ** 2)`, `u.dB(u.mW)` | Counted from any unit that is no logarithm itself. `u.MagUnit`, `u.DexUnit` and `u.DecibelUnit` are the same three, and `u.LogUnit` is `u.dex` |
| `u.Magnitude(flux)`, `u.Dex(...)`, `u.Decibel(...)` | The logarithm of a quantity, counted from its own unit, or from the one of a second argument, `u.Magnitude(flux, u.ABmag)`. `u.LogQuantity` gives dex, or the unit it is given |
| `Quantity[u.ABmag]`, `u.Magnitude[u.ABmag]` | The type, one number; `Quantity[Array[f64, 1], u.ABmag]` for many |
| `m.physical` | The flux in the unit the magnitude is counted from: `1e-08 AB` for 20 AB magnitudes. For a color, the ratio |

- **Adding and subtracting** two magnitudes multiplies and divides their fluxes, and so their
  references: a color is a plain `mag`, a zero point is in `mag(AB s / ct)`, and a plain `mag`,
  `dex` or `dB`, such as an extinction, keeps the reference and the function of the other side:
  `1.0 * u.dex + 20.0 * u.ABmag` is `17.5 mag(AB)`. Otherwise the left side's function stays.
- **Times a number**, a magnitude's reference is raised to it, `mag(AB2)` for `2.0 * star`, so
  the mean of two, `(a + b) / 2.0`, is in `mag(AB)` again. The type depends on the number, so it
  is a literal or a `Final`; for one the program finds as it runs, scale `m.value`.
- **Converting.** `.to(unit)` goes between a magnitude and a flux and from one reference to
  another. Where the program only names a unit, as a parameter's type does, a magnitude converts to
  another reference of the same kind on its own, `mag(Jy)` to `mag(AB)`, which adds a constant. A
  flux never becomes a magnitude on its own.
- **Between AB and ST** the wavelength decides, so it is given:
  `star.to(u.STmag, u.spectral_density(5500.0 * u.AA))` is `20.0097616901514 mag(ST)`. Any of the
  [equivalencies](#equivalencies) joins the fluxes behind the magnitudes.
- **A flux of zero** is `inf`, and a negative one `nan`, as in AstroPy.
- **Arrays** have the `mean`, `min`, `max`, `std` and `var` of their numbers. The mean magnitude is
  not the magnitude of the mean flux: for that, convert first. `sum`, a minus sign, `abs` and `sqrt`
  are compile errors with a reference, as AstroPy refuses them when it runs.

In memory a magnitude is its number alone, so adding an extinction costs one addition, and going
to a flux or back costs what `10 ** x` or `log10(x)` does.

Three things differ from AstroPy:

| AstroPy | Baryon | Why |
| --- | --- | --- |
| `(2 * u.mag).to(u.one)` is an error, and the same of a color, which prints alike, is a ratio | Both are the ratio | One plain magnitude, not two kinds that look the same |
| `20 * u.ABmag == 20 * u.STmag` is `False` | A compile error | As for every two quantities of different kinds |
| `star.to(u.mag(u.Jy))` raises ten to the magnitude and takes the logarithm again | Adds a constant | One rounding in place of three, so the sixteenth digit can differ |

In text the unit is `"mag(AB)"`, both in a program, `u.Unit("mag(AB)")`, and as the `unit=` of an
`NDData`. ECSV and VOTable files keep it, and read what AstroPy wrote there; a table of the CDS
has `[cm/s2]` for `u.dex(u.cm / u.s ** 2)`, read and written. A file is read in the unit that its
column has: `mag(AB)` into a field of `u.STmag` is a `ValueError`, so read it as it is and convert
it. FITS, CSV and fixed-width files have no way to say what a magnitude counts from, so writing
one there is an error. AstroPy hides the unit in a comment of a FITS file, which other programs do
not see, and Baryon does not read it: declare such a column as a plain number.

## Imperial units

Miles, pounds, gallons, horsepower and the rest of AstroPy's `u.imperial` are in a module of their
own, `astrobaryon.units.imperial`, with AstroPy's 59 names for 30 units. Write
`u.imperial.mile`, or import the module:

```python
from astrobaryon import units as u
from astrobaryon.units import imperial


def main() -> Raises[None, u.UnitConversionError]:
    speed = 30.0 * imperial.mile / u.hour
    print(speed.to(u.m / u.s))                                               # 13.4112 m / s
    print((20.0 * u.deg_C).to(imperial.deg_F, equivalencies=u.temperature()))  # 68.0 deg_F
```

`deg_F` is a base unit, as in AstroPy, because a Fahrenheit reading starts from another zero than
a kelvin's: `u.temperature()` converts between them. `imperial.deg_R`, the degree Rankine, starts
at absolute zero, so it converts to kelvins without. `cal`, `kcal` and `BTU` are here too. AstroPy's
`u.imperial.enable()`, which adds these names to those that text is read with, is not built: a
unit's text is read with the names of [`astropy.units`](#units-as-text) alone.

## Units as text

Text written in the program, `u.Unit("km / s")`, is a unit as `u.km / u.s` is
([Units written as text](units.md#units-written-as-text)). A unit decided when the program runs, such as a FITS file's `BUNIT`, is text, as `NDData` and
`CCDData` hold it ([card 204](astrobaryon-nddata.md#units-are-text)). That text is read as
AstroPy's `Unit(text)` reads it, with every name of AstroPy's unit registry, from a second table
`record.py` generates, and written back as AstroPy's `str(unit)` writes it.

## For AstroPy users

| AstroPy | Baryon |
| --- | --- |
| `import astropy.units as u` | `from astrobaryon import units as u` |
| `5.0 * u.km / u.s`, `q.to(u.pc / u.Myr)`, `q.value`, `q.unit` | The same |
| `q.value[0] = 9.0`, which changes `q` | `q[0] = 9.0 * u.m`: `q.value` is a copy, so changing it is a compile error ([Changing an element](units.md#changing-an-element)) |
| `u.Quantity[u.km]` in an annotation | The same, or `Quantity[u.km]` |
| `u.def_unit("furlong", 201.168 * u.m)` | The same, at module level or [in a function](units.md#defining-units) |
| `u.Quantity(5.0, u.km)`, `u.Quantity(q, u.m)` | The same ([Making one with `Quantity`](units.md#making-one-with-quantity)) |
| `u.Quantity([1, 2], u.m)`, `u.Quantity([60 * u.s, 1 * u.min])` | The same |
| `Angle(1.0, u.deg)`, `Distance(8.2, u.kpc)`, `CCDData(image, unit=u.adu)`, `SkyCoord(text, unit=(u.hourangle, u.deg))` | The same | A unit is given to the `unit` of these classes; a function of your own takes a quantity |
| `u.Unit("km / s")`, `q.to("m / s")`, `u.Quantity("15 m / s")` | The same, for text written in the program ([Units written as text](units.md#units-written-as-text)) |
| `u.Unit(name)`, where the running program finds the text | Coming (roadmap 4.2.3) |
| `q.si`, `q.cgs`, `q.decompose()`, `q.decompose(bases=[u.cm, u.g, u.s])`, `unit.to_string("latex")`, `f"{q:latex}"` | The same ([Functions of quantities](quantity-functions.md)) |
| `np.sin(30 * u.deg)`, `np.exp(-h * nu / (k_B * T))`, `np.sqrt(area)` | `math.sin(30 * u.deg)` and so on, for one value or an array |
| `q.to(u.GHz, equivalencies=u.spectral())` and AstroPy's other equivalencies | The same, checked when the program runs ([Equivalencies](#equivalencies)) |
| `np.trapezoid(flux, nu)` | [`integrate.trapezoid(flux, nu)`](integration.md#the-rules), in the product of the units |
| `u.allclose(a, b)`, `u.isclose(a, b, atol=0.1 * u.lyr)` | The same; other kinds of unit are a compile error ([Comparing within a tolerance](#comparing-within-a-tolerance)) |
| `u.percent`, `u.one`, `u.dimensionless_unscaled` | The same |
| `u.mag`, `u.mmag`, `u.dex`, `u.dB` | The same, as plain units ([Magnitudes](#magnitudes)) |
| `u.Magnitude(flux)`, `20 * u.ABmag`, `u.mag(u.ct / u.s)` | The same ([Magnitudes of a flux](#magnitudes-of-a-flux)) |
| `u.imperial.inch`, `from astropy.units import imperial` | The same ([Imperial units](#imperial-units)); `imperial.enable()` is not built |
| `u.cds.mmHg` | Coming: AstroPy keeps these out of `astropy.units` too, in a module of their own |
| `astropy.constants` | `astrobaryon.constants` ([AstroPy's constants](astrobaryon-constants.md)) |
