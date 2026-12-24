"""Times the galaxy benchmark (roadmap 4.7.41) in Baryon and Photutils 3.2.0, checks that both
measure the same, and prints one table.

Usage, from the repository root, on Linux, with Photutils 3.2.0 installed and a C compiler:

    cargo build --release --package driver --package runtime
    python3 bench/photutils/galaxies/run.py --baryon target/release/baryon [--runs 3]

Each run is one process that measures nine galaxies and times its five steps inside, after the
images are read; `side_by_side.py` runs and compares them. The run fails if a profile or a
curve of growth differs by more than one part in 10^12, or a Sersic fit by one in 10^4, where both
sides estimate the derivatives by differences. The isophotes are only timed: in the faint outskirts
the last bit of a pixel decides where a fit ends, in Photutils too (README.md, "Results"), and
`crates/driver/tests/build/isophote.rs` checks them against recorded fits.
"""

import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from field import write_field  # noqa: E402
from side_by_side import arguments_of, compare  # noqa: E402

TOLERANCE = 1e-12  # the relative difference two results may have
FIT_TOLERANCE = 1e-4  # the same for the Sersic fits


def main():
    """Runs the benchmark and fails when the two sides differ."""
    arguments = arguments_of(__doc__.splitlines()[0]).parse_args()
    worst, compared = compare(HERE, "galaxies.py", write_field, arguments)
    fits = worst.pop("sersic")
    for name in ("isophotes", "ellipse_model"):
        worst.pop(name)
    others = max(worst.values())
    print(f"{compared} results read: Sersic fits at most {fits:.1e} apart relative to the "
          f"value, the profiles and curves {others:.1e}")
    sys.exit(0 if others <= TOLERANCE and fits <= FIT_TOLERANCE else 1)


if __name__ == "__main__":
    main()
