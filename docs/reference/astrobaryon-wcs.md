# World coordinate systems: `astrobaryon.wcs`

`astrobaryon.wcs` is AstroPy's world coordinate systems with AstroPy's names: the map from an
image's pixels to positions on the sky and back that a FITS header describes (roadmap 3.32.1).
A `WCS` holds the header's keywords in `w.wcs`, as AstroPy's does, and maps whole arrays of
pixels or single points. Photutils' sky apertures and AstroBaryon's frames build on it.

```python
from astrobaryon.wcs import WCS
from astrobaryon.wcs.utils import proj_plane_pixel_scales


def main() -> Raises[None, ValueError]:
    w = WCS(naxis=2)
    w.wcs.ctype = ["RA---TAN", "DEC--TAN"]
    w.wcs.crpix = Array([512.5, 512.5])
    w.wcs.crval = Array([150.1163, 2.2055])
    w.wcs.cdelt = Array([-0.0002, 0.0002])
    ra, dec = w.pixel_to_world_values(Array([0.0, 511.5, 1023.0]), Array([0.0, 511.5, 1023.0]))
    for k in range(3):
        print(f"RA {ra[k]:.6f}, Dec {dec[k]:.6f}")
    x, y = w.world_to_pixel_values(150.0, 2.3)
    print(f"pixel ({x:.3f}, {y:.3f})")
    print(proj_plane_pixel_scales(w) * 3600.0)
```

It prints, as AstroPy does:

```text
RA 150.218669, Dec 2.103197
RA 150.116300, Dec 2.205500
RA 150.013917, Dec 2.307796
pixel (1092.533, 984.024)
[0.72 0.72]
```

The reference pixel 512.5, counted from 1 as FITS counts, is pixel 511.5 counted from 0 as
arrays are, so it lands on `CRVAL` exactly. Right ascension grows to the left, the usual
orientation of a sky image, because `CDELT1` is negative. Each pixel is 0.72 arcseconds wide.

## Making a system

| Code | Gives |
| --- | --- |
| `WCS(fits.getheader(path))` | The system a FITS header describes, with `pixel_shape` from `NAXIS1` and `NAXIS2` |
| `WCS(naxis=2)` | An empty system, linear and the identity, to fill in through `w.wcs` |

A header is read as FITS WCS papers I and II define it: `CRPIXi`, `CDELTi`, `CRVALi`, `CTYPEi`,
`CUNITi`, the `PCi_j` matrix, or the `CDi_j` matrix in place of `PC` and `CDELT`, or the older
`CROTA2` rotation, `LONPOLE`, `LATPOLE`, `RADESYS`, `EQUINOX` (or `EPOCH`) and the `PVi_m`
projection parameters. A card of the wrong type raises `KeyError`.

`w.wcs` is a `Wcsprm`, whose fields are AstroPy's: `crpix`, `cdelt`, `crval` and `pc` arrays,
`cd` (NaN until given; `has_cd()` says whether it is), `ctype` and `cunit` lists, `lonpole` (NaN
for the default), `latpole`, `radesys` and `equinox`, and `set_pv([(i, m, value)])` and
`get_pv()` for the projection parameters. Set an array as `w.wcs.crval = Array([150.1, 2.2])`.

The axes are a celestial longitude and latitude, `RA` and `DEC` or `GLON` and `GLAT`, `ELON` and
`ELAT` and the like, in either order, or both linear. The celestial axes are mapped through one
of these projections of paper II:

| Code | Projection | Kind |
| --- | --- | --- |
| `TAN` | Gnomonic, the usual projection of a telescope's image | Zenithal |
| `SIN` | Orthographic, an interferometer's image | Zenithal |
| `ARC` | Zenithal equidistant | Zenithal |
| `ZEA` | Zenithal equal area | Zenithal |
| `STG` | Stereographic | Zenithal |
| `CAR` | Plate carrée, longitude and latitude on a grid | Cylindrical |
| `CEA` | Cylindrical equal area, with `PV2_1` its lambda | Cylindrical |
| `MER` | Mercator | Cylindrical |
| `AIT` | Hammer-Aitoff, for maps of the whole sky | All-sky |

## Mapping points

| Method | Does |
| --- | --- |
| `pixel_to_world_values(x, y)` | World coordinates of 0-based pixels, in axis order, degrees |
| `world_to_pixel_values(first, second)` | 0-based pixels of world coordinates |
| `wcs_pix2world(x, y, origin)` | World coordinates of pixels counted from `origin`, 0 or 1 |
| `wcs_world2pix(first, second, origin)` | Pixels, counted from `origin`, of world coordinates |
| `all_pix2world`, `all_world2pix` | The same with every distortion; none is built yet |
| `pixel_scale_matrix` | Degrees per pixel: `cd`, or `pc` with each row scaled by `cdelt` |
| `has_celestial`, `naxis`, `pixel_shape`, `array_shape` | What the system is |

Each takes two arrays of the same length and gives two, or two numbers and gives two. A point
outside a projection's domain, such as a pixel past the edge of a SIN or AIT map, or the far
side of the sky under TAN, gives NaN, as in AstroPy. A system that cannot map raises
`ValueError` with wcslib's message: axes that do not pair, a singular matrix, a pole that does
not fit the reference point, or what is not built yet.

`astrobaryon.wcs.utils` holds `proj_plane_pixel_scales(w)`, the length of each pixel axis on the
projection plane in degrees, and `proj_plane_pixel_area(w)`, a pixel's area in square degrees.

### How it works

Written from FITS WCS papers I and II (Greisen and Calabretta 2002, Calabretta and Greisen
2002), not from wcslib, whose licence is the LGPL. A pixel minus `CRPIX`, times the matrix, gives
intermediate world coordinates in degrees; the projection turns them into native longitude and
latitude `(phi, theta)`; a rotation fixed by the native pole turns those into celestial
coordinates. The native pole comes from `CRVAL` and the projection's reference point as paper
II's section 2.4 finds it, `LATPOLE` choosing where two poles fit. Sines and cosines of
multiples of 90 degrees are exact, and a latitude comes from its sine and cosine together, so
it keeps its precision near the poles. The longitude takes the sign of `CRVAL`'s, as wcslib
gives it: 0 to 360 from a reference at or east of 0, -360 to 0 from one west of it.

### Cost

Each point costs a few trigonometric functions each way; a system is made ready once per call.
Mapping a million pixels makes one pass over the arrays.

## For AstroPy users

| AstroPy | AstroBaryon | Differences |
| --- | --- | --- |
| `from astropy.wcs import WCS` | `from astrobaryon.wcs import WCS` | None |
| `WCS(header)`, `WCS(naxis=2)` | The same | Two axes only |
| `w.wcs.crval = [150.1, 2.2]` | `w.wcs.crval = Array([150.1, 2.2])` | An array, not a list |
| `w.wcs.cd` before it is set | NaN entries | AstroPy raises `AttributeError`; `has_cd()` is the same |
| `w.pixel_to_world_values(x, y)` and the rest | The same | Within a few rounding errors of wcslib's, not to the bit |
| `InvalidTransformError`, `SingularMatrixError` and the other wcslib errors | `ValueError` | The same messages, but for an ill-conditioned pole, which says only that |
| `w.wcs.set()` | Not needed | The system is made ready at each call, so `lonpole` and `latpole` keep what was set |
| `proj_plane_pixel_scales`, `proj_plane_pixel_area` | The same | Bit for bit |

## Validation

`crates/driver/tests/build/wcs.rs` checks `astrobaryon.wcs` against 180 random systems that
`tests/fixtures/wcs/record.py` recorded with AstroPy 8.0.3, 20 for each projection, on
equatorial, Galactic and ecliptic axes in either order, with `CD` or `PC` and `CDELT`, reference
values anywhere on the sky and `LONPOLE`, `LATPOLE` and CEA's lambda in some cases. The world
coordinates of 40 pixels each agree within 1e-11 degrees, and the pixels they map back to
within 1e-9 pixels; the largest differences seen are 2e-12 degrees and 6e-11 pixels, a few
rounding errors where AstroPy's wcslib and AstroBaryon order their arithmetic differently.
Points outside a projection's domain are NaN in both. The pixel scales and areas have AstroPy's
bits (on Linux; the area within 1e-14 relative elsewhere). Four FITS headers, with `CD`, `PC`,
`CROTA2` and `PV` cards, read to the same results as AstroPy's to nine decimals, and the errors
and the page's example are checked too.

## Not built yet

Row 3.32.1 of the [roadmap](../../ROADMAP.md) continues with SIP distortion, `pixel_to_world`
and `world_to_pixel` with `SkyCoord`s, and writing a header. Beyond it, row 3.32 holds the rest
of the standard: more than two axes, spectral axes, the other projections (TPV, ZPN, the conic
and polyconic ones), units other than degrees, and SIN's slant parameters.
