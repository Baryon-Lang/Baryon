#!/usr/bin/env python3
"""Runs the fuzz generators: random Baryon programs, each checked against a Python twin.

Each generator in this directory turns a seed into two programs that should print the same
thing: `main.byn`, in Baryon, and a twin in Python. This script builds the Baryon program in a
debug build and with `--release`, runs both under Valgrind, runs the twin, and reports any seed
where the three disagree, a build fails, a program crashes or hangs, or Valgrind reports a memory
error or a definite leak. The nightly fuzzing workflow (`.github/workflows/fuzz.yml`, roadmap
1.18.3) runs it on `main`; `README.md` beside it says how to run one seed again.

Usage:

    python3 fuzz.py --baryon target/release/baryon --seeds 0:200 ownership control_flow
    python3 fuzz.py --baryon target/release/baryon --seed 1234 --keep failures arrays

Exit status 0 when every seed passes, 1 when any fails, and 2 for a usage error.
"""

import argparse
import concurrent.futures
import dataclasses
import importlib
import os
import shutil
import subprocess
import sys
import tempfile
import time

GENERATORS = ("ownership", "control_flow", "struct_modes", "arrays", "features", "sets")
"""The generator modules, each a file in this directory, in the order a run takes them."""

VALGRIND = ["valgrind", "--quiet", "--error-exitcode=42"]
"""Valgrind, which exits with 42 on a memory error."""

LEAKS = ["--leak-check=full", "--errors-for-leak-kinds=definite"]
"""Valgrind's flags that make a definite leak an error too, as the ownership sweep runs it. A
program that panics ends without freeing what it holds, so these are left out where the twin
says the program must panic."""

MEMORY_ERROR = 42
"""The exit status `VALGRIND` gives a program with a memory error, or with `LEAKS`, a
definite leak."""

PANIC = 101
"""The exit status of a Baryon program that panics."""


@dataclasses.dataclass
class Settings:
    """What every seed of a run shares."""

    baryon: str
    """The `baryon` executable, with `libruntime.a` beside it."""
    valgrind: bool
    """Whether the programs run under Valgrind."""
    timeout: int
    """Seconds a build or a program may take before it counts as hung."""
    keep: str | None
    """Where a failing seed's programs and outputs are copied, or `None` to keep nothing."""


@dataclasses.dataclass
class Result:
    """What one seed of one generator gave."""

    generator: str
    seed: int
    failure: str | None
    """What went wrong, in one line, or `None` when the seed passed."""
    seconds: float

    def reproduce(self):
        """The command that runs this seed again and keeps its programs."""
        script = "crates/driver/tests/fuzz/fuzz.py"
        return f"python3 {script} --seed {self.seed} --keep fuzz-failures {self.generator}"


def run_seed(generator, seed, settings):
    """Builds and runs one seed of `generator`, and returns its `Result`."""
    started = time.monotonic()
    module = importlib.import_module(generator)
    with tempfile.TemporaryDirectory(prefix=f"fuzz-{generator}-{seed}-") as work:
        failure = check(module, seed, work, settings)
        if failure is not None and settings.keep is not None:
            kept = os.path.join(settings.keep, f"{generator}-{seed}")
            shutil.rmtree(kept, ignore_errors=True)
            shutil.copytree(work, kept, ignore=shutil.ignore_patterns("debug", "release"))
            with open(os.path.join(kept, "failure.txt"), "w", encoding="utf-8") as file:
                file.write(failure + "\n")
    return Result(generator, seed, failure, time.monotonic() - started)


def check(module, seed, work, settings):
    """Writes the seed's two programs into `work`, runs them, and returns the failure or `None`."""
    baryon, python = module.program(seed)
    package = os.path.join(work, "package")
    os.makedirs(package)
    write(os.path.join(package, "main.byn"), baryon)
    write(os.path.join(work, "twin.py"), python)

    twin = run([sys.executable, "-I", "twin.py"], work, settings.timeout)
    if twin is None:
        return "the Python twin hung"
    write(os.path.join(work, "twin.out"), twin.stdout)
    expect_panic = twin.returncode != 0
    if expect_panic and not getattr(module, "EXCEPTION_MEANS_PANIC", False):
        last = (twin.stderr.strip().splitlines() or ["no message"])[-1]
        return f"the Python twin failed, a generator bug: {last}"

    for mode in ("debug", "release"):
        flags = ["--release"] if mode == "release" else []
        build = run([settings.baryon, "build", *flags, package, mode], work, settings.timeout)
        if build is None:
            return f"the {mode} build hung"
        if build.returncode != 0:
            first = (build.stdout + build.stderr).strip().splitlines()[:1] or ["no message"]
            write(os.path.join(work, f"{mode}.build"), build.stdout + build.stderr)
            return f"the {mode} build failed: {first[0]}"
        command = [f"./{mode}"]
        if settings.valgrind:
            command = VALGRIND + ([] if expect_panic else LEAKS) + command
        program = run(command, work, settings.timeout)
        if program is None:
            return f"the {mode} program hung"
        write(os.path.join(work, f"{mode}.out"), program.stdout)
        write(os.path.join(work, f"{mode}.err"), program.stderr)
        failure = compare(module, mode, program, twin, expect_panic)
        if failure is not None:
            return failure
    return None


def compare(module, mode, program, twin, expect_panic):
    """The way the `mode` build's run differs from the twin's, or `None` when it does not.

    A twin that raised, where the generator allows it, means the Baryon program must panic
    after printing what the twin printed, or a first part of it. A generator may also define
    `normalize(output)`, applied to both outputs before they are compared, and
    `check(output, twin_errors)`, which returns what else is wrong with the program's output,
    given the twin's standard error, or `None`.
    """
    normalize = getattr(module, "normalize", lambda output: output)
    got, expected = normalize(program.stdout), normalize(twin.stdout)
    if program.returncode == MEMORY_ERROR:
        lines = program.stderr.strip().splitlines()
        found = " / ".join(lines[:3])
        return f"Valgrind found a memory error or a leak in the {mode} program: {found}"
    if expect_panic:
        if program.returncode == PANIC and expected.startswith(got):
            return None
        return f"the twin raised, but the {mode} program exited with {program.returncode}"
    if program.returncode != 0:
        lines = program.stderr.strip().splitlines()
        return f"the {mode} program exited with {program.returncode}: {' / '.join(lines[:2])}"
    if got != expected:
        difference = first_difference(got, expected)
        return f"the {mode} program printed something else: {difference}"
    extra = getattr(module, "check", None)
    problem = extra(program.stdout, twin.stderr) if extra else None
    if problem is not None:
        return f"the {mode} program: {problem}"
    return None


def first_difference(got, expected):
    """Where `got` first differs from `expected`, line by line, in one line of text."""
    got_lines, expected_lines = got.splitlines(), expected.splitlines()
    for number, (line, wanted) in enumerate(zip(got_lines, expected_lines), start=1):
        if line != wanted:
            return f"line {number} is {line!r}, the twin's is {wanted!r}"
    return f"{len(got_lines)} lines where the twin printed {len(expected_lines)}"


def run(command, directory, timeout):
    """Runs `command` in `directory` and returns the finished process, or `None` if it hung."""
    try:
        return subprocess.run(
            command,
            cwd=directory,
            capture_output=True,
            text=True,
            errors="replace",
            timeout=timeout,
        )
    except subprocess.TimeoutExpired:
        return None


def write(path, text):
    """Writes `text` to the file `path`."""
    with open(path, "w", encoding="utf-8") as file:
        file.write(text)


def seeds(arguments):
    """The seeds a run covers, from `--seed` or `--seeds FIRST:LAST` (LAST excluded)."""
    if arguments.seed is not None:
        return [arguments.seed]
    first, _, last = arguments.seeds.partition(":")
    return list(range(int(first), int(last)))


def summary(results, settings):
    """A Markdown report of the failures in `results`, for the issue the workflow opens."""
    failures = [result for result in results if result.failure is not None]
    lines = [f"{len(failures)} of {len(results)} seeds failed against `{settings.baryon}`.", ""]
    for result in failures:
        lines.append(f"- `{result.generator}` seed {result.seed}: {result.failure}")
        lines.append(f"  Run it again: `{result.reproduce()}`")
    return "\n".join(lines) + "\n"


def main():
    """Parses the command line, runs every seed of every generator named, and reports."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("generators", nargs="*", default=list(GENERATORS), metavar="generator")
    parser.add_argument("--baryon", default="target/release/baryon")
    chosen = parser.add_mutually_exclusive_group()
    chosen.add_argument("--seeds", default="0:20", help="FIRST:LAST, LAST excluded")
    chosen.add_argument("--seed", type=int, help="one seed")
    parser.add_argument("--jobs", type=int, default=os.cpu_count() or 1)
    parser.add_argument("--timeout", type=int, default=300)
    parser.add_argument("--keep", help="copy each failing seed's files to this directory")
    parser.add_argument("--no-valgrind", action="store_true")
    parser.add_argument("--summary", help="write a Markdown report of the failures here")
    arguments = parser.parse_args()
    unknown = [name for name in arguments.generators if name not in GENERATORS]
    if unknown:
        parser.error(f"no generator named {', '.join(unknown)}; there are {', '.join(GENERATORS)}")

    settings = Settings(
        baryon=os.path.abspath(arguments.baryon),
        valgrind=not arguments.no_valgrind,
        timeout=arguments.timeout,
        keep=os.path.abspath(arguments.keep) if arguments.keep else None,
    )
    # The generators are imported from this directory, which is in the repository, so no
    # compiled bytecode is left beside them.
    sys.dont_write_bytecode = True
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    work = [(generator, seed) for generator in arguments.generators for seed in seeds(arguments)]
    results = []
    with concurrent.futures.ThreadPoolExecutor(arguments.jobs) as pool:
        futures = [pool.submit(run_seed, generator, seed, settings) for generator, seed in work]
        for future in futures:
            result = future.result()
            results.append(result)
            if result.failure is None:
                print(
                    f"ok   {result.generator} seed {result.seed} ({result.seconds:.0f} s)",
                    flush=True,
                )
            else:
                print(f"FAIL {result.generator} seed {result.seed}: {result.failure}", flush=True)
                print(f"     run it again: {result.reproduce()}", flush=True)

    failed = sum(result.failure is not None for result in results)
    print(f"{len(results) - failed} of {len(results)} seeds passed")
    if arguments.summary:
        write(arguments.summary, summary(results, settings))
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
