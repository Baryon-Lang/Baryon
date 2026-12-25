//! Joining dicts, `a | b`, `a |= b` and `{**a, "k": 1}`, and tuples, `(2, 3) + (4,)` and
//! `(0,) * 3` (roadmap 1.9.2253), built and run. The ownership sweep runs the same forms under
//! Valgrind; `tests/joined_values.rs` holds what the check refuses.

use super::examples::prints;

/// A later entry takes the place of an earlier one with its key, a new key goes last, and both
/// sides stay as they were. A side that raises joins nothing. Python prints the same lines.
#[test]
fn dicts_join_as_pythons() {
    let program = r#"
class Settings(Struct):
    options: dict[str, int]

    def add(self: InOut[Self], more: dict[str, int]):
        self.options |= more


class Bad(Exception):
    code: int


def names(code: int) -> Raises[dict[str, str], Bad]:
    if code > 0:
        raise Bad(code)
    return {"r": f"v{code}"}


def main():
    a = {"x": 1, "y": 2}
    b = {"y": 3, "z": 4}
    print(a | b, b | a, a, b)
    a |= b
    a |= a
    print(a, a | {"w": 9} | b)
    a = a | {"q": 0}
    print(a)
    settings = Settings({"d": 1})
    settings.add({"e": 2, "d": 5})
    print(settings.options)
    first = {f"k{i}": f"v{i}" for i in range(3)}
    more = {"k1": "new".upper(), "k7": "seven".upper()}
    print({**first, "k0": "zero".upper(), **more, "end": "e".upper()})
    print({**more}, {0: "s", **{1: "t"}}, len(first))
    for code in range(2):
        try:
            print({"a": "b".upper(), **names(code), "c": "d".upper()}, more | names(code))
            more |= names(code)
        except Bad as error:
            print("bad", error.code)
    print(more)
    nested = {"in": {"a": 1}}
    nested["in"] |= {"b": 2}
    print(nested)
    print({(1, "a".upper()): (2.5, "b".upper())} | {(2, "c"): (3.5, "d")})
    widths: dict[str, f64] = {"t": 1.0}
    print(widths | {"u": 2.0}, widths | {})
"#;
    prints(
        "joined-dicts",
        program,
        r"{'x': 1, 'y': 3, 'z': 4} {'y': 2, 'z': 4, 'x': 1} {'x': 1, 'y': 2} {'y': 3, 'z': 4}
{'x': 1, 'y': 3, 'z': 4} {'x': 1, 'y': 3, 'z': 4, 'w': 9}
{'x': 1, 'y': 3, 'z': 4, 'q': 0}
{'d': 5, 'e': 2}
{'k0': 'ZERO', 'k1': 'NEW', 'k2': 'v2', 'k7': 'SEVEN', 'end': 'E'}
{'k1': 'NEW', 'k7': 'SEVEN'} {0: 's', 1: 't'} 3
{'a': 'B', 'r': 'v0', 'c': 'D'} {'k1': 'NEW', 'k7': 'SEVEN', 'r': 'v0'}
bad 1
{'k1': 'NEW', 'k7': 'SEVEN', 'r': 'v0'}
{'in': {'a': 1, 'b': 2}}
{(1, 'A'): (2.5, 'B'), (2, 'c'): (3.5, 'd')}
{'t': 1.0, 'u': 2.0} {'t': 1.0}
",
    )
    .unwrap();
}

/// A joined tuple has the types of all its items, so it is a shape, a result and a key as any
/// other (issue #3302). Python prints the same lines.
#[test]
fn tuples_join_and_repeat() {
    let program = r#"
def marked(star: tuple[str, int]) -> tuple[str, int, str]:
    return star + (f"{star[0]}!",)


def main():
    three = (1, 2) + (3,)
    print(three, len(three), three[2] + 1, three + (), () + (1,))
    print(("a".upper(), 1.5) + (2, "b".upper()), marked(("vega".upper(), 1)))
    pair = ("name".upper(), 1)
    four = pair + pair
    print(pair, four, four * 2)
    print((0,) * 3, (1, "s") * 0, 3 * (1, 2))
    print(Array.zeros((2, 3) + (4,)).shape)
    turned = (1, 2)
    turned = (turned[1],) + (turned[0],)
    turned += ()
    turned *= 1
    print(turned, (1, 2) + (3,) == three, sum(three + three))
    total = 0
    for i in range(3):
        a, b, c = (i, i + 1) + (i + 2,)
        total += a * b * c
    print(total)
"#;
    prints(
        "joined-tuples",
        program,
        r"(1, 2, 3) 3 4 (1, 2, 3) (1,)
('A', 1.5, 2, 'B') ('VEGA', 1, 'VEGA!')
('NAME', 1) ('NAME', 1, 'NAME', 1) ('NAME', 1, 'NAME', 1, 'NAME', 1, 'NAME', 1)
(0, 0, 0) () (1, 2, 1, 2, 1, 2)
(2, 3, 4)
(2, 1) True 12
30
",
    )
    .unwrap();
}
