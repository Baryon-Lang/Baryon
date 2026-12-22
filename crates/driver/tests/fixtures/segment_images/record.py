"""Records the pixels and colorbar ticks Photutils 3.1.1 and matplotlib give for the label images
that `segment_images.byn` draws, in `segment_images.txt` (roadmap 4.7.19).

Run in this directory with Photutils 3.1.1 and matplotlib 3.11.2:

    python record.py

Each line is a case's name, then the image's pixels as matplotlib's `AxesImage` makes them at one
pixel a cell, the first row at the top, `red,green,blue,alpha`; for `imshow_map` the colorbar's
ticks and labels follow, or `None`.
"""

import matplotlib

matplotlib.use("agg")
import matplotlib.pyplot as plt
import numpy as np
from matplotlib.colors import ListedColormap
from photutils.segmentation import SegmentationImage

ROWS, COLUMNS = 7, 9


def labels(case, distinct, step):
    """The labels of a case: a fixed pattern of `distinct` values, `step` apart."""
    i, j = np.mgrid[0:ROWS, 0:COLUMNS]
    return (i * i * 7 + j * 13 + case * i * j) % distinct * step


def table(rows, alpha):
    """`rows` colours that repeat no neighbour, with an alpha column when `alpha`."""
    k = np.arange(rows)
    channels = [(k * 37 % 101) / 100.0, (k * 53 % 97) / 96.0, (k * 71 % 89) / 88.0]
    if alpha:
        channels.append(1.0 - (k % 4) / 7.0)
    return np.stack(channels, axis=1)


def drawn(segm, mapped, cmap, alpha):
    """The pixels, and for `imshow_map` the ticks and labels, of one drawing."""
    fig = plt.figure(figsize=(COLUMNS / 100, ROWS / 100), dpi=100)
    ax = fig.add_axes([0, 0, 1, 1])
    bar = None
    if mapped:
        image, bar = segm.imshow_map(ax=ax, cmap=cmap, alpha=alpha, max_labels=8)
        ax.set_position([0, 0, 1, 1])
    else:
        image = segm.imshow(ax=ax, cmap=cmap, alpha=alpha)
    pixels = image.make_image(fig.canvas.get_renderer())[0]
    assert pixels.shape == (ROWS, COLUMNS, 4), pixels.shape
    text = " ".join(",".join(str(v) for v in p) for p in pixels[::-1].reshape(-1, 4))
    plt.close(fig)
    if not mapped:
        return text
    if bar is None:
        return text + " | None"
    return text + f" | {' '.join(str(t) for t in bar[1])} | {' '.join(str(v) for v in bar[2])}"


lines = []
for case, (distinct, step, alpha) in enumerate(
    [(5, 1, 1.0), (8, 3, 0.5), (9, 1000, 0.3), (12, 2, 0.85), (1, 1, 0.5), (2, 70000, 0.11)]
):
    segm = SegmentationImage(labels(case, distinct, step))
    top = segm.max_label
    for kind, cmap in [
        ("rgb", ListedColormap(table(min(top, 40) + 1, False))),
        ("rgba", ListedColormap(table(min(top, 40) + 1, True))),
        ("name", "plasma"),
    ]:
        lines.append(f"imshow-{case}-{kind} {drawn(segm, False, cmap, alpha)}")
        lines.append(f"map-{case}-{kind} {drawn(segm, True, cmap, alpha)}")
open("segment_images.txt", "w").write("\n".join(lines) + "\n")
