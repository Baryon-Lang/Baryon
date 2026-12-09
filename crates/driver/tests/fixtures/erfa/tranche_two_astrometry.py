"""The ERFA tests of tranche 2's star places and light deflection, for `generate_tranche_two.py`:
per group, the file it writes, the routines it imports from `erfa`, and per ERFA test its
declarations, unreturned statuses and the Baryon form of each ERFA call.
"""

# The arguments of an observer's site and weather, which the `*13` routines all take.
SITE = "utc1, utc2, dut1, elong, phi, hm, xp, yp, phpa, tc, rh, wl"

ASTROMETRY = {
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
    "deflection": {
        "imports": ["LdBody", "apci13", "aticqn", "atciqn", "ldn"],
        "tests": {
            "ldn": {
                "calls": {"eraLdn(n, b, ob, sc, sn)": "sn = ldn(b, ob, sc)"},
                "decl": ["ob = Vec3.zeros()", "sc = Vec3.zeros()"],
            },
            "atciqn": {
                "calls": {
                    "eraApci13(date1, date2, &astrom, &eo)": "astrom, eo = apci13(date1, date2)",
                    "eraAtciqn ( rc, dc, pr, pd, px, rv, &astrom, 3, b, &ri, &di)": (
                        "ri, di = atciqn(rc, dc, pr, pd, px, rv, astrom, b)"
                    ),
                }
            },
            "aticqn": {
                "calls": {
                    "eraApci13(date1, date2, &astrom, &eo)": "astrom, eo = apci13(date1, date2)",
                    "eraAticqn(ri, di, &astrom, 3, b, &rc, &dc)": (
                        "rc, dc = aticqn(ri, di, astrom, b)"
                    ),
                }
            },
        },
    },
}
