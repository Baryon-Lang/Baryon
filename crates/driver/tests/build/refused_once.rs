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

/// A method that the first member of a union has from a generic struct it embeds, and one that a
/// generic first member has from a plain struct, each also with a `Callable` parameter, which is
/// counted after the type arguments of the class that defines the method.
const UNION_OF_EMBEDDED: &str = r#"class Held[T: Copy](Struct):
    value: T

    def get(self) -> T:
        return self.value

    def through(self, f: Callable[[int], int], k: int) -> int:
        return f(k) + 1


class Plain(Struct):
    value: int

    def get(self) -> int:
        return self.value

    def through(self, f: Callable[[int], int], k: int) -> int:
        return f(k) + self.value


class Named(Struct):
    name: str
    held: Embed[Held[int]]


class Scaled[T: Copy](Struct):
    factor: T
    plain: Embed[Plain]


def double(x: int) -> int:
    return 2 * x


def named(box: Named | Plain) -> tuple[int, int]:
    return box.get(), box.through(double, 5)


def scaled(box: Scaled[f64] | Plain) -> tuple[int, int]:
    return box.get(), box.through(double, 5)


def main():
    print(named(Named("a", Held(3))), named(Plain(4)))
    print(scaled(Scaled(1.5, Plain(3))), scaled(Plain(4)))
"#;

/// [`UNION_OF_EMBEDDED`] calls each member's method at its own class's type arguments.
#[test]
fn a_union_calls_what_its_members_embed() -> io::Result<()> {
    let expected = "(3, 11) (4, 14)\n(3, 13) (4, 14)\n";
    prints("union-of-embedded", UNION_OF_EMBEDDED, expected)
}

/// A program of 1.0.0 may hold a form no stage builds in what it does not use, and still builds.
/// The check's reports of its first use are in `tests/unused_forms.rs`.
#[test]
fn forms_in_what_nothing_uses_do_not_stop_a_build() -> io::Result<()> {
    let program = include_str!("../fixtures/unused_forms.byn");
    prints("unused-forms", program, "nothing used\n3\n")
}
