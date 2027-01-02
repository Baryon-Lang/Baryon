"""What `main.byn` prints, from AstroPy 8.0.3: `python astropy_lines.py > expected.txt`.

Each line here is the line of the same place in `main.byn`, written the same way.
"""

from math import nan

from astropy import units as u


class Holder:
    """A value of any type."""

    def __init__(self, value):
        self.value = value


def perhaps(number):
    """A length, or nothing for a negative number."""
    return number * u.m if number >= 0.0 else None


def far(number):
    """A length in kilometres, or nothing for a negative number."""
    return number * u.km if number >= 0.0 else None


def lists():
    """Two lists are equal when their lengths are and every pair of quantities is."""
    metres = [1.0 * u.m, 2000.0 * u.m]
    print(metres == [1.0 * u.m, 2000.0 * u.m], metres != [1.0 * u.m, 2000.0 * u.m])
    print(metres == [1.0 * u.km, 2000.0 * u.km], metres != [1.0 * u.km, 2000.0 * u.km])
    print(metres == [100.0 * u.cm, 200000.0 * u.cm], [0.001 * u.km, 2.0 * u.km] == metres)
    print(metres == [1.0 * u.s, 2000.0 * u.s], metres != [1.0 * u.s, 2000.0 * u.s])
    print(metres == [1.0, 2000.0], [1.0, 2000.0] == metres, metres == [1, 2000])
    print(metres == [1.0 * u.m], metres == [100.0 * u.cm], metres[2:] == [1.0 * u.km][1:])
    print([nan * u.m] == [nan * u.km], [nan * u.m] != [nan * u.m], [nan * u.m] == [nan])
    tables = [metres.copy(), metres.copy()]
    print(tables == [[1.0 * u.km], [1.0 * u.km]], [metres.copy()] == [[100.0 * u.cm, 2e5 * u.cm]])
    print([1.0 * u.km] == [1000.0 * u.m] == [100000.0 * u.cm])
    print([180.0 * u.deg] == [3.141592653589793 * u.rad])
    print(Holder([1.0 * u.m]).value == [1.0 * u.km], Holder([1.0 * u.km]).value == [1000.0 * u.m])


def found():
    """`in`, `index`, `count` and `remove` convert what they look for."""
    metres = [1.0 * u.m, 2000.0 * u.m, 1.0 * u.m]
    print(1.0 in metres, 1.0 not in metres, 2000 in metres, 1.0 in [1.0 * u.m])
    print(metres.index(2.0 * u.km), metres.index(100.0 * u.cm, 1), metres.count(100.0 * u.cm))
    print(metres.count(1.0), metres.count(1.0 * u.s), metres.count(1.0 * u.km))
    metres.remove(2.0 * u.km)
    print(len(metres), metres == [1.0 * u.m, 1.0 * u.m])
    print((100.0 * u.cm, 1) in [(1.0 * u.m, 1)], (1.0, 1) in [(1.0 * u.m, 1)])
    print(1.0 in (1.0 * u.m, 2.0), 2.0 in (1.0 * u.m, 2.0), 1.0 in (1.0 * u.m, 1.0 * u.s))


def tuples():
    """Tuples compare item by item, and their order is that of the first pair that differs."""
    pair = (1.0 * u.m, 2)
    print(pair == (1.0 * u.m, 2), pair == (1.0 * u.km, 2), pair == (100.0 * u.cm, 2))
    print(pair == (1.0, 2), (1.0, 2) != pair, pair == (1.0 * u.s, 2), pair == (1.0 * u.m, 3))
    print(pair < (0.5 * u.km, 2), pair > (50.0 * u.cm, 2), pair >= (100.0 * u.cm, 2))
    print((1, 2.0 * u.m) < (2, 1.0 * u.s), (1, 2.0 * u.m) < (2, 1.0), pair <= (1.0 * u.km, 0))
    print([1.0 * u.m, 3.0 * u.m] < [1.0 * u.km], [1.0 * u.m, 3.0 * u.m] > [100.0 * u.cm])


def missing():
    """A value that may be `None` is equal to a quantity as the quantity in it is."""
    print(perhaps(1.0) == 1.0, perhaps(1.0) != 1.0, perhaps(-1.0) == 1.0)
    print(perhaps(1000.0) == far(1.0), perhaps(1.0) == far(1.0), perhaps(-1.0) == far(-1.0))
    print(perhaps(1.0) == perhaps(1.0), perhaps(1.0) != perhaps(-1.0), perhaps(1.0) == None)
    print([perhaps(1.0), None] == [far(0.001), None], [perhaps(1.0)] == [1.0 * u.km])
    print([perhaps(1.0), None].count(None), perhaps(1.0) in [1.0 * u.m], 1.0 in [perhaps(1.0)])


def ratios():
    """A quantity whose unit reduces to a plain number is equal to that number."""
    ratio = 5.0 * u.km / u.m
    print([ratio] == [5000.0], [5000.0] == [ratio], [ratio] == [5.0], 5000.0 in [ratio])
    print([ratio] == [5000], (1, ratio) < (1, 5001), (1, 5001.0) > (1, ratio), [ratio].count(5000))
    print([1.0 * u.km / u.km] == [1.0], [50.0 * u.percent] == [0.5], [1.0 * u.rad] == [1.0])


def units():
    """Units in a list are equal when one of the one is one of the other."""
    print([u.m] == [u.m], [u.m] == [u.km], [u.m] == [u.s], (u.m, 1) == (u.km, 1))
    print([u.km / u.m] == [u.m / u.mm], [u.N] == [u.kg * u.m / u.s**2])


def main():
    lists()
    found()
    tuples()
    missing()
    ratios()
    units()


main()
