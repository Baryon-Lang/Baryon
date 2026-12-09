"""Writes the test programs of ERFA tranche 2 (roadmap 3.31.2) in this folder from ERFA
2.0.1's own test file, `t_erfa_c.c`.

Each test function of `t_erfa_c.c` becomes a Baryon function of the same name that sets up the
same arguments, calls the Baryon function, and checks every result with `vvd` or `viv` (in
`check.byn`), with the expected values and tolerances copied unchanged. Assignments carry over
as written; each ERFA call is replaced by the Baryon call given in `GROUPS` below, since ERFA
writes results through pointers and Baryon returns them. A call with no entry stops the script,
so nothing is skipped silently. The only checks left out are those of a status the Baryon
function does not return, listed as `unreturned`: `tpxes` and `tpxev` give no status yet, as
`pyerfa` gives none. The count of solutions of `tpors` and `tporv` is checked through
`solutions`, which counts the answers that are not NaN.

Run from the repository root with the path to `t_erfa_c.c`:

    python3 crates/driver/tests/fixtures/erfa/generate_tranche_two.py \\
        path/to/erfa-2.0.1/src/t_erfa_c.c
"""

import os
import re
import sys
import textwrap

# `tpors` and `tporv` return NaN for a solution that is not useful, where ERFA returns a count:
# this counts the solutions back, so ERFA's check of the count still runs.
SOLUTIONS = '''

def solutions(first: f64, second: f64) -> int:
    """How many solutions `tpors` or `tporv` found, from one component of each: 0 when the
    first is NaN, 1 when only the second is, 2 when neither is."""
    if isnan(first):
        return 0
    if isnan(second):
        return 1
    return 2
'''


# Every group: the file it writes, the names it imports from `erfa`, and for each ERFA test its
# local declarations and the Baryon form of each ERFA call.
GROUPS = {
    "projections": {
        "imports": ["s2c", "tpors", "tporv", "tpsts", "tpstv", "tpxes", "tpxev"],
        "helpers": SOLUTIONS,
        "tests": {
            "tpxes": {
                "calls": {
                    "j = eraTpxes(ra, dec, raz, decz, &xi, &eta)": (
                        "xi, eta = tpxes(ra, dec, raz, decz)"
                    )
                },
                "unreturned": ["j"],
            },
            "tpxev": {
                "calls": {
                    "eraS2c(ra, dec, v)": "v = s2c(ra, dec)",
                    "eraS2c(raz, decz, vz)": "vz = s2c(raz, decz)",
                    "j = eraTpxev(v, vz, &xi, &eta)": "xi, eta = tpxev(v, vz)",
                },
                "unreturned": ["j"],
            },
            "tpsts": {
                "calls": {
                    "eraTpsts(xi, eta, raz, decz, &ra, &dec)": "ra, dec = tpsts(xi, eta, raz, decz)"
                }
            },
            "tpstv": {
                "calls": {
                    "eraS2c(raz, decz, vz)": "vz = s2c(raz, decz)",
                    "eraTpstv(xi, eta, vz, v)": "v = tpstv(xi, eta, vz)",
                }
            },
            "tpors": {
                "calls": {
                    "n = eraTpors(xi, eta, ra, dec, &az1, &bz1, &az2, &bz2)": (
                        "az1, bz1, az2, bz2 = tpors(xi, eta, ra, dec)\nn = solutions(az1, az2)"
                    )
                }
            },
            "tporv": {
                "calls": {
                    "eraS2c(ra, dec, v)": "v = s2c(ra, dec)",
                    "n = eraTporv(xi, eta, v, vz1, vz2)": (
                        "vz1, vz2 = tporv(xi, eta, v)\nn = solutions(vz1[0], vz2[0])"
                    ),
                }
            },
        },
    },
    "horizon": {
        "imports": ["hd2ae", "hd2pa"],
        "tests": {
            "hd2ae": {"calls": {"eraHd2ae(h, d, p, &a, &e)": "a, e = hd2ae(h, d, p)"}},
            "hd2pa": {"calls": {"q = eraHd2pa(h, d, p)": "q = hd2pa(h, d, p)"}},
        },
    },
    "longterm": {
        "imports": ["ltecm", "lteceq", "lteqec", "ltp", "ltpb", "ltpecl", "ltpequ"],
        "tests": {
            "ltpecl": {"calls": {"eraLtpecl(epj, vec)": "vec = ltpecl(epj)"}},
            "ltpequ": {"calls": {"eraLtpequ(epj, veq)": "veq = ltpequ(epj)"}},
            "ltp": {"calls": {"eraLtp(epj, rp)": "rp = ltp(epj)"}},
            "ltpb": {"calls": {"eraLtpb(epj, rpb)": "rpb = ltpb(epj)"}},
            "ltecm": {"calls": {"eraLtecm(epj, rm)": "rm = ltecm(epj)"}},
            "lteceq": {
                "calls": {"eraLteceq(epj, dl, db, &dr, &dd)": "dr, dd = lteceq(epj, dl, db)"}
            },
            "lteqec": {
                "calls": {"eraLteqec(epj, dr, dd, &dl, &db)": "dl, db = lteqec(epj, dr, dd)"}
            },
        },
    },
    "catalogs": {
        "imports": [
            "fk425",
            "fk45z",
            "fk52h",
            "fk524",
            "fk54z",
            "fk5hip",
            "fk5hz",
            "g2icrs",
            "h2fk5",
            "hfk5z",
            "icrs2g",
        ],
        "tests": {
            "fk52h": {
                "calls": {
                    "eraFk52h(r5, d5, dr5, dd5, px5, rv5, &rh, &dh, &drh, &ddh, &pxh, &rvh)": (
                        "rh, dh, drh, ddh, pxh, rvh = fk52h(r5, d5, dr5, dd5, px5, rv5)"
                    )
                }
            },
            "h2fk5": {
                "calls": {
                    "eraH2fk5(rh, dh, drh, ddh, pxh, rvh, &r5, &d5, &dr5, &dd5, &px5, &rv5)": (
                        "r5, d5, dr5, dd5, px5, rv5 = h2fk5(rh, dh, drh, ddh, pxh, rvh)"
                    )
                }
            },
            "g2icrs": {"calls": {"eraG2icrs (dl, db, &dr, &dd)": "dr, dd = g2icrs(dl, db)"}},
            "icrs2g": {"calls": {"eraIcrs2g (dr, dd, &dl, &db)": "dl, db = icrs2g(dr, dd)"}},
            "fk425": {
                "calls": {
                    "eraFk425(r1950, d1950, dr1950, dd1950, p1950, v1950, &r2000, &d2000, "
                    "&dr2000, &dd2000, &p2000, &v2000)": (
                        "r2000, d2000, dr2000, dd2000, p2000, v2000 = fk425(\n"
                        "    r1950, d1950, dr1950, dd1950, p1950, v1950\n)"
                    )
                }
            },
            "fk45z": {
                "calls": {
                    "eraFk45z(r1950, d1950, bepoch, &r2000, &d2000)": (
                        "r2000, d2000 = fk45z(r1950, d1950, bepoch)"
                    )
                }
            },
            "fk524": {
                "calls": {
                    "eraFk524(r2000, d2000, dr2000, dd2000, p2000, v2000, &r1950, &d1950, "
                    "&dr1950,&dd1950, &p1950, &v1950)": (
                        "r1950, d1950, dr1950, dd1950, p1950, v1950 = fk524(\n"
                        "    r2000, d2000, dr2000, dd2000, p2000, v2000\n)"
                    )
                }
            },
            "fk54z": {
                "calls": {
                    "eraFk54z(r2000, d2000, bepoch, &r1950, &d1950, &dr1950, &dd1950)": (
                        "r1950, d1950, dr1950, dd1950 = fk54z(r2000, d2000, bepoch)"
                    )
                }
            },
            "fk5hip": {"calls": {"eraFk5hip(r5h, s5h)": "r5h, s5h = fk5hip()"}},
            "fk5hz": {
                "calls": {
                    "eraFk5hz(r5, d5, 2400000.5, 54479.0, &rh, &dh)": (
                        "rh, dh = fk5hz(r5, d5, 2400000.5, 54479.0)"
                    )
                }
            },
            "hfk5z": {
                "calls": {
                    "eraHfk5z(rh, dh, 2400000.5, 54479.0, &r5, &d5, &dr5, &dd5)": (
                        "r5, d5, dr5, dd5 = hfk5z(rh, dh, 2400000.5, 54479.0)"
                    )
                }
            },
        },
    },
    "iau1980": {
        "imports": [
            "eqeq94",
            "gmst82",
            "gst94",
            "numat",
            "nut80",
            "nutm80",
            "pmat76",
            "pnm80",
            "prec76",
        ],
        "tests": {
            "prec76": {
                "calls": {
                    "eraPrec76(ep01, ep02, ep11, ep12, &zeta, &z, &theta)": (
                        "zeta, z, theta = prec76(ep01, ep02, ep11, ep12)"
                    )
                }
            },
            "pmat76": {
                "calls": {
                    "eraPmat76(2400000.5, 50123.9999, rmatp)": (
                        "rmatp = pmat76(2400000.5, 50123.9999)"
                    )
                }
            },
            "nut80": {
                "calls": {
                    "eraNut80(2400000.5, 53736.0, &dpsi, &deps)": (
                        "dpsi, deps = nut80(2400000.5, 53736.0)"
                    )
                }
            },
            "nutm80": {
                "calls": {
                    "eraNutm80(2400000.5, 53736.0, rmatn)": "rmatn = nutm80(2400000.5, 53736.0)"
                }
            },
            "numat": {
                "calls": {"eraNumat(epsa, dpsi, deps, rmatn)": "rmatn = numat(epsa, dpsi, deps)"}
            },
            "pnm80": {
                "calls": {
                    "eraPnm80(2400000.5, 50123.9999, rmatpn)": (
                        "rmatpn = pnm80(2400000.5, 50123.9999)"
                    )
                }
            },
            "eqeq94": {
                "calls": {
                    "eqeq = eraEqeq94(2400000.5, 41234.0)": "eqeq = eqeq94(2400000.5, 41234.0)"
                }
            },
            "gmst82": {
                "calls": {
                    "theta = eraGmst82(2400000.5, 53736.0)": "theta = gmst82(2400000.5, 53736.0)"
                }
            },
            "gst94": {
                "calls": {
                    "theta = eraGst94(2400000.5, 53736.0)": "theta = gst94(2400000.5, 53736.0)"
                }
            },
        },
    },
    "iau2000": {
        "imports": [
            "bi00",
            "bp00",
            "num00a",
            "num00b",
            "nut00b",
            "pmat00",
            "pn00",
            "pn00a",
            "pn00b",
            "pnm00a",
            "pnm00b",
            "pr00",
        ],
        "tests": {
            "bi00": {"calls": {"eraBi00(&dpsibi, &depsbi, &dra)": "dpsibi, depsbi, dra = bi00()"}},
            "bp00": {
                "calls": {
                    "eraBp00(2400000.5, 50123.9999, rb, rp, rbp)": (
                        "rb, rp, rbp = bp00(2400000.5, 50123.9999)"
                    )
                }
            },
            "pr00": {
                "calls": {
                    "eraPr00(2400000.5, 53736, &dpsipr, &depspr)": (
                        "dpsipr, depspr = pr00(2400000.5, 53736.0)"
                    )
                }
            },
            "pmat00": {
                "calls": {
                    "eraPmat00(2400000.5, 50123.9999, rbp)": "rbp = pmat00(2400000.5, 50123.9999)"
                }
            },
            "pn00": {
                "calls": {
                    "eraPn00(2400000.5, 53736.0, dpsi, deps, &epsa, rb, rp, rbp, rn, rbpn)": (
                        "epsa, rb, rp, rbp, rn, rbpn = pn00(2400000.5, 53736.0, dpsi, deps)"
                    )
                }
            },
            "pn00a": {
                "calls": {
                    "eraPn00a(2400000.5, 53736.0, &dpsi, &deps, &epsa, rb, rp, rbp, rn, rbpn)": (
                        "dpsi, deps, epsa, rb, rp, rbp, rn, rbpn = pn00a(2400000.5, 53736.0)"
                    )
                }
            },
            "pn00b": {
                "calls": {
                    "eraPn00b(2400000.5, 53736.0, &dpsi, &deps, &epsa, rb, rp, rbp, rn, rbpn)": (
                        "dpsi, deps, epsa, rb, rp, rbp, rn, rbpn = pn00b(2400000.5, 53736.0)"
                    )
                }
            },
            "pnm00a": {
                "calls": {
                    "eraPnm00a(2400000.5, 50123.9999, rbpn)": "rbpn = pnm00a(2400000.5, 50123.9999)"
                }
            },
            "pnm00b": {
                "calls": {
                    "eraPnm00b(2400000.5, 50123.9999, rbpn)": "rbpn = pnm00b(2400000.5, 50123.9999)"
                }
            },
            "num00a": {
                "calls": {
                    "eraNum00a(2400000.5, 53736.0, rmatn)": "rmatn = num00a(2400000.5, 53736.0)"
                }
            },
            "num00b": {
                "calls": {
                    "eraNum00b(2400000.5, 53736, rmatn)": "rmatn = num00b(2400000.5, 53736.0)"
                }
            },
            "nut00b": {
                "calls": {
                    "eraNut00b(2400000.5, 53736.0, &dpsi, &deps)": (
                        "dpsi, deps = nut00b(2400000.5, 53736.0)"
                    )
                }
            },
        },
    },
    "iau2006": {
        "imports": ["fw2xy", "num06a", "pb06", "pn06", "pn06a"],
        "tests": {
            "pb06": {
                "calls": {
                    "eraPb06(2400000.5, 50123.9999, &bzeta, &bz, &btheta)": (
                        "bzeta, bz, btheta = pb06(2400000.5, 50123.9999)"
                    )
                }
            },
            "pn06": {
                "calls": {
                    "eraPn06(2400000.5, 53736.0, dpsi, deps, &epsa, rb, rp, rbp, rn, rbpn)": (
                        "epsa, rb, rp, rbp, rn, rbpn = pn06(2400000.5, 53736.0, dpsi, deps)"
                    )
                }
            },
            "pn06a": {
                "calls": {
                    "eraPn06a(2400000.5, 53736.0, &dpsi, &deps, &epsa, rb, rp, rbp, rn, rbpn)": (
                        "dpsi, deps, epsa, rb, rp, rbp, rn, rbpn = pn06a(2400000.5, 53736.0)"
                    )
                }
            },
            "num06a": {
                "calls": {
                    "eraNum06a(2400000.5, 53736, rmatn)": "rmatn = num06a(2400000.5, 53736.0)"
                }
            },
            "fw2xy": {
                "calls": {
                    "eraFw2xy(gamb, phib, psi, eps, &x, &y)": "x, y = fw2xy(gamb, phib, psi, eps)"
                }
            },
        },
    },
    "cio": {
        "imports": [
            "c2i00a",
            "c2i00b",
            "c2ibpn",
            "c2ixy",
            "eo06a",
            "ir",
            "s00",
            "s00a",
            "s00b",
            "s06a",
            "xys00a",
            "xys00b",
            "xys06a",
        ],
        "tests": {
            "s00": {
                "calls": {
                    "s = eraS00(2400000.5, 53736.0, x, y)": "s = s00(2400000.5, 53736.0, x, y)"
                }
            },
            "s00a": {"calls": {"s = eraS00a(2400000.5, 52541.0)": "s = s00a(2400000.5, 52541.0)"}},
            "s00b": {"calls": {"s = eraS00b(2400000.5, 52541.0)": "s = s00b(2400000.5, 52541.0)"}},
            "s06a": {"calls": {"s = eraS06a(2400000.5, 52541.0)": "s = s06a(2400000.5, 52541.0)"}},
            "xys00a": {
                "calls": {
                    "eraXys00a(2400000.5, 53736.0, &x, &y, &s)": (
                        "x, y, s = xys00a(2400000.5, 53736.0)"
                    )
                }
            },
            "xys00b": {
                "calls": {
                    "eraXys00b(2400000.5, 53736.0, &x, &y, &s)": (
                        "x, y, s = xys00b(2400000.5, 53736.0)"
                    )
                }
            },
            "xys06a": {
                "calls": {
                    "eraXys06a(2400000.5, 53736.0, &x, &y, &s)": (
                        "x, y, s = xys06a(2400000.5, 53736.0)"
                    )
                }
            },
            "c2i00a": {
                "calls": {
                    "eraC2i00a(2400000.5, 53736.0, rc2i)": "rc2i = c2i00a(2400000.5, 53736.0)"
                }
            },
            "c2i00b": {
                "calls": {
                    "eraC2i00b(2400000.5, 53736.0, rc2i)": "rc2i = c2i00b(2400000.5, 53736.0)"
                }
            },
            "c2ibpn": {
                "decl": ["rbpn = ir()"],
                "calls": {
                    "eraC2ibpn(2400000.5, 50123.9999, rbpn, rc2i)": (
                        "rc2i = c2ibpn(2400000.5, 50123.9999, rbpn)"
                    )
                },
            },
            "c2ixy": {
                "calls": {
                    "eraC2ixy(2400000.5, 53736, x, y, rc2i)": (
                        "rc2i = c2ixy(2400000.5, 53736.0, x, y)"
                    )
                }
            },
            "eo06a": {
                "calls": {"eo = eraEo06a(2400000.5, 53736.0)": "eo = eo06a(2400000.5, 53736.0)"}
            },
        },
    },
    "sidereal": {
        "imports": ["ee00", "ee00a", "ee00b", "ee06a", "eect00", "gmst00", "gst00a", "gst00b"],
        "tests": {
            "eect00": {
                "calls": {
                    "eect = eraEect00(2400000.5, 53736.0)": "eect = eect00(2400000.5, 53736.0)"
                }
            },
            "ee00": {
                "calls": {
                    "ee = eraEe00(2400000.5, 53736.0, epsa, dpsi)": (
                        "ee = ee00(2400000.5, 53736.0, epsa, dpsi)"
                    )
                }
            },
            "ee00a": {
                "calls": {"ee = eraEe00a(2400000.5, 53736.0)": "ee = ee00a(2400000.5, 53736.0)"}
            },
            "ee00b": {
                "calls": {"ee = eraEe00b(2400000.5, 53736.0)": "ee = ee00b(2400000.5, 53736.0)"}
            },
            "ee06a": {
                "calls": {"ee = eraEe06a(2400000.5, 53736.0)": "ee = ee06a(2400000.5, 53736.0)"}
            },
            "gmst00": {
                "calls": {
                    "theta = eraGmst00(2400000.5, 53736.0, 2400000.5, 53736.0)": (
                        "theta = gmst00(2400000.5, 53736.0, 2400000.5, 53736.0)"
                    )
                }
            },
            "gst00a": {
                "calls": {
                    "theta = eraGst00a(2400000.5, 53736.0, 2400000.5, 53736.0)": (
                        "theta = gst00a(2400000.5, 53736.0, 2400000.5, 53736.0)"
                    )
                }
            },
            "gst00b": {
                "calls": {
                    "theta = eraGst00b(2400000.5, 53736.0)": "theta = gst00b(2400000.5, 53736.0)"
                }
            },
        },
    },
    "terrestrial": {
        "imports": ["c2t00a", "c2t00b", "c2t06a", "c2teqx", "c2tpe", "c2txy", "ir"],
        "tests": {
            "c2t00a": {
                "calls": {
                    "eraC2t00a(tta, ttb, uta, utb, xp, yp, rc2t)": (
                        "rc2t = c2t00a(tta, ttb, uta, utb, xp, yp)"
                    )
                }
            },
            "c2t00b": {
                "calls": {
                    "eraC2t00b(tta, ttb, uta, utb, xp, yp, rc2t)": (
                        "rc2t = c2t00b(tta, ttb, uta, utb, xp, yp)"
                    )
                }
            },
            "c2t06a": {
                "calls": {
                    "eraC2t06a(tta, ttb, uta, utb, xp, yp, rc2t)": (
                        "rc2t = c2t06a(tta, ttb, uta, utb, xp, yp)"
                    )
                }
            },
            "c2teqx": {
                "decl": ["rbpn = ir()", "rpom = ir()"],
                "calls": {"eraC2teqx(rbpn, gst, rpom, rc2t)": "rc2t = c2teqx(rbpn, gst, rpom)"},
            },
            "c2tpe": {
                "calls": {
                    "eraC2tpe(tta, ttb, uta, utb, dpsi, deps, xp, yp, rc2t)": (
                        "rc2t = c2tpe(tta, ttb, uta, utb, dpsi, deps, xp, yp)"
                    )
                }
            },
            "c2txy": {
                "calls": {
                    "eraC2txy(tta, ttb, uta, utb, x, y, xp, yp, rc2t)": (
                        "rc2t = c2txy(tta, ttb, uta, utb, x, y, xp, yp)"
                    )
                }
            },
        },
    },
    "dates": {
        "imports": ["jdcalf"],
        "tests": {
            "jdcalf": {
                "unreturned": ["j"],
                "calls": {"j = eraJdcalf(4, dj1, dj2, iydmf)": "iydmf = jdcalf(4, dj1, dj2)"},
            },
        },
    },
    "ecliptic": {
        "imports": ["eceq06", "eqec06"],
        "tests": {
            "eceq06": {
                "calls": {
                    "eraEceq06(date1, date2, dl, db, &dr, &dd)": (
                        "dr, dd = eceq06(date1, date2, dl, db)"
                    )
                }
            },
            "eqec06": {
                "calls": {
                    "eraEqec06(date1, date2, dr, dd, &dl, &db)": (
                        "dl, db = eqec06(date1, date2, dr, dd)"
                    )
                }
            },
        },
    },
    "sexagesimal": {
        "imports": ["a2af", "a2tf", "af2a", "tf2a", "tf2d"],
        "tests": {
            "a2af": {"calls": {"eraA2af(4, 2.345, &s, idmsf)": "s, idmsf = a2af(4, 2.345)"}},
            "a2tf": {"calls": {"eraA2tf(4, -3.01234, &s, ihmsf)": "s, ihmsf = a2tf(4, -3.01234)"}},
            "af2a": {
                "unreturned": ["j"],
                "calls": {"j = eraAf2a('-', 45, 13, 27.2, &a)": 'a = af2a("-", 45, 13, 27.2)'},
            },
            "tf2a": {
                "unreturned": ["j"],
                "calls": {"j = eraTf2a('+', 4, 58, 20.2, &a)": 'a = tf2a("+", 4, 58, 20.2)'},
            },
            "tf2d": {
                "unreturned": ["j"],
                "calls": {"j = eraTf2d(' ', 23, 55, 10.9, &d)": 'd = tf2d(" ", 23, 55, 10.9)'},
            },
        },
    },
    "pv_helpers": {
        "imports": [
            "cpv",
            "p2pv",
            "p2s",
            "pap",
            "pas",
            "pv2p",
            "pvdpv",
            "pvm",
            "pvup",
            "pvxpv",
            "rm2v",
            "rv2m",
            "s2p",
            "s2xpv",
            "sxpv",
            "zpv",
            "zr",
        ],
        "tests": {
            "cpv": {"decl": ["pv = PV.zeros()"], "calls": {"eraCpv(pv, c)": "c = cpv(pv)"}},
            "p2pv": {
                "decl": ["p = Vec3.zeros()", "pv = PV.zeros()"],
                "calls": {"eraP2pv(p, pv)": "pv = p2pv(p)"},
            },
            "p2s": {
                "decl": ["p = Vec3.zeros()"],
                "calls": {"eraP2s(p, &theta, &phi, &r)": "theta, phi, r = p2s(p)"},
            },
            "pap": {
                "decl": ["a = Vec3.zeros()", "b = Vec3.zeros()"],
                "calls": {"theta = eraPap(a, b)": "theta = pap(a, b)"},
            },
            "pas": {"calls": {"theta = eraPas(al, ap, bl, bp)": "theta = pas(al, ap, bl, bp)"}},
            "pv2p": {"decl": ["pv = PV.zeros()"], "calls": {"eraPv2p(pv, p)": "p = pv2p(pv)"}},
            "pvdpv": {
                "decl": ["a = PV.zeros()", "b = PV.zeros()"],
                "calls": {"eraPvdpv(a, b, adb)": "adb = pvdpv(a, b)"},
            },
            "pvm": {"decl": ["pv = PV.zeros()"], "calls": {"eraPvm(pv, &r, &s)": "r, s = pvm(pv)"}},
            "pvup": {
                "decl": ["pv = PV.zeros()"],
                "calls": {"eraPvup(2920.0, pv, p)": "p = pvup(2920.0, pv)"},
            },
            "pvxpv": {
                "decl": ["a = PV.zeros()", "b = PV.zeros()"],
                "calls": {"eraPvxpv(a, b, axb)": "axb = pvxpv(a, b)"},
            },
            "rm2v": {"decl": ["r = Mat3.zeros()"], "calls": {"eraRm2v(r, w)": "w = rm2v(r)"}},
            "rv2m": {"decl": ["w = Vec3.zeros()"], "calls": {"eraRv2m(w, r)": "r = rv2m(w)"}},
            "s2p": {"calls": {"eraS2p(-3.21, 0.123, 0.456, p)": "p = s2p(-3.21, 0.123, 0.456)"}},
            "s2xpv": {
                "decl": ["pv = PV.zeros()"],
                "calls": {"eraS2xpv(s1, s2, pv, spv)": "spv = s2xpv(s1, s2, pv)"},
            },
            "sxpv": {
                "decl": ["pv = PV.zeros()"],
                "calls": {"eraSxpv(s, pv, spv)": "spv = sxpv(s, pv)"},
            },
            "zpv": {"decl": ["pv = PV.zeros()"], "calls": {"eraZpv(pv)": "pv = zpv()"}},
            "zr": {"decl": ["r = Mat3.zeros()"], "calls": {"eraZr(r)": "r = zr()"}},
        },
    },
}

# What every program starts with: the checks and the names it uses.
HEADER = '''\
"""{title}

Each `t_` function is the test of the same name in ERFA 2.0.1's `t_erfa_c.c`, with its inputs,
expected values and tolerances, translated by `generate_tranche_two.py`. A check that fails
prints a line, as `t_erfa_c.c` does; `main` prints `done` at the end.
"""

{imports}

from check import viv, vvd
'''


def baryon_index(text):
    """C's `a[i][j]` as Baryon's `a[i, j]`."""
    return re.sub(r"\[(\d+)\]\[(\d+)\]", r"[\1, \2]", text)


def convert(source, name, spec):
    """The Baryon function for ERFA's test `t_<name>` and the count of checks it makes."""
    pattern = rf"static void t_{name}\(int \*status\)\n.*?\n\{{(.*?)\n ?\}}\n"
    body = re.search(pattern, source, re.DOTALL).group(1)
    body = re.sub(r"/\*.*?\*/", "", body, flags=re.DOTALL)
    lines = [f"def t_{name}() -> Raises[None, ErfaError]:"]
    lines += ["    " + line for line in spec.get("decl", [])]
    count = 0
    for statement in (re.sub(r"\s+", " ", s).strip() for s in body.split(";")):
        if not statement or re.match(r"^(double|int|char|const)\b", statement):
            continue
        if statement.startswith(("vvd(", "viv(")):
            arguments = [a.strip() for a in statement[4:-1].split(",")]
            if arguments[0] in spec.get("unreturned", []):
                continue
            if re.fullmatch(r"'.'", arguments[1]):
                # A sign character, which `pyerfa` returns as text.
                sign = arguments[0].removeprefix("(int)")
                function = arguments[-3]
                lines.append(f'    vvs({sign}, "{arguments[1][1]}", {function}, {arguments[-2]})')
                count += 1
                continue
            function = arguments[-3].strip('"')
            result = arguments[-2].strip('"')
            values = ", ".join(baryon_index(a) for a in arguments[:-3])
            lines.append(f'    {statement[:3]}({values}, "{function}", "{result}")')
            count += 1
        elif statement.startswith("era") or " = era" in statement:
            if statement not in spec["calls"]:
                sys.exit(f"no Baryon form for `{statement}` in t_{name}")
            lines += ["    " + line for line in spec["calls"][statement].split("\n")]
        else:
            lines.append("    " + baryon_index(statement))
    return "\n".join(lines), count


def main():
    """Writes one program per group, each ending in a `main` that runs every test and prints
    `done`."""
    with open(sys.argv[1]) as test_file:
        source = test_file.read()
    here = os.path.dirname(os.path.abspath(__file__))
    for group, spec in GROUPS.items():
        functions = []
        total = 0
        for name, test in spec["tests"].items():
            function, count = convert(source, name, test)
            functions.append(function)
            total += count
        names = ", ".join(f"`{name}`" for name in spec["tests"])
        title = "\n".join(
            textwrap.wrap(f"ERFA's tests of {names} (roadmap 3.31.2), for `erfa`.", 96)
        )
        body = "\n".join(functions)
        used = [
            name
            for name in ("ErfaError", "Mat3", "PV", "Vec3")
            if name in body or name == "ErfaError"
        ]
        imports = textwrap.wrap(", ".join(used + spec["imports"]), 85, break_on_hyphens=False)
        imports = "\n".join("from erfa import " + line.rstrip(",") for line in imports)
        text = HEADER.format(title=title, imports=imports)
        if "vvs(" in "\n".join(functions):
            text = text.replace("from check import viv, vvd", "from check import viv, vvd, vvs")
        if "helpers" in spec:
            text = text.replace("from erfa import", "from math import isnan\nfrom erfa import")
            text += spec["helpers"]
        text += "\n\n" + "\n\n\n".join(functions) + "\n\n\ndef main() -> Raises[None, ErfaError]:\n"
        text += "".join(f"    t_{name}()\n" for name in spec["tests"])
        text += '    print("done")\n'
        with open(os.path.join(here, f"{group}.byn"), "w") as output:
            output.write(text)
        print(f"{group}.byn: {total} checks")


main()
