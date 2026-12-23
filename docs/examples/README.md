# Example programs

Eleven small physics and mathematics programs written in the language as currently designed. They
are roadmap item 0.2: the way to test the design on real code before any compiler exists. The
compiler now builds and runs all ten, and a test checks what each prints;
[What works and what is coming](../reference/status.md#the-example-programs) says so. `baryon run`
runs a program from a directory holding it as `main.byn`.

The syntax follows decisions [0004](../decisions/0004-python-syntax.md) to
[0012](../decisions/0012-no-ffi-in-mvp.md). If a decision changes, these programs change with it.
Every file is valid Python 3.12 syntax, which `cargo xtask check-examples` verifies in CI.
Baryon source files end in `.byn` ([decision 0023](../decisions/0023-language-name-baryon.md)).

| Program | Physics or mathematics | Language features it exercises |
| --- | --- | --- |
| [`heat_equation.byn`](heat_equation.byn) | 3D heat equation, explicit 7-point stencil | `Array[f64, 3]`, `InOut`, `prange`, swapping arrays by move |
| [`lennard_jones.byn`](lennard_jones.byn) | Lennard-Jones molecular dynamics, velocity Verlet | `Fixed` vectors, arrays of vectors, `Struct` state, disjoint field borrows, inferred reductions, `accumulate=` |
| [`conjugate_gradient.byn`](conjugate_gradient.byn) | Poisson's equation, sparse CSR matrix, conjugate gradient | `Struct` methods, `list` to `Array`, `Raises`, `try`/`except` |
| [`lorenz_rk4.byn`](lorenz_rk4.byn) | Lorenz system, fourth-order Runge-Kutta | generic functions with trait bounds, functions as arguments |
| [`monte_carlo_pi.byn`](monte_carlo_pi.byn) | Monte Carlo estimate of pi | reproducible parallel random streams, integer reductions, number mixing |
| [`rod_boundaries.byn`](rod_boundaries.byn) | 1D heat equation with a different boundary condition at each end | a union of structs as a sum type, class patterns in `match` ([decision 0032](../decisions/0032-sum-types-are-unions-of-structs.md)) |
| [`energy_audit.byn`](energy_audit.byn) | Energy drift of a harmonic oscillator under leapfrog steps | a context manager, a class with `__enter__` and `__exit__` in a `with` block, and an iterator, a class with `__next__` in a `for` loop ([decision 0053](../decisions/0053-with-and-for-on-user-classes.md)) |
| [`flight_log.byn`](flight_log.byn) | Flight of a ball thrown upward, with and without air drag | a class with `__del__`, which reports a log when its owner drops it ([decision 0063](../decisions/0063-drop-hooks.md)) |
| [`spring_fit.byn`](spring_fit.byn) | Hooke's law: a spring constant from a least-squares line through measured extensions | a struct built by its `__init__`, which computes every field from the data ([decision 0068](../decisions/0068-struct-init.md)) |
| [`kepler_orbit.byn`](kepler_orbit.byn) | A planet on a Kepler orbit of eccentricity 0.5, leapfrog steps | operators on a struct: a `Vec2` with `__add__`, `__sub__`, `__mul__`, `__rmul__`, `__neg__`, `__iadd__` and `__eq__` ([decision 0081](../decisions/0081-operator-rules.md)) |
| [`light_curves.byn`](light_curves.byn) | Light curves of three stars, cut, corrected and searched | indexing, slices, `len`, `in` and loops on classes, and `Borrow[T]`, which hands out the element itself ([decision 0101](../decisions/0101-indexing-on-user-classes.md)) |
| [`galactic_year.byn`](galactic_year.byn) | How long the Sun takes to go round the Galaxy | units of measure: quantities such as `8.2 * kpc`, `Quantity[km / s]` parameters that convert what they are given, `to`, an array with a unit, units defined with `def_unit` |
| [`leap_second_night.byn`](leap_second_night.byn) | Four exposures across the leap second at the end of 2016, in UTC, TT and TDB | AstroBaryon's [`Time` and `TimeDelta`](../reference/astrobaryon-time.md): text and numbers in, scales out, arithmetic across a leap second, AstroPy's bits |
| [`sun_by_numbers.byn`](sun_by_numbers.byn) | The Sun's surface gravity, escape speed, Schwarzschild radius, solar constant and temperature | AstroBaryon's [constants](../reference/astrobaryon-constants.md): quantities with AstroPy's values, converted with `to` and where a function names a unit, AstroPy's bits |
| [`observing_list.byn`](observing_list.byn) | An observing list found offline: five bright stars in a FITS table and the OpenNGC deep-sky objects, and the angle between two of them | [`fits.getdata`](../reference/fits-tables.md) into a frame and AstroBaryon's [`Catalogs`](../reference/catalogs.md) with the [OpenNGC extract](../reference/catalogs.md#the-openngc-extract), AstroPy's positions to the last bit; the program reads `bright.fits` from the catalog test fixtures and `data/openngc/openngc.tsv` |
| [`observing_sites.byn`](observing_sites.byn) | Orion's Trapezium from three observatories: each site's place, the target's altitude at transit, and the distance between two sites | AstroBaryon's [`Angle`, `Latitude` and `EarthLocation`](../reference/angles-and-locations.md): text and quantities in, the built-in observatory list, `x`, `y` and `z` as quantities, AstroPy's digits |
| [`galaxy_distances.byn`](galaxy_distances.byn) | Distances, sizes and look-back times for five galaxies and quasars under `Planck18`, and the universe's age in a simpler model | AstroBaryon's [`astrobaryon.cosmology`](../reference/astrobaryon-cosmology.md): built-in sets, distances and times as quantities, `CosmologyError`, AstroPy's bits |
| [`aperture_photometry.byn`](aperture_photometry.byn) | The flux of each source in Photutils' four-source image inside a 20-pixel circle, with its error, beside the source's whole flux | Photutils-Baryon's [`photutils.aperture`](../reference/photutils-aperture.md): `CircularAperture`, `aperture_photometry` with an error image, Photutils' sums to the bit |
| [`night_sky.byn`](night_sky.byn) | The Moon and the bright planets over Cerro Pachón one night: azimuth, altitude with refraction and distance, the Sun's depth below the horizon, and the Moon's parallax | AstroBaryon's [`get_body`, `get_sun` and `AltAz`](../reference/sky-bodies.md): bodies seen from a place, carried into a frame with its air, AstroPy's digits |
| [`moon_from_jpl.byn`](moon_from_jpl.byn) | The Moon over Cerro Pachón from a JPL ephemeris file and from ERFA's built-in series: where each puts it in the sky, how far apart they are, and its distance | AstroBaryon's [JPL ephemeris files](../reference/jpl-ephemeris.md): `get_body(..., ephemeris=)` with a file and with `"builtin"`, AstroPy's digits |
| [`cross_match.byn`](cross_match.byn) | Sources found on an image matched to a star catalog: each one's nearest star, which lie within 1.5 arcseconds, and every pair within 10 | AstroBaryon's [`match_to_catalog_sky` and `search_around_sky`](../reference/sky-matching.md): `SkyCoord` arrays in two frames, AstroPy's digits |
| [`sky_background.byn`](sky_background.byn) | The sky level under a star field, plain and sigma clipped, then the stars found in the image smoothed with a Gaussian kernel, over two dead pixels | AstroBaryon's [`astrobaryon.stats`](../reference/astrobaryon-stats.md) and [`astrobaryon.convolution`](../reference/astrobaryon-convolution.md): `sigma_clipped_stats`, `biweight_location`, `mad_std` and `convolve` with `Gaussian2DKernel`, AstroPy's numbers to the last digit |
| [`find_stars.byn`](find_stars.byn) | The stars in an image found as the peaks of the smoothed image, their fluxes summed over their patches, and each star's nearest neighbour, flagging a close pair | SciPy's image processing and k-d tree, [`ndimage`](../reference/ndimage.md) and [`spatial`](../reference/spatial.md): `gaussian_filter`, `maximum_filter`, `label`, `sum_labels` and `KDTree.query`, SciPy's numbers to the last digit |
| [`sky_map.byn`](sky_map.byn) | The sky under a star field mapped in 10 by 10 boxes, beside the true sky, and the pixels 5 sigma above it | Photutils-Baryon's [`photutils.background`](../reference/photutils-background.md): `Background2D` with `MedianBackground`, Photutils' numbers to the last digit |
| [`synthetic_star_field.byn`](synthetic_star_field.byn) | A synthetic star field for testing a photometry pipeline: Photutils' 100-Gaussian image, photon noise and read noise | Photutils-Baryon's [`photutils.datasets`](../reference/photutils-datasets.md): Photutils' image to 1e-14, Poisson and Gaussian noise drawn with a seed |
| [`photo_editor.byn`](photo_editor.byn) | A photo editor: layers, a brush, undo, zooming and scrolling, files to open and save. It opens a window, so it needs a screen | The previews [`gui`](../reference/gui.md) and [`images`](../reference/images.md): controls that say what the person did, `gui.View` on a large picture, `merge_layers` on the part a brush touched |

The design plan calls for 20 programs before the Phase 0 gate; these are the first twelve.

## Where the design got in the way

Writing these programs surfaced questions the language reference (roadmap 0.1) had to answer. The
[reference](../reference/README.md) settles most of them; the rest stay open where shown.

| Program | Finding | Where it stands |
| --- | --- | --- |
| `lennard_jones.byn` | Newton's third law writes `forces[i]` and `forces[j]` from one parallel iteration, which the disjoint-write rule rejects. The example computes each pair twice instead, doubling the work. | Decided: [0013](../decisions/0013-parallel-accumulation.md); see [adding into shared arrays](../reference/parallel-loops.md#adding-into-shared-arrays). Built: the example computes each pair once in `prange(N, accumulate=forces)` (roadmap 1.14.1) |
| `lennard_jones.byn` | Built and run, the first version never moved: a perfect lattice at rest is in balance, so every force cancels. | Fixed: each atom starts a small fixed displacement off its site, from a formula. A seeded random start waits on the `random` module (roadmap 1.14) |
| `lennard_jones.byn` | `atoms.positions` and `atoms.forces` are passed to one call, one read-only and one `InOut`. The exclusivity check must accept disjoint fields of one struct, not just distinct variables. | Settled: [places and overlap](../reference/values-and-references.md#places-and-overlap) |
| `lennard_jones.byn` | `Array.zeros((N,), Vec3)` names the element type as an argument. The reference needs one way to give an array's element type at construction. | Settled: [creating arrays](../reference/arrays.md#creating-arrays) |
| `heat_equation.byn` | `u, out = out, u` swaps two arrays. The reference must define tuple assignment as a simultaneous move, so the swap copies nothing. | Settled: [tuple assignment](../reference/values-and-references.md#tuple-assignment) |
| `conjugate_gradient.byn` | `x` is assigned inside `try` and used only there. Using it after the `try` would need definite-assignment rules across `except` branches. | Settled: [definite assignment](../reference/types.md#scope-and-definite-assignment) |
| `conjugate_gradient.byn` | `direction = residual + beta * direction` allocates a new array every iteration unless the compiler reuses `direction`'s storage. | Open: roadmap 3.1; the meaning is fixed in [whole-array arithmetic](../reference/array-arithmetic.md#whole-array-arithmetic) |
| `conjugate_gradient.byn` | Errors subclass `Exception`, Python's spelling, but they are values with fields, not unwinding exceptions. | Settled: [declaring an error type](../reference/errors.md#declaring-an-error-type) |
| `lorenz_rk4.byn` | `rk4_step` needs a `VectorSpace` trait: addition, and scaling by a float. The standard library must define it, and `Fixed` and `Array` must implement it. | Settled for version 0: [traits](../reference/generics.md#traits); user-defined traits wait on D.9 |
| `lorenz_rk4.byn` | `lorenz` takes `t` only to match the `Callable` signature. Unused-parameter warnings must allow that. | Open: roadmap 1.7, diagnostics |
| `monte_carlo_pi.byn` | `from random import Philox` shadows the name of Python's own `random` module. That is fine for the compiler but stops the program running under CPython with a shim. | Open: idea I.11; see [names that look like Python's modules](../reference/differences-from-python.md#names-that-look-like-pythons-modules) |
| All | Methods that mutate their struct have no spelling yet. `def push(self: InOut[Self], ...)` is the candidate. | Settled: [methods](../reference/values-and-references.md#methods) |
