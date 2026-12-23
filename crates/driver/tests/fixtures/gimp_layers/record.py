"""Writes the reference files of `crates/driver/tests/build/gimp_layers.rs`: makes small pictures,
has GIMP put them together as layers, and keeps what it gives. Run it as root, with NumPy, after
`../gimp/prepare_gimp.sh`:

    sh ../gimp/prepare_gimp.sh /opt/gimp
    python3 record.py /opt/gimp
"""

import importlib.util
import os
import shutil
import subprocess
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
SPECIFICATION = importlib.util.spec_from_file_location(
    "gimp_record", os.path.join(HERE, "..", "gimp", "record.py")
)
shared = importlib.util.module_from_spec(SPECIFICATION)
SPECIFICATION.loader.exec_module(shared)


def mask():
    """A mask that is clear in its first four rows, full in the next four, then at random."""
    shares = np.random.default_rng(9).random((20, 20)).astype("<f4")
    shares[:4], shares[4:8] = 0.0, 1.0
    return shares


def main():
    """Runs GIMP and keeps the results."""
    root = os.path.join(sys.argv[1], "root")
    work = os.path.join(root, "work")
    pictures = {
        "below": shared.layer(1),
        "above": shared.layer(2),
        "third": shared.layer(3),
        "small": shared.layer(5)[:9, :11],
    }
    for name, picture in pictures.items():
        shared.png(os.path.join(HERE, name + ".png"), picture)
        shutil.copy(os.path.join(HERE, name + ".png"), work)
    np.save(os.path.join(HERE, "mask.npy"), mask())
    mask().tofile(os.path.join(work, "mask.raw"))
    for script in ["cases.py", "inside_gimp.py"]:
        shutil.copy(os.path.join(HERE, script), work)
    environment = {
        "HOME": "/root",
        "LANG": "C.UTF-8",
        "PATH": "/usr/bin:/usr/sbin",
        "LD_LIBRARY_PATH": "/usr/lib/x86_64-linux-gnu",
    }
    command = ["chroot", root, "/usr/bin/gimp-console", "-i", "-d", "-f"]
    command += ["--batch-interpreter=python-fu-eval"]
    command += ["-b", "exec(open('/work/inside_gimp.py').read())", "--quit"]
    subprocess.run(command, env=environment, check=True, timeout=300)
    for name in ["layers", "changes"]:
        data = np.fromfile(os.path.join(work, name + ".raw"), "<f4")
        np.save(os.path.join(HERE, name + ".npy"), data.reshape(-1, 20, 20, 4))


if __name__ == "__main__":
    main()
