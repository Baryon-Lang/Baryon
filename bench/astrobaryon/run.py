"""Times the AstroBaryon benchmark in Baryon and AstroPy and prints one table.

Usage, from the repository root, with AstroPy 8 and NumPy installed:

    cargo build --release --package driver --package runtime
    python3 bench/astrobaryon/run.py --baryon target/release/baryon [--runs 3] [--only a,b]

Each case is timed inside its own process, around the work alone: `main.byn` with
`time.perf_counter`, `astropy_cases.py` the same way. The fastest of `--runs` runs counts. The
cost of starting each side is measured apart and printed under the table: a Baryon program that
does nothing, `python3 -c pass`, and Python importing what the AstroPy cases import. The run
fails if the two sides' checksums differ by more than one part in 10^9, the order of a sum's
rounding.
"""

import argparse
import pathlib
import shutil
import subprocess
import sys
import tempfile
import time

HERE = pathlib.Path(__file__).resolve().parent
# Each case and its size: big enough to take a measurable time on both sides, small enough
# that the slowest side finishes in about half a minute.
SIZES = {
    "angle_parse": 100_000,
    "angle_format": 100_000,
    "earth": 1_000_000,
    "fits_read": 10_000_000,
    "catalog_lookup": 1_000_000,
    "icrs_galactic": 1_000_000,
    "icrs_altaz": 1_000_000,
    "utc_tdb": 1_000_000,
    "erfa_era00": 1_000_000,
    "erfa_nut00a": 10_000,
    "erfa_dtdb": 100_000,
    "erfa_epv00": 10_000,
}
# The sky and time engines are standard-library files no program may import until the public
# `SkyCoord` and array `Time` wrap them, so the benchmark builds `main.byn` in a package that
# holds copies of them, as their own tests do.
LIBRARY = HERE.parents[1] / "crates" / "driver" / "library"
ENGINE = [
    "astrobaryon_config.byn",
    "astrobaryon_ephemeris.byn",
    "astrobaryon_ephemeris_earth.byn",
    "astrobaryon_frames.byn",
    "astrobaryon_frames_bodies.byn",
    "astrobaryon_frames_dated.byn",
    "astrobaryon_frames_many.byn",
    "astrobaryon_time_arithmetic.byn",
    "astrobaryon_time_deltas.byn",
    "astrobaryon_time_scales.byn",
]
# Baryon's `prange` loops run on every core the process may use; AstroPy's cases run on one, so
# Baryon is pinned to one core too where `taskset` exists (Linux).
ONE_CORE = ["taskset", "-c", "0"] if shutil.which("taskset") else []
# Cases that wait for a public interface, named so the table shows them.
WAITING = {
    "cosmology_distances": "waits for the cosmology core (roadmap 4.2.8.1)",
}


def files(directory, sizes):
    """Writes the FITS table and the CSV catalog the file cases read, with AstroPy, and
    returns their paths by case."""
    import numpy as np
    from astropy.table import Table

    n = sizes["fits_read"]
    i = np.arange(n)
    table = Table(
        {
            "ra": 360.0 * ((i + 0.5) / n),
            "dec": -90.0 + 180.0 * (((i * 7919) % n) + 0.5) / n,
            "mag": (5.0 + (i % 1000) / 100.0).astype(np.float32),
        }
    )
    fits_path = directory / "stars.fits"
    table.write(fits_path, overwrite=True)
    n = sizes["catalog_lookup"]
    i = np.arange(n)
    catalog = Table(
        {
            "name": [f"star {k}" for k in range(n)],
            "ra": 360.0 * ((i + 0.5) / n),
            "dec": -90.0 + 180.0 * (((i * 7919) % n) + 0.5) / n,
        }
    )
    csv_path = directory / "catalog.csv"
    catalog.write(csv_path, format="ascii.csv", overwrite=True)
    return {"fits_read": fits_path, "catalog_lookup": csv_path}


def baryon_case(program, case, n, path, runs):
    """The fastest of `runs` in-process times of `case` in Baryon, and its checksum."""
    best, checksum = float("inf"), ""
    for _ in range(runs):
        command = ONE_CORE + [program, case, str(n)] + ([str(path)] if path else [])
        lines = subprocess.run(command, check=True, capture_output=True, text=True).stdout
        seconds, checksum = lines.split()[:2]
        best = min(best, float(seconds))
    return best, checksum


def astropy_case(case, n, path, runs):
    """The fastest of `runs` in-process times of `case` in AstroPy, each in a fresh process so
    no cache carries over, and its checksum."""
    best, checksum = float("inf"), ""
    for _ in range(runs):
        code = (
            "import sys; sys.path.insert(0, sys.argv[1]); import astropy_cases as c; "
            "t, s = c.CASES[sys.argv[2]](int(sys.argv[3]), sys.argv[4] or None); print(t, s)"
        )
        command = [sys.executable, "-B", "-c", code, str(HERE), case, str(n), str(path or "")]
        lines = subprocess.run(command, check=True, capture_output=True, text=True).stdout
        seconds, checksum = lines.split()[:2]
        best = min(best, float(seconds))
    return best, checksum


def agree(ours, theirs):
    """Whether two checksums agree to one part in 10^9."""
    a, b = float(ours), float(theirs)
    return abs(a - b) <= 1e-9 * max(abs(a), abs(b), 1.0)


def startup(command, runs):
    """The fastest wall time of `runs` runs of `command`, in seconds."""
    best = float("inf")
    for _ in range(runs):
        start = time.perf_counter()
        subprocess.run(command, check=True, capture_output=True)
        best = min(best, time.perf_counter() - start)
    return best


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--baryon", default="baryon")
    parser.add_argument("--runs", type=int, default=3)
    parser.add_argument("--only", default="")
    parser.add_argument("--scale", type=float, default=1.0, help="multiplies every size")
    arguments = parser.parse_args()
    cases = [case for case in SIZES if not arguments.only or case in arguments.only.split(",")]
    sizes = {case: max(1, int(size * arguments.scale)) for case, size in SIZES.items()}
    program = HERE.parents[1] / "target" / "bench" / "astrobaryon"
    program.parent.mkdir(parents=True, exist_ok=True)
    failed = False
    with tempfile.TemporaryDirectory() as temporary:
        package = pathlib.Path(temporary) / "package"
        package.mkdir()
        shutil.copy(HERE / "main.byn", package)
        for name in ENGINE:
            shutil.copy(LIBRARY / name, package)
        subprocess.run([arguments.baryon, "build", "--release", package, program], check=True)
        paths = files(pathlib.Path(temporary), sizes)
        print(f"{'case':<16}{'n':>10}{'Baryon':>11}{'AstroPy':>11}{'ratio':>8}  checksum")
        for case in cases:
            n, path = sizes[case], paths.get(case)
            ours, our_sum = baryon_case(program, case, n, path, arguments.runs)
            theirs, their_sum = astropy_case(case, n, path, arguments.runs)
            same = agree(our_sum, their_sum)
            failed = failed or not same
            verdict = "agree" if same else f"DISAGREE {our_sum} {their_sum}"
            print(f"{case:<16}{n:>10}{ours:>11.4f}{theirs:>11.4f}{ours / theirs:>8.2f}  {verdict}")
        for case, why in WAITING.items():
            print(f"{case:<16}{'':>10}{'':>11}{'':>11}{'':>8}  {why}")
    print()
    print(f"start-up: Baryon program {startup([program, 'erfa_era00', '1'], 5):.4f} s, ", end="")
    print(f"python3 -c pass {startup([sys.executable, '-c', 'pass'], 5):.4f} s,")
    imports = "import erfa, numpy, astropy.coordinates, astropy.io.fits, astropy.table"
    print(f"  Python with the AstroPy imports {startup([sys.executable, '-c', imports], 5):.4f} s")
    sys.exit(1 if failed else 0)


main()
