"""Has GIMP open the files that `filters_written.byn` writes, such as `written-filters.xcf`, and
compares what it shows with what it shows for its own files, each filter alone. Run it as root,
after `../gimp/prepare_gimp.sh`, with the folder that holds the new files:

    python3 check_filters.py /opt/gimp folder
"""

import os
import shutil
import sys

import record

# Runs inside GIMP's own Python, and uses only what GIMP's public API reference describes.
INSIDE = """
import struct
import gi
gi.require_version("Gegl", "0.4")
gi.require_version("Gimp", "3.0")
from gi.repository import Gegl, Gimp, Gio

QUIET = Gimp.RunMode.NONINTERACTIVE


def shown(image):
    layer = Gimp.Layer.new_from_visible(image, image, "shown")
    samples = layer.get_buffer()
    data = samples.get(samples.get_extent(), 1.0, "R'aG'aB'aA float", Gegl.AbyssPolicy.NONE)
    return struct.unpack(f"<{len(data) // 4}f", data)


def seen(name):
    file = Gio.File.new_for_path("/work/filters/" + name + ".xcf")
    image = Gimp.file_load(QUIET, file)
    if name.removeprefix("written-") not in ("filters", "filters-more"):
        return [("all", shown(image))]
    layers, found = image.get_layers(), []
    for layer in layers:
        layer.set_visible(False)
    for layer in layers:
        layer.set_visible(True)
        found.append((layer.get_name(), shown(image)))
        layer.set_visible(False)
    return found


NAMES = "filters filters-more filters-stack filters-parts filters-parts-deep".split()
for name in NAMES:
    own, new = seen(name), seen("written-" + name)
    apart = [max(abs(a - b) for a, b in zip(x[1], y[1])) for x, y in zip(own, new)]
    print("CHECK", name, len(own), len(new), "apart at most", max(apart), flush=True)
"""


def main():
    """Copies the files to where GIMP finds them, and has it compare them."""
    root = os.path.join(sys.argv[1], "root")
    work = os.path.join(root, "work", "filters")
    os.makedirs(work, exist_ok=True)
    for name in "filters filters-more filters-stack filters-parts filters-parts-deep".split():
        shutil.copy(os.path.join(record.HERE, name + ".xcf"), work)
        shutil.copy(os.path.join(sys.argv[2], f"written-{name}.xcf"), work)
    record.run(root, INSIDE)


if __name__ == "__main__":
    main()
