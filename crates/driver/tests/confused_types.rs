//! Types the checker once let stand for others (roadmap 1.9.949, 1.9.857, 1.9.864, 1.9.870,
//! 1.9.854, 1.9.1036, 1.9.1035, 1.9.1104 and 1.9.1105): a `self` annotated with another type,
//! a guarded `case` capture that kept its variable narrowed, a struct's own `copy` of another
//! shape called through a type parameter, a union passed for a trait whose method takes `Self`
//! past the receiver, a generic `Copy` struct that holds another instance of its class, a
//! method whose first parameter is another type called through a value, through a trait or as
//! a `copy`, and a `copy` returning other type arguments. Each built a program that read a value as a type it was not.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines.
fn check_one(text: &str) -> String {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", text) {
        return error.to_string();
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// A method's `self` is a value of its own class, so annotating it with another type is an error
/// (roadmap 1.9.949, Neon's issue #1305): dispatch passed the struct where the method read a `str`
/// or another struct. `self: InOut[Self]` and `self: Victim` stay fine.
#[test]
fn self_must_be_the_class_the_method_belongs_to() {
    let program = r"class BadTrait(Protocol):
    def foo(self) -> i64: ...


class Victim(Struct, BadTrait):
    a: i64
    b: i64

    def __del__(self: InOut[str]):
        print(self)

    @property
    def prop(self: str) -> i64:
        return len(self)

    def __call__(self: str) -> i64:
        return len(self)

    def __add__(self: str, other: i64) -> i64:
        return len(self) + other

    def meth(self: Other) -> i64:
        return self.x

    def foo(self: str) -> i64:
        return len(self)

    def fine(self: InOut[Self], k: i64):
        self.a = k

    def also(self: Victim) -> i64:
        return self.a


class Other(Struct):
    x: i64


def run[T: BadTrait](x: T) -> i64:
    return x.foo()


def main():
    v = Victim(1, 100)
    print(run(v))
";
    assert_eq!(
        check_one(program),
        "\
error: `self` is a `Victim`, found `str`
 --> main.byn:9:23
  |
9 |     def __del__(self: InOut[str]):
  |                       ^^^^^^^^^^ not the class the method belongs to
  = note: leave `self` unannotated, or write `self: InOut[Self]` to change it; a function of another type is declared outside the class

error: `self` is a `Victim`, found `str`
  --> main.byn:13:20
   |
13 |     def prop(self: str) -> i64:
   |                    ^^^ not the class the method belongs to
   = note: leave `self` unannotated, or write `self: InOut[Self]` to change it; a function of another type is declared outside the class

error: `self` is a `Victim`, found `str`
  --> main.byn:16:24
   |
16 |     def __call__(self: str) -> i64:
   |                        ^^^ not the class the method belongs to
   = note: leave `self` unannotated, or write `self: InOut[Self]` to change it; a function of another type is declared outside the class

error: `self` is a `Victim`, found `str`
  --> main.byn:19:23
   |
19 |     def __add__(self: str, other: i64) -> i64:
   |                       ^^^ not the class the method belongs to
   = note: leave `self` unannotated, or write `self: InOut[Self]` to change it; a function of another type is declared outside the class

error: `self` is a `Victim`, found `Other`
  --> main.byn:22:20
   |
22 |     def meth(self: Other) -> i64:
   |                    ^^^^^ not the class the method belongs to
   = note: leave `self` unannotated, or write `self: InOut[Self]` to change it; a function of another type is declared outside the class

error: `self` is a `Victim`, found `str`
  --> main.byn:25:19
   |
25 |     def foo(self: str) -> i64:
   |                   ^^^ not the class the method belongs to
   = note: leave `self` unannotated, or write `self: InOut[Self]` to change it; a function of another type is declared outside the class"
    );
}

/// A `case` capture binds its name before the guard runs, so when the guard fails the variable
/// holds the subject, not what a check before the `match` narrowed it to (roadmap 1.9.857, Neon's
/// issue #1310): the next case sees `Node | None`, not `Node`.
#[test]
fn a_guarded_capture_does_not_keep_a_narrowing() {
    let program = r"class Node(Struct):
    v: i64
    next: Node | None


def main() -> None:
    x: Node | None = Node(7, None)
    if x is not None:
        match None:
            case x if False:
                pass
            case _:
                x.v += 1
                print(x.v)
    y: Node | None = Node(7, None)
    if y is not None:
        match None:
            case None as y if False:
                pass
            case _:
                y.v += 1
                print(y.v)
";
    assert_eq!(
        check_one(program),
        "\
error: `x` may be `None`
  --> main.byn:13:17
   |
13 |                 x.v += 1
   |                 ^ has type `Node | None`
   = note: check it first: `if x is not None:`

error: `x` may be `None`
  --> main.byn:14:23
   |
14 |                 print(x.v)
   |                       ^ has type `Node | None`
   = note: check it first: `if x is not None:`

error: `y` may be `None`
  --> main.byn:21:17
   |
21 |                 y.v += 1
   |                 ^ has type `Node | None`
   = note: check it first: `if y is not None:`

error: `y` may be `None`
  --> main.byn:22:23
   |
22 |                 print(y.v)
   |                       ^ has type `Node | None`
   = note: check it first: `if y is not None:`"
    );
}

/// `x.copy()` on a type parameter borrows `x` and writes a new value with no error, so a struct
/// whose own `copy` takes `self` as `Owned`, takes more, or returns another type or an error cannot
/// fix the parameter (roadmap 1.9.864, Neon's issue #1317). `def copy(self) -> GoodCopy` can.
#[test]
fn a_copy_through_a_type_parameter_needs_the_plain_shape() {
    let program = r"class OwnedCopy(Struct):
    items: list[i64]

    def copy(self: Owned[OwnedCopy]) -> OwnedCopy:
        return OwnedCopy(self.items)


class GoodCopy(Struct):
    items: list[i64]

    def copy(self) -> GoodCopy:
        return GoodCopy(self.items.copy())


def dup[T](x: T) -> T:
    return x.copy()


def main():
    o = OwnedCopy([7])
    o2 = dup(o)
    print(o2.items[0])
    g = dup(GoodCopy([8]))
    print(g.items[0])
";
    assert_eq!(
        check_one(program),
        "\
error: `dup` calls `.copy()` on `T`, and `OwnedCopy.copy` has another shape
  --> main.byn:21:10
   |
21 |     o2 = dup(o)
   |          ^^^^^^ a copy of another shape
   = note: a copy through a type parameter borrows `self` and returns the struct, with no error: `def copy(self) -> OwnedCopy`"
    );
}

/// A call on a union runs the method of the member the receiver holds, so a trait whose method
/// takes or returns `Self` past the receiver cannot be had by a union: the other `Self` may hold
/// another member (roadmap 1.9.870, Neon's issue #1323). One member's type still has it.
#[test]
fn a_union_lacks_a_trait_that_names_self_past_the_receiver() {
    let program = r#"class Proto(Protocol):
    def combine(self, other: Self) -> int: ...


class A(Struct, Proto):
    s: str

    def combine(self, other: A) -> int:
        return len(self.s) + len(other.s)


class B(Struct, Proto):
    n: int

    def combine(self, other: B) -> int:
        return self.n + other.n


def run[T: Proto](x: T, y: T) -> int:
    return x.combine(y)


def main():
    a: A | B = A("hello world")
    b: A | B = B(42)
    print(run(a, b))
    print(run(A("x"), A("yz")))
"#;
    assert_eq!(
        check_one(program),
        "\
error: `run` needs `T` to be a `Proto`, found `A | B`
  --> main.byn:26:11
   |
26 |     print(run(a, b))
   |           ^^^^^^^^^ bound not satisfied
   = note: a union has a trait when every member has it and no method of `Proto` takes or returns `Self` past its receiver; pass one member's type instead"
    );
}

/// A generic `Copy` struct whose field holds another instance of its class, `Node[i64] | None`,
/// holds itself once that instance is made, through a box a copy by its bits would free twice
/// (roadmap 1.9.854, Neon's issue #1307).
#[test]
fn a_generic_copy_struct_cannot_hold_an_instance_of_itself() {
    let program = r"class Node[T: Copy](Struct, Copy):
    val: T
    next: Node[i64] | None


def main():
    a = Node[i64](111, None)
    print(a.val)
";
    assert_eq!(
        check_one(program),
        "\
error: `Node` is declared `Copy`, but it holds itself, so it is not a copy type
 --> main.byn:1:7
  |
1 | class Node[T: Copy](Struct, Copy):
  |       ^^^^
  = note: a struct that holds itself keeps it on the heap, which a copy by its bits would free twice; remove `Copy`, and write `.copy()` where a second one is wanted"
    );
}

/// A method called through a value takes that value as its first parameter whatever the
/// parameter is called (roadmap 1.9.1036, Neon's issue #1433): the checker compared it with the
/// class only when it was named `self`, so `def deref(this: list[i64])` read the struct's bytes
/// as a list. Such a method is a function of the class: calling it through a value, through an
/// embedded field or on a union is an error, and the first parameter of a special method or a
/// property must be the class whatever its name. Calling it through the class stays fine.
#[test]
fn a_method_called_through_a_value_takes_it_first() {
    let program = r"class Inner(Struct):
    x: i64

    def zero() -> i64:
        return 0


class Outer(Struct):
    inner: Embed[Inner]


class S(Struct):
    x: i64

    def deref(this: list[i64]) -> i64:
        return this[0]

    def fine(this) -> i64:
        return this.x

    def __add__(this: str, other: i64) -> i64:
        return len(this) + other

    @property
    def size(me: list[i64]) -> i64:
        return me[0]


class T(Struct):
    x: i64

    def deref(this: list[i64]) -> i64:
        return this[0]


def main():
    s = S(0x41414141)
    print(s.deref(), s.fine(), S.deref([1]))
    o = Outer(Inner(3))
    print(o.zero(), Inner.zero())
    u: S | T = S(1)
    print(u.deref())
";
    let expected = [
        "error: `this` is a `S`, found `str`\n",
        "  --> main.byn:21:23\n",
        "   |\n",
        "21 |     def __add__(this: str, other: i64) -> i64:\n",
        "   |                       ^^^ not the class the method belongs to\n",
        "   = note: leave `this` unannotated, or write `this: InOut[Self]` to change it; a function of another type is declared outside the class\n",
        "\n",
        "error: `me` is a `S`, found `list[i64]`\n",
        "  --> main.byn:25:18\n",
        "   |\n",
        "25 |     def size(me: list[i64]) -> i64:\n",
        "   |                  ^^^^^^^^^ not the class the method belongs to\n",
        "   = note: leave `me` unannotated, or write `me: InOut[Self]` to change it; a function of another type is declared outside the class\n",
        "\n",
        "error: `deref` cannot be called on a `S`\n",
        "  --> main.byn:38:11\n",
        "   |\n",
        "38 |     print(s.deref(), s.fine(), S.deref([1]))\n",
        "   |           ^^^^^^^ `this` takes a `list[i64]`\n",
        "   = note: a method called through a value takes it as its first parameter; call this one through the class, `S.deref(...)`, or make its first parameter `self`\n",
        "\n",
        "error: `zero` cannot be called on a `Outer`\n",
        "  --> main.byn:40:11\n",
        "   |\n",
        "40 |     print(o.zero(), Inner.zero())\n",
        "   |           ^^^^^^ takes no value to call it on\n",
        "   = note: a method called through a value takes it as its first parameter; call this one through the class, `Inner.zero(...)`, or make its first parameter `self`\n",
        "\n",
        "error: `deref` cannot be called on a `S`\n",
        "  --> main.byn:42:11\n",
        "   |\n",
        "42 |     print(u.deref())\n",
        "   |           ^^^^^^^ `this` takes a `list[i64]`\n",
        "   = note: a method called through a value takes it as its first parameter; call this one through the class, `S.deref(...)`, or make its first parameter `self`",
    ];
    assert_eq!(check_one(program), expected.concat());
}

/// A struct's own `copy` called through a type parameter must return the struct with its own
/// type arguments (roadmap 1.9.1035, Neon's issue #1432): `Box[U]`'s `copy` returning
/// `Box[i64]` was taken as returning `Box[list[i64]]`, and the copy's integer was freed as a
/// list. One that returns `Good[U]` stays a copy.
#[test]
fn a_copy_returns_its_own_type_arguments() {
    let program = r"class Box[U](Struct):
    v: U

    def copy(self) -> Box[i64]:
        return Box(0x41414141)


class Good[U](Struct):
    v: U

    def copy(self) -> Good[U]:
        return Good(self.v.copy())


def dup[T](x: T) -> T:
    return x.copy()


def main():
    c = dup(Box([1, 2, 3]))
    print(len(c.v))
    g = dup(Good([4, 5]))
    print(g.v)
";
    let expected = [
        "error: `dup` calls `.copy()` on `T`, and `Box[list[i64]].copy` has another shape\n",
        "  --> main.byn:20:9\n",
        "   |\n",
        "20 |     c = dup(Box([1, 2, 3]))\n",
        "   |         ^^^^^^^^^^^^^^^^^^^ a copy of another shape\n",
        "   = note: a copy through a type parameter borrows `self` and returns the struct, with no error: `def copy(self) -> Box[list[i64]]`",
    ];
    assert_eq!(check_one(program), expected.concat());
}

/// A trait method or a `copy` whose first parameter is another type than its class is a
/// function of the class, so it neither implements the trait nor serves a copy through a type
/// parameter (roadmap 1.9.1104 and 1.9.1105, Neon's issues #1520 and #1521): a call through a
/// trait bound or `x.copy()` on a `T` passed the struct as a `list[i64]`.
#[test]
fn a_first_parameter_of_another_type_is_no_method() {
    let program = r"class P(Protocol):
    def deref(self) -> i64: ...


class BadTrait(Struct, P):
    n: i64

    def deref(this: list[i64]) -> i64:
        return this[0]


class BadCopy(Struct):
    n: i64

    def copy(this: list[i64]) -> BadCopy:
        return BadCopy(n=this[0])


def call_proto[T: P](x: T) -> i64:
    return x.deref()


def dup[T](x: T) -> T:
    return x.copy()


def main():
    print(call_proto(BadTrait(n=0x41414141)))
    print(dup(BadCopy(n=0x41414141)).n)
";
    assert_eq!(
        check_one(program),
        "\
error: `dup` calls `.copy()` on `T`, and `BadCopy.copy` has another shape
  --> main.byn:29:11
   |
29 |     print(dup(BadCopy(n=0x41414141)).n)
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^ a copy of another shape
   = note: a copy through a type parameter borrows `self` and returns the struct, with no error: `def copy(self) -> BadCopy`

error: `BadTrait.deref` does not match `deref` in the trait `P`
 --> main.byn:5:24
  |
5 | class BadTrait(Struct, P):
  |                        ^ the trait is named here
 ::: main.byn:8:9
  |
8 |     def deref(this: list[i64]) -> i64:
  |         ----- defined here
  = note: `P` lists `def deref(self) -> i64`
  = note: `BadTrait` defines `def deref(this: list[i64]) -> i64`"
    );
}
