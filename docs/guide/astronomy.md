# Astronomy with AstroBaryon

AstroBaryon is Baryon's version of AstroPy: the same names, the same arguments and AstroPy's
numbers, in a program that compiles. This page works through three everyday jobs: planning a
night's observation, writing times down in the scales a reduction needs, and turning a redshift
into distances and sizes. Each Baryon program builds and runs in CI exactly as shown, and each
sits beside the AstroPy program that prints the same numbers, run with AstroPy 8.0.3. It
assumes you have read [Arrays and numbers](arrays-and-numbers.md) and the plotting part of
[Data, files and plots](data-files-and-plots.md).

The modules are `astrobaryon.units`, `astrobaryon.time`, `astrobaryon.coordinates` and
`astrobaryon.cosmology`. Their reference pages,
[AstroPy's units](../reference/astrobaryon-units.md),
[Times and intervals](../reference/astrobaryon-time.md),
[Positions on the sky](../reference/sky-coordinates.md) and
[Cosmology](../reference/astrobaryon-cosmology.md), list every name and each difference from
AstroPy.

## 1. Plan a night's observation

Is M33, the Triangulum Galaxy, worth staying up for from Bear Mountain, New York, on the night
of 2012 July 12? The program finds the galaxy by name, asks where it stands at 11 pm, then
follows it, the Sun and the Moon through the day in steps of six minutes and draws the three.
The night here is astronomical darkness: the Sun more than 18 degrees below the horizon.

AstroPy looks a name up on the internet. AstroBaryon works offline: it reads a catalog file on
your disk, any table with a name and two coordinates, and you say which columns hold them
([Star catalogs](../reference/catalogs.md)). This one holds a single galaxy:

File `galaxies.csv`:

```text
name,ra,dec
M33,01 33 50.9,+30 39 36
```

File `night/main.byn`:

```python
"""When to observe M33 from Bear Mountain, New York, on the night of 2012 July 12."""

import byplot as plt
from astrobaryon import units as u
from astrobaryon.coordinates import AltAz, Catalog, Catalogs, EarthLocation, NameResolveError
from astrobaryon.coordinates import SkyCoord, get_body, get_sun
from astrobaryon.time import Time, TimeDelta
from astrobaryon.utils.iers import IERS_A, IERSRangeError


def main() -> Raises[None, NameResolveError | OSError | ValueError | IERSRangeError]:
    catalogs = Catalogs()
    catalogs.add(Catalog("galaxies.csv", names=["name"], ra="ra", dec="dec", ra_unit="hourangle"))
    m33 = SkyCoord.from_name("M33", catalogs)
    bear_mountain = EarthLocation.from_geodetic(-74.0 * u.deg, 41.3 * u.deg, 390.0 * u.m)
    table = IERS_A.open()
    utc_offset = TimeDelta(-4.0 * u.hour)  # Eastern Daylight Time
    eleven = Time("2012-07-12 23:00:00") - utc_offset
    m33_then = m33.transform_to(AltAz(obstime=eleven, location=bear_mountain, table=table))
    print(f"M33 at 11 pm: altitude {m33_then.alt.degree:.2f} deg")
    print(f"              azimuth {m33_then.az.degree:.2f} deg")

    midnight = Time("2012-07-13 00:00:00") - utc_offset
    n = 241
    hours = Array.zeros(n)
    galaxy = Array.zeros(n)
    sun = Array.zeros(n)
    moon = Array.zeros(n)
    dark = Array.zeros(n)
    best = 0
    for i in range(n):
        hours[i] = -12.0 + 0.1 * f64(i)
        when = midnight + TimeDelta(hours[i] * u.hour)
        frame = AltAz(obstime=when, location=bear_mountain, table=table)
        galaxy[i] = m33.transform_to(frame).alt.degree
        sun[i] = get_sun(when).transform_to(frame).alt.degree
        moon[i] = get_body("moon", when, bear_mountain, table).transform_to(frame).alt.degree
        dark[i] = 90.0 if sun[i] < -18.0 else -90.0
        if sun[i] < -18.0 and (sun[best] >= -18.0 or galaxy[i] > galaxy[best]):
            best = i
    print(f"highest in full darkness: {galaxy[best]:.1f} deg,", end=" ")
    print(f"{hours[best]:+.1f} h from midnight")

    ax = plt.axes()
    ax.fill_between(hours, dark, Array.fill(n, -90.0), color="k", alpha=0.15, label="night")
    ax.plot(hours, sun, color="r", label="Sun")
    ax.plot(hours, moon, color="tab:gray", linestyle="--", label="Moon")
    ax.plot(hours, galaxy, label="M33")
    ax.set_xlim(-12.0, 12.0)
    ax.set_ylim(0.0, 90.0)
    ax.set_xlabel("hours from EDT midnight")
    ax.set_ylabel("altitude (deg)")
    ax.legend(loc="upper left")
    ax.savefig("m33.png")
    print("wrote m33.png")
```

```text
$ baryon run night
M33 at 11 pm: altitude 0.13 deg
              azimuth 47.31 deg
highest in full darkness: 46.1 deg, +3.5 h from midnight
wrote m33.png
```

At 11 pm the galaxy is just rising in the north-east. It climbs through the dark hours and is
46 degrees up when the morning twilight starts, three and a half hours after midnight. The
picture, `m33.png`, shows the shaded night with the Moon rising behind M33.

- **`SkyCoord.from_name("M33", catalogs)`** reads the position from `galaxies.csv`, where
  AstroPy's `SkyCoord.from_name("M33")` asks the Sesame service. Pass a list of catalogs, and
  the [settings file](../reference/astrobaryon-settings.md) can name them once for every
  program.
- **`EarthLocation.from_geodetic(lon, lat, height)`** takes longitude first, as AstroPy's
  `from_geodetic` does. `EarthLocation(lat=30.0 * u.deg, lon=-100.0 * u.deg, height=1000.0 *
  u.m)`, with the names, is the same kind of place in whichever order reads best.
- **`table = IERS_A.open()`** reads the Earth orientation table once, and each `AltAz` and
  `get_body` takes it. AstroPy reads its table behind the scenes; passing it makes the cost
  visible, and lets a date past the table's end raise `IERSRangeError` that the program can
  catch.
- **One time at a time.** AstroPy makes the 241 times as one array and transforms them in one
  call. A `Time` can hold many times, but adding an interval to many is not built yet, so the
  program loops over them
  ([Many times at once](../reference/astrobaryon-time.md#many-times-at-once)).

The AstroPy program that prints the same two numbers:

```python
import numpy as np
import astropy.units as u
from astropy.coordinates import AltAz, EarthLocation, SkyCoord, get_body, get_sun
from astropy.time import Time

m33 = SkyCoord.from_name("M33")
# offline: SkyCoord("01 33 50.9", "+30 39 36", unit=(u.hourangle, u.deg))
bear_mountain = EarthLocation(lat=41.3 * u.deg, lon=-74 * u.deg, height=390 * u.m)
utc_offset = -4 * u.hour
eleven = Time("2012-7-12 23:00:00") - utc_offset
m33_then = m33.transform_to(AltAz(obstime=eleven, location=bear_mountain))
print(f"M33 at 11 pm: altitude {m33_then.alt.degree:.2f} deg")

midnight = Time("2012-7-13 00:00:00") - utc_offset
hours = np.linspace(-12, 12, 241)
times = midnight + hours * u.hour
frame = AltAz(obstime=times, location=bear_mountain)
galaxy = m33.transform_to(frame).alt.degree
sun = get_sun(times).transform_to(frame).alt.degree
moon = get_body("moon", times).transform_to(frame).alt.degree
best = np.argmax(np.where(sun < -18, galaxy, -90))
print(f"highest in full darkness: {galaxy[best]:.1f} deg, {hours[best]:+.1f} h from midnight")
```

## 2. Write times down in every scale

A telescope's clock runs on UTC, but a reduction wants more: TT for the positions of the Sun
and planets, TDB for the arrival time of a pulsar's pulse or a transit, UT1 for the Earth's
actual rotation, and Julian dates for everything. The program takes three five-minute
exposures of M33 that night, 30 seconds apart, and writes the middle of each in every scale.
Then it looks at the leap second that ended June 2012.

File `clock/main.byn`:

```python
"""One night's exposures of M33 written down in every time scale a reduction needs."""

from astrobaryon import units as u
from astrobaryon.time import Time, TimeDelta
from astrobaryon.utils.iers import IERS_A, IERSRangeError


def main() -> Raises[None, ValueError | IERSRangeError]:
    table = IERS_A.open()
    start = Time("2012-07-13 01:30:00", precision=6) + 4.0 * u.hour  # 1:30 am EDT, in UTC
    exposure = TimeDelta(300.0, format="sec")
    for i in range(3):
        begin = start + f64(i) * (exposure + TimeDelta(30.0, format="sec"))
        middle = begin + exposure / 2.0
        print(f"exposure {i + 1}: UTC {middle.iso}")
        print(f"  TT  {middle.tt.iso}   TDB {middle.tdb.iso}")
        print(f"  UT1 {middle.to_scale('ut1', table).iso}")
        print(f"  JD {middle.jd:.6f}   MJD (TDB) {middle.tdb.mjd:.8f}")

    # The leap second at the end of June 2012: a minute of clock time that lasted 61 s.
    before = Time("2012-06-30 23:59:30")
    after = Time("2012-07-01 00:00:30")
    print("seconds elapsed:", (after - before).sec)
    print("UTC", after.iso, "is TAI", after.tai.iso)
```

```text
$ baryon run clock
exposure 1: UTC 2012-07-13 05:32:30.000000
  TT  2012-07-13 05:33:37.184000   TDB 2012-07-13 05:33:37.183779
  UT1 2012-07-13 05:32:30.412911
  JD 2456121.730903   MJD (TDB) 56121.23168037
exposure 2: UTC 2012-07-13 05:38:00.000000
  TT  2012-07-13 05:39:07.184000   TDB 2012-07-13 05:39:07.183779
  UT1 2012-07-13 05:38:00.412912
  JD 2456121.734722   MJD (TDB) 56121.23549981
exposure 3: UTC 2012-07-13 05:43:30.000000
  TT  2012-07-13 05:44:37.184000   TDB 2012-07-13 05:44:37.183779
  UT1 2012-07-13 05:43:30.412913
  JD 2456121.738542   MJD (TDB) 56121.23931926
seconds elapsed: 61.000000000011134
UTC 2012-07-01 00:00:30.000 is TAI 2012-07-01 00:01:05.000
```

TT ran 67.184 seconds ahead of UTC that summer: 35 leap seconds and TT's fixed 32.184 over
TAI. TDB differs from TT by 221 microseconds here, a periodic term from the Earth's orbit.
UT1 was 0.413 seconds ahead of UTC, the Earth's rotation read from the table. The minute
across the leap second lasted 61 seconds; the stray 1.1e-11 is the rounding of two Julian
dates, which AstroPy prints too.

- **`t + 4.0 * u.hour`** moves a time by a quantity, as in AstroPy; `TimeDelta(300.0,
  format="sec")` is an interval, and intervals add, scale and divide.
- **`middle.tt`, `middle.tdb`** are the same instant in another scale. `middle.ut1` works too,
  reading the default table each time; `middle.to_scale("ut1", table)` takes a table the
  program read once. Both raise `IERSRangeError` past the table's end.
- **`precision=6`** sets the digits of seconds `iso` prints, as AstroPy's `precision` does, and
  every scale made from the time keeps it.

The AstroPy program prints the same lines, reading the same Earth orientation data:

```python
import astropy.units as u
from astropy.time import Time, TimeDelta

start = Time("2012-07-13 01:30:00", precision=6) + 4 * u.hour
exposure = TimeDelta(300.0, format="sec")
for i in range(3):
    begin = start + i * (exposure + TimeDelta(30.0, format="sec"))
    middle = begin + exposure / 2
    print(f"exposure {i + 1}: UTC {middle.iso}")
    print(f"  TT  {middle.tt.iso}   TDB {middle.tdb.iso}")
    print(f"  UT1 {middle.ut1.iso}")
    print(f"  JD {middle.jd:.6f}   MJD (TDB) {middle.tdb.mjd:.8f}")

before = Time("2012-06-30 23:59:30")
after = Time("2012-07-01 00:00:30")
print("seconds elapsed:", (after - before).sec)
print("UTC", after.iso, "is TAI", after.tai.iso)
```

## 3. Turn a redshift into distances

A type Ia supernova peaks at magnitude 22.4 in a galaxy at redshift 0.5, and the galaxy spans
3.2 arcseconds. How far away is it, how bright was the explosion, how big is the galaxy and how
long has its light travelled? A cosmology answers all four. `Planck18()` is AstroPy's default,
the 2018 Planck measurements.

File `supernova/main.byn`:

```python
"""How far away, how bright and how big: a supernova and its host galaxy at z = 0.5."""

from astrobaryon import units as u
from astrobaryon.cosmology import CosmologyError, FlatLambdaCDM, Planck18
from integrate import IntegrationError


def main() -> Raises[None, ValueError | IntegrationError | CosmologyError]:
    cosmo = Planck18()
    z = 0.5
    peak = 22.4  # the supernova's apparent magnitude at its brightest
    print("luminosity distance:", cosmo.luminosity_distance(z).to(u.Gpc))
    print("distance modulus:", cosmo.distmod(z))
    print("absolute magnitude:", peak - cosmo.distmod(z).value)
    size = 3.2 * u.arcsec  # the host galaxy's angular size
    print("host galaxy size:", (size * cosmo.kpc_proper_per_arcmin(z)).to(u.kpc))
    print("light left it", cosmo.lookback_time(z), "ago")
    print("the universe was", cosmo.age(z), "old")

    # The same light in a textbook model, and where a supernova of that peak lies in it.
    simple = FlatLambdaCDM(H0=70.0, Om0=0.3, Tcmb0=2.725 * u.K)
    print("textbook model:", simple.luminosity_distance(z).to(u.Gpc))
    fainter = cosmo.distmod(z) + 1.0 * u.mag
    print("same peak 1 mag fainter: z =", cosmo.z_at_value("distmod", fainter))
```

```text
$ baryon run supernova
luminosity distance: 2.9196249521806776 Gpc
distance modulus: 42.326635333167445 mag
absolute magnitude: -19.926635333167447
host galaxy size: 20.131187491924873 kpc
light left it 5.196239527320521 Gyr ago
the universe was 8.590645774689186 Gyr old
textbook model: 2.832806660026751 Gpc
same peak 1 mag fainter: z = 0.7315880780961486
```

An absolute magnitude near −19.3 is what a type Ia supernova reaches, so this one is a normal
explosion, a little bright. Every number is AstroPy's to the last digit.

- **`Planck18()`** is a function that makes the model, where AstroPy's `Planck18` is an object
  made when the module loads; the parameters and results are the same.
- **`cosmo.distmod(z)`** is a quantity in magnitudes, `u.mag`, as in AstroPy; `.value` gives
  the number to subtract from an apparent magnitude held as a plain number.
- **`cosmo.z_at_value("distmod", value)`** finds the redshift at which a quantity takes a
  value, AstroPy's `z_at_value(cosmo.distmod, value)`, by the same Brent search, so the
  answer is AstroPy's to the last bit.
- **`FlatLambdaCDM(H0=70.0, Om0=0.3, ...)`** takes `H0` as a plain number in km/s/Mpc or as a
  quantity, `70 * u.km / u.s / u.Mpc`, as AstroPy does.

The AstroPy program:

```python
import astropy.units as u
from astropy.cosmology import FlatLambdaCDM, Planck18, z_at_value

cosmo = Planck18
z = 0.5
peak = 22.4
print("luminosity distance:", cosmo.luminosity_distance(z).to(u.Gpc))
print("distance modulus:", cosmo.distmod(z))
print("absolute magnitude:", peak - cosmo.distmod(z).value)
size = 3.2 * u.arcsec
print("host galaxy size:", (size * cosmo.kpc_proper_per_arcmin(z)).to(u.kpc))
print("light left it", cosmo.lookback_time(z), "ago")
print("the universe was", cosmo.age(z), "old")

simple = FlatLambdaCDM(H0=70.0, Om0=0.3, Tcmb0=2.725 * u.K)
print("textbook model:", simple.luminosity_distance(z).to(u.Gpc))
print("same peak 1 mag fainter: z =", z_at_value(cosmo.distmod, cosmo.distmod(z) + 1 * u.mag))
```

## Where to go next

- [Measuring with AstroBaryon](astronomy-measurements.md) carries on with the stars in an image,
  many times at once and unit equivalencies,
  [Photometry with Photutils-Baryon](astronomy-photometry.md) with uneven skies, crowded stars
  and galaxies, and [Calibrated frames, crowded stars and spectra](astronomy-calibration.md).

- [Positions on the sky](../reference/sky-coordinates.md) lists every frame, `get_body`, arrays of
  positions and the cost of each transform.
- [Times and intervals](../reference/astrobaryon-time.md) lists every scale and format.
- [Cosmology](../reference/astrobaryon-cosmology.md) lists every model and quantity, with the
  accuracy against AstroPy and against high-precision references.
- The example programs [`night_sky.byn`](../examples/night_sky.byn),
  [`observing_list.byn`](../examples/observing_list.byn) and
  [`galaxy_distances.byn`](../examples/galaxy_distances.byn) are larger programs built on the
  same modules.
