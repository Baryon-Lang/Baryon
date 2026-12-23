"""Records the apertures that AstroPy's `regions` and Photutils make of a DS9 region file, for
`regions.byn` to print the same (roadmap 4.7.35), and what `regions` reads in the file that Baryon
writes of them.

Run with Python 3.13, AstroPy 8.0.3, Photutils 3.1.1 and regions 0.13: `python record.py survey.reg
> regions.txt` for the first, and `python record.py written.reg` for the second, which prints the
same lines.
"""

import sys
import warnings

import numpy as np
from photutils.aperture import region_to_aperture
from regions import Regions

UNREADABLE = ("(50,60,0)", "sides cross")  # lines that stop `regions` or Photutils
SIZES = ("r", "r_in", "r_out", "a", "b", "a_in", "b_in", "a_out", "b_out", "w", "h", "w_in",
         "h_in", "w_out", "h_out")


def numbers(values):
    """`values` to ten digits, none as minus zero."""
    return " ".join(f"{value + 0.0:.9e}" for value in np.ravel(values))


def describe(region):
    """Prints the aperture of `region` and what is written about it."""
    try:
        aperture = region_to_aperture(region)
    except (TypeError, ValueError):
        return
    name = type(aperture).__name__
    sky = name.startswith("Sky")
    if "Polygon" in name:
        corners = aperture.vertices
        if sky:
            corners = np.transpose([corners.spherical.lon.deg, corners.spherical.lat.deg])
            name += " " + aperture.positions.frame.name
        print(name, numbers(corners))
    else:
        at = aperture.positions
        if sky:
            name += " " + at.frame.name
            at = [at.spherical.lon.deg, at.spherical.lat.deg]
        sizes = [getattr(aperture, size) for size in SIZES if hasattr(aperture, size)]
        if sky:
            sizes = [size.to_value("arcsec") for size in sizes]
        print(name, numbers(at), numbers(sizes))
        if hasattr(aperture, "theta"):
            theta = aperture.theta.to_value("deg")
            print("  turned", numbers([np.sin(np.radians(theta)), np.cos(np.radians(theta))]))
    raw = dict(region._raw_meta)
    print("  include", raw.pop("include"), "text", raw.pop("text", ""))
    print("  tags", raw.pop("tag", []))
    print("  settings", ", ".join(f"{key}={raw[key]}" for key in sorted(raw)))


def main():
    """Prints every region of the file, without the lines that `regions` cannot read."""
    warnings.simplefilter("ignore")
    with open(sys.argv[1], encoding="utf-8") as file:
        lines = [line for line in file if not any(bad in line for bad in UNREADABLE)]
    # `regions` refuses the inner ring, from a radius of 0; Baryon leaves that one out alone.
    lines = [line.replace('0",3",6"', '3",6"') for line in lines]
    regions = Regions.parse("".join(lines), format="ds9")
    for region in regions:
        describe(region)


if __name__ == "__main__":
    main()
