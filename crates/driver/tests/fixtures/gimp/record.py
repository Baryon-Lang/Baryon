"""Writes the reference files of `crates/driver/tests/build/gimp_images.rs`: makes small pictures,
has GIMP work on them, and keeps what it gives. Run it here as root, with NumPy installed:

    sh prepare_gimp.sh /opt/gimp
    python3 record.py /opt/gimp
"""

import os
import shutil
import struct
import subprocess
import sys
import zlib

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
CHANNELS = {"cmyk": 4}
FILES = ["rgb8", "rgb16", "rgba8", "rgba16", "grey8", "grey16", "indexed"]


def png(name, samples):
    """Writes 16-bit `samples`, height by width by 3 or 4, as a PNG file."""

    def chunk(kind, data):
        check = zlib.crc32(kind + data)
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", check)

    height, width, channels = samples.shape
    header = struct.pack(">IIBBBBB", width, height, 16, 2 if channels == 3 else 6, 0, 0, 0)
    rows = b"".join(b"\0" + row.astype(">u2").tobytes() for row in samples)
    with open(name, "wb") as out:
        out.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header))
        out.write(chunk(b"IDAT", zlib.compress(rows)) + chunk(b"IEND", b""))


def chart():
    """A chart of 20 by 20 colours: greys, the corners and edges of the colour cube, dark colours
    and colours at random."""
    steps = [0, 32768, 65535]
    colors = [(v, v, v) for v in np.linspace(0, 65535, 33).astype(int)]
    colors += [(a, b, c) for a in steps for b in steps for c in steps]
    source = np.random.default_rng(4826)
    colors += list(source.integers(0, 4000, (60, 3)))
    colors += list(source.integers(0, 65536, (400 - len(colors), 3)))
    return np.array(colors, dtype=np.uint16).reshape(20, 20, 3)


def ramp():
    """The 256 greys of 8 bits, each once."""
    return np.repeat(np.arange(256) * 257, 3).reshape(1, 256, 3).astype(np.uint16)


def dull():
    """A picture 32 wide and 24 high in middling colours, each channel a noisy slope of its own
    range, in the 256 steps of 8 bits."""
    y, x = np.mgrid[0:24, 0:32]
    slopes = [0.2 + 0.4 * x / 31, 0.3 + 0.5 * y / 23, 0.15 + 0.3 * (x + y) / 54]
    noise = np.random.default_rng(7).normal(0, 0.03, (24, 32, 3))
    return (np.clip(np.stack(slopes, 2) + noise, 0, 1) * 255).round().astype(np.uint16) * 257


def layer(seed):
    """400 colours for one of two layers, 300 of them opaque, 20 by 20: among them black, white and
    middling channels, which the blend modes treat apart, and greys, which have no hue."""
    source = np.random.default_rng(seed)
    colors = source.integers(0, 65536, (400, 4))
    colors[:120] = np.array([0, 16384, 32768, 65535])[source.integers(0, 4, (120, 4))]
    colors[120:160, :3] = colors[120:160, :1]
    colors[:300, 3] = 65535
    return colors.reshape(20, 20, 4).astype(np.uint16)


def soft():
    """A picture 25 wide and 21 high of noise, half to fully opaque with a tenth of it clear."""
    source = np.random.default_rng(3)
    colors = source.integers(0, 65536, (21, 25, 4))
    colors[:, :, 3] = colors[:, :, 3] // 2 + 32768
    colors[source.random((21, 25)) < 0.1, 3] = 0
    return colors.astype(np.uint16)


def spot():
    """A picture 48 by 48 of one half-clear colour, with 6 by 6 colours at random in its middle."""
    colors = np.full((48, 48, 4), 32768)
    colors[21:27, 21:27] = np.random.default_rng(4).integers(8192, 65536, (6, 6, 4))
    return colors.astype(np.uint16)


def scene():
    """A picture 23 wide and 17 high with a slope in each channel, and alpha that fades across."""
    y, x = np.mgrid[0:17, 0:23]
    planes = [x * 65535 // 22, y * 65535 // 16, (x * y * 977) % 65536, (22 - x) * 65535 // 22]
    return np.stack(planes, 2).astype(np.uint16)


def main():
    """Runs GIMP and keeps the results."""
    root = os.path.join(sys.argv[1], "root")
    work = os.path.join(root, "work")
    png(os.path.join(HERE, "chart.png"), chart())
    shutil.copy(os.path.join(HERE, "chart.png"), work)
    png(os.path.join(work, "color.png"), scene()[:, :, :3])
    png(os.path.join(work, "clear.png"), scene())
    png(os.path.join(HERE, "dull.png"), dull())
    shutil.copy(os.path.join(HERE, "dull.png"), work)
    for name, seed in [("below", 1), ("above", 2)]:
        png(os.path.join(HERE, name + ".png"), layer(seed))
        shutil.copy(os.path.join(HERE, name + ".png"), work)
    for name, picture in [("soft", soft()), ("spot", spot())]:
        png(os.path.join(HERE, name + ".png"), picture)
        shutil.copy(os.path.join(HERE, name + ".png"), work)
    png(os.path.join(work, "ramp.png"), ramp())
    scripts = ["inside_gimp", "tones", "hues", "spread", "blend", "blur", "edges", "local"]
    for script in [*scripts, "maps", "parts", "signals"]:
        shutil.copy(os.path.join(HERE, script + ".py"), work)
    run = "exec(open('/work/inside_gimp.py').read())"
    environment = {
        "HOME": "/root",
        "LANG": "C.UTF-8",
        "PATH": "/usr/bin:/usr/sbin",
        "LD_LIBRARY_PATH": "/usr/lib/x86_64-linux-gnu",
    }
    command = ["chroot", root, "/usr/bin/gimp-console", "-i", "-d", "-f"]
    command += ["--batch-interpreter=python-fu-eval", "-b", run, "--quit"]
    subprocess.run(command, env=environment, check=True, timeout=300)
    with open(os.path.join(work, "version")) as version:
        assert version.read() == "3.2.2"
    for name in ["light", "lab", "lch", "hsv", "hsl", "cmyk"]:
        data = np.fromfile(os.path.join(work, name + ".raw"), "<f4")
        np.save(os.path.join(HERE, name + ".npy"), data.reshape(20, 20, CHANNELS.get(name, 3)))
    for name, channels in [("tones", 3), ("hues", 3), ("signals", 3), ("clear", 4), ("blend", 4)]:
        data = np.fromfile(os.path.join(work, name + ".raw"), "<f4")
        np.save(os.path.join(HERE, name + ".npy"), data.reshape(-1, 20, 20, channels))
    parts = np.fromfile(os.path.join(work, "parts.raw"), "<f4").reshape(-1, 4, 20, 20)
    np.save(os.path.join(HERE, "parts.npy"), parts.transpose(0, 2, 3, 1))
    recolored = np.fromfile(os.path.join(work, "recolored.raw"), "<f4").reshape(-1, 20, 20, 3)
    np.save(os.path.join(HERE, "recolored.npy"), recolored)
    curves = np.fromfile(os.path.join(work, "curves.raw"), "<f4").reshape(-1, 256, 3)
    np.save(os.path.join(HERE, "curves.npy"), curves[:, :, 0])
    spread = np.fromfile(os.path.join(work, "spread.raw"), "<f4").reshape(-1, 24, 32, 3)
    np.save(os.path.join(HERE, "spread.npy"), spread)
    for name, height, width in [
        ("blur", 21, 25),
        ("smooth", 21, 25),
        ("lens", 21, 25),
        ("edges", 21, 25),
        ("sharpen", 48, 48),
        ("local", 21, 25),
        ("maps", 21, 25),
        ("wider", 48, 48),
        ("recursive", 48, 48),
    ]:
        data = np.fromfile(os.path.join(work, name + ".raw"), "<f4")
        np.save(os.path.join(HERE, name + ".npy"), data.reshape(-1, height, width, 4))
    for name in FILES:
        shutil.copy(os.path.join(work, name + ".png"), HERE)
        data = np.fromfile(os.path.join(work, name + ".raw"), "<u2" if "16" in name else "u1")
        np.save(os.path.join(HERE, name + ".npy"), data.reshape(17, 23, 4))


if __name__ == "__main__":
    main()
