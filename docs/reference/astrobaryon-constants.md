# AstroPy's constants: `astrobaryon.constants`

`astrobaryon.constants` is AstroPy's set of physical and astronomical constants: every constant
`astropy.constants` gives, with AstroPy's names and values, as a quantity of
[Units of measure](units.md) in the unit AstroPy keeps it in (roadmap 4.2.3.1).
[What works and what is coming](status.md#fundamental-astronomy) lists what is in and what is not.

```python
from astrobaryon import constants as const
from astrobaryon import units as u


def main():
    print(const.G)                                      # 6.6743e-11 m3 / (kg s2)
    print(const.c.to(u.km / u.s))                       # 299792.458 km / s
    print(const.M_sun.to(u.g))                          # 1.988409870698051e+33 g
    print((2.0 * const.G * const.M_sun / const.c ** 2).to(u.km))   # 2.95325007610025 km
    print((const.au / const.c).to(u.min))               # 8.316746397269274 min
    print(const.alpha)                                  # 0.0072973525643
```

Every line prints what AstroPy 8.0.2 prints. A constant may also be taken by name,
`from astrobaryon.constants import G, M_sun`. The worked example
[`sun_by_numbers.byn`](../examples/sun_by_numbers.byn) finds the Sun's surface gravity, escape
speed, Schwarzschild radius, solar constant and temperature from them.

## What it holds

The 37 constants AstroPy 8.0.2 gives by default: CODATA 2022 for the physical constants and
IAU 2015 for the astronomical ones, with the astronomical unit from IAU 2012.

| Name | What it is | Value and unit | Source |
| --- | --- | --- | --- |
| `G` | Gravitational constant | `6.6743e-11` `m3 / (kg s2)` | CODATA 2022 |
| `GM_earth` | Nominal Earth mass parameter | `398600400000000.0` `m3 / s2` | IAU 2015 Resolution B 3 |
| `GM_jup` | Nominal Jupiter mass parameter | `1.2668653e+17` `m3 / s2` | IAU 2015 Resolution B 3 |
| `GM_sun` | Nominal solar mass parameter | `1.3271244e+20` `m3 / s2` | IAU 2015 Resolution B 3 |
| `L_bol0` | Luminosity for absolute bolometric magnitude 0 | `3.0128e+28` `W` | IAU 2015 Resolution B 2 |
| `L_sun` | Nominal solar luminosity | `3.828e+26` `W` | IAU 2015 Resolution B 3 |
| `M_earth` | Earth mass | `5.972167867791379e+24` `kg` | IAU 2015 Resolution B 3 + CODATA 2022 |
| `M_jup` | Jupiter mass | `1.8981245973360505e+27` `kg` | IAU 2015 Resolution B 3 + CODATA 2022 |
| `M_sun` | Solar mass | `1.988409870698051e+30` `kg` | IAU 2015 Resolution B 3 + CODATA 2022 |
| `N_A` | Avogadro's number | `6.02214076e+23` `1 / mol` | CODATA 2022 |
| `R` | Gas constant | `8.31446261815324` `J / (K mol)` | CODATA 2022 |
| `R_earth` | Nominal Earth equatorial radius | `6378100.0` `m` | IAU 2015 Resolution B 3 |
| `R_jup` | Nominal Jupiter equatorial radius | `71492000.0` `m` | IAU 2015 Resolution B 3 |
| `R_sun` | Nominal solar radius | `695700000.0` `m` | IAU 2015 Resolution B 3 |
| `Ryd` | Rydberg constant | `10973731.568157` `1 / m` | CODATA 2022 |
| `a0` | Bohr radius | `5.29177210544e-11` `m` | CODATA 2022 |
| `alpha` | Fine-structure constant | `0.0072973525643` none | CODATA 2022 |
| `atm` | Standard atmosphere | `101325.0` `Pa` | CODATA 2022 |
| `au` | Astronomical Unit | `149597870700.0` `m` | IAU 2012 Resolution B2 |
| `b_wien` | Wien wavelength displacement law constant | `0.0028977719551851727` `K m` | CODATA 2022 |
| `c` | Speed of light in vacuum | `299792458.0` `m / s` | CODATA 2022 |
| `e` | Electron charge | `1.602176634e-19` `C` | CODATA 2022 |
| `eps0` | Vacuum electric permittivity | `8.8541878188e-12` `F / m` | CODATA 2022 |
| `g0` | Standard acceleration of gravity | `9.80665` `m / s2` | CODATA 2022 |
| `h` | Planck constant | `6.62607015e-34` `J s` | CODATA 2022 |
| `hbar` | Reduced Planck constant | `1.0545718176461565e-34` `J s` | CODATA 2022 |
| `k_B` | Boltzmann constant | `1.380649e-23` `J / K` | CODATA 2022 |
| `kpc` | Kiloparsec | `3.0856775814913675e+19` `m` | Derived from au + IAU 2015 Resolution B 2 note [4] |
| `m_e` | Electron mass | `9.1093837139e-31` `kg` | CODATA 2022 |
| `m_n` | Neutron mass | `1.67492750056e-27` `kg` | CODATA 2022 |
| `m_p` | Proton mass | `1.67262192595e-27` `kg` | CODATA 2022 |
| `mu0` | Vacuum magnetic permeability | `1.25663706127e-06` `N / A2` | CODATA 2022 |
| `muB` | Bohr magneton | `9.2740100657e-24` `J / T` | CODATA 2022 |
| `pc` | Parsec | `3.085677581491367e+16` `m` | Derived from au + IAU 2015 Resolution B 2 note [4] |
| `sigma_T` | Thomson scattering cross-section | `6.6524587051e-29` `m2` | CODATA 2022 |
| `sigma_sb` | Stefan-Boltzmann constant | `5.6703744191844314e-08` `W / (m2 K4)` | CODATA 2022 |
| `u` | Atomic mass | `1.66053906892e-27` `kg` | CODATA 2022 |

A constant is a quantity like any other: `const.G * const.M_sun` is a quantity in
`m3 / s2`, `const.c.value` is the number `299792458.0`, `const.c.unit` is `m / s`, and a
parameter that names another unit of its kind converts it. The fine-structure constant `alpha`
has no unit, so it is a plain `f64`.

Each value is AstroPy's own `f64`, written in the module with the digits Python prints for it,
so it is AstroPy's to the last bit; where AstroPy works a constant out from others, as `hbar`
from `h`, the module holds AstroPy's result. A conversion's factor comes from
[AstroPy's units](astrobaryon-units.md), so `const.G.to(u.cm ** 3 / (u.g * u.s ** 2))` is
AstroPy's to the last bit too.

The module is one generated file, `crates/driver/library/astrobaryon.constants.byn`, written
from AstroPy by
[`record.py`](../../crates/driver/tests/fixtures/astrobaryon_constants/record.py). The test
`crates/driver/tests/build/astrobaryon_constants.rs` checks every constant, its value and unit,
the same quantity in CGS units, 17 quantities worked out from several constants, and a
function given constants in other units, 124 lines in all, against what AstroPy prints, to the
last bit.

## Cost

A constant costs nothing when the program runs: the compiler computes it, and the compiled
program holds one `f64` for it ([Constants with units](units.md#constants-with-units)).

Plain numbers without units, with the names of `scipy.constants`, are the module
[`constants`](constants.md).

## For AstroPy users

| AstroPy | Baryon |
| --- | --- |
| `from astropy import constants as const` | `from astrobaryon import constants as const` |
| `const.G`, `const.c.to(u.km / u.s)`, `const.c.value`, `const.c.unit` | The same |
| `print(const.G)`, the constant's name, value, uncertainty, unit and reference on five lines | One line, as AstroPy prints `u.Quantity(const.G)`: `6.6743e-11 m3 / (kg s2)`; the table above gives each name and source |
| `const.G.uncertainty`, `const.G.name`, `const.G.reference` | Not yet: a constant is a quantity, with no fields of its own |
| `const.e.si`, `const.e.esu`, `const.e.gauss` | `const.e`, in coulombs; the CGS charges are not yet in the module |
| `const.G.cgs`, `const.G.si` | The same |
| `const.alpha` | The same, a plain number |
| `astropy.constants.codata2018`, `iau2012` and the other versions, and the `astropy.physical_constants` setting | Not yet: the module holds AstroPy 8.0.2's defaults only |
