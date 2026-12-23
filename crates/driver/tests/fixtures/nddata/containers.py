"""Records AstroPy 8.0.3's units, uncertainties and `CCDData` files for `units.byn` and
`ccd.byn` to check Baryon's against (roadmap 4.2.15.1, card 204).

Usage: python3 -I containers.py

It writes:

- `units.txt`, one unit text per line, a tab, then what AstroPy's `str(Unit(text))` writes or
  `!! ` and the message of the `ValueError` it raises: a list of hand-picked texts, every name
  in AstroPy's unit registry, 400 products, quotients and powers of random names drawn
  from a fixed seed, each in one of the forms AstroPy reads, then 400 products that hold units
  whose own product is 1 or near it, such as `s.Hz` (roadmap 1.9.2054);
- `uncertainties.txt`, one case per line, `parent|kind|unit|answer`: an image's unit, the
  uncertainty's kind (`std`, `var` or `ivar`), its unit or `-` for none, and the unit it ends
  up with or `!! ` and AstroPy's message;
- `written_N.fits`, files `CCDData.write` writes for the cases in `CASES`, which `ccd.byn`
  writes again and the test compares byte for byte;
- `read_N.fits` and `read.txt`, files `ccd.byn` reads with `CCDData.read`, the sixth with its
  image in an extension after an empty primary HDU, the next two with a mask of 16-bit
  numbers and one of floats, and the ninth with a blank `BUNIT` and two extensions of each
  name (roadmap 1.9.2032 and 1.9.2033), and what AstroPy reads from each: unit, the
  keywords of `meta`, whether it has a world coordinate system and its `CRVAL`, the
  uncertainty's kind and unit and sum, and how many pixels are masked, or `!! ` and the message
  of the `ValueError`.
"""

import random
import warnings
from pathlib import Path

import numpy as np
from astropy import units as u
from astropy.io import fits
from astropy.nddata import CCDData, InverseVariance, StdDevUncertainty, VarianceUncertainty
from astropy.wcs import WCS

HERE = Path(__file__).parent
warnings.simplefilter("ignore")

PICKED = [
    "km/s", "km s-1", "erg/s/cm2", "erg / (s cm2)", "10**-17 erg/s/cm2/Angstrom", "m m",
    "km m", "m/m", "adu", "electron/s", "s-1", "m^2", "m**2", "2 m", "deg**2", "1/s", "Hz",
    "ct", "count", "m(-1)", "m**(1/2)", "m(3/2)", "m(-1/2)", "Jy/beam", "mJy beam-1",
    "kg m2 s-2", "s m", "m.s", "m*s", "1e-17 erg", "1.5e-3 m", "10^3 m", "10+3 m", "10-17 m",
    "10**(-17)", "1000", "2*m", "2/s", "%", "deg C", "µm", "Å", "Msun", "M_sun", "AA",
    "km/s/Mpc", "electron / s / pix", "m s / kg s", "m/s kg", "m/(s kg)", "(m)", "m**-1",
    "m^-1", "m-2", "m+2", "m(2)", "erg/cm2/s/Hz", "m2 / m", "", "  adu  ", "foo", "km/foo",
    "m s foo2", "counts", "electrons", "m*2", "m)", "m//s", "m/s/", "m/", "m**", "m.",
    "m2.5", "m**0.5", "10**3**2", "dimensionless", "u.m", "solMass/yr",
    ".5 m", "2. m", "2 . m", "(m) (s)", "(m)(s)", "(m / s)", "((m)) s", "0 m", "1e-400 m",
    "-2 m", "2.5e-3 m**(1/2) / (s kg)", "%%", "%m", "% m", "mag(1/2)", "dB(1/2)", "dex(1/2)",
    "d %", "erg-1 W %", "km %", "% electron", "m2147483647",
]

CANCELLING = [
    "s.Hz", "beam.s.Hz", "s.Hz.beam", "beam.Hz.s", "m.(s.Hz)", "(s.Hz).m", "m/(s.Hz)",
    "(s.Hz)/m", "m.s.Hz.kg", "kg.m.s.Hz", "m.(m/m)", "m.Bq.s", "m.s.Bq", "beam.(cm/m).(m/cm)",
    "m.lyr.lyr-1", "adu.s.Hz/barn", "m.J.erg-1", "s.Hz.s.Hz", "m2.s.Hz", "m.s2.Hz2",
    "m / (Hz s)", "m.s-1.Hz-1", "m.1", "m.N.s2.kg-1.m-1", "m %", "m.S.Ohm", "m.Ohm.S",
    "m S Ohm / s", "m.V.A.W-1", "min.Hz", "m.min.Hz",
]

PLANTED = [
    ["s", "Hz"], ["S", "Ohm"], ["V", "A", "W-1"], ["min", "mHz"], ["km", "mm"], ["ms", "kHz"],
    ["C", "A-1", "s-1"], ["J", "N-1", "m-1"], ["l", "m-3"], ["lm", "lx-1", "m-2"],
    ["Fr2", "dyn-1", "cm-2"], ["kohm", "mS"], ["%", "%-1"], ["F", "V", "C-1"], ["d", "d-1"],
]
"""Units whose product is 1, or in some cases a number that is not 1."""


def answer(text):
    """What AstroPy writes for the unit `text`, or `!! ` and its error."""
    try:
        return str(u.Unit(text))
    except ValueError as error:
        return "!! " + str(error)


def composed(draw, names):
    """A random unit text in one of the forms AstroPy reads: an optional number, then names
    with powers, joined by spaces, `*` or `.`, with one `/` or more."""
    parts = []
    if draw.random() < 0.2:
        parts.append(draw.choice(["2", "1e-17", "10**-3", "10^6", "0.5", "1000"]) + " ")
    for index in range(draw.randint(1, 4)):
        if index > 0:
            parts.append(draw.choice([" ", "*", ".", " / ", "/"]))
        power = draw.choice(["", "", "", "2", "-1", "3", "**2", "^-2", "(1/2)", "(-3/2)"])
        parts.append(draw.choice(names) + power)
    return "".join(parts)


def cancelling(draw, names):
    """A random unit text with one of the products in `PLANTED` among other units, some of it in
    parentheses, and one or two units under a `/` at times."""
    parts = draw.choice(PLANTED) + [
        draw.choice(names) + draw.choice(["", "", "2", "-1", "(1/2)"])
        for _ in range(draw.randint(1, 3))
    ]
    draw.shuffle(parts)
    first = draw.randint(0, len(parts) - 1)
    last = draw.randint(first, len(parts))
    if last - first > 1:
        parts[first:last] = ["(" + ".".join(parts[first:last]) + ")"]
    under = draw.choice(["", "", "/s", "/(Hz s)", "/m/s"])
    return ".".join(parts) + under


def write_units():
    """Writes `units.txt`."""
    names = sorted(u.get_current_unit_registry().registry)
    draw = random.Random(2041)
    texts = PICKED + names
    while len(texts) < len(PICKED) + len(names) + 400:
        text = composed(draw, names)
        if not answer(text).startswith("!!"):
            texts.append(text)
    texts += CANCELLING
    usual = ["m", "s", "Hz", "kg", "beam", "adu", "Jy", "km", "erg", "cm", "Ohm", "W", "Angstrom"]
    while len(texts) < len(PICKED) + len(names) + len(CANCELLING) + 800:
        text = cancelling(draw, usual)
        if not answer(text).startswith("!!"):
            texts.append(text)
    lines = []
    for text in texts:
        found = answer(text)
        if "Did you mean" not in found:
            lines.append(f"{text}\t{found}")
    (HERE / "units.txt").write_text("\n".join(lines) + "\n")


KINDS = {"std": StdDevUncertainty, "var": VarianceUncertainty, "ivar": InverseVariance}


def write_uncertainties():
    """Writes `uncertainties.txt`."""
    parents = ["adu", "electron / s", "km / s", "erg / (s cm2)", "1e-17 erg", "m2", "1 / s"]
    draw = random.Random(2042)
    data = np.ones((2, 2))
    lines = []
    for _ in range(60):
        parent = draw.choice(parents)
        kind = draw.choice(sorted(KINDS))
        power = {"std": 1, "var": 2, "ivar": -2}[kind]
        unit = draw.choice(["-", str(u.Unit(parent) ** power), parent, "s", "adu2"])
        given = None if unit == "-" else unit
        try:
            made = CCDData(data, unit=parent, uncertainty=KINDS[kind](data, unit=given))
            found = str(made.uncertainty.unit)
        except ValueError as error:
            found = "!! " + str(error)
        lines.append(f"{parent}|{kind}|{unit}|{found}")
    (HERE / "uncertainties.txt").write_text("\n".join(lines) + "\n")


def image(rows, columns, seed):
    """A random image of `rows` by `columns` from `seed`."""
    return np.random.default_rng(seed).normal(100.0, 10.0, (rows, columns))


def write_ccds():
    """Writes `written_N.fits`: the cases `ccd.byn` writes again."""
    first = image(4, 5, 1)
    meta = fits.Header()
    meta["OBSERVER"] = "Hubble"
    meta["EXPTIME"] = (30.0, "seconds")
    meta.add_history("flat fielded")
    CCDData(
        first, unit="electron/s", meta=meta, mask=first > 105.0,
        uncertainty=VarianceUncertainty(np.abs(first)),
    ).write(HERE / "written_1.fits", overwrite=True)
    second = image(3, 2, 2)
    CCDData(second, unit="adu", uncertainty=StdDevUncertainty(second * 0.1)).write(
        HERE / "written_2.fits", overwrite=True
    )
    third = image(2, 3, 3)
    again = fits.Header()
    again["BUNIT"] = "ADU"
    again["AIRMASS"] = 1.25
    CCDData(
        third, unit="", meta=again, uncertainty=InverseVariance(1.0 / third**2),
        mask=third < 95.0,
    ).write(HERE / "written_3.fits", overwrite=True)


def write_reads():
    """Writes `read_N.fits` and `read.txt`."""
    first = image(5, 4, 4)
    wcs = WCS(naxis=2)
    wcs.wcs.ctype = ["RA---TAN", "DEC--TAN"]
    wcs.wcs.crpix = [2.5, 3.0]
    wcs.wcs.crval = [150.1, 2.2]
    wcs.wcs.cdelt = [-0.0002, 0.0002]
    meta = fits.Header()
    meta["DATE-OBS"] = "2024-03-01T00:00:00"
    meta["FILTER"] = "V"
    CCDData(
        first, unit="adu", wcs=wcs, meta=meta, mask=first > 110.0,
        uncertainty=StdDevUncertainty(first * 0.05),
    ).write(HERE / "read_1.fits", overwrite=True)
    header = fits.Header()
    header["BUNIT"] = "ADU"
    fits.PrimaryHDU(image(2, 2, 5), header).writeto(HERE / "read_2.fits", overwrite=True)
    header["BUNIT"] = "ELECTRONS/S"
    fits.PrimaryHDU(image(2, 2, 6), header).writeto(HERE / "read_3.fits", overwrite=True)
    header["BUNIT"] = "furlongs"
    fits.PrimaryHDU(image(2, 2, 7), header).writeto(HERE / "read_4.fits", overwrite=True)
    fits.PrimaryHDU(image(2, 2, 8)).writeto(HERE / "read_5.fits", overwrite=True)
    empty = fits.Header()
    empty["BUNIT"] = "adu"
    empty["OBJECT"] = "M31"
    empty.add_comment("from the primary HDU")
    extension = fits.Header()
    extension["OBJECT"] = "M32"
    fits.HDUList([fits.PrimaryHDU(header=empty), fits.ImageHDU(image(3, 2, 9), extension)]).writeto(
        HERE / "read_6.fits", overwrite=True
    )
    first = fits.PrimaryHDU(image(2, 3, 10), fits.Header([("BUNIT", "adu")]))
    whole = np.array([[0, 2, -1], [256, 0, 0]], dtype=np.int16)
    fits.HDUList([first, fits.ImageHDU(whole, name="MASK")]).writeto(
        HERE / "read_7.fits", overwrite=True
    )
    parts = np.array([[0.0, 0.5, np.nan], [-0.0, 1e-300, 0.0]])
    fits.HDUList([first, fits.ImageHDU(parts, name="MASK")]).writeto(
        HERE / "read_8.fits", overwrite=True
    )
    hdus = [fits.PrimaryHDU(image(2, 3, 11), fits.Header([("BUNIT", "")]))]
    for value in (1, 2):
        kind = fits.Header([("UTYPE", "StdDevUncertainty" if value == 1 else "InverseVariance")])
        hdus.append(fits.ImageHDU(np.full((2, 3), float(value)), kind, name="UNCERT"))
        hdus.append(fits.ImageHDU((whole >= value).astype(np.uint8), name="MASK"))
    fits.HDUList(hdus).writeto(HERE / "read_9.fits", overwrite=True)
    lines = []
    for number in range(1, 10):
        try:
            read = CCDData.read(HERE / f"read_{number}.fits")
            line = f"{read.unit} | {' '.join(read.meta.keys())} | "
            if read.wcs is None:
                line += "none"
            else:
                line += " ".join(repr(float(v)) for v in read.wcs.wcs.crval)
            if read.uncertainty is None:
                line += " | none"
            else:
                spread = read.uncertainty
                line += f" | {spread.uncertainty_type} {spread.unit} {float(spread.array.sum())!r}"
            line += f" | {-1 if read.mask is None else int(read.mask.sum())}"
        except ValueError as error:
            line = "!! " + str(error)
        lines.append(line)
    (HERE / "read.txt").write_text("\n".join(lines) + "\n")


write_units()
write_uncertainties()
write_ccds()
write_reads()
