//! Unions of structs built and run (decision 0032): members made into their union, `match`
//! with class patterns picking the member, `print` of a union, and a union whose member owns
//! memory dropped.

use super::wider_counters::prints_cleanly;
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// Builds `program` as a package's `main.byn`, runs it, and returns what it printed and wrote
/// to standard error. A failed build returns its errors as what the program printed.
fn run(name: &str, program: &str) -> io::Result<(String, String)> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, program) = baryon_build(&directory)?;
    if !output.status.success() {
        return Ok((stderr(&output), String::new()));
    }
    let run = Command::new(&program).output()?;
    Ok((
        String::from_utf8_lossy(&run.stdout).into_owned(),
        stderr(&run),
    ))
}

/// Decision 0032's boundary conditions: each kind passed where a `Boundary` is expected and
/// taken apart by keyword, by position and with no fields.
#[test]
fn boundary_conditions_build_and_run() {
    let program = "\
class Periodic(Struct, Copy):
    pass


class Dirichlet(Struct, Copy):
    value: f64


class Neumann(Struct, Copy):
    flux: f64


class Robin(Struct, Copy):
    a: f64
    b: f64
    g: f64


Boundary = Periodic | Dirichlet | Neumann | Robin


def ghost_value(boundary: Boundary, inside: f64, dx: f64) -> f64:
    match boundary:
        case Periodic():
            return inside
        case Dirichlet(value=v):
            return 2.0 * v - inside
        case Neumann(flux):
            return inside + flux * dx
        case Robin(a, b, g):
            return (g * dx + (b - 0.5 * a * dx) * inside) / (b + 0.5 * a * dx)


def main():
    edges: list[Boundary] = [Periodic(), Dirichlet(300.0), Neumann(2.0), Robin(1.0, 2.0, 3.0)]
    for edge in edges:
        print(ghost_value(edge, 1.0, 0.1))
    left: Boundary = Robin(1.0, 2.0, 3.0)
    left = Dirichlet(0.5)
    print(left, ghost_value(left, 1.0, 0.1))
";
    let printed = "1.0\n599.0\n1.2\n1.0975609756097562\nDirichlet(value=0.5) 0.0\n";
    assert_eq!(
        run("unions-boundary", program).unwrap(),
        (printed.to_owned(), String::new())
    );
}

/// A union with an enum and `None` among its members: `case None:`, enum member patterns, and
/// a literal inside a class pattern, each tested in order.
#[test]
fn unions_with_enums_and_none_build_and_run() {
    let program = "\
class Side(Enum):
    LEFT = 0
    RIGHT = 1


class Wall(Struct, Copy):
    position: f64


Event = Side | Wall | None


def code(event: Event) -> i64:
    match event:
        case None:
            return 0
        case Side.LEFT:
            return 1
        case Side.RIGHT:
            return 2
        case Wall(position=0.0):
            return 3
        case Wall():
            return 4


def main():
    print(code(None), code(Side.LEFT), code(Side.RIGHT), code(Wall(0.0)), code(Wall(1.5)))
    print(Wall(1.5), Side.RIGHT)
";
    let printed = "0 1 2 3 4\nWall(position=1.5) Side.RIGHT\n";
    assert_eq!(
        run("unions-events", program).unwrap(),
        (printed.to_owned(), String::new())
    );
}

/// A member holding a `str` makes the union own memory: a `match` reads the other member, and
/// the drop at the end of `main` frees the string through a switch on the tag.
#[test]
fn a_union_that_owns_memory_is_dropped_by_its_member() {
    let program = "\
class Named(Struct):
    name: str


class Plain(Struct, Copy):
    x: f64


Thing = Named | Plain


def size(thing: Thing) -> f64:
    match thing:
        case Plain(x):
            return x
        case _:
            return 0.0


def main():
    named: Thing = Named(\"argon\".copy())
    print(size(named), size(Plain(2.0)))
    print(named)
";
    let printed = "0.0 2.0\nNamed(name='argon')\n";
    assert_eq!(
        run("unions-owned", program).unwrap(),
        (printed.to_owned(), String::new())
    );
}

/// A capture that is not a copy type borrows its part of a read-only subject in place
/// (decision 0032, roadmap 1.9.50): the array and `str` inside a method's `self.mask` and
/// `self.label`, a field of a borrowed parameter, and the `str` and list fields of a borrowed
/// union's member. Before, lowering stopped on "capturing a value that is not a copy type".
#[test]
fn captures_borrow_from_read_only_subjects() {
    let program = "\
class Named(Struct):
    name: str
    tags: list[str]


class Empty(Struct):
    pass


Thing = Named | Empty


class Grid(Struct):
    values: Array[f64, 1]
    mask: Array[bool, 1] | None
    label: str | None

    def total(self) -> f64:
        s = 0.0
        match self.mask:
            case None:
                s = self.values.sum()
            case m:
                for i in range(len(self.values)):
                    if m[i]:
                        s += self.values[i]
        return s

    def title(self) -> str:
        match self.label:
            case None:
                return \"untitled\"
            case text:
                return text.copy()


def describe(t: Thing) -> str:
    match t:
        case Named(name, tags):
            return f\"{name} {len(tags)} {tags[0]}\"
        case Empty():
            return \"empty\"


def count(g: Grid) -> int:
    match g.mask:
        case None:
            return 0
        case m:
            n = 0
            for b in m:
                if b:
                    n += 1
            return n


def main():
    g = Grid(Array([1.0, 2.0, 3.0]), Array([True, False, True]), f\"grid{1}\")
    print(g.total(), g.title(), count(g))
    h = Grid(Array([1.0, 2.0]), None, None)
    print(h.total(), h.title(), count(h))
    print(describe(Named(f\"n{2}\", [f\"a{3}\"])), describe(Empty()))
";
    let printed = "4.0 grid1 2\n3.0 untitled 0\nn2 1 a3 empty\n";
    assert_eq!(
        run("unions-captures", program).unwrap(),
        (printed.to_owned(), String::new())
    );
}

/// Decision 0032's molecules: a method every member shares, called on the union, and a union
/// whose members all name `Body` passed where a `T: Body` is expected; both run the method of
/// the member each value holds.
#[test]
fn shared_methods_and_trait_bounds_dispatch_on_the_member() {
    let program = "\
class Body(Protocol):
    def energy(self) -> f64: ...


class Atom(Struct, Copy, Body):
    m: f64
    v: f64

    def energy(self) -> f64:
        return 0.5 * self.m * self.v * self.v

    def scaled(self, factor: f64) -> f64:
        return factor * self.m


class Dimer(Struct, Copy, Body):
    first: Atom
    second: Atom

    def energy(self) -> f64:
        return self.first.energy() + self.second.energy()

    def scaled(self, factor: f64) -> f64:
        return factor * (self.first.m + self.second.m)


Molecule = Atom | Dimer


def total_energy[T: Body](bodies: list[T]) -> f64:
    total = 0.0
    for body in bodies:
        total += body.energy()
    return total


def main():
    molecules: list[Molecule] = [Atom(1.0, 2.0), Dimer(Atom(1.0, 1.0), Atom(2.0, 1.0))]
    for molecule in molecules:
        print(molecule.energy(), molecule.scaled(factor=2.0))
    print(total_energy(molecules))
";
    let printed = "2.0 2.0\n1.5 6.0\n3.5\n";
    assert_eq!(
        run("unions-methods", program).unwrap(),
        (printed.to_owned(), String::new())
    );
}

/// `case A(...) as a:` on a union binds `a` to the member `A` (roadmap 1.9.195, Neon's
/// 1.9.982), so its fields read as `A`'s, owned memory included. Before, `a` kept the union's
/// type, the checker let `a.x` through as unknown, and the build stopped in lowering.
#[test]
fn as_binds_the_matched_member() {
    let program = "\
class A(Struct):
    x: Array[f64, 1]
    name: str


class B(Struct):
    y: i64


def show(u: A | B):
    match u:
        case A(x, n) as p:
            print(\"A:\", x.sum(), n, p.x[0], p.name)
        case B(y) as q:
            print(\"B:\", y, q.y)


def main():
    show(A(Array.ones(4), \"heap_\" + \"name\"))
    show(B(7))
";
    let printed = "A: 4.0 heap_name 1.0 heap_name\nB: 7 7\n";
    assert_eq!(
        run("unions-as-member", program).unwrap(),
        (printed.to_owned(), String::new())
    );
}

/// A class pattern takes a generic struct apart (roadmap 4.2.7.6), its fields at the struct's
/// type arguments: alone, as a member of a union, and as one of two instantiations in it, which
/// an alias tells apart. Parts and members that own memory are borrowed, none freed twice.
#[test]
fn generic_members_are_picked_and_taken_apart() {
    let program = r#"class Pair[T](Struct):
    a: T
    b: list[T]


class Named(Struct):
    name: str
    size: i64 | None


@default_types(f64)
class Slot[T](Struct):
    value: T | None
    names: list[str]


Texts = Pair[str]
Wholes = Pair[i64]
Any = Pair[i64] | Pair[str] | Slot | Named


def told(q: Any) -> str:
    match q:
        case Texts() as texts:
            return f"texts {texts.a} {len(texts.b)} {texts.b[0]}"
        case Wholes(a=0):
            return "zero"
        case Wholes(whole) as pair:
            return f"whole {whole} {pair.b}"
        case Slot(value=None):
            return "empty"
        case Slot(value=v) as slot:
            return f"slot {v} {slot.names}"
        case Named(size=size) as named:
            return f"{named.name} {size}"


def alone[T: Copy](p: Pair[T]) -> T:
    match p:
        case Pair(first, _):
            return first


def main():
    values: list[Any] = [
        Pair("stop", ["x"]), Pair("going", [f"{7:30}"]), Pair(0, [1]), Pair(7, [8, 9]),
        Slot[f64](None, ["n"]), Slot(2.5, [f"{8:20}"]), Named("n", 3),
    ]
    for value in values:
        print(told(value))
    print(alone(Pair(4, [5])), alone(Pair(1.5, [5.0])))
"#;
    let printed = "\
texts stop 1 x
texts going 1                              7
zero
whole 7 [8, 9]
empty
slot 2.5 ['                   8']
n 3
4 1.5
";
    assert_eq!(
        run("unions-generic-members", program).unwrap(),
        (printed.to_owned(), String::new())
    );
}

/// A method called on a union runs the member's own, also where the first member is a generic
/// struct, whose type arguments the call needs (roadmap 4.2.7.6).
#[test]
fn methods_run_on_a_union_with_a_generic_first_member() {
    let program = r#"class Stack[T](Struct):
    items: list[T]

    def described(self, mark: str) -> str:
        return f"{mark} {len(self.items)} {self.items}"


class Tag(Struct):
    label: str

    def described(self, mark: str) -> str:
        return f"{mark} {self.label}"


def told(value: Stack[str] | Tag) -> str:
    return value.described("-")


def told_too(value: Tag | Stack[i64]) -> str:
    return value.described("+")


def main():
    print(told(Stack(["a", f"{1:20}"])), told(Tag("b")))
    print(told_too(Stack([1, 2])), told_too(Tag("c")))
"#;
    let printed = "- 2 ['a', '                   1'] - b\n+ 2 [1, 2] + c\n";
    assert_eq!(
        run("unions-generic-first", program).unwrap(),
        (printed.to_owned(), String::new())
    );
}

/// Class patterns on generic structs, plain and on unions, by the class's name and through an
/// alias of one instantiation, in generic functions, and nested in another (roadmap 1.7.30).
#[test]
fn class_patterns_on_generic_structs_build_and_run() -> io::Result<()> {
    prints_cleanly(
        "generic-class-patterns",
        include_str!("../fixtures/class_patterns/generic.byn"),
        include_str!("../fixtures/class_patterns/generic.txt"),
    )
}
