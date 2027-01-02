# SciPy's user guide, line by line

This page goes through SciPy's user guide chapter by chapter. On the left is what the guide has you
type, in the middle what you type here, and on the right what differs, when anything does. Every
line in the middle column is built and run in CI, and the numbers it prints are the ones SciPy
1.18.1 prints.

Most lines are the same but for the import. Five things change on almost every program, so the
tables do not repeat them:

- `from scipy.integrate import quad` becomes `from integrate import quad`, and
  `from scipy import stats` becomes `import stats`. `np.` becomes `Array.`, or goes: `sin`, `exp` and
  the rest come from `math` and take arrays too.
- A function you hand over says what it takes and gives: `def f(x: f64) -> f64:`. A small one can
  be a `lambda` in the call, as in SciPy, and read the variables around it.
- Extra arguments go in `args=`, a tuple, as in SciPy. A function written with `def` stands above
  `main` and cannot read a variable of the function that calls it.
- `main` names the errors its calls may raise: `def main() -> Raises[None, ValueError]:`. When one
  is missing, `baryon check` says which.
- A name keeps one type. Two calls of `minimize` with different methods give results of different
  types, so give them different names.

A whole program with a line of five chapters:

File `guide/main.byn`:

```python
from integrate import IntegrationError, quad
from interpolate import CubicSpline
from math import cos, exp, inf, sin
from optimize import minimize_scalar
import stats


def bell(x: f64) -> f64:
    return exp(-(x**2))


def hill(x: f64) -> f64:
    return (x - 2) * (x + 1) ** 2


def main() -> Raises[None, IntegrationError | RuntimeError | ValueError]:
    area, error = quad(bell, -inf, inf)
    print(f"{area:.10f}")
    x = Array.linspace(0, 10, num=11)
    curve = CubicSpline(x, cos(-(x**2) / 9.0))
    print(curve(Array([2.5, 7.5])))
    print(minimize_scalar(hill, method="brent").x)
    print(stats.norm.cdf(Array([-1.0, 0.0, 1.0])))
```

```text
$ baryon run guide
1.7724538509
[0.76792564 0.94478272]
1.0
[0.15865525 0.5        0.84134475]
```

## Special functions

| SciPy | Baryon | What differs |
| --- | --- | --- |
| `special.jn_zeros(n, k)[-1]` | `jn_zeros(n, k)[-1]` | |
| `special.jn(n, distance*kth_zero)` | `jn(n, distance * kth_zero)` | |

[Special functions](special-functions.md) has the rest of `scipy.special` and its speed.

## Integration

| SciPy | Baryon | What differs |
| --- | --- | --- |
| `quad(lambda x: special.jv(2.5,x), 0, 4.5)` | `quad(lambda x: jv(2.5, x), 0, 4.5)` | `quad` raises `IntegrationError` where SciPy warns |
| `quad(integrand, 0, 1, args=(a,b))` | `quad(parabola, 0, 1, args=(a, b))` | |
| `quad(integrand, 1, np.inf, args=(n, x))[0]` | `quad(decaying, 1, inf, args=(n, x))[0]` | |
| `quad(gaussian, -np.inf, np.inf)` | `quad(gaussian, -inf, inf)` | |
| `dblquad(lambda t, x: ..., 0, np.inf, 1, np.inf)` | `dblquad(two, 0, inf, 1, inf)` | |
| `dblquad(..., 0, 0.5, lambda y: 0, lambda y: 1-2*y)` | `dblquad(product, 0, 0.5, zero, slanted)` | |
| `simpson(y1, x=x)` | `simpson(x**2, x=x)` | |
| `solve_ivp(func, t_span, y0)` | `solve_ivp(func, t_span, y0)` | |
| `solve_ivp(func, t_span, y0, rtol=1e-8, atol=1e-8)` | `solve_ivp(func, t_span, y0, rtol=1e-8, atol=1e-8)` | |
| `solve_ivp(func, t_span, y0, t_eval=t)` | `solve_ivp(func, t_span, y0, t_eval=t)` | |
| `solve_ivp(func, t_span, y0, method='Radau', jac=gradient)` | `solve_ivp(func, t_span, y0, method="Radau", jac=gradient)` | |
| `sol.t`, `sol.y[1]` | `sol1.t`, `sol1.y[1, :]` | A row of a matrix names its columns too |
| `odeint(func, y0, t, tfirst=True)` | `odeint(func, y0, t, tfirst=True)` | |

`nquad` is not here: nest `quad` in a function, as the guide does for its first double integral, or
use `dblquad` and `tplquad`. The reference is [Integration](../reference/integration.md) and
[`odeint`](../reference/odeint.md).

## Optimization

| SciPy | Baryon | What differs |
| --- | --- | --- |
| `minimize(rosen, x0, method='nelder-mead', options={'xatol': 1e-8})` | `minimize(rosen, x0, method="nelder-mead", xatol=1e-8)` | The options are arguments |
| `minimize(rosen_with_args, x0, args=(0.5, 1.), ...)` | `minimize(rosen_with_args, x0, method="nelder-mead", args=(0.5, 1.0), xatol=1e-8)` | |
| `minimize(rosen, x0, method='BFGS', jac=rosen_der)` | `minimize(rosen, x0, method="BFGS", jac=rosen_der)` | |
| `minimize(rosen, x0, method='Newton-CG', jac=rosen_der, hess=rosen_hess, ...)` | `minimize(rosen, x0, method="Newton-CG", jac=rosen_der, hess=rosen_hess, xtol=1e-8)` | |
| `minimize(..., hessp=rosen_hess_p, ...)` | `minimize(rosen, x0, method="Newton-CG", jac=rosen_der, hessp=rosen_hess_p, xtol=1e-8)` | |
| `bounds = Bounds([0, -0.5], [1.0, 2.0])` | `bounds = (Array([0.0, -0.5]), Array([1.0, 2.0]))` | Everywhere in `optimize`, in place of a list of pairs too |
| `eq_cons = {'type': 'eq', 'fun': ...}`, `ineq_cons = {'type': 'ineq', ...}` | `eq=eq, ineq=ineq` | Two functions, each giving an array |
| `minimize(rosen, x0, method='SLSQP', constraints=[eq_cons, ineq_cons], bounds=bounds)` | `minimize(rosen, start, method="SLSQP", eq=eq, ineq=ineq, bounds=bounds, ftol=1e-9)` | |
| `differential_evolution(eggholder, bounds)` | `differential_evolution(eggholder, wide, rng=8)` | Give a seed: there is no hidden one |
| `dual_annealing(eggholder, bounds)` | `dual_annealing(eggholder, wide, rng=8)` | |
| `least_squares(fun, x0, jac=jac, bounds=(0, 100), args=(u, y))` | `box = (Array.zeros(4), Array.fill(4, 100.0))`, `least_squares(fun, x1, jac=jac, bounds=box, args=(u, y))` | |
| `minimize_scalar(f, method='brent')` | `minimize_scalar(f, method="brent")` | |
| `minimize_scalar(j1, bounds=(4, 7), method='bounded')` | `minimize_scalar(j1, bounds=(4.0, 7.0), method="bounded")` | |
| `root(func, 0.3)` | `root(func, Array([0.3]))` | The start is an array. For one number, `root_scalar` is quicker |
| `root(func2, [1, 1], jac=True, method='lm')` | `root(func2, Array([1.0, 1.0]), jac=jac2)` | The Jacobian is a function of its own; the method is `"hybr"` |
| `linprog(c, A_ub=A_ub, b_ub=b_ub, A_eq=A_eq, b_eq=b_eq, bounds=bounds)` | `linprog(c, A_ub=A_ub, b_ub=b_ub, A_eq=A_eq, b_eq=b_eq, bounds=limits)` | |
| `row_ind, col_ind = linear_sum_assignment(cost)` | `row_ind, col_ind = linear_sum_assignment(cost)` | |
| `cost[row_ind, col_ind].sum()` | `sum(cost[i, j] for i, j in zip(row_ind, col_ind))` | |

`trust-constr`, `trust-krylov` and the other `trust-` methods are not here: `"SLSQP"` takes
constraints and `"Newton-CG"` a Hessian. For `shgo` use `differential_evolution`. The reference is
[Optimization](../reference/optimize.md).

## Interpolation

| SciPy | Baryon | What differs |
| --- | --- | --- |
| `np.interp(xnew, x, y)` | `Array.interp(xnew, x, y)` | |
| `spl = CubicSpline(x, y)`, `spl(xnew)` | `spl = CubicSpline(x, y)`, `spl(xnew)` | |
| `spl(xnew, nu=1)` | `spl(2.5, nu=1)` | |
| `Akima1DInterpolator(x, y)`, `PchipInterpolator(x, y)` | `Akima1DInterpolator(steps, jump)`, `PchipInterpolator(steps, jump)` | |
| `make_interp_spline(x, y, k=3)`, `bspl.derivative()` | `make_interp_spline(s, waves, k=3)`, `bspl.derivative()` | |
| `make_interp_spline(x, np.c_[x, y])` | `splprep([curve_x, curve_y], s=0)` | A curve is a list of coordinates |
| `interp1d(x, y, kind='cubic')` | `interp1d(x, y, kind="cubic")` | |
| `dspl.roots()`, `dspl.solve(0.5, extrapolate=False)` | `dspl.roots(extrapolate=False)`, `dspl.solve(0.5, extrapolate=False)` | |
| `PchipInterpolator(phi, ...).integrate(0, np.pi/2)` | `.integrate(0, pi / 2)` | |
| `BSpline(t, c, k)` | `BSpline(t, c, 3)` | |
| `RegularGridInterpolator(fit_points, values)`, `interp(test_points)` | `RegularGridInterpolator(fit_points, values)`, `interp(test_points)` | Grids of two dimensions |
| `splrep(x, y, s=0)`, `splev(xnew, tck, der=1)` | `splrep(x8, y8, s=0)`, `splev(1.0, tck, der=1)` | |
| `spalde(xnew, tck)`, `splint(0, 1, tck)`, `sproot(tck)` | `spalde(1.0, tck)`, `splint(0, 1, tck)`, `sproot(tck)` | |
| `InterpolatedUnivariateSpline(x, y)`, `LSQUnivariateSpline(x, y, t, k=2)` | `InterpolatedUnivariateSpline(x8, y8)`, `LSQUnivariateSpline(x8, y8, knots, k=2)` | |
| `tck = bisplrep(x, y, z, s=0)`, `bisplev(xnew[:,0], ynew[0,:], tck)` | `surface = bisplrep(ug, vg, values, s=12.0)`, `bisplev(edge, edge, surface)` | |
| `make_smoothing_spline(x, y, lam=0.02)`, `make_splrep(x, y, s=0.1)` | `make_smoothing_spline(x, y, lam=0.02)`, `make_splrep(x, y, s=0.1)` | |
| `griddata(points, values, (grid_x, grid_y), method='linear')` | `griddata(points, heights, (grid_x, grid_y), method="linear")` | |
| `RBFInterpolator(points, values)(xi)` | `RBFInterpolator(points, heights)` | |

The reference is [Interpolation](../reference/interpolation.md).

## Fourier transforms

| SciPy | Baryon | What differs |
| --- | --- | --- |
| `fft(x)`, `ifft(y)` | `fft(x)`, `ifft(y)` | |
| `fftfreq(N, T)[:N//2]` | `fftfreq(N, T)[:N // 2].copy()` | A slice you keep is a copy |
| `2.0/N * np.abs(yf[0:N//2])` | `2.0 / N * abs(yf[0:N // 2])` | |
| `fftshift(freq)` | `fftshift(freq)` | |
| `rfft(x)`, `irfft(yr, n=len(x))` | `rfft(x)`, `irfft(yr, n=len(x))` | |
| `ifftn(xf)`, `fft2(x)` | `ifftn(grid)`, `fft2(grid)` | |
| `dct(dct(x, type=2, norm='ortho'), type=3, norm='ortho')` | `dct(dct(x, type=2, norm="ortho"), type=3, norm="ortho")` | |
| `idct(dct(x, type=2), type=2)`, `idst(dst(x, type=1), type=1)` | `idct(dct(x, type=2), type=2)`, `idst(dst(x, type=1), type=1)` | |

The reference is [Fourier transforms](../reference/fourier-transforms.md).

## Signal processing

| SciPy | Baryon | What differs |
| --- | --- | --- |
| `signal.convolve(x, h)`, `signal.convolve(x, h, 'same')` | `signal.convolve(x, h)`, `signal.convolve(x, h, "same")` | |
| `signal.lfilter(b, a, x)` | `signal.lfilter(b, a, impulse)` | |
| `zi = signal.lfiltic(b, a, y=[2.])` | `zi = signal.lfiltic(b, a, y=Array([2.0]))` | |
| `out, zf = signal.lfilter(b, a, x, zi=zi)` | `out, zf = signal.lfilter(b, a, impulse, zi=zi)` | |
| `signal.tf2zpk(b, a)` | `signal.tf2zpk(b, a)` | |
| `signal.iirfilter(4, Wn=0.2, rp=5, rs=60, btype='lowpass', ftype='ellip')` | `signal.iirfilter(4, Wn=0.2, rp=5, rs=60, btype="lowpass", ftype="ellip")` | |
| `signal.firwin(101, 2500, fs=16000)` | `signal.firwin(101, 2500, fs=16000.0)` | |
| `w, h = signal.freqz(b, a)` | `w, response = signal.freqz(b, a)` | |
| `signal.iirdesign(wp=100, ws=200, gpass=2.0, gstop=40., analog=True)` | `signal.iirdesign(wp=100, ws=200, gpass=2.0, gstop=40.0, analog=True)` | |
| `signal.welch(x, fs, nperseg=1024)` | `signal.welch(tone, fs, nperseg=256)` | |
| `signal.periodogram(x, fs)` | `signal.periodogram(tone, fs)` | |
| `signal.detrend(x)` | `signal.detrend(tone)` | |
| `system = signal.TransferFunction([1.0], [1.0, 0.5, 4.0])` | `system = signal.TransferFunction(Array([1.0]), Array([1.0, 0.5, 4.0]))` | One input and one output, in continuous time |
| `t, y = signal.step(system)`, `t, y = signal.impulse(system, T=t)` | `t, y = signal.step(system)`, `t, y = signal.impulse(system, T=Array.linspace(0.0, 6.0, 7))` | |
| `w, mag, phase = signal.bode(system, w)` | `w, mag, phase = signal.bode(system, w=Array([0.1, 2.0, 20.0]))` | |
| `t, y, x = signal.lsim(system, u, t)` | `t, y, states = signal.lsim(system, drive, t)` | The states are always a matrix, a row for each time |

`ShortTimeFFT` is not here: `signal.stft`, `signal.istft` and `signal.spectrogram` do its work. The
reference is [Filters](../reference/signal-filters.md),
[linear systems](../reference/linear-systems.md) and
[spectra and peaks](../reference/signal-spectra.md).

## Spatial data

| SciPy | Baryon | What differs |
| --- | --- | --- |
| `tri = Delaunay(points)`, `tri.simplices` | `tri = Delaunay(points)`, `tri.simplices` | Points of a plane |
| `hull = ConvexHull(points)` | `hull = ConvexHull(nine)` | `volume` is the area and `area` the length around, as in SciPy |
| `tree = KDTree(points)`, `tree.query([0.1, 0.1])` | `tree = KDTree(nine)`, `tree.query(Array([[0.1, 0.1]]))` | One point or many, the distances and the places are arrays |
| `vor = Voronoi(points)`, `vor.vertices` | `vor = Voronoi(nine)`, `vor.vertices` | |

The reference is [Triangles, hulls and distances](../reference/spatial-triangles.md).

## Statistics

| SciPy | Baryon | What differs |
| --- | --- | --- |
| `norm.cdf(0)`, `norm.cdf([-1., 0, 1])` | `stats.norm.cdf(0.0)`, `stats.norm.cdf(Array([-1.0, 0.0, 1.0]))` | |
| `norm.ppf(0.5)` | `stats.norm.ppf(0.5)` | |
| `norm.rvs(size=5, random_state=rng)` | `stats.norm.rvs(size=5, random_state=rng)` | `rng = default_rng(3)` from `random`; there is no hidden one |
| `norm.stats(loc=3, scale=4, moments="mv")` | `stats.norm.stats(loc=3, scale=4)` | The mean and the variance |
| `uniform.cdf([0, 1, 2, 3, 4, 5], loc=1, scale=4)` | `stats.uniform.cdf(Array([0.0, 1.0, 2.0, 3.0, 4.0, 5.0]), loc=1, scale=4)` | |
| `rv = gamma(1, scale=2.)`, `rv.mean()` | `rv = stats.gamma(1, scale=2.0)`, `rv.mean()` | |
| `stats.t.isf([0.1, 0.05, 0.01], [[10], [11]])` | `stats.t.isf(Array([0.1, 0.05, 0.01]), 10)` | One set of parameters at a time |
| `hypergeom.cdf(k, M, n, N)` | `stats.hypergeom.cdf(3, 20, 7, 12)` | |
| `stats.jarque_bera(x)`, `stats.normaltest(x)`, `stats.shapiro(x)` | `stats.jarque_bera(x)`, `stats.normaltest(x)`, `stats.shapiro(x)` | |
| `stats.kurtosistest(x)`, `stats.skewtest(x)` | `stats.kurtosistest(x)`, `stats.skewtest(x)` | |
| `stats.bartlett(small_dose, medium_dose, large_dose)` | `stats.bartlett(small, medium, large)` | |
| `stats.levene(...)`, `stats.fligner(...)`, `stats.friedmanchisquare(...)` | `stats.levene(small, medium, large)`, `stats.fligner(small, medium, large)`, `stats.friedmanchisquare(small, medium, large)` | |
| `stats.pearsonr(x, y)`, `stats.spearmanr(x, y)`, `stats.kendalltau(x, y)` | `stats.pearsonr(collagen, proline)`, `stats.spearmanr(collagen, proline)`, `stats.kendalltau(collagen, proline)` | |
| `stats.chi2_contingency(table)`, `contingency.odds_ratio(table)` | `stats.chi2_contingency(counts)`, `stats.odds_ratio(table)` | The first takes `f64`, as `counts = table.astype(f64)` makes; the second whole numbers |
| `stats.fisher_exact(table, alternative='less')` | `stats.fisher_exact(Array([[7, 17], [15, 5]]), alternative="less")` | |
| `stats.ttest_1samp(x, m)`, `stats.ttest_ind(a, b, equal_var=False)` | `stats.ttest_1samp(x, 160.0)`, `stats.ttest_ind(small, large, equal_var=False)` | |
| `stats.ks_1samp(x, stats.norm.cdf)` | `stats.ks_1samp(small, standard)` | A method cannot be handed over: `standard` is a function that calls it |
| `stats.gaussian_kde(x1, bw_method='silverman')` | `stats.gaussian_kde(Array([-7.0, -5.0, 1.0, 4.0, 5.0]), bw_method="silverman")` | |

Writing a distribution by subclassing `rv_continuous` or `rv_discrete` is not here: write its
functions, and draw from it with the inverse of its `cdf`. Nor is
`multiscale_graphcorr`. `stats.qmc` has SciPy's [quasi-random
points](../reference/quasi-random-points.md). The reference is
[Probability distributions](../reference/probability-distributions.md) and
[Statistical tests](../reference/statistical-tests.md).

## Image processing

| SciPy | Baryon | What differs |
| --- | --- | --- |
| `correlate1d(a, [1, 1, 1], origin=-1)` | `correlate1d(a, Array([1.0, 1.0, 1.0]), origin=-1)` | |
| `correlate(a, [[1, 0], [0, 3]])` | `correlate(table, Array([[1.0, 0.0], [0.0, 3.0]]))` | |
| `generic_filter(a, fnc, footprint=[[1, 0], [0, 1]])` | `generic_filter(table, fnc, footprint=Array([[True, False], [False, True]]))` | |
| `map_coordinates(a, [[0.5, 2], [0.5, 1]])` | `map_coordinates(b, Array([[0.5, 2.0], [0.5, 1.0]]))` | |
| `generate_binary_structure(2, 1)` | `generate_binary_structure(2, 1)` | |
| `labels, n = label(a)` | `labels, n = label(grid > 0.0)` | It takes true and false |
| `sum_labels(image, labels, 2)` | `sum_labels(image, labels, 2)` | |
| `gaussian_filter(a, sigma=1)`, `median_filter(a, size=3)`, `sobel(a)` | `gaussian_filter(table, sigma=1.0)`, `median_filter(table, size=3)`, `sobel(table)` | |

The reference is [Image processing](../reference/ndimage.md).

## Linear algebra

| SciPy | Baryon | What differs |
| --- | --- | --- |
| `linalg.inv(A)`, `linalg.det(A)`, `linalg.solve(A, b)` | `inv(A)`, `det(A2)`, `solve(A2, b)` | A singular matrix raises `LinAlgError` |
| `linalg.cholesky(A)` | `cholesky(Array([[4.0, 2.0], [2.0, 3.0]]))` | The lower triangle, as NumPy's; SciPy's `cholesky` gives the upper |
| `linalg.norm(A)`, `linalg.norm(A, 1)`, `linalg.norm(A, np.inf)` | `norm(A2)`, `norm(A2, 1)`, `norm(A2, inf)` | |
| `la, v = linalg.eig(A)` | `la, v = eig(A2)` | |
| `U, s, Vh = linalg.svd(A)` | `U, s, Vh = svd(B)` | |
| `Q, R = linalg.qr(A)` | `Q, R1 = qr(A)` | |
| `p, l, u = linalg.lu(A)` | `p, l, u = lu(A)` | |
| `c, resid, rank, sigma = linalg.lstsq(A, zi)` | `c, residuals, rank, sigma = lstsq(curves, yi)` | `residuals` is an array, as NumPy's; `cond` is `rcond` |
| `linalg.pinv(A)` | `pinv(curves)` | |
| `linalg.expm(A)` | `expm(Array([[0.0, 1.0], [-1.0, 0.0]]))` | |

`linalg.schur` and the chapters on sparse matrices are not here yet;
[`solve_banded`](../reference/banded-matrices.md) solves a matrix of a few diagonals. The reference
is [Linear algebra](../reference/linear-algebra.md).
