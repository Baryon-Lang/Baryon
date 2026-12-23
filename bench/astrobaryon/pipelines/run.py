"""Times the AstroBaryon pipeline benchmark (roadmap 4.2.14.2) in Baryon and AstroPy and prints
one table per pipeline, stage by stage.

Usage, from the repository root, on Linux, with AstroPy 8 and NumPy installed:

    cargo build --release --package driver --package runtime
    python3 bench/astrobaryon/pipelines/run.py --baryon target/release/baryon [--runs 3]

Each pipeline runs in its own process for each run: `pipelines.py` for AstroPy, on one core,
and the pipeline's `main.byn`, built with `baryon build --release`, once on one core and once
on four. A stage's fastest run counts. Cores are chosen with `taskset`, cores 0 and 0 to 3.
The run fails if a pipeline's checksums differ between the sides by more than one part in
10^9, the order of a sum's rounding.
"""

import argparse
import pathlib
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
PIPELINES = ["catalog", "crossmatch", "timeseries"]
TOLERANCE = 1e-9


def run(command):
    """Runs `command` and returns its stage times and checksums, each by name."""
    out = subprocess.run(command, check=True, capture_output=True, text=True).stdout
    stages = {}
    checks = {}
    for line in out.splitlines():
        parts = line.split()
        if parts and parts[0] == "check":
            checks[parts[1]] = float(parts[2])
        elif len(parts) >= 3:
            stages[" ".join(parts[1:-1])] = float(parts[-1])
    return stages, checks


def fastest(command, runs):
    """The fastest time of each stage over `runs` runs of `command`, and the checksums."""
    best = {}
    checks = {}
    for _ in range(runs):
        stages, checks = run(command)
        for name, seconds in stages.items():
            best[name] = min(seconds, best.get(name, seconds))
    return best, checks


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--baryon", default="baryon")
    parser.add_argument("--python", default=sys.executable)
    parser.add_argument("--runs", type=int, default=3)
    parser.add_argument("--only", default=",".join(PIPELINES))
    parser.add_argument("--exposures", type=int, default=2000)
    parser.add_argument("--rows", type=int, default=1_000_000)
    parser.add_argument("--dir", help="the inputs' directory, kept; a temporary one if absent")
    args = parser.parse_args()
    temporary = tempfile.TemporaryDirectory()
    directory = args.dir or temporary.name
    pathlib.Path(directory).mkdir(parents=True, exist_ok=True)
    script = str(HERE / "pipelines.py")
    if not (pathlib.Path(directory) / "catalog.fits").exists():
        subprocess.run([args.python, "-B", script, "make", directory, "--rows", str(args.rows)],
                       check=True)
    failed = False
    for name in args.only.split(","):
        program = pathlib.Path(temporary.name) / name
        subprocess.run([args.baryon, "build", "--release", str(HERE / name), str(program)],
                       check=True, capture_output=True)
        extra = [str(args.exposures)] if name == "timeseries" else []
        astropy, expected = fastest(
            ["taskset", "-c", "0", args.python, "-B", script, name, directory]
            + (["--exposures", str(args.exposures)] if extra else []), args.runs)
        one, checks_one = fastest(["taskset", "-c", "0", str(program), directory] + extra,
                                  args.runs)
        four, checks_four = fastest(["taskset", "-c", "0-3", str(program), directory] + extra,
                                    args.runs)
        print(f"\n{name}")
        print(f"| Stage | AstroPy | Baryon, 1 core | Baryon, 4 cores |")
        print("| --- | --- | --- | --- |")
        totals = [0.0, 0.0, 0.0]
        for stage, seconds in astropy.items():
            if stage == "import":
                continue
            row = [seconds, one.get(stage, 0.0), four.get(stage, 0.0)]
            totals = [a + b for a, b in zip(totals, row)]
            print(f"| {stage} | {row[0]:.3f} | {row[1]:.3f} | {row[2]:.3f} |")
        print(f"| **Total** | **{totals[0]:.3f}** | **{totals[1]:.3f}**, "
              f"{totals[0] / totals[1]:.1f} times | **{totals[2]:.3f}**, "
              f"{totals[0] / totals[2]:.1f} times |")
        print(f"AstroPy's import: {astropy.get('import', 0.0):.3f} s")
        for check, value in expected.items():
            for side in (checks_one, checks_four):
                got = side.get(check)
                if got is None or abs(got - value) > TOLERANCE * abs(value):
                    print(f"checksum {check}: AstroPy {value!r}, Baryon {got!r}")
                    failed = True
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
