"""Writes `archives.byn`, which writes units as the CDS in Strasbourg and the OGIP standard do, and
`archives.txt`, what AstroPy 8.0.3 prints for each: `python record_archives.py`, in this folder.
The units that the two write differently on purpose are left out: Baryon keeps every digit of a
number, where AstroPy keeps eight and six, refuses a number alone and a power the CDS cannot say,
and writes a unit without a name at the CDS by its own."""

import warnings

import astropy.units as u
from record_fits import UNITS

UNITS += """; u.ph / (u.cm**2 * u.s * u.keV); u.erg / u.g; u.s**-1; u.Gyr; u.Unit("1e-17 erg / (s cm2)")
u.km / u.s / u.Mpc**2; u.kpc**-3; u.Ohm * u.m; u.mag / u.h; u.Unit("1000 m"); u.mJy / u.pix"""
DIFFERENT = {
    "cds": "u.percent u.earthMass u.cycle u.voxel u.chan u.adu u.DN u.dex u.dB "
    "u.bin u.ST u.AB u.deg_C",
    "ogip": "u.percent",
}

program = '''"""Units as catalogs and X-ray spectra write them (roadmap 3.35.7), written by
`record_archives.py`."""

from astrobaryon import units as u


def main():
    """Prints each unit's text, or `none` where the format has no way to write it."""
'''
printed = ""
for kind in ("cds", "ogip"):
    for name in UNITS.replace("\n", "; ").split("; "):
        unit = eval(name)
        with warnings.catch_warnings():
            warnings.simplefilter("ignore")
            try:
                text = unit.to_string(kind)
            except ValueError:
                text = "none"
        number = text.replace("x10", " ").split("erg")[0].split(" ")[0]
        rounded = sum(letter.isdigit() for letter in number) >= 6 and "0000" not in number
        fraction = kind == "cds" and "/" in text
        nameless = kind == "cds" and ("u.beam" in name or "u.electron" in name)
        if name in DIFFERENT[kind].split() or rounded or fraction or nameless:
            continue
        program += f'    try:\n        print(({name}).to_string("{kind}"))\n'
        program += '    except ValueError:\n        print("none")\n'
        printed += text + "\n"
with open("archives.byn", "w") as file:
    file.write(program)
with open("archives.txt", "w") as file:
    file.write(printed)
