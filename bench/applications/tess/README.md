# TESS period search

A search of real light curves from NASA's TESS satellite for waves and for planets, written in
Baryon and in AstroPy, timed on the same files and held against the truth. It is part of the
1.0.0 release demo; [the plan](../../../docs/design/tess-period-search-demo.md) says why it looks
the way it does and what each step computes.

| File | What it is |
| --- | --- |
| [`main.byn`](main.byn), [`light_curve.byn`](light_curve.byn), [`star.byn`](star.byn), [`folded.byn`](folded.byn) | The search: read, clean, search, list the candidates and draw them |
| [`search.py`](search.py) | The same search with AstroPy, SciPy and NumPy |
| [`fetch.py`](fetch.py) | Downloads a sample of a sector, or all of it, from the archive's public copy |
| [`run.py`](run.py) | Times both programs and compares their catalogs star by star |
| [`known-planets.csv`](known-planets.csv) | Six published planets in the sector, with the paper each period is from |
| [`detections.py`](detections.py) | Fetches what NASA's own search found in the sample |
| [`plant.py`](plant.py) | Plants transits of known period, depth and length in quiet stars |
| [`accuracy.py`](accuracy.py) | Holds the catalogs against the planted transits, NASA's detections and 50-digit arithmetic |

## Run it

From the repository root, on Linux with 4 cores, and Python with `astropy`, `scipy` and
`mpmath`:

```sh
cargo build --release --package driver --package runtime
cd bench/applications/tess
python3 fetch.py /tmp/tess                          # 1,000 stars, 1.9 GB
python3 run.py /tmp/tess --baryon ../../../target/release/baryon --keep /tmp/catalogs
/tmp/catalogs/tess /tmp/tess stars.fits --figure planets.png
```

The last line lists the stars that may have a planet and draws the strongest six, folded on their
periods. For the accuracy figures:

```sh
python3 detections.py /tmp/tess
python3 accuracy.py nasa /tmp/tess/nasa-detections.csv /tmp/catalogs/*-4.fits
python3 accuracy.py waves /tmp/tess /tmp/catalogs/baryon-4.fits /tmp/catalogs/astropy-4.fits
python3 plant.py /tmp/tess /tmp/catalogs/baryon-4.fits /tmp/planted
/tmp/catalogs/tess /tmp/planted planted-baryon.fits
python3 search.py /tmp/planted planted-astropy.fits --processes 4
python3 accuracy.py planted /tmp/planted/truth.csv planted-*.fits
```
