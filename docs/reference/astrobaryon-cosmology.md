# Cosmology: `astrobaryon.cosmology`

`astrobaryon.cosmology` is AstroPy's `astropy.cosmology` for the FLRW models: distances, times,
volumes, densities and temperatures of an expanding universe at a redshift, with AstroPy's
names, parameters and units, and AstroPy's results to the last bit or two (roadmap 4.2.8.1).

```python
from astrobaryon import units as u
from astrobaryon.cosmology import CosmologyError, FlatLambdaCDM, Planck18
from integrate import IntegrationError


def main() -> Raises[None, ValueError | IntegrationError | CosmologyError]:
    cosmo = FlatLambdaCDM(H0=70 * u.km / u.s / u.Mpc, Om0=0.3, Tcmb0=2.725 * u.K)
    print(cosmo.luminosity_distance(1.0))       # 6607.05286426092 Mpc
    print(cosmo.age(0.0).to(u.Myr))             # 13461.701298191669 Myr
    planck = Planck18()
    print(planck.H0, planck.distmod(1.0))       # 67.66 km / (Mpc s) 44.15975464691881 mag
    print(planck.z_at_value("age", 2.0 * u.Gyr))   # 3.191303928287439
```

The worked example is [`galaxy_distances.byn`](../examples/galaxy_distances.byn): distances,
sizes and look-back times for a handful of galaxies and quasars, beside the AstroPy code that
gives the same numbers.

## Making a cosmology

Each of AstroPy's ten FLRW classes is a constructor of the same name that makes an `FLRW`. They
take AstroPy's parameters in AstroPy's order and with its defaults:

| Constructor | Dark energy | Parameters after `H0` and `Om0` |
| --- | --- | --- |
| `FlatLambdaCDM` | A cosmological constant, `w = -1` | `Tcmb0`, `Neff`, `m_nu`, `Ob0` |
| `LambdaCDM` | The same, with any curvature | `Ode0`, `Tcmb0`, `Neff`, `m_nu`, `Ob0` |
| `FlatwCDM`, `wCDM` | `w = w0` | as above, then `w0` |
| `Flatw0waCDM`, `w0waCDM` | `w = w0 + wa (1 - a)`, Linder 2003 | as above, then `w0`, `wa` |
| `FlatwpwaCDM`, `wpwaCDM` | `w = wp + wa (a_p - a)`, pivoting at `zp` | as above, then `wp`, `wa`, `zp` |
| `Flatw0wzCDM`, `w0wzCDM` | `w = w0 + wz z` | as above, then `w0`, `wz` |

- `H0` is the Hubble constant today, a `Quantity` in km/s/Mpc or a plain number in those units.
- `Om0`, `Ode0` and `Ob0` are the matter, dark energy and baryon densities today over the
  critical density. A flat model takes no `Ode0`: its dark energy is what matter and radiation
  leave of the critical density.
- `Tcmb0` is the CMB temperature today, `0 K` by default, which leaves out radiation.
- `Neff` is the effective number of neutrino species, 3.04 by default.
- `m_nu` is one neutrino mass for every species, `0.06 * u.eV`, or an array of masses, one per
  species, `masses * u.eV`, named as `m_nu=`.

A constructor raises `ValueError` with AstroPy's message for a negative `Om0`, `Neff`, `Ob0` or
mass, for `Ob0 > Om0`, and for a number of masses other than one or `floor(Neff)`. A negative
`H0` is taken, as AstroPy takes it.

The eight parameter sets AstroPy ships are functions: `WMAP1()`, `WMAP3()`, `WMAP5()`,
`WMAP7()`, `WMAP9()`, `Planck13()`, `Planck15()` and `Planck18()`, AstroPy's default. Each is
the published measurement of its paper, a flat `LambdaCDM` model, and its `name` is the set's.

`default_cosmology.get()` is AstroPy's default, `Planck18()`, and `default_cosmology.validate("WMAP9")`
is the built-in set of a name that a program reads, with AstroPy's `ValueError` for any other.
AstroPy's `default_cosmology.set`, which changes the default for a whole program, is not provided:
hand the cosmology to what needs it.

## Reading a cosmology

The parameters are attributes, as in AstroPy: `H0` and `Tcmb0` with their units, `h`, `Om0`,
`Ode0`, `Ok0`, `Ob0`, `Odm0`, `Ogamma0`, `Onu0`, `Otot0` and `Neff` as numbers, `m_nu` as an
array in eV, `Tnu0`, `critical_density0` in g/cm³, `hubble_time` in Gyr, `hubble_distance` in
Mpc, and `is_flat` and `has_massive_nu`. `print(cosmo)` writes AstroPy's text, the constructor with
its parameters: `FlatLambdaCDM(name="Planck18", H0=67.66 km / (Mpc s), Om0=0.30966, ...)`.

At a redshift `z`:

| Method | Gives |
| --- | --- |
| `comoving_distance(z)`, `comoving_transverse_distance(z)` | Mpc |
| `angular_diameter_distance(z)`, `luminosity_distance(z)`, `lookback_distance(z)` | Mpc |
| `angular_diameter_distance_z1z2(z1, z2)` | Mpc, between two redshifts |
| `distmod(z)` | The distance modulus, a `Quantity` in magnitudes (`u.mag`) |
| `lookback_time(z)`, `age(z)` | Gyr |
| `absorption_distance(z)` | A number |
| `comoving_volume(z)` | Mpc³, the whole sky |
| `differential_comoving_volume(z)` | Mpc³/sr per unit redshift |
| `kpc_comoving_per_arcmin(z)`, `kpc_proper_per_arcmin(z)` | kpc/arcmin |
| `arcsec_per_kpc_comoving(z)`, `arcsec_per_kpc_proper(z)` | arcsec/kpc |
| `H(z)` | km/s/Mpc |
| `critical_density(z)` | g/cm³ |
| `Tcmb(z)`, `Tnu(z)` | K |
| `Om(z)`, `Ob(z)`, `Odm(z)`, `Ok(z)`, `Ode(z)`, `Ogamma(z)`, `Onu(z)`, `Otot(z)` | Numbers |
| `efunc(z)`, `inv_efunc(z)`, `w(z)`, `de_density_scale(z)`, `nu_relative_density(z)` | Numbers |
| `scale_factor(z)` | `1 / (1 + z)` |
| `scale_factor0` | The scale factor today, 1, a property |

The distances, times and volumes are integrals of `1 / E(z)`, computed as AstroPy computes them:
SciPy's `quad` over AstroPy's compiled integrand for the model's class, or AstroPy's closed form
for a `LambdaCDM` model without radiation. A curved model's `comoving_volume` is the one
exception: AstroPy's closed form for it cancels at small redshifts, so Baryon uses the series
of the same integral there ([Accuracy](#accuracy)). Where `quad` misses its tolerance, the
method raises `integrate`'s `IntegrationError`, where SciPy would warn and return its estimate
([decision 0065](../decisions/0065-integrate-api.md)), so those methods are written
`Raises[..., IntegrationError]`.

## Comparing two cosmologies

`cosmology_equal(a, b)` is whether two cosmologies are equal, as AstroPy's: made by one constructor
with equal parameters, and with one name, `Planck18` or none. With `allow_equivalent=True` the names
may differ, and `FlatLambdaCDM(70.0, 0.3)` equals `LambdaCDM(70.0, 0.3, 0.7)`, which is flat too.
AstroPy's `format=` is for cosmologies in other forms, such as tables, which are not here.

## Cosmologies in files

`cosmo.write(path)` writes a cosmology to an ECSV file, a small table of text, and
`Cosmology.read(path)` gives it back with every digit. The file is AstroPy's, so a cosmology goes
from a Python program to a Baryon one and back:

```python
from astrobaryon.cosmology import Cosmology, FlatwCDM


def main() -> Raises[None, OSError | ValueError]:
    cosmo = FlatwCDM(H0=70.0, Om0=0.3, w0=-0.9)
    cosmo.name = "mine"
    cosmo.write("mine.ecsv", overwrite=True)
    print(Cosmology.read("mine.ecsv"))
```

```text
FlatwCDM(name="mine", H0=70.0 km / (Mpc s), Om0=0.3, Tcmb0=0.0 K, Neff=3.04, m_nu=None, Ob0=0.0, w0=-0.9)
```

- The name ends in `.ecsv`, or `format="ascii.ecsv"` says what the file is. A file that is there
  already raises `OSError` without `overwrite=True`.
- The class is in the file, so `read` gives a `LambdaCDM` or a `w0waCDM` as it was written. A
  parameter the file leaves out takes its default.
- A file with a parameter its class does not have, with one in another unit than AstroPy writes, or
  with several cosmologies raises `ValueError`.
- **`cosmo.write("mine.mrt")`** writes a machine-readable table, the form the AAS journals ask for,
  and `Cosmology.read("mine.mrt")` reads one; for another ending, `format="ascii.mrt"` says so. The
  file is AstroPy's `format="ascii.mrt"`, byte for byte. A cosmology without a name or without
  neutrinos has no column for them, and reads back as it was, here and in AstroPy, which cannot
  write one itself. The table has room for one line of text, so a name with a line break raises
  `ValueError`.
- The notes AstroPy keeps beside its built-in sets, such as the paper each is from, are not kept.

## Many redshifts at once

Every method that takes a redshift, `luminosity_distance`, `age`, `H`, `Om`, `critical_density`,
`comoving_volume` and the others, also takes an `Array[f64, 1]` of redshifts and gives an array,
computed in parallel across the cores: `cosmo.H(Array([0.0, 0.5, 1.0]))`. Only `distances` and
`angular_diameter_distance_z1z2` take one redshift at a time. Each element has the bits
of the method at that redshift alone, whatever the number of threads. If `quad` misses its
tolerance at some element, the method raises that element's error, for the lowest such index.

`distances(z)` gives every distance to one redshift from one integral, as a `Distances`:
`comoving`, `transverse`, `angular_diameter` and `luminosity` in Mpc and `distmod` in
`u.mag`, each with the bits its own method gives, for half the work of calling
`luminosity_distance` and `distmod` (card 158). AstroPy has no such method.

## The redshift for a value

`cosmo.z_at_value(name, fval)` is AstroPy's `z_at_value`: the redshift at which the method
`name` gives `fval`. It runs AstroPy's search, SciPy's Brent minimization of `|f(z) - fval|`,
walled off outside `zmin` to `zmax`, with AstroPy's keywords and defaults: `zmin=1e-8`,
`zmax=1000.0`, `ztol=1e-8` and `maxfun=500`.

```python
z = planck.z_at_value("luminosity_distance", 6000.0 * u.Mpc)    # 0.9042569526148031
z = planck.z_at_value("angular_diameter_distance", 1500.0 * u.Mpc, zmin=2.5)   # 3.7823267973347017
```

`fval` is a time in Gyr for `"age"` and `"lookback_time"`, a distance in Mpc for the five
distances, magnitudes for `"distmod"`, and a plain number for `"absorption_distance"`, the density
parameters, `"efunc"`, `"inv_efunc"`, `"w"`, `"de_density_scale"`, `"nu_relative_density"`
and `"scale_factor"`. A method and value that do not fit raise `ValueError`. When the best
redshift lies at `zmin` or `zmax`, which usually means the value is out of reach in that range,
it raises `CosmologyError` with AstroPy's message. A function such as the angular diameter
distance reaches one value at two redshifts; `zmin` and `zmax` choose which, as in AstroPy.

`fval` can be an array of values, as in AstroPy, and the redshifts come back as one. The searches are
shared among the cores, all in the one range `zmin` to `zmax`: a thousand ages take 0.95 s on one core
of a 2.3 GHz Xeon and 0.21 on four, where AstroPy takes 3.8. The redshifts have the bits that one
value at a time gives. The first value without a redshift raises, and no values give an empty array,
where AstroPy raises `ValueError`.

```python
z = planck.z_at_value("age", Array([1.0, 2.0, 8.5]) * u.Gyr)    # [5.66568245 3.1913039  0.51250637]
```

## Little h, and redshift as a unit

`from astrobaryon.cosmology import units as cu` is AstroPy's `astropy.cosmology.units`. A survey or
a simulation that leaves the Hubble constant open writes a distance in Mpc / h, where h is `H0`
over 100 km / s / Mpc. `cu.littleh` is that h as a unit, and `cu.with_H0(H0)` puts a value in for
it, at any power and inside any unit:

```python
from astrobaryon import units as u
from astrobaryon.cosmology import WMAP9
from astrobaryon.cosmology import units as cu


def main() -> Raises[None, u.UnitConversionError]:
    h70 = cu.with_H0(70.0 * u.km / u.s / u.Mpc)
    print((100.0 * (u.Mpc / cu.littleh)).to(u.Mpc, equivalencies=h70))
    print((3.7 * (u.solMass / cu.littleh ** 2)).to(u.solMass, equivalencies=h70))
    print((Array([0.01, 0.1]) * (cu.littleh / u.Mpc)).to(u.Mpc ** -1, equivalencies=h70))
    cmb = cu.redshift_temperature(WMAP9())
    print((1100.0 * cu.redshift).to(u.K, equivalencies=cmb))
```

```text
142.85714285714286 Mpc
7.551020408163267 solMass
[0.007 0.07 ] 1 / Mpc
3000.225 K
```

- **`cu.with_H0()`** without a value takes `Planck18()`'s, AstroPy's default. `WMAP9().H0` is
  another cosmology's. The results have AstroPy's bits.
- **`cu.redshift`** is a unit for a cosmological redshift, a kind of its own. The methods of a
  cosmology take plain numbers, `cosmo.age(z.value)`.
- **`cu.redshift_temperature(cosmology)`** joins a redshift and the temperature of the cosmic
  background there. The way back, from a temperature, is exact, where AstroPy searches for it to
  about 8 digits; it takes no `zmin` and `zmax`.
- **`cu.dimensionless_redshift()`** makes a redshift a plain number. AstroPy does so in every
  conversion once its cosmology is imported; here `to` is given it by name.
- **Not built:** `redshift_distance`, `redshift_hubble` and `with_redshift`. Write
  `cosmo.comoving_distance(1.5)` and `cosmo.H(1.5)`, and `cosmo.z_at_value` for the way back.

## Side by side with AstroPy

The worked example, [`galaxy_distances.byn`](../examples/galaxy_distances.byn), and the AstroPy
program that prints the same lines, to the last digit:

```python
import astropy.units as u
from astropy.cosmology import FlatLambdaCDM, Planck18, z_at_value

cosmo = Planck18
for name, z in [("M87", 0.00428), ("3C 273", 0.158), ("Abell 1689", 0.183),
                ("a galaxy at z = 2", 2.0), ("GN-z11", 10.6)]:
    print(name, "at z =", z)
    print("  luminosity distance:", cosmo.luminosity_distance(z))
    print("  distance modulus:", cosmo.distmod(z))
    print("  kpc per arcsecond:", 1.0 / cosmo.arcsec_per_kpc_proper(z).value)
    print("  light travel time:", cosmo.lookback_time(z))
    print("  age of the universe then:", cosmo.age(z))
print("at z = 2:", cosmo.comoving_distance(2.0), cosmo.angular_diameter_distance(2.0),
      cosmo.luminosity_distance(2.0))
print("1 Gyr after the Big Bang: z =", float(z_at_value(cosmo.age, 1 * u.Gyr)))
simple = FlatLambdaCDM(H0=70, Om0=0.3, Tcmb0=2.725)
print("flat, H0 = 70, Om0 = 0.3: age today", simple.age(0.0))
```

The Baryon version differs where the [table below](#for-astropy-users) says: `Planck18()` is
called, `distances(2.0)` gives the three distances from one integral, `z_at_value` names the
method, and `Tcmb0` carries its unit.

## For AstroPy users

| AstroPy | Baryon |
| --- | --- |
| `from astropy.cosmology import FlatLambdaCDM, Planck18` | `from astrobaryon.cosmology import FlatLambdaCDM, Planck18` |
| `FlatLambdaCDM(H0=70, Om0=0.3)` | The same; `H0` may also be `70 * u.km / u.s / u.Mpc` |
| `FlatLambdaCDM(..., Tcmb0=2.725)` | `Tcmb0=2.725 * u.K`: a temperature is a `Quantity` |
| `LambdaCDM(..., m_nu=[0, 0, 0.06] * u.eV)` | The same |
| `Planck18.luminosity_distance(z)` | `Planck18().luminosity_distance(z)` |
| `cosmo.distmod(z)` | The same, a `Quantity` in `u.mag` |
| `z_at_value(cosmo.age, 2 * u.Gyr)` | `cosmo.z_at_value("age", 2.0 * u.Gyr)` |
| `z_at_value(cosmo.age, [1, 2] * u.Gyr)` | `cosmo.z_at_value("age", Array([1.0, 2.0]) * u.Gyr)` |
| `isinstance(cosmo, FlatLambdaCDM)` | Not built: every model is an `FLRW` |
| `cosmo.name`, `cosmo.meta`, `cosmo.clone(...)` | `name`, empty until set for a model made by hand; `meta` and `clone` are not built |
| `cosmo.write("lcdm.ecsv")`, `Cosmology.read("lcdm.ecsv")`, and the same with `format="ascii.mrt"` | The same, byte for byte but for the notes of the built-in sets and a name that starts with `#`, which AstroPy writes without quotes and cannot read back; no `ascii.latex` or `ascii.html`, and no `to_format` |

These differ from AstroPy, each a choice of the prototype that the chief designer may change:

- **The built-in sets are functions.** `Planck18()` makes the set each time it is called,
  where AstroPy's `Planck18` is a value: Baryon's module constants are numbers and units only.
  Keep one in a variable, `planck = Planck18()`, to reuse it.
- **Every model is an `FLRW`.** Baryon has no inheritance, so the constructors under AstroPy's
  class names all make one class, AstroPy's own base class name, and a type annotation says
  `FLRW`.
- **`z_at_value` names the method.** A bound method cannot be passed yet, so it is a method of
  the cosmology that takes the name of the method to invert. It gives a plain number where
  AstroPy gives a redshift `Quantity`; AstroPy's `method`, `bracket` and `verbose` are not
  built, nor an array of `zmin`, `zmax`, `ztol` or `maxfun`.
- **The redshift is a plain number**, not a [`cu.redshift`](#little-h-and-redshift-as-a-unit).
- **An integral that misses its tolerance raises** `IntegrationError`, where AstroPy warns.
- **A curved model's `comoving_volume` is more accurate than AstroPy's.** AstroPy's closed form
  subtracts two nearly equal numbers wherever the curvature times the distance squared is
  small, and loses digits; Baryon sums the series of the same integral there, so the two
  differ by AstroPy's error ([Accuracy](#accuracy)).
- **A flat model with `Om0` above 1 and no radiation gives real distances.** AstroPy's closed form
  gives complex numbers there; Baryon gives their real part. Past the redshift where such a
  model stops growing, below 0, both keep the distance and age of that moment.
- **Redshifts near and below -1, and very large ones, give a value or an infinity** where
  AstroPy may raise. At -1, where the universe is infinitely large, a division by zero is an
  infinity here and Python's `ZeroDivisionError` there. Where the density is too large for an
  `f64`, as with `wz` above 0 at a large redshift, the inverse of the expansion rate is 0 here and
  a `TypeError` there. Below -1 the age of a flat model may be NaN, where AstroPy gives the real
  part of a complex number. None of these is a redshift that can be observed.
- **Without neutrinos, `m_nu` is an empty array**, where AstroPy gives None: a model with `Tcmb0` 0.
- **A per-species `m_nu` is named**, `m_nu=masses * u.eV`, as the overload that takes one mass
  for every species keeps the place after `Neff`.

## Accuracy

`crates/driver/tests/build/cosmology.rs` checks the module against values AstroPy 8.0.3 and
SciPy 1.18.1 recorded
([the fixtures' README](../../crates/driver/tests/fixtures/cosmology/README.md)):
every attribute and method above for the eight built-in sets and thirteen models covering each
class, with no radiation, massless, massive and no neutrinos, and open, closed and flat
geometry, at seven redshifts from 0 to 1100: 4,893 values. About 95% match to the bit. The rest
differ by at most 6e-14 relatively, where AstroPy's NumPy functions such as `sinh` round
differently from Baryon's [correctly rounded functions](array-functions.md#correct-rounding), or
where a closed form subtracts two close values of `hyp2f1` or `ellipkinc`.

Outside the tests, 6,000 random models, of every class and with redshifts from -2 to 1e300, were
compared with AstroPy 8.0.3 as well. The densities, expansion rates and temperatures have its
bits, and `Otot` is exactly 1 for a flat model in both; distances, times and volumes agree within
6e-12, except very near redshift 0 in a flat model without radiation. Its closed form subtracts two
nearly equal numbers there, in AstroPy as here, so at `z = 1e-6` both are good to about nine
digits, and at `z = 1e-15` a distance is rounding error in both and may be 0.

A curved model's `comoving_volume` is checked against a 50-digit reference instead,
`4π d_H³ ∫₀ˣ t² / √(1 + Ωk t²) dt` with `x = d_M / d_H`, computed with mpmath from the
recorded curvature and distances (`volumes.py` in the fixtures). AstroPy's closed form,
`term1 (x √(1 + Ωk x²) − asinh(√Ωk x) / √Ωk)`, subtracts two nearly equal numbers when
`Ωk x²` is small, and loses digits: measured against mpmath, its volume is off by 1.4e-3 at
`z = 1e-6`, 1.3e-7 at `z = 1e-4` and 2.1e-11 at `z = 0.01` for an open model with
`Ωk = 0.1`, and by 1.6e-10 at `z = 0.1` for a model that only radiation curves,
`Ωk = -5e-5`. Baryon sums the integral's binomial series wherever `|Ωk x²| < 0.5`, and uses
AstroPy's closed form beyond, where it does not cancel: every curved volume recorded is within
6.4e-14 of the reference, the rounding of the distances it is made from, and the open model is
within 1.2e-15 down to `z = 1e-6`. A closed model without radiation keeps one error at very
small `z`, from its comoving distance: AstroPy's elliptic-integral form for it, which Baryon
follows to the bit, is off by 1.0e-9 at `z = 1e-6` and 2.6e-12 at `z = 1e-4`.

`z_at_value` gives AstroPy's redshifts to the bit, checked for seven searches. On macOS, whose
maths library rounds some results differently, the same values hold within 1e-13.

## Cost

Measured with `baryon build --release` on a 2.3 GHz Xeon. A distance or time at one redshift
is one integral of up to a few hundred evaluations of `1 / E(z)`: `age(z)` takes about 34 µs,
against AstroPy's 142 µs, and `distances(z)` about 3.5 µs at low redshift. For an array of
1,000,000 redshifts, `luminosity_distance` and `distmod` together take 4.3 s on one core and
1.1 s on 4 cores, against AstroPy's 13.5 s for the same arrays. A model holds its parameters and
a list per neutrino species; making one costs a few microseconds. `z_at_value("age", ...)`
under `Planck18()` takes about 0.75 ms against AstroPy's 4.6 ms.

`efunc`, `inv_efunc`, `H`, `critical_density`, `Om`, `Ob` and `Odm` of an array take each step of
the calculation for 1,024 redshifts together: `Planck18().H(z)` of 1,000 redshifts takes 19 µs, and
of a million 24 ms on one core and 9 on four, where AstroPy takes 33 µs and 18 ms on one. Most of it
is the two powers for each massive kind of neutrino, which Baryon rounds correctly.
