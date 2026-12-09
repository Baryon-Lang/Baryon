"""The ERFA tests of tranche 2's IAU 1976 to 2006 models, Earth rotation and star places, for
`generate_tranche_two.py`: per group, the file it writes, the routines it imports from `erfa`,
and per ERFA test its declarations, unreturned statuses and the Baryon form of each ERFA call.
"""

# The arguments of an observer's site and weather, which the `*13` routines all take.
SITE = "utc1, utc2, dut1, elong, phi, hm, xp, yp, phpa, tc, rh, wl"
# The sixteen results of `p06e`, and the pointers to them that `eraP06e` takes.
P06E = "eps0, psia, oma, bpa, bqa, pia, bpia, epsa, chia, za, zetaa, thetaa, pa, gam, phi, psi"
P06E_POINTERS = ", ".join("&" + name for name in P06E.split(", "))

MODELS = {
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
        "imports": ["fw2xy", "num06a", "p06e", "pb06", "pn06", "pn06a"],
        "tests": {
            "p06e": {
                "calls": {
                    f"eraP06e(2400000.5, 52541.0, {P06E_POINTERS})": (
                        f"{P06E} = p06e(2400000.5, 52541.0)"
                    )
                }
            },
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
            "fane03",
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
            "fane03": {"calls": {}},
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
    "places": {
        "imports": [
            "apcg13",
            "apci13",
            "apcs13",
            "aper",
            "aper13",
            "apio13",
            "atcc13",
            "atccq",
            "atci13",
            "atciq",
            "atco13",
            "atic13",
            "atio13",
            "atoc13",
            "atoi13",
        ],
        "tests": {
            "apcg13": {
                "calls": {"eraApcg13(date1, date2, &astrom)": "astrom = apcg13(date1, date2)"}
            },
            "apcs13": {
                "decl": ["pv = PV.zeros()"],
                "calls": {
                    "eraApcs13(date1, date2, pv, &astrom)": "astrom = apcs13(date1, date2, pv)"
                },
            },
            "aper": {
                "decl": ["astrom = apcg13(2456165.5, 0.401182685)"],
                "calls": {"eraAper(theta, &astrom)": "astrom = aper(theta, astrom)"},
            },
            "aper13": {
                "decl": ["astrom = apcg13(2456165.5, 0.401182685)"],
                "calls": {"eraAper13(ut11, ut12, &astrom)": "astrom = aper13(ut11, ut12, astrom)"},
            },
            "apio13": {
                "unreturned": ["j"],
                "calls": {f"j = eraApio13({SITE}, &astrom)": (f"astrom = apio13({SITE})")},
            },
            "atciq": {
                "calls": {
                    "eraApci13(date1, date2, &astrom, &eo)": "astrom, eo = apci13(date1, date2)",
                    "eraAtciq(rc, dc, pr, pd, px, rv, &astrom, &ri, &di)": (
                        "ri, di = atciq(rc, dc, pr, pd, px, rv, astrom)"
                    ),
                }
            },
            "atccq": {
                "calls": {
                    "eraApci13(date1, date2, &astrom, &eo)": "astrom, eo = apci13(date1, date2)",
                    "eraAtccq(rc, dc, pr, pd, px, rv, &astrom, &ra, &da)": (
                        "ra, da = atccq(rc, dc, pr, pd, px, rv, astrom)"
                    ),
                }
            },
            "atci13": {
                "calls": {
                    "eraAtci13(rc, dc, pr, pd, px, rv, date1, date2, &ri, &di, &eo)": (
                        "ri, di, eo = atci13(rc, dc, pr, pd, px, rv, date1, date2)"
                    )
                }
            },
            "atic13": {
                "calls": {
                    "eraAtic13(ri, di, date1, date2, &rc, &dc, &eo)": (
                        "rc, dc, eo = atic13(ri, di, date1, date2)"
                    )
                }
            },
            "atcc13": {
                "calls": {
                    "eraAtcc13(rc, dc, pr, pd, px, rv, date1, date2, &ra, &da)": (
                        "ra, da = atcc13(rc, dc, pr, pd, px, rv, date1, date2)"
                    )
                }
            },
            "atco13": {
                "unreturned": ["j"],
                "calls": {
                    (
                        f"j = eraAtco13(rc, dc, pr, pd, px, rv, {SITE}, "
                        "&aob, &zob, &hob, &dob, &rob, &eo)"
                    ): (f"aob, zob, hob, dob, rob, eo = atco13(rc, dc, pr, pd, px, rv, {SITE})")
                },
            },
            "atio13": {
                "unreturned": ["j"],
                "calls": {
                    f"j = eraAtio13(ri, di, {SITE}, &aob, &zob, &hob, &dob, &rob)": (
                        f"aob, zob, hob, dob, rob = atio13(ri, di, {SITE})"
                    )
                },
            },
            "atoc13": {
                "unreturned": ["j"],
                "calls": {
                    f'j = eraAtoc13 ( "R", ob1, ob2, {SITE}, &rc, &dc)': (
                        f'rc, dc = atoc13("R", ob1, ob2, {SITE})'
                    ),
                    f'j = eraAtoc13 ( "H", ob1, ob2, {SITE}, &rc, &dc)': (
                        f'rc, dc = atoc13("H", ob1, ob2, {SITE})'
                    ),
                    f'j = eraAtoc13 ( "A", ob1, ob2, {SITE}, &rc, &dc)': (
                        f'rc, dc = atoc13("A", ob1, ob2, {SITE})'
                    ),
                },
            },
            "atoi13": {
                "unreturned": ["j"],
                "calls": {
                    f'j = eraAtoi13 ( "R", ob1, ob2, {SITE}, &ri, &di)': (
                        f'ri, di = atoi13("R", ob1, ob2, {SITE})'
                    ),
                    f'j = eraAtoi13 ( "H", ob1, ob2, {SITE}, &ri, &di)': (
                        f'ri, di = atoi13("H", ob1, ob2, {SITE})'
                    ),
                    f'j = eraAtoi13 ( "A", ob1, ob2, {SITE}, &ri, &di)': (
                        f'ri, di = atoi13("A", ob1, ob2, {SITE})'
                    ),
                },
            },
        },
    },
}
