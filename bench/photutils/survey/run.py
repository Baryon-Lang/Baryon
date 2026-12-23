"""Times the survey benchmark (roadmap 4.7.37) in Baryon and Photutils 3.1.1, checks that both
measure the same, and prints one table.

Usage, from the repository root, on Linux, with Photutils 3.1.1 installed and a C compiler:

    cargo build --release --package driver --package runtime
    python3 bench/photutils/survey/run.py --baryon target/release/baryon [--runs 3] [--side 2048]

Each run is one process that measures the whole field and times its eight steps inside, after the
image is read. A step's fastest run counts. Photutils runs on one core with its libraries held to
one thread, and Baryon once on every core and once on one, chosen with `taskset`. A first run of
each side saves every result: the run fails if a value differs by more than one part in 10^12, or
10^6 for the grouped PSF fits, where Photutils estimates the derivatives, or if a source is
missing on one side. `../side_by_side.py` runs both and compares them.
"""

import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from field import write_field  # noqa: E402
from side_by_side import arguments_of, compare  # noqa: E402

TOLERANCE = 1e-12  # the relative difference two results may have
FIT_TOLERANCE = 1e-6  # the same for the PSF fits


def main():
    """Runs the benchmark and fails when the two sides differ."""
    parser = arguments_of(__doc__.splitlines()[0])
    parser.add_argument("--side", type=int, default=2048, help="the field's rows and columns")
    arguments = parser.parse_args()
    worst, compared = compare(
        HERE, "survey.py", lambda directory: write_field(directory, arguments.side), arguments)
    fits = worst.pop("psf")
    others = max(worst.values())
    print(f"{compared} results compared: PSF fits at most {fits:.1e} apart relative to the value, "
          f"the rest {others:.1e}")
    sys.exit(0 if others <= TOLERANCE and fits <= FIT_TOLERANCE else 1)


if __name__ == "__main__":
    main()
