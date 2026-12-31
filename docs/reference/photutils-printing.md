# How Photutils-Baryon's classes print

`print(value)` writes Photutils 3.2.0's text for the classes below, so a script moved to Baryon
shows what it showed before (roadmap 4.7.62 and 4.7.103). It is short whatever the image's size: a
catalog of 100,000 sources prints three lines.

```python
from photutils.aperture import CircularAperture
from photutils.segmentation import SegmentationImage


def main() -> Raises[None, ValueError]:
    labels: Array[int, 2] = Array.zeros((40, 60), int)
    labels[10, 10] = 1
    labels[20, 20] = 2
    print(SegmentationImage(labels))
    stars = CircularAperture([(50.0, 50.0), (20.25, 110.0)], r=5.0)
    print(stars)
    print([stars])
```

It prints:

```text
<photutils.segmentation.SegmentationImage>
shape: (40, 60)
n_labels: 2
labels: [1 2]
<photutils.aperture.CircularAperture>
positions: [[ 50.  ,  50.  ],
            [ 20.25, 110.  ]]
r: 5.0
[CircularAperture([[ 50.  ,  50.  ],
                  [ 20.25, 110.  ]], r=5.0)]
```

The last form, Python's `repr`, is what a list, a field of another class and `f"{stars!r}"` show
([how a class prints](structs.md#how-a-class-prints-__str__-and-__repr__)). It is the call that
would make the value, or, in angle brackets, a summary of one that no short call can make:
`[<SegmentationImage(shape=(40, 60), n_labels=2)>]`.

| Class | `print` writes |
| --- | --- |
| The nine apertures on pixels and the nine on the sky | The class, the positions and each size with its unit |
| `ApertureStats`, `SourceCatalog` | How many positions or sources there are, and the catalog's labels |
| `AperturePhotometry` | `method`, `subpixels` and `mask_method` |
| `SegmentationImage`, `Segment` | The shape and the labels; the label, the slices and the area |
| `Background2D`, `LocalBackground`, the nine estimators, `ImageDepth`, `DAOStarFinder`, `IRAFStarFinder`, `StarFinder`, `SourceFinder`, `SourceGrouper`, `PSFPhotometry`, `IterativePSFPhotometry` | The settings, a line each |
| `RadialProfile`, `CurveOfGrowth`, `EllipticalCurveOfGrowth`, `EnsquaredCurveOfGrowth` | The centre, how many radii there are and whether it is normalized |
| `SourceGroups`, `CutoutImage`, `STDPSFGrid` | How many stars and groups; the position, both shapes and the mode; what the file holds |
| The nine PSF and PRF models, `ImagePSF`, `GriddedPSFModel` | `<CircularGaussianPRF(flux=1., x_0=0., y_0=0., fwhm=2.7)>` |
| `EllipseGeometry`, `EllipseSample` | The ellipse and how it is sampled, a line each |
| `Isophote`, `IsophoteList` | Their [table](photutils-isophote.md#isophote-and-isophotelist); on one line, the ellipse, or how many isophotes there are and between which axes |
| The windows of `photutils.psf_matching` | Their settings, a line each |

To read a value in a program, use the property, `stars.positions` or `segm.n_labels`, not the text.

## For Photutils users

| Photutils | Baryon |
| --- | --- |
| One aperture made from one pair: `positions: [50., 50.]` | `positions: [[50., 50.]]`: positions are always one row each |
| `theta: 20.0 deg` of an aperture on pixels, turned by degrees | `theta: 0.3490658503988659 rad`: angles on pixels are kept in radians |
| `r: 1.0 arcmin` of an aperture on the sky | `r: 60.0 arcsec`: sizes are kept in arcseconds and angles in degrees |
| `print(model)` of a PSF model: a table of its parameters | The line that `repr(model)` writes in Photutils |
| `position: (20, 20)` of a cutout at whole numbers | `position: (20.0, 20.0)`: positions are floats |
| `n_threads`, `n_processes` and `progress_bar` | Not written: they are not options here |
| `STDPSF: name.fits`, a line of `STDPSFGrid` | Not written: the grid does not keep the file's name |
| `Background2D`'s masks, clipper, estimators and interpolator | Not written: they are used once and not kept |

## Validation

`crates/driver/tests/build/photutils_small.rs` compares one or more of nearly every class above,
by `print` and in a list, with the text that `tests/fixtures/photutils_prints/record.py` recorded
from Photutils 3.2.0. The recorder runs the same program in Python and changes only what the table
names.
