"""Records `volumes.txt`: the comoving volume of every curved model in `values.txt`, at each
redshift it records, computed to 50 digits with mpmath from the same model's recorded
curvature `Ok0`, Hubble distance and comoving transverse distance.

AstroPy's closed form for a curved model's volume subtracts two nearly equal numbers, so its
own value can be off by 1e-10 of the volume where the curvature is small, as it is wherever
radiation alone curves a model with `Om0 + Ode0 = 1`. The build test checks the library's
volumes against these instead, which carry only the rounding of the recorded distances.

It also records `lcdm_curved` at the small redshifts `SMALL`, where the cancellation is worst,
its distance integrated to 50 digits too, from the recorded densities: its neutrinos are
massless, so radiation is `Ogamma0 + Onu0` at every redshift.

Run with mpmath installed, from this directory: `python3 volumes.py > volumes.txt`. Each line
is `model comoving_volume z value`, written as Python's `repr` writes a float.
"""

import pathlib

import mpmath

mpmath.mp.dps = 50
SMALL = [1e-06, 0.0001, 0.01]

HERE = pathlib.Path(__file__).resolve().parent
recorded: dict[tuple[str, str, str], str] = {}
order: list[tuple[str, str]] = []
for line in (HERE / "values.txt").read_text().splitlines():
    model, quantity, z, value = line.split()
    recorded[(model, quantity, z)] = value
    if quantity == "comoving_volume":
        order.append((model, z))

for model, z in order:
    curvature = mpmath.mpf(recorded[(model, "Ok0", "-")])
    if curvature == 0:
        continue
    hubble = mpmath.mpf(recorded[(model, "hubble_distance", "-")])
    x = mpmath.mpf(recorded[(model, "comoving_transverse_distance", z)]) / hubble
    # 4π d_H³ ∫₀ˣ t² / √(1 + Ωk t²) dt: the volume inside comoving radius x d_H.
    shell = mpmath.quad(lambda t: t * t / mpmath.sqrt(1 + curvature * t * t), [0, x])
    print(model, "comoving_volume", z, repr(float(4 * mpmath.pi * hubble**3 * shell)))

name = "lcdm_curved"
curvature = mpmath.mpf(recorded[(name, "Ok0", "-")])
matter = mpmath.mpf(recorded[(name, "Om", "0.0")])
dark_energy = mpmath.mpf(recorded[(name, "Ode0", "-")])
photons = mpmath.mpf(recorded[(name, "Ogamma0", "-")])
radiation = photons + mpmath.mpf(recorded[(name, "Onu0", "-")])
hubble = mpmath.mpf(recorded[(name, "hubble_distance", "-")])


def efunc(z):
    """E(z) of `lcdm_curved`, from its recorded densities."""
    a = 1 + z
    return mpmath.sqrt(radiation * a**4 + matter * a**3 + curvature * a**2 + dark_energy)


for z in SMALL:
    comoving = mpmath.quad(lambda y: 1 / efunc(y), [0, z])
    root = mpmath.sqrt(curvature)
    x = mpmath.sinh(root * comoving) / root
    shell = mpmath.quad(lambda t: t * t / mpmath.sqrt(1 + curvature * t * t), [0, x])
    print(name, "comoving_volume", repr(z), repr(float(4 * mpmath.pi * hubble**3 * shell)))
