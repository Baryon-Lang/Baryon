//! Enums as a Python program writes them (roadmap 1.7.52): `from enum import Enum`, and a
//! member's `name` and `value`, each computed by a switch on the member, and the member a value
//! belongs to.

use super::examples::prints;

/// `name` is read off a variable, a member named in place, a field, an item, a call's result
/// and a narrowed optional, and is a `str` like any other: printed, compared, joined, kept in
/// a struct, a list and a dict, returned and handed to a call that changes a list with it.
#[test]
fn a_member_gives_its_name() -> std::io::Result<()> {
    let program = "\
from enum import Enum


class Phase(Enum):
    SOLID = 1
    LIQUID = 2
    GAS = 3


class Cell(Struct):
    phase: Phase
    label: str


def at(kelvin: f64) -> Phase:
    if kelvin < 273.15:
        return Phase.SOLID
    return Phase.GAS


def note(names: InOut[list[str]], phase: Phase) -> None:
    names.append(phase.name)


def shown(phase: Phase | None) -> str:
    if phase is None:
        return \"none\"
    return phase.name


def main():
    phase = Phase.LIQUID
    print(phase.name, Phase.GAS.name, at(100.0).name)
    print(f\"[{phase.name:>8}]\", phase.name == \"LIQUID\", len(phase.name), phase.name.lower())
    cell = Cell(phase, phase.name)
    cell.label = cell.phase.name + \"!\"
    print(cell, cell.phase.name)
    phases = [Phase.GAS, Phase.SOLID]
    names = [one.name for one in phases]
    note(names, phase)
    print(names, phases[1].name, (Phase.GAS, 1)[0].name)
    counts = {phase.name: 1}
    counts[at(500.0).name] = 2
    print(counts, shown(None), shown(phase))
    text = phase.name if len(names) > 1 else \"few\"
    print(text)
";
    prints(
        "enum-names",
        program,
        "\
LIQUID GAS SOLID
[  LIQUID] True 6 liquid
Cell(phase=Phase.LIQUID, label='LIQUID!') LIQUID
['GAS', 'SOLID', 'LIQUID'] SOLID GAS
{'LIQUID': 1, 'GAS': 2} none LIQUID
LIQUID
",
    )
}

/// An enum of one member, and one whose member is itself called `name`, as Python allows: the
/// class gives the member, and the member gives its name.
#[test]
fn a_member_may_be_called_name() -> std::io::Result<()> {
    let program = "\
class Column(Enum):
    name = 1
    mass = 2


class Only(Enum):
    ONE = 1


def main():
    print(Column.name, Column.name.name, Column.mass.name, Only.ONE.name)
";
    prints("enum-name-member", program, "Column.name name mass ONE\n")
}

/// `value` is what is written after a member, of the type the class's values share, and `auto()`
/// counts on from the highest one before it. A call of the class gives the member a value belongs
/// to, or raises Python's `ValueError`. Every line is what Python 3.13 prints.
#[test]
fn a_member_gives_its_value_and_a_value_its_member() -> std::io::Result<()> {
    let program = "\
from enum import Enum, auto


class Phase(Enum):
    SOLID = auto()
    LIQUID = 10
    GAS = auto()
    PLASMA = 3
    LAST = auto()


class Filter(Enum):
    BLUE = \"b\"
    VISUAL = \"it's\"


class Scale(Enum):
    HALF = 0.5
    WHOLE = 1.0


class Switch(Enum):
    ON = True
    OFF = False


def find(n: int) -> Raises[Phase, ValueError]:
    return Phase(n)


def total(phases: list[Phase]) -> int:
    return sum([p.value for p in phases])


def main():
    phases = [Phase.SOLID, Phase.LIQUID, Phase.GAS, Phase.PLASMA, Phase.LAST]
    print([p.value for p in phases])
    print(Filter.VISUAL.value, Scale.HALF.value * 3.0, Switch.ON.value)
    print(total([Phase.GAS, Phase.PLASMA]))
    f = Filter.BLUE
    s = f.value + f.value.upper()
    print(s, f\"{f.value:>4}|{Phase.GAS.value:04d}\")
    try:
        print(find(11), Phase(1).name, Filter(\"it's\"), Scale(1.0), Switch(False))
        print(Phase(value=12) == Phase.LAST)
        print(find(2))
    except ValueError as e:
        print(e.message)
    for text in [\"b\", \"x'y\", \"q\"]:
        try:
            print(Filter(text).name)
        except ValueError as e:
            print(e.message)
    try:
        print(Scale(2.5))
    except ValueError as e:
        print(e.message)
    if Phase.GAS.value > 3 and Phase.GAS.value == 11:
        print(\"yes\")
";
    prints(
        "enum-values",
        program,
        "\
[1, 10, 11, 3, 12]
it's 1.5 True
14
bB    b|0011
Phase.GAS SOLID Filter.VISUAL Scale.WHOLE Switch.OFF
True
2 is not a valid Phase
BLUE
\"x'y\" is not a valid Filter
'q' is not a valid Filter
2.5 is not a valid Scale
yes
",
    )
}

/// A value may be computed from constants, bit operators and the members before it, and `auto()`
/// counts on from it. Every line is what Python 3.13 prints.
#[test]
fn a_computed_value_is_read_and_looked_up() -> std::io::Result<()> {
    let program = "\
from enum import Enum, auto

LIMIT: Final = 40


class Access(Enum):
    READ = 1
    WRITE = 1 << 1
    BOTH = READ | WRITE
    NONE = READ & WRITE
    INVERTED = ~BOTH
    LARGE = LIMIT + 2
    NEXT = auto()


def main():
    print([a.value for a in [Access.WRITE, Access.BOTH, Access.NONE, Access.INVERTED]])
    print(Access.LARGE.value, Access.NEXT.value)
    try:
        print(Access(3), Access(0), Access(-4), Access(43))
        print(Access(5))
    except ValueError as e:
        print(e.message)
";
    prints(
        "enum-computed",
        program,
        "\
[2, 3, 0, -4]
42 43
Access.BOTH Access.NONE Access.INVERTED Access.NEXT
5 is not a valid Access
",
    )
}

/// Values are read off a field, a call's result, a narrowed optional and a member named in place,
/// and serve as a default, a dict's key and a `match`'s subject; the looked-up value may be a text
/// made for the call, and lists made before a failed lookup are dropped. Members may themselves be
/// called `value` and `name`. Python prints the same, but for the members inside a list.
#[test]
fn values_and_lookups_work_wherever_an_expression_does() -> std::io::Result<()> {
    let program = "\
import enum
from enum import Enum, auto


class Side(Enum):
    LEFT = -1
    RIGHT = 1


class Column(Enum):
    value = \"v\"
    name = \"n\"


class Unit(Enum):
    METRE = \"m\"
    SECOND = \"s\"
    NONE = \"\"


class Speed(Enum):
    ZERO = 0.0
    LIGHT = 2.99792458e8


class Step(Enum):
    ONE = enum.auto()
    TWO = auto()


class Cell(Struct):
    side: Side
    unit: Unit


def at(i: int) -> Side:
    return Side.LEFT if i < 0 else Side.RIGHT


def shown(side: Side | None) -> int:
    if side is None:
        return 0
    return side.value


def parse(words: list[str]) -> Raises[list[Unit], ValueError]:
    seen: list[str] = []
    units: list[Unit] = []
    for word in words:
        seen.append(word + \"!\")
        units.append(Unit(word.strip()))
    return units


def width(side: int = Side.LEFT.value) -> int:
    return side * 2


def main():
    cell = Cell(at(-3), Unit.SECOND)
    print(cell.side.value, cell.unit.value + \"^2\", at(3).value, shown(None), shown(Side.RIGHT))
    print(Side.LEFT.value, Column.value.value, Column.name.value, Column.name.name)
    counts = {Unit.METRE.value: 1}
    counts[cell.unit.value] = Step.TWO.value
    print(counts, width())
    total = 0
    for i in range(4):
        total += at(i - 2).value * Step.TWO.value
    print(total, Speed.LIGHT.value / 2.0)
    match cell.side.value:
        case -1:
            print(\"minus\")
        case _:
            print(\"other\")
    try:
        print(parse([\"m \", \" s\", \"\"]))
        print(parse([\"m\", \"kg\" + \"2\"]))
    except ValueError as e:
        print(e.message)
    try:
        while Side(-1) == Side.LEFT:
            print(Side(1))
            kept = [f\"{i}\" for i in range(3)]
            print(Side(len(kept)))
    except ValueError as e:
        print(e.message)
    try:
        x = float(\"nan\")
        print(Speed(-0.0), Speed(x))
    except ValueError as e:
        print(e.message)
    unit = Unit.METRE
    unit.value.upper()
    print(unit.value[0], len(unit.value), unit.value in [\"m\"])
";
    prints(
        "enum-value-places",
        program,
        "\
-1 s^2 1 0 1
-1 v n name
{'m': 1, 's': 2} -2
0 149896229.0
minus
[Unit.METRE, Unit.SECOND, Unit.NONE]
'kg2' is not a valid Unit
Side.RIGHT
3 is not a valid Side
nan is not a valid Speed
m 1 True
",
    )
}
