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
  position. `obstime` holds a time for each position, or one for all; another count raises
  NumPy's `shape mismatch` message where the positions are made, where AstroPy raises it only
  in the first transform that reads the times. Two `Angle`s of arrays, `SkyCoord(Angle(ras,
  "hourangle"), Angle(decs, "deg"))`, and the angles of other positions, `SkyCoord(c.ra, c.dec)`
  or `SkyCoord(ra=c.ra, dec=c.dec)`, make them as they make one position.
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
  is put on the TDB scale once. `secz` of positions in `AltAz` is an array of airmasses. Both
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

How much memory and time many positions take is under
[Cost](sky-coordinates.md#cost) on the page for one position, and what many positions cannot do
yet under [Not built yet](sky-coordinates.md#not-built-yet).
