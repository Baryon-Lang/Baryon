"""Writes `kept.xcf`, which `images_kept.rs` reads: GIMP 3.2 locks layers and a group, gives them
colour tags and attaches data to them and to the picture. Run it as root after
`../gimp/prepare_gimp.sh`:

    python3 kept.py /opt/gimp

With the folder where the test's program ran it prints what GIMP finds in its files:

    python3 kept.py /opt/gimp folder
"""

import glob
import os
import shutil
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "../gimp_xcf"))
import record  # noqa: E402

START = """
import gi, glob
gi.require_version("Gimp", "3.0")
from gi.repository import Gimp, Gio, Gegl
QUIET = Gimp.RunMode.NONINTERACTIVE
"""
SAVE = START + """
image = Gimp.Image.new(12, 8, Gimp.ImageBaseType.RGB)
group = Gimp.GroupLayer.new(image, "Group")
image.insert_layer(group, None, 0)
for name, parent in [("Ground", None), ("Leaf", group), ("Plain", None)]:
    layer = Gimp.Layer.new(
        image, name, 12, 8, Gimp.ImageType.RGBA_IMAGE, 100.0, Gimp.LayerMode.NORMAL
    )
    image.insert_layer(layer, parent, 0)
    Gimp.context_set_foreground(Gegl.Color.new("teal"))
    layer.fill(Gimp.FillType.FOREGROUND)
    if name == "Ground":
        layer.set_lock_position(True)
        layer.set_lock_content(True)
        layer.set_color_tag(Gimp.ColorTag.RED)
        for word, held in [("my-plug-in", b"depth=3"), ("other", bytes(range(40)))]:
            layer.attach_parasite(Gimp.Parasite.new(word, 1, held))
    if name == "Leaf":
        layer.set_lock_alpha(True)
        layer.set_lock_visibility(True)
group.set_lock_position(True)
group.set_lock_visibility(True)
group.set_color_tag(Gimp.ColorTag.VIOLET)
for word, held in [("my-plug-in", b"whole"), ("my-exif-copy", b"Camera 7"), ("empty", b"-")]:
    image.attach_parasite(Gimp.Parasite.new(word, 1, held))
Gimp.file_save(QUIET, image, Gio.File.new_for_path("/work/kept/kept.xcf"), None)
"""
LOOK = START + """
def tell(layers, indent):
    for layer in layers:
        locks = [
            layer.get_lock_alpha(), layer.get_lock_content(), layer.get_lock_position(),
            layer.get_lock_visibility(),
        ]
        held = [(name, bytes(layer.get_parasite(name).get_data())) for name in
                sorted(layer.get_parasite_list())]
        print(indent, layer.get_name(), [int(lock) for lock in locks],
              layer.get_color_tag().value_nick, held)
        if layer.is_group():
            tell(layer.get_children(), indent + "  ")


for path in sorted(glob.glob("/work/kept/*.xcf")):
    image = Gimp.file_load(QUIET, Gio.File.new_for_path(path))
    print(path[11:], [(name, len(image.get_parasite(name).get_data())) for name in
                      sorted(image.get_parasite_list())])
    tell(image.get_layers(), "")
"""


def main():
    """Writes the file, or prints what is in others."""
    work = sys.argv[1] + "/root/work/kept"
    shutil.rmtree(work, ignore_errors=True)
    os.makedirs(work)
    if len(sys.argv) == 2:
        record.run(sys.argv[1] + "/root", SAVE)
        shutil.copy(work + "/kept.xcf", HERE)
    else:
        for path in glob.glob(sys.argv[2] + "/*.xcf"):
            shutil.copy(path, work)
    record.run(sys.argv[1] + "/root", LOOK)


main()
