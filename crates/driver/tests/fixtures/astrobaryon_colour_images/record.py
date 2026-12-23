"""Records AstroPy 8.0.3's colour images for `colour.byn` to check AstroBaryon's against, in
`colour.txt` (roadmap 4.2.10.4).

Run with AstroPy 8.0.3 and NumPy 2.5.5 on Baryon's correctly rounded functions:
`../rounded/README.md` gives the variables to set. Each line is one case, its parts split by
" ; ": the kind of case, then its inputs, then AstroPy's result. A float is Python's shortest text
for it, an image is its number of rows and its values row after row, and a colour image its bytes,
or `error` and AstroPy's message.
"""

import warnings
from pathlib import Path

import numpy as np
from astropy.visualization import (
    LogStretch,
    LuptonAsinhStretch,
    LuptonAsinhZscaleStretch,
    ManualInterval,
    MinMaxInterval,
    PercentileInterval,
    SqrtStretch,
    ZScaleInterval,
    make_lupton_rgb,
    make_rgb,
)
from astropy.visualization.lupton_rgb import AsinhMapping, AsinhZScaleMapping, LinearMapping


def words(values):
    """The numbers `values` as text, an image's rows first."""
    values = np.asarray(values)
    head = [str(values.shape[0])] if values.ndim == 2 else []
    return " ".join(head + [repr(float(v)) for v in values.ravel()])


def line(out, *parts):
    """Adds one case to `out`: each part is text or numbers."""
    out.append(" ; ".join(part if isinstance(part, str) else words(part) for part in parts))


def colours(call):
    """The bytes of the colour image `call` returns, or `error` and its message."""
    try:
        return " ".join(str(int(v)) for v in call().ravel())
    except ValueError as error:
        return "error " + str(error)


def bands(rng):
    """Three images of one part of the sky: noise about 0, a few stars, sometimes a NaN."""
    shape = (int(rng.integers(3, 8)), int(rng.integers(3, 8)))
    stars = np.where(rng.random(shape) < 0.3, 10.0 ** rng.uniform(0, 3, shape), 0.0)
    images = [rng.normal(0.5, 1.0, shape) + stars * rng.uniform(0.2, 1.5) for _ in range(3)]
    if rng.random() < 0.2:
        images[int(rng.integers(3))][0, 1] = np.nan
    if rng.random() < 0.1:
        images[0][1, 1] = np.inf
    return images


def basic_case(rng, out):
    """`make_rgb` with its defaults, one interval of each kind, and three of its own."""
    r, g, b = bands(rng)
    low, high = float(rng.uniform(-1, 1)), float(rng.uniform(2, 400))
    line(out, "rgb", r, g, b, [low, high],
         colours(lambda: make_rgb(r, g, b)),
         colours(lambda: make_rgb(r, g, b, interval=ManualInterval(low, high),
                                  stretch=SqrtStretch())),
         colours(lambda: make_rgb(r, g, b, interval=[
             ManualInterval(low, high), ManualInterval(), ManualInterval(vmax=high)],
             stretch=LogStretch())),
         colours(lambda: make_rgb(r, g, b, interval=PercentileInterval(90.0))))


def lupton_case(rng, out):
    """`make_lupton_rgb` with each way of saying what is black, and another stretch."""
    r, g, b = bands(rng)
    minimum = [float(v) for v in rng.uniform(-1, 1, 3)]
    stretch = float(rng.uniform(0.1, 60.0))
    q = float(rng.choice([0.0, rng.uniform(0.1, 20.0), 1e11], p=[0.1, 0.8, 0.1]))
    line(out, "lupton", r, g, b, minimum, [stretch, q],
         colours(lambda: make_lupton_rgb(r, g, b)),
         colours(lambda: make_lupton_rgb(r, g, b, minimum=minimum[0], stretch=stretch, Q=q)),
         colours(lambda: make_lupton_rgb(r, g, b, minimum=minimum, stretch=stretch, Q=q)),
         colours(lambda: make_lupton_rgb(r, g, b, interval=MinMaxInterval(),
                                         stretch_object=SqrtStretch())),
         colours(lambda: make_lupton_rgb(r, g, b, interval=[
             ManualInterval(), ManualInterval(minimum[1]), ManualInterval(minimum[2])],
             stretch=stretch, Q=q)),
         LuptonAsinhStretch(stretch, q)(r),
         colours(lambda: make_lupton_rgb(r, g, b, interval=ZScaleInterval(), stretch=stretch,
                                         Q=q)))


def mapping_case(rng, out):
    """The older mappings, fitted to an image or given their limits."""
    r, g, b = bands(rng)
    r, g, b = [np.nan_to_num(image, posinf=7.0) for image in (r, g, b)]
    minimum = [float(v) for v in rng.uniform(-1, 1, 3)]
    stretch = float(rng.uniform(0.1, 60.0))
    q = float(rng.uniform(0.1, 20.0))
    zscale = LuptonAsinhZscaleStretch(r, Q=q, pedestal=minimum[0])
    stacked = LuptonAsinhZscaleStretch(np.array([r, g, b]), Q=q, pedestal=minimum)
    line(out, "mapping", r, g, b, minimum, [stretch, q],
         colours(lambda: LinearMapping(image=r).make_rgb_image(r, g, b)),
         colours(lambda: LinearMapping(minimum[0], stretch + 1.0).make_rgb_image(r, g, b)),
         colours(lambda: AsinhMapping(minimum[0], stretch, q).make_rgb_image(r, g, b)),
         colours(lambda: AsinhMapping(minimum, stretch, q).make_rgb_image(r, g, b)),
         colours(lambda: AsinhZScaleMapping(r, Q=q).make_rgb_image(r, g, b)),
         colours(lambda: AsinhZScaleMapping(r, Q=q, pedestal=minimum[1]).make_rgb_image(
             r, g, b)),
         colours(lambda: AsinhZScaleMapping(r, g, b, Q=q, pedestal=minimum).make_rgb_image(
             r, g, b)),
         [zscale.stretch, stacked.stretch])


def main():
    """Writes 24 cases of each kind."""
    warnings.simplefilter("ignore")
    rng = np.random.default_rng(42104)
    out = []
    for _ in range(24):
        for case in [basic_case, lupton_case, mapping_case]:
            case(rng, out)
    Path(__file__).with_name("colour.txt").write_text("\n".join(out) + "\n")


if __name__ == "__main__":
    main()
