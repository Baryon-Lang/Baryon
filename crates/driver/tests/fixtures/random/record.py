"""Prints `draws.txt`: what NumPy 2.5.5 draws for the calls of `draws.byn`.

    python -I record.py > draws.txt

The program is run as Python, with `random` and `Array` standing for NumPy's names, so the two
cannot drift apart. The seed of 2^64 + 5 is checked against its list of words here.
"""

import pathlib
import re
import sys
import types

import numpy as np

sys.modules["random"] = types.SimpleNamespace(
    default_rng=np.random.default_rng, Generator=np.random.Generator
)
source = (pathlib.Path(__file__).parent / "draws.byn").read_text()
source = re.sub(r"rng: InOut\[Generator\]|-> Raises\[None, ValueError\]",
                lambda found: "rng" if "InOut" in found[0] else "", source)
names = {"Array": type("Array", (), {"arange": np.arange, "__new__": lambda _, v: np.array(v)})}
assert np.random.default_rng(2**64 + 5).random() == np.random.default_rng([5, 0, 1]).random()
exec(compile(source, "draws.byn", "exec"), names)
names["main"]()
