"""Writes the files with paths of `crates/driver/tests/build/gimp_xcf.rs`: has GIMP 3.2 and GIMP 2.8
save `paths-*.xcf`, and keeps them with the points GIMP 3.2 finds in each, `paths-*.txt`, and what
it selects by the paths of the newer file, `paths.npy`. Run it as root, with NumPy, after
`../gimp/prepare_gimp.sh`:

    python3 record_paths.py /opt/gimp /opt/gimp28

With a folder that holds the file that `paths.byn` wrote, it has GIMP open that, says whether its
points are the same and how far what it selects is from what it selects by its own, and copies it
here:

    python3 record_paths.py /opt/gimp folder
"""

import os
import shutil
import subprocess
import sys

import numpy as np

import record

OLDER = ["older", "older-lines", "older-vectors"]


def gimp(root, action, names):
    """Runs `inside_gimp_paths.py`."""
    script = "exec(open('/work/paths/inside_gimp_paths.py').read())"
    record.run(root, f"ACTION={action!r}; NAMES={names!r}; {script}")


def older_gimp(root):
    """Runs `inside_gimp_2_8_paths.scm`, and gives the folder it saves in."""
    work = os.path.join(root, "work", "paths")
    os.makedirs(work, exist_ok=True)
    shutil.copy(os.path.join(record.HERE, "inside_gimp_2_8_paths.scm"), work)
    environment = {"HOME": "/root", "LANG": "C.UTF-8", "PATH": "/usr/bin:/usr/sbin:/bin"}
    command = ["chroot", root, "/usr/bin/gimp-console-2.8", "-i"]
    command += ["-b", '(load "/work/paths/inside_gimp_2_8_paths.scm")']
    subprocess.run(command, env=environment, check=True, timeout=300)
    return work


def main():
    """Records GIMP's files, or checks ours."""
    work = os.path.join(sys.argv[1], "root", "work", "paths")
    os.makedirs(work, exist_ok=True)
    shutil.copy(os.path.join(record.HERE, "inside_gimp_paths.py"), work)
    kept = f"{record.HERE}/paths.npy"
    ours = f"{sys.argv[2]}/written-paths.xcf"
    if os.path.exists(ours):
        shutil.copy(ours, f"{work}/written.xcf")
        gimp(os.path.join(sys.argv[1], "root"), "look", ["written"])
        with open(f"{work}/written.txt") as one, open(f"{record.HERE}/paths-newer.txt") as other:
            print("the same points:", one.read() == other.read())
        seen = np.fromfile(f"{work}/written.seen", "<f4").reshape(-1, 40, 60)
        print("selected apart:", np.abs(seen - np.load(kept)).max())
        shutil.copy(ours, record.HERE)
        return
    theirs = older_gimp(os.path.join(sys.argv[2], "root"))
    for name in OLDER:
        shutil.copy(f"{theirs}/{name}.xcf", work)
    gimp(os.path.join(sys.argv[1], "root"), "save", ["newer"] + OLDER)
    for name in ["newer"] + OLDER:
        shutil.copy(f"{work}/{name}.xcf", f"{record.HERE}/paths-{name}.xcf")
        shutil.copy(f"{work}/{name}.txt", f"{record.HERE}/paths-{name}.txt")
    np.save(kept, np.fromfile(f"{work}/newer.seen", "<f4").reshape(-1, 40, 60))


if __name__ == "__main__":
    main()
