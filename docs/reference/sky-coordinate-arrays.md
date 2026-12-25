# Many positions on the sky

A `SkyCoord` holds one position or many. Give it arrays where one position takes numbers, and
it holds one position per element, `SkyCoord[Array[f64, 1]]`
([decision 0084](../decisions/0084-one-time-or-many.md)):

```python
from astrobaryon import units as u
from astrobaryon.coordinates import SkyCoord


def main() -> Raises[None, ValueError]:
    ras = Array([10.684708, 83.822083, 201.365063])
    decs = Array([41.26875, -5.391111, -43.019113])
    stars = SkyCoord(ra=ras * u.deg, dec=decs * u.deg)
    galactic = stars.transform_to("galactic")
    print(galactic.l.degree[0])   # 121.17432879499273, as AstroPy
```

- **Making them**: the same keywords as one position, each an array of the same length:
  `ra`, `dec`, `distance`, `pm_ra_cosdec`, `pm_dec`, `radial_velocity`, their galactic and
  generic names, `frame`, `equinox` and `obstime`. The arrays are copied. A latitude past
  either pole raises AstroPy's message, which lists the values for fewer than five positions
  and gives their range otherwise; arrays of different lengths raise AstroPy's `Input
  parameters lon and lat cannot be broadcast` and its other broadcast messages. A keyword of
  another frame, such as `ra` in `"galactic"`, and a negative distance are refused as for one
  position. `obstime` holds a time for each position, or is one `Time` for all; another count raises
  NumPy's `shape mismatch` message where the positions are made, where AstroPy raises it only
  in the first transform that reads the times. Two `Angle`s of arrays, `SkyCoord(Angle(ras,
  "hourangle"), Angle(decs, "deg"))`, and the angles of other positions, `SkyCoord(c.ra, c.dec)`
  or `SkyCoord(ra=c.ra, dec=c.dec)`, make them as they make one position.
- **From lists**: `SkyCoord([1, 2, 3], [-30, 45, 8], unit="deg")` takes plain numbers, with `ra=`
  and `dec=`, or `l=` and `b=` in `"galactic"`, too. `SkyCoord(["0h42m44.3s +41d16m09s", "1h33m50.9s
  +30d39m37s"])` reads a list of positions, and `SkyCoord(ras, decs, unit="hourangle,deg")` two
  lists of texts, each as one position's text is read. Two arrays of plain numbers do as two lists.
  The frame is its name or an object, `frame=FK5(equinox="J1980")`. `obstime` is one `Time` for all
  of them.
  The columns of a table do as the lists: `SkyCoord(stars.ra, stars.dec, unit=(u.hourangle, u.deg))`
  where they hold `"18:36:56.34"` and `"+38:47:01.3"`.
- **From a list of positions**: `SkyCoord([vega, altair])` puts single positions in one, as
  [`concatenate`](#joining-positions) does; positions in two different frames raise `ValueError`.
- **From a table of two columns**: `SkyCoord(table, unit="deg")` takes an array with a row for each
  position and its two angles in the columns, such as an image's corners,
  `SkyCoord(w.calc_footprint(), unit="deg")`. Another number of columns raises `ValueError`; with
  three AstroPy reads the last as distances.
- **Reading them**: `ra`, `dec`, `l`, `b`, `lon`, `lat`, `az` and `alt` are a `Longitude` or
  `Latitude` holding an array ([Angles](angles-and-locations.md#many-angles)), `distance` is a
  `Quantity` of parsecs, NaN where a position has none, and `frame_name` is the frame.
- **Choosing among them**: `stars[2]` is the position at an index, with its own distance, motion,
  time and frame, and `stars[-1]` the last. `stars[1:3]`, `stars[mask]` with one `bool` for each
  position and `stars[order]` with an array of positions, such as a match's indices, are the chosen
  positions, copied, each with all it had. `len(stars)` counts them. A bound or a position outside
  them, or a mask of another length, panics, as for an [array](arrays.md); AstroPy cuts a range
  short. `stars.at(2)` is `stars[2]`'s older name.
- **Going through them**: `for star in stars` visits each. `stars.each()` is the list of them all,
  as AstroPy's `list(stars)`, at about 1.3 microseconds a position, and is faster in a frame of many
  times, where the loop makes a frame for each position and `each` one for each distinct time.
- **Moving them and their airmass**: `apply_space_motion(new_obstime)` moves every position to
  one new time, each from its own `obstime` or all from one, as one position moves; the
  result's `obstime` is `new_obstime` for every element. A start time shared by every element
  is put on the TDB scale once. `apply_space_motion(dt=...)` moves each for a span of time from its
  own `obstime`. `secz` of positions in `AltAz` is an array of airmasses. Both
  hold AstroPy's bits.
- **Transforming them**: `transform_to` takes every frame one position takes, and `icrs`,
  `fk5`, `galactic` and `barycentricmeanecliptic` are there too. Every element runs the
  one-position transform, in parallel, so it holds the same bits as one position would, and
  agrees with AstroPy exactly as one position does.
- **A time each.** A frame made from a `Time` of many times, `AltAz(obstime=times,
  location=site, table=table)` and likewise `GCRS`, `CIRS` and `ITRS`, pairs time `i` with
  position `i`, as AstroPy pairs an array of positions with an array of times. The frame reads
  each time's UT1 − UTC and polar motion from the table once, when it is made; a transform
  makes the frame of each distinct time from them, in parallel, so every position gets the bits
  a frame at its own time gives it. Such a frame is moved, not copied, as a `Time` of many
  times is; a frame of one time still copies. A frame whose count of times differs from the
  positions' raises `ValueError`, "240 positions cannot be paired with a frame of 2 times",
  where AstroPy raises NumPy's broadcast error; a frame of one time is shared by all.

```python
times = Time(Array([2460700.5, 2460700.6, 2460700.7]), format="jd")
night = stars.transform_to(AltAz(obstime=times, location=site, table=table))
print(night.alt.degree)   # each star at its own time
```

**One position at many times** is one star through a night: `star.transform_to(night)`, with the
frame of `times` above, gives a position for each time, as AstroPy does.

A transform into a frame with a time gives the positions its time, a frame of one time the same
one for each, so a later frame that is given none takes it, as AstroPy's does. A `CIRS`, `ITRS`
or `AltAz` frame of many times keeps the place of an `AltAz` frame the positions came through.
Positions at different times go into the frames [centred on the Sun or the
Earth](sky-frames.md#frames-centred-on-the-sun-or-the-earth) only when the frame is given its
`obstime`: without one it would need a time for each position, which those frames do not hold
yet, and the program stops with `positions observed at different times cannot go into this frame
yet`.

For 1,000,000 positions at 2,000 distinct times on 4 cores, making
`AltAz(obstime=times, location=site, table=table, pressure=1013.0 * u.hPa)` takes 0.04 s and
the transform 0.24 s, against about 59 s for AstroPy given the same arrays.

## Joining positions

```python
from astrobaryon import units as u
from astrobaryon.coordinates import SkyCoord, concatenate


def main() -> Raises[None, ValueError]:
    first = SkyCoord(ra=[10.0, 11.0] * u.deg, dec=[41.0, 41.5] * u.deg)
    second = SkyCoord(ra=[83.0] * u.deg, dec=[-5.0] * u.deg)
    print(len(concatenate([first, second])))   # 3
```

**`concatenate(coords)`** puts the positions of a list of `SkyCoord`s in one, in order, with their
distances and motions. The list holds coordinates of many positions, as here, or of one each, but
not both. As in AstroPy, all are in one frame with the same equinox, time and place, all have a
distance or none has, and all move or none does; anything else is a `ValueError`. An `obstime` the
frame does not use is dropped. Positions in a frame at many times are not joined yet. AstroPy
plans to retire this function in favor of `numpy.concatenate`, which does not take a `SkyCoord` here.

## Comparing many positions

`separation` and `position_angle` take many positions on either side, or on both, and give an
`Angle` that holds an array:

```python
center = SkyCoord(ra=83.82 * u.deg, dec=-5.39 * u.deg)
apart = stars.separation(center)               # each star's angle from the center, in degrees
near = stars[apart.degree < 1.0]               # a cone search
toward = center.position_angle(stars)          # the direction from the center to each star
pairs = stars.separation(seen_again)           # star i of one set and star i of the other
```

- **`separation_3d`, `==` and `!=`** take the same sides: `stars.separation_3d(center)` is a
  `Distance` that holds an array, and `stars == center` a mask.
- **The second side goes into the first's frame**, as for two positions. In a frame of many times
  the other position goes into each time's frame: from `night` above, `night.separation(center)`
  compares each star with the center where it stood at that star's time.
- **Two sets pair by position**, the first with the first. Another count raises `ValueError`, "2
  positions cannot be compared with 3, pair by pair". AstroPy also repeats an array of one position;
  give that one as a single `SkyCoord`.
- **Every angle has the bits that the two positions alone give**, AstroPy's: 240 pairs in ICRS, FK5,
  FK4, the galactic, supergalactic, heliocentric, geocentric and Galactocentric frames, `GCRS` and
  `AltAz` match AstroPy 8.0.3's to the last bit, the same point and opposite points among them.
- **The angles compare with a quantity**: `stars[apart < 1.0 * u.deg]` is the same cone search.

One center against 1,000,000 positions takes 0.05 s on one core with `baryon build --release` and
0.03 on 4, making the `SkyCoord` included, where AstroPy takes 0.10 s on the same machine. To find
the neighbors of many positions, [`search_around_sky`](sky-matching.md) builds a tree instead of
comparing every pair.

100,000 positions on a 2.1 GHz Xeon, in milliseconds, beside AstroPy 8.0.3, which uses one core:

| Call | One core | Four cores | AstroPy |
| --- | --- | --- | --- |
| `one.position_angle(stars)` | 5.3 | 3.9 | 9.2 |
| `stars.directional_offset_by(angle, distance)` | 5.6 | 4.4 | 6.7 |
| `stars.separation_3d(others)` | 8.1 | 6.8 | 11 |
| `stars.galactic` | 6.4 | 3.9 | 28 |
| `stars.transform_to(FK5(equinox="J2025.5"))` | 4.2 | 3.0 | 15 |
| `stars.transform_to("barycentrictrueecliptic")` | 4.3 | 3.1 | 15 |
| `stars.transform_to(GCRS(obstime=when))` | 5.9 | 3.6 | 16 |
| `placed.transform_to("galactocentric")`, with distances | 4.5 | 3.8 | 8.5 |

How much memory and time many positions take is under
[Cost](sky-coordinates.md#cost) on the page for one position, and what many positions cannot do
yet under [Coming](sky-coordinates.md#coming).
