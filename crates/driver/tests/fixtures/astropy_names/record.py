"""Writes `public_names.txt`, the names the AstroPy transition guide's coverage list must account
for (roadmap 4.2.11): every name in a literal `__all__` of AstroPy 8.0.3's source outside its
tests, in the subpackages AstroBaryon has started, one per line as `<subpackage> <name>`,
sorted. A computed `__all__`, such as `astropy.io.fits`'s own, which joins its files' lists, is
skipped: the files' lists hold its names.

Run with AstroPy 8.0.3 installed: `python3 record.py` in this directory.
"""

import ast
import pathlib

import astropy

HERE = pathlib.Path(__file__).parent
SUBPACKAGES = [
    "constants",
    "convolution",
    "coordinates",
    "cosmology",
    "io/fits",
    "modeling",
    "nddata",
    "stats",
    "table",
    "time",
    "timeseries",
    "units",
    "utils/iers",
    "visualization",
    "wcs",
]


def public_names(root):
    """`(subpackage, name)` for every name in a literal `__all__` of each subpackage of the
    package at `root`, outside its tests."""
    names = set()
    for subpackage in SUBPACKAGES:
        base = root / subpackage
        for path in sorted(base.rglob("*.py")):
            if "tests" in path.relative_to(base).parts:
                continue
            for node in ast.parse(path.read_text()).body:
                targets = getattr(node, "targets", [])
                if isinstance(node, ast.Assign) and any(
                    getattr(target, "id", None) == "__all__" for target in targets
                ):
                    try:
                        listed = ast.literal_eval(node.value)
                    except ValueError:
                        continue
                    key = subpackage.replace("/", ".")
                    names.update((key, name) for name in listed)
    return sorted(names)


if __name__ == "__main__":
    assert astropy.__version__ == "8.0.3", astropy.__version__
    names = public_names(pathlib.Path(astropy.__file__).parent)
    (HERE / "public_names.txt").write_text("".join(f"{key} {name}\n" for key, name in names))
