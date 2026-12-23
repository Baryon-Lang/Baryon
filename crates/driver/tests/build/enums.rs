//! Enums as a Python program writes them (roadmap 1.7.52): `from enum import Enum`, and a
//! member's `name`, computed by a switch on the value.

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
