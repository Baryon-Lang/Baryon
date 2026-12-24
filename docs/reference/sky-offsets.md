# Offsets from a target

The frame of offsets from a position, AstroPy's `SkyOffsetFrame`, and the `SkyCoord` methods that
use it, from `astrobaryon.coordinates`. In it the target is at longitude and latitude 0, and what is
near the target has its offsets on the sky as `lon` and `lat`, in true angles: 0.01° of `lon` is
0.01° on the sky at any declination.

```python
from astrobaryon import units as u
from astrobaryon.coordinates import SkyCoord, SkyOffsetFrame


def main() -> Raises[None, ValueError]:
    target = SkyCoord(ra=83.8221 * u.deg, dec=-5.3911 * u.deg)
    star = SkyCoord(ra=83.8583 * u.deg, dec=-5.9099 * u.deg)
    east, north = target.spherical_offsets_to(star)
    print(east.degree, north.degree)

    # Where a slit at position angle 30 degrees sees the star: across it and along it.
    slit = SkyOffsetFrame(origin=target, rotation=30.0 * u.deg)
    seen = star.transform_to(slit)
    print(seen.frame_name, seen.lon.degree, seen.lat.degree)
    end = SkyCoord(0.0 * u.arcmin, 2.5 * u.arcmin, frame=slit).icrs
    print(end.ra.degree, end.dec.degree)

    # The pointings of a dither, and a guide star by direction and distance.
    dither = target.spherical_offsets_by(
        [0.0, 10.0, -10.0] * u.arcsec, [0.0, 5.0, 5.0] * u.arcsec,
    )
    print(dither.ra.degree, dither.dec.degree)
    guide = target.directional_offset_by(45.0 * u.deg, 3.0 * u.arcmin)
    print(guide.ra.degree, guide.dec.degree)
```

It prints

```text
0.03600907462561826 -0.5188010687635315
skyoffseticrs 0.2905899610795241 -0.43128904042383825
83.8430246566786 -5.355015251551265
[83.8221     83.82489011 83.81930989] [-5.3911    -5.3897111 -5.3897111]
83.8576103623404 -5.355743633814976
```

and the same calls print the same numbers in AstroPy 8.0.3.

## The frame

| Call | What it gives |
| --- | --- |
| `target.skyoffset_frame(rotation=None)` | The frame of offsets from `target` |
| `SkyOffsetFrame(origin=target, rotation=None)` | The same |
| `position.transform_to(frame)` | One position or many in it: `lon` from -180° to 180°, `lat` and `distance` |
| `SkyCoord(lon, lat, frame=frame, distance=None)` | One position or many at given offsets |
| `seen.icrs`, `seen.transform_to(...)`, `seen.separation(...)`, matching | As from any other frame |

- **The axes are those of the target's own frame.** For a target in ICRS or FK5 `lon` grows east and
  `lat` north; in galactic coordinates they grow toward greater `l` and `b`. An origin in `AltAz`
  gives offsets in azimuth and altitude. The frame's name says which: `skyoffseticrs`,
  `skyoffsetgalactic`.
- **`rotation` turns the axes.** What lies at that position angle from the target, from north
  through east, has `lon` 0 and a positive `lat`.
- **The target's distance is not used**: offsets are directions as seen from the center of its
  frame.

## Offsets without naming the frame

| Method | What it gives |
| --- | --- |
| `target.spherical_offsets_to(other)` | `(lon, lat)`, two `Angle`s, from the target to one position or many. Both must be in one frame, else `ValueError` |
| `target.spherical_offsets_by(d_lon, d_lat)` | The position at those offsets, or many positions for arrays |
| `target.directional_offset_by(position_angle, separation)` | The position that far away in that direction; with arrays, many from one target, or one from each of many; with one direction and distance, each of many moved alike |

Each of many positions takes the same methods: `ours.spherical_offsets_to(theirs)` is how far each
star of a catalog lies from its match in another, or from one position, and
`stars.spherical_offsets_by(d_lon, d_lat)` moves each by its own offsets, or all by one pair. Counts
that differ raise `ValueError`.

The last two of the table give positions in the target's frame, without its distance or motion. A
latitude offset past ±90° raises `ValueError`.

## For AstroPy users

Every number is AstroPy 8.0.3's to the last bit on every platform, but for these:

| AstroPy | Baryon |
| --- | --- |
| An origin at another equinox than its frame's default, or in a frame with a time or place, such as `AltAz`: the offset frame forgets them. A position that does not carry them itself is offset in the frame's defaults, which gives offsets from another point of the sky, or fails with `AttributeError`. One that carries another equinox takes the frame there: a star out of the offset frame of an FK4 origin keeps B1950 into that of an FK5 origin, 0.7° off | The position is first taken into the origin's own frame, with its equinox, time and place, so an ICRS position can be offset from an `AltAz` pointing |
| `SkyOffsetFrame(lon, lat, origin=target)` holds data itself | `SkyCoord(lon, lat, frame=target.skyoffset_frame())` |
| `origin` may be an array, one frame each | One origin |
| An origin that is itself in an offset frame | Stops the program: transform the origin out of it first |

## How it is checked

`crates/driver/tests/build/sky_offsets.rs` compares 716 lines with AstroPy 8.0.3's, digit for digit:
origins in ICRS, Galactic, FK5 at two equinoxes, FK4, the ecliptic, GCRS and `AltAz`, with and
without distances and rotations, and positions from 0.01° to 60° away, one and many, positions with
a distance taken from one offset frame into another, and offsets from the poles. AstroPy forgets the
attributes of three of those origins' frames, so there the positions compared start in the origin's
own frame. A turn is one matrix product: a position costs what it does from ICRS to Galactic.
