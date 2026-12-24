"""Record what Photutils 3.2.0 prints for `angles.byn`, the angles of pixel apertures (roadmap
4.7.71).

Usage: python3 -I angles.py > angles.txt

Run it with Photutils 3.2.0, AstroPy 8.0.3 and NumPy 2.5.5 installed.
"""

import numpy as np
from astropy import units as u
from astropy.wcs import WCS
from photutils.aperture import (
    EllipticalAnnulus, EllipticalAperture, RectangularAnnulus, RectangularAperture,
)
from photutils.psf import GaussianPSF

ellipse = EllipticalAperture((30.0, 40.0), 6.0, 3.0, theta=30.0 * u.deg)
ring = EllipticalAnnulus((30.0, 40.0), 3.0, 6.0, 4.0, theta=0.25)
box = RectangularAperture((30.0, 40.0), 8.0, 4.0, theta=ellipse.theta)
frame = RectangularAnnulus((30.0, 40.0), 4.0, 8.0, 5.0, theta=ring.theta)
# Photutils keeps the unit given, and Baryon holds radians.
print(", ".join(f"{one.theta.to(u.rad):.6f}" for one in (ellipse, ring, box, frame)))
print(f"{ellipse.theta.to(u.deg):.4f}, cosine {np.cos(ellipse.theta):.6f}")

star = GaussianPSF(flux=100.0, x_0=30.0, y_0=40.0, x_fwhm=6.0, y_fwhm=3.0, theta=ellipse.theta)
print(f"{star.theta.quantity.to_value(u.deg):.4f} degrees, {star(33.0, 42.0):.6f}")

w = WCS(naxis=2)
w.wcs.ctype = ["RA---TAN", "DEC--TAN"]
w.wcs.crpix = [30.0, 40.0]
w.wcs.crval = [150.0, 2.0]
w.wcs.cdelt = [-0.0002, 0.0002]
back = ellipse.to_sky(w).to_pixel(w)
print(f"{back.a:.4f} {back.b:.4f} {back.theta.to(u.rad):.4f}")
