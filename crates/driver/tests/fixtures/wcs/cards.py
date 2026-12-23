"""Record what AstroPy 8.0.3 reads from the cards of older and unusual headers, for the tests of
`astrobaryon.wcs` (roadmap 1.9.2017 to 1.9.2026, 1.9.1362 and
1.9.1364).

Usage: python3 -I cards.py

Run it with AstroPy 8.0.3 installed. It writes `cards.fits`, one header-only HDU for each case
of `CASES`, whose cards replace or join those of a plain TAN system and whose name is in
`OBJECT`, and `cards.txt`, which `cards.byn` must print: for each case its name, the world
coordinates of the 0-based pixels (0.25, 0.5), (4.5, 3.25) and (9, 7) to nine decimals, and
`LONPOLE`, `LATPOLE`, `RADESYS` and `EQUINOX` as `to_header` writes them, `-` for a card it does
not write; and the `radesys` and `equinox` the system itself holds.
"""

import warnings
from pathlib import Path

import astropy
from astropy.io import fits
from astropy.wcs import WCS

HERE = Path(__file__).parent
PLAIN = {"CTYPE1": "RA---TAN", "CTYPE2": "DEC--TAN", "CRPIX1": 5.5, "CRPIX2": 4.5,
         "CRVAL1": 150.0, "CRVAL2": 20.0, "CDELT1": -0.2, "CDELT2": 0.1}
CAR = {"CTYPE1": "RA---CAR", "CTYPE2": "DEC--CAR"}
SWAPPED = {"CTYPE1": "DEC--TAN", "CTYPE2": "RA---TAN", "CRVAL1": 20.0, "CRVAL2": 150.0}
OLD_PC = {"PC001001": 0.8, "PC001002": -0.6, "PC002001": 0.6, "PC002002": 0.8}
OLD_CD = {"CD001001": -0.1, "CD001002": 0.02, "CD002001": 0.03, "CD002002": 0.1}
SIP = {"CTYPE1": "RA---TAN-SIP", "CTYPE2": "DEC--TAN-SIP", "A_ORDER": 2, "A_2_0": 1.0e-3,
       "B_ORDER": 2, "B_0_2": -2.0e-3}
FRAMED = [("GLON-TAN", "GLAT-TAN"), ("SLON-TAN", "SLAT-TAN"), ("ELON-TAN", "ELAT-TAN"),
          ("HLON-TAN", "HLAT-TAN"), ("HPLN-TAN", "HPLT-TAN"), ("HGLN-CAR", "HGLT-CAR")]
CASES = {
    "plain": {},
    "CROTA2": {"CROTA2": 30.0},
    "CROTA1 of a longitude": {"CROTA1": 30.0},
    "CROTA1 of a latitude": {**SWAPPED, "CROTA1": 30.0},
    "CROTA2 of a longitude": {**SWAPPED, "CROTA2": 30.0},
    "CROTA2 of linear axes": {"CTYPE1": "X", "CTYPE2": "Y", "CROTA2": 30.0},
    "PC00i00j": OLD_PC,
    "CD00i00j": OLD_CD,
    "PCi_j before PC00i00j": {**OLD_PC, "PC1_1": 0.9},
    "one CD card": {"CD1_1": -0.2},
    "RADECSYS": {"RADECSYS": "FK5", "EQUINOX": 1990.0},
    "RADESYS before RADECSYS": {"RADECSYS": "FK5", "RADESYS": "ICRS"},
    "ICRS with an equinox": {"RADESYS": "ICRS", "EQUINOX": 2000.0},
    "LATPOLE between two poles": {**CAR, "CRVAL2": -20.0, "LATPOLE": 0.0},
    "LATPOLE between two poles, rounded": {**CAR, "CRVAL2": -18.658991438584806, "LATPOLE": 0.0},
    "LATPOLE between two poles, north": {**CAR, "LONPOLE": 0.0, "LATPOLE": 0.0},
    "LONPOLE of 999": {**CAR, "LONPOLE": 999.0},
    "LONPOLE of 90 on the equator": {**CAR, "CRVAL2": 0.0, "LONPOLE": 90.0},
    "LONPOLE of 90 on the equator, south": {**CAR, "CRVAL2": 0.0, "LONPOLE": 90.0, "LATPOLE": -9.0},
    "PV1_3": {"PV1_3": 170.0, "LONPOLE": 10.0},
    "PV1_4": {**CAR, "PV1_4": -60.0, "LATPOLE": 60.0},
    "PV1_1 of 0": {"PV1_1": 0.0, "PV1_2": 90.0},
    "CUNIT degrees": {"CUNIT1": "degrees", "CUNIT2": "Degree"},
    "solar axes": {"CTYPE1": "HPLN-TAN", "CTYPE2": "HPLT-TAN"},
    "axes without a projection": {"CTYPE1": "GLON", "CTYPE2": "GLAT"},
    "a frame in the type": {"CTYPE1": "FREQ-LSR", "CTYPE2": "OFFSET-X"},
    "a suffix on one axis": {"CTYPE2": "DEC--TAN-SIP"},
    "SIP before SCAMP": {**SIP, "PV1_1": 1.01, "PV1_5": 0.01, "PV2_1": 0.99, "PV2_7": 0.02},
    "RADECSYS after a blank RADESYS": {"RADESYS": "", "RADECSYS": "FK4"},
    "a blank RADESYS after RADECSYS": {"RADECSYS": "FK4", "RADESYS": ""},
    "RADECSYS after RADESYS": {"RADESYS": "FK5", "RADECSYS": "FK4"},
    "a blank RADESYS and EPOCH": {"RADESYS": "", "EPOCH": 1975.0},
    "a frame of linear axes": {"CTYPE1": "X", "CTYPE2": "Y", "RADESYS": "FK5"},
    "a frame of bare axes": {"CTYPE1": "RA", "CTYPE2": "DEC", "RADESYS": "FK5"},
    "PV2_40 of a latitude": {"CTYPE1": "RA---SIN", "CTYPE2": "DEC--SIN", "PV2_40": 0.001},
    "PV1_40 of a linear axis": {"CTYPE1": "X", "CTYPE2": "Y", "PV1_40": 0.001},
    **{f"a frame of {first}": {"CTYPE1": first, "CTYPE2": second, "RADESYS": "FK5"}
       for first, second in FRAMED},
}


def main():
    """Write `cards.fits` and `cards.txt`."""
    if astropy.__version__ != "8.0.3":
        raise SystemExit("run this with AstroPy 8.0.3")
    warnings.simplefilter("ignore")
    hdus = [fits.PrimaryHDU()]
    lines = []
    for name, cards in CASES.items():
        header = fits.Header()
        for keyword, value in {**PLAIN, **cards}.items():
            header[keyword] = value
        header["OBJECT"] = name
        hdus.append(fits.ImageHDU(header=header))
        w = WCS(hdus[-1].header)
        lines.append(name)
        for x, y in [(0.25, 0.5), (4.5, 3.25), (9.0, 7.0)]:
            first, second = w.all_pix2world(x, y, 0)
            lines.append(f"{first:.9f} {second:.9f}")
        written = w.to_header()
        pole = [f"{written[key]:.9f}" if key in written else "-" for key in ("LONPOLE", "LATPOLE")]
        frame = [str(written.get(key, "-")) for key in ("RADESYS", "EQUINOX")]
        lines.append(" ".join(pole + frame))
        lines.append(f"{w.wcs.radesys or '-'} {w.wcs.equinox}")
    fits.HDUList(hdus).writeto(HERE / "cards.fits", overwrite=True)
    (HERE / "cards.txt").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
