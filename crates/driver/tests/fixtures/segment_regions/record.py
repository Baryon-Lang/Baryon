"""Print the regions Photutils 3.1.1 makes of a segmentation image, for the test of
`SegmentationImage.to_regions` (roadmap 4.7.35).

Usage: python3 -I record.py > regions.txt

Run it with Photutils 3.1.1, rasterio 1.5.2, Shapely 2.2.0 and regions 0.13 installed. The last
two lines are what Baryon should say: every region written reads back as it was, and two polygons
whose sides do cross, the second one at a corner of both, are left out.
"""

import numpy as np
from photutils.segmentation import SegmentationImage
from regions import Regions

LABELS = np.array([
    [1, 1, 0, 0, 4, 4, 0, 6, 6, 6],
    [0, 0, 0, 0, 0, 4, 0, 6, 0, 6],
    [0, 0, 3, 3, 0, 0, 0, 6, 6, 6],
    [7, 0, 0, 0, 0, 5, 0, 0, 0, 0],
    [7, 7, 0, 5, 5, 5, 0, 9, 0, 0],
    [7, 7, 0, 0, 5, 5, 0, 0, 9, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [4, 4, 0, 0, 0, 0, 0, 0, 0, 1],
])


def corners(region):
    """The region's label and its corners counterclockwise, from the lowest row's leftmost on."""
    points = list(zip(region.vertices.x, region.vertices.y, strict=True))
    if area(region) < 0:
        points.reverse()
    first = min(range(len(points)), key=lambda k: (points[k][1], points[k][0]))
    turned = points[first:] + points[:first]
    return f"{region.meta['label']}: " + " ".join(f"{x:.1f},{y:.1f}" for x, y in turned)


def area(region):
    """The area inside the region's ring, negative when it is given clockwise."""
    x, y = region.vertices.x, region.vertices.y
    return 0.5 * float(np.sum(x * np.roll(y, -1) - np.roll(x, -1) * y))


segm = SegmentationImage(LABELS)
regions = segm.to_regions()
for line in sorted(corners(region) for region in regions):
    print(line)
sizes = [len(group) if isinstance(group, Regions) else 1 for group in segm.get_regions([1, 7])]
print(len(segm.get_region(4)), sizes)
try:
    segm.get_region(2)
except ValueError as error:
    print(error)
for line in sorted(f"{region.meta['label']} {abs(area(region)):.6f}" for region in regions):
    print(line)
print(len(regions), True)
REASON = "'vertices' must define a simple polygon, but its edges self-intersect"
print([REASON, REASON])
