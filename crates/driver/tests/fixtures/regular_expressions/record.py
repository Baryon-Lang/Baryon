"""Records what Python's `re` does with random patterns and texts, for the tests of Baryon's.

    python3.13 record.py > cases.txt

Each line is a pattern, its flags, a text, the function, and the result, with tabs between them and
`␤` for a newline. The patterns use all of the syntax for text but `\\N{...}`; about one in ten is
damaged so that it breaks a rule. Written with Python 3.13.18.
"""

import random
import re
import warnings

COUNT = 2500
ATOMS = [
    "a", "b", "c", "ab", ".", "[ab]", "[^a]", "[a-c]", r"\w", r"\d", r"\s", r"\b", r"\B", "^", "$",
    r"\A", r"\Z", "", "1", " ", "\n", "é", "É", "ß", "ſ", "K", "k", "S", "s", r"[^\W\d]", "[a-k]",
    "[S-Z]", "İ", "i", "ǅ", "µ", r"[\d-]", "[]a]", "[^]b]", r"\.", "-", r"[\w-]", r"\x61", r"\n",
    r"\101", "[é-ü]", "Σ", "ς", "(?i:a)", "(?-i:B)", "(?s:.)", "(?m:^)", r"(?a:\w)", r"\S", r"\W",
    r"\D",
]
DAMAGE = "()[]{}*+?|\\^$.-ab1,<>=!:#PimsxauL)&0é \n"
REPEATS = ["*", "+", "?", "{2}", "{1,2}", "{0,3}", "{2,}", "{,2}"]
AROUND = ["(?=", "(?!", "(?<=", "(?<!", "(?>"]
# One pattern for each message of Python's parser, and the forms the random ones never take.
WRITTEN = [
    r"(?P<year>\d{4})-(?P<month>\d\d)", "(?P<a>a)(?P=a)", "(?P<a>a)(?(a)b|c)", "(?im)^A$",
    "(?x) a b # c", "(?#a comment)a", r"(?a)\w", r"(?u:\w)", r"\u00e9", r"\U0001f600", r"\x4",
    r"\u12", r"\U00110000", r"\q", r"[\q]", r"\777", r"[\777]", r"\8", r"[\8]", r"\0", r"[\0-\7]",
    r"(a)(b)\2", r"(a\1)", "(?P<a>a(?P=a))", "(?P=b)", "(?P=1)", "(?P<1a>a)", "(?P<a b>a)",
    "(?P<>a)", "(?P<a", "(?P<a>a)(?P<a>b)", "(?P", "(?Px)", "(?", "(?<", "(?<a)", "(?z)", "(?(0)a)",
    "(?(1)a)", "(?(b)a)", "(?(1a)a)", "(a)(?(1)b|c|d)", "(?(1)a", "(?#a", "a(?i)b", "(?-i)", "(?i-",
    "(?i-)", "(?i-i:a)", "(?i-1:a)", "(?i1)", "(?iz)", "(?iz:a)", "(?au:a)", "(?-a:b)", "(?i",
    "(?i-s", "[", "[a", "[a-", "[]", "[^]", "[b-a]", r"[\d-a]", r"[a-\d]", "[a-]", "[-a]",
    r"[a\]b]", "a{2,1}", "a{", "a{}", "a{,}", "a{1", "a{1,2", "a{x}", "a**", "a+*", "*", "(*a)",
    "^*", r"\b+", "(?:^)*a", "a|*", ")", "(", "(?:a", "a)", "(?<=a+)b", "(?<=ab|c)d", r"(?<=(a))\1",
    r"(?<=(a)\1)b", r"(a)(?<=\1)b", "a\\", "\n\n(", "x\n*y\n**", "(?!)", "a(?!)|b",
    "(a|ab)(c|bcd)(d*)", "(?:a+){2}+", "(a?)*?b", "((a)|b)*", r"(?=(a+))a*b\1",
    r"([a-z]+)\s*([+-]?\d+(?:\.\d*)?)(?:e([+-]?\d+))?",
]
# Patterns whose matches all start with some plain text, which the matcher looks for first.
PLAIN = [
    "ab", "aab", "abab", "é1", "^ab", r"\Aab", r"\bab", r"\Bab", "(?m:^)ab", "(?=ab)a", "(?=b)ab",
    "(?!abc)ab", "(?<=a)ab", "(?<!a)ab", "a(?=b)", "a(?!b)", "(?:)ab", "()ab", "(ab)", "(a)b",
    "a()b", "(?>ab)c", "ab$", r"ab\Z", r"ab\b", "ab+", "ab+?", "a+b", "a{2}b", "a{2,}b", "a?ab",
    "a*ab", "(?:ab)+", "(?:ab)*", "(?:ab)?c", "ab|b", "a(?:b|c)", "ab[^b]", r"ab\d", "ab.c",
    r"(ab)\1", "a(?i:B)", "(?i:a)b", "(?i)ab", "(?s)ab.",
]
PLAIN_TEXTS = ["", "a", "ab", "b", "aaabab", "cab\nabc ab1", "aé1Abab", "ABaBab\n"]
WRITTEN_TEXTS = ["", "a", "2026-12-23", "aabab", "abcd é😀\n", "A\nb", "alpha  -12.5e3", "b1\0q{}"]
FLAGS = [re.IGNORECASE, re.MULTILINE, re.DOTALL, re.VERBOSE, re.ASCII]
chance = random.Random(326)


def pattern(depth, groups):
    """A random pattern, `depth` parts deep at most; `groups` holds how many groups there are."""
    kind = chance.random()
    if depth <= 0 or kind < 0.35:
        return chance.choice(ATOMS[:12] if chance.random() < 0.6 else ATOMS)
    first = pattern(depth - 1, groups)
    if kind < 0.5:
        return first + pattern(depth - 1, groups)
    if kind < 0.6:
        return f"(?:{first}|{pattern(depth - 1, groups)})"
    if kind < 0.7:
        groups[0] += 1
        return f"({first})"
    if kind < 0.86:
        repeat = chance.choice(REPEATS) + chance.choice(["", "", "?", "+"])
        return f"(?:{first}){repeat}" if chance.random() < 0.7 else first + repeat
    if kind < 0.92:
        return chance.choice(AROUND) + first + ")"
    if kind < 0.96 and groups[0]:
        return f"{first}\\{chance.randint(1, groups[0])}"
    if kind < 0.98 and groups[0]:
        other = f"|{pattern(depth - 1, groups)}" if chance.random() < 0.6 else ""
        return f"(?({chance.randint(1, groups[0])}){first}{other})"
    return f"{first}|{pattern(depth - 1, groups)}"


def damaged(text):
    """`text` with a character or two put in or replaced."""
    for _ in range(chance.randint(1, 2)):
        place = chance.randint(0, len(text))
        text = text[:place] + chance.choice(DAMAGE) + text[place + chance.randint(0, 1):]
    return text


def result(text, flags, subject, mode):
    """What Python gives, as `engine.byn` prints it."""
    try:
        found = getattr(re.compile(text, flags), mode)(subject)
    except re.PatternError as error:
        return f"error: {error}"
    return "no" if found is None else " ".join(f"{a},{b}" for a, b in found.regs)


def main():
    """Prints the cases."""
    warnings.simplefilter("ignore")
    cases = [(text, 0, subject, "search") for text in WRITTEN for subject in WRITTEN_TEXTS]
    for _ in range(COUNT):
        text = pattern(chance.randint(1, 5), [0])
        if chance.random() < 0.12:
            text = damaged(text)
        flags = 0
        for flag in FLAGS:
            if chance.random() < 0.15:
                flags |= flag.value
        letters = "aaabbbccc  1\n" + ("éÉßſKkSsİiǅµΣςσ٣" if chance.random() < 0.3 else "")
        subject = "".join(chance.choice(letters) for _ in range(chance.randint(0, 12)))
        mode = chance.choice(["search", "match", "fullmatch"])
        cases.append((text, flags, subject, mode))
    cases += [(text, 0, subject, "search") for text in PLAIN for subject in PLAIN_TEXTS]
    for text, flags, subject, mode in cases:
        fields = [text, str(flags), subject, mode, result(text, flags, subject, mode)]
        print("\t".join(fields).replace("\n", "␤"))


if __name__ == "__main__":
    main()
