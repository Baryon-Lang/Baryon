"""Writes `crates/driver/library/re_letters.byn`, the character tables of Baryon's `re`.

    python3.13 letters.py > re_letters.byn

The tables are read from Python itself, so they hold the version of Unicode it carries: 15.1.0 for
Python 3.13.18.
"""

import _sre
from re import _casefix

CHARACTERS = range(0x110000)


def ranges(holds):
    """The first and last character of each range of characters for which `holds` is true."""
    ends = []
    for code in CHARACTERS:
        if not holds(chr(code)):
            continue
        if ends and ends[-1] == code - 1:
            ends[-1] = code
        else:
            ends += [code, code]
    return ends


def lowercase_runs():
    """The characters with a lower case, as runs: first, last, step, and what to add to each."""
    runs = []
    for code in CHARACTERS:
        change = _sre.unicode_tolower(code) - code
        if change == 0:
            continue
        if runs and runs[-1][3] == change:
            first, last, step, _ = runs[-1]
            if code - last == step or (first == last and code - last == 2):
                runs[-1] = [first, code, code - last, change]
                continue
        runs.append([code, code, 1, change])
    for first, last, step, change in runs:
        codes = range(first, last + 1, step)
        assert all(_sre.unicode_tolower(code) == code + change for code in codes)
        assert all(_sre.unicode_tolower(code + change) == code + change for code in codes)
    return [number for run in runs for number in run]


def lowercase_families():
    """The lowercase letters that share an upper case, four places for each family."""
    families = sorted({tuple(sorted((k, *v))) for k, v in _casefix._EXTRA_CASES.items()})
    assert all(len(family) <= 4 for family in families)
    return [number for family in families for number in (*family, 0, 0)[:4]]


def table(numbers):
    """`numbers` as the lines of a list."""
    lines = []
    line = "       "
    for number in numbers:
        if len(f"{line} {number},") > 99:
            lines.append(line)
            line = "       "
        line += f" {number},"
    return "\n".join([*lines, line])


print(f'''"""Internal file of `re` (roadmap 3.26): which characters are letters and digits, and how letters
of any script pair up when case is ignored. A program cannot import this file.

The tables come from the Unicode Character Database 15.1.0 through Python 3.13's `str.isalnum`,
`str.isdecimal` and `_sre.unicode_tolower`, so a pattern classes each character as Python does.
Python gives each character with a one-character lower case that one, and `re` holds the few
lowercase letters apart that share an upper case, such as `s` and the long `s`.
"""


def _holds(table: list[int], code: int) -> bool:
    """Whether `code` is in one of the ranges of `table`: first and last character of each, in
    order. Takes about ten steps for the longest table."""
    low = 0
    high = len(table) // 2
    while low < high:
        middle = (low + high) // 2
        if code > table[2 * middle + 1]:
            low = middle + 1
        else:
            high = middle
    return 2 * low < len(table) and code >= table[2 * low]


def lowered(code: int) -> int:
    """The lower case of the character `code`, or `code` itself when it has none of one
    character."""
    # Each run is its first and last character, the step between its characters, and what is
    # added to each.
    runs = [
{table(lowercase_runs())}
    ]
    low = 0
    high = len(runs) // 4
    while low < high:
        middle = (low + high) // 2
        if code > runs[4 * middle + 1]:
            low = middle + 1
        else:
            high = middle
    at = 4 * low
    if at == len(runs) or code < runs[at] or (code - runs[at]) % runs[at + 2] != 0:
        return code
    return code + runs[at + 3]


def lowercase_family(code: int) -> list[int]:
    """The lowercase letters that count as `code` when case is ignored, `code` itself among
    them: those that share an upper case."""
    # Four places for each family, 0 where it has fewer letters.
    families = [
{table(lowercase_families())}
    ]
    for i in range(len(families)):
        if families[i] == code:
            start = i - i % 4
            return [families[k] for k in range(start, start + 4) if families[k] != 0]
    return [code]


def is_decimal(code: int) -> bool:
    """Whether `code` is a decimal digit of any script, `\\\\d`."""
    # First and last character of each range.
    table = [
{table(ranges(str.isdecimal))}
    ]
    return _holds(table, code)


def is_word(code: int) -> bool:
    """Whether `code` is a letter or digit of any script or `_`, `\\\\w`."""
    # First and last character of each range.
    table = [
{table(ranges(lambda c: c.isalnum() or c == "_"))}
    ]
    return _holds(table, code)''')
