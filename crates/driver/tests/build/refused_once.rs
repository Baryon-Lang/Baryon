//! Forms that the check accepted and the build refused, or stopped on, until row 1.9.2288, each
//! built and run with the result that Python gives.

use super::examples::prints;
use std::io;

/// Constants that name others, a method that a member of a union has from an embedded struct, an
/// import inside a function, `None` in a list of `None`s, a sort by a quantity, loop targets that
/// are a field or an item, and `accumulate=` into complex numbers.
const REFUSED_ONCE: &str = r#"from astrobaryon import units as u
from enum import Enum


class Side(Enum):
    LEFT = 1
    RIGHT = 2


NAME: Final = "probe"
LABEL: Final = NAME
READY: Final = True
SET: Final = READY
START: Final = Side.RIGHT
FIRST: Final = START


class Ion(Struct):
    charge: int

    def signed(self, by: int) -> int:
        return self.charge * by


class Electron(Struct):
    ion: Embed[Ion]
    name: str


class Neutron(Struct):
    name: str

    def signed(self, by: int) -> int:
        return 0


class Star(Struct):
    name: str
    height: f64


class Point(Struct):
    x: int


def charge(particle: Electron | Neutron) -> int:
    return particle.signed(2)


def root(x: f64) -> f64:
    import math

    return math.sqrt(x)


def spectrum(n: int) -> Array[complex, 1]:
    total: Array[complex, 1] = Array.zeros(4, dtype=complex)
    for i in prange(n, accumulate=total):
        total[i % 4] += complex(1.0, i)
        total[0] -= 1j
    return total




def main():
    print(LABEL, SET, FIRST == Side.RIGHT, FIRST)
    print(charge(Electron(Ion(-3), "e")), charge(Neutron("n")))
    print(root(2.25))
    print(None in [None], None not in [None])
    stars = [Star("a", 3.0), Star("b", 1.0), Star("c", 2.0)]
    print([star.name.copy() for star in sorted(stars, key=lambda star: star.height * u.m)])
    stars.sort(key=lambda star: -star.height * u.km)
    print(stars[0].name)
    point = Point(9)
    for point.x in range(3):
        print(point.x, end=" ")
    print(point.x)
    last = [0, 0]
    for last[1] in [4, 5]:
        print(last)
    print(spectrum(1000))
"#;

/// [`REFUSED_ONCE`] prints what Python prints.
#[test]
fn forms_refused_once_build() -> io::Result<()> {
    prints("refused-once", REFUSED_ONCE, EXPECTED)
}

/// What [`REFUSED_ONCE`] prints.
const EXPECTED: &str = "\
probe True True Side.RIGHT
-6 0
1.5
True False
['b', 'c', 'a']
a
0 1 2 2
[0, 4]
[0, 5]
[250.+123500.j 250.+124750.j 250.+125000.j 250.+125250.j]
";
