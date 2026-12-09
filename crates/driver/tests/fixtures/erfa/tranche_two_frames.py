"""The ERFA tests of tranche 2's frames, projections, dates, angles, vector helpers and
`plan94`, for `generate_tranche_two.py`: per group, the file it writes, the routines it imports
from `erfa`, and per ERFA test its declarations, unreturned statuses and the Baryon form of each
ERFA call.
"""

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


FRAMES = {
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
    "plan94": {
        "imports": ["plan94"],
        "tests": {
            "plan94": {
                "unreturned": ["j"],
                "calls": {
                    # An `np` outside 1 to 8 raises; ERFA's checks of the zeroed result stay.
                    "j = eraPlan94(2400000.5, 1e6, 0, pv)": (
                        "try:\n    pv = plan94(2400000.5, 1e6, 0)\nexcept ErfaError:\n"
                        "    pv = PV.zeros()"
                    ),
                    "j = eraPlan94(2400000.5, 1e6, 10, pv)": (
                        "try:\n    pv = plan94(2400000.5, 1e6, 10)\nexcept ErfaError:\n"
                        "    pv = PV.zeros()"
                    ),
                    "j = eraPlan94(2400000.5, -320000, 3, pv)": (
                        "pv = plan94(2400000.5, -320000.0, 3)"
                    ),
                    "j = eraPlan94(2400000.5, 43999.9, 1, pv)": (
                        "pv = plan94(2400000.5, 43999.9, 1)"
                    ),
                },
            },
        },
    },
}
