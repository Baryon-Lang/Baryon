"""Writes `main.byn` and `expected.txt`, the program and output of the build test
`angle_text_matches_astropy` in `../../build/angles.rs`: what `Angle(text, unit)` reads, and
what it refuses with which message.

Run it in this directory with AstroPy 8.0.3: `python3 generate.py`.

The texts are written by hand, one or more for each rule of AstroPy's grammar, and drawn at
random with a fixed seed from its tokens. A text AstroPy reads in a unit a Baryon `Angle` is not
held in, arcminutes or smaller, is given a unit to read it in.
"""

import random
import warnings

from astropy.coordinates import Angle
from astropy.units import UnitsError

warnings.simplefilter("ignore")
random.seed(1805)
TEXTS = [
    ("10_20", "deg"), ("10d20h30s", ""), ("", "deg"), ("  ", "deg"), ("-", "deg"),
    ("--1", "deg"), ("1e3", "deg"), ("1.5e3", "deg"), ("1.5e−3", "deg"), ("−10", "deg"),
    ("10 20 30 40", "deg"), ("1:2 3", "deg"), ("1h2 3", ""), ("1h2m3", ""), ("+1.5h2m", ""),
    ("1d2s", ""), ("1d2'3\"", ""), ("1d2'3\"\"", ""), ("5 hours", ""), ("5 degrees", ""),
    ("5de", "deg"), ("10\t20", "deg"), ("nan", "deg"), ("inf", "rad"), ("10 rad", "deg"),
    ("10 radian", "deg"), ("10m", "deg"), ("10s", "hourangle"), ("5 arcmin", "rad"),
    ("5 arcsec", "deg"), ("5 mas", "deg"), ("5 µas", "deg"), ("5 uas", "rad"), ("10dS", ""),
    ("10dW ", ""), ("1h1m1sE", ""), ("1h1m1sN", ""), ("-10dW", ""), ("-25h10m", ""), ("25h", ""),
    ("24h0m", ""), ("1h70m", ""), ("1h70.50m", ""), ("1d1m61s", ""), ("-0d30m", ""),
    ("-0.0", "deg"), ("1 2 3", ""), ("1:2:3h", "deg"), ("1.0e400", "deg"),
]
TOKENS = [
    "1", "07", "60", "59.9", "1.5", "2.", ".5", "-", " ", ":", "h", "d", "°", "m", "'", "s",
    '"', "E", "S", "rad", "mas", "_",
]
while len(TEXTS) < 200:
    row = random.choice(["0h1m2s", "0d1'2\"", "0 1 2", "0:1:2", "0d1", "0h", "0d1m", "0"])
    text = "".join(random.choice(TOKENS[:7]) if c in "012" else c for c in row)
    if random.random() < 0.4:
        at = random.randrange(len(text) + 1)
        text = text[:at] + random.choice(TOKENS) + text[at:]
    TEXTS.append((text, random.choice(["deg", "hourangle", "rad"])))
# Numbers past the 15 digits that one division reads exactly, and every way to write a unit.
TEXTS += [
    ("12.3456789012345", "deg"), ("12.34567890123456789", "deg"), ("0.1234567890123456", "rad"),
    ("9007199254740993", "deg"), ("0.00000000000000000000000123456", "deg"),
    ("1.7976931348623157", "deg"), ("000000000000000000012.5", "deg"), ("1.25e-22", "deg"),
    ("1.25e+23", "rad"), ("4.35E2", "deg"), ("1 2 59.99999999999999999", "deg"),
    ("12h34m56.123456789s", ""), ("+41d16m09.00000000000001s", ""), ("12ʰ34ᵐ56.7ˢ", ""),
    ("12°34′56.7″", ""), ("5hr", ""), ("5hour", ""), ("5h", ""), ("5deg", ""), ("5degree", ""),
    ("5rad", ""), ("5radian", ""), ("1.5min", "deg"), ("30 sec", "deg"), ("5'", "deg"),
    ('5"', "deg"), ("12h 34m 56s", ""), ("12 h", ""), ("12d34", ""), ("12:34", "hourangle"),
    ("−12:34:56", "deg"), ("12h34m56s日", ""), ("日", "deg"), ("1..2", "deg"), ("1 -2 3", "deg"),
    ("1:60:00", "deg"), ("1:59:60", "deg"), ("1:61:00", "deg"), ("5 parsec", "deg"),
]

expected = []
for text, unit in TEXTS:
    try:
        angle = Angle(text, unit or None)
        expected.append(f"{float(angle.value)!r} {angle.unit}")
    except (UnitsError, ValueError) as error:
        expected.append(str(error))


def literal(text):
    """`text` as a Baryon literal."""
    escaped = text.replace("\\", "\\\\").replace('"', '\\"').replace("\t", "\\t")
    return f'"{escaped}"'


program = [
    '"""Written by generate.py: angle texts compared with AstroPy 8.0.3."""',
    "",
    "from astrobaryon.coordinates import Angle",
    "",
    "",
    "def main():",
    "    rows = [",
    *(f"        ({literal(text)}, {literal(unit)})," for text, unit in TEXTS),
    "    ]",
    "    for text, unit in rows:",
    "        try:",
    "            angle = Angle(text, unit)",
    '            print(f"{angle.value} {angle.unit}")',
    "        except ValueError as error:",
    "            print(error.message)",
]
with open("main.byn", "w", encoding="utf-8") as file:
    file.write("\n".join(program) + "\n")
with open("expected.txt", "w", encoding="utf-8") as file:
    file.write("\n".join(expected) + "\n")
