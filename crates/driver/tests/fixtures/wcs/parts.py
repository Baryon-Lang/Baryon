"""Prints with AstroPy 8.0.3 what `parts.byn` prints with Baryon (roadmap 3.32.4).

    python3 -I parts.py > parts.txt

The parameters that a projection does not take are NaN in both, and AstroPy's own `set` is called
where Baryon makes a system ready by itself.
"""

from astropy.io import fits
import numpy as np
from astropy.wcs import WCS, Auxprm, Celprm, Prjprm

# The names of the projections are FITS WCS paper II's (Calabretta and Greisen 2002, section 5), as
# Baryon gives them, where AstroPy has names of its own. HPX is younger than the paper.
NAMES = {
    "TAN": "gnomonic",
    "STG": "stereographic",
    "SIN": "slant orthographic",
    "ARC": "zenithal equidistant",
    "ZPN": "zenithal polynomial",
    "ZEA": "zenithal equal-area",
    "CYP": "cylindrical perspective",
    "CEA": "cylindrical equal area",
    "CAR": "plate carrée",
    "MER": "Mercator",
    "COP": "conic perspective",
    "COE": "conic equal area",
    "COD": "conic equidistant",
    "COO": "conic orthomorphic",
    "SFL": "Sanson-Flamsteed",
    "PAR": "parabolic",
    "MOL": "Mollweide's",
    "AIT": "Hammer-Aitoff",
    "BON": "Bonne's equal area",
    "PCO": "polyconic",
    "HPX": "HEALPix",
}


def number(value: float | None) -> str:
    return "none" if value is None else f"{value + 0.0:.9f}"


def show_aux(aux: Auxprm):
    print(number(aux.rsun_ref), number(aux.dsun_obs), number(aux.crln_obs), number(aux.hgln_obs))
    print(number(aux.hglt_obs), number(aux.a_radius), number(aux.b_radius), number(aux.c_radius))
    print(number(aux.blon_obs), number(aux.blat_obs), number(aux.bdis_obs))


def show_projection(prj: Prjprm):
    print(prj.code, NAMES[prj.code], prj.category, prj.pvrange, end=" ")
    print(number(prj.phi0), number(prj.theta0))
    print(int(prj.simplezen), int(prj.equiareal), int(prj.conformal), end=" ")
    print(int(prj.global_projection), int(prj.divergent), number(prj.x0), number(prj.y0))
    print(" ".join([number(value) for value in prj.pv[:4].tolist()]), number(prj.r0))


def show_numbers(values: np.ndarray):
    print(" ".join([number(value) for value in values.tolist()]))


def show_cel(cel: Celprm):
    show_numbers(cel.ref)
    show_numbers(cel.euler)
    print(cel.latpreq, int(cel.isolat), number(cel.phi0), number(cel.theta0))
    show_projection(cel.prj)


def projections() -> None:
    codes = ["TAN", "STG", "SIN", "ARC", "ZPN", "ZEA", "CYP", "CEA", "CAR", "MER", "COP", "COE"]
    codes = codes + ["COD", "COO", "SFL", "PAR", "MOL", "AIT", "BON", "PCO", "HPX"]
    for code in codes:
        prj = Prjprm()
        prj.code = code
        if code == "ZPN":
            prj.set_pvi(1, 1.0)
            prj.set_pvi(3, 0.1)
        elif code == "BON" or code.startswith("CO"):
            prj.set_pvi(1, 40.0)
            if code != "BON":
                prj.set_pvi(2, 10.0)
        prj.set()
        show_projection(prj)
        x, y = prj.prjs2x(np.array([0.0, 10.0, -50.0]), np.array([80.0, 40.0, 60.0]))
        show_numbers(x)
        show_numbers(y)
        phi, theta = prj.prjx2s(np.array([0.5, 1.0, -20.0, 300.0]), np.array([1.0, 3.0, -10.0, 300.0]))
        show_numbers(phi)
        show_numbers(theta)
    moved = Prjprm()  # its origin and its sphere are of the program's choice
    moved.code = "CAR"
    moved.phi0 = 10.0
    moved.theta0 = 20.0
    moved.r0 = 1.0
    moved.set()
    show_projection(moved)
    x, y = moved.prjs2x(np.array([10.0, 30.0]), np.array([20.0, 25.0]))
    show_numbers(x)
    show_numbers(y)
    phi, theta = moved.prjx2s(np.array([0.0, 0.1]), np.array([0.0, -0.1]))
    show_numbers(phi)
    show_numbers(theta)


def refused():
    for code in ["FOO", "BON", "TAN"]:
        prj = Prjprm()
        prj.code = code
        try:
            prj.set()
            print("set", number(prj.get_pvi(0)))
            prj.set_pvi(30, 1.0)
        except Exception:
            print("refused")
    prj = Prjprm()
    print(prj.name, prj.category, prj.pvrange)


def systems() -> None:
    for code, lng, lat, lonpole, latpole in [
        ("TAN", 10.0, 20.0, 180.0, 90.0),
        ("AIT", 350.0, -70.0, 170.0, 90.0),
        ("AIT", 350.0, -70.0, 170.0, -90.0),
        ("CAR", 0.0, 0.0, 0.0, 90.0),
        ("COE", 120.0, 45.0, 180.0, 20.0),
        ("SIN", 33.0, 90.0, 0.0, 90.0),
    ]:
        w = WCS(naxis=2)
        w.wcs.ctype = [f"DEC--{code}", f"RA---{code}"]
        w.wcs.crval = np.array([lat, lng])
        w.wcs.lonpole = lonpole
        w.wcs.latpole = latpole
        if code == "COE":
            w.wcs.set_pv([(1, 1, 45.0), (1, 2, 5.0)])
        w.wcs.set()
        show_cel(w.wcs.cel)
    print(WCS(naxis=2).wcs.cel.latpreq)


def observers() -> None:
    header = fits.Header()
    header["CTYPE1"] = "HPLN-TAN"
    header["CTYPE2"] = "HPLT-TAN"
    header["CUNIT1"] = "arcsec"
    header["CUNIT2"] = "arcsec"
    header["CDELT1"] = 0.6
    header["CDELT2"] = 0.6
    header["RSUN_REF"] = 696000000.0
    header["DSUN_OBS"] = 151000000000.0
    header["CRLN_OBS"] = 23.5
    header["CRLT_OBS"] = 7.1
    w = WCS(header)
    show_aux(w.wcs.aux)
    w.wcs.aux.hgln_obs = 0.0
    w.wcs.aux.a_radius = 3396190.0
    w.wcs.aux.b_radius = 3396190.0
    w.wcs.aux.c_radius = 3376200.0
    w.wcs.aux.blon_obs = 12.5
    w.wcs.aux.blat_obs = -3.25
    w.wcs.aux.bdis_obs = 5.5e10
    written = w.to_header()
    for key in written.keys():
        if key.endswith("_OBS") or key.endswith("_REF") or key.endswith("_RADIUS"):
            value = written[key]
            print(key, number(value))
    show_aux(WCS(written).wcs.aux)
    show_aux(w.celestial.wcs.aux)
    show_aux(w[2:5, 3:9].wcs.aux)
    show_aux(Auxprm())


def cards(lines: list[str]) -> bytes:
    """The bytes of a header, which AstroPy's `WCS` reads as it does a file's."""
    return "".join(line.ljust(80) for line in lines + ["END"]).encode()


def odd_cards() -> None:
    show_aux(WCS(cards([
        "CTYPE1  = 'HPLN-TAN'",
        "CTYPE2  = 'HPLT-TAN'",
        "CRLN_OBS=                 23.5",
        "HGLT_OBS=                  5.0",
        "CRLT_OBS=                  7.0",
        "DSUN_OBS= 'far away'",
        "A_RADIUS=                    T",
        "B_RADIUS=              3396190",
        "BLON_OBS=",
    ])).wcs.aux)
    show_aux(WCS(cards([
        "CTYPE1  = 'HPLN-TAN'",
        "CTYPE2  = 'HPLT-TAN'",
        "CRLT_OBS=                  7.0",
        "HGLT_OBS=                  5.0",
    ])).wcs.aux)
    show_aux(WCS(cards([
        "CTYPE1  = 'HPLN-TAN'",
        "CTYPE2  = 'HPLT-TAN'",
        "HGLT_OBS=                  5.0",
        "CRLT_OBS= 'unknown'",
    ])).wcs.aux)


def main() -> None:
    projections()
    refused()
    systems()
    observers()
    odd_cards()


main()
