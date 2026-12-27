# The names of AstroPy's units

Every name of [`astrobaryon.units`](astrobaryon-units.md), 4330 in all, is on this page: as
itself, or as a prefix written before a name that takes one. `u.pc` is in a row below, and so is
`u.Mpc`, since `pc` takes symbols and `M` is one.

Beside a name in parentheses are the prefixes it takes:

- **symbols**: `k`, `M`, `m` and the other symbols of the first table, as in `u.kpc`.
- **words**: `kilo`, `mega`, `milli` and the other words, as in `u.kiloparsec`.
- **binary symbols** and **binary words**: `Ki` or `kibi` and the rest of the second table, as in
  `u.KiB`.
- A name with none takes none: there is no `u.ksolMass`. "Symbols but `c`" means that the one name
  is something else or missing, as `cm`, a unit with a row of its own.

A quantity prints with the first name of its row, with the prefix's symbol where it has one. The
right column is what the unit is in AstroPy's irreducible units, shown to six digits; conversions
use every digit.

This page is written by
[`page.py`](../../crates/driver/tests/fixtures/astrobaryon_units/page.py) from the module and
AstroPy 8.0.3, for the 113 units that are not another one with a prefix, and the magnitudes
that have a name with their reference.

## Prefixes

| Symbols | Words | Factor |
| --- | --- | --- |
| `Q` | `quetta` | 1e+30 |
| `R` | `ronna` | 1e+27 |
| `Y` | `yotta` | 1e+24 |
| `Z` | `zetta` | 1e+21 |
| `E` | `exa` | 1e+18 |
| `P` | `peta` | 1e+15 |
| `T` | `tera` | 1e+12 |
| `G` | `giga` | 1e+09 |
| `M` | `mega` | 1e+06 |
| `k` | `kilo` | 1000 |
| `h` | `hecto` | 100 |
| `da` | `deka`, `deca` | 10 |
| `d` | `deci` | 0.1 |
| `c` | `centi` | 0.01 |
| `m` | `milli` | 0.001 |
| `u`, `μ` | `micro` | 1e-06 |
| `n` | `nano` | 1e-09 |
| `p` | `pico` | 1e-12 |
| `f` | `femto` | 1e-15 |
| `a` | `atto` | 1e-18 |
| `z` | `zepto` | 1e-21 |
| `y` | `yocto` | 1e-24 |
| `r` | `ronto` | 1e-27 |
| `q` | `quecto` | 1e-30 |
| `Ki` | `kibi` | 2^10 |
| `Mi` | `mebi` | 2^20 |
| `Gi` | `gibi` | 2^30 |
| `Ti` | `tebi` | 2^40 |
| `Pi` | `pebi` | 2^50 |
| `Ei` | `exbi` | 2^60 |
| `Zi` | `zebi` | 2^70 |
| `Yi` | `yobi` | 2^80 |

## Angle

| Names | In irreducible units |
| --- | --- |
| `rad` (symbols), `radian` (words) | irreducible |
| `cycle`, `cy` | `6.28319 rad` |
| `deg` (symbols), `degree` (words) | `0.0174533 rad` |
| `hourangle` | `0.261799 rad` |
| `arcmin` (symbols), `arcminute` (words) | `0.000290888 rad` |
| `arcsec` (symbols), `arcsecond` (words) | `4.84814e-06 rad` |
| `mas` | `4.84814e-09 rad` |
| `uas`, `μas` | `4.84814e-12 rad` |

## Area

| Names | In irreducible units |
| --- | --- |
| `barn` (symbols; words) | `1e-28 m2` |
| `ha`, `hectare` | `10000 m2` |

## Data

| Names | In irreducible units |
| --- | --- |
| `bit` (symbols; words; binary symbols; binary words), `b` (symbols; binary symbols) | irreducible |
| `byte` (symbols but `d`; words; binary symbols; binary words), `B` (symbols but `d`; binary symbols) | `8 bit` |

## Dimensionless

| Names | In irreducible units |
| --- | --- |
| `dimensionless_unscaled`, `one` | irreducible |
| `percent`, `pct` | `0.01` |

## Dose of ionizing radiation

| Names | In irreducible units |
| --- | --- |
| `Gy` (symbols), `gray` (words) | `m2 / s2` |
| `Sv` (symbols), `sievert` (words) | `m2 / s2` |

## Energy

| Names | In irreducible units |
| --- | --- |
| `foe`, `Bethe`, `bethe` | `1e+44 m2 kg / s2` |
| `erg` (symbols) | `1e-07 m2 kg / s2` |
| `eV` (symbols), `electronvolt` (words) | `1.60218e-19 m2 kg / s2` |
| `Ry` (symbols), `rydberg` (words) | `2.17987e-18 m2 kg / s2` |
| `J` (symbols), `Joule` (words), `joule` (words) | `m2 kg / s2` |

## Force

| Names | In irreducible units |
| --- | --- |
| `dyn` (symbols), `dyne` (words) | `1e-05 kg m / s2` |
| `N` (symbols), `Newton` (words), `newton` (words) | `kg m / s2` |

## Frequency

| Names | In irreducible units |
| --- | --- |
| `Hz` (symbols), `Hertz` (words), `hertz` (words) | `1 / s` |
| `Bq` (symbols), `becquerel` (words) | `1 / s` |
| `Ci` (symbols), `curie` (words) | `3.7e+10 / s` |

## Length

| Names | In irreducible units |
| --- | --- |
| `m` (symbols but `c`), `meter` (words but `centi`) | irreducible |
| `AU` (symbols), `au` (symbols), `astronomical_unit` (words) | `1.49598e+11 m` |
| `pc` (symbols), `parsec` (words) | `3.08568e+16 m` |
| `solRad`, `R_sun`, `Rsun` | `6.957e+08 m` |
| `jupiterRad`, `R_jup`, `Rjup`, `R_jupiter`, `Rjupiter` | `7.1492e+07 m` |
| `earthRad`, `R_earth`, `Rearth` | `6.3781e+06 m` |
| `lyr` (symbols), `lightyear` (words) | `9.46073e+15 m` |
| `lsec`, `lightsecond` | `2.99792e+08 m` |
| `cm`, `centimeter` | `0.01 m` |
| `micron` | `1e-06 m` |
| `Angstrom` (`m`; `milli`), `AA` (`m`; `milli`), `angstrom` (`m`; `milli`), `Å` (`m`; `milli`) | `1e-10 m` |

## Magnetic flux

| Names | In irreducible units |
| --- | --- |
| `Mx`, `Maxwell`, `maxwell` | `1e-08 m2 kg / (A s2)` |
| `Wb` (symbols), `Weber` (words), `weber` (words) | `m2 kg / (A s2)` |

## Magnetic flux density

| Names | In irreducible units |
| --- | --- |
| `G` (symbols), `Gauss` (words), `gauss` (words) | `0.0001 kg / (A s2)` |
| `T` (symbols), `Tesla` (words), `tesla` (words) | `kg / (A s2)` |

## Mass

| Names | In irreducible units |
| --- | --- |
| `kg`, `kilogram` | irreducible |
| `solMass`, `M_sun`, `Msun` | `1.98841e+30 kg` |
| `jupiterMass`, `M_jup`, `Mjup`, `M_jupiter`, `Mjupiter` | `1.89812e+27 kg` |
| `earthMass`, `M_earth`, `Mearth` | `5.97217e+24 kg` |
| `g` (symbols but `k`), `gram` (words but `kilo`) | `0.001 kg` |
| `M_p` | `1.67262e-27 kg` |
| `M_e` | `9.10938e-31 kg` |
| `u` (symbols but `da`, `a`), `Da` (words), `Dalton` (words) | `1.66054e-27 kg` |
| `t`, `tonne` | `1000 kg` |

## Power

| Names | In irreducible units |
| --- | --- |
| `solLum`, `L_sun`, `Lsun` | `3.828e+26 m2 kg / s3` |
| `Bol`, `L_bol` | `3.0128e+28 m2 kg / s3` |
| `W` (symbols), `Watt` (words), `watt` (words) | `m2 kg / s3` |

## Pressure

| Names | In irreducible units |
| --- | --- |
| `Ba` (symbols), `Barye` (words), `barye` (words) | `0.1 kg / (m s2)` |
| `bar` (`m`) | `100000 kg / (m s2)` |
| `Torr` (`m`), `torr` (`milli`) | `133.322 kg / (m s2)` |
| `Pa` (symbols), `Pascal` (words), `pascal` (words) | `kg / (m s2)` |

## Solid angle

| Names | In irreducible units |
| --- | --- |
| `sr` (symbols), `steradian` (words) | `rad2` |
| `spat`, `sp` | `12.5664 rad2` |

## Spectral flux density

| Names | In irreducible units |
| --- | --- |
| `Jy` (symbols), `Jansky` (words), `jansky` (words) | `1e-26 kg / s2` |
| `AB`, `ABflux` | `3.63078e-23 kg / s2` |

## Temperature

| Names | In irreducible units |
| --- | --- |
| `K` (symbols), `Kelvin` (words) | irreducible |
| `deg_C`, `Celsius` | irreducible |

## Time

| Names | In irreducible units |
| --- | --- |
| `s` (symbols but `a`), `second` (words) | irreducible |
| `min` (symbols), `minute` (words) | `60 s` |
| `h` (symbols but `p`), `hour` (words), `hr` (words) | `3600 s` |
| `d` (symbols but `c`, `y`), `day` (words) | `86400 s` |
| `sday` | `86164.1 s` |
| `wk`, `week` | `604800 s` |
| `fortnight` | `1.2096e+06 s` |
| `a` (symbols but `P`, `h`), `annum` (words) | `3.15576e+07 s` |
| `yr` (symbols), `year` (words) | `3.15576e+07 s` |

## Counts, detectors and the rest

| Names | In irreducible units |
| --- | --- |
| `ph` (symbols), `photon` (symbols; words) | irreducible |
| `ct` (symbols but `p`), `count` (symbols but `p`; words) | irreducible |
| `adu` (symbols) | irreducible |
| `DN`, `dn` | irreducible |
| `Sun` | irreducible |
| `chan` (symbols) | irreducible |
| `bin` (symbols) | irreducible |
| `beam` (symbols) | irreducible |
| `electron` | irreducible |
| `pix` (symbols), `pixel` (symbols; words) | irreducible |
| `vox` (symbols), `voxel` (symbols; words) | irreducible |
| `mgy` (`n`), `maggy` (`nano`) | irreducible |
| `dex` | irreducible |
| `dB`, `decibel` | `0.1 dex` |
| `mag` (symbols) | `-0.4 dex` |
| `cd` (symbols), `candela` (words) | irreducible |
| `mol` (symbols), `mole` (words) | irreducible |
| `A` (symbols), `ampere` (words), `amp` (words) | irreducible |
| `R` (symbols), `Rayleigh` (words), `rayleigh` (words) | `7.95775e+08 ph / (s m2 rad2)` |
| `C` (symbols), `coulomb` (words) | `A s` |
| `Gal` (symbols), `gal` (words) | `0.01 m / s2` |
| `P` (symbols), `poise` (words) | `0.1 kg / (m s)` |
| `St` (symbols), `stokes` (words) | `0.0001 m2 / s` |
| `k` (symbols), `Kayser` (words), `kayser` (words) | `100 / m` |
| `D` (symbols), `Debye` (words), `debye` (words) | `3.33333e-30 A m s` |
| `Fr`, `Franklin`, `statcoulomb`, `statC`, `esu` | `3.16228e-05 m(3/2) kg(1/2) / s` |
| `statA`, `statampere` | `3.16228e-05 m(3/2) kg(1/2) / s2` |
| `Bi`, `Biot`, `abA`, `abampere` | `0.00316228 kg(1/2) m(1/2) / s` |
| `abC`, `abcoulomb` | `0.00316228 kg(1/2) m(1/2)` |
| `Oe` (symbols), `Oersted` (words), `oersted` (words) | `79.5775 A / m` |
| `bol`, `f_bol` | `2.51802e-08 kg / s3` |
| `ST`, `STflux` | `0.0363078 kg / (m s3)` |
| `l` (symbols), `L` (symbols), `liter` (words) | `0.001 m3` |
| `kat` (symbols), `katal` (words) | `mol / s` |
| `V` (symbols), `Volt` (words), `volt` (words) | `m2 kg / (A s3)` |
| `Ohm` (symbols; words), `ohm` (symbols), `Ω` (symbols) | `m2 kg / (A2 s3)` |
| `S` (symbols), `Siemens` (words), `siemens` (words) | `s3 A2 / (kg m2)` |
| `F` (symbols), `Farad` (words), `farad` (words) | `s4 A2 / (kg m2)` |
| `H` (symbols), `Henry` (words), `henry` (words) | `m2 kg / (A2 s2)` |
| `lm` (symbols), `lumen` (words) | `rad2 cd` |
| `lx` (symbols), `lux` (words) | `rad2 cd / m2` |

## Magnitudes with their reference

| Name | Unit | Its reference |
| --- | --- | --- |
| `STmag` | `mag(ST)` | `0.0363078 kg / (m s3)` |
| `ABmag` | `mag(AB)` | `3.63078e-23 kg / s2` |
| `M_bol` | `mag(Bol)` | `3.0128e+28 m2 kg / s3` |
| `m_bol` | `mag(bol)` | `2.51802e-08 kg / s3` |
| `MagUnit` | `mag`, as `u.MagUnit(u.Jy)` | none until it is given one |
| `DexUnit` | `dex`, as `u.DexUnit(u.Jy)` | none until it is given one |
| `DecibelUnit` | `dB`, as `u.DecibelUnit(u.Jy)` | none until it is given one |
| `LogUnit` | `dex`, as `u.LogUnit(u.Jy)` | none until it is given one |
