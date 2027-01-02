"""Records what SciPy 1.18.1 prints for the programs in this folder.

Each `<name>.byn` is also a Python program: SciPy's names, called as SciPy has them. This script
runs it in Python, with `Array` as NumPy's array, `default_rng` as NumPy's,
and Baryon's modules, such as `stats`, as SciPy's, and writes the output to `<name>.txt`, which
`crates/driver/tests/build/scipy.rs` compares with Baryon's.

    python record.py distributions

What a program needs besides is under its name in `PREPARE`.
"""

from collections import defaultdict
import importlib
import math
import random
import sys
from pathlib import Path

import numpy as np

FOLDER = Path(__file__).parent


class Names(type):
    """Looks a name of `Array` up in NumPy, but for the one that differs."""

    fill = staticmethod(np.full)

    def __getattr__(cls, name):
        return getattr(np, name)


class Array(metaclass=Names):
    """Baryon's `Array`, as far as the programs use it."""

    def __new__(cls, values):
        return np.array(values)

    def __class_getitem__(cls, item):
        return np.ndarray


def plain(value):
    """`value` with NumPy's numbers as Python's, whose text Baryon's equals."""
    if isinstance(value, tuple):
        return tuple(plain(item) for item in value)
    return value.item() if isinstance(value, np.generic) else value


def draw_by_inverse():
    """Makes the distributions NumPy has a sampler of its own for draw as Baryon's do: `ppf` of the
    generator's next numbers."""
    from scipy import stats

    def rvs(self, *shapes, size=None, random_state=None):
        return self._ppf(random_state.random(size), *shapes)

    names = (
        "t", "chi2", "gamma", "beta", "f", "weibull_min", "binom", "hypergeom", "laplace",
        "logistic", "rayleigh", "maxwell", "triang",
    )
    for name in names:
        type(getattr(stats, name))._rvs = rvs


def take_options_as_keywords():
    """Makes `minimize` and `root` take a method's options as keywords, as Baryon's do (decision
    0071), and leaves out of `root`'s count the two calls SciPy makes to look at the function."""
    from scipy import optimize

    root = optimize.root
    own = {"method", "jac", "hess", "hessp", "bounds", "tol", "constraints"}

    def with_keywords(function):
        def called(fun, x0, args=(), **given):
            # Baryon takes one function for each kind of constraint, SciPy a list.
            constraints = [
                {"type": kind, "fun": given.pop(kind), "jac": given.pop(kind + "_jac", None),
                 "args": args}
                for kind in ("eq", "ineq") if kind in given
            ]
            if constraints:
                given["constraints"] = constraints
            if "bounds" in given:
                given["bounds"] = optimize.Bounds(*given["bounds"])
            options = {name: given.pop(name) for name in set(given) - own}
            result = function(fun, x0, args, options=options, **given)
            if function is root:
                result.nfev -= 2
            return result

        return called

    optimize.minimize = with_keywords(optimize.minimize)
    optimize.root = with_keywords(root)


def take_bounds_as_a_pair():
    """Makes `linprog` and `milp` take the lower and upper bounds as a pair of arrays."""
    from scipy import optimize

    linprog, milp = optimize.linprog, optimize.milp

    def pairs(cost, a_ub=None, b_ub=None, a_eq=None, b_eq=None, bounds=None, **given):
        a_ub, b_ub = given.pop("A_ub", a_ub), given.pop("b_ub", b_ub)
        a_eq, b_eq = given.pop("A_eq", a_eq), given.pop("b_eq", b_eq)
        limits = (0, None)
        if bounds is not None:
            limits = np.column_stack([np.broadcast_to(side, len(cost)) for side in bounds])
        return linprog(cost, a_ub, b_ub, a_eq, b_eq, limits, **given)

    def limited(cost, bounds=None, **given):
        limits = optimize.Bounds(*bounds) if bounds is not None else None
        return milp(cost, bounds=limits, **given)

    optimize.linprog, optimize.milp = pairs, limited
    optimize.LinprogResult = optimize.OptimizeResult


def take_searches_as_keywords():
    """Lets the searches of a box take a pair of bounds and `basinhopping` its method by name."""
    from scipy import optimize

    evolution, annealing = optimize.differential_evolution, optimize.dual_annealing
    hopping, grid = optimize.basinhopping, optimize.brute

    def pairs(bounds):
        return list(zip(*bounds))

    def evolve(func, bounds, *given, **options):
        return evolution(func, pairs(bounds), *given, **options)

    def anneal(func, bounds, *given, **options):
        return annealing(func, pairs(bounds), *given, **options)

    def hop(func, x0, *given, args=(), method="BFGS", **options):
        return hopping(
            func, x0, *given, minimizer_kwargs={"method": method, "args": args}, **options
        )

    def search(func, ranges, Ns=20, finish=True):
        return grid(func, pairs(ranges), Ns=Ns, finish=optimize.fmin if finish else None)

    optimize.differential_evolution, optimize.dual_annealing = evolve, anneal
    optimize.basinhopping, optimize.brute = hop, search


def seed_the_samplers():
    """Lets `monte_carlo_test` take a seed and hand a generator to `rvs`."""
    from scipy import stats

    test = stats.monte_carlo_test
    stats.odds_ratio = importlib.import_module("scipy.stats.contingency").odds_ratio

    def seeded(data, rvs, statistic, *, rng, **options):
        generator = np.random.default_rng(rng)

        def drawn(size):
            return np.array([rvs(generator, size[1]) for _ in range(size[0])])

        return test(data, drawn, lambda x: statistic(x), **options)

    stats.monte_carlo_test = seeded


def take_all_of_optimize():
    """All that the programs of `optimize` need."""
    take_options_as_keywords()
    take_bounds_as_a_pair()
    take_searches_as_keywords()


def name_the_error_of_quad():
    """`quad` raises `IntegrationError` in Baryon where SciPy warns."""
    from scipy import integrate

    integrate.IntegrationError = integrate.IntegrationWarning


def take_the_lower_triangle():
    """Baryon's `cholesky` gives the lower triangle, as NumPy's does."""
    from scipy import linalg

    linalg.cholesky = np.linalg.cholesky


def take_the_model_with_an_array():
    """Lets `curve_fit` call its model with the parameters as one array (decision 0071), and take
    bounds of one element."""
    from scipy import optimize

    fit = optimize.curve_fit

    def fitted(f, x, y, p0=None, *given, bounds, **options):
        n = max(len(bound) for bound in bounds) if p0 is None else len(p0)
        whole = tuple(np.broadcast_to(bound, n) for bound in bounds)
        start = optimize._minpack_py._initialize_feasible(*whole) if p0 is None else p0
        return fit(lambda x, *p: f(x, np.array(p)), x, y, start, *given, bounds=whole, **options)

    optimize.curve_fit = fitted


def take_arrays_in_math():
    """Lets `math`'s functions take an array, as Baryon's do."""

    def either(single, whole):
        return lambda x, *base: whole(x) if isinstance(x, np.ndarray) else single(x, *base)

    for name in ("sin", "cos", "tan", "exp", "log", "log10", "sqrt"):
        setattr(math, name, either(getattr(math, name), getattr(np, name)))


def take_numpys_histogram():
    """Gives `stats` the `histogram` of NumPy, which Baryon keeps there (decision 0042)."""
    from scipy import stats

    stats.histogram = np.histogram


def take_numpys_least_squares():
    """Gives `linalg` the least squares and ranks of `numpy.linalg`, which Baryon follows there."""
    from scipy import linalg

    for name in ("LinAlgError", "lstsq", "matrix_rank", "pinv"):
        setattr(linalg, name, getattr(np.linalg, name))
    sys.modules["linalg"] = linalg
    take_arrays_in_math()


def take_trees_as_structs():
    """Gives `dendrogram` a result with its dict's keys as fields and arrays of corners, as Baryon
    does, draws nothing, and takes an empty text for no order."""
    from types import SimpleNamespace

    from scipy.cluster import hierarchy

    lay_out = hierarchy.dendrogram

    def tree(Z, *given, count_sort="", distance_sort=""):
        orders = {"count_sort": count_sort or False, "distance_sort": distance_sort or False}
        made = lay_out(Z, *given, **orders, no_plot=True)
        made["icoord"] = np.array(made["icoord"])
        made["dcoord"] = np.array(made["dcoord"])
        return SimpleNamespace(**made)

    hierarchy.dendrogram = tree


PREPARE = {
    "cluster_trees": take_trees_as_structs,
    "least_squares_of_matrices": take_numpys_least_squares,
    "histograms": take_numpys_histogram,
    "distributions": draw_by_inverse,
    "more_functions": draw_by_inverse,
    "more_distributions": draw_by_inverse,
    "constraints": take_options_as_keywords,
    "gradients": take_options_as_keywords,
    "programs": take_bounds_as_a_pair,
    "searches": take_searches_as_keywords,
    "resampling": seed_the_samplers,
    "linear_systems": take_arrays_in_math,
    "roots": take_options_as_keywords,
    "guide_integrate": name_the_error_of_quad,
    "guide_linalg": take_the_lower_triangle,
    "guide_optimize": take_all_of_optimize,
    "guide_stats": seed_the_samplers,
    "bounded_fits": take_the_model_with_an_array,
}
"""What to change in SciPy before a program runs, by the program's name."""


MODULES = (
    "special", "stats", "signal", "signal.windows", "optimize", "integrate", "interpolate", "fft",
    "linalg", "spatial", "spatial.distance", "cluster.hierarchy", "cluster.vq",
    "ndimage",
)
"""The parts of SciPy that programs import by Baryon's names."""


def record(name):
    """Runs `<name>.byn` as Python and writes what it prints to `<name>.txt`."""
    PREPARE.get(name, lambda: None)()
    take_arrays_in_math()
    random.default_rng = np.random.default_rng
    random.Generator = np.random.Generator
    for module in MODULES:
        sys.modules[module] = importlib.import_module(f"scipy.{module}")
    lines = []
    scope = {
        "Array": Array,
        "f64": float,
        "complex128": complex,
        "print": lambda *values: lines.append(" ".join(str(plain(v)) for v in values)),
        "Raises": defaultdict(lambda: None),
        "InOut": defaultdict(lambda: None),
        "str": lambda value: str(plain(value)),
    }
    with np.errstate(all="ignore"):
        exec(compile((FOLDER / f"{name}.byn").read_text(), name, "exec"), scope)
        scope["main"]()
    (FOLDER / f"{name}.txt").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    for program in sys.argv[1:]:
        record(program)
