"""Times the TESS period search in Baryon and in AstroPy on the same light curves, compares
their catalogs star by star, and checks the known planets are found.

Usage, from the repository root, on Linux with 4 cores, with AstroPy 8 and SciPy installed:

    cargo build --release --package driver --package runtime
    python3 bench/applications/tess/fetch.py /tmp/tess
    python3 bench/applications/tess/run.py /tmp/tess --baryon target/release/baryon

`--only` picks from `astropy-4` (four processes), `baryon-4` (four cores), `astropy-1` and
`baryon-1` (one core), run in that order, `--runs` times over, so that a change in the machine's
speed falls on all of them; each one's fastest run counts. Cores are chosen with `taskset`. The
files are read once first, so every run finds them in memory. The run fails when a transit
result differs at all, when a Lomb-Scargle peak moves, or its height or probability differs by
more than `TOLERANCE`, when Baryon's catalog depends on the number of cores, or when a planet of
`known-planets.csv` that is in the data is not found at its period.
"""

import argparse
import csv
import os
import pathlib
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
KINDS = ["astropy-4", "baryon-4", "astropy-1", "baryon-1"]
STEPS = ["total", "read", "clean", "wave", "box"]
TOLERANCE = 1e-10  # on the height of a wave's peak, 0 to 1, and on its probability
LOOSE = ["wave_power", "wave_fap"]


def timed(command, cores):
    """The seconds of each step that `command` prints, run on `cores`."""
    # Four processes each starting NumPy's own threads would share four cores among sixteen.
    settings = dict(os.environ, OMP_NUM_THREADS="1", OPENBLAS_NUM_THREADS="1")
    out = subprocess.run(["taskset", "-c", cores] + command, check=True, stdout=subprocess.PIPE,
                         text=True, env=settings).stdout
    return {name: float(value) for name, value in (line.split() for line in out.splitlines())}


def differences(ours, theirs):
    """Prints how far apart two catalogs are, column by column, and returns what is wrong."""
    import numpy as np

    wrong = []
    for name in theirs.colnames:
        a, b = np.array(ours[name], dtype=float), np.array(theirs[name], dtype=float)
        gap = float(np.max(np.abs(a - b)))
        print(f"  {name:<14} {int((a == b).sum())} of {len(b)} equal, largest gap {gap:.1e}")
        if not gap <= (TOLERANCE if name in LOOSE else 0.0):
            wrong.append(f"{name} differs from AstroPy's by {gap}")
    return wrong


def planets(catalog):
    """Prints the period found for each known planet, and returns those not found.

    A period counts as found when, over all the transits seen, it drifts from the published one
    by less than the transit lasts."""
    wrong = []
    rows = {int(row["tic"]): row for row in catalog}
    with open(HERE / "known-planets.csv", newline="") as file:
        for known in csv.DictReader(file):
            star = rows.get(int(known["tic"]))
            if star is None:
                continue
            off = abs(float(star["period"]) - float(known["period"]))
            found = off * float(star["transits"]) < float(star["duration"])
            print(f"  {known['planet']:<12} published {float(known['period']):.4f} days, found "
                  f"{star['period']:.4f}, {100 * star['depth']:.2f}% deep, "
                  f"{star['transits']} transits, signal to noise {star['depth_snr']:.0f}")
            if not found:
                wrong.append(f"{known['planet']} is not found")
    return wrong


def main():
    """Builds, times, compares."""
    from astropy.table import Table

    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("data", type=pathlib.Path)
    parser.add_argument("--baryon", default="baryon")
    parser.add_argument("--python", default=sys.executable)
    parser.add_argument("--runs", type=int, default=1)
    parser.add_argument("--only", default=",".join(KINDS))
    parser.add_argument("--keep", type=pathlib.Path, help="where to leave the catalogs")
    args = parser.parse_args()
    temporary = tempfile.TemporaryDirectory()
    place = args.keep or pathlib.Path(temporary.name)
    place.mkdir(parents=True, exist_ok=True)
    program = place / "tess"
    subprocess.run([args.baryon, "build", "--release", str(HERE), str(program)], check=True)
    for path in args.data.glob("*_lc.fits"):
        path.read_bytes()
    kinds = [kind for kind in KINDS if kind in args.only.split(",")]
    best = {}
    for _ in range(args.runs):
        for kind in kinds:
            side, count = kind.split("-")
            cores = "0" if count == "1" else "0-3"
            command = [str(program), str(args.data), str(place / f"{kind}.fits")]
            if side == "astropy":
                command = [args.python, "-B", str(HERE / "search.py")] + command[1:]
                command += ["--processes", count]
            seconds = timed(command, cores)
            print(f"{kind}: " + ", ".join(f"{k} {v:.1f}" for k, v in seconds.items()), flush=True)
            if kind not in best or seconds["total"] < best[kind]["total"]:
                best[kind] = seconds
    print("\n| Seconds | " + " | ".join(kinds) + " |")
    print("| --- |" + " --- |" * len(kinds))
    for step in STEPS:
        print(f"| {step} | " + " | ".join(f"{best[kind][step]:.1f}" for kind in kinds) + " |")
    wrong = []
    catalogs = {kind: Table.read(place / f"{kind}.fits") for kind in kinds}
    ours = [kind for kind in kinds if kind.startswith("baryon")]
    for kind in kinds:
        if kind.startswith("astropy") and ours:
            print(f"\n{ours[0]} against {kind}")
            wrong += differences(catalogs[ours[0]], catalogs[kind])
    if len(ours) == 2:
        one, four = ((place / f"{kind}.fits").read_bytes() for kind in ours)
        if one != four:
            wrong.append("Baryon's catalog depends on the number of cores")
    if ours:
        print("\nKnown planets")
        wrong += planets(catalogs[ours[0]])
    for line in wrong:
        print(f"WRONG: {line}")
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
