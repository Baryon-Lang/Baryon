# Language reference

This is the definition of the language: what a program may say and what it means. The compiler
implements this document, and where the two disagree, one of them has a bug. It is roadmap item
0.1.

This is version 0. It covers what the Phase 1 compiler must build, which is enough to write the
[example programs](../examples/README.md) and the simulations the MVP gate names. Anything it does
not mention is not in the language yet; the compiler rejects it with a message, never silently.

The compiler does not build all of version 0 yet. [What works and what is coming](status.md) says,
chapter by chapter, which features `baryon build` compiles into a working program and which it still
rejects.

## What 1.0.0 promises

A program that builds with Baryon 1.0.0 keeps building with every 1.x release. The one exception is
a fix for a memory-safety bug, which may have to refuse a program that builds today; the release
notes then say what to change.

A 1.x release may add modules to the standard library. If your program already has a file of that
name, `import` goes on finding your file. The module [`constants`](constants.md) of 1.0.0 already
works that way, and so does [`scratch`](scratch.md).
A union that a library defines, such as [`Model1D`](astrobaryon-modeling.md), may gain members in a
1.x release, so end a `match` on one with `case _:`. A union of your own never changes by itself.

The promise covers the names this reference describes. A name that starts with an underscore, or a
library field, function or module that no reference page lists, may change in any release.

Four parts are previews and may change in any release: the image library, the
[`gpu` module](gpu.md) with the loops that run on a graphics card, windows with their controls, the
[`window`](window.md) and [`gui`](gui.md) modules, and [large arrays on disk](scratch.md), the
`scratch` module. Each preview says so at the top of its page.
The promise and its limits are [decision 0105](../decisions/0105-what-1-0-0-promises.md).

## How it relates to the other documents

- The [decision records](../decisions/README.md) settle the large choices. This reference applies
  them and fills in the detail. Where the [design plan](../design/language-design-plan.md) and a
  decision record differ, the decision record wins.
- Every rule says why it is there, in a sentence, unless the reason is obvious. A rule with a
  cost says what the cost is.
- Every code block is valid Python 3.12 syntax, as
  [decision 0004](../decisions/0004-python-syntax.md) requires of every program.

## Chapters

### The language

| Chapter | What it defines |
| --- | --- |
| [Syntax](syntax.md) | Source files, which Python constructs the language accepts, and the names it adds |
| [Types](types.md) | Numbers, number mixing, `bool`, strings, type aliases, type inference, scope, constants |
| [Everyday built-in functions](built-in-functions.md) | `str(x)`, the text of any value; `any` and `all`; generators, `", ".join(str(n) for n in ns)`; `divmod` and `pow` |
| [Tuples, lists, dictionaries, sets and optional values](collection-types.md) | `tuple`, `list`, `dict`, `set` and `T \| None`, a value that may be missing |
| [Structs, enums and unions](structs.md) | Structs, `__init__`, field layout, enums, unions of structs and `match` |
| [Field defaults](field-defaults.md) | A struct field left out when the struct is built: how its default is written, checked and computed |
| [Properties](properties.md) | A struct's read-only computed attributes, `@property`, read without parentheses |
| [Operators on structs](operators.md) | `+`, `==`, `+=` and the rest on a struct through `__add__`, `__eq__`, `__iadd__`: how an operator finds its method, reflected and in-place forms, several operand types |
| [Indexing, length and loops on classes](class-indexing.md) | `x[i]`, `x[1:3]`, `x[i] = v`, `del x[i]`, `in`, `len` and `for` on a class through `__getitem__` and the rest: overloads by index type, `slice`, and `Borrow[T]`, which hands out the element itself |
| [Units of measure](units.md) | Quantities, `5.0 * u.km` and `Quantity[u.km / u.s]`: what units allow, where a unit is converted for you, `to`, `value` and `unit`, defining units |
| [Functions of quantities](quantity-functions.md) | `math`, `min`, `round`, `%` and the array methods on values with a unit, `q.si`, `q.cgs`, `q.decompose()`, and units written as LaTeX and Unicode |
| [Functions as values](function-types.md) | Default parameter values, functions as arguments, extra arguments for a callback |
| [Generics and traits](generics.md) | Generic functions and structs, traits, embedded structs |
| [Overloaded functions and methods](overloads.md) | Library functions, and any struct's methods and `__init__`, that share a name, picked by argument type or by a literal option |
| [Values and references](values-and-references.md) | Moves, copies, borrows, and the exclusivity check, written as a decision procedure |
| [Copy types](copy-types.md) | Which types copy instead of moving, generic `Copy` structs included, and why structs move by default |
| [Errors and panics](errors.md) | `Raises`, `raise`, `try`/`except`, and failures that stop the program |
| [Warnings](warnings.md) | The `warnings` module: `warn`, categories, filters and `catch_warnings`, with Python's names and lines, and the categories `erfa`, AstroBaryon and Photutils-Baryon warn with, `astrobaryon.utils.exceptions` among them |
| [Parallel and vector loops](parallel-loops.md) | `prange`, reductions, the disjoint-write rule, adding into shared arrays with `accumulate=`, and `simd` |
| [Arrays larger than memory](scratch.md) | `scratch.allow` and `BARYON_SCRATCH`: arrays that do not fit in memory lie on disk, which ones, where, who can read them, and which loops suit them |
| [Arrays and loops on a GPU](gpu.md) | The `gpu` module: `DeviceArray`, copies between the host and a graphics card, `prange` loops that run there, `DeviceError`, and what is exact |
| [Python's everyday modules](python-modules.md) | `itertools`, combinations, products and runs of values, `statistics`, the averages and spread of a list, `cmath`, maths of complex numbers, `string`, named sets of characters, `functools.reduce`, `textwrap`, paragraphs broken into lines, `shutil`, files and folders copied, moved and removed, `tempfile`, folders for a while, `glob` and `fnmatch`, files found by a pattern, `heapq` and `bisect`, lists kept in order, `shlex`, commands split into words, `calendar`, months and years as text, `html.escape`, `colorsys`, and `urllib.parse`, text in web addresses, with Python's names and answers; `io.BytesIO` and `io.StringIO`: files in memory |
| [Tests](tests.md) | `@test` functions and how `baryon test` runs and reports them |

### Arrays

| Chapter | What it defines |
| --- | --- |
| [Arrays](arrays.md) | `Array` and `Fixed`: element types, layout, construction, shape, indexing and slicing |
| [Arithmetic on whole arrays](array-arithmetic.md) | Operators on whole arrays, broadcasting, comparisons that give masks, and choosing elements with a mask or positions |
| [Array methods](array-methods.md) | `sum`, `min`, `max`, `mean`, `var` and `std`, whole or along an axis, `argsort`, `unique`, `dot`, and the matrix product `@` |
| [Bytes, printing and functions of arrays](array-functions.md) | `Array.frombuffer` and `a.tobytes()`, how `print` writes an array, the math functions, exact sums, `Array.interp` and random numbers |
| [Sorting, searching and distinct elements](array-order.md) | `Array.sort`, `a.sort()`, `Array.flip`, `Array.searchsorted` and `Array.unique`, with NumPy's results |
| [NumPy's functions of arrays](numpy-functions.md) | `Array.eye`, `diag`, `zeros_like`, `roll`, `gradient`, `outer`, `kron`, `bincount`, `isclose`, `sign`, `roots` and others |
| [Random numbers](random-numbers.md) | `default_rng(seed)` with NumPy's numbers for a seed: uniform, normal, exponential and Poisson numbers, whole numbers, orders and picks; `Random(seed)` with Python's own; and `Philox`, one stream for each chunk of a parallel loop |
| [Ranges and conversions of arrays](array-ranges.md) | `Array.arange` and `Array.linspace` with NumPy's bits, `Array.logspace`, `a.astype(dtype)`, and `Array.concatenate` and `Array.stack` |
| [Arrays of text](text-arrays.md) | `Array[str, 1]`: an array of strings stored end to end as Arrow stores text, built from a list, read by borrowing, looped over and copied |
| [Missing values](missing-values.md) | `Array[f64 \| None, 1]`: an array whose elements may be `None`, stored as its values and one validity bit each as Arrow stores a nullable column, built from a list, read as `T \| None`, copied, with `isna` and `notna` |
| [Comparing missing values](missing-comparisons.md) | `bids > 2.0` on an array with missing values: a mask that is `None` where the array is, as pandas compares, combined with `&`, `\|` and `~`, and used to choose rows and elements |

### DataFrames

[Tables and files](../guide/tables-and-files.md) in the guide reads a table from each kind of
file, one short program each.

| Chapter | What it defines |
| --- | --- |
| [DataFrames](dataframes.md) | `DataFrame[S]`: a table whose columns are arrays and whose column names the compiler checks, with pandas's names |
| [Sorting, grouping and joining DataFrames](dataframe-operations.md) | `sort_values`, `groupby(...).agg(...)`, `merge`, `drop_duplicates` and `concat`, with what each costs and where it differs from pandas |
| [Windows, ranks and steps of a column](column-methods.md) | `a.rolling(5).mean()`, `a.shift(1)`, `a.diff()`, `a.rank()`, `a.quantile(q)`, `a.ffill()` and the rest of the methods that walk down a column, and the same inside each group, with `transform` |
| [Missing values in a DataFrame](missing-values-in-frames.md) | A column whose field is a `T \| None`: how it is built and read, what `sort_values`, `groupby` and `merge` do with its gaps, and `dropna` and `fillna` of a frame |
| [CSV files](csv-files.md) | `DataFrame.read_csv(path)` and `df.to_csv(path)`: how each type of column reads its cells, empty cells as `None`, the keywords built, the errors, and the differences from pandas; `csv.reader`, `csv.DictReader`, `csv.writer` and `csv.DictWriter` for rows of text |
| [Parquet files](parquet-files.md) | `DataFrame.read_parquet(path)` and `df.to_parquet(path)`: which of the file's types each field reads, the codecs and encodings, the errors, the cost, and the differences from pandas |

### Mathematics

| Chapter | What it defines |
| --- | --- |
| [Physical constants and units](constants.md) | `constants`: the speed of light, the Planck constant, the electron's mass, prefixes and the size of everyday units as plain numbers, with SciPy's names |
| [Banded matrices and vibrations](banded-matrices.md) | `linalg.solve_banded`, `linalg.eigh_tridiagonal` and `linalg.eigh(a, b)`, for equations on a grid and the frequencies of masses and springs, with SciPy's names |
| [Triangles, Cholesky factors, null spaces and patterned matrices](matrix-factors.md) | `linalg.solve_triangular`, `cho_factor`, `cho_solve`, `lu`, `null_space`, `orth`, `polar`, `toeplitz`, `block_diag` and more, with SciPy's names |
| [Linear algebra and FFT](linear-algebra.md) | `linalg` and `fft`: solving systems, factoring matrices and Fourier transforms, with NumPy's names, and `LinAlgError` |
| [Cosine transforms, lengths and shifts](fourier-transforms.md) | `dct`, `dst` and their inverses, `norm=` and `n=` of a transform, `fftshift` and `next_fast_len`, with the names of `scipy.fft` |
| [Probability distributions](probability-distributions.md) | `norm`, `t`, `chi2`, `f`, `gamma`, `beta`, `binom`, `poisson` and six more of the `stats` module, with SciPy's names: densities, probabilities, their inverses and random values |
| [Statistical tests](statistical-tests.md) | `ttest_ind`, `linregress`, `pearsonr`, `f_oneway`, `mannwhitneyu`, `ks_2samp`, `shapiro`, `chi2_contingency`, `describe` and the rest of the `stats` module's tests, with SciPy's names |
| [Outliers, bins, directions and shares](sample-measures.md) | `median_abs_deviation`, `sigmaclip`, `theilslopes`, `binned_statistic`, `circmean`, `entropy`, `binomtest`, `false_discovery_control` and eight more of the `stats` module, with SciPy's names |
| [Resampling and densities](statistical-resampling.md) | `bootstrap`, `permutation_test`, `monte_carlo_test`, `gaussian_kde` and `odds_ratio` of `stats`, with SciPy's names and samples |
| [Filters](signal-filters.md) | `butter`, `iirdesign`, `firwin`, `sosfiltfilt`, `lfilter`, `freqz` and the rest of the filters of the `signal` module, with SciPy's names, and its windows |
| [Linear systems](linear-systems.md) | `TransferFunction`, `step`, `impulse`, `lsim` and `bode` of `signal`: how an oscillator, a circuit or a control loop answers |
| [Spectra and peaks](signal-spectra.md) | `welch`, `spectrogram`, `stft`, `lombscargle`, `find_peaks`, `savgol_filter`, `medfilt`, `resample`, `hilbert`, `convolve` and the rest of the `signal` module |
| [Statistics](statistics.md) | The `stats` module: `median`, `quantile`, `percentile`, `average`, `histogram`, `cov` and `corrcoef`, with NumPy's bits |
| [Special functions](special-functions.md) | The `special` module: SciPy's special functions written in Baryon, how to call them, how accurate they are against mpmath, and a table of the pages below |
| [Where the special functions are accurate](special-ranges.md) | Each special function's stated range of orders and arguments, and what it gives outside |
| [Gamma, error and distribution functions](special-gamma-functions.md) | The gamma family, the error functions, incomplete gamma and beta functions, distribution functions |
| [Bessel, Airy, Kelvin and Struve functions](special-bessel-functions.md) | Bessel functions of whole and real order and of complex argument, Airy, Kelvin and Struve functions |
| [Hypergeometric and wave functions](special-wave-functions.md) | Hypergeometric, parabolic cylinder, Mathieu and spheroidal wave functions |
| [Helpers, integrals, elliptic functions and polynomials](special-integrals-and-polynomials.md) | Everyday helpers, exponential integrals, zeta, the dilogarithm, Lambert W, elliptic integrals and functions, orthogonal polynomials, Gauss quadrature |
| [Numerical integration](integration.md) | The `integrate` module: SciPy's `quad` on finite and infinite intervals and the fixed rules `trapezoid`, `cumulative_trapezoid`, `simpson` and `romb`, with SciPy's bits |
| [Solving differential equations](differential-equations.md) | `solve_ivp`: RK45 and DOP853, tolerances, output times, dense output and events |
| [`odeint`](odeint.md) | SciPy's older solver, LSODA: its arguments, stiff equations and Jacobians with a band |
| [Interpolation](interpolation.md) | The `interpolate` module: SciPy's `CubicSpline` with its four `bc_type` names, `PchipInterpolator`, `Akima1DInterpolator` and `PPoly`, with their derivatives, antiderivatives and integrals, with SciPy's bits |
| [FITPACK splines](fitpack-splines.md) | `splrep`, `splev`, `UnivariateSpline`, `InterpolatedUnivariateSpline` and `LSQUnivariateSpline`: FITPACK's smoothing splines with SciPy's bits, their methods, the errors and the differences from SciPy |
| [Known slopes, and one polynomial through every point](interpolation-polynomials.md) | `CubicHermiteSpline`, `BarycentricInterpolator` and `KroghInterpolator` of the `interpolate` module: when to use which, how a polynomial goes wrong, and the differences from SciPy |
| [Grid interpolation](grid-interpolation.md) | `RegularGridInterpolator` and `interpn`: data on a 2-D grid interpolated linearly or by the nearest point, with SciPy's bits, the errors and the differences from SciPy |
| [Smooth curves](spline-curves.md) | `splprep`, a smooth curve through points of a plane or of space; `roots` and `solve`, where a spline takes a value; `splint`, `sproot` and `spalde`; `make_splrep` and `generate_knots` |
| [Smooth surfaces](smooth-surfaces.md) | `bisplrep` and `bisplev`, `SmoothBivariateSpline` and `LSQBivariateSpline`: a smooth surface near readings at scattered points |
| [Scattered interpolation](scattered-interpolation.md) | `griddata`, `LinearNDInterpolator`, `CloughTocher2DInterpolator` and `NearestNDInterpolator` over triangles; `RBFInterpolator`, a smooth surface through points that lie anywhere, its kernels, smoothing and cost, and the differences from SciPy |
| [Image filters and measurements](ndimage.md) | The `ndimage` module: SciPy's Gaussian, box, rank and generic filters, correlation, edges, erosion and dilation, labelling and measuring patches, distances, and spline interpolation, zooms, shifts, rotations and affine transforms of images, with SciPy's bits, the boundary modes and what differs from SciPy |
| [Triangles, hulls and distances](spatial-triangles.md) | `Delaunay`, `ConvexHull` and `Voronoi` of `spatial`, and `cdist`, `pdist` and 13 measures of `spatial.distance` |
| [Nearest neighbours](spatial.md) | The `spatial` module: SciPy's `KDTree` with `query`, `query_ball_point` and `query_pairs`, with SciPy's bits and what differs from SciPy |
| [Root finding and curve fitting](optimize.md) | The `optimize` module: SciPy's root finders, `root_scalar`, `minimize_scalar`, `minimize` by Nelder-Mead and L-BFGS-B, `curve_fit` and `least_squares` by TRF and Levenberg-Marquardt |
| [Gradients, equations and assignment](optimize-methods.md) | `minimize` by BFGS, conjugate gradients, Newton-CG and, with constraints, SLSQP, `nnls`, `root` and `fsolve` for systems of equations, and `linear_sum_assignment` |
| [Linear programs](optimize-programs.md) | `linprog` and `milp`: the least cost under limits that are sums, with whole numbers where you ask for them, their speed, and what differs from SciPy |
| [Searches of a whole box](optimize-global.md) | `differential_evolution`, `dual_annealing`, `basinhopping` and `brute` for a function with many valleys: which to use, their settings, and what differs from SciPy |
| [Fixed points, slopes by differences and rising fits](optimize-tools.md) | `fixed_point`, `approx_fprime`, `check_grad` and `isotonic_regression` of the `optimize` module, with SciPy's bits |
| [Differences from `scipy.optimize`](optimize-differences.md) | Every signature, error-handling, and measured numerical accuracy difference between `optimize` and SciPy 1.18.1 |

### Files, data and plots

| Chapter | What it defines |
| --- | --- |
| [Files and processes](files-and-processes.md) | Command-line arguments, the exit status and environment variables: `sys` and `os` |
| [Command-line tools](command-line-tools.md) | `argparse.parse_args` and options structs: a struct naming `Fields` read from the command line, with Python's help and errors, and the class functions `fields()`, `from_texts()` and `docstring()` |
| [The `subprocess` module](subprocess.md) | `subprocess.run`: running another program, its input, what it prints and its exit status |
| [Dates and times](datetime.md) | `date`, `time`, `datetime`, `timedelta` and `timezone`, read and written in any form, and when to use `astrobaryon.time` instead |
| [Clocks: `time`](time.md) | `time.perf_counter`, `time.monotonic` and `time.time`, for timing a program's phases |
| [Data files](data-files.md) | Text tables, NumPy's `.npy` files, FITS, NetCDF and HDF5, each with its Python library's names: `Array.loadtxt`, `Array.save`, `fits.getdata`, `netCDF4.Dataset` and `h5by.File` |
| [HDF5 files](hdf5-files.md) | `h5by.File`: an HDF5 file read and written with h5py's names, byte for byte as h5py writes it, with the errors, the cost and the differences from h5py |
| [Plotting](plotting.md) | The `byplot` and `ticker` modules: line, scatter, bar, histogram, image and contour plots with matplotlib's names and look, saved as SVG, PNG or PDF |
| [Laying plots out](plot-layout.md) | Axes that share a range, a plot over its residuals, units of one length, steps, bands and lines, and legends with a title and columns |
| [Plotting values over a plane](plot-fields.md) | Contours at levels you choose, colored cells with `pcolormesh`, arrows with `quiver` and the lines of a flow with `streamplot`, over 1-D axes or a grid, and their colorbars |
| [Second axes](plot-second-axes.md) | A second x or y axis on a plot with `ax.twiny(top)` and `ax.twinx(right)`, what the two axes share, and how they differ from matplotlib's |
| [Text with an arrow or a box](plot-annotations.md) | `ax.annotate` and `bbox=`: arrow and box styles, places in data, in the axes or beside a point, and how they differ from matplotlib's |
| [Formulas in labels](plot-formulas.md) | What a label may hold between dollar signs: powers, fractions, roots, Greek letters, signs and brackets, and how they differ from matplotlib's |
| [Bars, stems and boxes](plot-bars.md) | Level bars with `barh`, bars on top of others with `bottom`, numbers on bars with `bar_label`, stem plots and box plots |
| [Pies and violins](plot-pies.md) | Shares of a whole with `pie`, as a circle or a ring, and the shape of samples with `violinplot` |
| [Dates on an axis](plot-dates.md) | `plot`, `scatter` and bands against a `date` or a `datetime`, the ticks dates get, those a program chooses with `byplot.dates`, and `autofmt_xdate` |
| [Patches](plot-patches.md) | `byplot`'s shapes in data coordinates: `Circle`, `Ellipse`, `Rectangle` and `Polygon` with `add_patch`, and how they differ from matplotlib's |
| [Figures in windows](plot-windows.md) | `ax.show()`, `fig.show()` and `plt.show([first, second])`: moving and enlarging a plot with the mouse, the toolbar and the keys |
| [Plot files: SVG, PNG and PDF](plot-files.md) | What `savefig` writes for each kind of file: sizes, fonts, how text and images are stored, and how large a file gets |
| [The files under `byplot`](plotting-internals.md) | For those working on the library: the internal files that draw a plot, and what each function does |
| [Compression](compression.md) | `zlib`, `gzip`, `compression.zstd`, `bz2` and `lzma`, with Python's names, on byte arrays |
| [`lzma`](lzma.md) | xz and `.lzma` files: `lzma.decompress`, `lzma.compress` and `lzma.open` |
| [JSON](json.md) | The `json` module: `loads` and `load` into a value like Python's or straight into a program's own structs, `dumps` and `dump` with Python's bytes, and what each costs |
| [Base64](base64.md) | The `base64` module: `b64encode` and `b64decode` with `altchars` and `validate`, the URL-safe and standard pairs, base32, base32hex, base16, Ascii85, base85 and Z85, on byte arrays, with Python's bytes and messages |
| [Regular expressions](regular-expressions.md) | The `re` module: finding, replacing and splitting text by patterns, with Python's names, syntax and matches, the few differences from Python, and what a search costs |
| [Digests](hashlib.md) | The `hashlib` module: `md5`, `sha1`, `sha256` and `sha512`, with `update`, `digest`, `hexdigest` and `copy`, on byte arrays, with Python's digests |
| [XML](xml.md) | The `xml.etree.ElementTree` module: `fromstring`, `parse`, `iterparse` and `tostring`, elements with their attributes, text and children, namespaces, and the limits that protect a program from crafted files |

### Pictures and windows

All of these are previews. [Pictures and windows](../guide/pictures-and-windows.md) in the guide is
the way in.

| Chapter | What it defines |
| --- | --- |
| [Images](images.md) | The `images` module: PNG, JPEG, TIFF, GIF, WebP and older files opened, converted and saved with Pillow's names, and their pixels as arrays of `u8`, `u16` or `f32` |
| [Pillow's filters and tools](image-pillow.md) | The `images.ImageFilter`, `images.ImageOps`, `images.ImageEnhance`, `images.ImageChops` and `images.ImageStat` modules, under Pillow's names and with its results |
| [Image filters and layers](image-filters.md) | The `images.filters` and `images.layers` modules: how filters treat a picture's mode, and one picture on another through 33 blend modes |
| [Image colours](image-colors.md) | The colour adjustments of `images.filters`: levels, curves, greys, hues, tints, colour maps, and colours taken apart into another model |
| [Image blurs](image-blurs.md) | The blurs of `images.filters`, from a Gaussian to a lens, a moving camera and a mask, and the filters that work on an area: tiles of one colour, and weights of your own |
| [Image detail, edges and noise](image-detail.md) | The filters of `images.filters` that sharpen, take noise away or add it, split detail by size, and find edges, shapes and distances |
| [Image tone mapping and dithering](image-range.md) | More of `images.filters`: a wide range of brightness brought onto a screen, contrast in dark and bright parts at once, greys that tell colours apart, and few colours that look like many |
| [Bending pictures](image-distorts.md) | The filters of `images.filters` that move pixels: waves, whirls, balls and glass, the bend of a lens taken back, rings and mirrors, wind, blinds, banners and pages |
| [Pictures seen through another](image-mapping.md) | The filters of `images.filters` that press a relief into a picture, pull it about by a second one, or show a panorama as a planet or through a camera |
| [Pictures laid in pieces](image-tiles.md) | The filters of `images.filters` that lay copies of a picture beside each other, without a seam or as pieces of paper, or a picture into itself |
| [Relief, prints and tiles](image-prints.md) | The filters of `images.filters` that make a picture look hammered, engraved, printed in dots, shown on an old television or laid out of tiles |
| [Drawings and paintings from a photograph](image-paintings.md) | The filters of `images.filters` that draw a picture in ink, copy it as an old machine does, paint it in oil, lay it of paper, show it through glass bricks, paint it anew with a brush, make patches of it, or print it on canvas, cloth or ribbons |
| [Frames, wear and stencils](image-decor.md) | The filters of `images.filters` that put a border, a torn edge, round corners or film around a picture, lay fog and stains on it, age it, or cut a stencil into it or make it of chrome |
| [Pictures by depth, film strips and image maps](image-combine.md) | `depth_merge` and `filmstrip` of `images.filters`, and the `images.web` module, which writes the HTML of a picture whose parts are links |
| [Light in a photograph](image-lights.md) | The filters of `images.filters` that let light places glow or sparkle, darken the corners, or put a burst of light or a lamp in the lens into a picture |
| [Lamps, and pictures on solid bodies](image-lamps.md) | The filters of `images.filters` that hang lamps over a picture, give it a relief, a material or a mirror, and put it on a sheet in space, a ball, a box or a tin |
| [Shadows, glows and edges of a shape](image-shadows.md) | The filters of `images.filters` that cast a shadow on a wall or on the ground, draw a long one, let the edge glow, slant it under a lamp, or lift the picture as a pane of glass |
| [Image selections](image-selections.md) | The `images.selections` module: a part of a picture by shape or by colour, soft edges, and filters and layers limited to it |
| [Image layers, GIMP and Photoshop files](image-layers.md) | The rest of `images.layers`: pictures kept apart as layers and groups, with effects such as shadows, put together, and read from and written to XCF, PSD and PSB files |
| [Image editing](image-editing.md) | The `images.editing` module: a picture in layers with strokes, fills, filters, selections, undo and redo, for an image editor of your own |
| [Image text](image-text.md) | The `images.fonts` module: text written on a picture in a built-in font or one from a file, and as a path to fill or stroke |
| [Image paths](image-paths.md) | The `images.paths` and `images.vectors` modules: curves through nodes, what they fill, pens with caps, joins and dashes, and the outline of a selection as a path, paths as SVG text, and layers of a path with colours |
| [Image brushes](image-brushes.md) | The `images.brushes` module: pencil, paintbrush and eraser along a path or as a pen moves, and what pressure, speed and chance change |
| [Image symmetry](image-symmetry.md) | The `images.symmetry` module: a path mirrored, turned around a place, or side by side, for patterns |
| [Image fills](image-fills.md) | The `images.fills` module: gradients in five shapes, patterns, and filling a selection or a stroke with one or with a colour |
| [Image resources](image-resources.md) | The `images.resources` module: palettes, gradients, patterns and brushes read from GIMP's files |
| [Image retouching](image-retouch.md) | The `images.retouch` module: a part of a picture copied over another, also along a wall or a floor, blemishes healed without a seam, colour smudged, light added or taken away, and parts pushed, grown and turned |
| [Image render](image-render.md) | The `images.render`, `images.flames` and `images.figures` modules: Perlin and simplex noise, cells around random points, checkerboards, grids, ripples, the Mandelbrot and Julia sets, flames and ferns, spirograph curves and mazes |
| [Animations from pictures](image-animation.md) | The `images.animation` module: pictures that go over into each other, a title burnt in, a globe that turns, ripples and waves, for a GIF file |
| [Filters in GIMP's files](image-gimp-filters.md) | The `images.gimp_filters` module: opens files in which GIMP 3 keeps filters on layers, and uses 41 filters by GIMP's names |
| [Camera notes (Exif)](image-exif.md) | The `images.exif` module: when, how and where a photograph was taken, read, written, and the place left out |
| [Captions and copyright](image-captions.md) | The `images.captions` module: the title, author, copyright, keywords and place of a photograph, read, changed and written |
| [Size in print](image-printing.md) | The `images.printing` module: how many pixels are an inch on paper, read from files, written and kept |
| [Colour profiles](image-profiles.md) | The `images.profiles` module: what the numbers of a photograph mean as colours, turned into those of a screen and kept in files |
| [OpenEXR files](image-exr.md) | The `images.exr` module: the light, the depth and other channels that renderers and film studios keep, read, written and turned into what a screen shows |
| [Finding and measuring things in pictures](image-analysis.md) | The `images.analysis` module: scikit-image's thresholds, edges, labels, watershed, peaks, corners, contours, measurements, resizing and noise, under its names, and where each of its import lines went |
| [Moving pictures](image-transforms.md) | The `images.transforms` module: pictures and astronomical frames scaled, rotated, sheared, shifted and tilted, and what that does to stars, noise, NaN and the edge |
| [Stacking frames](image-stacking.md) | The `images.stacking` module: one deep frame of many, without the satellites and cosmic rays, and how to throw them out with few frames or many |
| [Drizzle](image-drizzle.md) | `drizzle` of `images.stacking`: shifted frames put together on a finer grid, those of a colour camera too, and when that is worth it |
| [Buttons, sliders and text fields](gui.md) | The `gui` module: controls in a window, the loop that shows them, the keyboard, and controls with the same label |
| [Windows, the mouse and the keyboard](window.md) | The `window` module: opening a window, showing pixels, and what a person does, as a list of events |

### Astronomy: places in the sky

| Chapter | What it defines |
| --- | --- |
| [Star catalogs](catalogs.md) | `Catalog` and `Catalogs` of the `astrobaryon.coordinates` module: describing a catalog file by its columns, looking names up offline in six formats, what a lookup gives, the errors and the cost |
| [Column maps for the big catalogs](catalog-maps.md) | How to write a `Catalog` map for any catalog file, and the maps and download pages for Hipparcos, Tycho-2, Gaia DR3, 2MASS, SDSS, the Yale Bright Star Catalogue and OpenNGC |
| [Angles and places on Earth](angles-and-locations.md) | `Angle`, `Longitude`, `Latitude` and `EarthLocation` of the `astrobaryon.coordinates` module: angles from text, numbers and quantities, written as AstroPy writes them, wrapping, geodetic and geocentric places on three ellipsoids, and the built-in observatory list with each site's source |
| [What sky positions, angles and times print](printing-sky-values.md) | The text `print` and f-strings write for a `SkyCoord`, an `Angle`, a `Time`, a `Distance` and an `EarthLocation`, AstroPy's, and the few places it differs |
| [Positions on the sky](sky-coordinates.md) | `SkyCoord` and the frames `ICRS`, `FK5`, `Galactic` and `BarycentricMeanEcliptic` of the `astrobaryon.coordinates` module: positions from quantities, angles or sexagesimal text, with a distance, proper motion and radial velocity, transformed between frames and into `AltAz` at a place and time with refraction and airmass, separations, position angles and space motion, AstroPy's to the last bit |
| [More sky frames](sky-frames.md) | `FK4` and `FK4NoETerms` with their E-terms and time of observation, `Supergalactic`, `BarycentricTrueEcliptic`, `HCRS`, the heliocentric and geocentric ecliptics, `PrecessedGeocentric`, `Galactocentric` and the standards of rest `LSRK`, `LSRD`, `LSR` and `GalacticLSR` for `SkyCoord`, proper motions and radial velocities in the fixed frames, the path AstroPy takes between frames and the attributes it gives each, AstroPy's to the last bit |
| [Velocities of stars](sky-velocities.md) | Proper motions and radial velocities in every fixed frame and in the Galaxy, `v_x`, `v_y` and `v_z`, and `radial_velocity_correction` for the telescope's motion, one or many, as AstroPy names them |
| [The Sun, the Moon and the planets](sky-bodies.md) | `get_body` and `get_sun`, where a body is seen from the Earth's centre or a place on it, and `get_body_barycentric` and `get_body_barycentric_posvel`, where it is and how fast it moves |
| [Many positions on the sky](sky-coordinate-arrays.md) | `SkyCoord` holding an array of positions, `SkyCoord[Array[f64, 1]]`: made from arrays by the same keywords as one position, read as `Longitude` and `Latitude` arrays, and transformed into every frame one position takes, in parallel, each element with one position's bits |
| [Faster transforms at many times](sky-interpolation.md) | `erfa_astrom=ErfaAstromInterpolator(300 * u.s)` on `SkyCoord.transform_to`: what it saves when every row has its own time, how far it moves stars, the Moon and satellites, and the paths it refuses |
| [Matching catalogs](sky-matching.md) | `match_to_catalog_sky` and `search_around_sky` of `SkyCoord` arrays and AstroPy's functions of those names: each position's nearest catalog position, or every pair within an angle, on a k-d tree searched in parallel, AstroPy's to the last bit |
| [Angles and points on the sky](sky-functions.md) | `angular_separation`, `position_angle`, `offset_by`, `get_constellation`, `cartesian_to_spherical`, `spherical_to_cartesian`, `rotation_matrix`, `golden_spiral_grid` and matching in space with `match_to_catalog_3d` and `search_around_3d`, as AstroPy names them and to its last bit |
| [Hour angles and pointing directions](sky-pointing.md) | `HADec`, the frame an equatorial mount points by, and `SkyCoord` made from azimuth and altitude or hour angle and declination, one or many, as AstroPy names them and to its last bit |
| [Apparent places and satellites](sky-of-date.md) | `TETE`, the apparent right ascension and declination of almanacs, `TEME`, the frame of satellite orbits, and `SkyCoord` made in any frame of a time from angles or from x, y and z, one or many, as AstroPy names them |
| [Offsets from a target](sky-offsets.md) | `SkyOffsetFrame`, `skyoffset_frame`, `spherical_offsets_to`, `spherical_offsets_by` and `directional_offset_by`: a frame centered on a target, for finder charts, dithers and slits, as AstroPy names them and to its last bit |
| [World coordinate systems](astrobaryon-wcs.md) | `astrobaryon.wcs`: celestial `WCS` from FITS header cards or filled in by hand, nine projections, pixel to world and back on numbers and arrays, pixel scales and areas, and what differs from AstroPy |
| [Plots with sky axes](astrobaryon-sky-axes.md) | `astrobaryon.visualization.wcsaxes`: `WCSAxes`, a plot of an image with right ascension and declination along its edges, their grid, and catalog positions on it, or of a spectrum with its wavelengths below, and what differs from AstroPy |

### Astronomy: times, units and light

| Chapter | What it defines |
| --- | --- |
| [Times and intervals](astrobaryon-time.md) | AstroBaryon's `Time` and `TimeDelta`: ISO, ISOT, JD and MJD in, UTC, TAI, TT, TDB, TCG and TCB out, arithmetic and comparisons across leap seconds, AstroPy's bits, and what differs from AstroPy |
| [Time series](astrobaryon-timeseries.md) | `astrobaryon.timeseries`: `TimeSeries.read` of a TESS or Kepler light curve into a `DataFrame` with a column of times, and `fold` and `aggregate_downsample` as functions on times and arrays, AstroPy's bits, and what differs from AstroPy |
| [Lomb-Scargle periodograms](astrobaryon-lombscargle.md) | `astrobaryon.timeseries`: `LombScargle` with AstroPy's seven methods, every normalization, the best-fit model and the false-alarm probability of a peak, `LombScargleMultiband` for several filters, and what differs from AstroPy |
| [Box least-squares periodograms](astrobaryon-bls.md) | `astrobaryon.timeseries`: `BoxLeastSquares`, the transit search by AstroPy's fast and slow methods, with the transit statistics, and what differs from AstroPy |
| [AstroPy's units](astrobaryon-units.md) | `astrobaryon.units`: every unit `astropy.units` names, `u.Mpc`, `u.solMass`, `u.mJy`, with AstroPy's names and conversion factors, and what is not in it yet |
| [The names of AstroPy's units](astrobaryon-units-names.md) | Every name of `astrobaryon.units`: 113 units, their other names, the prefixes each takes, and what each is in AstroPy's irreducible units |
| [AstroPy's constants](astrobaryon-constants.md) | `astrobaryon.constants`: every constant `astropy.constants` gives, `const.G`, `const.c`, `const.M_sun`, as quantities with AstroPy's values, and what is not in it yet |
| [Cosmology](astrobaryon-cosmology.md) | `astrobaryon.cosmology`: AstroPy's FLRW models and built-in sets such as `Planck18()`, distances, ages, volumes and densities as quantities, arrays of redshifts, `z_at_value`, AstroPy's bits, and what differs from AstroPy |
| [Fundamental astronomy](erfa.md) | `erfa`: ERFA's time scales, calendars, Earth rotation, precession, nutation and astrometry, with `pyerfa`'s names and bits, `ErfaError`, and its limits |
| [More of ERFA](erfa-further-routines.md) | The `erfa` routines the AstroBaryon prototype does not call: gnomonic projections, horizon coordinates and the parallactic angle, Galactic, FK4, FK5 and Hipparcos frames, long-term precession over ±200,000 years, the IAU 1976 and 1980 precession, nutation and sidereal time, the IAU 2000 and 2006 matrices and the abridged nutation 2000B, the CIO locator, sidereal time and celestial-to-terrestrial matrices of IAU 2000 and 2006, star places in one call, light deflection by several bodies, ecliptic coordinates, sexagesimal angles, rounded calendar dates, approximate planet positions, and the remaining vector and pv-vector helpers, with ERFA's names |
| [Earth orientation data: `astrobaryon.utils.iers`](earth-orientation.md) | UT1-UTC and polar motion from the IERS `finals2000A` table the release carries or a newer file, as AstroPy's `IERS_A` gives them, and the error for a time past the table's end |
| [JPL ephemeris files](jpl-ephemeris.md) | JPL's SPK files in AstroBaryon: the settings file's `solar_system_ephemeris` for every frame, `get_body`'s `ephemeris=`, AstroPy's bits, the limits, the cost, and where to get a file |
| [AstroBaryon's settings file](astrobaryon-settings.md) | Where the settings file is, its sections and keys for the Earth orientation table and the star catalogs, and how settings in code take precedence |

### Astronomy: FITS files and tables

| Chapter | What it defines |
| --- | --- |
| [FITS headers](fits-headers.md) | `fits.Header`: `fits.Header()`, `append`, `insert`, `remove`, `rename_keyword`, `count`, `index`, `keys`, commentary cards, `tostring` and `totextfile`; long strings on `CONTINUE` cards, HIERARCH keywords, cards that bend the standard, the errors and the differences from AstroPy |
| [Changing a FITS file in place](fits-updates.md) | `fits.open(name, mode="update")`, `hdul.flush()` and `hdul.close()`: how changes are saved, and what a crash or a full disk leaves |
| [Comparing FITS files](fits-compare.md) | `fits.FITSDiff`, `HDUDiff`, `HeaderDiff` and `printdiff`: what differs between two FITS files, HDUs or headers, with AstroPy's reports |
| [Random groups in FITS files](fits-groups.md) | `fits.GroupsHDU`, `GroupData` and `Group`: the visibilities of radio interferometers in `.uvfits` files, read and written |
| [FITS compressed images and checksums](fits-compressed.md) | Tile-compressed images read by `fits.getdata` and written by `fits.CompImageHDU` (`RICE_1`, `GZIP_1`, `GZIP_2`, `PLIO_1`, `NOCOMPRESS`, quantized floats), and the `CHECKSUM` and `DATASUM` cards, as AstroPy writes and checks them |
| [FITS binary tables](fits-tables.md) | `fits.getdata(path, ext)` into a `DataFrame`: which type codes each field reads, `TSCAL` and `TZERO`, missing values, the errors, the cost, and the differences from AstroPy |
| [Tables with units](astrobaryon-table.md) | `astrobaryon.table`: columns with units, of times and of positions in a `DataFrame`, `Table.read` and `Table.write` of ECSV, FITS, VOTable, IPAC, CDS, MRT and fixed-width files, `Table.info` for a file whose columns are not known, how a unit is converted, missing values, the errors, the cost, and what differs from AstroPy |
| [FITS tables with units](astrobaryon-table-fits.md) | FITS binary tables in `Table.read`, `Table.write` and `Table.info`: units, missing values, columns of times and which cards mark one, what is an error, the cost, and what is checked against AstroPy |
| [VOTable files](votable-files.md) | `Table.read`, `Table.write` and `Table.info` of the format of the Gaia archive and VizieR: which types and forms of rows are read, missing values, units, notes, what is written, the errors, the cost, and what differs from AstroPy |
| [IPAC and fixed-width tables](fixed-width-tables.md) | `Table.read`, `Table.write` and `Table.info` of text whose columns stand at fixed places, the format of IRSA and the NASA Exoplanet Archive among them: where a column stands, types, units, missing values, what is written, the errors, the cost, and what differs from AstroPy |
| [CDS and AAS tables](machine-readable-tables.md) | `Table.read`, `Table.write` and `Table.info` of the machine-readable tables of the CDS and the AAS journals: the byte-by-byte description, missing values, units, what is written, the errors, the cost, and what differs from AstroPy |

### Astronomy: images, models and statistics

| Chapter | What it defines |
| --- | --- |
| [Reducing camera frames](ccdproc.md) | `ccdproc`: overscan, trimming, bias, dark, flat, gain and uncertainty, many frames combined to one, cosmic rays and bad pixels, with ccdproc's names and numbers, and what differs |
| [Image cutouts and containers](astrobaryon-nddata.md) | `astrobaryon.nddata`: AstroPy's `Cutout2D`, `extract_array` and `overlap_slices`, `NDData` and `CCDData`, arithmetic with uncertainties, blocks of pixels, data quality flags, and what differs from AstroPy |
| [Image stretches and normalizations](astrobaryon-visualization.md) | `astrobaryon.visualization`: AstroPy's stretches, intervals (zscale included), `ImageNormalize`, `simple_norm` and `imshow_norm` drawn with `byplot`, colour images with `make_lupton_rgb`, histograms with fitted bins, and what differs from AstroPy |
| [Convolution with kernels](astrobaryon-convolution.md) | `astrobaryon.convolution`: `convolve` of lines and images with its boundaries and NaN interpolation, the Gaussian, box, top-hat and custom kernels, with AstroPy's bits, and what differs from AstroPy |
| [Models](astrobaryon-modeling.md) | `astrobaryon.modeling.models`: over fifty of AstroPy's models, from `Gaussian1D` and `Sersic2D` to polynomials, waves and disks, with named parameters, `fixed` and bounds, called on points, lines and grids, `evaluate` and `fit_deriv` with AstroPy's bits, and what differs from AstroPy |
| [Models that give several values](astrobaryon-transforms.md) | `astrobaryon.modeling.models`: models side by side with `&`, fed into one another with `\|`, `Rotation2D`, `AffineTransformation2D`, `Mapping` and `Identity`, the rotations on the sky, `SIP`, their inverses, `is_separable`, and what differs from AstroPy |
| [Fitting](astrobaryon-fitting.md) | `astrobaryon.modeling.fitting`: `LevMarLSQFitter`, `TRFLSQFitter`, `LinearLSQFitter`, `SimplexLSQFitter`, `DogBoxLSQFitter` and `LMLSQFitter` with `fixed` and bounds, on lines and grids, fits that drop outliers, AstroPy's results, `fit_info`, fitting a model of your own through the traits, and what differs from AstroPy |
| [Sigma clipping and robust statistics](astrobaryon-stats.md) | `astrobaryon.stats`: `sigma_clip`, `SigmaClip`, `sigma_clipped_stats`, `mad_std` and the biweight statistics, with AstroPy's bits, the two ways AstroPy clips, and what differs from AstroPy |
| [Circular statistics, Kuiper tests, resampling and count intervals](astrobaryon-stats-tests.md) | `astrobaryon.stats`: `circmean` and the other circular statistics, the Rayleigh and V tests, `kuiper` and `kuiper_two`, `bootstrap`, the jackknife, and `binom_conf_interval` and `poisson_conf_interval` with every interval, and what differs from AstroPy |
| [Comparing models, success rates, exposure and clustering](astrobaryon-stats-models.md) | `astrobaryon.stats`: the Akaike and Bayesian information criteria, `signal_to_noise_oir_ccd`, `binned_binom_proportion`, `SigmaClippedStats`, the biweight covariance and correlation, the exposure of folded phases, and `RipleysKEstimator`, and what differs from AstroPy |
| [Bayesian blocks and fitted histograms](astrobaryon-blocks.md) | `astrobaryon.stats`: `bayesian_blocks` with AstroPy's three fitness functions, and `histogram` with bins by Bayesian blocks or Knuth's, Scott's or Freedman and Diaconis's rule, and what differs from AstroPy |
| [Region files](regions.md) | `regions`: DS9's region files read into apertures and written, what a file may hold, what is left out and how that is told, and what differs from AstroPy's `regions` |

### Astronomy: Photutils

| Chapter | What it defines |
| --- | --- |
| [Photutils' aperture photometry](photutils-aperture.md) | `photutils.aperture` of Photutils-Baryon: circular, elliptical and rectangular apertures and annuli, their masks and bounding boxes, and `aperture_photometry` with errors and masks, Photutils' pixel conventions, and what differs from Photutils |
| [Photutils' aperture statistics](photutils-aperture-stats.md) | `ApertureStats` of Photutils-Baryon: the sum, value statistics, centroid, moments and shape of the pixels in each aperture, sigma clipped and with a local background, its quality flags, and what is not built yet |
| [Photutils' pill apertures](photutils-pill-apertures.md) | `PillAperture` and `PillAnnulus` of Photutils-Baryon, in pixels and on the sky: rectangles with round ends, for the trails of satellites, asteroids and badly tracked stars |
| [Photutils' polygon apertures](photutils-polygon-apertures.md) | `PolygonAperture` of Photutils-Baryon: apertures given by their corners, their area and perimeter, and how their pixels are weighed |
| [Photutils' sky apertures](photutils-sky-apertures.md) | Sky apertures of Photutils-Baryon: the seven shapes placed at `SkyCoord` positions and sized in angles, `to_pixel` and `to_sky` through a `WCS`, and what differs from Photutils |
| [Photutils' background estimation](photutils-background.md) | `photutils.background` of Photutils-Baryon: `Background2D` and its background and RMS estimators, how a background map is made, its cost, and what differs from Photutils |
| [Photutils' example images and noise](photutils-datasets.md) | `photutils.datasets` of Photutils-Baryon: the 4- and 100-Gaussian images Photutils' documentation uses, normal and Poisson noise, images simulated from tables of model parameters, and what differs from Photutils |
| [Photutils' simulated images](photutils-simulation.md) | `photutils.simulation`: random stars and galaxies drawn from distributions, `SersicSource`, blurring by a star's image, noise and a coordinate system, with Photutils 3.2.0's numbers for a seed, and what differs from it |
| [Photutils' isophotes](photutils-isophote.md) | `photutils.isophote`: `Ellipse.fit_image`, `Isophote`, `IsophoteList` and `build_ellipse_model`, with `EllipseGeometry`, `EllipseSample` and the harmonic fits they are built from, Photutils' results and errors, and what differs from Photutils |
| [Photutils' source catalog](photutils-catalog.md) | `SourceCatalog` of Photutils-Baryon: each source's centroids, shape, fluxes, Kron and flux radii, local background and quality flags, how they are measured, their cost, and what differs from Photutils |
| [Photutils' morphology and utilities](photutils-utils.md) | `photutils.morphology` and `photutils.utils`: `gini`, `data_properties`, `calc_total_error`, `circular_footprint`, `CutoutImage`, `ShepardIDWInterpolator`, `ImageDepth` and `make_random_cmap`, with Photutils' results and errors, and what differs from Photutils |
| [Photutils' radial profiles and curves of growth](photutils-profiles.md) | `photutils.profiles`: `RadialProfile`, `CurveOfGrowth`, `EllipticalCurveOfGrowth` and `EnsquaredCurveOfGrowth`, with normalization and reading a curve at a size or a size at an enclosed flux, Photutils' results and errors, and what differs from Photutils |
| [Photutils' PSF models](photutils-psf.md) | `photutils.psf`: the Gaussian, Moffat and Airy models of a star, at a point or over a pixel, `ImagePSF`, `GriddedPSFModel` and the readers of Hubble's and Webb's models, with Photutils' results and errors, and what differs from Photutils |
| [Photutils' PSF photometry](photutils-psf-photometry.md) | `photutils.psf`: `PSFPhotometry` and `IterativePSFPhotometry`, which measure stars by fitting a model to each, with `SourceGrouper` for stars that overlap, `fit_2dgaussian` and `fit_fwhm`, beside the same program in Python, and what differs from Photutils |
| [Photutils' effective PSFs](photutils-epsf.md) | `photutils.psf`: `extract_stars`, `EPSFBuilder` and `make_epsf_from_psf`, which make a model of a star's image from the stars themselves, beside the same program in Python, how close it comes to Photutils, and what differs |
| [Photutils' PSF matching](photutils-psf-matching.md) | `photutils.psf_matching`: `make_kernel` and `make_wiener_kernel` with the five windows that taper them, and `resize_psf`, with Photutils' results and errors, and what differs from Photutils |
| [Photutils' segmentation](photutils-segmentation.md) | `photutils.segmentation`: `detect_threshold`, `detect_sources`, `deblend_sources`, `SourceFinder`, `make_2dgaussian_kernel` and `SegmentationImage`, with Photutils' results and errors, and what differs from Photutils |
| [Photutils' centroids](photutils-centroids.md) | `photutils.centroids`: `centroid_com`, `centroid_quadratic`, `centroid_1dg`, `centroid_2dg`, `centroid_symmetry` and `centroid_sources`, which to use, with Photutils' results and errors, and what differs from Photutils |
| [Photutils' peak and star finding](photutils-detection.md) | `photutils.detection` of Photutils-Baryon: `find_peaks` and the `DAOStarFinder`, `IRAFStarFinder` and `StarFinder` star finders, how they find and measure, their cost, and what differs from Photutils |
| [How Photutils' classes print](photutils-printing.md) | What `print` writes for apertures, segmentation images, catalogs, finders, profiles and PSF models, Photutils' text, and the lines that differ |
| [Photutils-Baryon coverage](photutils-coverage.md) | Every public name of Photutils 3.1.1 and what Baryon has for it: mapped, not yet built with its roadmap row, or not provided and why |
| [Photutils' user guide, in Baryon](photutils-user-guide.md) | Every code example of Photutils' user guide run in both languages: how close the numbers are, the lines that read differently, and the examples left out and why |

### Astronomy: whole programs, and what of AstroPy is here

| Chapter | What it defines |
| --- | --- |
| [Moving from AstroPy](astropy-transition.md) | The transition guide: the ten changes every AstroPy user meets, the AstroPy user's table for each subpackage, and the side-by-side programs |
| [Five AstroPy data programs in Baryon](astropy-data-programs.md) | Stacking images, editing headers, fitting a spectral line, a cutout and a periodogram, in both languages, line by line |
| [Five AstroPy programs in Baryon](astropy-programs.md) | An observing plan, proper motions, a catalog match, a light curve and image cutouts as AstroPy's users write them, beside the Baryon programs that print the same, with every line that changes and why |
| [Three AstroPy table programs](astropy-table-programs.md) | Whole programs with AstroPy and with Baryon, side by side, that print the same text: a VizieR catalog cleaned and matched to Gaia, an observing log grouped by night, and a table with times and positions kept in ECSV, FITS and VOTable |
| [The Learn AstroPy tutorials in Baryon](astropy-tutorials.md) | How far each tutorial of learn.astropy.org goes, and four whole programs in both languages: a header, fits, a spectrum from picture to speed, and distance against redshift |
| [Reducing a night of frames, in Python and in Baryon](ccd-reduction-guide.md) | The two reductions of AstroPy's CCD Data Reduction Guide side by side, from raw files to a finished frame, how to go through a folder of frames, and every line that reads differently |
| [AstroPy coverage](astropy-coverage.md) | Every public name of the AstroPy 8.0.3 subpackages AstroBaryon has started and what Baryon has for it: mapped, not yet built with its roadmap row, or not provided and why |
| [AstroPy coverage: stats to wcs](astropy-coverage-stats-to-wcs.md) | The coverage list's second part: `astropy.stats`, `astropy.time`, `astropy.timeseries`, `astropy.units`, `astropy.utils.iers`, `astropy.visualization` and `astropy.wcs` |
| [AstroPy coverage: table](astropy-coverage-table.md) | The coverage list's third part: `astropy.table`, whose abilities a `DataFrame` has mostly under pandas's names |

### Python, the tool and the compiler

| Chapter | What it defines |
| --- | --- |
| [Differences from Python](differences-from-python.md) | Every place a Python programmer will be surprised, with the reason |
| [The `baryon` command](commands.md) | Every command of the `baryon` tool: what it needs, what it prints, and its exit status |
| [What works and what is coming](status.md) | Which of the above the compiler builds into a working program today, and what it still rejects |

A reader who knows Python should start with [Differences from Python](differences-from-python.md),
then read [Values and references](values-and-references.md), the one chapter with no Python
equivalent.

## Terms

These words have one meaning throughout the reference.

| Term | Meaning |
| --- | --- |
| value | A piece of data: a number, an array, a struct |
| owner | The one variable, field or element that holds a value. Every value has exactly one owner |
| place | Something that can hold a value and be written: a variable, or a path from one such as `atoms.forces[i]` |
| move | Transferring a value to a new owner. The old owner can no longer be used |
| copy | Duplicating a value, leaving the original untouched |
| borrow | Lending a value to a function for the length of one call, without moving it |
| panic | A failure that stops the program, such as an index out of range. It cannot be caught |
| compile-time value | A value the compiler knows before the program runs, such as a `Final` constant |

## Open questions

These choices are not settled. Each is a roadmap decision with an owner; until it is made, the
reference leaves the feature out.

| Question | What is missing until it is decided | Roadmap |
| --- | --- | --- |
| How user code declares a trait and how a type implements it. Decided in [decision 0031](../decisions/0031-traits-are-protocols.md) and [specified](generics.md#declaring-a-trait); it builds (roadmap 1.7.10, 1.7.12, 1.9.19) | `Dyn[Body]`, until roadmap 3.5 | D.9 |
| How to spell an enum whose variants carry data (a sum type). Decided in [decision 0032](../decisions/0032-sum-types-are-unions-of-structs.md), a union of structs, [specified](structs.md#unions-of-structs) and built (roadmap 1.7.13) | A shared method that a member gets from an embedded struct (see [What works and what is coming](status.md#types)) | D.10 |
| Whether a mutable argument is marked at the call site | No marker, per [decision 0006](../decisions/0006-parameter-passing.md) | D.3 |

## Not yet specified

These are planned and will get their sections as the work that needs them starts: column-major
array layout ([decision 0008](../decisions/0008-row-major-arrays.md) promises an opt-in), the
`stencil` loop form, `with fastmath:`, closures, generators as values, and the full method lists of the
standard library types.
