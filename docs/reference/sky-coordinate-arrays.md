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
  parameters lon and lat cannot be broadcast` and its other broadcast messages.
- **Reading them**: `ra`, `dec`, `l`, `b`, `lon`, `lat`, `az` and `alt` are a `Longitude` or
  `Latitude` holding an array ([Angles](angles-and-locations.md#many-angles)), `distance` is a
  `Quantity` of parsecs, NaN where a position has none, and `frame_name` is the frame.
- **Transforming them**: `transform_to` takes every frame one position takes, and `icrs`,
  `fk5`, `galactic` and `barycentricmeanecliptic` are there too. Every element runs the
  one-position transform, in parallel, so it holds the same bits as one position would, and
  agrees with AstroPy exactly as one position does.

All the positions share one `obstime`; a time each waits for `Time` to hold arrays.

How much memory and time many positions take is under
[Cost](sky-coordinates.md#cost) on the page for one position, and what many positions cannot do
yet under [Not built yet](sky-coordinates.md#not-built-yet).
