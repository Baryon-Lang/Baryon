"""Has GIMP open the files `written-*.xcf` that `write.byn` writes, and compares what it shows
with what it shows for the files they were made from. Run it as root after `record_older.py`, with
the folder that holds the new files, and copy them here when it finds no difference:

    python3 check_written.py /opt/gimp folder
"""

import os
import shutil
import sys

import numpy as np

import record

NAMES = [
    "layers", "rgb-u16-non-linear", "gray-u8-non-linear", "gray-float-non-linear", "older-modes",
]


def main():
    """Compares each file, and says how far the farthest pixel is."""
    root = os.path.join(sys.argv[1], "root")
    work = os.path.join(root, "work", "xcf")
    for name in NAMES:
        shutil.copy(os.path.join(sys.argv[2], f"written-{name}.xcf"), work)
    record.gimp(root, "view", [f"written-{name}" for name in NAMES])
    for name in NAMES:
        new = np.fromfile(f"{work}/written-{name}.view", "<f4").reshape(-1, 4)
        old = np.fromfile(f"{work}/{name}.view", "<f4").reshape(-1, 4)
        for seen in [new, old]:
            seen[:, :3] *= seen[:, 3:]
        print(name, np.abs(new - old).max())


if __name__ == "__main__":
    main()
