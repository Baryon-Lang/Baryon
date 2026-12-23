"""Records what Python's `re` gives for random patterns and texts used in every way it has, for the
tests of Baryon's module.

    python3.13 record_uses.py > uses.txt

Each line is a pattern, its flags, a text, a replacement, a count, whether `split` gives no `None`,
and the results, with tabs between them and `␤` for a newline. The patterns come from `record.py`.
Written with Python 3.13.18.
"""

import re
import warnings

from record import FLAGS, chance, pattern

COUNT = 1200
WRITTEN = [
    (r"(?P<word>[a-z]+)|(?P<number>\d+)", "ab 12 c", r"[\g<word>\g<number>]"),
    (r"\b|x", "ab xc", "-"),
    (r"a*", "baac", "-"),
    (r"(?=(a))|(b)", "ab", r"\1\2"),
    ("(a", "a", ""),
]


def replacement(groups):
    """A random text for `sub` that names groups up to `groups`."""
    parts = ["x", "-", "\\\\", r"\g<0>", r"\.", r"\101", r"\0"]
    for group in range(1, groups + 1):
        parts += [f"\\{group}", f"\\g<{group}>"]
    return "".join(chance.choice(parts) for _ in range(chance.randint(1, 4)))


def described(found):
    """What `uses.byn` prints for a match."""
    texts = "|".join(found.groups("~"))
    return f"{found.span()} {found.lastindex or -1} {found.lastgroup or '-'} {texts}"


def results(prepared, text, put, count):
    """What Python gives in each way, and whether `split` gives no `None`."""
    found = [described(match) for match in prepared.finditer(text)]
    looks = [prepared.search(text, 1, 4), prepared.match(text, 2), prepared.fullmatch(text, 1)]
    for match in looks:
        found.append("no" if match is None else f"{match.span()}")
    if prepared.groups < 2:
        found.append(";".join(prepared.findall(text)))
    changed, number = prepared.subn(lambda match: f"<{match.start()}>", text, count=count)
    found.append(f"{number} {changed}")
    pieces = prepared.split(text, maxsplit=count)
    splits = None not in pieces
    if splits:
        found.append(";".join(pieces))
    found.append(prepared.sub(put, text, count=count))
    return splits, " ## ".join(found)


def main():
    """Prints the cases."""
    warnings.simplefilter("ignore")
    cases = [(text, 0, subject, put, 0) for text, subject, put in WRITTEN]
    while len(cases) < COUNT:
        text = pattern(chance.randint(1, 4), [0])
        if chance.random() < 0.3:
            text = text.replace("(a", "(?P<name>a", 1)
        flags = 0
        for flag in FLAGS:
            if chance.random() < 0.12:
                flags |= flag.value
        letters = "aaabbbccc  1\n" + ("éÉßſKkSsİiǅµΣςσ٣" if chance.random() < 0.3 else "")
        subject = "".join(chance.choice(letters) for _ in range(chance.randint(0, 14)))
        try:
            groups = re.compile(text, flags).groups
        except re.PatternError:
            groups = 0
        cases.append((text, flags, subject, replacement(groups), chance.choice([0, 0, 1, 2])))
    for text, flags, subject, put, count in cases:
        try:
            splits, found = results(re.compile(text, flags), subject, put, count)
        except re.PatternError as error:
            splits, found = False, f"error: {error}"
        fields = [text, str(flags), subject, put, str(count), str(int(splits)), found]
        print("\t".join(fields).replace("\n", "␤"))


if __name__ == "__main__":
    main()
