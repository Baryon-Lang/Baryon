"""Writes the test programs of ERFA tranche 2 (roadmap 3.31.2) in this folder from ERFA
2.0.1's own test file, `t_erfa_c.c`.

Each test function of `t_erfa_c.c` becomes a Baryon function of the same name that sets up the
same arguments, calls the Baryon function, and checks every result with `vvd` or `viv` (in
`check.byn`), with the expected values and tolerances copied unchanged. Assignments carry over
as written; each ERFA call is replaced by the Baryon call given in `tranche_two_frames.py`,
`tranche_two_models.py` or `tranche_two_astrometry.py`, since ERFA writes results through
pointers and Baryon returns them. A call with no entry stops the script, so nothing is skipped
silently. The only checks left out are those of a status the Baryon function does not return,
listed as `unreturned`: `tpxes` and `tpxev` give no status yet, as `pyerfa` gives none. The
count of solutions of `tpors` and `tporv` is checked through `solutions`, which counts the
answers that are not NaN.

Run from the repository root with the path to `t_erfa_c.c`:

    python3 crates/driver/tests/fixtures/erfa/generate_tranche_two.py \\
        path/to/erfa-2.0.1/src/t_erfa_c.c
"""

import os
import re
import sys
import textwrap

# The group modules sit beside this script; leave no `__pycache__` in the repository.
sys.dont_write_bytecode = True

from tranche_two_astrometry import ASTROMETRY
from tranche_two_frames import FRAMES
from tranche_two_models import MODELS

# Every group: the file it writes, the names it imports from `erfa`, and for each ERFA test its
# local declarations and the Baryon form of each ERFA call.
GROUPS = {**FRAMES, **MODELS, **ASTROMETRY}

# What every program starts with: the checks and the names it uses.
HEADER = '''\
"""{title}

Each `t_` function is the test of the same name in ERFA 2.0.1's `t_erfa_c.c`, with its inputs,
expected values and tolerances, translated by `generate_tranche_two.py`. A check that fails
prints a line, as `t_erfa_c.c` does; `main` prints `done` at the end.
"""

{imports}

from check import viv, vvd
'''


def baryon_index(text):
    """C's `a[i][j]` as Baryon's `a[i, j]`."""
    return re.sub(r"\[(\d+)\]\[(\d+)\]", r"[\1, \2]", text)


def split_arguments(text):
    """The comma-separated arguments of a C call, keeping commas inside quotes and brackets, as
    in `"bpn(1,1)"`."""
    arguments = [""]
    depth = 0
    quoted = False
    for character in text:
        if character == '"':
            quoted = not quoted
        elif not quoted and character in "([":
            depth += 1
        elif not quoted and character in ")]":
            depth -= 1
        elif character == "," and depth == 0 and not quoted:
            arguments.append("")
            continue
        arguments[-1] += character
    return [argument.strip() for argument in arguments]


def wrap(line):
    """`line` as it is if it fits in 100 columns, or else with its call's arguments on the lines
    after it, indented four more, so the test programs keep the repository's line length."""
    if len(line) <= 100:
        return line
    head, arguments = line.split("(", 1)
    indent = " " * (len(line) - len(line.lstrip()))
    body = textwrap.fill(
        arguments[:-1], 100, initial_indent=indent + "    ", subsequent_indent=indent + "    "
    )
    return f"{head}(\n{body}\n{indent})"


def ld_body(fields):
    """The Baryon `LdBody` of the `eraLDBODY` fields a test sets one by one, as lines of a list
    in a test function."""
    rows = [", ".join(fields[f"pv[{i}][{j}]"] for j in range(3)) for i in range(2)]
    return (
        f"        LdBody(\n            {fields['bm']},\n            {fields['dl']},\n"
        f"            PV(\n                ({rows[0]}),\n                ({rows[1]}),\n"
        "            ),\n        ),"
    )


def convert(source, name, spec):
    """The Baryon function for ERFA's test `t_<name>` and the count of checks it makes."""
    pattern = rf"static void t_{name}\(int \*status\)\n.*?\n\{{(.*?)\n ?\}}\n"
    body = re.search(pattern, source, re.DOTALL).group(1)
    body = re.sub(r"/\*.*?\*/", "", body, flags=re.DOTALL)
    lines = [f"def t_{name}() -> Raises[None, ErfaError]:"]
    lines += ["    " + line for line in spec.get("decl", [])]
    count = 0
    bodies = {}
    for statement in (re.sub(r"\s+", " ", s).strip() for s in body.split(";")):
        if not statement or re.match(r"^(double|int|char|const|eraASTROM|eraLDBODY)\b", statement):
            continue
        field = re.fullmatch(r"b\[(\d)\]\.(bm|dl|pv\[\d\]\[\d\]) = (.*)", statement)
        if field:
            # A field of ERFA's array of `eraLDBODY`, gathered into a list of `LdBody` below.
            bodies.setdefault(int(field.group(1)), {})[field.group(2)] = field.group(3)
            continue
        if bodies and (statement.startswith("era") or " = era" in statement):
            lines += ["    b = ["] + [ld_body(f) for f in bodies.values()] + ["    ]"]
            bodies = {}
        if statement.startswith(("vvd(", "viv(")):
            arguments = split_arguments(statement[4:-1])
            if arguments[0] in spec.get("unreturned", []):
                continue
            if re.fullmatch(r"'.'", arguments[1]):
                # A sign character, which `pyerfa` returns as text.
                sign = arguments[0].removeprefix("(int)")
                function = arguments[-3]
                lines.append(f'    vvs({sign}, "{arguments[1][1]}", {function}, {arguments[-2]})')
                count += 1
                continue
            function = arguments[-3].strip('"')
            result = arguments[-2].strip('"')
            values = ", ".join(baryon_index(a) for a in arguments[:-3])
            # A check of a routine's value, such as `vvd(eraFane03(0.80), ...)`.
            values = re.sub(r"\bera([A-Z]\w*)\(", lambda m: m.group(1).lower() + "(", values)
            lines.append(f'    {statement[:3]}({values}, "{function}", "{result}")')
            count += 1
        elif statement.startswith("era") or " = era" in statement:
            if statement not in spec["calls"]:
                sys.exit(f"no Baryon form for `{statement}` in t_{name}")
            lines += [wrap("    " + line) for line in spec["calls"][statement].split("\n")]
        else:
            lines.append("    " + baryon_index(statement))
    return "\n".join(lines), count


def main():
    """Writes one program per group, each ending in a `main` that runs every test and prints
    `done`."""
    with open(sys.argv[1]) as test_file:
        source = test_file.read()
    here = os.path.dirname(os.path.abspath(__file__))
    for group, spec in GROUPS.items():
        functions = []
        total = 0
        for name, test in spec["tests"].items():
            function, count = convert(source, name, test)
            functions.append(function)
            total += count
        names = ", ".join(f"`{name}`" for name in spec["tests"])
        title = "\n".join(
            textwrap.wrap(f"ERFA's tests of {names} (roadmap 3.31.2), for `erfa`.", 96)
        )
        body = "\n".join(functions)
        used = [
            name
            for name in ("ErfaError", "Mat3", "PV", "Vec3")
            if name in body or name == "ErfaError"
        ]
        imports = textwrap.wrap(", ".join(used + spec["imports"]), 85, break_on_hyphens=False)
        imports = "\n".join("from erfa import " + line.rstrip(",") for line in imports)
        text = HEADER.format(title=title, imports=imports)
        if "vvs(" in "\n".join(functions):
            text = text.replace("from check import viv, vvd", "from check import viv, vvd, vvs")
        if "helpers" in spec:
            text = text.replace("from erfa import", "from math import isnan\nfrom erfa import")
            text += spec["helpers"]
        text += "\n\n" + "\n\n\n".join(functions) + "\n\n\ndef main() -> Raises[None, ErfaError]:\n"
        text += "".join(f"    t_{name}()\n" for name in spec["tests"])
        text += '    print("done")\n'
        with open(os.path.join(here, f"{group}.byn"), "w") as output:
            output.write(text)
        print(f"{group}.byn: {total} checks")


main()
