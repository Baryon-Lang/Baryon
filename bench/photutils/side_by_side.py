"""What the benchmarks that measure one whole field share: the survey field and the galaxy field.

Each is a directory with `main.byn` and a Python program that measure the same field step for step.
Both print a line `<step> <seconds>` for each step and, given a second argument, save its results
in the field's directory, as `baryon_<name>.npy` and `photutils_<name>.npy`. `compare` builds and
runs both, checks the results against each other and prints a table of the times.

The results are compared with Python on Baryon's own `sin`, `exp` and `**`, which give the float
nearest the exact value, as the tests' references are recorded (`crates/driver/tests/fixtures/
rounded/README.md`). The C library's are now and then one last bit off, and a fit that repeats until
it settles can stop a step earlier or later for that. The times are of Python as it is installed.
"""

import argparse
import os
import pathlib
import subprocess
import sys
import tempfile
import time

import numpy as np

# Below this a value counts as this in the relative difference: a background measured as zero to
# within rounding, in counts, has no digits to compare.
SMALLEST = 1e-3
# One thread for NumPy's libraries, which Baryon does not use.
SINGLE = {name: "1" for name in ("OMP_NUM_THREADS", "OPENBLAS_NUM_THREADS", "MKL_NUM_THREADS")}


class Steps:
    """Times each step, and saves its results when `kept`."""

    def __init__(self, folder, kept):
        self.folder = folder
        self.kept = kept
        self.last = time.perf_counter()

    def done(self, name, **results):
        """Prints how long the step `name` took, then saves its results outside the time."""
        print(name, f"{time.perf_counter() - self.last:.6f}")
        if self.kept:
            for key, values in results.items():
                rows = np.atleast_2d(np.asarray(values, dtype=float))
                np.save(self.folder / f"photutils_{key}.npy", rows)
        self.last = time.perf_counter()


def fastest(command, runs):
    """The fastest time of each step over `runs` runs of `command`, by the step's name."""
    best = {}
    for _ in range(runs):
        printed = subprocess.run(command, check=True, capture_output=True, text=True,
                                 env=os.environ | SINGLE).stdout
        for line in printed.splitlines():
            name, seconds = line.split()
            best[name] = min(float(seconds), best.get(name, float("inf")))
    return best


def differences(directory):
    """The largest relative difference between the two sides' saved results, by the name they are
    saved under, infinite where one side has a value or a source that the other lacks; and how
    many values were compared."""
    worst, compared = {}, 0
    for path in sorted(directory.glob("photutils_*.npy")):
        name = path.stem.removeprefix("photutils_")
        theirs = np.load(path)
        ours = np.load(directory / f"baryon_{name}.npy")
        if ours.shape != theirs.shape or np.any(np.isnan(ours) != np.isnan(theirs)):
            worst[name] = float("inf")
            continue
        off = np.abs(ours - theirs) / np.maximum(np.abs(theirs), SMALLEST)
        worst[name] = float(np.nanmax(off))
        compared += theirs.size
    return worst, compared


def arguments_of(description):
    """The command line every one of these benchmarks takes."""
    parser = argparse.ArgumentParser(description=description)
    parser.add_argument("--baryon", default="baryon")
    parser.add_argument("--runs", type=int, default=3)
    return parser


def rounded_functions(repository):
    """The environment that runs Python on Baryon's correctly rounded functions, whose shared
    library is built from the runtime beside the compiler."""
    library = repository / "target" / "bench" / "libm_rounded.so"
    source = repository / "crates" / "driver" / "tests" / "fixtures" / "rounded" / "libm.c"
    subprocess.run(
        ["cc", "-O2", "-fno-builtin", "-shared", "-fPIC", "-Wl,--exclude-libs,ALL", "-o", library,
         source, repository / "target" / "release" / "libruntime.a", "-lpthread", "-ldl", "-lm"],
        check=True)
    return {"LD_PRELOAD": str(library),
            "NPY_DISABLE_CPU_FEATURES": "X86_V3 X86_V4 AVX512_ICL AVX512_SPR"}


def compare(here, script, write_field, arguments):
    """Builds `main.byn` in the directory `here`, has `write_field` write the field into a
    temporary directory, measures it with both programs, prints the table of times and gives each
    result's largest difference by name, and how many values were compared."""
    repository = here.parents[2]
    program = repository / "target" / "bench" / f"photutils_{here.name}"
    program.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run([arguments.baryon, "build", "--release", here, program], check=True)
    with tempfile.TemporaryDirectory() as temporary:
        directory = pathlib.Path(temporary)
        write_field(directory)
        photutils = [sys.executable, here / script, directory]
        subprocess.run([*photutils, "keep"], check=True, capture_output=True,
                       env=os.environ | SINGLE | rounded_functions(repository))
        subprocess.run([program, directory, "keep"], check=True, capture_output=True)
        worst, compared = differences(directory)
        theirs = fastest(["taskset", "-c", "0", *photutils], arguments.runs)
        ours = fastest([program, directory], arguments.runs)
        alone = fastest(["taskset", "-c", "0", program, directory], arguments.runs)
    print(f"{'step':<14}{'Photutils':>10}{'Baryon':>9}{'1 core':>9}{'faster':>9}{'1 core':>9}")
    for times in (theirs, ours, alone):
        times["total"] = sum(times.values())
    for step, seconds in theirs.items():
        print(f"{step:<14}{seconds:>10.3f}{ours[step]:>9.3f}{alone[step]:>9.3f}"
              f"{seconds / ours[step]:>9.1f}{seconds / alone[step]:>9.1f}")
    print(f"\nBaryon on {os.cpu_count()} cores and on one; seconds, fastest of {arguments.runs}")
    return worst, compared
