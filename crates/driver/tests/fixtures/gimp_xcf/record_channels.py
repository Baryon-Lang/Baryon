"""Writes the files with saved channels of `crates/driver/tests/build/gimp_xcf.rs`: has GIMP save
`channels-*.xcf`, and keeps them with what GIMP selects by each channel, `channels.npy`. Run it as
root, with NumPy, after `../gimp/prepare_gimp.sh`:

    python3 record_channels.py /opt/gimp

With a folder that holds the files that `channels.byn` wrote, it has GIMP open those, says how far
what it selects is from what it selects by its own, and copies them here:

    python3 record_channels.py /opt/gimp folder
"""

import os
import shutil
import sys

import numpy as np

import record

NAMES = ["rgb-u8", "rgb-float", "gray-u16"]


def gimp(root, action, names):
    """Runs `inside_gimp_channels.py`."""
    script = "exec(open('/work/channels/inside_gimp_channels.py').read())"
    record.run(root, f"ACTION={action!r}; NAMES={names!r}; {script}")


def main():
    """Records GIMP's files, or checks ours."""
    root = os.path.join(sys.argv[1], "root")
    work = os.path.join(root, "work", "channels")
    shutil.rmtree(work, ignore_errors=True)
    os.makedirs(work)
    shutil.copy(os.path.join(record.HERE, "inside_gimp_channels.py"), work)
    kept = f"{record.HERE}/channels.npy"
    if len(sys.argv) > 2:
        for name in NAMES:
            shutil.copy(f"{sys.argv[2]}/written-channels-{name}.xcf", f"{work}/{name}.xcf")
        gimp(root, "look", NAMES)
    else:
        np.linspace(0.0, 1.0, 70 * 66, dtype="<f4").tofile(f"{work}/slope.raw")
        gimp(root, "save", NAMES)
    seen = [np.fromfile(f"{work}/{name}.seen", "<f4").reshape(-1, 66, 70) for name in NAMES]
    if len(sys.argv) > 2:
        for name, one, other in zip(NAMES, seen, np.load(kept)):
            print(name, one.shape, np.abs(one - other).max())
            shutil.copy(f"{work}/{name}.xcf", f"{record.HERE}/written-channels-{name}.xcf")
        return
    for name in NAMES:
        shutil.copy(f"{work}/{name}.xcf", f"{record.HERE}/channels-{name}.xcf")
    np.save(kept, np.stack(seen))


if __name__ == "__main__":
    main()
