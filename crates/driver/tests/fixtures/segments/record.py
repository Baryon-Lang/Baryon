"""Record Photutils 3.1.1's segments and outlines for the tests of `Segment` and
`SegmentationImage.polygons` (roadmap 4.7.16).

Usage: python3 -I record.py

Run it with Photutils 3.1.1, rasterio 1.5.2 (GDAL 3.12.2), Shapely 2.2.0 and NumPy 2.5.5
installed. It writes `segments.txt` beside itself: 120 random label images, 2 to 16 pixels a
side. In 60 every pixel is a label from 0 to 3 at random, which makes holes, pieces touching
only at a corner and labels in several pieces; in 40 a few random rectangles and rings of one
label are drawn on a background, some with islands of the same label inside their holes; and in
20 the labels are those of the first kind renumbered up to 100000.

Per case: `segments rows columns`; the labels in row order; then one line per label, in
increasing order: `label area row_start row_stop column_start column_stop | data | polygon
| whole | patch`. `data` is the segment's `data` in row order. `polygon` is `get_polygon(label)` and
`whole` the label's entry of `polygons`, each as its pieces separated by ` / `, each piece its
outer ring and then its holes separated by `;`, each ring its vertices `x,y` separated by
spaces, first vertex repeated at the end, in Shapely's order. The vertices are written plus 0.5,
as whole numbers. `patch` is the vertices of `get_patch(label, origin=(0.5, -1.0),
scale=1.5)`, `x,y` separated by spaces, as `repr` writes them, its pieces sorted as the
polygon's. The pieces of a label in several are sorted by their first vertex, row by row,
since GDAL gives them in the order its sweep finishes them; the rings are GDAL's as given.
"""

import warnings
from pathlib import Path

import numpy as np
import photutils
from photutils.segmentation import SegmentationImage
from shapely import MultiPolygon

HERE = Path(__file__).parent


def ints(values):
    """The whole numbers of `values`, in C order."""
    return " ".join(str(int(v)) for v in np.ravel(values))


def ring(coords):
    """A ring's vertices shifted by 0.5, as whole numbers."""
    return " ".join(f"{int(x + 0.5)},{int(y + 0.5)}" for x, y in coords)


def polygon(shape):
    """The text of a Shapely polygon or multipolygon, its pieces in the order of their first
    vertex, row by row: GDAL emits them in the order its sweep closes them, which Baryon does
    not follow."""
    pieces = shape.geoms if isinstance(shape, MultiPolygon) else [shape]
    pieces = sorted(pieces, key=lambda p: (p.exterior.coords[0][1], p.exterior.coords[0][0]))
    return " / ".join(";".join([ring(p.exterior.coords)] + [ring(h.coords) for h in p.interiors])
                      for p in pieces)


def sorted_patch(vertices, shape):
    """A patch's vertices with its pieces in the order `polygon` sorts them."""
    pieces = shape.geoms if isinstance(shape, MultiPolygon) else [shape]
    groups = []
    at = 0
    for piece in pieces:
        count = sum(len(r.coords) for r in [piece.exterior, *piece.interiors])
        groups.append(vertices[at:at + count])
        at += count
    groups.sort(key=lambda g: (g[0][1], g[0][0]))
    return [tuple(v) for g in groups for v in g]


def random_labels(rng):
    """Labels 0 to 3 at random on every pixel."""
    rows, columns = (int(v) for v in rng.integers(2, 17, 2))
    weights = rng.dirichlet(np.ones(4))
    return rng.choice(4, size=(rows, columns), p=weights)


def drawn_labels(rng):
    """Rectangles and rings of one label each drawn on a background."""
    rows, columns = (int(v) for v in rng.integers(4, 17, 2))
    data = np.zeros((rows, columns), dtype=int)
    for label in range(1, int(rng.integers(2, 5))):
        r0 = int(rng.integers(0, rows - 1))
        c0 = int(rng.integers(0, columns - 1))
        r1 = int(rng.integers(r0 + 1, rows + 1))
        c1 = int(rng.integers(c0 + 1, columns + 1))
        data[r0:r1, c0:c1] = label
        if r1 - r0 >= 3 and c1 - c0 >= 3 and rng.random() < 0.6:
            data[r0 + 1:r1 - 1, c0 + 1:c1 - 1] = 0
            if r1 - r0 >= 5 and c1 - c0 >= 5 and rng.random() < 0.5:
                data[r0 + 2, c0 + 2] = label
    return data


def case(data):
    """One case's lines."""
    segm = SegmentationImage(data)
    rows, columns = data.shape
    lines = [f"segments {rows} {columns}", ints(data)]
    if segm.n_labels == 0:
        return lines
    whole = segm.polygons
    for k, label in enumerate(segm.labels):
        segment = segm.get_segment(label)
        slc = segment.slices
        head = (f"{int(label)} {int(segment.area)} {slc[0].start} {slc[0].stop} "
                f"{slc[1].start} {slc[1].stop}")
        patch = segm.get_patch(label, origin=(0.5, -1.0), scale=1.5).get_path().vertices
        vertices = " ".join(f"{float(x)!r},{float(y)!r}"
                            for x, y in sorted_patch(patch, segment.polygon))
        lines.append(" | ".join([head, ints(segment.data), polygon(segment.polygon),
                                 polygon(whole[k]), vertices]))
    return lines


def main():
    """Writes `segments.txt`."""
    assert photutils.__version__ == "3.1.1", photutils.__version__
    warnings.simplefilter("ignore")
    rng = np.random.default_rng(20261227)
    lines = []
    firsts = []
    for _ in range(60):
        data = random_labels(rng)
        firsts.append(data)
        lines += case(data)
    for _ in range(40):
        lines += case(drawn_labels(rng))
    for data in firsts[:20]:
        numbers = np.concatenate([[0], np.sort(rng.choice(100000, 3, replace=False) + 1)])
        lines += case(numbers[data])
    (HERE / "segments.txt").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
