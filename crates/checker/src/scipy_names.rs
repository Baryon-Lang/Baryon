//! What to write instead of a name of `SciPy`'s that Baryon does another way (roadmap 3.20.16).
//!
//! `integrate`, `optimize`, `interpolate`, `signal`, `spatial`, `stats` and `ndimage` have
//! `SciPy`'s names, so a `SciPy` program mostly needs a changed import, as the guide shows line by
//! line. Where Baryon has another form, or another function does the work, the compiler's error
//! says which. A name is listed only while it is missing, so building it deletes its line.

/// The note for `<module>.<member>`, or the `member` imported from it, that Baryon does not have.
pub(crate) fn module_note(module: &str, member: &str) -> Option<&'static str> {
    match module {
        "integrate" => integrate_note(member),
        "optimize" => optimize_note(member),
        "interpolate" => interpolate_note(member),
        "signal" => signal_note(member),
        "spatial" => spatial_note(member),
        "stats" => stats_note(member),
        "ndimage" => ndimage_note(member),
        _ => None,
    }
}

/// The note for a member of `scipy.integrate`.
fn integrate_note(member: &str) -> Option<&'static str> {
    Some(match member {
        "nquad" | "cubature" => {
            "`dblquad` and `tplquad` integrate over two and three variables; for more, call \
             `quad` inside the function that another `quad` integrates, in a `try` that catches \
             `IntegrationError` there"
        }
        "quad_vec" => {
            "call `quad` once for each value: `[quad(f, 0, 1, args=(a,))[0] for a in values]`"
        }
        "cumulative_simpson" => {
            "write `cumulative_trapezoid(y, x=x, initial=0.0)`, or closer, with `CubicSpline` \
             from `interpolate`, `CubicSpline(x, y).antiderivative()(x)`"
        }
        "trapz" => "it has a longer name: `trapezoid`",
        "simps" => "it has a longer name: `simpson`",
        "cumtrapz" => "it has a longer name: `cumulative_trapezoid`",
        "quadrature" | "romberg" | "tanhsinh" => "write `quad(f, a, b)`",
        "newton_cotes" => "write `simpson(y, x=x)` for samples, or `fixed_quad(f, a, b, n=5)`",
        "RK45" | "DOP853" | "Radau" | "BDF" => {
            "name the method in the call: `solve_ivp(f, (0.0, 1.0), y0, method=\"RK45\")`"
        }
        "RK23" => "write `solve_ivp(f, (0.0, 1.0), y0, method=\"RK45\")`, of a higher order",
        "LSODA" => "write `odeint(f, y0, t)`, which runs LSODA",
        "ode" | "complex_ode" => {
            "write `solve_ivp(f, (0.0, 1.0), y0, t_eval=times)`, which goes through all the times \
             in one call"
        }
        "solve_bvp" => {
            "guess the slope at the start, solve with `solve_ivp`, and let `root_scalar` of \
             `optimize` find the slope that meets the other end; `solve_ivp` can raise, so call it \
             in a `try` inside the function `root_scalar` is given"
        }
        "IntegrationWarning" => {
            "`quad` raises where SciPy warns: import `IntegrationError` and catch it with \
             `except IntegrationError:`"
        }
        _ => return None,
    })
}

/// The note for a member of `scipy.optimize`.
fn optimize_note(member: &str) -> Option<&'static str> {
    Some(match member {
        "Bounds" => BOUNDS,
        "NonlinearConstraint" => CONSTRAINTS,
        "fmin" => "write `minimize(f, x0, method=\"Nelder-Mead\").x`",
        "fmin_bfgs" => "write `minimize(f, x0, method=\"BFGS\").x`",
        "fmin_cg" => "write `minimize(f, x0, method=\"CG\").x`",
        "fmin_ncg" => "write `minimize(f, x0, method=\"Newton-CG\", jac=gradient).x`",
        "fmin_l_bfgs_b" | "fmin_tnc" => {
            "write `minimize(f, x0, method=\"L-BFGS-B\", bounds=(lower, upper)).x`"
        }
        "fmin_slsqp" | "fmin_cobyla" => {
            "write `minimize(f, x0, method=\"SLSQP\", ineq=at_least_zero).x`"
        }
        "fmin_powell" => "write `minimize(f, x0, method=\"Nelder-Mead\").x`, which needs no slope",
        "fminbound" => "write `minimize_scalar(f, bounds=(0.0, 3.0), method=\"bounded\").x`",
        "brent" | "golden" | "bracket" => "write `minimize_scalar(f).x`",
        "leastsq" => "write `least_squares(residuals, x0).x`",
        "lsq_linear" => {
            "write a function that gives `A @ x - b` and hand it to \
             `least_squares(residuals, x0, bounds=(lower, upper))`"
        }
        "shgo" | "direct" => {
            "write `differential_evolution(f, (lower, upper), rng=1)`, which searches the whole \
             box too"
        }
        "toms748" => "write `brentq(f, a, b)`",
        "fixed_point" => "find where `f(x) - x` is zero: `brentq(difference, a, b)`",
        "broyden1" | "broyden2" | "anderson" | "newton_krylov" | "excitingmixing"
        | "linearmixing" | "diagbroyden" => "write `root(f, x0).x`",
        "OptimizeResult" => {
            "each method gives a result of its own type; to name the type of a value, let `x = \
             minimize(...)` infer it"
        }
        _ => return None,
    })
}

/// How to give the bounds of a search.
const BOUNDS: &str = "bounds are a tuple of the lowest and the highest values: \
                      `bounds=(Array([0.0, -0.5]), Array([1.0, 2.0]))`";

/// How to give constraints to `minimize`.
const CONSTRAINTS: &str = "constraints are functions that give an array: `ineq=` is kept at zero \
                           or above and `eq=` at zero, as in `minimize(f, x0, method=\"SLSQP\", \
                           ineq=at_least_zero)`";

/// The note for a member of `scipy.interpolate`.
fn interpolate_note(member: &str) -> Option<&'static str> {
    Some(match member {
        "interp2d" => {
            "write `RectBivariateSpline(x, y, z.T)` for values on a grid, whose `z` has a row for \
             each `x` where `interp2d`'s has one for each `y`, or `griddata` for scattered ones"
        }
        "Rbf" => "write `RBFInterpolator(points, values)`, a row for each point",
        "make_splprep" => "write `splprep([x, y], s=0.1)` and read the curve with `splev`",
        "splder" => "read the slope off the spline: `splev(x, tck, der=1)`",
        "splantider" => "`splint(a, b, tck)` gives the integral between two points",
        "pchip" => "it has a longer name: `PchipInterpolator`",
        "pchip_interpolate" => "write `PchipInterpolator(x, y)(xi)`",
        "lagrange"
        | "BarycentricInterpolator"
        | "KroghInterpolator"
        | "barycentric_interpolate"
        | "krogh_interpolate" => {
            "one polynomial through many points swings between them; write \
             `CubicSpline(x, y)(xi)`"
        }
        _ => return None,
    })
}

/// The note for a member of `scipy.signal`.
fn signal_note(member: &str) -> Option<&'static str> {
    Some(match member {
        "ShortTimeFFT" => {
            "write `f, t, Z = stft(x, fs, nperseg=256)`, and `istft(Z, fs)` for the way back"
        }
        "TransferFunction" | "ZerosPolesGain" | "StateSpace" | "lti" | "dlti" | "bode"
        | "freqresp" => {
            "a filter is the arrays `b` and `a`: `freqs(b, a)` gives an analog filter's response \
             and `freqz(b, a)` a digital one's"
        }
        "step" | "impulse" | "lsim" => {
            "write the system's equations as a function and solve them with `solve_ivp` of \
             `integrate`"
        }
        "sosfreqz" => "it has a new name: `freqz_sos`",
        "medfilt2d" => "write `median_filter(picture, size=3, mode=\"constant\")`, from `ndimage`",
        "oaconvolve" => "write `fftconvolve(x, h)`",
        "argrelextrema" => "write `argrelmax(x)` or `argrelmin(x)`",
        "find_peaks_cwt" => "write `find_peaks(x, prominence=1.0)`",
        "envelope" => {
            "write `abs(hilbert(x))`, which is SciPy's with `bp_in=(None, None)`; its default \
             leaves out the mean, as `abs(hilbert(x - x.mean()))`"
        }
        "iirnotch" | "iircomb" => {
            "write `iirfilter(2, Wn=[0.4, 0.6], btype=\"bandstop\", ftype=\"butter\")`"
        }
        "iirpeak" => "write `iirfilter(2, Wn=[0.4, 0.6], btype=\"bandpass\", ftype=\"butter\")`",
        "remez" | "firls" => "write `firwin(101, 0.3)`, or `firwin2` for a shape of your own",
        "hann" | "hamming" | "blackman" | "kaiser" | "tukey" | "boxcar" | "bartlett" => {
            "windows are in `signal.windows`: `from signal.windows import hann`"
        }
        _ => return None,
    })
}

/// The note for a member of `scipy.spatial`.
fn spatial_note(member: &str) -> Option<&'static str> {
    Some(match member {
        "distance_matrix" => "write `cdist(a, b)`, from `spatial.distance`",
        "minkowski_distance" => "write `minkowski(a, b, 2.0)`, from `spatial.distance`",
        "tsearch" => "write `tri.find_simplex(points)`",
        _ => return None,
    })
}

/// The note for a member of `scipy.stats`.
fn stats_note(member: &str) -> Option<&'static str> {
    Some(match member {
        "rv_continuous" | "rv_discrete" | "rv_histogram" | "make_distribution" => {
            "write the density and the `cdf` as functions; to draw from them, hand numbers of \
             `rng.random(n)` to the inverse of the `cdf`"
        }
        "bernoulli" => "write `binom(1, p)`",
        "randint" => "write `rng.integers(0, 10, size=n)`, with `default_rng` from `random`",
        "scoreatpercentile" => "write `quantile(x, 0.3)`, a part of 1 and not of 100",
        "percentileofscore" => "count them: `100.0 * (x <= score).sum() / len(x)`",
        "median_abs_deviation" => "write `median(abs(x - median(x)))`",
        "tmean" | "tvar" | "tstd" | "tmin" | "tmax" | "tsem" => {
            "choose the values first: `x[(x >= low) & (x <= high)].mean()`"
        }
        "sigmaclip" => {
            "write `kept = sigma_clip(x, sigma=4.0, cenfunc=\"mean\", maxiters=None)`, from \
             `astrobaryon.stats`, then `kept[isfinite(kept)]`: a rejected value is NaN there"
        }
        "entropy" => {
            "write `entr(p / p.sum()).sum()`, or `rel_entr(p / p.sum(), q / q.sum()).sum()`, from \
             `special`"
        }
        "ranksums" => "write `mannwhitneyu(x, y)`, the same test with ties",
        "anderson" | "cramervonmises" => {
            "write `shapiro(x)` to test for a normal distribution, or `ks_1samp(x, cdf)` for \
             another"
        }
        "median_test" => "write `kruskal(a, b, c)`",
        "tukey_hsd" | "dunnett" => {
            "write `ttest_ind(a, b).pvalue` for each pair, times the number of pairs"
        }
        "relfreq" | "cumfreq" | "binned_statistic" => {
            "write `histogram(x, bins=10)`, whose counts and edges give the rest"
        }
        _ => return None,
    })
}

/// The note for a member of `scipy.ndimage`.
fn ndimage_note(member: &str) -> Option<&'static str> {
    Some(match member {
        "white_tophat" => "write `a - grey_opening(a, size=3)`",
        "black_tophat" => "write `grey_closing(a, size=3) - a`",
        "morphological_gradient" => "write `grey_dilation(a, size=3) - grey_erosion(a, size=3)`",
        "geometric_transform" => {
            "make an array of the places to read and write `map_coordinates(a, places)`"
        }
        "sum" => "it has a longer name: `sum_labels`",
        "mean"
        | "minimum"
        | "maximum"
        | "standard_deviation"
        | "variance"
        | "median"
        | "extrema"
        | "labeled_comprehension" => "choose the pixels first: `a[labels == 2].mean()`",
        "distance_transform_bf" => "write `distance_transform_edt(a)`, the same distances",
        "distance_transform_cdt" => {
            "`distance_transform_edt(a)` gives straight distances; steps along the pixels are not \
             counted"
        }
        "fourier_gaussian" => "write `gaussian_filter(a, sigma=2.0)`",
        "fourier_uniform" => "write `uniform_filter(a, size=3)`",
        _ => return None,
    })
}

/// The note for `callee`, a function of a module that has `SciPy`'s names, that has no parameter
/// `wanted`, when `SciPy`'s has one.
pub(crate) fn parameter_note(callee: &str, wanted: &str) -> Option<&'static str> {
    Some(match (callee, wanted) {
        ("minimize", "constraints") => CONSTRAINTS,
        ("minimize", "options") => {
            "each option is an argument of its own: `minimize(f, x0, method=\"Nelder-Mead\", \
             xatol=1e-8)`"
        }
        ("root", "options") => "each option is an argument of its own, such as `maxfev=100`",
        ("milp", "options") => "each option is an argument of its own, such as `node_limit=100`",
        ("minimize_scalar" | "root_scalar" | "linprog", "options") => {
            "each option is an argument of its own, such as `maxiter=100`"
        }
        ("fsolve", "full_output") => {
            "leave it out; `root(f, x0)` gives the message and the number of calls too"
        }
        (_, "full_output") => "leave it out; this call gives its result alone",
        (_, "disp" | "verbose") => {
            "nothing is printed on the way; the result says how the search went"
        }
        ("basinhopping", "minimizer_kwargs") => {
            "give the method itself: `basinhopping(f, x0, method=\"BFGS\", rng=1)`"
        }
        ("differential_evolution" | "dual_annealing" | "basinhopping", "seed")
        | ("bootstrap" | "permutation_test", "random_state") => {
            "the seed is `rng=1`, as in SciPy since 1.15"
        }
        ("stats", "moments") => "`stats()` gives the mean and the variance",
        ("solve_ivp", "options") => "each option is an argument of its own, such as `rtol=1e-8`",
        _ => return None,
    })
}
