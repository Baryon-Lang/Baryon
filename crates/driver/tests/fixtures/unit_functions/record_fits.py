"""Writes `fits.byn`, which writes units as a FITS file does, and `fits.txt`, what AstroPy 8.0.3
prints for each: `python record_fits.py`, in this folder."""

import astropy.units as u

UNITS = """u.m; u.km; u.Angstrom; u.um; u.kpc; u.AU; u.lyr; u.min; u.h; u.d; u.wk; u.yr; u.Myr; u.MHz
u.deg; u.arcmin; u.arcsec; u.mas; u.uas; u.sr; u.g; u.solMass; u.solLum; u.earthMass; u.J; u.erg
u.keV; u.N; u.Pa; u.bar; u.mJy; u.uJy; u.K; u.G; u.T; u.C; u.Ohm; u.ct; u.photon; u.adu; u.electron
u.pix; u.beam; u.mag; u.dex; u.dB; u.DN; u.Ry; u.barn; u.hourangle; u.voxel; u.bin; u.percent; u.Ci
u.dyn; u.P; u.St; u.Gal; u.kyr; u.daN; u.chan; u.cycle; u.R; u.Bq; u.ST; u.AB
u.dimensionless_unscaled; u.erg / u.s / u.cm**2; u.erg / u.s / u.cm**2 / u.Angstrom
u.km / u.s / u.Mpc; u.electron / u.s; u.m**0.5; u.Jy / u.beam; u.mas / u.yr; u.kg * u.m**2 / u.s**2
u.m**3 / u.kg / u.s**2; u.Jy * u.km / u.s; u.bar / u.s; u.W / u.m**2 / u.Hz; u.solMass / u.yr
u.photon / u.cm**2 / u.s; u.pc**0.25; u.wk / u.s; u.mag / u.arcsec**2"""

program = '''"""Units as a FITS file writes them (roadmap 3.35.11), written by `record_fits.py`."""

from astrobaryon import units as u


def main():
    """Prints each unit's text, or `none` where FITS has no way to write it."""
'''
printed = ""
for name in UNITS.replace("\n", "; ").split("; "):
    program += f'    try:\n        print(({name}).to_string("fits"))\n'
    program += '    except ValueError:\n        print("none")\n'
    try:
        printed += eval(name).to_string("fits") + "\n"
    except ValueError:
        printed += "none\n"
with open("fits.byn", "w") as file:
    file.write(program)
with open("fits.txt", "w") as file:
    file.write(printed)
