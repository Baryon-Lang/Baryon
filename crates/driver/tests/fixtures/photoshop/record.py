"""Writes the reference files of `crates/driver/tests/build/photoshop.rs`. Run it as root, with
NumPy and psd-tools, after `../gimp/prepare_gimp.sh`, with the folder that holds the files that
`write.byn` wrote:

    sh ../gimp/prepare_gimp.sh /opt/gimp
    python3 record.py /opt/gimp folder

It has GIMP save files of `../gimp_xcf` as Photoshop files and show them, has psd-tools show the
files of `write.byn`, and copies those here. GIMP and psd-tools are run as finished programs.
"""

import os
import shutil
import subprocess
import sys

import numpy as np
from psd_tools import PSDImage
from psd_tools.composite import composite

HERE = os.path.dirname(os.path.abspath(__file__))
GIMP = [
    "layers.psd", "gray-u8-non-linear.psd", "rgb-u16-non-linear.psd", "rgb-float-linear.psd",
    "extras.psb",
]
WRITTEN = ["modes.psd", "modes-16.psd", "stack.psd", "stack.psb", "grey.psd"]


def gimp(root):
    """Has GIMP save its files, and keeps them and what it shows."""
    work = os.path.join(root, "work", "photoshop")
    os.makedirs(work, exist_ok=True)
    names = []
    for name in GIMP:
        source = name[:-4] + ".xcf"
        shutil.copy(os.path.join(HERE, "..", "gimp_xcf", source), work)
        names.append((source, "gimp-" + name))
    shutil.copy(os.path.join(HERE, "inside_gimp.py"), work)
    script = f"NAMES={names!r}; exec(open('/work/photoshop/inside_gimp.py').read())"
    environment = {
        "HOME": "/root",
        "LANG": "C.UTF-8",
        "PATH": "/usr/bin:/usr/sbin",
        "LD_LIBRARY_PATH": "/usr/lib/x86_64-linux-gnu",
    }
    command = ["chroot", root, "/usr/bin/gimp-console", "-i", "-d"]
    command += ["--batch-interpreter=python-fu-eval", "-b", script, "--quit"]
    subprocess.run(command, env=environment, check=True, timeout=300)
    views = []
    for _, name in names:
        shutil.copy(os.path.join(work, name), HERE)
        views.append(np.fromfile(os.path.join(work, name + ".view"), "<f4"))
    np.save(os.path.join(HERE, "gimp.npy"), np.concatenate(views))


def psd_tools(folder):
    """Keeps the files of `write.byn` and what psd-tools shows for each, in steps of 1/65535."""
    views = []
    for name in WRITTEN:
        path = os.path.join(folder, "written-" + name)
        shutil.copy(path, HERE)
        color, _, alpha = composite(PSDImage.open(path), force=True)
        if color.shape[2] == 1:
            color = np.repeat(color, 3, axis=2)
        view = np.clip(np.concatenate([color, alpha], axis=2), 0.0, 1.0)
        views.append(np.round(view * 65535.0).astype("<u2").ravel())
    np.save(os.path.join(HERE, "psd_tools.npy"), np.concatenate(views))
    shutil.copy(os.path.join(folder, "written-float.psd"), HERE)


if __name__ == "__main__":
    gimp(os.path.join(sys.argv[1], "root"))
    psd_tools(sys.argv[2])
