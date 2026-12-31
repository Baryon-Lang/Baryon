"""Writes the files of `crates/driver/tests/build/gimp_filters.rs`: has GIMP save `filters*.xcf`,
whose layers have filters, and what it shows of them, `filters-seen.xcf` and
`filters-stack-seen.xcf`. Run it as root, with NumPy and Pillow, after `../gimp/prepare_gimp.sh`:

    python3 record_filters.py /opt/gimp

The tiles are packed again as DEFLATE streams, which GIMP reads as well, where that makes a
file smaller.
"""

import os
import shutil
import sys

from PIL import Image

import record


def main():
    """Records the files."""
    root = os.path.join(sys.argv[1], "root")
    work = os.path.join(root, "work", "filters")
    shutil.rmtree(work, ignore_errors=True)
    os.makedirs(work)
    for name in ["filters.py", "inside_gimp_filters.py"]:
        shutil.copy(os.path.join(record.HERE, name), work)
    pictures = os.path.join(record.HERE, "..", "gimp")
    shutil.copy(os.path.join(pictures, "spot.png"), work)
    with Image.open(os.path.join(pictures, "soft.png")) as soft:
        soft.crop((0, 0, 16, 14)).save(os.path.join(work, "soft.png"))
    record.run(root, "exec(open('/work/filters/inside_gimp_filters.py').read())")
    for name in sorted(os.listdir(work)):
        if name.endswith(".xcf"):
            with open(f"{work}/{name}", "rb") as file:
                data = file.read()
            with open(f"{record.HERE}/{name}", "wb") as file:
                file.write(min(record.repacked(data, 2), data, key=len))


if __name__ == "__main__":
    main()
