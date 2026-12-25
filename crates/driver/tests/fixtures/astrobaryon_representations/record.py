"""Records in `points.txt` what AstroPy 8.0.3 gives for the steps of `points.byn`, line for line.

    python3 record.py
"""

from pathlib import Path

import numpy as np
from astropy import units as u
from astropy.coordinates import (
    CartesianDifferential, CartesianRepresentation, CylindricalRepresentation,
    GRS80GeodeticRepresentation, PhysicsSphericalRepresentation, RadialDifferential,
    RadialRepresentation, SkyCoord, SphericalRepresentation, UnitSphericalRepresentation,
    WGS72GeodeticRepresentation, WGS84GeodeticRepresentation, concatenate_representations,
)
from astropy.coordinates.matrix_utilities import rotation_matrix

LINES = []


def show(name, *numbers):
    LINES.append(name + " " + " ".join(repr(float(number)) for number in numbers))


def cartesian(name, p):
    unit = p.x.unit
    show(name, p.x.value, p.y.to_value(unit), p.z.to_value(unit))


def spherical(name, p):
    show(name, p.lon.rad, p.lat.rad, p.distance.value)


def physics(name, p):
    show(name, p.phi.rad, p.theta.rad, p.r.value)


def cylindrical(name, p):
    show(name, p.rho.value, p.phi.to_value(u.rad) % (2 * np.pi), p.z.value)


def one(p, q):
    cartesian("sum", p + q)
    cartesian("difference", p - q)
    cartesian("cross", p.cross(q))
    show("dot", p.dot(q).value, p.norm().value)
    s = p.represent_as(SphericalRepresentation)
    t = q.represent_as(SphericalRepresentation)
    spherical("spherical", s)
    spherical("spherical sum", s + t)
    spherical("spherical difference", s - t)
    spherical("spherical cross", s.cross(t))
    spherical("spherical scaled", s * -2.5)
    show("spherical dot", s.dot(t).value, s.norm().value)
    cartesian("spherical back", s.to_cartesian())
    f = p.represent_as(PhysicsSphericalRepresentation)
    g = t.represent_as(PhysicsSphericalRepresentation)
    physics("physics", f)
    physics("physics from spherical", g)
    physics("physics sum", f + g)
    physics("physics scaled", f / -2.5)
    cartesian("physics back", f.to_cartesian())
    spherical("spherical from physics", f.represent_as(SphericalRepresentation))
    c = p.represent_as(CylindricalRepresentation)
    d = g.represent_as(CylindricalRepresentation)
    cylindrical("cylindrical", c)
    cylindrical("cylindrical from physics", d)
    cylindrical("cylindrical difference", c - d)
    cylindrical("cylindrical scaled", c * -2.5)
    show("cylindrical norm", c.norm().value)
    cartesian("cylindrical back", c.to_cartesian())
    physics("physics from cylindrical", c.represent_as(PhysicsSphericalRepresentation))
    spherical("spherical from cylindrical", c.represent_as(SphericalRepresentation))


def places(lon, lat, height):
    where = (lon * u.deg, lat * u.deg, height * u.m)
    cartesian("WGS84", WGS84GeodeticRepresentation(*where).to_cartesian())
    second = GRS80GeodeticRepresentation(*where).to_cartesian()
    cartesian("GRS80", second)
    cartesian("WGS72", WGS72GeodeticRepresentation(*where).to_cartesian())
    back = WGS84GeodeticRepresentation.from_cartesian(second)
    show("WGS84 back", back.lon.rad, back.lat.rad)
    show("height", back.height.value)


t = np.arange(12.0)
many = CartesianRepresentation(
    (1.5 * t - 7.25) * u.kpc, (3.0 - 0.7 * t) * u.kpc, (0.3 * t * t - 9.0) * u.kpc
)
for k in range(12):
    one(many[k], many[(5 * k + 1) % 12])
    places(33.0 * k - 20.0, 15.0 * k - 80.0, 1000.0 * (k * k) - 400.0)

angles = many.represent_as(SphericalRepresentation)
turned = many.transform(rotation_matrix(30.0 * u.deg, "x"))
joined = concatenate_representations([many, turned])
inclined = angles.represent_as(PhysicsSphericalRepresentation)
around = many.represent_as(CylindricalRepresentation)
for k in range(12):
    spherical("many spherical", angles[k])
    cartesian("many turned", turned[k])
    cartesian("many joined", joined[12 + k])
    physics("many physics", inclined[k])
    cylindrical("many cylindrical", around[k])
    cartesian("many back", inclined.to_cartesian()[k])
    cartesian("many round", around.to_cartesian()[k])
cartesian("mean", many.mean())
cartesian("total", many.sum())
spherical("spherical mean", angles.mean())

cartesian("direction", UnitSphericalRepresentation(10.0 * u.deg, 20.0 * u.deg).to_cartesian())
towards = many.represent_as(UnitSphericalRepresentation)
show("towards", towards[3].lon.rad, towards[3].lat.rad)

speed = CartesianDifferential(1.0 * u.kpc / u.Myr, 2.0 * u.kpc / u.Myr, 3.0 * u.kpc / u.Myr)
show("speed", speed.norm().value)
cartesian("moved", many[2] + speed * (2.5 * u.Myr))
cartesian("before", many[2] + speed * (-2.5 * u.Myr))
far = RadialRepresentation(3.0 * u.kpc) + RadialDifferential(0.4 * u.kpc / u.Myr) * (2.0 * u.Myr)
show("far", far.distance.value, (far * -2.0).norm().value)

star = SkyCoord(ra=83.6 * u.deg, dec=22.0 * u.deg, distance=2000.0 * u.pc)
cartesian("star", star.cartesian)
spherical("star angles", star.spherical)
cylindrical("star around", star.cylindrical)
cartesian("star galactic", star.galactic.cartesian)
stars = SkyCoord([10.0, 200.0] * u.deg, [-30.0, 60.0] * u.deg, distance=[5.0, 7.0] * u.pc)
cartesian("stars", stars.cartesian[1])
spherical("stars angles", stars.galactic.spherical[0])
cylindrical("stars around", stars.cylindrical[1])

Path(__file__).with_name("points.txt").write_text("\n".join(LINES) + "\n")
