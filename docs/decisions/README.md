# Decision records

A decision record captures one choice that is hard to reverse or that affects more than one crate:
what was decided, why, and what it costs. A record starts as `Proposed` and becomes `Accepted` or
`Rejected` when the project owner decides. Records are never edited after acceptance except to
change their status; a new record supersedes an old one.

## Format

Name the file `NNNN-short-title.md`, numbered in order, and use this outline:

```markdown
# NNNN. Title

Status: Proposed | Accepted | Rejected | Superseded by NNNN
Date: YYYY-MM-DD
Roadmap: the ROADMAP.md item IDs this record settles, if any

## Context

The problem and the forces at play.

## Decision

What we will do.

## Consequences

What becomes easier, what becomes harder, and what we give up.
```

## Index

| Record | Status |
| --- | --- |
| [0001. Modular crate architecture with enforced dependency rules](0001-modular-crate-architecture.md) | Accepted |
| [0002. The roadmap is the source of truth for project management](0002-roadmap-source-of-truth.md) | Accepted |
| [0003. A C++ and Fortran baseline suite in `bench/`, run by a Rust harness](0003-benchmark-suite.md) | Accepted |
| [0004. Every source file is valid Python syntax](0004-python-syntax.md) | Accepted |
| [0005. Errors use Python's `raise` and `try`, compiled to plain error returns](0005-error-handling.md) | Accepted |
| [0006. Parameters are read-only borrows unless marked `InOut` or `Owned`](0006-parameter-passing.md) | Accepted |
| [0007. One array family: `Array` on the heap, `Fixed` inline](0007-array-types.md) | Accepted |
| [0008. Arrays are row-major by default](0008-row-major-arrays.md) | Accepted |
| [0009. Numbers mix the way Python's do, within one width](0009-number-mixing.md) | Superseded by 0014 |
| [0010. Bounds checks stay on in release builds](0010-bounds-checks.md) | Accepted |
| [0011. `simd` loops are a checked request, not an unchecked promise](0011-checked-simd.md) | Accepted |
| [0012. No foreign function interface before Phase 4](0012-no-ffi-in-mvp.md) | Accepted |
| [0013. Parallel loops may add into shared arrays they declare with `accumulate=`](0013-parallel-accumulation.md) | Accepted |
| [0014. Numbers mix the way Python's do, and conversions are calls](0014-number-conversions-are-calls.md) | Accepted |
| [0015. Classes have no inheritance](0015-no-class-inheritance.md) | Accepted |
| [0016. Incremental queries run on the `salsa` crate](0016-salsa-query-engine.md) | Accepted |
| [0017. `@layout("C")` pins a struct's layout and silences the padding warning](0017-layout-decorator.md) | Accepted |
| [0018. The mid-level IR is basic blocks over typed locals and places](0018-mid-level-ir.md) | Accepted |
| [0019. The language server is `baryon lsp`, speaking the protocol over `serde_json`](0019-language-server-protocol.md) | Accepted |
| [0020. The first LLVM backend writes textual IR and hands it to `clang`](0020-llvm-backend-emits-text.md) | Accepted |
| [0021. The runtime is one Rust crate of its own kind, the only one outside a backend allowed `unsafe`](0021-runtime-crate-and-unsafe-code.md) | Accepted |
| [0022. A `str` is a pointer and a length, and a literal is never copied](0022-str-values.md) | Accepted |
| [0023. The language is named Baryon, its files end in `.byn`, and its tool is `baryon`](0023-language-name-baryon.md) | Accepted |
| [0024. Accumulated arrays compile to an `Accumulate` statement over lazily made private blocks](0024-compiling-accumulated-arrays.md) | Accepted |
| [0025. The VS Code extension lives in `editors/vscode/` and highlights with Python's grammar](0025-vscode-extension.md) | Accepted |
| [0026. A function passed as an argument is a compile-time argument, compiled once per function](0026-functions-as-arguments.md) | Accepted, amended 2026-11-19, 2026-12-20 and 2026-12-23 |
| [0027. When a default parameter value is evaluated](0027-default-parameter-evaluation.md) | Accepted |
| [0028. `random.Philox` gives the same numbers as NumPy's Philox, and the compiler builds it in](0028-philox-random-numbers.md) | Accepted, amended 2026-12-24 |
| [0029. The runtime keeps the standard library; programs drop unused code, not `std`](0029-runtime-size.md) | Accepted |
| [0030. Integer overflow panics in debug builds and wraps in release builds](0030-integer-overflow.md) | Accepted |
| [0031. A trait is a `Protocol` class, and a type implements it by naming it as a base](0031-traits-are-protocols.md) | Accepted |
| [0032. A value that is one of several kinds is a union of structs, taken apart with `match`](0032-sum-types-are-unions-of-structs.md) | Accepted |
| [0033. `print` writes an array as NumPy does](0033-printing-arrays.md) | Accepted |
| [0034. `raise ... from` is rejected; a cause is kept in a field](0034-no-error-chaining.md) | Accepted |
| [0035. `dict` is Python's dict, with keys that compare exactly](0035-dict.md) | Accepted, amended 2026-12-23 |
| [0036. Files and processes use Python's names, built natively in the runtime](0036-files-and-processes.md) | Accepted |
| [0037. `int(text)` and `float(text)` raise a built-in `ValueError`](0037-reading-numbers-from-text.md) | Accepted |
| [0038. Standard-library classes are Baryon source shipped inside the compiler](0038-standard-library-in-baryon.md) | Accepted |
| [0039. AstroBaryon keeps AstroPy's names](0039-astrobaryon-keeps-astropy-names.md) | Accepted |
| [0040. `linalg` and `fft` follow NumPy and are written in Baryon](0040-linear-algebra-and-fft.md) | Accepted |
| [0041. A sum of a whole-array expression is computed one pairwise leaf at a time](0041-one-pass-reductions.md) | Accepted, amended 2026-11-19 and 2026-12-23 |
| [0042. Statistics keep NumPy's names and bits, and its functions live in `stats`](0042-statistics.md) | Accepted |
| [0043. Text tables and `.npy` files are read and written with NumPy's names, as `Array` functions](0043-array-data-files.md) | Accepted |
| [0044. FITS images and headers are read and written with AstroPy's names, in a `fits` module](0044-fits-images-and-headers.md) | Accepted |
| [0045. A `DataFrame` has a schema the compiler checks, columns that are arrays, and pandas's names](0045-dataframe.md) | Accepted, amended 2026-11-19 and 2026-12-24 |
| [0046. Plots are drawn with matplotlib's object-oriented names, in a `byplot` module, to SVG first](0046-plotting.md) | Accepted, amended twice on 2026-11-13, on 2026-12-23 and on 2026-12-24 |
| [0047. NetCDF classic files are read and written with netCDF4's names](0047-netcdf-classic-files.md) | Accepted |
| [0048. Debug builds compile fast and run unoptimized; Cranelift must earn its place](0048-debug-builds-compile-fast.md) | Accepted |
| [0049. Compression keeps Python's module names, works on byte arrays, and raises `OSError`](0049-compression.md) | Accepted |
| [0050. Incremental builds: keep the compiler running rather than cache object files on disk](0050-incremental-builds.md) | Accepted |
| [0051. Double-double floats are an `f64x2` struct in `math`, with methods until operators exist](0051-double-double-floats.md) | Accepted |
| [0052. HDF5 files are read with h5py's names](0052-hdf5-files.md) | Accepted, amended 2026-11-13 and 2026-11-14 |
| [0053. `with` and `for` work on any class with Python's dunder methods](0053-with-and-for-on-user-classes.md) | Accepted |
| [0054. The libraries adapted from SciPy are top-level modules named as SciPy's submodules](0054-scipy-module-names.md) | Accepted |
| [0055. Baryon is licensed Apache-2.0 OR MIT](0055-dual-license.md) | Accepted |
| [0056. C++ interop is a C-shaped subset](0056-cpp-interop-is-a-c-shaped-subset.md) | Accepted |
| [0057. The VS Code extension stays a `.vsix` file for now](0057-vscode-extension-stays-a-vsix.md) | Accepted |
| [0058. User types define operators with Python's dunder methods](0058-operators-are-dunder-methods.md) | Accepted |
| [0059. Physical units are checked at compile time first, with a run-time unit later](0059-units-compile-time-first.md) | Accepted |
| [0060. Networking takes its TLS from the operating system](0060-tls-from-the-operating-system.md) | Accepted |
| [0061. AstroBaryon ships in the standard distribution until a package registry exists](0061-astrobaryon-ships-with-baryon.md) | Accepted |
| [0062. A standard-library module re-exports a name with `from x import name as name`](0062-standard-library-reexports.md) | Accepted |
| [0063. A class's `__del__` runs when its value is dropped](0063-drop-hooks.md) | Accepted |
| [0064. Bytes become text by UTF-8: `str.encode`, `Array.decode` and compressed text files](0064-utf-8-text-from-bytes.md) | Accepted |
| [0065. `integrate` keeps SciPy's calls, with a generic state and `method=` chosen when compiling](0065-integrate-api.md) | Accepted |
| [0066. Converting to a type parameter, and type arguments on a constructor](0066-converting-to-and-naming-type-parameters.md) | Accepted |
| [0067. Library functions may share a name, chosen by argument type](0067-library-overloading.md) | Accepted |
| [0068. A struct may define `__init__`, which builds it from other arguments](0068-struct-init.md) | Accepted |
| [0069. `interpolate` keeps SciPy's names, with scalar calls, 2-D grids and panics for bad input](0069-interpolate-api.md) | Accepted |
| [0070. Baryon's logo is the Kanizsa B in brass on forest green](0070-baryon-logo.md) | Accepted |
| [0071. `optimize` keeps SciPy's names, root finders first, with `curve_fit`'s model taking numbers or an array](0071-optimize-api.md) | Accepted |
| [0072. The standard library declares the functions the runtime implements, with `@builtin`](0072-builtin-declarations.md) | Accepted |
| [0073. Math functions and `abs` take arrays, and `@elementwise` marks library functions that do](0073-elementwise-functions.md) | Accepted |
| [0074. `.T` and `reshape` give views of the array, under the rules slices follow](0074-transpose-and-reshape-views.md) | Accepted |
| [0075. A place a call changes or moves is not used elsewhere in the same statement](0075-statement-level-exclusivity.md) | Accepted |
| [0076. A struct may hold itself through a `list`, a `dict` or `T \| None`, never by value](0076-structs-that-hold-themselves.md) | Accepted |
| [0077. A `Callable` writes its parameters' modes as a `def` does, and they are part of its type](0077-callable-modes.md) | Accepted |
| [0078. Units are written as AstroPy writes them, and the unit is part of the type](0078-units-syntax.md) | Accepted |
| [0079. FITS binary tables are read into a `DataFrame` by `fits.getdata`, typed by the context](0079-fits-binary-tables-read-into-frames.md) | Accepted |
| [0080. A program looks a name up offline in catalogs it describes, kept in a `Catalogs` value](0080-offline-catalog-lookup.md) | Accepted |
| [0081. How a struct's operators are found: reflected, in-place, comparison, per operand type](0081-operator-rules.md) | Accepted |
| [0082. Warnings follow Python's `warnings` module, with compile-time deprecations](0082-warnings.md) | Accepted |
| [0083. A struct's `@property` is a read-only computed attribute](0083-read-only-properties.md) | Accepted |
| [0084. A `Time` holds one time or many, chosen at compile time from what it is built from](0084-one-time-or-many.md) | Accepted |
| [0085. A top-level `data/` folder holds downloadable data that is not in the release](0085-data-folder-outside-the-release.md) | Accepted |
| [0086. A struct's methods and `__init__` may share a name, chosen by argument type](0086-method-overloads.md) | Accepted |
| [0087. A struct's `__init__`, methods and properties may be written for one receiver type](0087-methods-for-one-receiver-type.md) | Accepted |
| [0088. GPU arrays run on Metal and CUDA first, then Vulkan, chosen automatically by default](0088-gpu-backends.md) | Rejected |
| [0089. The standard library may call system and GPU vendor libraries, hidden from users](0089-system-libraries-hidden-from-users.md) | Accepted |
| [0090. A generic `Copy` struct copies for the type arguments that make every field a copy type](0090-generic-copy-structs.md) | Accepted |
| [0091. A generic class names its default type arguments with `@default_types`](0091-default-type-arguments.md) | Accepted |
| [0092. The standard library may pass a generic function as a value, its type arguments written](0092-generic-functions-as-values.md) | Accepted |
| [0093. GPU arrays: Vulkan first, then Metal, then CUDA, on a device array type with visible copies](0093-gpu-backends-and-device-arrays.md) | Accepted |
| [0094. A unit conversion may go through AstroPy's equivalencies, checked when it runs](0094-unit-equivalencies.md) | Accepted |
| [0095. A function a call receives can be handed on to a function value and its extra arguments](0095-functions-handed-on-to-function-values.md) | Accepted |
| [0096. The `Fields` trait: a struct a library can read field by field, and `argparse`'s options struct](0096-fields-trait-and-options-structs.md) | Accepted |
| [0097. A struct field may have a default, as a dataclass field does](0097-struct-field-defaults.md) | Accepted |
| [0098. A property may raise, and reading it follows a call's rules](0098-properties-that-raise.md) | Accepted |
| [0099. A `prange` loop over device arrays runs on the GPU, under six rules](0099-parallel-loops-on-a-gpu.md) | Accepted |
| [0100. A frame's columns may have units, be times and be sky positions, and `Table` reads and writes them](0100-frames-with-units-times-and-positions.md) | Accepted |
| [0101. How a class defines indexing, membership and length](0101-indexing-on-user-classes.md) | Accepted |
| [0102. The image library is `images`, with Pillow's names](0102-image-library-named-images.md) | Accepted |
| [0103. The maths functions of GPU loops are one library file, written in Baryon](0103-maths-functions-for-gpu-loops.md) | Accepted |
| [0105. A program that builds with 1.0.0 keeps building through every 1.x release](0105-what-1-0-0-promises.md) | Accepted |
| [0106. Baryon draws its buttons, menus and fields itself](0106-baryon-draws-its-controls.md) | Accepted |
| [0107. A program asks its controls what happened, and no control stores a function](0107-a-program-asks-its-controls.md) | Accepted |
| [0108. A class's `__str__` and `__repr__` say how `print` writes it](0108-a-class-writes-itself.md) | Accepted |
| [0109. scikit-image's functions are in one module, `images.analysis`](0109-scikit-image-functions-in-one-module.md) | Accepted while the image library is a preview |
| [0110. What `json.loads` gives](0110-what-json-loads-gives.md) | Accepted |
| [0112. A list of numbers times a unit is an array with that unit](0112-a-list-beside-a-unit.md) | Accepted |
| [0113. `_` holds nothing: it takes any value and cannot be read](0113-underscore-holds-nothing.md) | Accepted |
| [0115. `signal` follows `scipy.signal`](0115-signal-follows-scipy.md) | Accepted |
| [0116. Baryon ships `ccdproc`, with ccdproc's names](0116-ccdproc.md) | Accepted |
| [0117. A call follows `/` and `*` in a function's parameters](0117-parameters-passed-in-one-way.md) | Accepted |
| [0118. A tuple never changes](0118-tuples-never-change.md) | Accepted |
| [0119. A magnitude carries the unit its flux is in, `mag(AB)` or `mag(ct / s)`](0119-magnitudes-of-a-physical-unit.md) | Accepted |
| [0120. `baryon run` keeps the programs it builds](0120-run-keeps-programs.md) | Accepted |
| [0122. The sum of integers narrower than 64 bits is a 64-bit integer](0122-sums-of-narrow-integers.md) | Accepted |
| [0123. A library function takes the arguments after one it leaves out by name only](0123-arguments-after-a-left-out-one.md) | Accepted |
| [0125. A `@cached_property` keeps the value of its first read](0125-properties-that-keep-their-first-value.md) | Accepted |
| [0126. A program may keep large arrays on disk when it asks to](0126-large-arrays-on-disk.md) | Accepted |
