"""Record AstroPy 8.0.3's `BlackBody` for the tests of `astrobaryon.modeling.models` (roadmap
4.2.7.4).

Usage: NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR" python3 -I record.py

Run it with AstroPy 8.0.3 and NumPy 2.5.5 installed. The variable turns off NumPy's AVX-512
code, whose `power` and `expm1` can round the last bit differently from the C library's, so
every value is what NumPy gives on any other processor; the script checks that it is off. It
writes `blackbody.txt` beside itself: 201 cases, each a black body of a random temperature
from 10 K to 100,000 K and a random scale, per unit frequency (a plain scale) or per unit
wavelength (a scale in `erg / (cm2 AA s sr)`), called on 1 to 20 random points spread around
its peak, in a random unit of its input. The units are those Baryon converts as AstroPy does:
for a black body per unit frequency a plain number (Hz), Hz, GHz, Å and eV, and for one per
unit wavelength a plain number (Å), Å, nm, μm, m, Hz and eV. The last 21 cases give a black
body per unit frequency a wavelength in μm or nm, or one per unit wavelength a frequency in GHz,
which Baryon converts to Å or Hz first, as a quantity's unit is converted, so the result may
differ from AstroPy's in the last bits.

Per case four lines: `nu` or `lambda`, the temperature in kelvins, the scale and the unit (or
`-` for a plain number), with `exact` or `converted`; the points; AstroPy's values there; and
the model's `bolometric_flux`, `lambda_max` and `nu_max`, in `erg / (cm2 s)`, m and Hz.

Every float is written with `repr`, so it reads back to the same bits.

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import os
from pathlib import Path

import astropy
import numpy as np
from astropy import units as u
from astropy.modeling.models import BlackBody

HERE = Path(__file__).parent
SLAM = u.erg / (u.cm**2 * u.s * u.AA * u.sr)
UNITS = {"-": None, "Hz": u.Hz, "GHz": u.GHz, "AA": u.AA, "nm": u.nm, "um": u.um, "m": u.m,
         "eV": u.eV}
NU_UNITS = ["-", "Hz", "GHz", "AA", "eV"]
LAMBDA_UNITS = ["-", "AA", "nm", "um", "m", "Hz", "eV"]
CASES = 180
CONVERTED = 21


def text(values):
    """The floats of `values`, in C order, each as `repr` writes it."""
    return " ".join(repr(float(v)) for v in np.ravel(values))


def points(rng, temperature, unit):
    """1 to 20 random points in `unit` (a plain number in Hz or Å as `unit` says), spread over
    a factor 30 each side of the peak frequency of a black body of `temperature`."""
    peak = 5.878925757646824e10 * temperature
    frequencies = peak * 10 ** rng.uniform(-1.5, 1.5, int(rng.integers(1, 21)))
    if unit is None:
        return frequencies
    return (frequencies * u.Hz).to_value(unit, u.spectral())


def case(rng, kind, name, label):
    """The four lines of one case of `kind` called on points in the unit `name`."""
    temperature = float(10 ** rng.uniform(1, 5))
    scale = float(rng.uniform(0.0, 10.0))
    unit = UNITS[name]
    if kind == "nu":
        model = BlackBody(temperature=temperature * u.K, scale=scale)
        plain = u.Hz
    else:
        model = BlackBody(temperature=temperature * u.K, scale=scale * SLAM)
        plain = u.AA
    x = points(rng, temperature, unit or plain)
    y = model(x if unit is None else x * unit)
    properties = [
        model.bolometric_flux.to_value(u.erg / (u.cm**2 * u.s)),
        model.lambda_max.to_value(u.m),
        model.nu_max.to_value(u.Hz),
    ]
    return [
        f"{kind} {temperature!r} {scale!r} {name} {label}",
        text(x),
        text(y.value),
        text(properties),
    ]


def main():
    """Write `blackbody.txt`."""
    assert astropy.__version__ == "8.0.3", astropy.__version__
    assert "AVX512_SPR" in os.environ.get("NPY_DISABLE_CPU_FEATURES", "")
    rng = np.random.default_rng(4274)
    lines = []
    for number in range(CASES):
        kind = "nu" if number % 2 == 0 else "lambda"
        names = NU_UNITS if kind == "nu" else LAMBDA_UNITS
        lines += case(rng, kind, names[int(rng.integers(len(names)))], "exact")
    for number in range(CONVERTED):
        kind, name = [("nu", "um"), ("nu", "nm"), ("lambda", "GHz")][number % 3]
        lines += case(rng, kind, name, "converted")
    (HERE / "blackbody.txt").write_text("\n".join(lines) + "\n")


main()
