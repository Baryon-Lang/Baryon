"""Records values.txt: correctly rounded values of the mathematical functions, from MPFR.

Usage: `python3 record.py > values.txt`, with gmpy2 installed. README.md describes the result.
"""

import math
import random
import struct

import gmpy2
from gmpy2 import mpfr

DOUBLE = gmpy2.ieee(64)
"""MPFR rounding every result to an `f64`, the subnormal ones and the infinities included."""

SINGLE = gmpy2.ieee(32)
"""The same for an `f32`."""

EXACT = gmpy2.context(precision=240, emax=100_000, emin=-100_000)
"""Enough digits to tell how close a value lies to the middle between two floats."""

HARD = 40
"""How many of the drawn arguments nearest a middle are kept for each function."""

DRAWN = 20_000
"""How many arguments are drawn for each function."""

SPECIAL = [0.0, 1.0, 0.5, 2.0, 3.0, 5e-324, 2.2250738585072014e-308, 1.7976931348623157e308]
SPECIAL += [1 - 2.0**-53, 1 + 2.0**-52, 2.0**-26, 2.0**-27, 2.0**-54, math.inf]
SPECIAL += [-value for value in SPECIAL] + [math.nan]


def around(low, high):
    """A function that draws a float from `low` to `high`, half of them with a random exponent."""

    def draw():
        value = random.uniform(low, high)
        if random.random() < 0.5:
            return value
        return max(low, min(high, value * 2.0 ** -random.randint(0, 25)))

    return draw


def positive():
    """A float above zero: ordinary, close to 1.0, or of any exponent."""
    choice = random.random()
    if choice < 0.5:
        return random.uniform(0.01, 100.0)
    if choice < 0.75:
        return 1.0 + random.uniform(-1.0, 1.0) * 2.0 ** -random.randint(1, 30)
    return random.uniform(0.5, 1.0) * 2.0 ** random.randint(-1073, 1023)


def angle():
    """An angle: ordinary, tiny, huge, or close to a multiple of pi/2."""
    choice = random.random()
    if choice < 0.5:
        return random.uniform(-10.0, 10.0)
    if choice < 0.65:
        return random.uniform(-1.0, 1.0) * 2.0 ** -random.randint(0, 27)
    if choice < 0.8:
        return random.uniform(-1.0, 1.0) * 2.0 ** random.randint(15, 1023)
    return random.randint(-100_000, 100_000) * (math.pi / 2)


ONE_ARGUMENT = {
    "sin": (gmpy2.sin, angle, []),
    "cos": (gmpy2.cos, angle, []),
    "tan": (gmpy2.tan, angle, []),
    "asin": (gmpy2.asin, around(-1.0, 1.0), []),
    "acos": (gmpy2.acos, around(-1.0, 1.0), []),
    "atan": (gmpy2.atan, around(-200.0, 200.0), [2.0**53, 2.0**54]),
    "exp": (gmpy2.exp, around(-745.2, 709.8), [709.782712893384, -745.1332191019412, -708.5, 2.0**-53]),
    "log": (gmpy2.log, positive, []),
    "log2": (gmpy2.log2, positive, [2.0**power for power in (-1074, -1022, -5, 10, 1023)]),
    "log10": (gmpy2.log10, positive, [10.0**power for power in range(1, 23)]),
    "sinh": (gmpy2.sinh, around(-710.5, 710.5), [710.4758600739439, 710.475860073944]),
    "cosh": (gmpy2.cosh, around(-710.5, 710.5), [710.4758600739439, 710.475860073944]),
    "tanh": (gmpy2.tanh, around(-20.0, 20.0), [19.061547465398494, 19.0615474653985]),
    "cbrt": (gmpy2.cbrt, around(-1000.0, 1000.0), [float(n**3) for n in range(-6, 7)]),
}
"""Each function of one number: MPFR's, how to draw an argument, and arguments of its own."""


def power_arguments():
    """A base and an exponent whose power is a finite float, an exact or a halfway one at times."""
    choice = random.random()
    if choice < 0.5:
        return random.uniform(0.1, 10.0), random.uniform(-20.0, 20.0)
    if choice < 0.6:
        return float(random.randint(2, 2**27)), random.choice([2.0, 0.5, 1.5, -1.0])
    if choice < 0.7:
        return float(random.randint(2, 40)), float(random.randint(2, 36))
    if choice < 0.8:
        return (random.randint(1, 2**13) / 2.0**5) ** 4, random.choice([0.25, 0.75, 1.25])
    base = positive()
    exponent = 1070.0 / max(abs(math.log2(base)), 2.0**-40)
    return base, random.uniform(-1.0, 1.0) * min(exponent, 2.0**50)


def point():
    """The coordinates `(y, x)` of a point: ordinary, on a table's step, or of any size."""
    choice = random.random()
    if choice < 0.6:
        return random.uniform(-10.0, 10.0), random.uniform(-10.0, 10.0)
    if choice < 0.8:
        x = random.uniform(-10.0, 10.0)
        return x * random.randint(1, 64) / 64, x
    size = random.randint(-1050, 1000)
    y = random.uniform(-1.0, 1.0) * 2.0 ** (size + random.randint(-70, 23))
    return y, random.uniform(-1.0, 1.0) * 2.0**size


def subnormal_ratios():
    """Points whose angle is a hair below the middle between two subnormal floats."""
    for _ in range(10):
        yield (2 * random.randint(1, 2**20) + 1) * 2.0**-1070, 2.0**5


def middles(digits):
    """Sides `(x, y)` whose hypotenuse lies in the middle between two floats of `digits` bits, by
    Euclid's formula for whole right triangles, and beside each a `y` one float further on."""
    low, high = 2**digits, math.isqrt(2 ** (2 * digits + 1))
    kept = 0
    while kept < HARD:
        a = random.randint(1, math.isqrt(high))
        b = random.choice([1, 2, random.randint(1, a)])
        x, y, hypotenuse = a * a - b * b, 2 * a * b, a * a + b * b
        if (a + b) % 2 == 1 and max(x, y) < low < hypotenuse:
            kept += 1
            yield float(x), float(y)
            yield float(x), y * (1 + 2.0 ** (1 - digits))


TWO_ARGUMENTS = {
    "atan2": (gmpy2.atan2, point, subnormal_ratios),
    "pow": (lambda x, y: x**y, power_arguments, lambda: []),
    "hypot": (gmpy2.hypot, point, lambda: middles(53)),
}
"""Each function of two numbers, as in `ONE_ARGUMENT`."""

HALFWAY = {
    "sin": "46199998 73243f06 c6199998 f3243f06",
    "cos": "59443c0a 5f18b878 6115cb11 7a4b1a27 d9443c0a df18b878 e115cb11 fa4b1a27",
    "tan": "5ffd33a4 dffd33a4",
    "asin": "3f083a1a bf083a1a",
    "acos": "328885a3 39826222",
    "atan": "3d8d6b23 bd8d6b23",
    "exp": "",
    "log": "1f116ab8 3c413d3a 41178feb 4c5d65a5 4d604ebe 65d890d3 66a8c860 6f31a8ec",
    "log2": "",
    "log10": "0efeee7a 45bdedc8 610567e4 62a6c1dd",
    "sinh": "3a1285ff ba1285ff",
    "cosh": "3a6f7750 ba6f7750",
    "tanh": "",
    "cbrt": "",
}
"""Every `f32`, as its bits, for which the nearest `f64` lies halfway between two `f32`s."""


def bits(value):
    """The bits of the `f64` nearest `value`, in hexadecimal; every NaN has the same."""
    return "7ff8000000000000" if value != value else struct.pack(">d", value).hex()


def single_bits(value):
    """The bits of the `f32` nearest `value`, in hexadecimal; every NaN has the same."""
    return "7fc00000" if value != value else struct.pack(">f", value).hex()


def distance_from_middle(function, arguments):
    """How far the exact value lies from the nearest middle between two floats, in units of the
    last place: from 0.0 to 0.5."""
    gmpy2.set_context(EXACT)
    value = abs(function(*map(mpfr, arguments)))
    if not gmpy2.is_finite(value) or not 2.0**-1000 < value < 2.0**1000:
        return 0.5
    scaled = value * mpfr(2) ** (52 - gmpy2.frexp(value)[0] + 1)
    return float(abs(scaled - gmpy2.floor(scaled) - 0.5))


def record(name, function, cases):
    """Prints a line for each of the argument tuples `cases` of the function."""
    gmpy2.set_context(DOUBLE)
    for arguments in cases:
        value = float(function(*map(mpfr, arguments)))
        print(name, *map(bits, arguments), bits(value))


def record_single(name, function, cases):
    """Prints a line for each of the argument tuples `cases`, all `f32`s, of the function."""
    gmpy2.set_context(SINGLE)
    for arguments in cases:
        value = float(function(*map(mpfr, arguments)))
        print(name + "_f32", *map(single_bits, arguments), single_bits(value))


def to_single(arguments):
    """The arguments rounded to `f32`s, those too large to be one left out."""
    try:
        return tuple(struct.unpack(">f", struct.pack(">f", value))[0] for value in arguments)
    except OverflowError:
        return None


def singles(cases):
    """The argument tuples `cases` rounded to `f32`s."""
    return [rounded for rounded in map(to_single, cases) if rounded is not None]


def main():
    """Prints the whole file."""
    random.seed(11325)
    for name, (function, draw, own) in ONE_ARGUMENT.items():
        drawn = [(draw(),) for _ in range(DRAWN)]
        hard = sorted(drawn, key=lambda case: distance_from_middle(function, case))[:HARD]
        special = [(value,) for value in SPECIAL + own]
        record(name, function, special + hard + drawn[:HARD])
        halfway = [struct.unpack(">f", bytes.fromhex(x)) for x in HALFWAY[name].split()]
        record_single(name, function, singles(special + drawn[:HARD]) + halfway)
    pairs = [(x, y) for x in SPECIAL for y in SPECIAL]
    for name, (function, draw, own) in TWO_ARGUMENTS.items():
        drawn = [draw() for _ in range(DRAWN)]
        hard = sorted(drawn, key=lambda case: distance_from_middle(function, case))[:HARD]
        record(name, function, pairs + list(own()) + hard + drawn[:HARD])
        record_single(name, function, singles(drawn[: 2 * HARD]))
    record_single("hypot", gmpy2.hypot, singles(middles(24)))


if __name__ == "__main__":
    main()
