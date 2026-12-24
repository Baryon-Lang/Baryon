# Physical constants and units: `constants`

The module `constants` holds the numbers of `scipy.constants` by their names there: the constants
of physics as CODATA recommended them in 2022, the prefixes, and the size of everyday units in SI
units. Each is a plain `f64`, so `scipy.constants.h` is written `constants.h`, or `h` after
`from constants import h`. For values that carry their units, which the compiler then checks, use
[`astrobaryon.constants`](astrobaryon-constants.md).

```python
from constants import N_A, c, e, epsilon_0, h, k, sigma
from math import expm1, pi


def radiance(wavelength: f64, temperature: f64) -> f64:
    """Planck's law: W / (m³ sr) at a wavelength in metres."""
    return 2.0 * h * c**2 / wavelength**5 / expm1(h * c / (wavelength * k * temperature))


def main():
    print(f"{radiance(500e-9, 5772.0):.6e}")
    print(f"{sigma * 5772.0**4:.6e}")
    # Two protons a femtometre apart, in millions of electron volts.
    print(f"{e**2 / (4.0 * pi * epsilon_0 * 1e-15) / e / 1e6:.6f}")
    # Water molecules in a gram.
    print(f"{N_A / 18.015:.6e}")
```

prints

```text
2.623854e+13
6.293859e+07
1.439965
3.342848e+22
```

- A unit is a number to multiply by: `3.0 * eV` is three electron volts in joules, and
  `energy / eV` turns joules back into electron volts.
- The numbers know nothing of units, so adding a mass to a length compiles. Quantities whose units
  the compiler checks are in [`units`](units.md).
- The compiler puts each number into the program where it is used, so an unused one costs nothing.
- A program's own `constants.byn`, or its folder `constants`, wins: `import constants` reads that, as
  before this module existed, and `baryon check` notes that the library has one too. To use the
  library's, give the program's another name.

Differences from SciPy: `kibi` and the other powers of 1024 are `f64` too; and there is no
`physical_constants` with `value`, `unit`, `precision` and `find`, and no `convert_temperature`,
`lambda2nu` or `nu2lambda`. A frequency is `c / wavelength`, and a temperature in kelvins
`celsius + zero_Celsius`.

## Mathematics

| Name | Value | What it is |
| --- | --- | --- |
| `pi` | 3.141592653589793 | π |
| `golden`, `golden_ratio` | 1.618033988749895 | The golden ratio |

## Physics

The values CODATA recommended in 2022, in SI units.

| Name | Value | What it is |
| --- | --- | --- |
| `c`, `speed_of_light` | 299792458.0 m/s | Speed of light in vacuum |
| `mu_0` | 1.25663706127e-06 N/A² | Magnetic constant µ₀ |
| `epsilon_0` | 8.8541878188e-12 F/m | Electric constant ε₀ |
| `h`, `Planck` | 6.62607015e-34 J s | Planck constant |
| `hbar` | 1.0545718176461565e-34 J s | h / 2π |
| `G`, `gravitational_constant` | 6.6743e-11 m³/(kg s²) | Newton's constant of gravitation |
| `g` | 9.80665 m/s² | Standard acceleration of gravity |
| `e`, `elementary_charge` | 1.602176634e-19 C | Elementary charge |
| `R`, `gas_constant` | 8.31446261815324 J/(mol K) | Molar gas constant |
| `alpha`, `fine_structure` | 0.0072973525643 | Fine-structure constant |
| `N_A`, `Avogadro` | 6.02214076e+23 1/mol | Avogadro constant |
| `k`, `Boltzmann` | 1.380649e-23 J/K | Boltzmann constant |
| `sigma`, `Stefan_Boltzmann` | 5.6703744191844314e-08 W/(m² K⁴) | Stefan-Boltzmann constant σ |
| `Wien` | 0.0028977719551851727 m K | Wien wavelength displacement constant |
| `Rydberg` | 10973731.568157 1/m | Rydberg constant |
| `m_e`, `electron_mass` | 9.1093837139e-31 kg | Electron mass |
| `m_p`, `proton_mass` | 1.67262192595e-27 kg | Proton mass |
| `m_n`, `neutron_mass` | 1.67492750056e-27 kg | Neutron mass |
| `m_u`, `u`, `atomic_mass` | 1.66053906892e-27 kg | Atomic mass constant |

## Prefixes

| Name | Value |
| --- | --- |
| `quetta` | 1e+30 |
| `ronna` | 1e+27 |
| `yotta` | 1e+24 |
| `zetta` | 1e+21 |
| `exa` | 1e+18 |
| `peta` | 1000000000000000.0 |
| `tera` | 1000000000000.0 |
| `giga` | 1000000000.0 |
| `mega` | 1000000.0 |
| `kilo` | 1000.0 |
| `hecto` | 100.0 |
| `deka` | 10.0 |
| `deci` | 0.1 |
| `centi` | 0.01 |
| `milli` | 0.001 |
| `micro` | 1e-06 |
| `nano` | 1e-09 |
| `pico` | 1e-12 |
| `femto` | 1e-15 |
| `atto` | 1e-18 |
| `zepto` | 1e-21 |
| `yocto` | 1e-24 |
| `ronto` | 1e-27 |
| `quecto` | 1e-30 |
| `kibi` | 1024.0 |
| `mebi` | 1048576.0 |
| `gibi` | 1073741824.0 |
| `tebi` | 1099511627776.0 |
| `pebi` | 1125899906842624.0 |
| `exbi` | 1.152921504606847e+18 |
| `zebi` | 1.1805916207174113e+21 |
| `yobi` | 1.2089258196146292e+24 |

## Mass

In kilograms.

| Name | Value |
| --- | --- |
| `gram` | 0.001 |
| `metric_ton` | 1000.0 |
| `grain` | 6.479891e-05 |
| `lb`, `pound` | 0.45359236999999997 |
| `blob`, `slinch` | 175.12683524647636 |
| `slug` | 14.593902937206364 |
| `oz`, `ounce` | 0.028349523124999998 |
| `stone` | 6.3502931799999995 |
| `long_ton` | 1016.0469088 |
| `short_ton` | 907.1847399999999 |
| `troy_ounce` | 0.031103476799999998 |
| `troy_pound` | 0.37324172159999996 |
| `carat` | 0.0002 |

## Angle

In radians.

| Name | Value |
| --- | --- |
| `degree` | 0.017453292519943295 |
| `arcmin`, `arcminute` | 0.0002908882086657216 |
| `arcsec`, `arcsecond` | 4.84813681109536e-06 |

## Time

In seconds.

| Name | Value | What it is |
| --- | --- | --- |
| `minute` | 60.0 | |
| `hour` | 3600.0 | |
| `day` | 86400.0 | |
| `week` | 604800.0 | |
| `year` | 31536000.0 | 365 days |
| `Julian_year` | 31557600.0 | 365.25 days |

## Length

In metres.

| Name | Value |
| --- | --- |
| `inch` | 0.0254 |
| `foot` | 0.30479999999999996 |
| `yard` | 0.9143999999999999 |
| `mile` | 1609.3439999999998 |
| `mil` | 2.5399999999999997e-05 |
| `pt`, `point` | 0.00035277777777777776 |
| `survey_foot` | 0.3048006096012192 |
| `survey_mile` | 1609.3472186944373 |
| `nautical_mile` | 1852.0 |
| `fermi` | 1e-15 |
| `angstrom` | 1e-10 |
| `micron` | 1e-06 |
| `au`, `astronomical_unit` | 149597870700.0 |
| `light_year` | 9460730472580800.0 |
| `parsec` | 3.085677581491367e+16 |

## Pressure

In pascals.

| Name | Value |
| --- | --- |
| `atm`, `atmosphere` | 101325.0 |
| `bar` | 100000.0 |
| `torr`, `mmHg` | 133.32236842105263 |
| `psi` | 6894.757293168361 |

## Area

In square metres.

| Name | Value |
| --- | --- |
| `hectare` | 10000.0 |
| `acre` | 4046.8564223999992 |

## Volume

In cubic metres.

| Name | Value |
| --- | --- |
| `liter`, `litre` | 0.001 |
| `gallon`, `gallon_US` | 0.0037854117839999997 |
| `gallon_imp` | 0.00454609 |
| `fluid_ounce`, `fluid_ounce_US` | 2.9573529562499998e-05 |
| `fluid_ounce_imp` | 2.84130625e-05 |
| `bbl`, `barrel` | 0.15898729492799998 |

## Speed

In metres per second.

| Name | Value | What it is |
| --- | --- | --- |
| `kmh` | 0.2777777777777778 | |
| `mph` | 0.44703999999999994 | |
| `mach`, `speed_of_sound` | 340.5 | At 15 °C and 1 atm |
| `knot` | 0.5144444444444445 | |

## Temperature

In kelvins.

| Name | Value | What it is |
| --- | --- | --- |
| `zero_Celsius` | 273.15 | 0 °C |
| `degree_Fahrenheit` | 0.5555555555555556 | One degree, for differences |

## Energy

In joules.

| Name | Value |
| --- | --- |
| `eV`, `electron_volt` | 1.602176634e-19 |
| `calorie`, `calorie_th` | 4.184 |
| `calorie_IT` | 4.1868 |
| `erg` | 1e-07 |
| `Btu`, `Btu_IT` | 1055.05585262 |
| `Btu_th` | 1054.3502644888888 |
| `ton_TNT` | 4184000000.0 |

## Power

In watts.

| Name | Value |
| --- | --- |
| `hp`, `horsepower` | 745.6998715822701 |

## Force

In newtons.

| Name | Value |
| --- | --- |
| `dyn`, `dyne` | 1e-05 |
| `lbf`, `pound_force` | 4.4482216152605 |
| `kgf`, `kilogram_force` | 9.80665 |

The module, this page and its test are written by
[`record.py`](../../crates/driver/tests/fixtures/constants/record.py) from SciPy 1.18.1.
