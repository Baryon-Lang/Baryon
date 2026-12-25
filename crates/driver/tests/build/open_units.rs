//! Classes and functions that leave a unit open, `class Position[V, U: Unit]` (decision 0124,
//! roadmap 3.35.12), built and run. What the checker refuses in them is in `tests/open_units.rs`.

use super::examples::prints;

/// The program of the reference page: one class for one position or many, in the unit it is built
/// from, and a method that takes a second position in another unit.
#[test]
fn a_position_keeps_the_unit_it_is_given() {
    let program = r#"from astrobaryon import units as u


class Position[V, U: Unit](Struct):
    """One position, or many, in any one unit."""

    x: Quantity[V, U]
    y: Quantity[V, U]

    def norm(self: Position[f64, U]) -> Quantity[f64, U]:
        return (self.x ** 2 + self.y ** 2) ** 0.5

    def norm(self: Position[Array[f64, 1], U]) -> Quantity[Array[f64, 1], U]:
        return (self.x ** 2 + self.y ** 2) ** 0.5

    def dot[W: Unit](self: Position[f64, U], other: Position[f64, W]) -> Quantity[f64, U * W]:
        return self.x * other.x + self.y * other.y


def speed[L: Unit, T: Unit](distance: Quantity[f64, L], time: Quantity[f64, T]) -> Quantity[f64, L / T]:
    return distance / time


def main():
    star = Position(3.0 * u.kpc, 4000.0 * u.pc)      # a Position[f64, kpc]
    print(star)                                      # Position(x=3.0 kpc, y=4.0 kpc)
    print(star.norm())                               # 5.0 kpc
    many = Position(Array([3.0, 6.0]) * u.km, Array([4.0, 8.0]) * u.km)
    print(many.norm())                               # [ 5. 10.] km
    force = Position(1.0 * u.N, 2.0 * u.N)
    print(force.dot(Position(3.0 * u.m, 4.0 * u.m)))  # 11.0 N m
    print(speed(10.0 * u.km, 2.0 * u.s))             # 5.0 km / s
"#;
    let expected = "Position(x=3.0 kpc, y=4.0 kpc)\n\
         5.0 kpc\n\
         [ 5. 10.] km\n\
         11.0 N m\n\
         5.0 km / s\n";
    prints("open-units-doc", program, expected).unwrap();
}

/// Products, powers and roots of one and two unit parameters, in functions and in a class that
/// holds another, through a loop, a recursion and a function value.
#[test]
fn products_and_powers_of_open_units_are_found() {
    let program = "from astrobaryon import units as u


class Position[V, U: Unit](Struct, Copy):
    x: Quantity[V, U]
    y: Quantity[V, U]


class Move[U: u.Unit, W: u.Unit](Struct, Copy):
    at: Position[f64, U]
    rate: Position[f64, U / W]
    area: Quantity[f64, U ** 2]


def back[U: Unit, W: Unit](a: Quantity[f64, U], b: Quantity[f64, W]) -> Quantity[f64, U]:
    return a * b / b + a


def root[U: Unit](a: Quantity[f64, U ** 2]) -> Quantity[f64, U]:
    return a ** 0.5


def ratio[U: Unit](a: Quantity[f64, U], b: Quantity[f64, U]) -> f64:
    return (a / b + 1.0).value


def inverse[U: Unit, W: Unit](a: Quantity[f64, U], b: Quantity[f64, W]) -> Quantity[f64, W ** 2 / U]:
    return b ** 3 / (a * b)


def after[U: Unit, W: Unit](m: Move[U, W], t: Quantity[f64, W]) -> Position[f64, U]:
    return Position(m.at.x + m.rate.x * t, m.at.y + m.rate.y * t)


def mixed[U: Unit](a: Quantity[f64, U * u.km], b: Quantity[f64, U * u.m]) -> Quantity[f64, U * u.m]:
    return a + b


def total[U: Unit](x: Quantity[Array[f64, 1], U]) -> Quantity[f64, U]:
    found = 0.0 * U
    for value in x:
        found += value
    return found


def again[U: Unit](x: Quantity[f64, U], n: i64) -> f64:
    if n == 0:
        return x.value
    return again(x * x, n - 1)


def apply[U: Unit, W: Unit](
    f: Callable[[Quantity[f64, U]], Quantity[f64, W]], x: Quantity[f64, U]
) -> Quantity[f64, W]:
    return f(x)


def main():
    print(back(3.0 * u.kpc, 2.0 * u.s))
    print(root(9.0 * u.km ** 2), root(4.0 * u.km * u.m), root(9.0 * u.J))
    print(ratio(3.0 * u.kpc, 1500.0 * u.pc), inverse(4.0 * u.kg, 6.0 * u.m / u.s))
    start = Position(1.0 * u.kpc, 2.0 * u.kpc)
    move = Move(start, Position(1.0 * u.kpc / u.Myr, 0.0 * u.kpc / u.Myr), 4.0 * u.pc ** 2)
    print(move)
    print(after(move, 3.0 * u.Myr))
    print(mixed(2.0 * u.s * u.km, 5.0 * u.s * u.m), mixed(2.0 * u.km, 5.0 * u.m))
    print(total(Array([1.0, 2.5]) * u.K), again(2.0 * u.km, 3))
    print(apply(lambda x: x * x, 3.0 * u.km))
";
    let expected = "6.0 kpc\n\
         3.0 km 2.0 km(1/2) m(1/2) 3.0 J(1/2)\n\
         3.0 9.0 m2 / (kg s2)\n\
         Move(at=Position(x=1.0 kpc, y=2.0 kpc), rate=Position(x=1.0 kpc / Myr, y=0.0 kpc / Myr), area=4e-06 kpc2)\n\
         Position(x=4.0 kpc, y=2.0 kpc)\n\
         2005.0 m s 2005.0 m\n\
         3.5 K 256.0\n\
         9.0 km2\n";
    prints("open-units-products", program, expected).unwrap();
}

/// Operators and indexing written for one vector or many in any unit, and a method for one unit alone.
#[test]
fn operators_keep_an_open_unit() {
    let program = r#"from astrobaryon import units as u


class Vector[V, U: Unit](Struct, Copy):
    """A plane vector."""
    x: Quantity[V, U]
    y: Quantity[V, U]

    def __add__(self: Vector[f64, U], other: Vector[f64, U]) -> Vector[f64, U]:
        return Vector(self.x + other.x, self.y + other.y)

    def __add__(self: Vector[Array[f64, 1], U], other: Vector[Array[f64, 1], U]) -> Vector[Array[f64, 1], U]:
        return Vector(self.x + other.x, self.y + other.y)

    def __mul__(self: Vector[f64, U], k: f64) -> Vector[f64, U]:
        return Vector(self.x * k, self.y * k)

    def __mul__[W: Unit](self: Vector[f64, U], k: Quantity[f64, W]) -> Vector[f64, U * W]:
        return Vector(self.x * k, self.y * k)

    def __neg__(self: Vector[f64, U]) -> Vector[f64, U]:
        return Vector(-self.x, -self.y)

    def __eq__(self: Vector[f64, U], other: Vector[f64, U]) -> bool:
        return self.x == other.x and self.y == other.y

    def __getitem__(self: Vector[Array[f64, 1], U], i: i64) -> Vector[f64, U]:
        return Vector(self.x[i], self.y[i])

    def __len__(self: Vector[Array[f64, 1], U]) -> i64:
        return len(self.x)

    def dot[W: Unit](self: Vector[f64, U], other: Vector[f64, W]) -> Quantity[f64, U * W]:
        return self.x * other.x + self.y * other.y

    def to_km(self: Vector[f64, u.pc]) -> Vector[f64, u.km]:
        return Vector(self.x.to(u.km), self.y.to(u.km))


def main():
    f = Vector(1.0 * u.N, 2.0 * u.N)
    d = Vector(3.0 * u.m, 4.0 * u.m)
    print(f + f, f * 2.0, d * (2.0 * u.s), -f, f == f, f.dot(d), f.dot(d).to(u.J))
    many = Vector(Array([1.0, 2.0]) * u.km, Array([1.0, 2.0]) * u.km)
    print((many + many)[1], len(many), many[0] + d2(d))
    print(Vector(1.0 * u.pc, 1.0 * u.pc).to_km())


def d2(d: Vector[f64, u.m]) -> Vector[f64, u.km]:
    return Vector(d.x.to(u.km), d.y.to(u.km))
"#;
    let expected = "Vector(x=2.0 N, y=4.0 N) Vector(x=2.0 N, y=4.0 N) Vector(x=6.0 m s, y=8.0 m s) Vector(x=-1.0 N, y=-2.0 N) True 11.0 N m 11.0 J\n\
         Vector(x=4.0 km, y=4.0 km) 2 Vector(x=1.003 km, y=1.004 km)\n\
         Vector(x=30856775814913.67 km, y=30856775814913.67 km)\n";
    prints("open-units-vector", program, expected).unwrap();
}

/// An `__init__` and a property for each kind of value, whose receiver leaves the unit open.
#[test]
fn an_initializer_leaves_its_unit_to_its_arguments() {
    let program = r#"from astrobaryon import units as u


class Vec[V, U: Unit](Struct):
    x: Quantity[V, U]
    n: i64

    def __init__(self: Vec[f64, U], x: Quantity[f64, U]):
        self.x = x * 2.0
        self.n = 1

    def __init__(self: Vec[Array[f64, 1], U], x: Quantity[Array[f64, 1], U]):
        self.x = x * 2.0
        self.n = len(x.value)

    @property
    def first(self: Vec[f64, U]) -> Quantity[f64, U]:
        return self.x

    @property
    def first(self: Vec[Array[f64, 1], U]) -> Quantity[f64, U]:
        return self.x[0]

    def only_km(self: Vec[f64, u.km]) -> str:
        return "km"


def main():
    print(Vec(3.0 * u.kpc), Vec(Array([1.0, 2.0]) * u.pc))
    print(Vec(3.0 * u.kpc).first, Vec(Array([1.0, 2.0]) * u.pc).first)
    print(Vec(3.0 * u.km).only_km())
    v: Vec[f64, u.pc] = Vec[f64, u.pc](3.0 * u.kpc)
    print(v)
"#;
    let expected = "Vec(x=6.0 kpc, n=1) Vec(x=[2. 4.] pc, n=2)\n\
         6.0 kpc 2.0 pc\n\
         km\n\
         Vec(x=6000.0 pc, n=1)\n";
    prints("open-units-init", program, expected).unwrap();
}

/// A receiver that writes one type argument and leaves the other to the class, for types as for units.
#[test]
fn a_receiver_leaves_a_type_open() {
    let program = "class Pair[A, B](Struct):
    a: A
    b: B

    def three(self: Pair[f64, B], n: B) -> i64:
        return 1

    def __init__(self: Pair[f64, B], b: Owned[B]):
        self.a = 0.5
        self.b = b


def main():
    p = Pair([1, 2])
    print(p.a, p.b, p.three([1]))
";
    let expected = "0.5 [1, 2] 1\n";
    prints("open-units-pairs", program, expected).unwrap();
}

/// A program's own trait `Unit` is a bound as before: programs that built with 1.0.0 build unchanged.
#[test]
fn a_trait_named_unit_is_still_the_programs_own() {
    let program = "class Unit(Protocol):
    def size(self) -> f64: ...


class Brick(Struct, Copy, Unit):
    n: f64

    def size(self) -> f64:
        return self.n


def larger[U: Unit](a: U, b: U) -> f64:
    return max(a.size(), b.size())


def main():
    print(larger(Brick(2.0), Brick(3.0)))
";
    let expected = "3.0\n";
    prints("open-units-own", program, expected).unwrap();
}

/// `@default_types` gives a unit for a unit parameter, so a bare class name and a class function
/// that says nothing of the unit take it (decision 0091).
#[test]
fn a_unit_parameter_has_a_default() {
    let program = "from astrobaryon import units as u


@default_types(f64, u.kpc)
class Place[V, U: Unit](Struct, Copy):
    x: Quantity[V, U]

    def origin() -> Place[f64, u.kpc]:
        return Place(0.0 * u.kpc)


def beyond(p: Place) -> Place:
    return Place(p.x + 1.0 * u.kpc)


def main():
    print(beyond(Place.origin()), Place(2.0 * u.km))
";
    let expected = "Place(x=1.0 kpc) Place(x=2.0 km)\n";
    prints("open-units-default", program, expected).unwrap();
}
