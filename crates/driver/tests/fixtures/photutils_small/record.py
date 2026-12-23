"""Writes `small.txt`: what Photutils 3.1.1 gives for the calls of `small.byn`. Run it with
`python record.py > small.txt`."""

import numpy as np
from photutils.aperture import BoundingBox, CircularAperture
from photutils.segmentation import SegmentationImage

ROWS, COLUMNS = 24, 30


def main():
    """Prints where some boxes lie on an image, and the label mappings."""
    for box in [(2, 7, 3, 9), (-3, 4, 20, 27), (25, 40, -2, 30), (30, 35, 2, 4), (-5, 0, 2, 4)]:
        large, small = BoundingBox(*box).get_overlap_slices((ROWS, COLUMNS))
        if large is None:
            print(box, "apart")
            continue
        print(box, *(end for part in (*large, *small) for end in (part.start, part.stop)))
    mask = CircularAperture((28.9, 2.2), r=3.4).to_mask()
    large, small = mask.get_overlap_slices((ROWS, COLUMNS))
    print("mask", *(end for part in (*large, *small) for end in (part.start, part.stop)))

    whole = np.zeros((ROWS, COLUMNS), dtype=int)
    whole[2:10, 3:12], whole[12:20, 5:25], whole[1:4, 20:28] = 4, 9, 2
    parts = whole.copy()
    parts[2:10, 8:12], parts[15:20, 5:11], parts[12:14, 20:25], parts[16, 16] = 11, 5, 1, 0
    whole, parts = SegmentationImage(whole), SegmentationImage(parts)
    for mapping in [whole.get_label_mapping(parts), parts.get_label_mapping(whole),
                    whole.get_label_mapping(parts, labels=[9, 4])]:
        print("; ".join(f"{label}: {' '.join(map(str, found))}"
                        for label, found in mapping.items()))
    for other, labels in [(SegmentationImage(parts.data[1:]), None), (parts, [3])]:
        try:
            whole.get_label_mapping(other, labels=labels)
        except ValueError as problem:
            print(problem)


main()
