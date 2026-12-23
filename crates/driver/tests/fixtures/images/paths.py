"""Records what the `images_paths_*.byn` files should give, for `paths.byn` to compare with.

Run from this folder with NumPy and Shapely: `python3 paths.py`. The curves are random. Shapely
gives the shapes: the faces between the lines of a path for a filling, and a buffer for a stroke.
The area of each shape in each pixel is then exact but for the short lines that stand for curves,
400 to a piece.

`paths_in.npy` holds a case in each row:

0. how many nodes
1. 1 when the curve is closed
2. the width of the stroke, or 0 for a filling
3. the cap, or for a filling 1 for the even-odd rule
4. the join
5. the lengths drawn and left out, or 0 and 0 for a solid line, and how far into them it starts
8. for each node its place, the handle before and the handle after
"""

import numpy as np
import shapely
from shapely.geometry import LinearRing, LineString, Point
from shapely.ops import polygonize, substring, unary_union

SIDE = 40
CASES = 36
CAPS = ["flat", "round", "square"]
JOINS = ["mitre", "round", "bevel"]


def lines(case: np.ndarray) -> np.ndarray:
    """The places along the curve of a case."""
    nodes = case[8 : 8 + 6 * int(case[0])].reshape(-1, 3, 2)
    pieces = len(nodes) if case[1] else len(nodes) - 1
    t = np.linspace(0, 1, 401)[:-1, None]
    s = 1 - t
    found = []
    for k in range(pieces):
        (a, _, b), (d, c, _) = nodes[k], nodes[(k + 1) % len(nodes)]
        if np.array_equal(a, b) and np.array_equal(c, d):
            found.append(a[None])
        else:
            found.append(s**3 * a + 3 * s * s * t * b + 3 * s * t * t * c + t**3 * d)
    if not case[1]:
        found.append(nodes[-1][:1])
    return np.vstack(found)


def turns(places: np.ndarray, point: Point) -> int:
    """How often the closed line through `places` goes round `point`."""
    after = np.roll(places, -1, 0)
    down = (places[:, 1] <= point.y) & (after[:, 1] > point.y)
    up = (places[:, 1] > point.y) & (after[:, 1] <= point.y)
    with np.errstate(divide="ignore", invalid="ignore"):
        share = (point.y - places[:, 1]) / (after[:, 1] - places[:, 1])
    left = places[:, 0] + share * (after[:, 0] - places[:, 0]) < point.x
    return int((down & left).sum() - (up & left).sum())


def shape(case: np.ndarray) -> shapely.Geometry:
    """What a case fills or strokes."""
    places = lines(case)
    if case[2] == 0:
        faces = polygonize(unary_union(LinearRing(places)))
        kept = []
        for face in faces:
            count = turns(places, face.representative_point())
            if count % 2 != 0 if case[3] else count != 0:
                kept.append(face)
        return unary_union(kept)
    line = LinearRing(places) if case[1] else LineString(places)
    parts = [line]
    if case[5] > 0:
        parts = []
        at = -(case[7] % (case[5] + case[6]))
        while at < line.length:
            if at + case[5] > 0:
                parts.append(substring(line, max(at, 0), at + case[5]))
            at += case[5] + case[6]
    drawn = [
        part.buffer(
            case[2] / 2,
            quad_segs=200,
            cap_style=CAPS[int(case[3])],
            join_style=JOINS[int(case[4])],
            mitre_limit=1e6,
        )
        for part in parts
    ]
    return unary_union(drawn)


def covered(whole: shapely.Geometry) -> np.ndarray:
    """The area of `whole` in each pixel."""
    y, x = np.mgrid[:SIDE, :SIDE]
    shapely.prepare(whole)
    pixels = shapely.box(x, y, x + 1, y + 1)
    return shapely.area(shapely.intersection(whole, pixels))


def main() -> None:
    """Writes the cases and what they cover."""
    random = np.random.default_rng(4814)
    cases = np.zeros((CASES, 8 + 6 * 5))
    for number, case in enumerate(cases):
        case[0] = random.integers(3, 6)
        case[1] = number % 2
        fills = number % 3 == 0
        case[2] = 0 if fills else random.choice([0.4, 1.5, 6.0])
        case[3] = number // 3 % 2 if fills else number // 3 % 3
        case[4] = 0 if fills else random.integers(3)
        if not fills and not case[1] and number % 4 == 0:
            case[5:8] = random.uniform([3, 2, 0], [9, 7, 20])
        # Between straight lines every join is tried, and along curves Shapely rounds each bend.
        curved = fills or number % 4 < 2
        if curved and not fills:
            case[4] = 1
        for k in range(int(case[0])):
            place = random.uniform(-4, SIDE + 4, 2)
            handles = random.uniform(-16, 16, (2, 2)) if curved else np.zeros((2, 2))
            case[8 + 6 * k : 14 + 6 * k] = np.concatenate([place, *(place + handles)])
    np.save("paths_in.npy", cases)
    masks = np.array([covered(shape(case)) for case in cases])
    np.save("paths_masks.npy", masks.astype(np.float32))


if __name__ == "__main__":
    main()
