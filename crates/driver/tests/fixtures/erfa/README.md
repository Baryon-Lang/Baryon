# ERFA test fixtures

These programs check `erfa`, Baryon's port of the
[ERFA](https://github.com/liberfa/erfa) astronomy routines (roadmap 3.31.1), against ERFA's own
tests. `crates/driver/tests/build/erfa.rs` builds and runs each one.

| File | What it holds |
| --- | --- |
| `check.byn` | `vvd`, `viv` and `vvs`, the checks of `t_erfa_c.c`, which print a failure. |
| `vectors.byn` | The tests of the vector and matrix routines. |
| `times.byn` | The tests of the calendar and time-scale routines. |
| `rotation.byn` | The tests of precession, nutation and Earth rotation. |
| `astrometry.byn` | The tests of the astrometry routines and the `Astrom` context. |
| `stars.byn` | The tests of star motion, the ephemerides and the geodetic routines. |
| `errors.byn` | Failure statuses and `pyerfa`'s message for each. Written by hand. |
| `translate.py` | The script that writes the five test programs from `t_erfa_c.c`. |

A program passes when it prints only `done`. Values are checked with the tolerances
`t_erfa_c.c` uses; most results match ERFA's C code bit for bit.

## Regenerating a fixture

`translate.py` reads ERFA 2.0.1's `src/t_erfa_c.c` and needs `pyerfa` installed, since `pyerfa`'s
docstrings give each routine's argument and result order, which `erfa` follows
([decision 0039](../../../../../docs/decisions/0039-astrobaryon-keeps-astropy-names.md)).

```sh
git clone --branch v2.0.1 --depth 1 https://github.com/liberfa/erfa /tmp/erfa
pip install pyerfa
python3 translate.py /tmp/erfa/src/t_erfa_c.c vectors.byn \
    "ERFA's tests of its vector and matrix routines (roadmap 3.31.1), for \`erfa\`." \
    anp anpm c2s s2c cp cr d2tf ir pdp pm pmp pn ppp ppsp pv2s pvmpv pvppv pvu pxp rx rxp rxpv \
    rxr ry rz s2pv sepp seps sxp tr trxp trxpv zp
```

The routine list for each file is the list of `t_` calls in its `main`. The script writes the
file whole; a hand edit is lost on the next run, so fix the script instead. A line it cannot
translate comes out as `# UNTRANSLATED:`, which a finished fixture never contains.
