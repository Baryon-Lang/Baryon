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
| `WCS(header, naxis=2)` | The system of the header's first two axes ([Cubes](#cubes-and-radio-images)) |
| `WCS(header, key="A")` | The system whose cards end in `A` ([Other systems](#the-other-systems-of-a-header)) |
| `WCS(header, hdul)` | The same with the [lookup tables](#lookup-tables) the header names, read from the file's HDUs |
| `WCS(naxis=2)` | An empty system, linear and the identity, to fill in through `w.wcs` |

A header is read as FITS WCS papers I and II define it: `CRPIXi`, `CDELTi`, `CRVALi`, `CTYPEi`,
`CUNITi`, the `PCi_j` matrix, or the `CDi_j` matrix in place of `PC` and `CDELT`, `LONPOLE`,
`LATPOLE`, `RADESYS`, `EQUINOX` and the `PVi_m` projection parameters, and the SIP distortion's
cards (see [Distortion](#distortion)). A card of the wrong type raises `KeyError`. Older headers
are read as AstroPy reads them:

- `CROTAi` of the latitude axis, usually `CROTA2`, turns the axes when there is no `PCi_j` or
  `CDi_j`, also for `RA` and `DEC` without a projection. The longitude's `CROTAi`, and `CROTAi` of
  other linear axes, are ignored.
- The system has as many axes as the highest that `NAXIS`, `WCSAXES` or any card describes: a
  `CTYPE3` beside `NAXIS` 2 makes three, and [`celestial`](#cubes-and-radio-images) gives the image.
- `PC001001` and `CD001001` and their like are `PC1_1` and `CD1_1`.
- `RADECSYS` is `RADESYS`, and the later of the two cards holds, even a blank one. `EPOCH` is
  `EQUINOX` when that card is missing.
- `RADESYS` and `EQUINOX` are read for equatorial, ecliptic and helioecliptic axes, `RA`,
  `ELON` and `HLON`, and take [the defaults](#writing-a-header) `to_header` writes. Galactic,
  solar and linear axes have no such frame, so there `w.wcs.radesys` is `""` and
  `w.wcs.equinox` NaN whatever the cards say.
- A `CD` matrix that leaves out an axis scales it by 1.
- `LONPOLE` 999 is the default pole. `PVi_3` and `PVi_4` of the longitude axis are `LONPOLE` and
  `LATPOLE`, and come before them.
- `CUNITi` of celestial axes may be `deg`, `arcmin`, `arcsec`, `mas`, `rad`, `mrad`, `urad` or
  `turn`, and `degrees`, `arcsecs`, `ARCSEC` and their like. `CRVALi`, `CDELTi` and `CDi_j` are
  turned into degrees when the header is read, as AstroPy turns them, so `w.wcs.cunit` is then
  `["deg", "deg"]` and every scale is in degrees per pixel. A longitude and a latitude without a
  `CUNITi` are in degrees. Any other unit raises `ValueError`. Linear axes keep their unit and
  their numbers. Mapping turns a unit the program sets, `w.wcs.cunit = ["arcsec", "arcsec"]`, too,
  and leaves `w.wcs` as the program wrote it.
- An image of the **Digitized Sky Survey** holds the survey's own plate solution, `PLTRAH`, `AMDXi`,
  `AMDYi` and the rest. It comes before the header's other system, which is only near to it: 0.6
  arcseconds away in a cutout of 3 arcminutes. The solution's polynomial is read into `w.sip`,
  exactly.

A card that would change the map and is not built raises `ValueError` when points are mapped, rather
than being left out. A `PVi_m` no projection takes raises `ValueError` too: `m` of 40 or more of a
`TAN` axis, and of 5 or more of the longitude in any other projection. A `TAN` header with `PVi_5`
or higher has [the distortion of survey cameras](#the-distortion-of-survey-cameras), and one with
`CPDISi` needs [the tables of its file](#lookup-tables).

`w.wcs` is a `Wcsprm`, whose fields are AstroPy's: `crpix`, `cdelt`, `crval` and `pc` arrays,
`cd` (NaN until given; `has_cd()` says whether it is), `ctype` and `cunit` lists, `lonpole` (NaN
for the default), `latpole`, `radesys` and `equinox`, and `set_pv([(i, m, value)])` and
`get_pv()` for the projection parameters. Set an array as `w.wcs.crval = Array([150.1, 2.2])`.

The axes are a celestial longitude and latitude, `RA` and `DEC` or `GLON` and `GLAT`, `ELON` and
`ELAT`, the Sun's `HPLN` and `HPLT` and the like, in either order, or both linear. `RA` and `DEC`,
or `GLON` and `GLAT`, with no projection after them are mapped as linear axes, in degrees, and count
as celestial, as in AstroPy: `pixel_to_world` gives a `SkyCoord`. Types such as `FREQ-LSR` and
`PIXEL` are linear and no place on the sky. A type whose code wcslib does not know, such as
`ra---tan` in small letters, raises `ValueError`. The celestial axes are mapped through one of these
projections of paper II:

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
| `MOL` | Mollweide, equal area, the usual ellipse of the whole sky | All-sky |
| `SFL` | Sanson-Flamsteed, the sinusoidal map, equal area | All-sky |
| `PAR` | Parabolic, equal area | All-sky |
| `HPX` | HEALPix, equal area: its pixels are squares on this map. `PV2_1` facets around, 4, and `PV2_2` rows, 3 | All-sky |
| `ZPN` | A polynomial of the distance from the centre, `PV2_0`, `PV2_1` and on: the wide-field cameras of VISTA and UKIRT | Zenithal |
| `CYP` | Cylindrical perspective, from a point `PV2_1` radii from the centre onto a cylinder of `PV2_2` | Cylindrical |
| `COP`, `COE`, `COD`, `COO` | Conic perspective, equal area, equidistant and orthomorphic, touching or cutting the sphere at the latitudes `PV2_1` ± `PV2_2` | Conic |
| `BON` | Bonne, equal area, with the standard parallel `PV2_1` | Polyconic |
| `PCO` | Polyconic | Polyconic |

`SIN` with `PV2_1` or `PV2_2` is the slant projection of an interferometer that is not flat, and the
older `NCP` of an east-west one, such as Westerbork's, is read as that, as in AstroPy. A projection
whose parameter has no default, `PV2_1` of `BON` and the conics and the coefficients of `ZPN`,
raises `ValueError` without it.

## The other systems of a header

A header can describe several systems of the same pixels. The cards of each but the first end in a
letter (paper I, section 2.1): `CTYPE1A` and `CRPIX1A` are system `A`'s, such as the detector in
millimetres beside the sky. `WCS(header, key="A")` reads that system, and `find_all_wcs(header)`
gives them all, the one without a letter first:

```python
import fits
from astrobaryon.wcs import WCS, find_all_wcs, wcs_info_str


def main() -> Raises[None, KeyError | ValueError]:
    header = fits.Header()
    for name, kind, a, b in [("CTYPE1", "RA---TAN", "CTYPE1A", "DETX"),
                             ("CTYPE2", "DEC--TAN", "CTYPE2A", "DETY"),
                             ("CUNIT1", "deg", "CUNIT1A", "mm"),
                             ("CUNIT2", "deg", "CUNIT2A", "mm")]:
        header[name] = kind.copy()
        header[a] = b.copy()
    header["CDELT1A"] = 0.015
    header["CDELT2A"] = 0.015
    for w in find_all_wcs(header):
        print(f"{w.wcs.alt!r}: {w.wcs.ctype}")
    detector = WCS(header, key="A")
    x, y = detector.wcs_pix2world(100.0, 200.0, 1)
    print(f"{x:.3f} mm, {y:.3f} mm")
    print(wcs_info_str(detector))
```

```text
' ': ['RA---TAN', 'DEC--TAN']
'A': ['DETX', 'DETY']
1.500 mm, 3.000 mm
WCS Transformation

This transformation has 2 pixel and 2 world dimensions

Array shape (Numpy order): None

Pixel Dim  Axis Name  Data size  Bounds
        0  None            None  None
        1  None            None  None

World Dim  Axis Name  Physical Type  Units
        0  None       None           mm
        1  None       None           mm

Correlation between pixel and world axes:

           Pixel Dim
World Dim    0    1
        0  yes   no
        1   no  yes
```

- **`w.wcs.alt`** is the system's letter, `" "` for the first, and `w.to_header()` writes the cards
  with it. `to_header(key="B")` writes another letter, and `key=" "` none. `w.wcs.name` is the
  system's title, `WCSNAME`, and `w.wcs.cname` each axis's name, `CNAMEi`; both are written too.
- **A key that is not a letter** from `A` to `Z` raises `ValueError`, read or written, and one the
  header has no card of raises `KeyError`. A card without a letter is no default for a system with one: without a
  `CRPIX1A`, the reference pixel of `A` is 0. `EPOCH`, `RADECSYS`, `CROTAi` and `RESTFREQ` describe
  the first system only, and the dates of the observation all of them.
- **The SIP distortion** and the lookup tables have no letter: they are of the pixels, and so of
  every system.
- **A Stokes axis:** `add_stokes_axis_to_wcs(w, 2)` of `astrobaryon.wcs.utils` is `w` with a new
  axis of the type `STOKES` at the position given, counted from 0, for a cube of the Stokes
  parameters: 1 is I, 2 Q, 3 U and 4 V. `w.sub([1, 2,
  0])` makes one without a type.

What each axis is, by the names of AstroPy's shared interface for world coordinate systems (its APE
14):

| Property | Gives |
| --- | --- |
| `pixel_n_dim`, `world_n_dim` | The number of axes, the same for both |
| `world_axis_names` | Each axis's `CNAMEi`, `""` without |
| `world_axis_units` | The unit of the values each axis gives, in the IVOA's spelling: `"deg"`, `"m.s**-1"` |
| `world_axis_physical_types` | What each axis measures, in the IVOA's words, `"pos.eq.ra"` or `"em.freq"`, or AstroPy's own, `"custom:..."`; `None` for another type |
| `axis_correlation_matrix` | Which pixel axes, the columns, each world axis, a row, depends on: a `bool` array |
| `wcs_info_str(w)` | All of it as a table |

## Mapping points

| Method | Does |
| --- | --- |
| `pixel_to_world(x, y)` | The position of a 0-based pixel as a `SkyCoord` in the system's frame, or of arrays of them as one `SkyCoord` of many, NaN for a pixel off the sky |
| `world_to_pixel(coordinate)` | The 0-based pixel of a `SkyCoord` in any frame |
| `pixel_to_world_values(x, y)` | World coordinates of 0-based pixels, in axis order, degrees |
| `world_to_pixel_values(first, second)` | 0-based pixels of world coordinates |
| `world_to_array_index(coordinate)`, `world_to_array_index_values(first, second)` | The row and the column of the pixel that holds a position, whole numbers (see [Array indices](#array-indices-and-the-order-of-the-axes)) |
| `array_index_to_world(row, column)`, `array_index_to_world_values(row, column)` | The position of an element of the image |
| `wcs_pix2world(x, y, origin)` | World coordinates of pixels counted from `origin`, 0 or 1 |
| `wcs_world2pix(first, second, origin)` | Pixels, counted from `origin`, of world coordinates |
| `all_pix2world`, `all_world2pix` | The same through the distortion |
| `pix2foc`, `sip_pix2foc`, `sip_foc2pix` | Pixels to the focal plane and back (see [Distortion](#distortion)) |
| `pixel_scale_matrix` | Degrees per pixel: `cd`, or `pc` with each row scaled by `cdelt` |
| `calc_footprint()` | The world coordinates of the image's four corners, 4 rows of 2, clockwise from the bottom left: of `pixel_shape`, of `axes=(columns, rows)` or of a header given first; `center=False` takes the outer corners of the corner pixels, and `undistort=False` leaves out SIP |
| `footprint_contains(coord)` | Whether the image of `pixel_shape`, or a cube's `celestial`, shows the `SkyCoord`, in any frame, or an array of answers for one of many; false on the edge, and without a size |
| `proj_plane_pixel_scales()`, `proj_plane_pixel_area()` | The length of a pixel's sides in `u.deg`, and its area in `u.deg ** 2`, near the reference pixel: `w.proj_plane_pixel_scales()[0].to(u.arcsec)`. Take a cube's scales from its `celestial` |
| `has_celestial`, `has_spectral`, `has_temporal` | Whether an axis is the sky's, a spectrum's or time's; `is_celestial`, `is_spectral` and `is_temporal`: whether the system is only that |
| `has_distortion`, `naxis`, `pixel_shape`, `array_shape` | What the system is |
| `axis_type_names` | A short name for each axis, `["RA", "DEC"]`: its `CNAMEi`, or `CTYPEi` up to the first `-` |
| `print(w)` | AstroPy's list of the keywords: the axes, `CTYPE`, `CUNIT`, `CRVAL`, `CRPIX`, the matrix as `PC` and `CDELT` or as `CD`, and the image's size as `NAXIS` |

Each takes two arrays of the same length and gives two, or two numbers and gives two. A point
outside a projection's domain, such as a pixel past the edge of a SIN or AIT map, or the far side of
the sky under TAN, gives NaN, as in AstroPy. A point past the edge of an all-sky map (ARC, ZEA, AIT,
CAR, CEA, MER and those after them in the table) by rounding alone, about 1e-13 degrees, counts as
on it, so a pole and the antimeridian come back from their own pixels. A system that cannot map
raises `ValueError` with wcslib's message: axes that do not pair, a singular matrix, a pole that
does not fit the reference point, a reference latitude past 90 or -90, or NaN, under TAN, SIN, ARC,
ZEA or STG, or what is not built yet.

A point exactly on the edge of a map, where rounding decides whether it is on it, may be NaN here
and a number in AstroPy or the other way round, and one on the map's far meridian, 180° from its
centre, may come back at either end. A point with one coordinate NaN or infinite gives two NaNs,
where AstroPy keeps the coordinate that does not depend on it in maps such as CAR. A latitude past
90° or -90° is no place on the sky: its pixel is not AstroPy's.

`pixel_to_world_values` and `world_to_pixel_values` go through the distortion, as AstroPy's
do; `wcs_pix2world` and `wcs_world2pix` leave it out.

## Cubes and radio images

A spectral cube has a frequency axis beside the two on the sky, and an image from a radio telescope
often a frequency and a Stokes axis one pixel long each. `WCS(header)` reads all of them, and
`celestial` gives the system of the image:

```python
import fits
from astrobaryon.wcs import WCS


def main() -> Raises[None, KeyError | ValueError]:
    header = fits.Header()
    header["NAXIS"] = 3
    header["CTYPE1"] = "RA---SIN"
    header["CTYPE2"] = "DEC--SIN"
    header["CTYPE3"] = "FREQ"
    header["CRVAL1"] = 180.1
    header["CRVAL2"] = -30.2
    header["CRVAL3"] = 1.42e9
    header["CDELT1"] = -0.001
    header["CDELT2"] = 0.001
    header["CDELT3"] = 1.0e5
    header["CRPIX1"] = 257.0
    header["CRPIX2"] = 301.0
    cube = WCS(header)
    sky = cube.celestial
    print(cube.naxis, sky.naxis, sky.wcs.ctype)
    ra, dec = sky.pixel_to_world_values(10.0, 20.0)
    print(f"{ra:.8f} {dec:.8f}")
```

```text
3 2 ['RA---SIN', 'DEC--SIN']
180.38544726 -30.47969287
```

- **`w.celestial`** takes the longitude and the latitude, in the header's order.
- **`w.sub([1, 2])`** takes the axes named, counted from 1 as in FITS, in that order, and
  **`w.sub(2)`** the first two. `WCS(header, naxis=2)` does it at once.
- **`cube[0]`** and **`radio[0, 0]`** are the image's too, and `cube[:, 12, 40]` is the spectrum's at
  one pixel: [a whole number takes out its axis](#one-plane-or-one-spectrum).
- An axis that the matrix joins to one left out, one of the two on the sky without the other, and an
  axis that is not there raise `ValueError`. So does a header of more than two axes with a SIP
  distortion, unless `naxis=2` is given, as in AstroPy.

## Part of an image

A `WCS` is sliced as its image is, and the pixels of the part keep their places on the sky:

```python
from astrobaryon.wcs import WCS


def main() -> Raises[None, ValueError]:
    w = WCS(naxis=2)
    w.wcs.ctype = ["RA---TAN", "DEC--TAN"]
    w.wcs.crpix = Array([512.5, 512.5])
    w.wcs.crval = Array([150.1163, 2.2055])
    w.wcs.cdelt = Array([-0.0002, 0.0002])
    w.pixel_shape = (1024, 1024)
    part = w[100:300, 400:900]  # the system of image[100:300, 400:900]
    print(part.pixel_shape, part.wcs.crpix)
    print(w.pixel_to_world_values(410.0, 130.0))
    print(part.pixel_to_world_values(10.0, 30.0))
    coarse = w[::4, ::4]  # every fourth pixel each way
    print(coarse.pixel_shape, coarse.wcs.cdelt)
```

```text
(500, 200) [112.5 412.5]
(150.13661400616255, 2.129199911402798)
(150.13661400616255, 2.129199911402798)
(256, 256) [-0.0008  0.0008]
```

- **`w[rows, columns]`** takes the slices of an array, the rows first, and a cube takes three:
  `w[channels, rows, columns]`. An axis without a slice is taken whole.
- **`w.slice((rows, columns))`** is the same, and `w.slice((columns, rows), numpy_order=False)` takes
  them in the order of the FITS axes.
- With a step, one new pixel stands for as many of the old, and its middle is theirs: that of an
  image whose pixels were averaged in blocks. The middle of `image[::4, ::4]`'s first pixel is so
  1.5 old pixels further on than the pixel itself. AstroPy does the same.
- A bound counted from the end, `w[:, -100:]`, needs `pixel_shape`: without it a negative start
  raises `ValueError`. A step below 1 raises it too.
- The SIP polynomials and [lookup tables](#lookup-tables) are cut with the image.
- **Cost:** a copy of the keywords and of the tables, whatever the image's size.

### One plane or one spectrum

A whole number in a slice takes its axis out, as it does of an array, so the system fits the part of
the cube that the same index gives (AstroPy's `SlicedFITSWCS`, roadmap 3.32.2):

```python
from astrobaryon.wcs import WCS


def main() -> Raises[None, ValueError]:
    cube = WCS(naxis=3)
    cube.wcs.ctype = ["RA---TAN", "DEC--TAN", "FREQ"]
    cube.wcs.crpix = Array([150.5, 100.5, 1.0])
    cube.wcs.crval = Array([201.25, 12.5, 1.4e9])
    cube.wcs.cdelt = Array([-0.001, 0.001, 2.5e5])
    image = cube[3, 10:50, 20:80]  # the system of data[3, 10:50, 20:80]
    print(image.world_axis_physical_types, image.pixel_to_world_values(0.0, 0.0))
    spectrum = cube[:, 12, 40]  # the system of data[:, 12, 40]
    print(spectrum.world_axis_physical_types, spectrum.pixel_to_world_values(4.0))
```

```text
['pos.eq.ra', 'pos.eq.dec'] (201.38259804126125, 12.410467868178248)
['em.freq'] 1401000000.0
```

- **Up to four axes**: `cube[0]`, `cube[0, :, :]` and every other mix for three; `radio[0, 0]`,
  `radio[0, 0, :, :]`, `radio[0, :, :, :]`, `radio[:, 0, :, :]`, `radio[0, :, y, x]` and
  `radio[:, 0, y, x]` for four.
- **The axis must stand by itself.** One row or column of the sky, `image[5, :]`, has two world
  coordinates for each pixel, and so has an axis the matrix joins to another: both raise
  `ValueError`. AstroPy gives a system of one pixel axis and two world axes. `image[5:6, :]` keeps
  both. A number for every axis raises it too, as in AstroPy, and one past the end of its axis.
- The result is a `WCS`, so it can be written with `to_header`, which AstroPy's cannot. What the axis
  taken out said, such as the frequency of the plane, is not kept: ask the cube for it.
- `w.slice(...)` takes slices alone.

## Array indices and the order of the axes

A FITS header counts the columns first and an array the rows. `world_to_array_index` gives the whole
numbers that index an image, in the array's order:

```python
from astrobaryon.coordinates import SkyCoord
from astrobaryon.wcs import WCS
from astrobaryon import units as u


def main() -> Raises[None, ValueError]:
    w = WCS(naxis=3)
    w.wcs.ctype = ["FREQ", "RA---TAN", "DEC--TAN"]
    w.wcs.crpix = Array([1.0, 512.5, 512.5])
    w.wcs.crval = Array([1.42e9, 150.1163, 2.2055])
    w.wcs.cdelt = Array([1.0e5, -0.0002, 0.0002])
    print(w.axis_type_names, w.has_spectral, w.is_celestial)
    print(w.reorient_celestial_first().axis_type_names)
    sky = w.dropaxis(0)  # without the frequencies
    star = SkyCoord(150.1366 * u.deg, 2.1292 * u.deg)
    row, column = sky.world_to_array_index(star)
    print(row, column)
    print(sky.swapaxes(0, 1).world_to_array_index(star))  # the transposed image's
    print(sky.array_index_to_world_values(row, column))
```

```text
['FREQ', 'RA', 'DEC'] True False
['RA', 'DEC', 'FREQ']
130 410
(410, 130)
(150.13661400616255, 2.129199911402798)
```

- **The pixel may be off the image**: compare it with `array_shape`. A place no pixel shows, such as
  the other side of the sky, gives the lowest `int`, which no array has as an index, as in AstroPy.
- **`dropaxis(axis)`** and **`swapaxes(first, second)`** count the axes from 0 in the header's
  order. An axis the matrix joins to the others cannot be dropped, nor one of the two on the sky
  alone, and an image with a distortion keeps its axes: each raises `ValueError`.
- **`reorient_celestial_first()`** puts the axes of the sky first, then those of the spectrum, of
  Stokes's parameters and of time, and leaves out any other.

## Spectra and the points of a cube

A spectrum has one axis, and `pixel_to_world_values` takes the pixel alone; a cube takes
`(x, y, z)`. `spectral` gives a cube's spectrum the way `celestial` gives its image:

```python
import fits
from astrobaryon.wcs import WCS


def main() -> Raises[None, KeyError | ValueError]:
    header = fits.Header()
    header["NAXIS"] = 1
    header["CTYPE1"] = "WAVE"
    header["CUNIT1"] = "Angstrom"
    header["CRVAL1"] = 5000.0
    header["CDELT1"] = 2.0
    header["CRPIX1"] = 1.0
    spectrum = WCS(header)
    print(f"{spectrum.pixel_to_world_values(100.0):.4e} {spectrum.wcs.cunit[0]}")

    cube = WCS(naxis=3)
    cube.wcs.ctype = ["RA---SIN", "DEC--SIN", "FREQ"]
    cube.wcs.crpix = Array([257.0, 301.0, 1.0])
    cube.wcs.crval = Array([180.1, -30.2, 1.42e9])
    cube.wcs.cdelt = Array([-0.001, 0.001, 1.0e5])
    ra, dec, frequency = cube.pixel_to_world_values(10.0, 20.0, 5.0)
    print(f"{ra:.8f} {dec:.8f} {frequency:.1f}")
    print(f"{cube.spectral.pixel_to_world_values(5.0):.1f}")
```

```text
5.2000e-07 m
180.38544726 -30.47969287 1420500000.0
1420500000.0
```

- **Spectral axes are in SI units**, as in AstroPy, whatever the header's: `WAVE` and `AWAV` in
  metres, `FREQ` in hertz, `VRAD`, `VOPT` and `VELO` in m/s, `ENER` in joules, `WAVN` per metre and
  `AFRQ` in radians per second. A type that is none of FITS's, such as `LINEAR`, keeps the header's
  unit. A `CUNITi` that is not of its axis's kind raises `ValueError` when a point is mapped.
- **`w.wcs_pix2world(points, origin)`** takes an array with a row for each point and a column for
  each axis, of any number of axes, and gives one of the same shape. So do `wcs_world2pix`,
  `all_pix2world` and `all_world2pix`.
- `pixel_to_world_values` and `world_to_pixel_values` take one axis or three, one point or an array
  for each; a system of four or more takes the array of rows.
- `w.wcs.restfrq`, `restwav` and `specsys` hold `RESTFRQ` or the older `RESTFREQ`, `RESTWAV` and
  `SPECSYS`, and `to_header` writes them.
- Points outside the projection are NaN in the two axes on the sky alone.
- Logarithmic axes, `WAVE-LOG`, and those of a grism are not built, nor is a TPV distortion in a
  cube, whose `celestial` maps its image.

## Positions on the sky

`pixel_to_world` gives a [`SkyCoord`](sky-coordinates.md) in the frame the keywords name, as
AstroPy's `wcs_to_celestial_frame` finds it: Galactic for `GLON` and `GLAT`, whatever `RADESYS`
says; for equatorial and ecliptic axes `RADESYS`, `"ICRS"` or `"FK5"` with `EQUINOX`, or without
one paper I's default, ICRS without an `EQUINOX`, FK5 with one from 1984 on and FK4 before.
`"FK4-NO-E"` is FK4 without its E-terms. Ecliptic
`ELON` and `ELAT` axes so give an ICRS or FK5 `SkyCoord`, as in AstroPy. `world_to_pixel`
transforms a `SkyCoord` from any frame to the system's first. Both go through the distortion,
and `world_to_pixel` gives the best pixel where the iteration does not converge.

`astrobaryon.wcs.utils` adds AstroPy's `pixel_to_skycoord(xp, yp, w, origin=0, mode="all")` and
`skycoord_to_pixel(coords, w, origin=0, mode="all")`, which count pixels from `origin` and leave
the distortion out with `mode="wcs"`; `skycoord_to_pixel` raises `NoConvergence` as
`all_world2pix` does. Like AstroPy's, they put the longitude axis first, so for a system whose
latitude axis comes first they take and give the pixel as `(y, x)`.

A system without celestial axes, and axes AstroPy finds no frame for, raise `ValueError`.
`world_to_pixel` and `skycoord_to_pixel` take one position, a list of them, or one `SkyCoord` that
[holds many](sky-coordinate-arrays.md), which is the fastest: its positions are transformed
together, on every core, and 100,000 take 0.013 s on 4 cores against 0.073 s as a list. Each pixel
has the same bits either way. `world_to_pixel` does not copy positions that are in the frame of the
image already, ICRS or Galactic, and takes a quarter less time for them. `pixel_to_skycoord` of
arrays of pixels gives one `SkyCoord` that holds them all, as `w.pixel_to_world` does, and `.each()`
of it a list.

`astrobaryon.wcs.utils` holds `proj_plane_pixel_scales(w)`, the length of each pixel axis on the
projection plane in degrees, and `proj_plane_pixel_area(w)`, a pixel's area in square degrees, 0
for a matrix without an inverse. Of a cube, the first gives each axis's in its own unit and the
second is of the two axes on the sky.

`is_proj_plane_distorted(w, maxerr=1e-5)` is whether square pixels are not square on the
projection plane, because the matrix skews them or there is a distortion.
`local_partial_pixel_derivatives(w, x, y)` is how much each world coordinate changes over one pixel
along each axis, a 2 by 2 array, and `non_celestial_pixel_scales(w)` the scale of each axis of a
system that is not celestial.

A program written against AstroPy's shared interface, which takes any system and not only a `WCS`,
finds the same names here. The positions of a system's plain numbers, and back:

```python
from astrobaryon import units as u
from astrobaryon.coordinates import SkyCoord
from astrobaryon.wcs import WCS, HighLevelWCSWrapper
from astrobaryon.wcs import high_level_objects_to_values, values_to_high_level_objects


def main() -> Raises[None, ValueError]:
    w = WCS(naxis=2)
    w.wcs.ctype = ["GLON-CAR", "GLAT-CAR"]
    w.wcs.cdelt = Array([-0.01, 0.01])
    andromeda = SkyCoord(ra=10.6847 * u.deg, dec=41.269 * u.deg)
    lon, lat = high_level_objects_to_values(andromeda, low_level_wcs=w)
    print(f"{lon:.4f} {lat:.4f}")
    back = values_to_high_level_objects(lon, lat, low_level_wcs=w)
    print(f"{back[0].icrs.ra.deg:.4f}")
    wrapped = HighLevelWCSWrapper(w)
    print(wrapped.world_axis_physical_types)
```

```text
121.1743 -21.5731
10.6847
['pos.galactic.lon', 'pos.galactic.lat']
```

`high_level_objects_to_values` changes the position to the system's frame first and gives degrees
in the order of the axes; `values_to_high_level_objects` gives a list of one `SkyCoord`. Both take
one position or an array of them, for a system of two axes on the sky. A `WCS` is a high-level
system already, so `HighLevelWCSWrapper(w)` does what `w` does, and holds it as
`wrapped.low_level_wcs`; `print(wrapped)` lists the axes, as `wcs_info_str(w)` does.

### The frame of an image

`wcs_to_celestial_frame(w)` gives the frame an image's axes are in, so that a catalog's positions
can go into it before they are compared with the image. It is an `ICRS`, `FK5`, `FK4`,
`FK4NoETerms` or `Galactic`, and which one is known only when the program has read the header.
`transform_to` takes it as it is, for one position or many:

```python
from astrobaryon import units as u
from astrobaryon.coordinates import SkyCoord
from astrobaryon.wcs import WCS
from astrobaryon.wcs.utils import wcs_to_celestial_frame


def main() -> Raises[None, ValueError]:
    w = WCS(naxis=2)
    w.wcs.ctype = ["GLON-CAR", "GLAT-CAR"]
    frame = wcs_to_celestial_frame(w)
    crab = SkyCoord(ra=83.633 * u.deg, dec=22.0145 * u.deg)
    print(frame)
    print(crab.transform_to(frame))
```

```text
<Galactic Frame>
<SkyCoord (Galactic): (l, b) in deg
    (184.55741631, -5.78442196)>
```

A `match` tells the five apart where a program needs one of them, for `celestial_frame_to_wcs`, say:
`case Galactic() as galactic:`. The five are all this function gives, now and in later releases, so
such a `match` needs no `case _`. A system without two axes on the sky raises `ValueError`, and so
do axes on the Earth, where AstroPy gives `ITRS`, or on a planet.

## One image over another

`pixel_to_pixel(first, second, x, y)` gives the pixels of the image `second` describes that show the
sky at pixels `(x, y)` of `first`, whatever their frames, scales and distortions: what aligning or
subtracting two images starts from. It takes numbers or arrays, counted from 0.

`celestial_frame_to_wcs(frame, projection="TAN")` starts a system for an image in a frame, `ICRS()`,
`FK5(...)`, `FK4(...)`, `FK4NoETerms(...)` or `Galactic()`: it sets `CTYPE`, `RADESYS` and `EQUINOX`,
and leaves the scale and the reference point to fill in.

## Fitting a system to stars

An image without a WCS gets one from stars whose positions are known: find their pixels, match them
to a catalog, and give both to `fit_wcs_from_points`.

```python
from astrobaryon import units as u
from astrobaryon.coordinates import Galactic, SkyCoord
from astrobaryon.wcs.utils import celestial_frame_to_wcs, fit_wcs_from_points, pixel_to_pixel


def main() -> Raises[None, ValueError]:
    # Five stars of the Pleiades: where a camera saw them, and where they are.
    x = Array([1021.4, 640.2, 305.9, 1410.8, 233.1])
    y = Array([512.6, 498.1, 420.7, 815.3, 803.5])
    ra = Array([56.8711, 57.2906, 57.6586, 56.4419, 57.7383]) * u.deg
    dec = Array([24.1051, 24.0534, 23.9322, 24.4672, 24.3541]) * u.deg
    w = fit_wcs_from_points((x.copy(), y.copy()), SkyCoord(ra=ra, dec=dec))
    centre = w.pixel_to_world(800.0, 600.0)
    print(f"{centre.ra.degree:.4f} {centre.dec.degree:.4f}")

    galactic = celestial_frame_to_wcs(Galactic())
    galactic.wcs.crval = Array([166.6, -23.5])
    galactic.wcs.crpix = Array([500.5, 500.5])
    galactic.wcs.cdelt = Array([-0.001, 0.001])
    i, j = pixel_to_pixel(w, galactic, 800.0, 600.0)
    print(f"{i:.2f} {j:.2f}")
```

It prints what AstroPy 8.0.3 prints:

```text
57.1150 24.1790
322.36 748.87
```

`fit_wcs_from_points(xy, world_coords, proj_point="center", projection="TAN", sip_degree=None)`
fits the matrix and the reference pixel by least squares, in the frame of the positions: ICRS, FK5,
FK4, FK4 without its E-terms, or Galactic. Count the pixels from 0, as the fitted system's own
methods do.

- `proj_point` is where the projection touches the sky: the middle of the positions, or a `SkyCoord`.
- `projection` is a three-letter code, or a `WCS` to start from, whose projection and matrix are the
  first guess. A code starts from a degree a pixel, which `TAN` and `STG` can map; the projections
  that end at an edge, such as `SIN`, `ARC` and `ZEA`, raise `ValueError`, "Residuals are not finite
  in the initial point.", as in AstroPy, unless they get a `WCS` with about the right scale. Give a
  `WCS` by name, `projection=w`, or after a `proj_point` that is a `SkyCoord`.
- `sip_degree` fits SIP polynomials of that degree too, which take at least as many stars as they
  have terms: 6 for degree 2 and 10 for degree 3.

Three stars that are not in a line fix a system; give more to average their errors. One star alone,
stars all in one row or column of pixels, and a pixel or position that is NaN, infinite or past 2⁵³
raise `ValueError`, with AstroPy's message where it has one.

The arrays go into the pair `(x, y)` and are gone after the call; pass copies, as above, to keep
them.

## Distortion

A camera's optics bend the image, so its pixels do not sit exactly where the projection puts
them. The SIP convention (Shupe and others, 2005) describes the bend as two polynomials in the
pixel's offset `(u, v)` from `CRPIX`: the pixel moves by `A(u, v)` along the first axis and
`B(u, v)` along the second, to the focal plane, where the linear step and the projection take
over. A header carries them as `A_ORDER` and the cards `A_p_q`, the coefficient of `u**p *
v**q`, and the same for `B`, with `-SIP` after the projection in `CTYPEi`; it may add the
inverse polynomials `AP` and `BP`. `WCS(header)` reads them into `w.sip`, a `Sip` with AstroPy's
fields `a`, `b`, `ap`, `bp` and `crpix`, and `Sip(a, b, ap, bp, crpix)` makes one by hand.
`a_order`, `b_order`, `ap_order` and `bp_order` are the orders of the four polynomials, 0 for one
it does not have. A header with an order above 99 raises `ValueError`.

| Method | Does |
| --- | --- |
| `w.all_pix2world(x, y, origin)` | Moves the pixels by `A` and `B`, then maps them to the sky |
| `w.all_world2pix(first, second, origin)` | Finds the pixels that `A` and `B` move onto the world coordinates' focal-plane points |
| `w.pix2foc(x, y, origin)` | The focal-plane points of pixels, counted from `origin` |
| `w.sip_pix2foc(x, y, origin)`, `w.sip.pix2foc` | The same, as offsets from `CRPIX` |
| `w.sip_foc2pix(u, v, origin)`, `w.sip.foc2pix` | Offsets from `CRPIX` back to pixels through `AP` and `BP` |

The polynomials are evaluated in the order of AstroPy's own `sip.c`, so these have AstroPy's
bits. `all_world2pix` inverts `A` and `B` by AstroPy's iteration: start at the focal-plane point
and subtract the difference between the guess's focal-plane point and the target, all points
together, until every step is smaller than `tolerance` (1e-4 pixels by default) or `maxiter`
(20) iterations have run. A point whose step grows is held back as AstroPy holds it, with
`adaptive` and `detect_divergence` as AstroPy's. Points that diverge, or still converge too
slowly at the end, raise `NoConvergence`, whose `best_solution_x` and `best_solution_y`,
`accuracy_x` and `accuracy_y`, `niter`, `slow_conv` and `divergent` are AstroPy's; `quiet=True`
returns the best pixels instead, and `world_to_pixel_values` always does, as AstroPy's does
after its warning.

### Lookup tables

The Hubble Space Telescope's images carry, beside the SIP polynomials, tables of shifts too fine for
a polynomial: a table for each axis, an image extension of the file whose values are pixels to move
by. The file names them in two pairs of cards, and `WCS(header, hdul)` reads both:

| Cards | Tables | Moves |
| --- | --- | --- |
| `D2IMDIS1`, `D2IMDIS2` | `D2IMARR` | The pixel first, for a detector whose columns and rows are not evenly spaced |
| `CPDIS1`, `CPDIS2` | `WCSDVARR` | The pixel after that by the camera's filter and optics, at the same point where SIP is evaluated and added to its shift |

```python
import fits
from astrobaryon.wcs import WCS


def main() -> Raises[None, OSError | KeyError | ValueError]:
    hdul = fits.open("tables.fits")
    w = WCS(hdul["SCI", 1].header, hdul)
    print(w.has_distortion)
    ra, dec = w.pixel_to_world_values(99.0, 89.0)
    print(f"{ra:.8f} {dec:.8f}")
    x, y = w.world_to_pixel_values(ra, dec)
    print(f"{x:.4f} {y:.4f}")
```

```text
True
150.09963741 2.20028030
99.0000 89.0000
```

A table has a value every few pixels, 64 for the Advanced Camera, and a shift between them is
the straight-line mean of the four around it, in the 32-bit arithmetic of AstroPy's `distortion.c`,
so `pix2foc` has AstroPy's bits. A pixel past the table's edge takes the edge's value.

- `minerr=0.05` leaves out a table whose largest shift, the card `CPERRi` or `D2IMERRi`, is smaller.
- **`WCS(header)` alone raises `ValueError` for a header with `CPDISi`**, as in AstroPy, and says
  how far the tables move a pixel. To go on without them, delete the cards `CPDIS1` and `CPDIS2`
  first. A header with `D2IMDISi` alone is read without them, also as in AstroPy.
- A table that is not in the file raises `KeyError`. A distortion of the same cards that is not
  `Lookup`, such as `Polynomial`, raises `ValueError`.
- `to_header()` leaves the tables out: it writes the system and, with `relax=True`, SIP. The older
  `AXISCORR` card, with one table for one axis, is read too.
- `Cutout2D` moves the tables with the corner of the cutout, so its pixels keep their places on the
  sky ([differences](#for-astropy-users)).

A table can also be made by hand, from a flat field's or a calibration star's shifts say, and set
on any `WCS` of two axes. `w.cpdis1` and `w.cpdis2` are the tables of `CPDISi`, `w.det2im1` and
`w.det2im2` those of `D2IMDISi`, each `None` without one:

```python
from astrobaryon.wcs import WCS, DistortionLookupTable


def main() -> Raises[None, ValueError]:
    w = WCS(naxis=2)
    shifts: Array[f32, 2] = Array([[0.0, 0.5], [0.0, 0.5]])
    table = DistortionLookupTable(shifts, (1.0, 1.0), (1.0, 1.0), (100.0, 100.0))
    print(table.get_offset(51.0, 1.0))
    w.cpdis1 = table
    x, y = w.pix2foc(Array([51.0, 101.0]), Array([1.0, 60.0]), 1)
    print(x)
    w.cpdis1 = None
    print(w.has_distortion)
```

```text
0.25
[ 51.25 101.5 ]
False
```

`DistortionLookupTable(data, crpix, crval, cdelt)` takes the shifts in pixels as an `Array[f32, 2]`,
a row for each row of the image, then three `(x, y)` pairs: the table's reference element, counted
from 1, the image pixel it stands for, counted from 1, and the pixels from one element to the next.
`get_offset(x, y)` is the shift at one 1-based pixel. A table without elements panics when it is
looked up, and a `WCS` of three axes with one raises `ValueError`.

### The distortion of survey cameras

Images from DECam, PTF and many other wide-field cameras, solved with SCAMP, carry the *TPV*
distortion instead: `RA---TPV` and `DEC--TPV`, with cards `PV1_m` and `PV2_m` for `m` from 0 to 39.
Older ones say `TAN` and have `PVi_5` or higher. `WCS(header)` reads both, and every method maps
through the distortion, `wcs_pix2world` too:

```python
import fits
from astrobaryon.wcs import WCS


def main() -> Raises[None, KeyError | ValueError]:
    header = fits.Header()
    header["CTYPE1"] = "RA---TPV"
    header["CTYPE2"] = "DEC--TPV"
    header["CRVAL1"] = 150.116
    header["CRVAL2"] = 2.2058
    header["CRPIX1"] = -3125.5
    header["CRPIX2"] = 6821.25
    header["CD1_2"] = 7.286e-5
    header["CD2_1"] = -7.285e-5
    header["PV1_1"] = 1.0129  # x
    header["PV1_7"] = 0.0082  # x**3
    header["PV2_1"] = 1.0087  # y
    header["PV2_7"] = 0.0071  # y**3
    w = WCS(header)
    ra, dec = w.pixel_to_world_values(1023.5, 2047.5)
    x, y = w.world_to_pixel_values(ra, dec)
    print(f"{ra:.8f} {dec:.8f} {x:.4f} {y:.4f}")
```

```text
149.76324212 1.90061294 1023.5000 2047.5000
```

The polynomials bend the plane between the matrix and the projection, in degrees. With `x` and `y`
the plane's coordinates and `r` their distance from the reference point, `PV1_m` multiplies, from
`m` = 0: 1, x, y, r, x², xy, y², x³, x²y, xy², y³, r³, and so on to y⁷ and r⁷; `PV2_m` multiplies
the same with `x` and `y` exchanged. A term without a card is 0. The way back is found by Newton's
method, and is NaN where the polynomials reach no point, as they may far outside the image.

- `w.wcs.ctype` then says `RA---TAN` and `DEC--TAN` and `get_pv()` is empty, as in AstroPy, and
  `to_header` writes `TPV` and its cards again. `has_distortion` stays False: it is about SIP and
  lookup tables.
- With SIP cards too, `CTYPEi` decides, as in AstroPy: `TAN-SIP` uses SIP alone, `TPV` or `TAN`
  uses TPV alone, and `TPV-SIP` uses both.
- Three kinds of header raise `ValueError` when points are mapped, because AstroPy reads them
  otherwise than the convention does. Without `PV1_1` or `PV2_1` the convention takes 1, and
  AstroPy 0, which puts the image on a line. With the matrix in `PCi_j` and `CDELTi` the convention
  bends degrees, and AstroPy pixels. With the latitude first AstroPy exchanges the two axes. SCAMP
  writes none of them.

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
Mapping pixels makes one pass over the arrays, 256 points at a time so that a release build computes
their sines and arctangents [eight at once](array-functions.md#in-loops), and on every core from
2,000 points on: a million pixels to the sky take 0.06 s on one core and 0.03 on four, and back the
same, where AstroPy takes 0.10 and 0.11. The points of a spectrum or a cube go the same way: a
million of a cube's take 0.12 s on one core and 0.06 on four, where AstroPy takes 0.13. A few points
cost about 0.2 to 1 µs each. A SIP distortion adds its polynomials once per point to the sky, and
once per point and step of the iteration back, and so does a lookup table its four values: a million
pixels of an image of Hubble's Advanced Camera, with SIP and three tables, take 0.12 s to the sky
and 0.51 back on one core, where AstroPy takes 0.25 and 0.78.

## Writing a header

`w.to_header(relax=False, key=None)` gives the system's cards as a `fits.Header`, the cards AstroPy's
`to_header` writes, in its order, so the header reads back in AstroPy as the same system:

```python
import fits
from astrobaryon.wcs import WCS


def main() -> Raises[None, KeyError | ValueError]:
    w = WCS(naxis=2)
    w.wcs.ctype = ["RA---TAN", "DEC--TAN"]
    w.wcs.crpix = Array([50.5, 50.5])
    w.wcs.crval = Array([150.1, 2.2])
    w.wcs.cdelt = Array([-0.0002, 0.0002])
    header = w.to_header()
    latpole: float = header["LATPOLE"]
    print(header.keys())
    print(latpole)
```

- **The cards:** `WCSAXES`, `CRPIXi`, each `PCi_j` that differs from the identity's, `CDELTi`,
  `CUNITi` and `CTYPEi` where set, `CRVALi`, `PVi_m`, `LONPOLE` for celestial axes, `LATPOLE`,
  `CNAMEi` and `WCSNAME` where set, `MJDREF`, `DATE-OBS` and `MJD-OBS` when the date of the
  observation is known, then `RADESYS` and `EQUINOX` for equatorial and ecliptic axes, and the
  observer's cards where set. `MJDREF` is always 0: a `WCS` does not hold the reference time of the
  header it was read from.
- **The date of the observation** is `w.wcs.dateobs`, text, and `w.wcs.mjdobs`, a Modified Julian
  Date, from the header's `DATE-OBS` and `MJD-OBS`. When the header has one of them, the other is
  made from it, as in AstroPy, and `DATE-OBS` in the old form `10/01/98` becomes `1998-01-10`, and
  `2026-01-10 03:04`, without seconds, `2026-01-10T03:04:00.0`. Set either on a system of your own
  to have it written. The dates of the start, middle and end of an exposure, `DATE-BEG`, `DATE-AVG`
  and `DATE-END`, and `TIMESYS` are not kept.
- **What the system uses is written.** A `CD` matrix becomes `PCi_j` with `CDELTi` 1, celestial
  axes are in degrees, `LONPOLE` and `LATPOLE` are the pole the transformation uses, and
  `RADESYS` and `EQUINOX` take paper II's defaults: ICRS without an equinox, FK4 before 1984 and
  FK5 after, an equinox of 1950 for FK4 and 2000 for FK5. ICRS has no equinox, so none is
  written with it.
- **A number that is not finite raises `ValueError`**, as does text that is not printable ASCII: no
  card can hold them, and a header with damaged bytes can give both. AstroPy writes `INF.0` as text.
- **`relax=True`** adds the SIP cards, `A_ORDER` and each `A_p_q` that is not 0, then `B`, `AP`
  and `BP`, and writes `-SIP` after each celestial `CTYPEi`; without it, a header has neither,
  as in AstroPy.
- **Values are written whole**, each float as the shortest text that reads back as the same
  number, where AstroPy rounds to 14 significant digits; the comments are Baryon's own words
  (the chief designer, card 203). The values agree with AstroPy's to 12 significant digits,
  and AstroPy reads every header the tests write back to the same world coordinates, to the
  bit.

## The observer and the projection

An image of the Sun or of a planet says in its header how large the body is and where it was seen
from. `w.wcs.aux` holds that, and `w.wcs.cel` the map projection and how it lies on the sky:

```python
import fits
from astrobaryon.wcs import WCS


def main() -> Raises[None, KeyError | ValueError]:
    header = fits.Header()
    header["CTYPE1"] = "HPLN-TAN"
    header["CTYPE2"] = "HPLT-TAN"
    header["CUNIT1"] = "arcsec"
    header["CUNIT2"] = "arcsec"
    header["CRVAL2"] = 900.0
    header["RSUN_REF"] = 695700000.0
    header["DSUN_OBS"] = 151000000000.0
    w = WCS(header)
    radius = w.wcs.aux.rsun_ref
    distance = w.wcs.aux.dsun_obs
    if radius is not None and distance is not None:
        print(f"the Sun's radius is {radius / distance * 206264.806:.1f} arcseconds")
    print(w.wcs.aux.hgln_obs)
    cel = w.wcs.cel
    print(cel.prj.name, cel.prj.conformal, cel.ref)
    x, y = cel.prj.prjs2x(Array([0.0, 45.0]), Array([89.0, 89.0]))
    print(x, y)
```

It prints:

```text
the Sun's radius is 950.3 arcseconds
None
gnomonic False [  0.     0.25 180.     0.25]
[0.         0.70717859] [-1.00010155 -0.70717859]
```

- **`w.wcs.aux`** is an `Auxprm`: `rsun_ref`, `dsun_obs`, `crln_obs`, `hgln_obs` and `hglt_obs` for
  the Sun, and `a_radius`, `b_radius`, `c_radius`, `blon_obs`, `blat_obs` and `bdis_obs` for another
  body, metres and degrees. Each is `None` without its card or when the card holds no number,
  can be set, and is written by `to_header()`.
- **`w.wcs.cel`** is a `Celprm`: `ref`, the reference point with the `LONPOLE` and `LATPOLE` in use;
  `euler`, the angles of the turn from the map's sphere to the sky's; and `prj`. It is worked out
  each time and is a copy, so changing it does not change `w`. A system without axes on the sky
  gives an empty one, whose `latpreq` is -1.
- **`Prjprm`** is a projection alone: `prj = Prjprm()` and `prj.code = "ZEA"`. `prjx2s(x, y)` goes
  from the plane to the map's own sphere and `prjs2x(phi, theta)` back, NaN off the map. `name`,
  `category`, `equiareal`, `conformal`, `global_projection`, `divergent` and `simplezen` say what
  kind of map it is, `get_pvi` and `set_pvi` hold its parameters, and `phi0`, `theta0` and `r0` move
  its origin and scale it.

## For AstroPy users

| AstroPy | AstroBaryon | Differences |
| --- | --- | --- |
| `from astropy.wcs import WCS` | `from astrobaryon.wcs import WCS` | None |
| `WCS(header)`, `WCS(header, naxis=2)`, `WCS(naxis=2)` | The same | `pixel_shape` is None for more, and `naxis=2` gives the two axes' where AstroPy gives every axis's |
| `w.celestial`, `w.sub([1, 2])`, `w.sub(2)` | The same | No `WCSSUB_` flags; `celestial` without celestial axes raises `ValueError`, where AstroPy gives a system of no axes |
| `w[10:50, 20:80]`, `w[::2, ::2]`, `w.slice(view, numpy_order=True)` | The same | No `...` or bound that is not whole. A step below 0 raises `ValueError`, not `NotImplementedError` |
| `w.dropaxis(2)`, `w.swapaxes(0, 1)`, `w.reorient_celestial_first()` | The same | An axis there is not raises `ValueError`, not `IndexError`; so do dropping the only axis and having none to put first, where AstroPy gives a system of no axes |
| `w.world_to_array_index(c)`, `w.array_index_to_world(i, j)` and the `_values` | The same | The indices are `int`, or arrays of them; one, two or three axes |
| `w.has_spectral`, `w.is_spectral` | The same | AstroPy says False until it has set the system up, as `has_celestial` or a mapped point does |
| `w.spectral` | The same | Without a spectral axis it raises `ValueError`, where AstroPy gives a system of no axes |
| `w.wcs_pix2world(points, 0)` | The same | The wrong number of columns or coordinates raises `ValueError`, where AstroPy sometimes raises `TypeError` |
| `ENER` in eV | The same | The exact electronvolt of the SI, where wcslib's is a part in 10 million lower |
| `w.wcs.crval = [150.1, 2.2]` | `w.wcs.crval = Array([150.1, 2.2])` | An array, not a list |
| `print(w)`, `repr(w)` | `print(w)`, `f"{w!r}"` | The same text, but a system filled in by hand shows `CUNIT` as it was set, where AstroPy writes `deg` once it has mapped a point |
| `w.array_shape = (rows, columns)` | `w.pixel_shape = (columns, rows)` | `array_shape` is only read |
| `w.wcs.cd` before it is set | NaN entries | AstroPy raises `AttributeError`; `has_cd()` is the same |
| `w.pixel_to_world_values(x, y)` and the rest | The same | Within a few rounding errors of wcslib's, not to the bit |
| `InvalidTransformError`, `SingularMatrixError` and the other wcslib errors | `ValueError` | The same messages, but for an ill-conditioned pole, which says only that |
| `w.wcs.set()` | Not needed | The system is made ready at each call, so `lonpole` and `latpole` keep what was set. After reading a header, or `set()`, AstroPy's hold the values it uses, such as 180 and `CRVAL2` for `TAN`; `w.to_header()` gives these |
| `proj_plane_pixel_scales`, `proj_plane_pixel_area` | The same | Bit for bit |
| `is_proj_plane_distorted`, `non_celestial_pixel_scales` | The same | |
| `local_partial_pixel_derivatives(w, x, y, normalize_by_world=True)` | The same | |
| `pixel_to_pixel(first, second, x, y)` | The same | Celestial systems only; AstroPy's also takes linear ones |
| `celestial_frame_to_wcs(frame, projection)` | The same | Not from ITRS and planetary frames, which take keywords not built |
| `wcs_to_celestial_frame(w)` | The same | One of five classes, told apart with `match`; an equinox prints as `J2000.000` where AstroPy writes `2000.0`; ITRS and planetary frames raise `ValueError` |
| `fit_wcs_from_points((x, y), stars, ...)` | The same | Within 4e-11 degrees. AstroPy's documentation counts the pixels from 1, but its fit counts them from 0, and so does this one |
| `w.sip`, `Sip(a, b, ap, bp, crpix)`, `pix2foc`, `sip_pix2foc`, `sip_foc2pix` | The same | Bit for bit; `InvalidTransformError` is `ValueError` |
| `all_world2pix(world, origin)` on an N by 2 array | `all_world2pix(first, second, origin)` | Two arrays, as everywhere here |
| `NoConvergence`'s `best_solution`, `accuracy` (N by 2) | `best_solution_x` and `_y`, `accuracy_x` and `_y` | Two arrays each; `slow_conv` and `divergent` empty lists where AstroPy gives None |
| `TPV`, and `TAN` with `PVi_5` or higher | The same | Not without `PVi_1`, with `CDELTi` other than 1 or with the latitude first |
| The plate solution of a Digitized Sky Survey image | The same positions | AstroPy keeps the polynomial inside wcslib; here it is `w.sip`, so `wcs_pix2world` and `to_header()` leave it out as they do any distortion, and `all_pix2world` and `to_header(relax=True)` hold it |
| `Cutout2D` of an image with lookup tables | The cutout's pixels keep their positions | AstroPy moves `CRPIX` and SIP and leaves the tables where they were, so a cutout's pixels take the shifts of others, wrong by up to twice the tables' size |
| `WCS(header, hdul)`, `minerr=` | The same, from an open `HDUList` | |
| `DistortionLookupTable(...)`, `w.cpdis1`, `w.cpdis2`, `w.det2im1`, `w.det2im2` | The same | `data` is an `Array[f32, 2]`, as AstroPy's must be |
| `minerr` above `CPERRi` | The table is left out | AstroPy raises `ValueError` or `MemoryError`: it leaves the cards to wcslib, which refuses them |
| One `D2IMDISi` table without the other | `all_world2pix` goes back through it | AstroPy's `has_distortion` asks for both, so its way back leaves the one out |
| `w.pixel_to_world(x_array, y_array)` | The same | None; `.each()` gives a list |
| `w.world_to_pixel(c)`, `pixel_to_skycoord`, `skycoord_to_pixel` | The same | One `SkyCoord`, one of many or a list; frames ITRS and planetary not built |
| `w.pixel_to_world(...)` without celestial axes | `ValueError` | AstroPy gives plain numbers; `pixel_to_world_values` does that here |
| A CAR, CEA, MER or AIT map centred within 0.01 degrees of the south pole | The right longitudes | wcslib loses digits there: 7e-8 degrees at 1e-4 from the pole, 90 degrees at 1e-7 |
| `w.to_header(relax)` | The same | Values written whole, not to 14 digits; Baryon's own comments |
| `WCS(header, key="A")`, `add_stokes_axis_to_wcs(w, 2)` | The same | A new axis has the size 0, not `None`, in `print(w)`; a `WCS` with a distortion takes none |
| `HighLevelWCSWrapper`, `high_level_objects_to_values`, `values_to_high_level_objects`, from `astropy.wcs.wcsapi` | The same, from `astrobaryon.wcs` | Two axes on the sky; the values come as a tuple, not a list |
| `validate(source)` | The same | [Some faults](#checking-a-files-coordinates) are told in other words or not |
| `find_all_wcs(header)` | The same | Each keeps the header's SIP distortion, as `WCS(header, key=...)` does in both; AstroPy leaves it out here. No `relax`, `keysel` and `fix` |
| `from astropy.wcs.wcsapi.utils import wcs_info_str` | `from astrobaryon.wcs import wcs_info_str` | |
| `w.world_axis_physical_types` and its kin | The same | A longitude without its latitude has a correlation matrix, where AstroPy raises an error |
| `w.calc_footprint()`, `w.calc_footprint(header)`, `axes=`, `undistort=`, `center=` | The same | Without a size a `ValueError`, where AstroPy warns and gives `None` |
| `w.wcs.dateobs`, `w.wcs.mjdobs` | The same | |
| `w.wcs.aux`, `Auxprm` | The same | A latitude `hglt_obs` without a longitude is written too, where AstroPy leaves it out |
| `w.wcs.cel`, `Celprm()` | The same | Made ready by itself, where AstroPy's is empty until `w.wcs.set()`. No reference point other than the projection's own, and no `offset` |
| `Prjprm()`, `prjx2s`, `prjs2x` | The same | Two arrays of one dimension. `name` and the like answer before `set()`. No `bounds`, `m`, `n` and `w`, wcslib's own working numbers. `COD` with an `r0` other than 180 / pi scales as the others do, where wcslib mixes degrees into it, and `PCO` maps the points of `x` 0, where wcslib gives NaN |
| `w.footprint_contains(coord)` | The same | `coord.contained_by(w)` is not built |
| `w.proj_plane_pixel_scales()`, `w.proj_plane_pixel_area()` | The same | One quantity of two lengths, where AstroPy gives a list of two; `ValueError` without celestial axes, and the first for a cube |

## Validation

`crates/driver/tests/build/wcs.rs` checks `astrobaryon.wcs` against 180 random systems that
`tests/fixtures/wcs/record.py` recorded with AstroPy 8.0.3, 20 for each projection, on equatorial,
Galactic and ecliptic axes in either order, with `CD` or `PC` and `CDELT`, reference values
anywhere on the sky and `LONPOLE`, `LATPOLE` and CEA's lambda in some cases. The world coordinates
of 40 pixels each agree within 1e-11 degrees, and the pixels they map back to within 1e-9 pixels;
the largest differences seen are 2e-12 degrees and 6e-11 pixels, a few rounding errors where
AstroPy's wcslib and AstroBaryon order their arithmetic differently. Maps centred from 0.001 to
1e-10 degrees from either pole agree with a 40-digit calculation within 2e-12 degrees. Points
outside a projection's domain are NaN in both. The pixel scales and areas have AstroPy's bits. Four
FITS headers, with `CD`, `PC`, `CROTA2` and `PV` cards, read to the same results as AstroPy's to
nine decimals, and the errors and the page's example are checked too. `tests/fixtures/wcs/cards.py`
wrote 42 more headers with the older and unusual cards listed under [Making a
system](#making-a-system), which read to AstroPy's world coordinates, poles and frames to nine
decimals. `tests/fixtures/wcs/plates.py` wrote six headers with the plate solution of a survey
image, which read to AstroPy's reference pixels, frames and world coordinates to ten decimals, and
so does the survey image that ships with AstroPy, to nine.

Outside the tests, 13,000 random headers were compared with AstroPy 8.0.3: 22 projections with
either axis flipped or both, the axes swapped, turned images and references at the poles and across
0h, 28 points each from the centre to far off the map. The numbers agree to rounding and the same
points have none, apart from those on an edge ([Mapping points](#mapping-points)) and two cases
where wcslib is less exact: MOL within 1e-7° of a pole and PCO on its equator, its central meridian
and its poles, where AstroPy is up to 1e-4° off or gives NaN.

`tests/fixtures/wcs/sip.py` wrote 60 TAN-SIP headers to `sip.fits`, with `A` and `B` of order 2
to 5, `AP` and `BP` in two of three, and every sixth distortion a hundred times stronger, and
recorded what AstroPy makes of 30 pixels each. `pix2foc`, `sip_pix2foc` and `sip_foc2pix` agree
to the bit; `all_pix2world` within 1e-11 degrees; `all_world2pix` within 1e-8 pixels (the
largest difference seen is 1.6e-9: the iteration stops 1e-4 pixels from the true pixel, and its
start, `wcs_world2pix`, differs from AstroPy's in the last bits). The seven systems for which
AstroPy raises `NoConvergence` raise it here after the same iterations, for the same divergent
and slow points. The chief designer approved the 1e-8-pixel bound (2026-12-20).

`tests/fixtures/wcs/skycoords.py` recorded AstroPy's `SkyCoord` results for the four headers,
the first SIP system and an FK5 system with `EQUINOX` 1990 and no `RADESYS`: frames, three
positions, a position's pixel from ICRS, Galactic and FK5 at J1975, and `pixel_to_skycoord` and
`skycoord_to_pixel` from origin 1. They print the same to nine decimals.

`tests/fixtures/wcs/to_header.py` wrote 39 headers to `to_header.fits`, every projection on
equatorial and Galactic axes, `PC`, `CD` and `CROTA2` matrices, latitude axes first, ecliptic
axes, frames and equinoxes given, defaulted or both, given poles, linear axes and SIP, and
recorded the cards AstroPy's `to_header` writes for each, with `relax=True` too for SIP.
`to_header` writes the same keywords in the same order, with the same values to 12 significant
digits.

`tests/fixtures/wcs_fit/generate.py` made eight images of 12 to 40 stars, with systems on ICRS,
FK5, FK4 and Galactic axes, turned any way, two with distortions, and recorded AstroPy's fit to
each. The fitted systems put three pixels within 4e-11 degrees of where AstroPy's do. The pixels of
images in five frames, seen in each of the others, agree within 2e-10 pixels.

`tests/fixtures/sky_guide/tpv.byn` prints the same text here and in AstroPy 8.0.3: five pixels of a
detector through a cubic TPV distortion and through one of all 40 terms, by both names and beside
SIP cards, to ten decimals of a degree, the pixels they map back to, positions up to 110 degrees
from the image, a footprint, and what `to_header` writes.

`tests/fixtures/sky_guide/cubes.byn` does the same for headers of 3 and 4 axes, with turned, `CD`
and `CROTA2` matrices, and for solar images in each unit of angle, and `spectra.byn` for spectra in
20 types and units and the points of cubes. `projections.byn` maps pixels across
and past each map of the parameterized and all-sky projections, and places on the whole sky back.
`wcs_headers.byn` reads headers with axes on the sky that name no projection, with more axes than
`NAXIS` says, and pixels off a HEALPix map. `tests/fixtures/wcs/tables.py` wrote nine headers with
lookup tables of every kind, transposed, offset and of one axis, and `tables.byn` maps pixels on,
between and past their values both ways. Once, on 2026-12-24, 3,000 pixels of each of AstroPy's
three sample files with tables, two of them from Hubble, were mapped too: `pix2foc` agrees to all 9
decimals written, the sky within 1e-11 degrees and the pixels back to all 6.

Two more comparisons were made once, on 2026-12-24, with AstroPy 8.0.3. Of the 84 headers of its
packaged test data that describe a system, 63 give the same positions of 81 pixels within 2e-11
degrees, and the pixels back within 6e-8. AstroPy and Baryon both refuse five; six are of
projections not built; in six with a SIP distortion a single point comes back up to 7e-5 pixels from
the same point of an array, as in AstroPy, whose iteration goes on until every point is found; three
have AstroPy raise an `IndexError`; and one is an image of the Digitized Sky Survey, whose
polynomial is in `w.sip` here, so `all_pix2world` agrees and `wcs_pix2world` leaves the polynomial
out. Of 6,380 random headers, 220 for each of 29 kinds of projection, distortion, cube, spectrum and
linear system, all agree within 5e-10 degrees and 1e-6 pixels but those of the slant `SIN` and
`NCP`: there AstroPy's own pixels come back up to 1.3e-4 pixels off, and Baryon's within 4e-9.
Arrays of 200,000 points give the same bits on one core and on four, and the bits of single points.

`tests/fixtures/wcs/slices.py` had AstroPy cut 13 images, nine of them with lookup tables, and a cube
14 and 5 ways each, with steps, bounds from the end and bounds past it; the sizes, the keywords and
the places of the pixels are the same to ten decimals. `tests/fixtures/wcs/planes.py` had it take
planes, spectra and cubes out of a cube, a map of four axes and a cube whose first axis is the
spectrum, 38 ways: the kinds of axes, the units and the places are the same.

`tests/fixtures/wcs/indices.py` had AstroPy name the axes of 43 systems, drop and swap those of
images and a cube, and turn places a little under half a pixel from the middles of pixels into array
indices; every line is the same, the coordinates to ten decimals.

## Checking a file's coordinates

`validate` says what reading the coordinates of a FITS file had to repair or fill in, and why a
system can't be used if it can't. It takes a file's name or an open file's HDUs:

```python
import fits
from astrobaryon.wcs import validate


def main() -> Raises[None, KeyError]:
    header = fits.Header()
    header["CTYPE1"] = "RA---TAN"
    header["CTYPE2"] = "DEC--TAN"
    header["CUNIT1"] = "DEGREES"
    header["CUNIT2"] = "deg"
    header["DATE-OBS"] = "15/02/98"
    hdu = fits.ImageHDU(Array.zeros((4, 4)), header, name="SCI")
    report = validate(fits.HDUList([fits.PrimaryHDU(), hdu]))
    print(report)
    for system in report[1]:
        print(len(system), "issues")
```

```text
HDU 1 (SCI):
  WCS key ' ':
    - 'datfix' made the change 'Set MJD-OBS to 50859.000000 from DATE-
      OBS.
      Changed DATE-OBS from '15/02/98' to '1998-02-15''.
    - 'unitfix' made the change 'Changed units:
        'DEGREES' -> 'deg'.
2 issues
```

`report[1]` is the second HDU's report, with one report for each coordinate system it has, and each
of those holds its issues as texts. `datfix` looks at the dates of the observation, of its start,
middle and end, and at the date times count from; `unitfix` at units that are not written as the
standard says; `celfix` at the axes on the sky.

The dates, units and mismatched axes are told in AstroPy's words, the odd last quotation mark of
`unitfix` included. These differ:

- A unit or a number that can't be read, a matrix that can't be turned round and a projection that
  isn't built yet are told in the words of the error `WCS` raises, and AstroPy cuts the last letter
  off some of its own, "Ill-conditioned coordinate transformation parameter".
- A velocity axis in the older form `VELO-LSR`, `OBSGEO-X` without `OBSGEO-L`, and `PC1-1` for
  `PC1_1` are not reported.
- `MJDREFI` without `MJDREFF` gives the date it names, where AstroPy says 1858-11-17.
- A day of 0, such as `MJD-AVG = 0.0`, counts as none. AstroPy leaves out what it found in the other
  dates of such a header.
- A date without a time is midnight. AstroPy adds the time of the header's date before it.
- A month that does not exist, `1998-13-45`, is an invalid date, where AstroPy counts on into the
  next year.
- A time without its seconds, `2011-02-15T10:20`, is an invalid date, where AstroPy says that its
  time is invalid.
- A unit that needs a repair, `CUNIT1 = 'ARCSECS'`, is not told on an axis that has no `CTYPE`.

`tests/fixtures/wcs/validate.py` had AstroPy report on 20 headers with one fault or several; every
line is the same.

## Coming

Row 3.32 of the [roadmap](../../ROADMAP.md) holds the rest of the standard, and of AstroPy's `WCS`:
`SpectralCoord` from `pixel_to_world`, spectral axes such
as `WAVE-LOG`, `FREQ-W2F` and the grism's `WAVE-GRA` and `WAVE-GRI`, the projections AZP, SZP, AIR,
TSC, CSC, QSC and XPH and the older GLS, a projection's reference point moved by `PVi_1` and `PVi_2`
of the longitude, and the distortion paper's polynomials and its tables after the matrix, `CQDISi`.
