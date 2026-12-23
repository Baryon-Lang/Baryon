//! `match` on text (roadmap 1.7.63): string literals as whole patterns, inside tuples, class
//! patterns and `T | None` subjects, with `|` patterns, captures and guards.

use super::examples::prints;

/// Every place a string literal may stand in a pattern.
const PROGRAM: &str = "\
class Star(Struct):
    kind: str
    mass: f64


class Dust(Struct):
    grain: str


def describe(command: str) -> str:
    match command:
        case \"go\" | \"run\":
            return \"moving\"
        case \"stop\":
            return \"still\"
        case \"\":
            return \"nothing\"
        case other if other.startswith(\"x\"):
            return f\"custom {other}\"
        case 'é\\t\\'':
            return \"escapes\"
        case other:
            return f\"unknown {other}\"


def nucleus(pair: tuple[str, int]) -> str:
    match pair:
        case (\"H\", 1):
            return \"proton\"
        case (\"H\", _):
            return \"isotope\"
        case (\"He\" | \"Li\", n):
            return f\"light {n}\"
        case _:
            return \"other\"


def named(name: str | None) -> str:
    match name:
        case None:
            return \"none\"
        case \"n1\":
            return \"one\"
        case _:
            return \"some\"


def body(what: Star | Dust) -> f64:
    match what:
        case Star(\"dwarf\", mass=m):
            return m
        case Star(kind=\"giant\"):
            return 100.0
        case Dust(\"ice\"):
            return 0.5
        case _:
            return -1.0


def main():
    for word in [\"go\", \"run\", \"stop\", \"\", \"xyz\", \"é\\t'\", \"gone\", \"g\"]:
        print(describe(word))
    for pair in [(\"H\", 1), (\"H\", 2), (f\"H{'e'}\", 4), (\"C\", 12)]:
        print(nucleus(pair))
    print(named(None), named(f\"n{1}\"), named(\"n10\"))
    print(body(Star(\"dwarf\", 0.8)), body(Star(\"giant\", 9.0)), body(Star(\"main\", 1.0)))
    print(body(Dust(\"ice\")), body(Dust(\"silicate\")))
    match \" On \".strip().lower():
        case \"on\":
            print(\"computed\")
        case _:
            print(\"wrong\")
";

/// What Python prints for the same program, with the two structs as dataclasses.
#[test]
fn text_matches_as_in_python() {
    prints(
        "match-text",
        PROGRAM,
        "\
moving
moving
still
nothing
custom xyz
escapes
unknown gone
unknown g
proton
isotope
light 4
other
none one some
0.8 100.0 -1.0
0.5 -1.0
computed
",
    )
    .unwrap();
}
