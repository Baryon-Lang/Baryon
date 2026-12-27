# Cosmology reference values from AstroPy

`values.txt` holds the values the build test in
[`../../build/cosmology.rs`](../../build/cosmology.rs) checks the cosmology core against
(roadmap 4.2.8.1): the files `<std>/cosmology_*.byn`, which [`main.byn`](main.byn) imports
as modules of its own package. Each line is a model's name, a quantity's name, the redshift it
was asked at (`-` for a value of the model alone, `z1:z2` for a distance between two redshifts)
and AstroPy's value, written as Python's `repr` writes a float:

```text
Planck18 comoving_distance 1.0 3395.6344711515662
```

[`record.py`](record.py) wrote them with AstroPy 8.0.3 and SciPy 1.18.1 on Python 3.13, Linux
x86-64, which use CODATA 2022 and IAU 2015 constants by default:

```sh
python3 -m venv venv && venv/bin/pip install astropy==8.0.3 scipy==1.18.1
venv/bin/python -W ignore record.py > values.txt
```

The models are the eight built-in parameter sets, `WMAP1` to `Planck18`, and one or two of each
other FLRW class, chosen so that each of AstroPy's integrands runs: no radiation (`Tcmb0 = 0`),
radiation with massless neutrinos, radiation with massive ones, no neutrinos at all (`Neff = 0`),
and open, closed and flat geometry. A `w0wzCDM` model's `wz` is negative, since a positive one
makes `E(z)²` negative before `z = 1100`, where AstroPy raises an error. Neither AstroPy nor
SciPy is needed to run the tests.

`volumes.txt` holds the comoving volume of each curved model at each redshift `values.txt`
records, and of `lcdm_curved` at z = 1e-6, 1e-4 and 0.01, computed to 50 digits with mpmath by
[`volumes.py`](volumes.py) from the recorded curvature and distances. The test checks a curved
model's volume against these instead of AstroPy's, whose closed form loses digits to
cancellation (see [Accuracy](../../../../../docs/reference/astrobaryon-cosmology.md#accuracy)).
To record them again, with mpmath installed: `python3 volumes.py > volumes.txt`.

[`arrays.byn`](arrays.byn) checks the array forms of `<std>/cosmology_arrays.byn` (roadmap
4.2.8.2), which run under `prange`, and `distances`, which derives every distance from one
integral, against the scalar functions: each element must have the same bits. It needs no
recorded values.

[`files.py`](files.py) wrote `files.txt`, the files AstroPy writes for the ten models of
[`files.byn`](files.byn) and what it reads back from them, and `planck18.ecsv`, its file of
`Planck18`: `venv/bin/python -W ignore files.py`. [`mrt.py`](mrt.py) did the same for the
machine-readable tables of [`mrt.byn`](mrt.byn), `mrt.txt` and `planck18.mrt`.
