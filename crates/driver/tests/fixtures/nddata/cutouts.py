"""Records AstroPy 8.0.3's `Cutout2D` results for `cutouts.byn` to check Baryon's against, into
`cutouts.txt`.

Usage: python3 -I cutouts.py

One cutout per line: its inputs, `=>` and the results, every float written with `repr` so it
reads back to the same bits:

`rows columns image wcs position size mode fill_value => results`, where

- `wcs` is `none`, or `tan crpix1 crpix2 crval1 crval2 cd11 cd12 cd21 cd22 sip`, `sip` being
  `nosip` or `sip order a b` with the two `order + 1` square polynomials in row order
- `position` is `pixel x y`, or `sky ra dec`, degrees in ICRS, of a pixel away from the
  half-pixel ties where a rounding error in the world coordinate system would move the cutout
- `size` is `number s`, `pixels rows columns` (whole numbers), `floats rows columns`,
  `angle s` or `angles rows columns`, angles in arcseconds
- the results are `error message`, or `rows columns data input_x input_y
  position_original(2) position_cutout(2) center_original(2) center_cutout(2) bbox_original(4)
  bbox_cutout(4) origin_original(2) origin_cutout(2)`, then with a `wcs` the cutout's `crpix`
  and `pixel_shape` (`none none` when AstroPy leaves it unset, for a cutout with no pixels), and
  with a distortion its `crpix`
"""

from pathlib import Path

import numpy as np
from astropy import units as u
from astropy.coordinates import SkyCoord
from astropy.nddata import Cutout2D
from astropy.wcs import WCS, Sip

HERE = Path(__file__).parent


def floats(values):
    """The floats of `values`, in C order, each by `repr`."""
    return " ".join(repr(float(v)) for v in np.ravel(values))


def ints(values):
    """The whole numbers of `values`, in order."""
    return " ".join(str(int(v)) for v in np.ravel(values))


def make_wcs(rng, rows, columns):
    """A random TAN system over the image, sometimes with a SIP distortion, and its words."""
    w = WCS(naxis=2)
    w.wcs.ctype = ["RA---TAN-SIP", "DEC--TAN-SIP"] if rng.random() < 0.3 else ["RA---TAN",
                                                                                "DEC--TAN"]
    w.wcs.crpix = [rng.uniform(0, columns), rng.uniform(0, rows)]
    w.wcs.crval = [rng.uniform(0, 360), rng.uniform(-70, 70)]
    scale = rng.uniform(0.1, 2.0) / 3600.0
    angle = rng.uniform(0, 2 * np.pi)
    stretch = rng.uniform(0.7, 1.4)
    cd = scale * np.array([[-np.cos(angle), np.sin(angle) * stretch],
                           [np.sin(angle), np.cos(angle) * stretch]])
    w.wcs.cd = cd
    w.wcs.radesys = "ICRS"
    words = (f"tan {floats(w.wcs.crpix)} {floats(w.wcs.crval)} {floats(cd)}")
    if w.wcs.ctype[0].endswith("SIP"):
        order = int(rng.integers(2, 4))
        a = np.zeros((order + 1, order + 1))
        b = np.zeros((order + 1, order + 1))
        for p in range(order + 1):
            for q in range(order + 1 - p):
                if p + q >= 2:
                    a[p, q] = rng.normal(0, 1e-5) / 10 ** (p + q - 2)
                    b[p, q] = rng.normal(0, 1e-5) / 10 ** (p + q - 2)
        w.sip = Sip(a, b, None, None, w.wcs.crpix)
        words += f" sip {order} {floats(a)} {floats(b)}"
    else:
        words += " nosip"
    return w, words


def main():
    """Writes `cutouts.txt`."""
    rng = np.random.default_rng(20261219)
    lines = []
    for case in range(240):
        rows, columns = int(rng.integers(3, 14)), int(rng.integers(3, 14))
        image = np.round(rng.normal(0, 10, (rows, columns)), 3)
        wcs, wcs_words = (make_wcs(rng, rows, columns) if rng.random() < 0.5
                          else (None, "none"))
        x = float(rng.choice([rng.uniform(-1.5, columns + 0.5),
                              np.round(rng.uniform(-2, columns), 0),
                              np.round(rng.uniform(-2, columns), 0) + 0.5]))
        y = float(rng.choice([rng.uniform(-1.5, rows + 0.5), np.round(rng.uniform(-2, rows), 0),
                              np.round(rng.uniform(-2, rows), 0) + 0.5]))
        position, position_words = (x, y), f"pixel {x!r} {y!r}"
        if wcs is not None and rng.random() < 0.5:
            x, y = rng.uniform(-1.5, columns + 0.5), rng.uniform(-1.5, rows + 0.5)
            position = wcs.pixel_to_world(x, y)
            position_words = f"sky {float(position.ra.deg)!r} {float(position.dec.deg)!r}"
            position = SkyCoord(position.ra.deg * u.deg, position.dec.deg * u.deg, frame="icrs")
        kind = str(rng.choice(["number", "pixels", "floats", "angle", "angles"]
                              if wcs is not None else ["number", "pixels", "floats"]))
        if kind == "number":
            s = float(rng.choice([rng.uniform(0.6, 8), np.round(rng.uniform(1, 8)) + 0.5,
                                  float(rng.integers(1, 8))]))
            size, size_words = s, f"number {s!r}"
        elif kind == "pixels":
            size = (int(rng.integers(1, 9)), int(rng.integers(1, 9)))
            size_words = f"pixels {size[0]} {size[1]}"
        elif kind == "floats":
            size = (float(rng.uniform(0.6, 9)), float(np.round(rng.uniform(1, 8)) + 0.5))
            size_words = f"floats {size[0]!r} {size[1]!r}"
        elif kind == "angle":
            s = float(rng.uniform(2.0, 12.0))
            size, size_words = s * u.arcsec, f"angle {s!r}"
        else:
            s = (float(rng.uniform(2.0, 12.0)), float(rng.uniform(2.0, 12.0)))
            size, size_words = (s[0] * u.arcsec, s[1] * u.arcsec), f"angles {s[0]!r} {s[1]!r}"
        mode = str(rng.choice(["trim", "partial", "strict"], p=[0.45, 0.4, 0.15]))
        fill = float(rng.choice([np.nan, -1.0, 7.5]))
        words = (f"{rows} {columns} {floats(image)} {wcs_words} {position_words} {size_words} "
                 f"{mode} {fill!r}")
        try:
            c = Cutout2D(image, position, size, wcs=wcs, mode=mode, fill_value=fill)
        except ValueError as error:
            lines.append(f"{words} => error {error}")
            continue
        results = (f"{c.data.shape[0]} {c.data.shape[1]} {floats(c.data)} "
                   f"{floats(c.input_position_cutout)} {ints(c.position_original)} "
                   f"{ints(c.position_cutout)} {floats(c.center_original)} "
                   f"{floats(c.center_cutout)} {ints(c.bbox_original)} {ints(c.bbox_cutout)} "
                   f"{ints(c.origin_original)} {ints(c.origin_cutout)}")
        if c.wcs is not None:
            shape = "none none" if c.wcs.pixel_shape is None else ints(c.wcs.pixel_shape)
            results += f" {floats(c.wcs.wcs.crpix)} {shape}"
            if c.wcs.sip is not None:
                results += f" {floats(c.wcs.sip.crpix)}"
        lines.append(f"{words} => {results}")
    (HERE / "cutouts.txt").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
