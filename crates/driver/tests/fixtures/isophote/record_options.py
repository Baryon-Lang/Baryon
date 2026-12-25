"""Record Photutils 3.2.0's isophotes with the arguments that version added: `sigma_clip`,
`max_center_shift` and `Ellipse.measure_isophotes` (roadmap 4.7.66).

Usage: as `record.py` beside it, with the variables of `../rounded/README.md`:
NPY_DISABLE_CPU_FEATURES="X86_V3 X86_V4 AVX512_ICL AVX512_SPR" python3 -I record_options.py

It reads the images, masks, first ellipses and integrators of every second case of `fit.txt`,
which `record.py` writes, and writes `options.txt`. Per case:

- `case K`, then the settings of a fit, `sigma sigma_lower sigma_upper maxiters cenfunc stdfunc
  grow max_center_shift`, `None` where not given. A clipper is given in three cases of four, a limit
  in two of three.
- The count of isophotes of `fit_image`, to a semimajor axis of 20 and with 0.4 of the samples
  enough, since clipping takes some, and one line each, as in
  `fit.txt`: the 34 quantities, or `unsteady`.
- The settings of `measure_isophotes`, `sigma sigma_lower sigma_upper maxiters cenfunc stdfunc grow
  integration_mode step linear_growth`, then the count of ellipses.
- The ellipses, one line each, `x_center y_center sma ellipticity orientation step linear_growth`,
  one of semimajor axis 0 and one off the image among them.
- One line each of the 34 quantities of the isophotes measured, sorted by semimajor axis.
"""

import os
import sys
import warnings
from pathlib import Path

import numpy as np
import photutils
from astropy import units as u
from astropy.stats import SigmaClip
from photutils.isophote import Ellipse, EllipseGeometry

HERE = Path(__file__).parent
sys.path.insert(0, str(HERE))

from record import NUDGES, QUANTITIES, steady_isophotes, text  # noqa: E402

MODES = ["bilinear", "nearest_neighbor", "mean", "median"]


def clipper(rng):
    """A random `SigmaClip` and its settings as text."""
    sigma = round(float(rng.uniform(1.5, 3.5)), 2)
    lower = round(float(rng.uniform(1.5, 3.5)), 2) if rng.random() < 0.3 else None
    upper = round(float(rng.uniform(1.5, 3.5)), 2) if rng.random() < 0.3 else None
    maxiters = [1, 3, 5, None][int(rng.integers(0, 4))]
    cenfunc = ["median", "mean"][int(rng.integers(0, 2))]
    stdfunc = ["std", "mad_std"][int(rng.integers(0, 2))]
    grow = round(float(rng.uniform(1, 2.5)), 1) if rng.random() < 0.25 else None
    clip = SigmaClip(sigma, lower, upper, maxiters, cenfunc, stdfunc, grow or False)
    return clip, f"{sigma} {lower} {upper} {maxiters} {cenfunc} {stdfunc} {grow}"


def quantities(isolist):
    """One line for each isophote."""
    return [" ".join(text(getattr(iso, q)) for q in QUANTITIES) for iso in isolist]


def read_case(lines, at):
    """The image, masked where `fit.txt` masks it, and the settings of the case at line `at`."""
    rows, columns = (int(word) for word in lines[at].split()[1:])
    image = np.array(lines[at + 1].split(), dtype=float).reshape(rows, columns)
    if lines[at + 2] != "None":
        mask = np.array(lines[at + 2].split()) == "1"
        image = np.ma.masked_array(image, mask=mask.reshape(rows, columns))
    result = lines[at + 4]
    following = at + 5 + (0 if result.startswith("error") else int(result))
    return image, lines[at + 3].split(), following


def fit_lines(rng, case, image, settings):
    """The settings and isophotes of one fit."""
    clip, clip_text = clipper(rng)
    if rng.random() < 0.25:
        clip, clip_text = None, " ".join(["None"] * 7)
    limit = round(float(rng.uniform(0.1, 1.5)), 2) if rng.random() < 0.67 else None
    x, y, sma, eps, pa = (float(word) for word in settings[:5])
    unlike = np.random.default_rng(case)

    def fitted(pixels):
        """The fit of the image `pixels`."""
        geometry = EllipseGeometry(x, y, sma, eps, pa * u.rad)
        return Ellipse(pixels, geometry).fit_image(
            max_sma=20.0, min_valid_fraction=0.4, integration_mode=settings[13],
            sigma_clip=clip, max_center_shift=limit)

    found = quantities(fitted(image))
    others = [fitted(image * (1.0 + 1e-14 * unlike.normal(size=image.shape)))
              for _ in range(NUDGES)]
    if any(len(other) != len(found) for other in others):
        steady = [False] * len(found)
    else:
        steady = steady_isophotes(found, others)
    return [f"case {case}", f"{clip_text} {limit}", str(len(found)),
            *(line if same else "unsteady" for line, same in zip(found, steady, strict=True))]


def measure_lines(rng, image):
    """The settings, ellipses and isophotes of one `measure_isophotes`."""
    clip, clip_text = clipper(rng)
    mode = MODES[int(rng.integers(0, 4))]
    step = round(float(rng.uniform(0.05, 0.4)), 3) if rng.random() < 0.5 else None
    linear = [None, False, True][int(rng.integers(0, 3))]
    if linear:
        step = round(float(rng.uniform(0.5, 4)), 2)
    rows, columns = image.shape
    ellipses = []
    geometries = []
    for sma in [12.0, 0.0, *np.round(rng.uniform(0.5, 25, 6), 2).tolist()]:
        x = round(columns / 2 + float(rng.uniform(-4, 4)), 2)
        y = round(rows / 2 + float(rng.uniform(-4, 4)), 2)
        if sma == 12.0:
            x += 200.0
        eps = round(float(rng.uniform(0, 0.8)), 3)
        pa = round(float(rng.uniform(0, 3.1)), 3)
        own_linear = bool(rng.random() < 0.3)
        own = round(float(rng.uniform(0.5, 4) if own_linear else rng.uniform(0.05, 0.4)), 3)
        geometries.append(EllipseGeometry(x, y, sma, eps, pa * u.rad, astep=own,
                                          linear_growth=own_linear))
        ellipses.append(f"{x!r} {y!r} {sma!r} {eps!r} {pa!r} {own!r} {own_linear}")
    found = Ellipse(image).measure_isophotes(
        geometries, sigma_clip=clip, integration_mode=mode, step=step, linear_growth=linear)
    return [f"{clip_text} {mode} {step} {linear}", str(len(ellipses)), *ellipses,
            *quantities(found)]


def main():
    """Writes `options.txt`."""
    assert os.environ.get("NPY_DISABLE_CPU_FEATURES"), "turn off AVX-512 (see the docstring)"
    assert photutils.__version__ == "3.2.0", photutils.__version__
    warnings.simplefilter("ignore")
    rng = np.random.default_rng(20261225)
    lines = (HERE / "fit.txt").read_text().splitlines()
    written = []
    at = 0
    case = 0
    while at < len(lines):
        image, settings, at = read_case(lines, at)
        if case % 2 == 0:
            written += fit_lines(rng, case, image, settings)
            written += measure_lines(rng, image)
        case += 1
    (HERE / "options.txt").write_text("\n".join(written) + "\n")


if __name__ == "__main__":
    main()
