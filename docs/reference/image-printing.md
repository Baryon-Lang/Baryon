# The size of a picture in print

A picture has pixels, and paper has inches. `images.printing` reads how many pixels of a file are an
inch on paper, which printers, page layout programs and photo services go by. The number changes no
pixel: 3000 of them are 10 inches at 300 an inch, and 42 inches at 72.

```python
from images import Image
from images.printing import dpi_in


def main() -> Raises[None, OSError | ValueError]:
    photo = Image.new("RGB", (3000, 2000), "navy")
    photo.save("photo.jpg", dpi=(300.0, 300.0))
    found = dpi_in("photo.jpg")
    if found is not None:
        print(f"{photo.width / found[0]:.1f} by {photo.height / found[1]:.1f} inches")
```

It prints:

```text
10.0 by 6.7 inches
```

| Name | What it does |
| --- | --- |
| `dpi_in(path)` | The pixels an inch across and down, two `f64`, or `None` for a file that does not say |
| `image.save(path, dpi=(300.0, 300.0))` | Saves a picture with them |
| `save_layers(path, layers, size, dpi=(300.0, 300.0))` | The same for a file [with layers](image-layers.md#saving-a-file) |
| `editor.dpi` | What an [`Editor`](image-editing.md) found in the file it opened, and writes again. It can be set, also to `None` |

The names follow Pillow, where `image.info["dpi"]` holds what `dpi_in` gives. An `Image` holds
pixels alone, so a program that opens a picture and saves it passes the numbers on itself.

## In each format

| Files | Read | Written |
| --- | --- | --- |
| JPEG | Yes | Rounded to a whole number an inch |
| PNG, BMP | Yes | Rounded to a whole number a metre, about 0.013 an inch |
| TIFF, XCF, PSD, PSB | Yes | As they are |
| WebP | Yes | In the notes of a camera, the only place there is |
| Any other | `None` | `ValueError`, and an `Editor` leaves them out |

- A number a centimetre or a metre is turned into one an inch. A whole number a metre that stands
  for a whole number an inch gives that one: 300, where Pillow gives 299.9994.
- The [notes of a camera](image-exif.md) have a place for them too. They count when the format's own
  place is empty, and are made to say the same when a picture is saved with `exif` and `dpi`.
- Numbers outside 1 to 30000 are taken for a mistake: `dpi_in` gives `None`, and saving with them
  raises `ValueError`.

Turning or cutting a picture in an `Editor` keeps `dpi`, so its size on paper follows its pixels.

## Checked against

Files that Pillow 13 and GIMP 3.2.2 wrote give the numbers put into them. Pillow and GIMP read those
that are written here, each within what the format has room for.

## On paper

There is no call that prints. On Linux and macOS the program `lp` does, and
[`subprocess.run`](subprocess.md) starts it. It needs a printer that the system uses by itself:

```python
import subprocess
import sys


def main() -> Raises[None, OSError]:
    for path in sys.argv[1:]:  # such as photo.jpg
        done = subprocess.run(["lp", "-o", "fit-to-page", path.copy()], capture_output=True)
        print("printed" if done.returncode == 0 else done.stderr.strip())
```

How large a picture file gets without `fit-to-page` is up to the print system. A PDF page has a size
of its own: the example photo editor puts the picture on one as large as its size in print, in
[`paper.byn`](../examples/photo_editor/paper.byn).
