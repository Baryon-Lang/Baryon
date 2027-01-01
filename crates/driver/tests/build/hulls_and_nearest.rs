//! `ConvexHull`, which sorts only the points that may be corners, and `NearestNDInterpolator`,
//! which asks its tree for all places at once (roadmap 3.10.45), beside the results they gave
//! before.

use super::examples::prints;
use std::io;

/// The corners, the outline and the area of points in a square, on a circle, on a small grid with
/// many equal ones, in a cloud and in a triangle, on both sides of the 256 from which the inner
/// points are left out; and each place's nearest point as a search for it alone finds it.
#[test]
fn hulls_and_nearest_points_stay_the_same() -> io::Result<()> {
    prints("hulls-and-nearest", PROGRAM, EXPECTED)
}

/// What the program printed before.
const EXPECTED: &str = "\
0 255 14 208060038 3.782274011 0.955922194
0 256 16 934530386 3.711373361 0.938995373
0 257 15 813008615 3.782857778 0.960516215
0 3000 25 809284420 3.927589921 0.992167589
1 255 255 339138769 6.282402621 3.140027727
1 256 256 666850869 6.282237863 3.139698774
1 257 257 447151843 6.282190400 3.139603638
1 3000 3000 301474545 6.283178358 3.141578756
2 255 4 2540066 34.000000000 66.000000000
2 256 4 276465 34.000000000 66.000000000
2 257 4 5959521 34.000000000 66.000000000
2 3000 4 4407161 34.000000000 66.000000000
3 255 10 633004498 2.475874650 0.370323577
3 256 10 461360865 2.493287568 0.375545083
3 257 10 365572191 2.474539023 0.370598643
3 3000 19 571583712 2.713878250 0.485410940
4 255 10 159790419 3.221392733 0.487441820
4 256 12 539501034 3.178767602 0.467150434
4 257 13 649515837 3.113851076 0.479113400
4 3000 19 777739813 3.343106777 0.497326490
0 []
";

/// Mixes the corners of each hull into one number, and counts the places with another value.
const PROGRAM: &str = "\
from interpolate import NearestNDInterpolator
from math import cos, sin
from random import Philox
from spatial import ConvexHull, KDTree


def points(kind: int, n: int) -> Array[f64, 2]:
    rng = Philox(n + kind)
    a = Array.zeros((n, 2))
    for i in range(n):
        x = rng.uniform()
        y = rng.uniform()
        if kind == 0:  # a square
            a[i, 0] = x
            a[i, 1] = y
        elif kind == 1:  # a circle
            a[i, 0] = cos(6.283185307179586 * x)
            a[i, 1] = sin(6.283185307179586 * x)
        elif kind == 2:  # a small grid, where many points are the same and many are on the sides
            a[i, 0] = f64(int(12.0 * x))
            a[i, 1] = f64(int(7.0 * y))
        elif kind == 3:  # a cloud, denser in the middle
            a[i, 0] = (x - 0.5) * (y - 0.3)
            a[i, 1] = rng.uniform() * (x - 0.5)
        else:  # a triangle
            a[i, 0] = min(x, y)
            a[i, 1] = max(x, y)
    return a


def main() -> Raises[None, ValueError]:
    for kind in range(5):
        for n in [255, 256, 257, 3000]:
            hull = ConvexHull(points(kind, n))
            mixed = 0
            for vertex in hull.vertices:
                mixed = (mixed * 31 + vertex) % 1000000007
            print(kind, n, len(hull.vertices), mixed, f\"{hull.area:.9f} {hull.volume:.9f}\")
    places = points(0, 500)
    wanted = points(4, 2000)
    values = places[:, 0] * 3.0
    found = NearestNDInterpolator(places, values)(wanted)
    tree = KDTree(places)
    count = 0
    for i in range(2000):
        _, index = tree.query(wanted[i, :])
        count += int(found[i] != values[index[0]])
    print(count, NearestNDInterpolator(places, values)(Array.zeros((0, 2))))
";
