"""What lets CPython run the `features` prelude, [`features_prelude.byn`](features_prelude.byn),
as Python. `features.py` splits this file at the marker line below: the part before it goes
ahead of the prelude, the part after it follows the prelude and replaces or wraps what Baryon
does differently.

Before the prelude: `Struct`, `Protocol` and `Exception` that take positional fields as Baryon
does, and a `print` that stays quiet until `main` starts, so values the prelude makes at load
time print nothing.

After the prelude: `cp`, `reset_list` and `reset_tk`, which Baryon writes in ways Python
cannot run as they are; `Gate.__exit__` taking Python's three arguments; a count of the `Wrap`s
made, written to standard error as `WRAPS <count>` for `features.check`; `Feed` as its own
iterator; and `dflt`, whose defaults Python would otherwise share between calls.
"""

from __future__ import annotations

import builtins


class Protocol:
    """Baryon's `Protocol` base, which Python needs only as a name."""


class Struct:
    """Baryon's `Struct` base: positional fields, in the order the class annotates them."""

    def __init_subclass__(cls, **keywords):
        cls.__match_args__ = tuple(cls.__dict__.get("__annotations__", {}))

    def __init__(self, *arguments):
        for name, argument in zip(self.__class__.__match_args__, arguments):
            setattr(self, name, argument)


class Exception(builtins.Exception):
    """Baryon's exceptions: positional fields, in the order the class annotates them."""

    def __init__(self, *arguments):
        for name, argument in zip(self.__class__.__annotations__, arguments):
            setattr(self, name, argument)


_quiet = [True]
"""Whether `print` stays silent: true while the prelude loads, false once `main` starts."""


def print(*arguments, **keywords):
    """`print`, silent while `_quiet` says so."""
    if not _quiet[0]:
        builtins.print(*arguments, **keywords)


# --- after the prelude ---
def cp(s):
    """A copy of a string, which in Python is the string itself."""
    return s


def reset_list(xs, n):
    """Replaces the list's contents in place, as Baryon's whole assignment through `InOut`."""
    xs[:] = [mk(n)]


def reset_tk(t, n):
    """Replaces the `Tk` in place, as Baryon's whole assignment through `InOut`."""
    t.__dict__ = mk(n).__dict__


_gate_exit = Gate.__exit__
Gate.__exit__ = lambda self, *arguments: _gate_exit(self)


_wrap_count = [0]
_wrap_init = Wrap.__init__


def _counted_init(self, *arguments):
    """`Wrap.__init__`, counting each `Wrap` made."""
    _wrap_count[0] += 1
    _wrap_init(self, *arguments)


Wrap.__init__ = _counted_init

import atexit  # noqa: E402
import sys  # noqa: E402

atexit.register(lambda: sys.stderr.write(f"WRAPS {_wrap_count[0]}\n"))


Feed.__iter__ = lambda self: self


def dflt(n, t=None, xs=None):
    """The prelude's `dflt`, with defaults made fresh on each call as Baryon makes them."""
    if t is None:
        t = mk(900)
    if xs is None:
        xs = build(1)
    if n % 2 == 0:
        xs.append(t)
    return n + len(xs)
