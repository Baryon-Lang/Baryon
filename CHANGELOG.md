# Release notes

What each release of Baryon holds, newest first. A release is a tag on `main`; nothing is
published to a package registry yet. Releases are cut from what `main` holds every two weeks.
0.5.0, the AstroBaryon prototype, ships when that prototype is usable; until then each release is
a 0.4.x and may carry new features as well as fixes (the chief designer, 2026-12-08).
[`ROADMAP.md`](ROADMAP.md#releases) tracks the steps of the release in progress.

## Unreleased

Changes merged since 0.4.0. They become the notes of 0.4.1.

- Fixed: a value moved in a statement while a display made from it is held, as in
  `eat(xs, look([xs]))` or `df.assign(a=arr, b=f([arr]))`, is a compile error; both owned the
  same value and freed it twice (roadmap 1.9.1195).
- Fixed: a variable checked for `None` can be bound to its own field again, `cur = cur.next`,
  so walking a linked list with `while cur is not None:` builds; it was refused as a use of
  `cur` after the move of `cur.next` took all of it (roadmap 1.9.481).
- Fixed: `d.setdefault`, `os.getenv`, `os.environ.get` and `df.assign` check their arguments as
  one call's, so a default or a column value that moves a field of a narrowed `n` beside
  another argument reading `n`, `d.setdefault(n.tag, n.name if flag() else "x")`, is a compile
  error; the default freed `n` before the key was read (roadmap 1.9.1191).
- Fixed: a comprehension among a built-in's arguments before a later call runs its loop,
  `print([7 // x for x in xs], save(1))`; its element was computed once, before the loop, giving
  `[0, 0, 0]` in a debug build and stopping a release build (roadmap 1.9.480).
- Fixed: every operation and comparison among a built-in's arguments panics before a call
  written after it runs, as in Python and in 0.4.0: whole-array `//` and `%` by zero, arrays of
  different lengths, a negative integer exponent, and overflow in a debug build;
  `print(ia // iz, save(1))` ran `save` first. A conditional, `and`, `or` or comprehension
  there keeps its guard: `print(7 // zero if zero != 0 else 0, save(1))` panicked (roadmap
  1.9.479).
- Fixed: `-MIN` of a `Final` holding `i64`'s smallest value is computed where it stands, so a
  debug build panics with ``integer overflow in `-` ``; it was folded to `2**63` and built as
  `MIN`, so `xs[::(-MIN)]` read past an empty list, `a[2:2:(-MIN)] = 1.0` wrote past an array
  and `range(0, 10, -MIN)` never ended. A constant `MIN % -1` is `0`, as in Python, so an
  `unchecked` index written with it is checked like any other (roadmap 1.9.1189).
- Fixed: a `prange` or `simd` loop that wrote one FITS header, `hdr[f"K{i}"] = v`, or one
  HDF5 file, `hf.attrs[k] = v` or `hf["g"].create_dataset(...)`, from every iteration built,
  and the iterations corrupted it at once; it is now a compile error, as for any shared write
  (roadmap 1.9.1190).
- Fixed: a loop in a `prange` body over an element of a shared array of the program's own
  iterators, `for x in iters[i]:`, lost every change the iterators made to themselves, or made
  them through a read-only pointer; the changes are now kept (roadmap 1.9.1192).
- Fixed: a view of a shared array written whole in a `prange` or `simd` loop,
  `change(a.reshape(m, k))` or `a.reshape(m, k).fill(x)`, built, and the iterations raced or
  lost their writes; it is now a compile error, as `change(a.T)` is (roadmap 1.9.1193).
- Fixed: a field moved out of an optional narrowed inside one expression, `Pair(m.a if m is not
  None else "x", m.b if m is not None else "y")`, `take_two(...)` the same way, or a store or
  display that moves `m.a if ...` beside another read of `m`, is a compile error, as it is
  after `if m is not None:`; the move took the whole value, which the program then freed twice
  or read after freeing (roadmap 1.9.1188).
- Fixed: `d.get(key, default)` and `d.pop(key, default)` also check the dict itself beside the
  default, so `n.d.get("k", n.name)` on a narrowed `n` is a compile error; the default freed `n`
  before the lookup read `n.d` (roadmap 1.9.1187).
- Fixed: an index, a key or an integer division among a built-in's arguments panics before a
  call written after it runs, as in Python and in 0.4.0; `print(prices["b"], save(1))` ran
  `save` first (roadmap 1.9.478).
- Fixed: a negative constant index written with `//`, `%` or `**`, `a[-7 // 2]`, or a `Final`
  named through its module, `a[consts.NEG]`, counts from the end as the checker counts it; an
  unchecked one read and wrote before the array, a checked one panicked (roadmap 1.9.473).
- Fixed: `append` on an element or a dict entry finds its list before it moves the value, as
  Python computes the receiver first; `xs[n.idx].append(n.name)` on a narrowed `n` read `n.idx`
  after the move had freed `n` (roadmap 1.9.1184).
- Fixed: `d.get(key, default)` and `d.pop(key, default)` check the key and the default as one
  call's arguments, so a default that moves a field of a narrowed variable the key reads,
  `d.get(n.tag, n.name)`, is a compile error; it freed the value before the lookup read the key
  (roadmap 1.9.1181).
- Fixed: an HDF5 file whose version 2 object header gives a size near the largest address
  stopped the program with SIGABRT, even inside `try ... except OSError`; it now raises
  `OSError`, as other damaged files do (roadmap 1.9.1186).
- Fixed: an `f32` in an f-string with no presentation letter, `f"{x}"` or `f"{x:>14}"`, and
  each part of a `complex64` in `print` or an f-string, were placed by the `f64` rule, so
  `f32(2147483648.0)` wrote `2147483600.0`, with digits the value does not hold; they are now
  placed as `print` places an `f32`, `2.1474836e+09` (roadmap 1.9.477).
- Fixed: a store into an array slice or row, `a[start():stop()] = value()`, computed its bounds
  before its value; the value now comes first, as Python computes it (roadmap 1.9.468).
- Fixed: a `for` target in a `prange` body that writes an element of a shared array, `for
  f[i] in values:`, lost every write (roadmap 1.9.469).
- Fixed: an integer literal in a generic function, `value + 300` or a default `k: T = 300`,
  kept only its low bits at a narrow instance, so `value + 300` at `u8` gave `45`; it now
  converts as `T(300)` does and panics, "the value does not fit in `u8`" (roadmap 1.9.475).
- Fixed: `//=` and `%=` on a type parameter divided without the divisor check, so a zero
  divisor killed the program with SIGFPE; they are now refused, as `//` and `%` are, and so is
  `/=` under `Number` (roadmap 1.9.476).
- Fixed: a hexadecimal, octal or binary literal used as a complex number, `z + 0x10`, was `0`
  (roadmap 1.9.474).
- Fixed: the integer part of a float array expression was computed in floats, so `half + (big
  - k)` lost bits, `half + c % 2` took a float remainder and `half + 5 // zero` gave `inf`
  instead of panicking, in arrays, views, `Fixed` matrices, frame columns, in-place operators
  and arrays with missing values alike; and `math.sqrt(math.floor(values))` lost the panic on
  NaN when its reader had no elements (roadmap 1.9.471, 1.9.472).
- Fixed: a `prange` body that changed a shared value with a built-in method, `xss[i].pop()`,
  `ds[i].clear()` or `ds[i].setdefault(k, v)`, received it read-only and wrote through it,
  which optimisation may miscompile; it now receives it to change (roadmap 1.9.470).
- Fixed: a function that changes a `Copy` parameter it borrows, beside enough checks, or a
  `prange` body that changes a shared value, could stop the build with clang's "'%c1' is not a
  basic block": the parameter's copy and a block shared a name (roadmap 1.9.860, 1.9.1033).
- Fixed: after an `Owned` argument moved a field of a narrowed optional, `foo(n.name, ...)`, a
  later argument that read the variable in a key, index, slice or view argument, `d[n.name]`,
  read freed memory; and a field moved into a display, `[n.name, "x"][1]`, beside another use
  of the variable in the statement, `foo(n.tag, ...)` or `df.fillna({"b": n.tag, "a": ...})`,
  freed it before that use, also when a conditional picks the field, `xs[n.i:n.j] = [n.name if
  flag else "x"]`. Both are now compile errors (roadmap 1.9.1180, 1.9.1182, 1.9.1183, 1.9.1185).
- Fixed: `header[take(s)] = value()` on a FITS header and `f.attrs[take(s)] = value()` on an
  HDF5 file computed the key before the value, so when the value raised, the handler freed
  `s` a second time. The value is now computed first, as Python does (roadmap 1.9.1179).
- Fixed: a library's subscript that raises, such as `f["missing"]` on an HDF5 file or
  `hdr["KEY"]` on a FITS header, runs in its place among a built-in's arguments, before a
  later argument that moves a value, so the handler no longer frees that value twice (roadmap
  1.9.1178).
- Fixed: a struct's operator that raises, such as `r1 + r2` calling `__add__`, runs in its
  place among a built-in's arguments, before a later argument that moves a value, so the
  handler no longer frees that value twice (roadmap 1.9.1177).
- Fixed: arguments given by keyword to `DataFrame.read_csv` (`na_values`, `skiprows`, `nrows`)
  are computed in the order they are written, so a handler of one's error no longer frees a
  value that a later one moved (roadmap 1.9.1175).
- Fixed: arguments given by keyword to `complex`, `round`, `Array.clip`, `create_dataset`,
  `Array.savetxt`, `Array.save`, `Array.fromfile` and `Array.frombuffer` are checked in the
  order they are written, the order the call computes them, so a variable moved by one is moved
  for a handler of a later one's error (roadmap 1.9.1172, 1.9.1173).
- Fixed: moving another field of a variable narrowed from `None` inside a loop over one of its
  fields, `z = ob.ys` in `for v in ob.xs:`, is a compile error; it freed the list the loop
  walked. A move in a `while` condition now counts after the loop even when the body always
  returns (roadmap 1.9.1167, 1.9.1168).
- Fixed: a `with` block binding its value to an `InOut` parameter, `with open(path) as f:` in a
  function taking `f: InOut[File]`, freed the caller's value at the block's end when the end
  consumes it, and the caller freed it again. It is now a compile error; a manager whose
  `__exit__` leaves the value is still allowed (roadmap 1.9.1170).
- Fixed: an `InOut` parameter as the target of a loop over computed text, `for c in "a" + s:`,
  kept a character pointing into text the loop freed; it now gets a copy (roadmap 1.9.1171).
- Fixed: `var[:] = values` on a NetCDF variable passed the checks every other store gets: it
  wrote through a read-only `Variable` or `Dataset` parameter, and every iteration of a
  `prange` loop could write the same file. Both are now compile errors (roadmap 1.9.1165).
- Fixed: `f.attrs[name] = take(s)` and a FITS `header[key] = take(s)` checked the value twice
  and reported `s` as read after its own move; the value is checked once (roadmap 1.9.1166).
  So are the arguments of `header.get(key, take(s))` and `setncattr(name, take(s))`, in the
  order the call computes them (roadmap 1.9.1169).
- Fixed: an argument computed from a narrowed optional, `ob.b + "x"`, after an earlier `Owned`
  argument moved a field of it, `foo(ob.a, ob.b + "x")`, read the value the move freed. It is
  now a compile error; compute the value before the call (roadmap 1.9.1176).
- Fixed: a `case` guard may not move the `match` subject into a tuple it only indexes,
  `case 1 if (n, 1)[1] == 0:`, nor move another field of a narrowed variable the subject is
  in; both freed the subject before the later cases read it (roadmap 1.9.1163, 1.9.1164).
- Fixed: setting a field of `self` again inside `__init__` while a loop goes over it,
  `for ch in self.text: self.text = "z"`, is a compile error, as on any variable; it freed what
  the loop was reading (roadmap 1.9.1161).
- Fixed: a bare `raise` inside a loop, re-raising the error of an `except` around the loop
  that a `try` inside the loop caught, raised the freed error again on the next pass. It is now
  a compile error (roadmap 1.9.1174).
- Fixed: a tab in an HDF5 or NetCDF name or text, as `f.attrs["k\tstr\tx"] = 42`, split it
  into extra fields between the module and the runtime: the file stored the wrong attribute, a
  dataset of the wrong type, or failed to write, and a file holding such a name read wrongly.
  Every name and text now stays whole, commas and `%` included (roadmap 1.9.1162).
- Changed: `minimize(method="L-BFGS-B")` reports failure, status 3, on a NaN objective, a NaN
  line-search step or a NaN trial point, where SciPy reports success; an objective that falls
  to `-inf` ends as in SciPy. `least_squares(method="trf")` stops with status -3 when residuals
  that are not finite shrink its step to nothing, or when a trial point holding a NaN gives
  finite residuals, where SciPy may report success (roadmap 1.9.1108, 1.9.1116).
- Changed: `least_squares(method="trf")` raises `ValueError` when a robust loss overflows for
  finite residuals, where it returned a status computed from a NaN or infinite cost (roadmap
  1.9.1117).
- Changed: `minimize(method="L-BFGS-B")` raises `ValueError` for an `eps` that is NaN or
  infinite; SciPy reports a false success at `x0` (roadmap 1.9.1109).
- Fixed: `least_squares(method="trf")` stalled at the start when a singular value passed about
  5.6e51, as SciPy does; it converges (roadmap 1.9.1115).
- Fixed: `least_squares(method="trf")` with a start on bounds near the largest `f64` answered at
  an infinity, as SciPy does; it stays finite and inside the bounds (roadmap 1.9.1114).
- Changed: `minimize(method="L-BFGS-B")` raises `ValueError` for a lower bound of `inf` or an
  upper bound of `-inf`; before, the finite-difference path moved a fixed coordinate off its
  bound (roadmap 1.9.1107).
- Fixed: `fits.writeto` of a frame with a column name past 68 characters ran until memory ran
  out or wrote a corrupt file, and one with a name that is not ASCII wrote a corrupt file; both
  raise `ValueError` (roadmap 1.9.1111, 1.9.1112).
- Changed: `Angle("nan", "deg")` and `Angle("inf", "deg")`, a `Time` of a NaN or infinite
  Julian date, and a catalog cell with minutes or seconds outside [0, 60] raise `ValueError`,
  as AstroPy does; they were read as NaN, infinity or carried minutes (roadmap 1.9.1122,
  1.9.1124, 1.9.1125).
- Fixed: a convolution kernel sampled at one oversampled point was NaN; it is `[1.]`, as in
  AstroPy (roadmap 1.9.1118).
- Changed: a convolution kernel of width, standard deviation or radius 0 raises `ValueError`
  instead of giving weights of NaN or 0 (roadmap 1.9.1119).
- Fixed: a property read, `b.key`, counts as a use of all of `b`, as a method call does, so a
  statement or a `prange` body that also moves, changes or writes a field of `b` is an error,
  and a conditional argument with a property branch is built where it stands. Before, the
  getter could read memory a move had freed, or race with the loop (roadmap 1.9.1099, 1.9.1101,
  1.9.1102).
- Fixed: an element or a field as the target of a loop over computed text, `for xs[0] in
  a + b:`, kept a character pointing into text the loop freed; it now gets a copy (roadmap
  1.9.1103).
- Fixed: built-in calls, methods, slices, comparisons and keyword arguments compute their
  arguments left to right, as written and as Python does; an assignment computes its value
  before its target. Before, lowering and the checker each kept their own order in places, so
  a value moved by a later argument could be read or freed again after an earlier one raised.
  A Valgrind sweep runs every such form (roadmap 1.9.1135 to 1.9.1143, 1.9.1145).
- Changed: `os.getenv(name, default)` and `os.environ.get(name, default)` move their default,
  as `dict.get` does; pass `s.copy()` to keep using `s` (roadmap 1.9.1144).
- Fixed: `createVariable` given `datatype=` before `varname=` swapped the two (roadmap
  1.9.1145).
- Fixed: a union met a trait bound whose required trait has a method taking or returning
  `Self`, and the program read one member as another; it is now an error (roadmap 1.9.1147).
- Fixed: `h5by.File(path, "w")` computed its path twice (roadmap 1.9.867).
- Fixed: `fillna` with a text read from a field of a narrowed optional struct freed the text
  twice (roadmap 1.9.1149).
- Fixed: `str.replace` given `new=` before `old=` computed `old` first; a value it moved was
  freed again when `new` raised (roadmap 1.9.1154).
- Fixed: `d[n.name] = n` after `if n is not None:` read the key from freed memory. A
  statement with no call reads the key first; with a call, a key or index that reads the moved
  narrowed variable is now an error (roadmap 1.9.1152).
- Fixed: a `case` guard that moved the `match` subject into a list a read-only call takes,
  `if len([u]) == 0:`, freed it before the later cases read it; it is now an error (roadmap
  1.9.1158).

- Added: `optimize.least_squares` now defaults to SciPy's Trust Region Reflective solver
  (`method="trf"`) with optional box `bounds=(lb, ub)` (including `-inf`/`inf` and length-1
  broadcast), `x_scale` scaling, `loss` functions (`"linear"`, `"soft_l1"`, `"huber"`,
  `"cauchy"`, `"arctan"`) with `f_scale`, bounds-aware 2-point finite differences, analytic
  `jac`, `None` individual tolerances, and `tr_solver="exact"` (roadmap 3.20.6).
- Added: [`RectBivariateSpline`](docs/reference/fitpack-splines.md#rectbivariatespline) in
  `interpolate` fits interpolating (`s = 0`) bivariate B-splines of degrees `kx, ky` in 1 to 5 on
  a rectangular grid `(x, y, z)` via FITPACK's `regrid` / `fpgrre` and evaluates values,
  partial derivatives (`dx`, `dy`), and double integrals (`integral`) via `fpbisp` / `pardtc` /
  `dblint`, with SciPy 1.18.1's bits on Linux x86_64. Calling the object directly takes scalar
  `(x, y)` while overloaded `ev` handles scalar, 1-D and 2-D coordinates with NumPy
  broadcasting; `bbox` takes a `list[f64]` without per-element `None`, `s > 0` panics,
  `partial_derivative` is deferred (`I.513`), and out-of-domain queries clamp to the spline
  boundary as SciPy's C `fpbisp` does (roadmap 3.21.7).
- Added: `optimize.minimize` now supports `bounds=(lb, ub)` on `method="Nelder-Mead"`, giving
  SciPy 1.18.1's bits, and `method="L-BFGS-B"` (both 2-point forward finite differences and
  analytic `jac=`) returning `LbfgsbResult` ([Optimization](docs/reference/optimize.md), roadmap
  3.20.7).
- Fixed: `complex(imag=2.0, real=1.0)` built `2+1j`: the keywords of `complex(...)` and
  `round(...)` now take their parameters' places, computed in the order written, and a keyword
  a built-in has no parameter for, such as `float(x=1.0)`, is an error (roadmap 1.9.1156).
- Fixed: a damaged Parquet file whose metadata gives a length near the largest integer
  overflowed the reader's cursor, panicking in a debug build and read as a frame in a release
  build; it now raises `ValueError` (roadmap 1.9.1155). A map of `bool` keys and values in the
  metadata no longer makes the reader loop without reading (roadmap 1.9.1157).
- Fixed: `with ... as self:` inside `__del__` compiled and recursed until the stack
  overflowed; it is now the same compile error as assigning `self` there (roadmap 1.9.1056).
  A `__del__` whose parameter has another name, `def __del__(me: InOut[Self])`, is now an
  error too, so `me = ...` cannot slip past that check (roadmap 1.9.1159).
- Fixed: an HDF5 attribute too large for its object header, such as `f.attrs["big"] =
  Array.zeros(8192)`, was written with its size cut short, and the file no longer read; it now
  raises `ValueError` with h5py's message and leaves the file as it was (roadmap 1.9.1160).
- Fixed: a `for` loop over a class's iterator leaked the value `__next__` gave, or the parts of
  it not yet assigned, when its target raised, as `for xs[index()] in it:` (roadmap 1.9.855).
- Fixed: a `match` capture of a variable a `prange` body shares passed the check and stopped
  the build with a compiler bug; the capture now borrows the variable, so it cannot be moved
  (roadmap 1.9.1153).
- Fixed: a function generic in `S: VectorSpace` that indexed a state held in a `T | None`, a
  struct's field or a `dict` entry, `opt[0]` after `if opt is not None:`, stopped the build
  in clang at a `Fixed` state. Such a state is now read at its instance's type (roadmap
  1.9.1034).
- Fixed: a second bare `raise` on one path in an `except` that names no variable, after a
  `try` inside the block caught the first, raised the freed error again. It is now a compile
  error, as it is with a named error (roadmap 1.9.1129).
- Fixed: `q.unchecked[0]` or `q.value[0]` on a quantity array passed `InOut` beside `q` to one
  call gave it two `noalias` pointers to one element, which release builds miscompiled. Each
  is now the element `q[0]` to the exclusivity check (roadmap 1.9.1106).
- Fixed: a trait method or a `copy` whose first parameter was another type than its class,
  `def deref(this: list[i64])`, was called through a trait bound or as `x.copy()` on a type
  parameter and read the struct as that type. Such a method no longer implements the trait or
  serves a copy through a type parameter, and each use is a compile error (roadmap 1.9.1104 and
  1.9.1105).
- Fixed: a statement that moved a field out of a narrowed `T | None`, which takes the whole
  value, could still change or use another field of it, as in `x.xs.append(x.a)`,
  `push(x.xs, x.a)`, `take_two(x.a, take(x.b))` and `x.b = look([x.a])`, and freed a value
  twice. Each is now a compile error that suggests moving a copy (roadmap 1.9.1095 to 1.9.1098
  and 1.9.1100).
- Fixed: `ob.f.close()` on a field of a narrowed `T | None` leaked its other fields;
  `df_call().columns` skipped the call and its errors; and an in-place operator on a column
  of a frame found by a call, `dfs[take(s)].col += 2.0`, ran the call twice and freed its moved
  argument twice. Each now runs once and frees what it holds (roadmap 1.9.1151, 1.9.1146 and
  1.9.1127).
- Fixed: `gzip.open(path, "x")` on a file that exists raised `FileExistsError` but then wrote
  an empty gzip member over the file. The file now writes only once it is open (roadmap
  1.9.1150).
- Fixed: a generic function called with both `A | B | None` and a `T | None` whose `T` is
  `A | B` built two functions of one name, and clang stopped the build. Each now has its own
  name (roadmap 1.9.1148).
- Fixed: assigning to a `Callable` parameter, `f = g`, compiled, but the call `f(x)` still
  called the function passed for `f`. It is now a compile error (roadmap 1.9.1134).
- Fixed: a float array expression holding integer arithmetic, `t = math.sin(a // b)`, read by
  an expression with no elements, `t + Array.zeros(0)`, skipped the division by zero's panic.
  Such an expression is no longer fused into its reader (roadmap 1.9.1133).
- Fixed: a counted loop indexing a dimension near `i64::MAX` of an empty array could drop a
  debug build's overflow panic in the index's steps. Those checks now stay unless the
  dimension is below 2^62 (roadmap 1.9.1132).
- Fixed: padding bytes could still be uninitialized, and show in `a.tobytes()` and
  `a.tofile(path)`, after a generic `x.copy()` of an array, `pop`, a removed `dict` value, a
  list display or `append`, a parameter's own copy, a boxed `T | None` or a union member, and
  inside a tuple or `T | None` holding padded values. Every whole-value store now sets its
  padding to zero (roadmap 1.9.1126, 1.9.1128, 1.9.1130 and 1.9.1131).
- Fixed: a frame passed as an `InOut` argument of an optional frame, `InOut[DataFrame[Row] |
  None]`, or of a struct holding one compiled, and storing `None` freed the caller's frame. It
  is now the compile error any other such argument gets (roadmap 1.9.1093).
- Fixed: in `cb([xs], *(fail(),))`, a handler of `fail`'s error could move `xs` again after
  `[xs]` had freed it (roadmap 1.9.1085).
- Changed: a column given twice to `df.assign` is a compile error; it crashed or leaked
  (roadmap 1.9.1086).
- Changed: a function raises at most 256 error types; more is a compile error, where the
  257th was taken for the first (roadmap 1.9.1091).
- Fixed: an element of an array of text or with missing values, or a complex number's part,
  passed to a generic `InOut[T]` parameter is the compile error it is for any other `InOut`
  parameter (roadmap 1.9.1092).
- Fixed: a tuple target in a `prange` body, `a[i], b[i] = ...`, lost every write
  (roadmap 1.9.1038).
- Fixed: `factorial`, `comb` and `perm` with `exact=True` panicked or gave negative counts past
  the range of `int`; they now form the count exactly and round it once (roadmap 1.9.1057).
- Fixed: a Parquet file whose row-group counts overflow when added is reported as damaged
  instead of panicking or being read as whole (roadmap 1.9.1061).
- Fixed: `df.tail(n)` at the smallest `int` panicked or gave every row; it gives none
  (roadmap 1.9.1071).
- Changed: `minimize_scalar` panics on a NaN tolerance for every method and on `bounds` whose
  distance overflows; `least_squares(method="lm")` on a
  `diff_step` that is not finite; `fftfreq` and `rfftfreq` on a length below 1 or a spacing of
  0; and `quad` on a NaN `wvar` for `"cauchy"` and the `"alg"` weights. Each gave a wrong
  answer reported as a success (roadmap 1.9.1080 to 1.9.1083).
- Fixed: the variable of a loop over `df.itertuples()` could be moved and assigned, but a move
  freed the row's text twice and a read after an assignment saw the old row. The variable now
  owns each row (roadmap 1.9.1072).
- Fixed: the variable of a loop over a string literal, `for c in "ab":`, could be changed,
  moved and assigned, but reads after an assignment saw the old character, moving it twice
  freed it twice, and a changed value leaked. The variable now owns each character
  (roadmap 1.9.1062).
- Fixed: a `prange` body that read a `for` loop variable or `case` capture borrowing its value,
  such as `for a in xs: for i in prange(n): out[i] = a[i]`, read the variable's own local
  instead, which could hold an array freed before the loop or nothing at all. It now reads the
  element the name borrows (roadmap 1.9.1055).
- Fixed: `reshape` of a `case` capture of a parameter, `match a: case x: x.reshape(4)`, compiled
  and, for a reversed view, read past the array's memory. It is now the "not built yet" error a
  reshape of the parameter gets, which says to copy first (roadmap 1.9.1045).
- Fixed: a `prange` or `simd` loop that called through an element, `fns[1](i)`, while another
  iteration replaced `fns[i]` compiled and used freed memory. The call now reads the list and
  its indices, so the race is a compile error (roadmap 1.9.1032).
- Fixed: a trait method whose parameter names `Self`, `other: Self | None`, called through a type
  parameter passed its argument unconverted, which crashed or read past a list's element; one
  taking `self: Owned[Self]` did not build. `Self` is now the receiver's type at the call
  (roadmap 1.9.1040).
- Fixed: in a `--release` build, `a.tobytes()` and `a.tofile(path)` on an array of structs with
  padding could give uninitialized bytes, since LLVM leaves the padding of a whole-struct store
  undefined. Each store of a padded value now sets its padding to zero (roadmap 1.9.1037).
- Fixed: a method whose first parameter is not its class, `def deref(this: list[i64])`, could be
  called through a value, `s.deref()`, and read the struct's bytes as a list. Such a method is a
  function of the class, called through it, `S.deref(...)`; calling it through a value is now a
  compile error, and the first parameter of a special method or a property must be the class
  whatever its name (roadmap 1.9.1036).
- Fixed: a generic struct's `copy` returning other type arguments, `Box[U]`'s returning
  `Box[i64]`, was called through a type parameter as if it returned `Box[list[i64]]`, and the
  copy's integer was freed as a list. It is now the error for a `copy` of another shape (roadmap
  1.9.1035).
- Added: a generic struct declared `Copy` is a copy type for the type arguments that make all
  its fields copy types, and moves for the rest, as the chief designer chose (card 177):
  `Slot[f64]` copies and `Slot[str]` moves. A field such as `value: V` no longer needs `V`
  bounded by `Copy` ([Copy types](docs/reference/values-and-references.md#copy-types),
  decision 0090, roadmap 1.7.34).
- Added: a guide page, [Astronomy with AstroBaryon](docs/guide/astronomy.md), plans a night's
  observation of M33, writes exposure times in UTC, TT, TDB and UT1, and turns a supernova's
  redshift into distances, sizes and ages, each program run in CI beside the AstroPy program
  that prints the same numbers (roadmap 4.2.12.1).
- Added: `fits.writeto(filename, frame, overwrite=False)` writes a frame as a FITS binary
  table, every column type a frame reads, missing values included, byte for byte the file
  AstroPy 8.0.3's `Table.write` makes, except for an `i8` column, a missing `bool` and a
  missing whole number, which AstroPy writes so that they do not read back and Baryon writes as
  the FITS standard stores them. A million rows of ten columns take 0.16 s, where AstroPy takes
  0.41 s ([Writing a table](docs/reference/fits-tables.md#writing-a-table), roadmap 4.2.5.2).
- Added: AstroPy's logarithmic units in `astrobaryon.units` as plain units, as the chief
  designer chose (card 179): `dex`, `dB` and `mag` with its prefixed forms, `mmag` among them.
  A unit may now have a negative scale, so `u.mag` is `-0.4 dex` and converts as AstroPy's does.
  `distmod` returns a `Quantity` in `u.mag`, and `z_at_value("distmod", ...)` takes one.
  `u.Magnitude`, `ABmag` and `STmag` are not built yet
  ([AstroPy's units](docs/reference/astrobaryon-units.md#magnitudes), roadmap 4.2.3.2).
- Changed: reading `x`, `y` or `z` of a `SkyCoord` in `ITRS` without a distance stops the
  program with a message that names `unit_vector`, where it gave NaN parsecs, as the chief
  designer chose (card 178). A position with a distance still gives parsecs, and `unit_vector`
  gives a direction's components as plain numbers
  ([Sky coordinates](docs/reference/sky-coordinates.md), roadmap 4.2.4.8).
- Fixed: leaving out a default of a generic class's method that names the class's type
  parameter, `x: i64 = Holder[V]().count()`, stopped in the backend on `V`. It is now the
  listed limit for computed defaults of generic functions, reported at the call (roadmap
  1.9.894).
- Fixed: `mk = Box[f64]`, a generic class with type arguments held as a value, stopped with
  "lowering does not handle indexing strings yet". It is now a checker error that says to call
  the class or name the type at module level (roadmap 1.9.897).
- Fixed: an `InOut` argument that names a part no statement may assign compiled: `z.real` or
  `z.imag` of a complex number, which the call changed in place; an element `y[i]` of a
  `VectorSpace` state, and an element of an array of text or with missing values, whose change
  was lost, leaking the text. Each is now the compile error its assignment gets (roadmap
  1.9.1003, 1.9.1006 and 1.9.1007).
- Fixed: `words[0] += "!"` on an array of text compiled, left the element unchanged and leaked
  the new text. It is now the compile error `words[0] = ...` already was (roadmap 1.9.892).
- Fixed: a method called on a union whose members give a parameter different defaults compiled
  and used the first member's default for every member. Such members now share no method, as
  the rule for union methods always said (roadmap 1.9.891).
- Fixed: a negative constant index that is not a literal, `a[NEG]` with `NEG: Final = -1`,
  `a[-POS]` or `a[1 - 3]`, panicked at -1 in a checked index and read and wrote before the
  array in an unchecked one; it now counts from the end, as a literal does and as the checker
  already assumed (roadmap 1.9.1014).
- Fixed: memory-unsafe moves the checker missed, each freeing a value twice or reading one after
  it was freed: a conditional lent to a call whose second branch moves, `f(None if c else xs)`;
  an `Owned` field of a narrowed `T | None` passed before an argument that raises; the error of
  `except E as e:` after a bare `raise`; an `h5by` `File` or `NetCDF` `Dataset` used after
  `with f as g:` moved it; and a conditional that a loop over an iterator or a file, a file's
  method or `print(file=...)` changes, `for s in (it1 if c else it2):`, now refused as a
  conditional that lends (roadmap 1.9.456, 1.9.458, 1.9.887, 1.9.802 and 1.9.1000).
- Fixed: memory-unsafe writes: an array view or a frame's column as a target of unpacking,
  `xs[0:2], b = ...` or `df["a"], x = ...`, is now refused, as it left the array pointing at a
  freed array or a column of the wrong length; and the element count of a summed broadcast
  whose lengths multiply past `i64` now panics as too large for memory instead of wrapping to a
  small buffer (roadmap 1.9.879, 1.9.880 and 1.9.883).
- Fixed: memory-unsafe calls of the wrong definition or at the wrong place: `o.acc(8)` on a
  callable struct found through an embedded field, a method on a union with a generic member,
  and `__exit__`, `__iter__` or `__next__` written for one receiver type; `accumulate=` through
  an embedded field, which raced; and the views `q.T` and `q.reshape(...)` of a quantity array,
  which the checker did not treat as views (roadmap 1.9.890, 1.9.853, 1.9.933, 1.9.457 and
  1.9.983).
- Fixed: three more memory-unsafe programs the compiler accepted: `a.unchecked[i]` outside
  `with unsafe:`, now a compile error; a frame's column passed as `InOut` and given an array of
  another length, now a panic when the call returns, as assigning one is; and `for row in df:`,
  now a compile error pointing to `df.itertuples()` (roadmap 1.9.1002, 1.9.1004 and 1.9.1005).
- Changed: ERFA's routines with large coefficient tables, `nut00a` and those that call it such
  as `pnm06a` and `apco13`, `epv00`, `moon98`, `s06`, `xy06` and `dtdb`, no longer decode their
  tables from text on every call: the tables are constant data, the same bits as ERFA's.
  `epv00` is 8 times faster and `nut00a` 4 times, and a `SkyCoord` frame and `get_body` 6 times
  ([ERFA](docs/reference/erfa.md#limits), roadmap 3.31.4).
- Fixed: calling a struct value whose `__call__` has more than one overload, `p(x)`, took
  the first overload whatever the arguments were; it now picks by the arguments, as
  `p.__call__(x)` already did (roadmap 1.9.466).
- Fixed: `-0` as an index, `a[-0]`, `a.unchecked[-0]`, `v[-0:]` or `a.shape[-0]`, counted back
  from the length to one past the end; it is now 0, the first element, as in Python. And
  `a.shape[k]` with a negative `Final` `k` printed uninitialised memory; it now counts from the
  end (roadmap 1.9.1012 and 1.9.1013).
- Fixed: `p.a = take(p.b)` after `if p is not None:` compiled, though moving `p.b` takes all of
  `p` and the store went into the freed value. It is now a compile error that suggests moving a
  copy (roadmap 1.9.1009).
- Added: a plain number adds to, subtracts from and compares with a quantity whose unit
  reduces to a plain number, as AstroPy lets it: `5.0 * u.km / u.m + 3` is `5003.0`, the
  quantity made a plain number first ([Units of measure](docs/reference/units.md), roadmap
  3.35.1).
- Added: AstroPy's dimensionless units in `astrobaryon.units`: `dimensionless_unscaled`, `one`,
  `percent` and `pct`, so `2.0 * u.percent` prints `2.0 %` and `2.0 * u.percent + 1.0` is
  `1.02` ([AstroPy's units](docs/reference/astrobaryon-units.md), roadmap 4.2.3.3).
- Added: `SkyCoord.from_name(name, catalogs)`, AstroPy's `from_name` answered offline from the
  catalogs a program describes, with `frame=`, AstroPy's coordinate to the last bit for the same
  position; `SkyCoord.from_name(name)` and `Catalogs.from_config()` take the catalogs the
  settings file names ([Star catalogs](docs/reference/catalogs.md#a-skycoord-from-a-name),
  roadmap 4.2.4.3). [Column maps for the big catalogs](docs/reference/catalog-maps.md) shows
  how to map any catalog file, with the maps for Hipparcos, Tycho-2, Gaia DR3, 2MASS, SDSS, the
  Yale Bright Star Catalogue and OpenNGC.
- Added: `deg` and `rad` on `Angle`, `Longitude` and `Latitude`, AstroPy's short names for
  `degree` and `radian` ([Angles](docs/reference/angles-and-locations.md#angles), roadmap
  4.2.4.1).
- Fixed: memory-unsafe type confusion, each now refused at check time: a method whose `self` is
  annotated with another type; a struct's own `copy` of another shape than
  `def copy(self) -> Name`, called through a type parameter; a union passed for a trait whose
  method takes or returns `Self` past the receiver; and a generic `Copy` struct holding another
  instance of its class (roadmap 1.9.949, 1.9.864, 1.9.870 and 1.9.854). A guarded `case`
  capture no longer leaves its variable narrowed when the guard fails, and a `Fixed` value
  stored through a mask or positions is one element (roadmap 1.9.857 and 1.9.872).
- Fixed: memory-unsafe reads of uninitialised bytes: `tobytes` and `tofile` wrote struct padding
  as whatever memory held; a new array of structs with padding now starts as zeros, so its
  padding is 0, while bytes read in keep theirs, as in `NumPy`; `tofile` of an enum or a
  union, which wrote payload bytes no member set, is now refused, as `tobytes` refuses it; and
  `min` and `max` of a `Fixed` array with a dimension of length 0 read past it and now panic,
  as for an `Array` (roadmap 1.9.856, 1.9.861 and 1.9.871).
- Fixed: `Angle.wrap_at`, `Longitude`, `EarthLocation`, `SkyCoord` and `Angle.to_string`
  stopped the program for an angle no `int` can hold or an infinite one; they now wrap and
  write it as AstroPy does, `infd00m00s`. A negative `precision` raises Python's `ValueError`
  where it was taken as `None`; `SkyCoord(ra=nan * u.deg, dec=0.0 * u.deg)` keeps the NaN
  instead of raising that a longitude is missing; and `AltAz` reaches UTC from a time in UT1
  through the table it is given, raising `IERSRangeError` outside it (roadmap 1.9.1027 to
  1.9.1031).
- Fixed: memory-unsafe races in parallel loops: `del d[k]` and a call of a struct whose
  `__call__` changes it were not counted as writes, so iterations deleted from one shared dict
  or changed one struct at once; a `case` capture in a `prange` body shared one variable across
  threads when a variable of its name was assigned before the loop on one path; and a
  `Callable` with an `InOut` parameter was called as read-only, dropping its writes (roadmap
  1.9.875, 1.9.989, 1.9.859 and 1.9.990).
- Fixed: memory-unsafe moves the checker missed, each freeing a value twice or reading one after
  it was freed: `x: str = x` after `x` moved; a field deep inside a struct with `__del__`,
  `o.inner.s`; two fields of a narrowed `T | None` passed to one call, `take_two(ob.a, ob.b)`;
  `cb(t, *t)` where `cb` moves or changes `t`; and a computed operand shared by an `in` or `is`
  link of a comparison chain, now refused (roadmap 1.9.932, 1.9.924, 1.9.931, 1.9.934 and
  1.9.873).
- Fixed: a memory-unsafe lookup: `d.pop(k, default)` and `d.get(k, default)` looked `k` up before
  computing `default`, so a default that changed the dict left the lookup at a freed slot. The
  default is now computed first, as in Python (roadmap 1.9.935).
- Fixed: a memory-unsafe double free: `raise e` moved `e` into the error, but the checker did
  not count it as moved, so raising a read-only parameter, a list element or a field of a
  struct with `__del__` freed it twice, and a variable raised in a `try` could be read after
  the handler freed it. `raise e` is now a move, checked as one (roadmap 1.9.929).
- Fixed: a memory-unsafe write: a constant index past a `Fixed` array's length, such as
  `v[5] = 999.0` on a `Fixed[f64, (3,)]` or `v[-4]`, was neither refused nor checked, so it
  wrote past the array, over the stack's return address or a heap block, or read uninitialised
  memory. It is now a compile error, and lowering keeps the bounds check for any constant index
  it cannot see is in range (roadmap 1.9.878).
- Added: `astrobaryon.stats`, AstroPy's sigma clipping and robust statistics: `sigma_clip`,
  `SigmaClip` and `sigma_clipped_stats` of lines and images, with no axis or along one,
  clipped values NaN, and `median_absolute_deviation`, `mad_std`, `biweight_location`,
  `biweight_midvariance` and `biweight_scale`, each matching AstroPy 8.0.2 to the last bit
  ([Sigma clipping and robust statistics](docs/reference/astrobaryon-stats.md), roadmap
  4.2.9.1).
- Added: `astrobaryon.convolution`, AstroPy's `convolve` of lines and images with every
  boundary, NaN values interpolated over or filled, and masks, and the `Gaussian1DKernel`,
  `Gaussian2DKernel`, `Box1DKernel`, `Box2DKernel`, `Tophat2DKernel` and `CustomKernel`
  kernels, matching AstroPy 8.0.2 to the last bit
  ([Convolution with kernels](docs/reference/astrobaryon-convolution.md), roadmap 4.2.9.1).
- Added: the `ndimage` module, SciPy's image processing for images of `f64`: `correlate`,
  `convolve`, `gaussian_filter`, `uniform_filter`, `maximum_filter`, `minimum_filter` and
  `generic_filter` and their `1d` forms, with every boundary mode; `binary_dilation` and
  `grey_dilation`; `label`, `find_objects`, `sum_labels` and `generate_binary_structure`; and
  `spline_filter`, `map_coordinates`, `zoom` and `affine_transform` of order 0 to 5, each
  matching SciPy 1.18.1 to the last bit
  ([Image filters and measurements](docs/reference/ndimage.md), roadmap 3.22.1).
- Added: the `spatial` module, SciPy's k-d tree: `KDTree` and `cKDTree` with `query`,
  `query_ball_point` and `query_pairs` by any Minkowski norm and with `eps`, matching SciPy
  1.18.1 to the last bit, except that neighbours at exactly equal distances may come in another
  order ([Nearest neighbours](docs/reference/spatial.md), roadmap 3.22.2).
- Added: the worked example `docs/examples/find_stars.byn`, which finds, measures and pairs the
  stars in an image with `ndimage` and `spatial`.
- Added: `photutils.background` of Photutils-Baryon: `Background2D`, the sky under an image's
  sources mapped box by box, sigma clipped, filled, median filtered and resampled to every
  pixel, with masks, coverage masks and every background and RMS estimator of Photutils,
  matching Photutils 3.1.1 to the last bit except where boxes tie for a filling neighbour
  ([Photutils' background estimation](docs/reference/photutils-background.md), roadmap 4.7.3).
- Added: `LocalBackground` in `photutils.background`, the sky level in a ring about each
  source by any of Photutils' estimators, matching Photutils 3.1.1 to the last bit
  ([Photutils' background estimation](docs/reference/photutils-background.md#localbackground),
  roadmap 4.7.3).
- Added: the background estimators of `photutils.background` called on their own,
  `calc_background` and `calc_background_rms` of a line or an image with no axis, matching
  Photutils 3.1.1 to the last bit
  ([Photutils' background estimation](docs/reference/photutils-background.md#estimators),
  roadmap 4.7.3).
- Added: `photutils.detection` with `find_peaks`, the local peaks of an image above a
  threshold in a box, a footprint or a circle, as a `DataFrame` with Photutils' columns,
  matching Photutils 3.1.1 peak for peak
  ([Photutils' peak and star finding](docs/reference/photutils-detection.md), roadmap 4.7.8).
- Added: `DAOStarFinder` and `IRAFStarFinder` in `photutils.detection`, Photutils' DAOFIND and
  `starfind` star finders with their kernels, filters, threshold images and given positions,
  matching Photutils 3.1.1 to the last bit
  ([Star finders](docs/reference/photutils-detection.md#star-finders), roadmap 4.7.8).
- Added: `StarFinder` in `photutils.detection`, Photutils' star finder with a kernel of your
  own, its stars measured by their image moments, matching Photutils 3.1.1 to the last bit
  ([`StarFinder`](docs/reference/photutils-detection.md#starfinder), roadmap 4.7.8).
- Added: the worked example `docs/examples/sky_map.byn`, which maps the sky under a star field
  and counts the pixels 5 sigma above it.
- Fixed: calling a struct whose `__call__` is defined more than once took the first
  definition whatever the arguments were; the arguments now pick it, as they do for
  `p.__call__(...)`.
- Added: the AstroBaryon benchmark against AstroPy 8, `bench/astrobaryon/run.py`: twelve cases,
  from angle text and FITS tables to a million positions from ICRS to Galactic and to `AltAz`
  and a million times from UTC to TDB, each timed on one core on both sides with their
  checksums compared ([AstroBaryon against AstroPy](bench/astrobaryon/README.md), roadmap
  4.2.14.1).
- Added: `astrobaryon.cosmology`, AstroPy's FLRW cosmologies: `LambdaCDM`, `FlatLambdaCDM`,
  the `wCDM` family and the built-in sets `Planck18()` to `WMAP1()`, with distances, ages,
  look-back times, volumes, densities and temperatures as quantities, arrays of redshifts under
  `prange`, `distances(z)` for five distances from one integral, and
  `cosmo.z_at_value("age", 2 * u.Gyr)`, matching AstroPy 8 to the last bit or two; a curved
  model's comoving volume is more accurate than AstroPy's, whose closed form loses up to 1e-3
  of the volume to cancellation at small redshifts
  ([Cosmology](docs/reference/astrobaryon-cosmology.md), roadmap 4.2.8.1 and 4.2.8.2).
- Added: `SkyCoord` in `astrobaryon.coordinates`, with the frames `ICRS`, `FK5`, `Galactic`
  and `BarycentricMeanEcliptic`: a position from quantities, two `Angle`s or sexagesimal text,
  with a distance, proper motion, radial velocity and `obstime`, `transform_to` between the
  frames at any equinox, `separation`, `position_angle` and `apply_space_motion`, each matching
  AstroPy 8.0.2 to the last bit ([Positions on the sky](docs/reference/sky-coordinates.md),
  roadmap 4.2.4.2).
- Added: `get_body` and `get_sun` in `astrobaryon.coordinates`: the Sun, the Moon and the
  planets from ERFA's built-in ephemeris as a `SkyCoord` in the GCRS, seen from the Earth's
  centre or from an `EarthLocation`, with light travel time, deflection and aberration, the
  distance held in au and the observer carried into later GCRS frames, each matching AstroPy
  8.0.2 to the last bit through every frame
  ([The Sun, the Moon and the planets](docs/reference/sky-coordinates.md#the-sun-the-moon-and-the-planets),
  roadmap 4.2.4.2).
- Added: the `ITRS` frame in `astrobaryon.coordinates`, axes fixed to the turning Earth:
  `ITRS(obstime=t)` takes any `SkyCoord` in, read as `x`, `y` and `z` in parsecs or as a
  `unit_vector`, and out, through CIRS, and straight to and from `AltAz` with AstroPy's own
  refraction, each matching AstroPy 8.0.2 to the last bit
  ([Axes that turn with the Earth](docs/reference/sky-coordinates.md#axes-that-turn-with-the-earth-itrs),
  roadmap 4.2.4.2).
- Added: the `GCRS` and `CIRS` frames in `astrobaryon.coordinates`, the sky seen from the
  Earth's centre at a time and the same on the celestial intermediate pole: `GCRS(obstime=t)`
  and `CIRS(obstime=t)`, with `table=` for many frames, take any `SkyCoord` in and out with a
  distance and its parallax, by AstroPy's own steps between them and to `AltAz`, each matching
  AstroPy 8.0.2 to the last bit. A frame takes the place and air of the `AltAz` frame a
  coordinate came through where the program leaves them out, as AstroPy's `transform_to` does
  ([The sky from the Earth's centre](docs/reference/sky-coordinates.md#the-sky-from-the-earths-centre-gcrs-and-cirs),
  roadmap 4.2.4.2).
- Added: the `AltAz` frame in `astrobaryon.coordinates`. `AltAz(obstime=t, location=site)`,
  with refraction when `pressure=` is given and an Earth orientation `table=` for many frames,
  takes any `SkyCoord` into azimuth and altitude, its parallax included, and back, with `az`,
  `alt` and `secz`, each matching AstroPy 8.0.2 to the last bit
  ([Seeing a position from the ground](docs/reference/sky-coordinates.md#seeing-a-position-from-the-ground),
  roadmap 4.2.4.2).
- Fixed: a quantity given where an optional quantity is named, `distance: Quantity[u.pc] |
  None = None` called with `770.0 * u.kpc`, was refused as a parameter, an annotation or a
  struct field. It is now converted to the unit inside, as it is where the quantity is not
  optional ([Units of measure](docs/reference/units.md#where-a-unit-is-converted-for-you),
  roadmap 4.2.4.2).
- Added: `Angle`, `Longitude`, `Latitude` and `EarthLocation` in `astrobaryon.coordinates`:
  angles from sexagesimal text, a number and its unit or a quantity, written with `to_string` in
  every style AstroPy's takes, `wrap_at`, latitudes refused past the poles, places from
  geodetic coordinates or geocentric lengths with `lon`, `lat` and `height`, and `of_site` with
  ten observatories, each from its own published coordinates, all matching AstroPy 8.0.2 to
  the last digit ([Angles and places on Earth](docs/reference/angles-and-locations.md),
  roadmap 4.2.4.1).
- Added: `byplot` patches: `Circle`, `Ellipse`, `Rectangle` and `Polygon` with
  matplotlib's default colors, drawn by `Axes.add_patch`
  ([Patches](docs/reference/plot-patches.md), roadmap 4.7.4).
- Added: `photutils.aperture` of Photutils-Baryon, starting with Photutils' circular,
  elliptical and rectangular apertures and annuli, polygon apertures, `ApertureMask`,
  `BoundingBox`, `aperture_photometry`, and `AperturePhotometry` with areas and quality flags,
  exact, centre and subpixel, with error images and masks, giving Photutils' sums, errors and
  flags to the bit on Linux, and `plot` of apertures and bounding boxes
  ([Photutils' aperture photometry](docs/reference/photutils-aperture.md), roadmap 4.7.4).
- Added: `photutils.datasets`, the first module of Photutils-Baryon: Photutils'
  `make_4gaussians_image` and `make_100gaussians_image`, the same images as Photutils' without
  noise to within 1e-14, `make_noise_image` and `apply_poisson_noise`, with a list of all 197 of
  Photutils' public names and what Baryon has for each
  ([Photutils' example images and noise](docs/reference/photutils-datasets.md), roadmap 4.7.2).
- Added: `astrobaryon.constants`, AstroPy's physical and astronomical constants.
  `from astrobaryon import constants as const` gives `const.G`, `const.c`, `const.M_sun` and the
  34 others, CODATA 2022 and IAU 2015 as AstroPy 8.0.2 has them, each a quantity with AstroPy's
  value and unit to the last bit ([AstroPy's constants](docs/reference/astrobaryon-constants.md),
  roadmap 4.2.3.1).

- Added: units on `astrobaryon.time`'s intervals. `TimeDelta(5.0 * u.min)` takes a quantity in
  any unit of time, `dt.quantity` gives the interval as a quantity of days, so
  `dt.quantity.to(u.s)` is AstroPy's `dt.to(u.s)`, and `t + 90.0 * u.s` moves a time by a
  quantity ([Intervals](docs/reference/astrobaryon-time.md#intervals), roadmap 4.2.2.2).
- Added: UT1 for `astrobaryon.time`. `t.ut1`, `scale="ut1"` and intervals in UT1 read UT1 − UTC
  from the default Earth orientation table, as AstroPy does, to the last bit; past the table's
  end they panic with its message. `t.to_scale("ut1", table)` takes a table read once and
  raises `IERSRangeError` instead ([UT1](docs/reference/astrobaryon-time.md#ut1), card 168,
  roadmap 4.2.2.2).
- Added: `Array.frombuffer` takes `stride=`, the bytes from one element's start to the next,
  and `byteorder=`, `"<"`, `">"` or `"="`, so one field of fixed-size records, big-endian
  included, is read in one copy, as NumPy reads a strided view under a big-endian `dtype`; the
  FITS table reader uses it for its float columns
  ([Bytes as numbers](docs/reference/array-functions.md#bytes-as-numbers), roadmap 1.14.26).
- Added: `fits.getdata(path, ext)` reads a FITS binary table into a `DataFrame` whose type the
  context names, with every fixed-size column type, `TSCAL` and `TZERO` scaling, and missing
  values from `TNULL`, NaN, empty text and logical 0 as AstroPy's `Table.read` masks them
  ([FITS binary tables](docs/reference/fits-tables.md), decision 0079, roadmap 4.2.5.1).
- Added: offline name lookup in star catalogs: the `astrobaryon.coordinates` module's
  `Catalog` maps a catalog file's columns, in CSV, TSV, ECSV, fixed-width text, Parquet or a
  FITS binary table, and `Catalogs.lookup(name)` finds a name ignoring case, spaces and leading
  zeros, read once per file ([Star catalogs](docs/reference/catalogs.md), decision 0080,
  roadmap 4.2.4.3).
- Added: the OpenNGC catalog extract, NGC, IC and Messier objects with their other names, in
  the repository's `data/openngc` folder under OpenNGC's CC-BY-SA-4.0 licence and outside the
  release archive; `Catalogs.add_openngc(path)` searches it after every other catalog
  ([Star catalogs](docs/reference/catalogs.md#the-openngc-extract), decision 0085, roadmap
  4.2.4.4).
- Added: the `astrobaryon.utils.iers` module, the first part of AstroBaryon: UT1-UTC and polar
  motion from the IERS `finals2000A` table the release carries, or from a newer file, as AstroPy's
  `IERS_A` gives them to the last bit, and an error for a time past the table's end that the setting
  `iers_degraded_accuracy = "ignore"` turns off
  ([Earth orientation data](docs/reference/earth-orientation.md), roadmap 4.2.2.1).
- Added: AstroBaryon's settings file, `astrobaryon.cfg` in `~/.config/baryon/` or the file
  `BARYON_ASTROBARYON_CONFIG` names, in AstroPy's INI form: `iers_file` and
  `iers_degraded_accuracy` for `earth_orientation_table()` in `astrobaryon.utils.iers`, and one
  section per star catalog
  ([AstroBaryon's settings file](docs/reference/astrobaryon-settings.md), roadmap 4.2.13.1).
- Added: `astrobaryon.time`, AstroPy's `Time` and `TimeDelta` for one time. A `Time` is read
  from ISO or ISOT text or a JD or MJD number, in UTC, TAI, TT, TDB, TCG or TCB, gives
  `jd`, `mjd`, `iso`, `isot` and the same instant in every other scale, and adds, subtracts and
  compares across leap seconds; a `TimeDelta` holds days or seconds with or without a scale.
  Every result and error message is AstroPy's, checked to the last bit. Arrays of times, UT1
  and a location for TDB are not built yet
  ([Times and intervals](docs/reference/astrobaryon-time.md), roadmap 4.2.2.2).
- Added: `astrobaryon.units`, AstroPy's table of units. `from astrobaryon import units as u`
  gives every unit `astropy.units` names, 4,290 names for 1,735 units with every prefixed form
  and alias, `u.Mpc`, `u.solMass`, `u.mJy`, `u.keV`, for compile-time quantities. Each unit
  prints with AstroPy's name and converts with AstroPy's factor, checked to the last bit; the
  dimensionless and logarithmic units and AstroPy's constants are not in it yet
  ([AstroPy's units](docs/reference/astrobaryon-units.md), roadmap 4.2.3.1).
- Added: a struct's methods and `__init__` may be defined more than once, with different
  parameter types, in a program's own code too. A call picks the definition its arguments fit,
  by the rules overloaded library functions use, so `Time("J2000")` and `Time(2451545.0)` can
  both be AstroPy's spelling; a trait takes the definition with its signature
  ([Overloaded functions and methods](docs/reference/overloads.md#methods-and-__init__-defined-more-than-once),
  decision 0086, roadmap 1.7.27).
- Added: a struct's `__init__` may raise. `def __init__(self, ...) -> Raises[None, E]` makes
  calling the class raise `E`, caught or passed on as any raising call is, so `Latitude(91.0)`
  can be refused without a panic. A raise part way builds nothing: the fields already set are
  dropped and `__del__` does not run ([`__init__`](docs/reference/structs.md#__init__),
  decision 0068, amendment of 2026-12-09, roadmap 1.7.28).
- Added: units of measure checked when the program is compiled. `5.0 * u.km` is a quantity
  and `Quantity[u.km / u.s]` its type, as AstroPy writes them; units multiply and divide,
  quantities of one kind add and compare, a different kind is a compile error, and a quantity
  given where a type names another unit of its kind is converted. The compiled program holds
  plain numbers and one multiply for each conversion, and prints what AstroPy prints.
  `Quantity` and `def_unit` are provisional names until the units library exports them
  ([Units of measure](docs/reference/units.md), decision 0078, roadmap 3.35).
- Added: `@property` on a struct's method makes it a read-only computed attribute, read without
  parentheses and computed on every read, as `t.jd` on a `Time`
  ([Properties](docs/reference/properties.md), decision 0083, roadmap 3.34.2).
- Added: operators on structs. A struct answers `+`, `-`, `*`, `/`, `==`, `<`, `+=` and the rest
  by defining Python's methods, `__add__`, `__eq__`, `__iadd__` and so on, with reflected forms
  such as `__rmul__` for `2.0 * v`, `!=` from `__eq__`, and one definition of an operator method
  for each operand type. The method is picked when the program is compiled, so an operator
  costs what the call costs; `math.f64x2` has `+ - * /` and the comparisons
  ([Operators on structs](docs/reference/operators.md), decision 0081, roadmap 3.34).
- Added: the `erfa` module, ERFA 2.0.1's routines for time scales, calendars, Earth rotation,
  precession, nutation, astrometry, star motion, the Earth and Moon ephemerides and geodetic
  conversions, with `pyerfa`'s names; the 123 routines AstroPy's time and coordinate code needs
  pass ERFA's own tests ([Fundamental astronomy](docs/reference/erfa.md), roadmap 3.31.1).
- Added: 124 more routines of the `erfa` module, ported from ERFA 2.0.1 with `pyerfa`'s names and
  checked against ERFA's own tests: the gnomonic projections `tpxes`, `tpxev`, `tpsts`, `tpstv`,
  `tpors` and `tporv`, `hd2ae` and the parallactic angle `hd2pa`, the Galactic, FK4, FK5 and
  Hipparcos conversions `icrs2g`, `g2icrs`, `fk425`, `fk524`, `fk45z`, `fk54z`, `fk5hip`, `fk52h`,
  `h2fk5`, `fk5hz` and `hfk5z`, the long-term precession routines `ltpecl`, `ltpequ`, `ltp`, `ltpb`,
  `ltecm`, `lteqec` and `lteceq`, the IAU 1976 and 1980 models `prec76`, `pmat76`, `nut80`, `numat`,
  `nutm80`, `pnm80`, `eqeq94`, `gmst82` and `gst94`, the IAU 2000 models `bi00`, `pr00`, `bp00`,
  `pmat00`, `nut00b`, `pn00`, `pn00a`, `pn00b`, `pnm00a`, `pnm00b`, `num00a` and `num00b`, the IAU
  2006 routines `pn06`, `pn06a`, `num06a`, `fw2xy`, `pb06` and `p06e`, the star places `apcg13`,
  `apcs13`, `apio13`, `aper`, `aper13`, `atciq`, `atccq`, `atci13`, `atic13`, `atcc13`, `atco13`,
  `atio13`, `atoc13` and `atoi13`, light deflection by several bodies `ldn`, `atciqn` and `aticqn`
  with the body record `LdBody`, the mean longitude of Neptune `fane03`, the Earth rotation routines
  of IAU 2000 and 2006 `s00`, `s00a`, `s00b`, `s06a`, `xys00a`, `xys00b`, `xys06a`, `xy06`, `c2ixy`,
  `c2ibpn`, `c2i00a`, `c2i00b`, `eo06a`, `eect00`, `ee00`, `ee00a`, `ee00b`, `ee06a`, `gmst00`,
  `gst00a`, `gst00b`, `c2t00a`, `c2t00b`, `c2t06a`, `c2txy`, `c2teqx` and `c2tpe`, the IAU 2006
  ecliptic routines `eqec06` and `eceq06`, the sexagesimal angles `a2af`, `a2tf`, `af2a`, `tf2a` and
  `tf2d`, `jdcalf`, the approximate planets `plan94`, and the vector helpers `cpv`, `zpv`, `zr`,
  `p2pv`, `pv2p`, `p2s`, `s2p`, `pap`, `pas`, `pvdpv`, `pvxpv`, `pvm`, `pvup`, `sxpv`, `s2xpv`,
  `rv2m` and `rm2v`. A solution of `tpors` or `tporv` that ERFA marks as not useful is NaN ([More of
  ERFA](docs/reference/erfa-further-routines.md), roadmap 3.31.2).
- Fixed: an operator on a struct with two definitions that both take the operand ran the one
  written first: `A | B` beside `A`, `f64 | None` beside `f64`, or `T` beside `f64` on a generic
  struct. The operator now picks as an overloaded method call does, the exact type first and a
  type parameter last, and two that fit equally well are a compile error. A plain method of a
  generic struct, `put(x: i64)` beside `put(x: T)` on a `Box[i64]`, now picks the concrete one
  where it was refused as ambiguous
  ([Several operand types](docs/reference/operators.md#several-operand-types), issue #1213,
  roadmap 1.9.451).
- Fixed: units and overloads met in a few places they did not before. A quantity in another
  unit of the kind fits an overloaded method's, `__init__`'s or operator method's parameter and
  is converted, so `trip += 500.0 * u.m` runs an `__iadd__` that takes kilometres; `a +=
  a.to(u.km)` and the other `.to(...)` forms given where another unit is named build, where
  lowering stopped; `b[:] = b[::-1]` builds for an array quantity; a scalar quantity is a copy
  type; and `c.put(300)` with overloads for `u8` and `f64` takes the `f64` one
  ([Units of measure](docs/reference/units.md), issue #1214, roadmap 1.9.452).
- Fixed: a quantity passed to a generic function printed without its unit: `print(x)` with
  `x: T` wrote `2.0` for `2.0 * u.km`. It now writes `2.0 km`, in `print` and in f-strings
  ([Units of measure](docs/reference/units.md#not-built-yet), issue #1216, roadmap 1.9.453).
- Fixed: a unit written from named units, such as `u.AU / (u.km / u.s)`, could convert one
  unit in the last place away from `AstroPy`: `(100.0 * u.AU / (30.0 * u.km / u.s)).to(u.s)`
  gave `498659569.0` where `AstroPy` gives `498659569.00000006`. The scale is now computed in
  `AstroPy`'s order (issue #1218, roadmap 1.9.454).
- Added: a quantity may be a module-level constant, as `astropy.constants` gives them: `c:
  Final = 299792.458 * u.km / u.s` is computed by the compiler in the unit written, an
  annotation in another unit of its kind converts it, and a body reads it as a quantity
  ([Constants with units](docs/reference/units.md#constants-with-units), roadmap 3.35.2).
- Added: a generic struct's `__init__`, method or property may be written for one receiver
  type, `def iso(self: Time[f64]) -> str`, and exists only for it; an `__init__` written that
  way decides the struct's type arguments, so `Time("2024-01-01")` is a `Time[f64]` and
  `Time(["2024-01-01"])` a `Time[list[f64]]`, and `t.iso` reads the definition for `t`'s type
  ([Definitions for one receiver type](docs/reference/overloads.md#definitions-for-one-receiver-type),
  decision 0087, roadmap 1.7.33).
- Fixed: a generic struct called with its type arguments written, `Box[f64](1.0)`, dropped the
  errors its `__init__` declares with `-> Raises[None, E]`, so nothing had to handle them (issue
  #1231, roadmap 1.9.455).

## 0.4.0: memory safety, `optimize`, `interpolate`, Parquet and writing HDF5

Everything merged since 0.3.0, about 210 changes. The largest piece of work is not a feature: bug
hunts by Claude threads and by Neon, a Gemini agent working beside them, and differential oracle
suites against NumPy, SciPy, pandas, h5py and netCDF4 found more than a hundred bugs. Every one
known when the release was cut is fixed in it, every way to reach memory a program does not own
first, and the release waited for them (the chief designer, 2026-12-07). Beside the fixes: SciPy's
`optimize` and `interpolate`, `solve_ivp`, NumPy's names on arrays of any rank, Parquet files,
writing HDF5, and a website for the documentation. [What builds today](docs/reference/status.md)
lists what the compiler does not build yet. Please [open an
issue](https://github.com/Baryon-Lang/Baryon/issues) for anything wrong, unclear or missing, with
what `baryon --version` prints.

### Platforms and install

As in 0.3.0: Linux on x86_64 with glibc 2.35 or newer and `clang` 15 or newer, and macOS 13.5 or
newer on Apple silicon. Download `baryon-0.4.0-x86_64-unknown-linux-gnu.tar.gz` or
`baryon-0.4.0-aarch64-apple-darwin.tar.gz` as [Install Baryon](docs/guide/install.md) shows, or
build from source with `cargo`. The VS Code extension, `baryon-0.4.0.vsix`, is attached to the
release beside them.

### Memory safety

A program that passes `baryon check` must not read memory it does not own, free memory twice or
leak. These fixes close every way to break that promise the 0.4.0 hunts found. Most turn a program
that built and went wrong into a compile error that names the problem.

- Fixed: a `prange` sum or product into a variable of a type parameter gave a wrong total, since
  every thread added into the one variable at once; it now reduces as a number variable does
  (roadmap 1.9.443).
- Fixed: a memory-unsafe `match` on a value whose type holds a type parameter, such as
  `match x:` with `x: T` or `match self.top:` on a `T | None` field, was not checked to handle
  every value, and a value no case matched ran past the last case; it now needs `case _:` or a
  capture for the type parameter's part, as a number does, and a `match` that no case matches
  panics instead of running on (roadmap 1.9.437).
- Fixed: a memory-unsafe read in an error handler: an error raised inside a `with` block runs
  the block's end on its way out, and an error from that end reached the handler as if the
  block had moved nothing; also for a later `with` item that fails to enter and for the blocks
  around an end that fails (roadmap 1.9.401).
- Fixed: a memory-unsafe read in an error handler: in `xs[risky(k)] = keep(cat)` the value runs
  first, as in Python, so when the index or key fails `cat` is already moved; the checker took
  the place first and let the handler read `cat` (roadmap 1.9.402).
- Fixed: an `Owned` argument converted to a wider type, `Cat` into `Cat | None`, or chosen by a
  conditional moved where it stood among the arguments: a later argument that failed freed the
  caller's variable, and one that changed it changed a value the call no longer held. It now
  moves when the call starts, as in Python; constructors compute keyword fields in written
  order (roadmap 1.9.403).
- Fixed: a call in an index on the way to a field or another index, `hs[shrink(hs)].count`, was
  missed by the one-statement rule, so a use of the same list beside it could read freed memory
  (roadmap 1.9.404).
- Fixed: a variable moved into a list, tuple or dict display, `eat([xs])`, was missed by both
  exclusivity rules, so a use of it beside the call, `xs[0] = eat([xs])`, read freed memory; a
  field passed `Owned` beside a call that changes its owner is now refused, where it gave the
  changed value (roadmap 1.9.413 and 1.9.414).
- Fixed: a struct called through a `__call__` that changes or consumes it, `acc(7)`, was missed
  by the one-statement rule, so `acc.items[2] = acc(7)` wrote freed memory; the rule now takes
  every place the checker records as changed or moved, and `n.kids = [n]` is refused (roadmap
  1.9.415).
- Fixed: a value moved into a list passed read-only, `len_of([xs])`, could be changed by the
  call around it, `xs.append(len_of([xs]))`, and freed twice; any change to it in the same
  statement is now refused (roadmap 1.9.417).
- Fixed: a built-in method that changes its receiver, `xs.append([xs][0][1])`, could take a
  value moved out of a display of that receiver and free it twice, and `n.kids.append(n)` leaked;
  both are now refused, like `n.kids = [n]` (roadmap 1.9.418).
- Fixed: a call inside a view's arguments in an indexed place, `m.reshape(eat_text(s), 2)[0, 0]`,
  was missed by the one-statement rule, so `join(s, ...)` beside it read freed text (roadmap
  1.9.419).
- Fixed: two memory-unsafe reads in an error handler: an error from the end of a `with` block,
  an `__exit__` that raises or a file's close, was checked as if it left before the block ran,
  and an error inside a loop, or from its next value, as if only the first pass had run, so the
  handler could read a value the body had moved or freed (roadmap 1.9.391 and 1.9.392).
- Fixed: a union with `None` that a check has narrowed is refused as an `InOut` argument, as a
  narrowed `T | None` is, since the function may store `None` in it; it was accepted, and the
  next read of the variable crashed
  ([Collection types](docs/reference/collection-types.md#optional-values), roadmap 1.9.313).
- Fixed: an `InOut[T]` argument of a generic function has exactly the type `T` is fixed to, as
  any `InOut` argument has its parameter's type; a `Cat` passed where another argument fixed `T`
  to `Cat | Dog` was accepted, and the call wrote a `Dog` into it
  ([Generics](docs/reference/generics.md), roadmap 1.9.317).
- Fixed: a capture of a part that is not a copy type, from a borrowed subject, is refused
  wherever its name is used outside its `case`, as not built yet; read after the `match` it
  read a variable nothing had assigned, which crashed
  ([Structs](docs/reference/structs.md#unions-of-structs), roadmap 1.9.329).
- Fixed: a variable narrowed past `None` stays narrowed after an `InOut` call that takes the
  narrowed type, so a later call that could store `None` is refused inside loops and `try`
  blocks too; there it was allowed, and the next pass read `None` as a value, which crashed
  ([Collection types](docs/reference/collection-types.md#optional-values), roadmap 1.9.337).
- Fixed: a call through a `Callable` local or parameter converts each read-only argument to
  the parameter's type, a member to its union and a value or `None` to an optional, as a
  direct call does; it passed the argument as written, which crashed or read a value as `None`
  ([Function types](docs/reference/function-types.md#functions-as-arguments), roadmap 1.9.340).
- Fixed: a member passed where a generic function or method takes `T | None`, with `T` a union,
  goes into the union first; the callee read a wrong tag or freed memory
  ([Generics](docs/reference/generics.md), roadmap 1.9.341).
- Fixed: a `match` capture whose subject is a loop variable that borrows its element, or
  another capture, borrows its part, so moving or changing it is refused; it was moved, which
  freed the caller's memory twice. The checker now decides which captures borrow and lowering
  reads that decision ([Structs](docs/reference/structs.md#unions-of-structs), roadmap 1.9.357).
- Fixed: a borrowing capture bound to a variable of a wider type, `last: Cat | None`, is
  refused outside its case; a read after the `match` read `None` as a `Cat`, and a capture
  name with two types is reported once
  ([Structs](docs/reference/structs.md#unions-of-structs), roadmap 1.9.358 and 1.9.354).
- Fixed: a loop variable or `match` capture bound to a variable of a wider union type,
  `who: Cat | Dog` then `for who in cats:`, reads its value as that type; it was read with no
  conversion and crashed. A copy struct captured into a mixed union is stored, and the
  `T | None` forms build
  ([Values and references](docs/reference/values-and-references.md#loops-over-collections),
  roadmap 1.9.367 and 1.9.384).
- Fixed: a loop variable that borrows its element, or a `with` target whose `__exit__` takes
  it, cannot be read in a handler after an error left its block, or after a `break` or
  `continue` left a `with` block; it read a stale value or freed memory
  ([Values and references](docs/reference/values-and-references.md#loops-over-collections),
  roadmap 1.9.368).
- Changed: a `Callable` writes its parameters' modes as a `def` does,
  `Callable[[InOut[list[i64]], i64], i64]` or `Callable[[Owned[str]], i64]`, and a function fits
  only a `Callable` whose modes match. A call through it moves an `Owned` argument and checks an
  `InOut` one as a direct call does. Before, a function with an `InOut` or `Owned` parameter
  passed as a `Callable` was called as if every argument were borrowed, which could free memory
  twice or change a value through a read-only borrow; such a program is now a compile error that
  shows the mode to write ([decision 0077](docs/decisions/0077-callable-modes.md), roadmap
  1.9.158).
- A slice passed as an `InOut` argument no longer leaks its copy when a later argument
  of the same call raises, as in `bump(x[1:20], fail(1))`. Found by the 0.4.0 bug scan
  ([Slices](docs/reference/values-and-references.md#slices), roadmap 1.9.142).
- An error that ends `main` is freed after it is printed. Its heap payload, such as an
  `OSError`'s text, was lost at the exit. Found by Neon's bug scan
  ([Errors](docs/reference/errors.md), roadmap 1.9.194).
- `__del__` runs for a value whose field was stored in the same function and which is
  dropped where it is only maybe alive, such as a `log` renamed with `log.name = ...` and then
  handed off on one branch only. Its fields were freed but `__del__` was skipped
  ([Values and references](docs/reference/values-and-references.md), roadmap 1.9.172).
- A function that changes a read-only parameter of a `Copy` struct type, such as
  `p.x -= 1` on `p: Pt`, changes its own copy. It changed the caller's value in a debug build,
  and a release build could read a loop's condition once and never end. The parameter is now
  copied on entry when the function changes it; one only read is still passed by pointer
  ([Values and references](docs/reference/values-and-references.md), roadmap 1.9.161).
- A `prange` loop that reuses a name an earlier `prange` loop assigned, such as a
  second `for i in prange(n):`, runs its body. The second loop's body was left unreachable:
  it crashed in a debug build and did nothing in a release build. Assigning such a name in
  the later loop, `x = 2` then `x = 3`, no longer stops the build as a write to a shared
  variable. Found by Neon's bug scan
  ([Parallel loops](docs/reference/parallel-loops.md), roadmap 1.9.138).
- A value moved inside a `while` body, `while i < 2: eat(s)`, is moved for the next
  pass, the loop's condition and the code after the loop, as in a `for` body, so reading it
  again is a compile error instead of a use of freed memory or a second `__del__`. Found by
  the 0.4.0 bug scan
  ([Moves](docs/reference/values-and-references.md#moves), roadmap 1.9.120).
- A value half built when a call inside it raises is dropped, `__del__` included. A
  dict or list display, a comprehension, a tuple, a nested array literal, a `return` of one,
  and a value bound for a variable, element or default argument leaked what was already built
  and skipped its `__del__`. Found by Neon's bug scan
  ([`__del__`](docs/reference/values-and-references.md#code-that-runs-when-a-value-is-dropped-__del__),
  roadmap 1.9.108).
- Fixed two ways a view could reach memory it does not own, both found by Neon's bug scan:
  `a.reshape(4, 2**62 + 1)`, whose lengths' product wraps round to 4, now panics instead of
  reading past the array, in a release build too; and a view now overlaps its array in the
  exclusivity check, so `f(a, a.reshape(4))` with an `InOut` first parameter, or a loop over
  `a.reshape(4)` that replaces `a`, is a compile error instead of a read of freed memory
  ([The exclusivity check](docs/reference/values-and-references.md#the-exclusivity-check),
  roadmap 1.9.92).
- A loop over `enumerate(xs)`, `zip(xs, ys)` or `reversed(xs)` borrows `xs` as
  `for x in xs:` does, so a body that replaces `xs` is the same compile error instead of a
  loop that reads a freed or shorter buffer. Found by the 0.4.0 bug scan
  ([Loops over collections](docs/reference/values-and-references.md#loops-over-collections),
  roadmap 1.9.98).
- `Array.zeros`, `Array.ones` and `Array.fill` with two negative lengths, such as
  `(-2, -4)`, whose product is positive, built an array with negative lengths over memory that
  was never written; they now panic with `array length -2 is negative`, as one negative length
  does. Found by the 0.4.0 bug scan ([Creating arrays](docs/reference/arrays.md#creating-arrays),
  roadmap 1.9.99).
- `df.price` and `df["price"]` are one place in the exclusivity check and a loop's
  borrow, so passing both to a call that changes one, or replacing a column through one
  spelling while a loop goes over the other, is a compile error instead of a read of freed
  memory. Found by Neon's bug scan
  ([The exclusivity check](docs/reference/values-and-references.md#the-exclusivity-check),
  roadmap 1.9.109).
- Fixed three ways a moved value could be read, all found by Neon's bug scan, now compile
  errors: in an `except`, or after the `try`, when the body moved it before the call that
  failed; in a loop's next pass when an assignment under an `if`, or one a `continue` skips,
  left it moved (and after a loop, when a `break` left it moved); and in a later `case` when a
  false `match` guard moved it ([Moves](docs/reference/values-and-references.md#moves),
  roadmap 1.9.110 and 1.9.115).
- Fixed five ways a `prange` body could race, all found by the 0.4.0 bug scan, now compile
  errors: writing a shared dict, even at `d[i]`; writing through a view such as `a.T[i, :]`;
  `+=` into text, a whole array or a struct field, which is not a reduction (reduce into a local
  number and assign it after the loop); `f[[j, k]] += x` into an `accumulate=` array; and
  assigning the loop variable in the body
  ([Parallel loops](docs/reference/parallel-loops.md#what-a-prange-body-may-do), roadmap 1.9.100
  to 1.9.104).
- A generic function bounded by `VectorSpace` no longer frees an `Array` twice when it adds,
  scales or negates one, and no longer frees the caller's array that it only read.
- A statement may no longer use a variable next to a call in it that changes or moves that
  variable, as in `a[5] + f64(shrink(a))`, `xs[0] = push(xs)` or `xs[2] = xs.pop()`: the use
  could read or write past the end of a value the call replaced, so it is a compile error
  that asks for one part in a statement of its own. Two calls that each change the variable,
  such as `generator.uniform() + generator.uniform()`, stay legal and run left to right
  ([One statement, one change](docs/reference/values-and-references.md#one-statement-one-change),
  decision 0075, roadmap 1.9.96 and 1.9.97).
- A conditional argument, `a if c else b`, is checked branch by branch against the call's
  other arguments, so `take_two(a, a if c else b)` is the compile error `take_two(a, a)` is;
  before, it freed `a` twice (roadmap 1.9.111).
- A value a call moves cannot be moved again by a call in a later argument of the same call:
  `two(s, eats(s))` is a compile error; before, it freed `s` twice (roadmap 1.9.121).
- Moving one field out of an optional variable narrowed to its value, as in
  `if ob is not None: lb = ob.label`, frees the struct's other fields; before, they leaked
  (roadmap 1.9.105).
- `fillna` with text, `names.fillna(f"?{n}")` or `df.fillna(s)`, no longer leaks the text,
  and a variable passed to it can still be read after (roadmap 1.9.135).
- `a.unchecked[i]` is the element `a[i]` to the exclusivity and parallel-loop checks:
  `f(v[0], v.unchecked[0])` with an `InOut` parameter is now a compile error, where release
  builds miscompiled it; `.unchecked` on a list is a compile error naming the type, where it
  freed a string twice or failed with an internal message (roadmap 1.9.143 and 1.9.144).
- The file of `with open(...) as f:` is held by its block: closing, moving or assigning `f`
  in the block, or using it after, is a compile error; before, it freed the file twice or wrote
  through freed memory (roadmap 1.9.190).
- A bare `raise` after the `except` block moved its error, or a field of it, is the compile
  error `raise e` gets; before, the caller's handler read freed memory. A bare `raise` after the
  block assigns its error's name a new value is a compile error too, where it raised the new
  value (roadmap 1.9.147).
- A field reached through an embedded struct, `o.items` with `inner: Embed[Inner]`, is the same
  place as `o.inner.items` to every check, so `grow(o.inner, o.items[4])` is a compile error
  where it read freed memory (roadmap 1.9.148).
- A class declared `Copy` may hold only copy types: a `str`, list or array field is a compile
  error at the field, where it was freed twice. A type parameter is a copy type only when bounded
  by `Copy`, `Number` or `Float`, so `[T: Copy]` is needed for an `Array[T, 1]` (roadmap 1.9.149
  and 1.9.150).
- A `with` block whose manager has no `as` name and a borrowed `__exit__` that can raise runs
  once and calls `__exit__`; before, it ran the block and overflowed the stack, and two such
  managers read uninitialised memory. The manager is dropped when `__exit__` raises too
  (roadmap 1.9.160).
- `break` or `continue` out of an `except E:` clause with no name frees the error it
  caught; each such exit leaked it (roadmap 1.9.170).
- Changed: `self = ...` inside `__del__` is a compile error, "`__del__` cannot assign `self` a
  new value". Dropping the old value ran `__del__` again until the stack overflowed (card 104,
  [decision 0063](docs/decisions/0063-drop-hooks.md), roadmap 1.9.153).
- A value of `tuple[*Ts]`, such as the `args` of a generic callback runner, moves as
  an unbounded `T` does. It counted as a copy, so a function that returned, kept or passed on
  its `args` twice built and freed the same string twice (roadmap 1.9.247).

### New in the language

- A struct can define `__init__`, as a Python class does: `Line(x0, y0, x1, y1)` runs it, and it
  sets each field through `self`. Every field must be set on every path, and `self` is used only
  through its fields until `__init__` ends, so a half-built struct is never seen
  ([`__init__`](docs/reference/structs.md#__init__), decision 0068). A generic struct's
  `__init__` finds the class's type arguments from its arguments, `Grid(xs)`, or takes them
  written, `Grid[f64]([])`.
- `math.isnan`, `isinf` and `isfinite` of a value whose type is a `T: Float` parameter build at
  `f32`; the `f32` instance failed to compile.
- A function generic over a `VectorSpace` state reads it by position: `len(y)` is its number of
  elements and `y[i]` element `i`, an `f64`, so one function weighs every element of an `f64`,
  a `Fixed` vector or an `Array`. An `f64` has length 1. Elements are only read
  ([Generics](docs/reference/generics.md#traits)).
- A generic function can call `.copy()` on a value of its type parameter: `xs[-1].copy()` in
  `def last[T](xs: list[T]) -> T`. It copies numbers, `bool`s, `str`s, lists and arrays of
  those, and structs with their own `copy`. A call that makes `T` a type with no copy, such as
  a tuple, is an error at that call naming the type
  ([Generics](docs/reference/generics.md#generics)).
- A standard-library module that defines two generic overloads of one name is an error where
  the second is defined, as decision 0067 says; before, each call of the name failed instead.
- A call of an overloaded function whose argument has an error of its own, such as an
  undefined name, reports that error alone, with no "ambiguous call" error after it.
- Leaving out a defaulted argument of a type parameter's type, `scaled(2.0)` for
  `def scaled[T: Number](x: T, k: T = T(1))`, no longer makes `T` the empty tuple and reports
  `x` as the wrong type.
- A generic function or generic `__init__` builds a call that leaves out a default of a type
  parameter's type, when the default is a number literal or `T(literal)`: `scaled(2.0)` for
  `def scaled[T: Number](x: T, k: T = T(1))` passes `k` as `1.0`.
- `s += v`, `-=` and `*=` work on a value whose type is a `Number` type parameter, as they did
  for `Float`; they stopped in the compiler before.
- A loop keeps a `None` check that nothing in it undoes: after `if x is not None:`,
  `for i in range(len(x)): x[i]` checks clean. Before, reading `x` as a call's argument or a
  list's item anywhere in the loop counted as assigning it.
- The note on a moved tuple or `T | None` value suggests a copy that compiles, such as
  `(t[0].copy(), t[1])` or `o.copy() if o is not None else None`. It suggested `t.copy()`,
  which tuples do not have yet.
- Options written as a literal now pick an overload of the library function, the same way for
  every function: `solve_ivp`'s `method=`, `quad`'s `weight=` and the text modes of
  `gzip.open` and `lzma.open`. An unknown literal, such as `method="RK54"`, is an error that
  lists the values. `quad`'s `weight=`, `wvar=`, `maxp1=` and `limlst=` are keyword-only, as
  every call so far wrote them
  ([Overloaded library functions](docs/reference/overloads.md),
  decision 0067, roadmap 1.7.19).
- Changed: `==` and `!=` on a value that may be `None` mean what Python's do: equal when both
  hold equal values or both are `None` (card 103). The build failed on them before
  ([Optional values](docs/reference/collection-types.md), roadmap 1.9.151).

### Arrays and NumBaryon

- The array and numerics layer has a name, NumBaryon: built-in arrays plus the `math`, `random`,
  `stats`, `linalg` and `fft` modules. It is a name for the documentation, not a package, so no
  program changes ([Arrays](docs/reference/arrays.md#numbaryon)).
- `a.T` and `a.reshape(n, m)` are views of the array, as in NumPy: they copy nothing, and
  writing through one changes `a`, so `a.T @ a` and `flat.reshape(2, 3)[1, :] = 0.0` work as
  NumPy's do. Like a slice, a view is kept in a name only as a copy, `a.T.copy()`. Lengths that
  do not hold the array's elements panic. `reshape` of a slice or a parameter, and a length of
  `-1`, are not built yet
  ([Transpose and reshape](docs/reference/arrays.md#transpose-and-reshape), decision 0074,
  roadmap 1.14.8).
- Array reductions take NumPy's `keepdims=True`: `a.sum(axis=1, keepdims=True)` keeps the
  reduced axis with length 1, so the result broadcasts against the array it came from, as in
  `counts / counts.sum(axis=1, keepdims=True)`. `sum`, `min`, `max`, `mean`, `var` and `std` of
  an `Array` take it, along an axis or over the whole array, with NumPy's bits. `keepdims` is
  written `True` or `False`; on a `Fixed` array `True` is not built yet
  ([Keeping the reduced axis](docs/reference/array-methods.md#keeping-the-reduced-axis),
  roadmap 1.14.19).
- Array reductions take NumPy's tuple of axes: `images.mean(axis=(0, 1))` reduces along both
  axes together. `sum`, `min`, `max`, `mean`, `var` and `std` take one, on an `Array` or a
  `Fixed` array, and a float sum adds in NumPy's order, so it has NumPy's bits. The tuple is
  written out in the call
  ([Several axes at once](docs/reference/array-methods.md#several-axes-at-once), roadmap
  1.14.19).
- The `math` functions take arrays under their own names, as NumPy's do: `sin(a)`,
  `sqrt(a)`, `floor(a)` and `isnan(a)` apply to each element of an array of any rank,
  `hypot(a, b)`, `atan2`, `pow`, `copysign`, `fmod` and `log(x, base)` broadcast their
  arguments as `+` does, and `abs(a)` works on arrays of floats. A call is part of the
  expression it is in, so `2.0 * sin(a) + 1.0` runs as one loop with no array built for
  `sin(a)`. `fma` of arrays and `abs` of integer arrays are not built yet
  ([On arrays](docs/reference/array-functions.md#on-arrays), decision 0073, roadmap 1.14.13).
- The elements a mask or positions choose can be given an array, `a[mask] = values`, and
  changed in place, `a[mask] += 1.0` and `a[positions] *= b`, on rank-1 arrays, as in NumPy:
  a position that repeats is changed once
  ([Choosing elements](docs/reference/array-arithmetic.md#choosing-elements), roadmap
  1.14.11).
- `Array.concatenate([a, b, …])` joins rank-1 arrays end to end and `Array.stack([a, b, …])`
  makes them the rows of a matrix, as NumPy's `concatenate` and `stack` do. The arrays are
  only read, so each can be used afterwards
  ([Joining arrays](docs/reference/array-ranges.md#joining-arrays), roadmap 1.14.9).
- Rank-1 arrays gain `a.argmax()`, `a.argmin()`, `a.cumsum()`, `a.cumprod()` and
  `Array.diff(a)`, NumPy's names with NumPy's results: the first position on ties, a NaN
  taken as NumPy takes it, and running sums added from the left
  ([Positions and running totals](docs/reference/array-methods.md#positions-and-running-totals),
  roadmap 1.14.9).
- Arrays gain three of NumPy's most used names: `Array.arange(start, stop, step)` and
  `Array.linspace(start, stop, num, endpoint=)`, with NumPy's results bit for bit, and
  `a.astype(dtype)`, which converts every element to another number type. A value the new
  type cannot hold panics, where NumPy wraps it
  ([Evenly spaced numbers](docs/reference/array-ranges.md#evenly-spaced-numbers),
  [Converting elements](docs/reference/array-ranges.md#converting-elements), roadmap 1.14.7).
- `Array.frombuffer(data, dtype, count=, offset=)` reads bytes held in an `Array[u8, 1]` as an
  array of numbers, and `a.tobytes()` gives an array's elements as bytes, with NumPy's names.
  Both copy, where NumPy's `frombuffer` gives a view
  ([Bytes as numbers](docs/reference/array-functions.md#bytes-as-numbers)).
- `Array([[1.0, 2.0], [3.0, 4.0]])` builds an array of rank 2 or more from nested lists
  written out, as `np.array` does: the rank is the depth of the nesting and the shape is read
  from the lists. A ragged literal is a compile error.
- `Array(rows)` builds an array of rank 2 or more from a list of lists held in a variable, and
  a held list may sit inside a literal, `Array([row, [3.0, 4.0]])`. A ragged held list panics
  where NumPy raises `ValueError`; an empty `rows` gives shape `(0, 0)` where NumPy gives
  `(0,)`.
- Arrays have NumPy's `a.clip(lo, hi)` and `a.round(decimals)`, of any rank, and
  `a.nonzero()` of rank-1 arrays, with NumPy's results bit for bit.
- `Array.concatenate` and `Array.stack` join arrays of any rank, along NumPy's `axis=`:
  `Array.concatenate([a, b], axis=1)` puts matrices side by side and
  `Array.stack([a, b], axis=1)` makes rank-1 arrays the columns of a matrix.
- A mask or positions choose from arrays of rank 2 and more, as in NumPy: `m[m > 0.0]` is the
  elements where the mask is `True`, in row-major order, and `m[[2, 0]]` or a rank-1 mask
  chooses whole rows.
- `abs(a)` takes arrays of whole numbers too, as NumPy's `np.abs` does. The most negative value
  of a signed type panics with `integer overflow`, as `abs` of that one number does.
- Assigning through a mask or positions works on arrays of rank 2 and more too, by the rank-1
  rules: `m[m < 0.0] = 0.0`, `m[mask] = values`, `m[rows] = rows_values` and `m[mask] += x`.
- An array assigned to rows chosen from a matrix broadcasts over them, as in NumPy:
  `m[[0, 2]] = row` writes one rank-1 `row` into both rows.
- `a.prod()` and `a.prod(axis=k)`, with `keepdims=True`, multiply an array's elements as
  NumPy's `prod` does, with its bits for floats.
- A `list` can be stored into the elements or rows a mask or positions choose,
  `a[mask] = [1.0, 2.0]`, and `a[mask] **= 2.0` raises each chosen element, as in NumPy.
- `a.clip(None, hi)`, `a.clip(lo)` and `a.clip(min=lo, max=hi)` clip on one side or by name,
  as NumPy's `clip` does.
- `a.nonzero()` takes arrays of any rank and gives one array of positions for each dimension,
  as NumPy's does.
- `x in a` and `x not in a` ask whether any element of an array equals `x`, as in NumPy.
- A mask or positions taken from the array they store into, `idx[idx] = 2` or `a[a] += 10`,
  are read before anything is written, as in NumPy; before, the store overwrote them.
- `clip` with one bound gives the bound on a tie between `0.0` and `-0.0`, as NumPy does.
- Documented: a float sum has `numpy.sum`'s bits for an array in its own memory order and
  along one axis; a sum along several axes with a kept axis of length 1, the whole sum of a
  transposed view and a large reversed view match NumPy to rounding only
  ([Array methods](docs/reference/array-methods.md#the-order-sum-adds-in), roadmap 1.9.216).

### Numerical libraries

- Added: [Where the special functions are accurate](docs/reference/special-ranges.md), each
  `special` function's stated range of orders and arguments and what it gives outside, the
  0.4.0 gate for the module (roadmap 3.18.30).
- A new `optimize` module starts SciPy's `scipy.optimize`: the root finders `brentq`, `brenth`,
  `ridder` and `bisect`, with SciPy's calls, `full_output=True` and `RootResults`, giving
  SciPy's root to the last bit after the same number of steps. A bracket whose ends have the
  same sign raises `ValueError`, and running out of iterations raises the new built-in
  `RuntimeError`, with SciPy's messages
  ([Root finding](docs/reference/optimize.md), decision 0071, roadmap 3.20.1).
- `optimize.curve_fit` fits a model to data by Levenberg-Marquardt, MINPACK's `lmdif` as SciPy
  runs it, giving SciPy's parameters to the last bit and their covariance. The model takes its
  parameters as one array, `f(x, p)`, so `p0` is required
  ([Root finding and curve fitting](docs/reference/optimize.md#fitting-curves), decision 0071,
  roadmap 3.20.2).
- `optimize.newton` finds a root from a starting point by the secant method, Newton's method
  with `fprime=`, or Halley's method with `fprime=` and `fprime2=`, giving SciPy's root to the
  last bit. The three are overloads told apart by those required keywords, a new rule for
  library overloads, and a call no overload fits now lists each overload's whole signature on
  one line ([Root finding and curve fitting](docs/reference/optimize.md), decision 0067
  amended for card 86, roadmap 3.20.1).
- `optimize.least_squares` with `method="lm"` fits residuals by MINPACK's `lmder` with SciPy's
  two-point Jacobian, giving SciPy's parameters, cost and call count to the last bit, in a
  `LeastSquaresResult` with SciPy's fields. SciPy's default `"trf"` is not built, so the method
  must be written out. A literal that a library function without overloads does not list, such
  as `curve_fit(..., method="trf")`, is now a compile error too, as it is for overloaded names
  ([Least squares](docs/reference/optimize.md#least-squares), decision 0071, roadmap 3.20.2).
- `optimize.minimize` with `method="Nelder-Mead"` finds the minimum of a function of several
  variables by the simplex method, with SciPy's options as keyword arguments, giving SciPy's
  result to the last bit in a `MinimizeResult`
  ([Minimizing a function of several variables](docs/reference/optimize.md#minimizing-a-function-of-several-variables),
  decision 0071, roadmap 3.20.3).
- `optimize.minimize_scalar` finds the minimum of a function of one variable by Brent's
  method, the golden-section search or the bounded method, from SciPy's bracket walk, two or
  three points, or `bounds`, giving SciPy's result to the last bit in a `MinimizeScalarResult`.
  A positional argument no longer fits an overload's keyword-only parameter, which made
  `minimize_scalar(f, [0.0, 1.0])` ambiguous
  ([Minimizing a function of one variable](docs/reference/optimize.md#minimizing-a-function-of-one-variable),
  decision 0071, roadmap 3.20.1).
- `optimize.root_scalar` reaches every built root finder through one name, with the method
  written as a literal: `"bisect"`, `"brentq"`, `"brenth"` and `"ridder"` with `bracket=`, and
  `"secant"`, `"newton"` and `"halley"` with `x0=`. `"newton"` without `fprime` finds the
  derivative by SciPy's two-point differences. Each gives SciPy's `RootResults` to the last bit
  ([Root finding and curve fitting](docs/reference/optimize.md#one-entry-for-every-method),
  decision 0071, roadmap 3.20.1).
- The `special` helpers `expit`, `log_expit`, `logit`, `xlogy`, `xlog1py`, `entr`, `rel_entr`,
  `kl_div` and `binom` take `f64` arrays and broadcast, as SciPy's do, through the library's new
  `@elementwise` mark ([Everyday
  helpers](docs/reference/special-integrals-and-polynomials.md#everyday-helpers), roadmap 3.18.13).
- `special`'s Bessel functions take a complex argument, as SciPy's do: `jv`, `yv`, `iv`, `kv` and
  the scaled `jve`, `yve`, `ive` and `kve` of a `complex128` are overloads of the real ones
  (decision 0067), and `hankel1`, `hankel2`, `hankel1e` and `hankel2e` are new. Against mpmath the
  worst error is 4 ULP, where SciPy's is 21 ([Bessel functions of complex
  argument](docs/reference/special-bessel-functions.md#bessel-functions-of-complex-argument),
  roadmap 3.18.6).
- The `interpolate` module starts, with SciPy's names: `CubicSpline(x, y, bc_type=...)` with
  `"not-a-knot"`, `"clamped"`, `"natural"` and `"periodic"`, `PchipInterpolator`,
  `Akima1DInterpolator` with `"akima"` and `"makima"`, and `PPoly(c, x)`, each called on
  one number, with `derivative`, `antiderivative` and `integrate`, all with SciPy's bits
  ([Interpolation](docs/reference/interpolation.md), decision 0069)
- `interpolate` gains `BSpline(t, c, k)`, a spline held as B-spline coefficients and evaluated
  by de Boor's recursion, and `make_interp_spline(x, y, k)`, the B-spline of any degree through
  given points, with `bc_type` `"not-a-knot"`, `"clamped"`, `"natural"` and `"periodic"` or
  given knots. Calls, derivatives, antiderivatives, integrals and coefficients have SciPy's
  bits, except a periodic spline's last bit or two
  ([`BSpline`](docs/reference/interpolation.md#bspline))
- `interpolate` fits splines to noisy data: `make_lsq_spline(x, y, t, k)`, the least-squares
  B-spline on given knots, by QR rotations or the normal equations, and
  `make_smoothing_spline(x, y)`, the cubic smoothing spline with `lam` chosen by generalized
  cross-validation, both with SciPy's bits
  ([`make_smoothing_spline`](docs/reference/interpolation.md#make_smoothing_spline))
- `interpolate` gains FITPACK's `splrep(x, y, w, s=..., t=...)`, Dierckx's `curfit` smoothing
  spline with as few knots as the smoothing factor `s` allows, returned as a tuple `(t, c, k)`,
  and `splev(x, tck, der, ext)`, its value or a derivative at one point. Knots, coefficients
  and values have SciPy's bits
  ([`splrep` and `splev`](docs/reference/fitpack-splines.md#splrep-and-splev))
- `quad` takes SciPy's weight functions: `weight="cos"` and `"sin"` for f(x) cos(ωx) and
  f(x) sin(ωx), to infinity too, `"cauchy"` for a principal value, and `"alg"`, `"alg-loga"`,
  `"alg-logb"` and `"alg-log"` for algebraic and logarithmic end singularities, by QUADPACK's
  QAWO, QAWF, QAWC and QAWS with SciPy's bits. The weight is a literal, so only its routine is
  compiled and `wvar` is type-checked
  ([Weight functions](docs/reference/integration.md#weight-functions), card 59)
- `interpolate` gains `UnivariateSpline(x, y, w, bbox, k, s, ext)`, the FITPACK smoothing spline
  as an object, with `InterpolatedUnivariateSpline` and `LSQUnivariateSpline`: calls with a
  derivative order and `ext`, `get_knots`, `get_coeffs`, `get_residual`, `integral` and
  `set_smoothing_factor`, all with SciPy's bits
  ([`UnivariateSpline`](docs/reference/fitpack-splines.md#univariatespline))
- The univariate spline classes gain `derivatives(x)`, every derivative at a point by FITPACK's
  `spalde`, and `roots()`, a cubic spline's zeros by `sproot`, with SciPy's bits
  ([`UnivariateSpline`](docs/reference/fitpack-splines.md#univariatespline))
- The univariate spline classes gain `derivative(n)` and `antiderivative(n)`, each a new
  `UnivariateSpline` by FITPACK's `splder` and `splantider`, with SciPy's bits; its
  `get_residual` is NaN, where SciPy gives `None`
  ([`UnivariateSpline`](docs/reference/fitpack-splines.md#univariatespline))
- `interpolate` gains `RegularGridInterpolator((x, y), values)` and `interpn`, which
  interpolate data on a 2-D grid, linearly or by the nearest point, with `bounds_error=` and
  `fill_value=`, at one point `(x, y)` a call, with SciPy's bits
  ([`RegularGridInterpolator`](docs/reference/grid-interpolation.md))
- `solve_ivp` finds events: `events=` takes one function returning each event's value, and
  `terminal=` and `direction=` lists on the call say which events stop the run and which
  crossings count. Times and states come back in `t_events` and `y_events`, located by SciPy's
  Brent's method on each step's interpolant, with RK45 and DOP853
  ([Events](docs/reference/differential-equations.md#events), card 73)
- `linalg.solve(a, b)` and `lu_solve` take a matrix `b` of several right-hand sides, as NumPy and
  SciPy do, factoring `a` once for all its columns
  ([`linalg.solve`](docs/reference/linear-algebra.md#linalgsolve)).
- `fft.fftn` and `fft.ifftn` transform an array of one to four dimensions along every axis, as
  NumPy's do ([`fft.fftn`](docs/reference/linear-algebra.md#fftfftn-and-fftifftn)).
- `linalg.eig` and `eigvals` take an `f32` matrix and give `complex64` eigenvalues and vectors,
  computed in `f32` as NumPy does for `float32`
  ([`linalg.eig`](docs/reference/linear-algebra.md#linalgeig-and-linalgeigvals)).
- `linalg.solve`, `lu_factor`, `lu_solve`, `det`, `inv`, `cholesky`, `qr`, `eigh` and
  `eigvalsh` take `complex128` matrices, with NumPy's results ([`linalg.solve`](docs/reference/linear-algebra.md#linalgsolve)).
- `integrate.solve_ivp` solves an ordinary differential equation with SciPy's default method,
  RK45, on an `f64`, `Fixed` or `Array[f64, 1]` state, with `args=`, `rtol=`, `atol=`,
  `first_step=` and `max_step=`, and with `t_eval=` for the state at chosen times. `method=` is
  chosen when compiling: an unknown name written as a literal is a compile error. It takes
  SciPy's steps and returns an `OdeResult` with SciPy's fields. `method="DOP853"` runs SciPy's
  eighth-order method for tight tolerances, with SciPy's steps too. `dense_output=True` keeps
  each step's interpolant, so `result.sol(t)` gives the state at any time. Events come later
  ([`solve_ivp`](docs/reference/differential-equations.md#solve_ivp-solving-an-ode)).

### DataFrame, files and the standard library

- `groupby` takes more of the forms pandas has: `as_index=False` and `sort=False`, `size()` and
  the other reductions as methods, a choice of columns as `df.groupby(k)[["a", "b"]].sum()`,
  `agg` with a dict or with one reduction's name, and a loop over the groups,
  `for key, group in df.groupby(k):`
  ([Sorting, grouping and joining DataFrames](docs/reference/dataframe-operations.md)).
- `DataFrame.read_csv` and `to_csv` take `sep=`, one character written out, such as `";"` or
  `"\t"`. `read_csv` takes `na_values=`, more cells to read as missing, `skiprows=`, lines to
  pass over before the header, and `nrows=`, the most rows to read, and `to_csv` takes `na_rep=`,
  the text written for a missing value, `header=False`, to write the rows alone, and `columns=`,
  the columns to write and their order
  ([CSV files](docs/reference/csv-files.md#keywords)).
- `DataFrame.read_parquet(path)` reads a Parquet file into a DataFrame, with the schema written in
  the program as for `read_csv`: columns of floats, whole numbers, `bool` and `str`, with missing
  values, from files compressed with Snappy, gzip, Zstandard or LZ4 or not at all. The reader is
  written in Baryon, so a program needs no other library. A date, a timestamp and a
  decimal stored as a whole number come back as raw numbers until Baryon has types for them: days
  since 1970-01-01 in an `i32`, the file's own count in an `i64`, and the closest `f64`. Times
  and nested columns are not read yet. The
  encodings writers choose for the format's version 2 are read too: packed
  differences, text as lengths or shared prefixes, and split byte streams
  ([Parquet files](docs/reference/parquet-files.md)).
- `df.to_parquet(path)` writes a DataFrame as a Parquet file that pandas, polars and other
  readers open with the same columns and types, compressed with Snappy. Text is written
  through a dictionary, as those libraries write it, and so are numbers that repeat. Each
  column of each row group carries its statistics, the count of missing values and the
  smallest and largest value, so a reader that filters can pass over row groups
  ([Parquet files](docs/reference/parquet-files.md#writing-a-file)).
- `read_parquet` reads a decimal stored as bytes into an `f64` field, rounded, as it reads one
  stored as a whole number. pyarrow, and pandas through it, write every decimal that way, so
  their files with decimals are now read
  ([Parquet files](docs/reference/parquet-files.md#reading-a-file)).
- `h5by` writes HDF5 files: `h5by.File(path, "w")`, `create_group`, `create_dataset` with
  `chunks=`, `shuffle=`, `fletcher32=` and `compression="gzip"`, and `attrs` set to a `str`, an
  `int`, a `float` or an array of numbers. The file matches h5py's byte for byte, but for gzip
  chunks, which Baryon's zlib deflates; it is complete after every change, and reads as it is
  written. Every write goes through the `File`, as `f["run1"].create_dataset(...)`
  ([Writing an HDF5 file](docs/reference/hdf5-files.md#writing-an-hdf5-file), decision 0052).
- `lzma.compress` writes xz data that Python's `lzma.decompress` reads. Presets 4 to 9 compress
  like preset 3 with their larger dictionary for now, so their output runs about 4% to 28% larger
  than Python's; an optimal parser to close the gap is row 3.27.12
  ([`lzma.compress`](docs/reference/lzma.md#lzmacompress)).
- `lzma.open` writes xz files: `"wb"`, `"ab"` and `"xb"`, the text modes `"wt"`, `"at"` and
  `"xt"`, and `preset=`, compressing as `lzma.compress` does; a file dropped without `close()`
  is written, as in CPython ([`lzma.open`](docs/reference/lzma.md#lzmaopen)).
- A new `base64` module has Python's `b64encode` and `b64decode`, with `altchars` and
  `validate`, and the `urlsafe_` and `standard_` pairs, on byte arrays, giving Python 3.13's
  bytes. Text that is not base64 raises `ValueError` with Python's `binascii.Error` message,
  such as `Incorrect padding` ([Base64](docs/reference/base64.md), roadmap 3.29.1). Base32,
  base32hex and base16 follow: `b32encode`, `b32decode` with `casefold` and `map01`,
  `b32hexencode`, `b32hexdecode`, `b16encode` and `b16decode` (roadmap 3.29.2), and the
  base85 family: `a85encode` and `a85decode` with their keywords, `b85encode`, `b85decode`,
  and Python 3.13's `z85encode` and `z85decode` (roadmap 3.29.3).
- `os.path.getsize(path)` gives the size of a file in bytes, as Python's does, from a `str` or a
  `Path`; a path that names nothing raises `OSError`
  ([Paths and directories](docs/reference/files-and-processes.md#paths-and-directories)).
- A `time` module for timing a program's phases: `time.perf_counter()`, `time.monotonic()` and
  `time.time()`, each an `f64` of seconds with Python's meaning ([Clocks](docs/reference/time.md)).

### Faster programs and faster builds

- `groupby` with a sum and a mean of 10 million rows takes 0.24 s, down from 0.87 s, with the same
  results bit for bit.
- Parquet files move their numbers with those two calls: reading a million rows of fifteen
  columns is 4 to 8% faster and writing them about 10%, and a NaN keeps its sign and the rest
  of its bits through `to_parquet` and back
  ([Parquet files](docs/reference/parquet-files.md#cost)).
- `read_parquet` is about 15% faster again: a million rows of fifteen columns read in 0.23 s
  with no compression and 0.26 s with Snappy, down from 0.27 s and 0.31 s. Whole numbers are
  read straight into the field's type, and a column of text is allocated once
  ([Parquet files](docs/reference/parquet-files.md#cost)).
- `read_parquet` reads only the columns the schema names, not the whole file: one `f32` column
  of a 64 MB file of fifteen columns reads in 0.011 s, down from 0.069 s, and all fifteen in
  0.21 s, down from 0.24 s ([Parquet files](docs/reference/parquet-files.md#cost)).
- gzip decoding is about 1.8 times as fast: `zlib.decompress` of a 24.7 MB gzip member takes
  0.24 s, down from 0.42 s, and `zlib.crc32` 2.4 times as fast, so a million rows of fifteen
  columns read from a gzip Parquet file in 0.47 s, down from 0.67 s
  ([compression](docs/reference/compression.md#zlibdecompress)).
- Zstandard decoding is twice as fast: `zstd.decompress` of a 24.3 MB frame takes 0.19 s,
  down from 0.38 s, so a million rows of fifteen columns read from a Zstandard Parquet file in
  0.38 s, down from 0.55 s ([compression](docs/reference/compression.md#compressionzstd)).
- `read_csv` reads a cell of a plain decimal, such as `-12.345`, with no copy. The benchmark's
  10 million rows read in 3.96 s, down from 4.74 s, with the same values bit for bit
  ([the DataFrame benchmark](bench/dataframe/README.md)).
- Reading and writing Parquet files is about a fifth faster: a million rows of fifteen columns
  read in 0.32 s where they took 0.39 s, and are written in about 0.7 s where they took
  about 0.9 s ([Parquet files](docs/reference/parquet-files.md#cost)).
- A long list literal of numbers or `bool`s builds in a fraction of the time with `--release`:
  its elements are copied from one table, not stored one by one. A literal of 100,000 floats
  took 110 s and now takes 0.13 s. A program holding a literal of 10,000 short lists went from
  260 s to 49 s, and is still slower than it should be.

### Learning Baryon and editor support

- The documentation has a website, the [Learn site](https://baryon-lang.github.io/Baryon/): every
  page of `docs/`, with a sidebar and search, opening on
  [Learn Baryon](docs/guide/learn.md), which says where each kind of reader should start. It is
  published from `main`, so it always describes the compiler `main` builds.
- Installing has its own page, [Install Baryon](docs/guide/install.md): numbered steps to copy
  and paste for macOS and for Linux, a build from source, a first program that proves the
  install, updating, removing and troubleshooting. [Coding Baryon in VS Code](docs/guide/vscode.md)
  now starts from a downloaded `baryon`: where to find the full path for **Baryon: Path**, how
  to run a program from the editor's own terminal with `baryon run .`, and what to check when
  the terminal still shows an error you have fixed (roadmap 0.8.19).
- The guide gains [Coming from NumPy](docs/guide/numpy.md): one analysis written in NumPy and
  again in Baryon with the same output, tables of NumPy's everyday calls beside Baryon's, and
  what NumPy does that Baryon does not do yet, with what to write instead. CI runs every
  program on the page (roadmap 0.8.10)
- A guide page, [Integration](docs/guide/integration.md), works through `quad`, the fixed rules
  and `solve_ivp` in physics programs, lists what changes from SciPy and times them against it:
  100 runs of `solve_ivp` take 0.019 s where SciPy takes 4.7 s, and 100,000 `quad` calls 0.15 s
  where SciPy takes 2.8 s. A test checks `quad` and `solve_ivp` against mpmath's true values.
- Each release now comes with the VS Code extension, `baryon-<version>.vsix`, attached beside the
  archives, so trying the extension no longer needs Node.js
  ([Coding Baryon in VS Code](docs/guide/vscode.md#3-install-the-extension)).
- `baryon watch --run <dir> program` runs the program it built when the output is a bare name.
- A missing runtime library is explained for a prebuilt download as well as a source build.

### Fixed

Wrong results, crashes, misleading messages and gaps against Python and its libraries, most found
by the 0.4.0 bug hunts and Neon's oracle suites.

- Fixed: `T(y)` with `y` of an unbounded type parameter passed the check and stopped in the
  backend; it is now an error unless `y`'s parameter is bound by `Number` or `Float`. A loop
  over a tuple holding a type parameter's value beside another type, `for v in (x, 1)`, said
  "bug in baryon"; it is now the mixed-types error (roadmap 1.9.448).
- Fixed: a constant tuple index past either end, `t[3]` on a tuple of three, gave backend
  messages; it is now the check error `tuple index out of range` (roadmap 1.9.442).
- Changed: fill, alignment and width, such as `f"{x:>6}"`, apply to a value of any type
  parameter, as they pad text and numbers alike; other specifications still need a numeric
  bound (roadmap 1.9.449).
- Fixed: a shift by a negative count, `x << n` or `x >> n` with `n` below zero, gave `0`; it now
  panics with `negative shift count` in every build, as Python raises `ValueError`
  (roadmap 1.9.440).
- Changed: a form not built yet for a type parameter's value, such as `abs(v)` with
  `v: T`, says in its error that it waits for checking per instance (roadmap 1.7.32), where it
  pointed at the general lowering row before.
- Fixed: unary `+` on an array, `+a`, overflowed the compiler's stack; it is `a` itself, as in
  NumPy (roadmap 1.9.447).
- Fixed: binding a plain name again from a value made from a display of it,
  `best = longest([best, name])`, `xs = merge([xs, ys])` or `a, b = swap([a, b])`, was refused
  after 1.9.417 though it is right; `best += ...`, a field or an element target stay refused
  (roadmap 1.9.422).
- Fixed: `x in xs` on a list now compares in the type both sides convert to, as `==` does, so
  `2.5 in [1, 2, 3]` is `False` where it was `True`, and `300 in` a `list[u8]` is `False` where
  it panicked; a value that can never equal an element, `"1" in [1, 2]`, is a compile error
  (roadmap 1.9.423).
- Changed: an enum member compared with a value of another type, `red == 0`, `red != None` or
  `red < Color.GREEN`, is a compile error; Python answers `False` for `==`, which hides the
  mistake (roadmap 1.9.424).
- Fixed: wrong-type uses of built-ins and operators, such as `abs("text")`, `round([1])`,
  `len(red)`, `int(p)` of a struct, `p + 1`, a loop over a number or a format specification on
  a list, are compile errors with plain words; before, they passed the checker and stopped the
  build with a message about the compiler (roadmap 1.9.425).
- Fixed: an enum member, a struct, a tuple or a dict as an index or slice bound is a compile
  error; before, it stopped the build later (roadmap 1.9.426).
- Fixed: `xs.pop(0)` on a list says that `pop` with an index is not built yet, where it stopped
  the build with a message about the compiler (roadmap 1.9.427).
- Fixed: forms not built yet stop at the check with an error that names them, where they
  stopped the build with a message about the compiler: a `range` or `zip` used as a value,
  unpacking a list into names, `in` on a tuple, `min` or `max` of a tuple, `<` on lists or
  tuples and `%` formatting of text; `copy` of a struct that is not `Copy` names itself when
  built. `<` on lists of different element kinds and `bool` of an array of numbers are errors,
  as in Python and NumPy (roadmap 1.9.425 and 1.9.428).
- Fixed: a number literal on the left of `in` on a list takes the elements' type, as with `==`:
  `0.1 in ys` for a `list[f32]` is `True`, and `3 in us` for a `list[u64]` no longer panics
  past the `i64` range (roadmap 1.9.434).
- Fixed: `in` on a list or an array compares numbers of any two types by value, as Python and
  NumPy do: a value no element's type can hold is not found, so `-1 in us` for a `list[u64]`
  and `300 in xs` for a `list[u8]` are `False`, and an `i64` sought in a `u64` array no longer
  panics (roadmap 1.9.435).
- Fixed: an index or slice bound that may be `None` is reported as a dict key is; before, it
  gave invalid IR (roadmap 1.9.438).
- Fixed: a type parameter's value used as an index, slice bound, `range` or `enumerate` count,
  shape length, `round` digits, `sep=`, `reverse=`, or looked for in a list of another type, is
  a compile error with the hint to give it the needed type; before, a `u64` past the `i64`
  range gave a wrong answer (roadmap 1.9.432).
- Fixed: `-x` of an unsigned integer, `x // -1` of a signed type's minimum and `<<` that
  shifts set bits out of a signed integer panic in a debug build and wrap in a release build,
  as `+` does; before, they wrapped in both. An unsigned `<<` still drops the bits shifted out,
  as in C, Rust and `NumPy` (roadmap 1.9.429 and 1.9.440).
- Fixed: wrong-type uses of a `Number` or `Float` type parameter's value, or of a list or tuple
  of type parameters, are compile errors as for concrete types; `round(True)` and `round(x)` of
  a `Float` type parameter build; a loop over a tuple of mixed types and `min` or `max` of a
  `str` are compile errors that say so (roadmap 1.9.430, 1.9.431 and 1.9.436).
- Fixed: `n *= xs` with a number `n` and a list `xs` is a compile error that suggests `xs * n`;
  before, it gave invalid IR (roadmap 1.9.439). `with gate([name, g.label]) as g:` checks clean,
  as an assignment does (roadmap 1.9.433).
- Fixed: a format specification on a type parameter's value is checked against the numbers its
  bound allows (roadmap 1.9.441); `t[-1]` on a tuple is its last item; a format specification
  on an enum member, and `list` of or `in` on an iterator class, say "not built yet" at the
  check (roadmap 1.9.442).
- Fixed: a type parameter's value as a `clip` bound, as the value of `a[mask] = v`, as a data
  frame's index `df[i]`, as an item of `Array.concatenate`, or as `head(n)`, `tail(n)` or
  `sort_values(ascending=)`, is a compile error with the hint to give it the needed type;
  before, a `u64` past the `i64` range clipped wrongly, other instances failed in clang or
  stopped the compiler, and the frame methods named a backend limit (roadmap 1.9.444 to
  1.9.446).
- Fixed: what the check after the eighth re-scan's fixes found worse than before them:
  `eval_gegenbauer` up to 1e-8 off near ±1 at an α from −0.5 to 0, where it now keeps 1e-14
  again; `hyp1f1` ∞ for 0 far past x − b of 2²⁴ at a b below 0, NaN again
  there as the ranges page says; `hyp2f1`
  at x = ±∞ past degree 300 with the sign of its ∞ turned over; `betainc` −1e-323 at a
  subnormal shape (roadmap 1.9.421).
- Fixed: a display given to a built-in that only reads it, `print(len(xs), len([xs, ys]))`,
  was refused beside a read of its variable, where a user function's read-only parameter was not;
  the two now follow one rule (roadmap 1.9.420).
- Fixed: `special` results the eighth pre-tag re-scan found: `eval_gegenbauer` near ±1 at an
  α from −0.5 to 0, up to 1e17 times off at degree 2,000; `hyperu` NaN or 1e-4 off at a tiny x
  with b just above 1, and up to 100% off at a tiny a with a whole b; `hyp2f1` 0 or digits lost
  at a tiny c, and +∞ for −∞ at x = 1; `betainc` and `betaincc` 2e-16 over a shape below 1e-8
  off, negative at 1e-15; `hyp1f1` up to 1e88 times off at a whole a with b below 0, and
  1.3e-9 off below x = −40 where its large-x lead is subnormal; `hyperu` 1 for 3.5e54 at a tiny
  a with a large whole b (roadmap 1.9.405 to 1.9.410, 1.9.412 and 1.9.416). The ranges page
  states the figures the re-scan measured past its own (roadmap 1.9.411).
- Fixed: `len` of a number, `bool`, `None`, struct, enum member or function is a `check` error,
  "has no length", where `build` said it was not handled yet; `case PS() as w:` with
  `PS = Pair[str]` gives `w` the type `Pair[str]` (roadmap 1.9.393 and 1.9.394).
- Fixed: `special` results the seventh pre-tag re-scan found inside their stated ranges:
  `hyperu` NaN or ∞ with b − a − 1 whole where the sum passes the `f64` range, `hyp1f1` up to
  1e94 times off at a negative whole a and 27.4 for 6e-18 at a large negative x, the odd
  Hermite polynomials 0 or 10 times off at a tiny x, and `berp` and `keip` 0 at a tiny x
  (roadmap 1.9.396 to 1.9.400). `histogram` panics with NumPy's "Too many bins for data range"
  where two edges would be equal (roadmap 1.9.395). The ranges page states the figures the
  re-scan measured past its own for `struve`, `modstruve`, `beta`, `betaln`, `hyp1f1`,
  `elliprj`, `spherical_in`, `lpmv` and `eval_gegenbauer` (roadmap 1.9.399).
- Fixed: a `range` count or a file's line bound to a loop variable declared wider, such as
  `i64 | None`, passed `check` and stopped at `build`; a `with` target declared wider is now a
  clear "not built yet" error (roadmap 1.9.390).
- Fixed: a chain of aliases in one file, `A1 = A0` and so on, is followed however long it is;
  from 17 aliases a constructor, an `except` or a class pattern through it was refused as not a
  class (roadmap 1.9.384).
- Fixed: a capture that stores its value, such as a copy type, may take a name an earlier
  `match` bound as a borrowing capture, where it was refused (roadmap 1.9.388).
- Fixed: four `match` errors that named a borrow already over or advised code that does not
  build: a capture's name reused after its `match` now names the limit, a capture used outside
  its `case`; a missed instantiation of a generic struct advises `case _:`, not
  `case Pair[str]():`; a capture of a union or an optional is not advised to `.copy()` (roadmap
  1.9.384, 1.9.387 and 1.9.389).
- Fixed: `special` at tiny arguments and near overflow: `jv`, `yv`, `iv` and `ive` NaN at a
  negative order with a tiny x, `jn` NaN at a tiny x, `kl_div` ±∞ where x / y leaves the range,
  `hyperu` NaN where the value overflows at a negative a, and the Laguerre polynomials' digits
  near x = 0 at high degree (roadmap 1.9.370, 1.9.371, 1.9.374, 1.9.376 and 1.9.377); past
  their ranges, `eval_chebyt` at the least `int` and the Bessel derivatives past order 10,000
  give NaN at once (roadmap 1.9.381 and 1.9.382); `zeta` keeps its digits near 0 (roadmap
  1.9.385). The ranges page states what `beta`, `betaln`, `stdtr`, `betainc` and `hyp2f1`
  keep where the re-scan found rows past the table, and that `binom` at a whole n below 0 is
  NaN, as SciPy (roadmap 1.9.373, 1.9.375 and 1.9.386).
- Fixed: three `special` results inside their stated ranges: `ive` ∞, NaN or far off at a
  negative order that is not whole from −300; `hyp0f1` ∞ or up to 76% off at b below about −500
  with x above 0; `hyperu` NaN or digits lost with b − a − 1 whole where x⁻ᵃ underflows (roadmap
  1.9.372, 1.9.378 and 1.9.383).
- Fixed: two regressions from the stated-ranges fixes: `hyp0f1` stopped the program for b above
  0 at an x below −9.2e18, and `polygamma(1, x)` gave 0 where the value is subnormal (roadmap
  1.9.379 and 1.9.380).
- Fixed: five `special` results the corner check of the stated ranges found off: `binom` next
  to a pole of Γ(n − k + 1) past n − k = −170, 33% off as in SciPy, and for k below 0;
  `hyp0f1` 0 for a large b at x below 0; `hyperu` NaN for b at or below 0 at a tiny x;
  `polygamma` past order 100 and `poch` for z and z + m from 10, which lost up to 28,000 and
  101 ULP (roadmap 1.9.361 to 1.9.365).
- Fixed: nine wrong results of `special` at large orders, degrees and parameters, where 1/Γ, a
  factorial ratio or a power left the `f64` range before the value did: `rgamma` ±∞ next to
  −172, `struve` 0 from order 178, `hyperu(1.0, 150.0, 120.0)` ∞, `hyp1f1` NaN next to
  b = −753, `elliprg` 2e-7 off near 1e-149, `poch(-0.5, 1e16)` +∞ for −∞, `lpmv` 0.0 at a
  negative order from 178, and `lpmv` and the Hermite and Laguerre polynomials NaN where the
  value is ±∞ ([Special functions](docs/reference/special-functions.md), roadmap 1.9.342 to
  1.9.350).
- Fixed: `poch` and `binom` lost up to 1e-2 of the value within a few ULP of a pole of Γ, as
  `poch(-1.0979325258947497, -32.90206747410524)`, 1% off; both now take the sine of the
  exact sum there ([Gamma functions](docs/reference/special-gamma-functions.md), roadmap
  1.9.353).
- Fixed: `hyp0f1`, `hyp1f1` and `hyp2f1` took up to 5 seconds a call to give NaN at a subnormal
  or huge argument, as `hyp1f1(0.5, -1.5, 1e20)`, and the orthogonal polynomials and
  `sph_harm_y` never returned at the largest degrees, as `eval_legendre(2**63 - 1, 0.5)`; they
  are NaN past degree 1e9, as `lpmv` is. A test now calls every scalar function of `special` at
  extreme arguments under a time limit
  ([Special functions](docs/reference/special-functions.md), roadmap 1.9.352).
- Fixed: `pbdv` and `pbvv` never returned at a huge x, as `pbdv(0.0, 1.4e154)`; `pbdv` was NaN
  where it is 0, as `pbdv(160.0, 120.0)`; and `pbvv(3.0, 1e20)` was −∞ for +∞
  ([Parabolic cylinder functions](docs/reference/special-wave-functions.md), roadmap 1.9.332 to
  1.9.334).
- Fixed: `poch` at a pole with an odd whole m below −64 was −∞, where SciPy gives +∞, as
  `poch(22.0, -81.0)`, or 0 past z = 2^53; and `poch(1000.0, -985.5)` was NaN for 0
  ([Gamma and beta functions](docs/reference/special-gamma-functions.md), roadmap 1.9.335 and
  1.9.336).
- Fixed: `kv`, `kn`, `kvp` and `spherical_kn` past x = 1e6 at an order from about 1.5 times x
  were e^(x − 1e6) times too large, or ∞ where the value is 0, as `kv(1700000.0, 1300000.0)`
  ([Bessel functions](docs/reference/special-bessel-functions.md), roadmap 1.9.318).
- Fixed: `pbdv` and `pbvv` at an order below about −19 with x from 33 to 37 in size gave ∞ or
  NaN where the value fits, as `pbdv(-22.5, -36.75)`, ∞ for 2.4e160; the derivative from
  `pbvv` was NaN where V has overflowed, now ±∞. D at a whole order from about 130 past the
  turning point was up to 10% off, as `pbdv(158.0, -28.6)`, and past x of 54 it was 0 where it
  is a normal number, as `pbdv(100.0, 60.8)`
  ([Parabolic cylinder functions](docs/reference/special-wave-functions.md), roadmap 1.9.319
  and 1.9.324).
- Documented: `pbdv` and `pbvv` give NaN at an order below −170 or above 160, where they gave
  ∞, NaN or wrong numbers; SciPy gives numbers there, about a third of them wrong. Uniform
  expansions for large orders are planned after 0.4.0
  ([Parabolic cylinder functions](docs/reference/special-wave-functions.md), roadmap 1.9.319
  and 3.18.21).
- Fixed: `struve` at an order above 1 and a huge x was ∞, as `struve(1.5, 1e300)`, ∞ for
  4.0e149 ([Bessel functions](docs/reference/special-bessel-functions.md), roadmap 1.9.320).
- Fixed: `poch(z, m)` with a whole m below −64 and z + m next to a pole was ∞ or lost digits,
  as `poch(1e-15, -136.0)`, ∞ for 1/136!; where z^m alone underflows it was 0, as
  `poch(170.0, -150.0)`, 0 for 2.8e-288; at a pole with a whole m from −64 to −1 it is +∞ as in
  SciPy, where it was −∞ for some
  ([Gamma and beta functions](docs/reference/special-gamma-functions.md), roadmap 1.9.321,
  1.9.322 and 1.9.325).
- Fixed: `binom(n, k)` was NaN where n − k rounds to a negative whole number without being one,
  as `binom(0.1, 5.1)`, 5.8e-17
  ([Helpers](docs/reference/special-integrals-and-polynomials.md), roadmap 1.9.323).
- Fixed: `None if c else 3`, `None` first, builds where an `f64 | None` is expected, as the
  reverse order did, and so does `None` in a list comprehension's value where a list of
  optionals is expected ([Collection types](docs/reference/collection-types.md#optional-values),
  roadmap 1.9.309).
- Fixed: on a union with a `None` member, assigning a member narrows the variable, and after
  `case None:` a capture and the subject itself hold no `None`; a class pattern matches the `T`
  of a `T | None` before `case None:` too
  ([Structs](docs/reference/structs.md#unions-of-structs), roadmap 1.9.310 and 1.9.311).
- Fixed: `x == None` and `x != None` narrow `x` as `is None` and `is not None` do, with `None` on
  either side, and a list comprehension's filter narrows its value
  ([Collection types](docs/reference/collection-types.md#optional-values), roadmap 1.9.312).
- Fixed: a `Cat | Dog` goes where a `Cat | Dog | None` is expected, in every position, as the
  reference said ([Structs](docs/reference/structs.md#unions-of-structs), roadmap 1.9.316).
- Fixed: a member stored in a generic's `T | None` with `T` a union, as `b.v = Cat("x")` for a
  `Box[Cat | Dog]`, builds; it failed in clang. That type is shown as `(Cat | Dog) | None` and
  does not yet convert to `Cat | Dog | None` ([Generics](docs/reference/generics.md), roadmap
  1.9.314).
- Fixed: `except (A, B) as e:` builds, with a bare `raise` in the block; it failed at build
  ([Errors](docs/reference/errors.md), roadmap 1.9.315).
- Fixed: `x is None` on a value whose type is a type parameter is decided by the type each call
  fixes; it was always `False`, so `missing(None)` said `False`
  ([Generics](docs/reference/generics.md), roadmap 1.9.326).
- Fixed: a union of 256 or more members and `None` is not narrowed by a `None` check, since the
  narrowed union has a narrower tag; one-byte fields read wrong after the check
  ([Structs](docs/reference/structs.md#unions-of-structs), roadmap 1.9.327).
- Fixed: a later `case` may bind a capture name again, `case Cat(name=n):` then
  `case Dog(name=n):`, for a field that is not a copy type; it was refused
  ([Structs](docs/reference/structs.md#unions-of-structs), roadmap 1.9.328).
- Fixed: a copy capture stored in an existing variable of a wider type, `case x:` on an `f64`
  with `x: f64 | None`, is wrapped; the build failed in clang
  ([Structs](docs/reference/structs.md#unions-of-structs), roadmap 1.9.330).
- Fixed: a later `match` may bind a capture name again; it was refused. A nested `match` that
  captures its case's name is not built yet
  ([Structs](docs/reference/structs.md#unions-of-structs), roadmap 1.9.338).
- Fixed: `except (Big, Big) as e:` catches `Big` once, so `e` can be read; an `InOut`
  argument whose variable has type `None` is refused as not built yet, where the build
  stopped in clang ([Errors](docs/reference/errors.md), roadmap 1.9.351).
- Fixed: an alias of a class is the class wherever it is written, as a constructor, an enum
  member, a class pattern, a `raise` and an `except`, also through an import; an alias of a
  generic struct with its type arguments builds that type; an `except` may name an error
  through its module. Each passed the checker and stopped the build
  ([Types](docs/reference/types.md#type-aliases), roadmap 1.9.355 and 1.9.356).
- Fixed: `None` given to a wider `InOut` parameter is reported once, as the type mismatch
  ([Values and references](docs/reference/values-and-references.md#parameters), roadmap
  1.9.359).
- Fixed: a list, dict or conditional of two functions of one signature names them, "found the
  functions `sq` and `cube`", instead of printing one `Callable` type twice
  ([Function types](docs/reference/function-types.md), roadmap 1.9.360).
- Fixed: a `with` file is closed when its block is left by `break`, `continue`, `return` or
  a caught error, so it reads back whole; it stayed open until the function ended
  ([Files and processes](docs/reference/files-and-processes.md), roadmap 1.9.369).
- Fixed: a class pattern may name a generic struct through an alias that writes its type
  arguments, `case PI(a=x):` after `PI = Pair[i64]`, and picks the union member with those
  arguments; it was refused as not a struct
  ([Structs](docs/reference/structs.md#unions-of-structs), roadmap 1.9.366).
- Fixed: a capture name read in another `case` is reported once, and the advice for a struct
  capture no longer suggests `.copy()`, which is not built for a struct
  ([Structs](docs/reference/structs.md#unions-of-structs), roadmap 1.9.366).
- Fixed: `binom(n, k)` at a whole k below 1,000 with n far below k gave ±∞ where the value
  fits, such as `binom(-112.5, 914.0)`, ∞ for 5.5e151
  ([Helpers](docs/reference/special-integrals-and-polynomials.md), roadmap 1.9.304).
- Fixed: `betainc`, `betaincc` and the functions built on them lost digits near the mean
  with both shapes large, 3.7e-8 at shapes of 2.1e12 and 1e15; they keep every digit there
  from shapes of 100 up
  ([Gamma and beta functions](docs/reference/special-gamma-functions.md), roadmap 1.9.287).
- Fixed: the derivative from `pbdv` at an order next to 0 and a negative x was up to 0.6% off,
  and `jvp` and `ivp` at an order next to a whole number lost digits from a derivative order
  of about 15, all of them at `jvp(1e-15, 2.85, 31)`
  ([Parabolic cylinder functions](docs/reference/special-wave-functions.md),
  [Bessel functions](docs/reference/special-bessel-functions.md), roadmap 1.9.294 and
  1.9.298).
- Documented: `quantile` and `percentile` of data that hold both `0.0` and `-0.0` can return
  a zero of the other sign from NumPy's, as `min` and `max` can
  ([Statistics](docs/reference/statistics.md), roadmap 1.9.186).
- A value that may be `None` given to `len`, `min`, `abs`, a number conversion, a `for`
  loop, the container of `in` or a format specification is the checker's "may be `None`" error,
  not a lowering message. On the left of `in` it follows Python (card 111): `code in [0, 1]` is
  `False` for a missing `code` ([Optional values](docs/reference/collection-types.md), roadmap
  1.9.152).
- `case A(...) as a:` on a union binds `a` as an `A`, and reading a field from a union no
  `match` narrowed is a compile error. Found by Neon's bug scan
  ([Unions](docs/reference/structs.md#unions-of-structs), roadmap 1.9.195).
- A struct that holds itself through a `list`, a `dict` or a `T | None`, such as a tree
  or a linked list, now builds, prints and is freed; `baryon build` overflowed the compiler's
  stack on one. A struct that holds itself by value is now an error at the class
  (decision 0076).
- The hint for a moved struct, or an optional of one, no longer offers `.copy()`,
  which does not build for a struct yet; it says so instead.
- One generic function called with two classes of the same name from two modules,
  such as `a.Point` and `b.Point`, builds; clang refused the second instance as a
  redefinition.
- A `prange` reduction on a complex number stops the build with "does not compile a
  `prange` reduction on `complex128` yet", where the error read as if complex numbers were not
  compiled at all.
- A text printed inside a list, or named in an error, escapes every character
  Python's `str.isprintable` calls not printable, such as U+2028, a no-break space or a
  zero-width joiner, as `\u2028`, `\xa0` or `\u200d`, where it wrote them raw.
- `u64(-0.5)`, and any float between -1 and 0 converted to `u64`, gives 0 as it does
  for the other unsigned types, where it panicked.
- Fixed three sizes at the ends of `int`: a slice whose step is `int`'s largest or smallest,
  `a[::2**63 - 1]`, takes one element instead of none; `Array.arange` over most of the `int`
  range holds the numbers NumPy gives instead of none in a release build, and panics when
  the count does not fit; and `Array.concatenate` of arrays whose lengths sum past an `int`
  panics in a release build too instead of wrapping (roadmap 1.9.122, 1.9.123 and 1.9.191).
- `d.get(k, default)` and `d.pop(k, default)` compute `default` when `k` is present too,
  as Python does, so a default that prints or draws a random number always does
  (roadmap 1.9.171).
- Keyword arguments are computed in the order they are written, and an element store
  computes its value before its index, left to right as the reference says and Python does
  (roadmap 1.9.169).
- `z = complex(z.imag, z.real)` swaps the parts as Python does; the real part was
  stored before the imaginary part read it (roadmap 1.9.168).
- `b = x or b`, `b = x and b` and a comparison chain that reads its own target give
  Python's result; they read the target after writing the first operand into it. Spline
  `roots()` no longer lists a zero that lies on a knot twice (roadmap 1.9.167).
- A run of signs on a number literal, `--1.5` or `3.0 - --1.5`, builds and gives what
  Python gives, and `-9223372036854775808`, `i64`'s smallest value, is a literal (roadmap
  1.9.155, 1.9.156).
- Reading the variable of an `except` that names several error types,
  `except (ValueError, Negative) as error:`, is a checker error that says it is not built yet,
  instead of a stop in the backend; a variable holding one function given another names both
  functions and decision 0026 (roadmap 1.9.154, 1.9.157).
- Four rare f-string format specifications write what Python writes. The `0` flag beside
  an alignment pads with zeros, `f"{7:>012f}"` is `00007.000000`; a precision with no type
  letter switches to scientific notation as Python's does, `f"{2.5:.1}"` is `2e+00`; `#` with no
  type letter keeps a point, `1.e+16`; and `=` pads after a prefix, `f"{1:=+#12x}"` is
  `+0x        1` (roadmap 1.9.106).
- A loop body that moves a value and then always leaves the loop, `eat(s)` then `break`
  or `return`, compiles again. It was refused as "moved in one pass of the loop and read in the
  next", though there is no next pass. A read after the loop is still the move error (roadmap
  1.9.127).
- Documented: integer `/` and comparing an integer with a float above 2\*\*53 differ from
  Python ([Differences from Python](docs/reference/differences-from-python.md), roadmap
  1.9.187), and which zero `min()` and `max()` return when `0.0` and `-0.0` tie
  ([Array methods](docs/reference/array-methods.md#methods), roadmap 1.9.186).
- An `f32` of 1e6 or more, or below 1e-4, prints in exponent form, `1e+06`, where
  NumPy does, instead of in positional form (roadmap 1.9.188).
- An integer array in `prange(..., accumulate=a)` totals exactly. Subtracting from an
  unsigned array, `a[i] -= 1`, wrapped each chunk's change below zero and panicked with an
  integer overflow in both builds, and a signed array's running change could not pass its
  type's range. Each chunk now keeps its changes in the signed type one width wider, so only a
  total outside the element's type is an overflow, reported at the loop. Found by Neon's bug
  scan
  ([Parallel loops](docs/reference/parallel-loops.md#adding-into-shared-arrays), roadmap 1.9.193).
- A compound assignment that reads one element of the array it changes, such as
  `a /= a[0]` to normalise a vector, reads it before the array changes. It read the element
  again after changing it, so `a /= a[0]` on `[2.0, 4.0, 6.0]` gave `[1. 4. 6.]`. Found by
  the 0.4.0 bug hunt
  ([Compound assignment](docs/reference/values-and-references.md#compound-assignment),
  roadmap 1.9.177).
- `a.mean()` of integers narrower than 64 bits sums them exactly. It added them in the
  element type, so the mean of `[200, 100, 50]` as `u8` was 31.333333333333332 in a release
  build and an overflow panic in a debug build. `a.sum()` keeps the element type. Found by
  the 0.4.0 bug hunt (roadmap 1.9.178).
- A float sum along one axis of a transposed array, `m.T.sum(axis=0)`, or of an `n × 1`
  array has NumPy's bits. NumPy sums along the axis that is innermost in memory pairwise and
  along the others one element at a time; Baryon chose by the axis's position, so the last bit
  could differ. `mean` and `var` along an axis follow (roadmap 1.9.184).
- A number added into a `Fixed` element of an array listed in `accumulate=`, such as
  `v[j] += 1.0` for a `Vec3`, adds into every lane. The build stopped with a clang error on
  invalid LLVM IR. Found by Neon's bug scan
  ([Parallel loops](docs/reference/parallel-loops.md), roadmap 1.9.140).
- `fft2` and `ifft2` of a `(0, 0)` array, and `fftn` and `ifftn` of an array with two
  or more axes of length 0, panic as the reference says an empty array does, where NumPy
  raises `ValueError`; they returned an empty result. `stats.median` gives `0.0` where the
  middle is `-0.0`, as `numpy.median` does. Found by Neon's oracle suites (roadmap 1.9.218 to
  1.9.220).
- Nine cases in `integrate`, `interpolate` and `optimize` now do what SciPy does.
  `quad` with `weight=` and `limit=0` panics with "The input is invalid." where it indexed an
  empty table or returned a value. `PPoly.antiderivative` is continuous across a repeated
  breakpoint. `make_interp_spline` reports a singular collocation matrix where it indexed past
  the band. `make_lsq_spline(..., method="qr")` with more coefficients than points, and
  `make_smoothing_spline` with weights of the wrong length or a NaN or an infinity in its
  input, panic with SciPy's messages where they read out of bounds or returned NaN. `newton`
  stops at a fixed point under a negative `rtol`, and a Halley search that ends at `x0`
  reports `"newton"`, as SciPy's does. Found by Neon's oracle suites (roadmap 1.9.206 to
  1.9.209 and 1.9.211 to 1.9.215).
- Ten special functions give their digits where the 0.4.0 bug hunt's sweep against
  mpmath found them lost. `gammainc` (and `chdtr`, `gdtr` and the inverses built on it) for
  a below 1 with a small xᵃ; `zeta` and `zetac` just below 0; `hyperu` where a − b + 1 is a
  negative whole number; complex `loggamma` at real parts of half an odd number; `binom` with
  a whole k at a large k or a tiny n; `rel_entr` where x / y leaves the range of `f64`;
  `eval_gegenbauer` for α near 0; `smirnovi` as p nears 1; `hyp1f1` for b near 0; and the
  weights of `roots_gegenbauer` and `roots_jacobi` at large parameters, which were 0, NaN or
  ∞. Found by the 0.4.0 bug hunt
  ([Special functions](docs/reference/special-functions.md), roadmap 1.9.196 to 1.9.205).
- `special` returns at once for a huge argument. `hyp0f1`, `hyp1f1`, `hyp2f1`, `hyperu`,
  the Mathieu functions and the Bessel functions of real order panicked past 2⁶³ or ran for
  hours; `fdtri`, `bdtri` and the incomplete beta inverses with an infinite or zero shape searched
  until they gave up. Each now gives NaN, or the limit where the function has under- or
  overflowed; where that differs from SciPy is listed under
  [Accuracy](docs/reference/special-functions.md#accuracy) (roadmap 1.9.180 and 1.9.181).
- `linalg.det` of a matrix whose diagonal product passes through `inf` or 0 on the way,
  such as `diag([1e200, 1e200, 1e-200, 1e-200])`, gives its true value, 1.0, as NumPy's does.
  `linalg.qr` of a column whose entries are below about 1e-162 or above 1e154 (1e-23 and 1e19
  in `f32`) factors it instead of skipping it or giving NaN: its length is summed scaled by a
  power of two, as LAPACK's is. `linalg.svd` and `svdvals` of a matrix above about 1e72 or
  below 1e-72 (3e7 and 3e-8 in `f32`) scale it first, so their rotations no longer overflow or
  lose digits. `linalg.eigh` and `eigvalsh`, real and complex, scale a matrix above 2⁴⁵⁸ or
  below 2⁻⁴⁵⁸ (2³⁹ and 2⁻³⁹ in `f32`) the same way. Found by Neon's `linalg` oracle suite
  (roadmap 1.9.192).
- Fixed six `linalg` edge cases found by Neon's `linalg` oracle suite: `eig` and `eigvals` of a
  matrix with an entry near the largest float no longer loop forever, and scale it first as
  LAPACK does, so its eigenvalues are right; `eig` of a zero matrix
  gives zero eigenvalues and the identity; `svd` of an empty matrix returns empty factors
  instead of panicking, and its full `U` is orthonormal for every input; `svd` of a matrix
  with an infinite or NaN entry raises `LinAlgError`; and `lu_solve` checks `lu` and `piv`
  when `b` has no columns ([Linear algebra](docs/reference/linear-algebra.md), roadmap
  1.9.141).
- `special.beta`, `binom` and `poch` at large negative non-whole arguments give the
  value instead of −∞, 0 or NaN, and `eval_gegenbauer` at a negative α near ±1 keeps its
  digits. Found by the 0.4.0 bug hunt
  ([Orthogonal polynomials](docs/reference/special-integrals-and-polynomials.md#orthogonal-polynomials-and-spherical-harmonics),
  roadmap 1.9.179 and 1.9.182).
- `fft`, `rfft` and the other transforms give a finite result for values near the largest
  `f64` at a length with a prime factor above 23, such as 97 or 4099. Bluestein's algorithm
  overflowed and gave NaN; it now scales such an input by a power of two (roadmap 1.9.183).
- A spline evaluated at `inf` or `-inf` gives its polynomial's limit instead of NaN.
  `CubicSpline`, `PPoly`, `PchipInterpolator` and `Akima1DInterpolator` computed `inf - inf`
  inside the piece. SciPy 1.18 returns NaN there; Baryon returns the limit, which is `inf` or
  `-inf` by the sign of the highest non-zero coefficient, or that piece's constant
  (roadmap 1.9.185).
- `make_lsq_spline` and `make_interp_spline` panic with `Out of bounds w/ x` for a point
  past the end of the spline, `t[n]`, for every degree, where a degree of 0 gave an infinite
  coefficient and a point one knot too far panicked inside the evaluation
  ([Interpolation](docs/reference/interpolation.md), roadmap 1.9.112). `h5by` writes a gzip
  dataset of no values, which it refused ([HDF5 files](docs/reference/hdf5-files.md),
  roadmap 1.9.113).
- Thirteen edge cases of `special` now give SciPy's values, all found by the SciPy oracle
  suite: `comb(0, 0, repetition=True)` is 1, `comb` with `exact` and `repetition` rounds `n`
  and `k` down first, and `comb(66, 33, exact=True)` no longer overflows on the way to an
  answer that fits; `lambertw` takes an imaginary part of −0.0 as the lower side of its cut;
  `psi`, `y0`, `y1`, `jn`, `jv`, `iv`, `zeta`, `zetac` and `kolmogorov` give the right value,
  not NaN, 0 or ∞, at subnormal arguments such as 5e-324; `spherical_in`'s derivative has the
  right sign at −∞; and `eval_genlaguerre(0, a, nan)` is NaN (roadmap 1.9.85).
- `print(frame)` lays out a column that may hold `None` as pandas 3.0 does. Each
  integer gets a space in front even when it has a minus sign, so `-264` takes five places
  and the row of dots is `...` where it was `..`, and a float cell longer than 50 characters,
  such as 1e300 written out, is cut to its first 47 and `...`. The sign a zero key prints
  with in `groupby`, `value_counts` and `describe` is documented (roadmap 1.9.189).
- `subprocess.run` panics with Python's message for `timeout=nan`, which timed out at
  once, and for an `env` name holding `=`, which reached the program as another name.
- `fits.writeto` places `BSCALE` and `BZERO`, and `header[key] = value` a new card,
  before the commentary cards (`COMMENT`, `HISTORY`, cards with no keyword) at the header's
  end, and drops blank cards for the cards it adds, so the file matches AstroPy's byte for
  byte. An `f32` image read into an `Array[f32]` keeps a signalling NaN's bits.
- `DataFrame.read_parquet` reads a decimal column stored as bytes in
  `DELTA_BYTE_ARRAY`, which pyarrow writes when asked, where it said the encoding was not
  read yet.
- `DataFrame.read_csv` skips a line of only spaces and tabs, as pandas does, where it
  read one as a row whose first cell was the spaces.
- `DataFrame.read_csv` raises `ValueError` for a quote never closed, with pandas'
  `EOF inside string starting at row N`, where it read the rest of the file as one cell.
- A packed NetCDF variable whose `scale_factor` is an `f4` and whose `add_offset` is an
  `f8` unpacks to `netCDF4`'s numbers. The product is rounded to `float32` before the offset is
  added in `float64`, as NumPy computes it; the whole sum was in one precision.
- Reading a NetCDF variable whose values picked number more than an array can hold,
  such as four dimensions of 65536, raises `OSError` instead of reading past an empty buffer
  in a release build ([Data files](docs/reference/data-files.md), roadmap 1.9.114).
- `h5by` reads a `fletcher32` chunk whose checksum is `0xffffffff`, such as one holding
  the bytes `[255, 255]`, which it refused as damaged, though h5py and `h5by` itself write
  it. An unsigned 64-bit attribute too large for an `int` raises `KeyError` where it read as 0
  ([HDF5 files](docs/reference/hdf5-files.md), roadmap 1.9.89).
- `h5by` reads a fixed-length text attribute padded with spaces without its trailing
  spaces, as h5py does ([HDF5 files](docs/reference/hdf5-files.md), roadmap 1.9.90), and a
  NetCDF-4 file with a group below the root raises `OSError` naming the group, where it opened
  as if the group were not there ([Data files](docs/reference/data-files.md), roadmap 1.9.95).
- Fixed four panics on unusual input, all found by Neon's bug scan: a file of only the HDF5
  signature raises `OSError` (roadmap 1.9.116); a damaged Zstandard frame listing 255 Huffman
  weights raises `OSError` (1.9.117); and `GzipFile.read(size)` and `LZMAFile.read(size)` with
  a `size` near the largest `int` read to the end (1.9.118, 1.9.119).
- FITS reading refuses what it cannot read yet instead of giving a wrong result, both
  found by Neon's FITS oracle suite. `getdata` of a binary or ASCII table raises `OSError`
  naming it, where it read the table's bytes as pixels (roadmap 1.9.126), and `getheader` of
  a header that continues a string on `CONTINUE` cards raises `OSError`, where it gave the
  string cut short ([Data files](docs/reference/data-files.md), roadmap 1.9.125).
- Fixed six file reading and writing bugs, four found by Neon's oracle suites. An HDF5
  dataset of `libver="latest"` that was never written, or has no values, reads as its fill
  values instead of raising `OSError` (roadmap 1.9.129), and an index into an axis of length 0
  says `empty dimension` as h5py does (1.9.130). A damaged HDF5 dataspace or NetCDF dimension
  that claims billions of values raises `OSError` instead of running out of memory (1.9.107,
  1.9.128). An empty text attribute is written to a classic NetCDF file as `netCDF4` writes
  it (1.9.131), and `lzma.decompress` ignores a short tail after a stream that starts no other
  stream, as Python does (1.9.124).
- `h5by` follows links and takes `...` as h5py does, all found by Neon's HDF5 oracle suite: an
  object linked under two names opens by either, a soft link opens what it names, and one to
  nothing, or an external link, is in `keys()` and `in` but raises h5py's `KeyError` (roadmap
  1.9.132, 1.9.133); and a `...` beside other items, such as `dset[1, ..., 0]`, reads what
  h5py reads, where only `dset[...]` built ([HDF5 files](docs/reference/hdf5-files.md),
  1.9.134).
- An HDF5 file whose dataset or chunk sizes do not fit in 64 bits, or count more
  values than an `int`, raises `OSError` when it is opened, where a release build read the
  wrong values or `dset.size` wrapped to 0, both found by Neon's bug scan (roadmap 1.9.136,
  1.9.137). The rest of the HDF5 reader's arithmetic on sizes from the file is checked too, so a
  damaged file raises `OSError` where it could wrap (1.9.146).
- `DataFrame.read_parquet` reads a file of no rows written by PyArrow, which it
  refused as "the metadata of the file is damaged", and refuses a text column in which a
  character is cut in two by the end of a value, which it read as if the two values were
  joined ([Parquet files](docs/reference/parquet-files.md), roadmap 1.9.84).
- `h5by` follows a soft link that leads to another soft link, or through one, as h5py
  does, up to 16 links; it raised `KeyError`. A path with an empty or a `.` part, such as
  `"g//x"`, `"g/./x"` or `"g/"`, opens what h5py opens, and the empty path `""` is not in a
  file, where it named the root (roadmap 1.9.222 and 1.9.223).
- `==` and `<` on a tuple, such as `(1, 2) == (1, 3)`, or on a `Copy` struct, stopped
  `build` with a message about the type at the function; like comparisons of lists, dicts and
  other structs, which are not built yet, it is now an error at the comparison that names the
  operator and the type (roadmap 1.9.224).
- `a.mean()` of an `i64` or `u64` array adds the elements as `f64`s, as NumPy does;
  it added them in 64 bits, which wrapped in a release build and panicked in a debug one for
  nanosecond timestamps ([Array methods](docs/reference/array-methods.md#means-and-variances),
  roadmap 1.9.229).
- `obl_rad2` below ξ = 1 at c from about 50 to 400 was off by up to 1e115; its Bessel
  series now counts only where it meets the Wronskian, and a second kind that misses it is NaN
  ([Spheroidal wave functions](docs/reference/special-wave-functions.md#radial-functions),
  roadmap 1.9.233).
- `smirnov` and `smirnovi` take milliseconds at any n up to 10¹⁵, where they took
  seconds from n = 10⁸ and gave NaN past 10¹⁰
  ([Gamma and error functions](docs/reference/special-gamma-functions.md), roadmap 1.9.243).
- `elliprj` with an argument past 1e205, or a principal value past 1e100, gave NaN or ∞
  ([Special integrals](docs/reference/special-integrals-and-polynomials.md), roadmap 1.9.244).
- `hyp0f1(b, x)` grew past its size at x below −1e15, to 9e133 for a cosine at −1e300
  ([Hypergeometric functions](docs/reference/special-wave-functions.md), roadmap 1.9.245).
- `polygamma` at a negative x lost its digits, up to every one at a half number for an
  even order, as SciPy's does ([Gamma functions](docs/reference/special-gamma-functions.md),
  roadmap 1.9.246).
- Special functions keep their digits where the pre-tag re-scan against mpmath found
  them lost. `betainc` and the distribution functions built on it with one shape past 1e6 and
  the other below 10; `gammainc` and its followers from a = 1e7; `beta`, `betaln` and
  `binom` with one huge argument and one negative; `hyp0f1`, `hyp1f1` and `hyp2f1` at a
  large negative lower parameter, and `hyp0f1` near a tiny one; `rgamma` above 709.78 and
  `zeta` below −405, which were NaN, 0 or −1; the weights of `roots_gegenbauer` past α = 171;
  `polygamma` and Hurwitz `zeta` at a huge argument; the Bessel functions at a tiny argument
  or a subnormal order; and NaN, ∞ or 0 at the far ends of the `f64` range in about twenty
  more. `jn`, `kn`, `struve`, `modstruve`, `hyperu` and `smirnov` no longer panic or take
  minutes at huge arguments. Found by the pre-tag re-scan
  ([Special functions](docs/reference/special-functions.md), roadmap 1.9.226 to 1.9.232 and
  1.9.234 to 1.9.242).
- A long chain of structs that hold each other, `A.b: B | None` and `B.a: A | None`, or
  that goes through a struct held by value or a tuple, such as `rest: tuple[int, Tup | None]`,
  is freed in a loop as a chain through a struct's own field is; it overflowed the stack when
  dropped, from 100,000 links in a debug build (roadmap 1.9.221).
- An unpacking assignment whose target's index or key raises, as
  `first, names[slot()] = a, b`, frees the values not yet stored; they leaked (roadmap 1.9.248).
- A dict argument fixes the type parameters in its parameter's type, so
  `size(counts)` for `def size[V](d: dict[str, V]) -> i64` builds; it was "`size` does not say
  what `V` is from its arguments" (roadmap 1.9.278).
- A tree of `T | None` links of any shape is freed in a loop; one whose long branch was
  not its last link field, such as a left spine with a leaf on every right, overflowed the stack
  from 200,000 nodes ([Structs](docs/reference/structs.md), roadmap 1.9.279).
- `T | None` where a call fixes `T` to an optional, as `some(n)` with `n: i64 | None`
  for `def some[T](x: Owned[T]) -> T | None`, is reported as not built yet. It held two levels
  of `None`, so a `None` inside failed `is None`, `== None` and `case None` while printing as
  `None`, and comparing two such values was an internal compiler error (roadmap 1.9.275).
- A `for` loop whose own target stores into the collection it goes over, as
  `for key, counts[key + 1] in counts.items()`, is refused as the same store in the body is; it
  built and saw its own additions, so the loop never ended (roadmap 1.9.274).
- A chain of `T | None` links that switches field or cycle at every link, such as a
  binary search tree filled low, high, low, high, or that cycles through five or more struct
  types, is freed in a loop; it overflowed the stack from 100,000 to 300,000 links
  ([Structs](docs/reference/structs.md)).
- `match` on a `str` is an error that names `match` on `str` and points at the case;
  the build stopped with a backend message that named neither
  ([What builds today](docs/reference/status.md)).
- `hyp1f1(a, b, x)` with b below 0 and not whole and x past −b gave NaN where its value
  is past the `f64` range, such as `hyp1f1(2.95, -700.3, 1126.0)`, −∞ as −3.1e945 overflows
  ([Hypergeometric functions](docs/reference/special-wave-functions.md), roadmap 1.9.273).
- `iv` and `ive` at a large order with x well below it gave 0 or lost most of their
  digits, such as `iv(636.2, 190.0)`, 0 where it is 1.46e-245
  ([Bessel functions](docs/reference/special-bessel-functions.md), roadmap 1.9.272).
- `chdtri` of an infinite shape gives ∞ at 0 and 0 at 1, as SciPy does, where it gave
  NaN ([Distribution functions](docs/reference/special-gamma-functions.md), roadmap 1.9.271).
- NaN where the value is 0, 1 or an infinity: `struve` at a subnormal or the largest x,
  `struve` and `modstruve` at a tiny x and a negative order, `modstruve` from x = 1e16, `stdtr`
  past |t| = 1e154, `eval_hermite` and `eval_chebyt` where they overflow, the derivative of
  `spherical_yn` where yₙ overflows, and `hyp1f1` where its value overflows; `struve(0.5, x)` at
  the largest x was half its value
  ([Struve functions](docs/reference/special-bessel-functions.md#struve-functions), roadmap
  1.9.270).
- `elliprg` with two or three arguments past 1e154, or all below 1e-154, gave ∞, NaN or
  a wrong value ([Special integrals](docs/reference/special-integrals-and-polynomials.md),
  roadmap 1.9.268).
- `jvp`, `yvp`, `ivp` and `kvp` gave 0 or NaN from derivative order 1,029, and ±∞ or NaN
  from about 180 where the binomial weights overflowed before the 2⁻ⁿ scale
  ([Bessel functions](docs/reference/special-bessel-functions.md), roadmap 1.9.266).
- `lpmv`, `yn`, `sph_harm_y`, the `eval_*` polynomials, the spherical Bessel derivatives,
  `jvp` and its siblings, and `polygamma` panicked or hung at an order at the least or largest
  `int` (roadmap 1.9.265).
- `polygamma` from order 160 gave NaN, ±∞ or 0 where its value is finite, ran out of
  memory at order 2³¹ below 0, and never returned at order 2⁶²
  ([Gamma functions](docs/reference/special-gamma-functions.md), roadmap 1.9.264).
- `jv`, `jve`, `iv`, `ive`, `spherical_jn` and `spherical_in` gave NaN or 0 at a small x
  where Y and K overflow, such as `jv(50.0, 1e-30)` and `spherical_jn(1, 3.25e-289)`
  ([Bessel functions](docs/reference/special-bessel-functions.md), roadmap 1.9.263).
- `binom(n, k)` at a non-whole k was NaN where n − k is a negative whole number (true
  0), lost digits from k = 1e4 with |n| below 100, was 4.5 times off at k = 2³¹ + ½, and NaN
  for a negative n at k past 1e14
  ([Helpers](docs/reference/special-integrals-and-polynomials.md), roadmap 1.9.262).
- `betainc`, `betaincc`, `fdtr`, `bdtr`, `nbdtr` and their complements with one shape
  past 1e6 and the other from 10 to 2e-3 times it were off by up to 0.2 at 1e16
  ([Gamma and beta functions](docs/reference/special-gamma-functions.md), roadmap 1.9.261).
- `hyperu(a, b, x)` with a and b from 1 lost digits from x = 1e-12, gave ∞ from 1e-16
  where the value is finite, and panicked at a subnormal x
  ([Hypergeometric functions](docs/reference/special-wave-functions.md), roadmap 1.9.260).
- `hyp2f1` with c non-whole below about −700 and x above ½ returned about 1 where the
  value is 1e50 to ±∞, and NaN at some c near −10⁶ where it is finite
  ([Hypergeometric functions](docs/reference/special-wave-functions.md), roadmap 1.9.259).
- `ber`, `bei`, `berp` and `beip` overflowed to an infinity of the wrong sign at some x
  from about 7e15, such as `ber(1e18)`, which was +∞ where it is −∞
  ([Kelvin functions](docs/reference/special-bessel-functions.md#kelvin-functions), roadmap
  1.9.269).
- `elliprj` at arguments of mixed scale, such as `elliprj(1.0, 2.0, 3.0, -1e300)` or
  arguments 1e-291 and 8e255 in one call, gave NaN or ∞, and some calls with one argument near
  1e300 never returned ([Special integrals](docs/reference/special-integrals-and-polynomials.md),
  roadmap 1.9.267).
- An HDF5 dataset of more than 1,024 chunks written with `libver="latest"` reads; its
  paged chunk index was refused as not read yet ([HDF5 files](docs/reference/hdf5-files.md),
  roadmap 1.9.256).
- An HDF5 soft link is followed when a path through it is looked up, as HDF5 follows
  it, not copied when the file opens. A soft link to a group now reaches the soft links inside
  it whatever the names sort as, a path may pass through one soft link many times, a lookup
  follows at most 16 soft links as HDF5 does, and a file of many soft links opens at once
  where one of 38 was refused ([HDF5 files](docs/reference/hdf5-files.md#differences-from-h5py),
  roadmap 1.9.253 and 1.9.255).
- Showing a function, `print(f)`, `str(f)` or `f"{f}"`, and comparing two with `==` or
  `!=` are errors that say they are not built yet; `print(f)` printed `None`, and `f == sq` failed
  in the backend (roadmap 1.9.249).
- A list, a conditional expression or an argument that would hold two different
  functions of one signature names them in a note, as `sq` and `cube`; the message showed the
  same `Callable` type twice (roadmap 1.9.250).
- An unpacking assignment or a `for` loop that stores into a dict entry, as
  `first, table["b"] = a, b`, adds a new key as `table["b"] = b` does; it panicked with "key
  'b' is not in the dict" (roadmap 1.9.252).
- A `Copy` bound takes a tuple of copy types and an optional of one, such as
  `dup((1, 2.5))` or `dup(maybe)` with `maybe: i64 | None`, as the reference lists them; it
  refused both (roadmap 1.9.251).
- `x is None`, `x is not None`, `x == None` and `x != None` on a union with a `None`
  member, as `p: Cat | Dog | None`, test the member it holds; they were always `False` or always
  `True`. The test narrows `p` to `Cat | Dog`, as it narrows a `T | None`
  ([Structs](docs/reference/structs.md#unions-of-structs), roadmap 1.9.305).
- A list, dict or tuple written where a `T | None` is expected is typed as a `T`, so
  `t: tuple[i64, f64] | None = (1, 2)` and `tags: list[str] | None = []` build
  ([Collection types](docs/reference/collection-types.md#optional-values), roadmap 1.9.306).
- A debug build drops 160,000 levels of nesting through a `list` and 250,000 through a
  `dict` again; since the new drop loop it overflowed the stack at about 13,000 (roadmap
  1.9.308).
- An error caught by `except E as e:` is dropped at the end of its block, where Python
  deletes `e`, so its `__del__` runs there; it was dropped at the end of the function. A list's
  and a tuple's items are dropped first to last, which the reference now says
  ([Values and references](docs/reference/values-and-references.md), roadmap 1.9.307).
- A `.` part in a path that `h5by` writes, as in `create_dataset("./temp")`, names the
  group it is in, as HDF5 reads it; it made a group named `.`, so h5py could not reach the data
  ([HDF5 files](docs/reference/hdf5-files.md), roadmap 1.9.280).
- `T | None` where a call fixes `T` to a union with `None` among its members, as
  `some(hit)` with `hit: Wall | Side | None`, is reported as not built yet, as an optional of
  an optional is; a `None` inside failed `is None` and `== None` (roadmap 1.9.302).
- An `Array[T, 1]` made in a function bounded `[T: Copy]` when a call fixes `T` to a
  tuple or an optional, as `filled((1, 2.5), 3)`, is reported as not built yet. Written, an
  array of either is refused, and the optional one was not the array with missing values, so
  passing or printing it failed with messages naming the same type twice (roadmap 1.9.277).
- `hyp2f1` near x = 0.5 with c not whole and far below 0 gave about 1 where its late
  terms cancel its first ones, such as `hyp2f1(1.0, 1.0, -2326.25, 0.499)`, 0.99979 for
  −0.87011 ([Hypergeometric functions](docs/reference/special-wave-functions.md), roadmap
  1.9.288).
- `hyp1f1` whose value is past the `f64` range gave the wrong infinity or NaN for a
  below 0 with b far below 0, such as `hyp1f1(-0.5, -1390.5, 620.0)`, −∞ for 1.6e381, and NaN
  at a b within 1e-294 of 0; at a negative x with b far below 0 it gave 0, such as
  `hyp1f1(-5.5, -599.25, -1498.125)`, 0 for 9.847
  ([Hypergeometric functions](docs/reference/special-wave-functions.md), roadmap 1.9.289 and
  1.9.297).
- `iv`, `ive`, `jv`, `jve`, their derivatives and the spherical forms at a large order
  far above x gave a value 1e500 too large where the true one underflows, such as
  `iv(1200.0, 378.0)`, 5.2e68 for 0, and `iv` was ∞ at an x past 745 with a larger order
  ([Bessel functions](docs/reference/special-bessel-functions.md), roadmap 1.9.285).
- `kv`, `kvp` and `spherical_kn` at a large order lost digits from x = 708 and gave 0
  from 745, and `kn` gave ∞, where K fits an `f64`: `kv(2200.0, 1450.5618125954138)` is
  18775.796840586 ([Bessel functions](docs/reference/special-bessel-functions.md), roadmap
  1.9.292).
- `betainc`, `betaincc`, `betaincinv`, `fdtr`, `bdtr` and `nbdtr` with both
  shapes huge were wrong by up to 100%, such as `betainc(1e9, 1e12, x)` at the mean, 0.987
  for 0.5000042 ([Gamma and beta functions](docs/reference/special-gamma-functions.md),
  roadmap 1.9.286).
- `binom(n, k)` is 0 where k + 1 or n − k + 1 is 0 or a negative whole number; it was
  NaN at `binom(5.0, 7.0)` and `binom(5.5, -2.0)` and 6.5e85 at `binom(-61.75, 1061.25)`.
  `binom(99.5, 5000.0)` is 1.46e-215, where it was 0, and `binom(0.0, 2.0)` is +0.0
  ([Helpers](docs/reference/special-integrals-and-polynomials.md), roadmap 1.9.290, 1.9.291
  and 1.9.299).
- `poch(z, m)` at a whole z of 0 or less and a whole m past 64 in size gave NaN, such
  as `poch(-96.0, 85.0)`, −2.48e142; `polygamma(n, x)` at a negative subnormal x gave NaN for
  ∞ ([Gamma and beta functions](docs/reference/special-gamma-functions.md), roadmap 1.9.295
  and 1.9.296).
- `eval_chebyu` and `eval_hermitenorm` gave NaN where their value is past the `f64`
  range, such as `eval_chebyu(28, 1.0e80)`, ∞
  ([Orthogonal polynomials](docs/reference/special-integrals-and-polynomials.md), roadmap
  1.9.293).
- Two fields, methods or enum members of one name in a class are an error naming the
  name twice, as two top-level definitions of one name are; two methods of one name stopped in
  clang with a message calling it a bug in baryon (roadmap 1.9.300).
- A comprehension whose target stores into the dict its clause goes over, as
  `[key for key, counts[key + 1] in counts.items()]`, is refused as the same `for` statement is;
  it built and grew the dict on every pass, so it never ended (roadmap 1.9.301).
- A struct that holds itself drops in Python's order again: its `__del__` on the whole
  value, then its fields in declared order, a link's whole chain where the link is declared. The
  looped drop had dropped every other field first, and a struct held by value inside it ran its
  `__del__` with its links already `None` ([Structs](docs/reference/structs.md), roadmap 1.9.281
  and 1.9.283).
- A chain whose link sits in a union member or a `T | None` held by value, such as an
  expression tree, is freed in a loop; it overflowed the stack from 20,000 links
  ([Structs](docs/reference/structs.md), roadmap 1.9.282).

### Security

- Security: serde_json moves to 1.0.157 for advisory RUSTSEC-2026-0650, a stack overflow
  when parsing crafted JSON, and pin-project-lite moves off a yanked 0.2.17 to 0.2.19. Baryon
  uses serde_json in its language server and build tools, not in compiled programs (roadmap
  0.6.1).
- Security: serde, serde_core and serde_derive move off the yanked 1.0.229 to 1.0.230. Baryon
  uses serde in its language server and build tools, not in compiled programs (roadmap 1.9.303).

### Decisions made for this release

Decisions [0063](docs/decisions/0063-drop-hooks.md),
[0067](docs/decisions/0067-library-overloading.md),
[0068](docs/decisions/0068-struct-init.md),
[0070](docs/decisions/0070-baryon-logo.md),
[0071](docs/decisions/0071-optimize-api.md),
[0072](docs/decisions/0072-builtin-declarations.md),
[0073](docs/decisions/0073-elementwise-functions.md),
[0074](docs/decisions/0074-transpose-and-reshape-views.md),
[0075](docs/decisions/0075-statement-level-exclusivity.md),
[0076](docs/decisions/0076-structs-that-hold-themselves.md),
[0077](docs/decisions/0077-callable-modes.md) and
[0082](docs/decisions/0082-warnings.md) were accepted since 0.3.0; the
[decision index](docs/decisions/README.md) lists each with its status.

- Decision 0072 accepts `@builtin` declarations in standard-library files (idea I.501, card
  80): a function the runtime implements will be declared with its signature and checked as
  any call is, built after 0.4.0 as row 1.13.21. Nothing a program writes changes. Compile-time
  loops over a struct's fields (idea I.508) will be decided when JSON (row 3.29) is planned
  (card 81).

### Known limits

- [What builds today](docs/reference/status.md) lists what is not built yet.
- A few `special` functions part from SciPy at extreme parameters, each documented under
  [Accuracy](docs/reference/special-functions.md#accuracy): the hypergeometric functions give NaN
  past about 1.7e7, Bessel functions of order past 2²⁴ give Debye's limit where SciPy gives NaN,
  Mathieu functions raise `ValueError` for `q` above 2⁴⁶, and `fdtri` with an infinite or
  non-positive shape gives NaN or ∞. Formulas for large parameters are planned (roadmap 3.18.18).
  `hyp1f1` with b above 0 and a − b of 2 or 3 gives ±∞ where the value is 0 at x below about
  −1e250, where SciPy gives NaN (roadmap 3.18.36).
- [Where the special functions are accurate](docs/reference/special-ranges.md) states, for every
  function of `special`, the range where it meets its tolerance and what it gives outside it;
  widening those ranges is planned after 0.4.0 (roadmap 3.18.21 to 3.18.36).
- Built-ins and operators on a value of a type parameter that is unbounded or bound by a
  protocol, such as `abs(v)` or `for x in v`, and `abs`, `str`, `//`, `divmod` and `**` on a
  `Number` or `Float` one, stop the build with an error that names the form and roadmap 1.7.32,
  which plans checking them for each type a call fixes.
- `xs.pop(i)` with an index (roadmap 1.9.427), `in` on a tuple, `min` and `max` of one,
  ordering tuples with `<`, and `.copy()` on a struct that is not `Copy` (roadmap 1.9.428) are
  compile errors that name them as not built yet.
- `groupby`, `merge` and `read_csv` are slower than pandas on large tables, and every DataFrame
  operation runs on one core.
- No packages outside the standard library, no interop with Python or C++, and no REPL yet.

## 0.3.0: missing values, CSV files and SciPy's special functions

The first release since 0.1.0 to be published: 0.2.0 was prepared but never published, and the chief
designer folded it into this one on 2026-11-21, so 0.3.0 holds everything in the 0.2.0 notes below
and the 143 changes merged since, among them missing values in arrays and tables, CSV files, the
rest of SciPy's special functions, numerical integration, and the fixes from two bug sweeps. [What
builds today](docs/reference/status.md) lists, chapter by chapter, what the compiler does not build
yet. Please [open an issue](https://github.com/Baryon-Lang/Baryon/issues) for anything wrong,
unclear or missing, with what `baryon --version` prints.

### Platforms and install

As in the 0.2.0 notes below: Linux on x86_64 with glibc 2.35 or newer and `clang` 15 or newer, and
macOS 13.5 or newer on Apple silicon. Download `baryon-0.3.0-x86_64-unknown-linux-gnu.tar.gz` or
`baryon-0.3.0-aarch64-apple-darwin.tar.gz` as the [beginner's
guide](docs/guide/README.md#1-install-baryon) shows, or build from source with `cargo`. Each archive
holds both licenses, `THIRD-PARTY-NOTICES.md` and `CRATE-LICENSES.md`.

### Missing values

A value that is absent is `None`, kept apart from the float `NaN`, as pandas keeps them apart
([missing values](docs/reference/missing-values.md)).

- **Arrays with gaps**, `Array[T | None, 1]` of numbers, `bool`s or text: built from a
  `list[T | None]`, read and assigned by position, mask or list of positions, looped over, with
  `isna`, `notna`, `dropna` and `fillna`; sums, means, `min`, `max`, `var` and `std` that skip
  `None`; arithmetic, `**`, bitwise operators on whole numbers and in-place operators, where
  `None` on either side gives `None`; [comparisons](docs/reference/missing-comparisons.md) and
  masks combined with `&`, `|`, `^` and `~`; `any`, `all`, `argsort`, `unique` and `nunique`; and
  `print` in pandas's form, also inside tuples, lists, dicts and unions.
- **Columns with gaps** in a `DataFrame`, a field `bid: f64 | None`
  ([missing values in a DataFrame](docs/reference/missing-values-in-frames.md)): built, chosen,
  sorted with `na_position=`, grouped, joined, stacked, compared, described and printed;
  `df.dropna()` with `how=` and `subset=`, and `df.fillna()`.

### DataFrame

- **[CSV files](docs/reference/csv-files.md)**: `DataFrame.read_csv(path)` into a frame whose
  columns the type names, of `f64`, `f32`, every whole number type, `bool` and text, with gaps
  where a cell is empty, and `df.to_csv(path)`.
- **Joins**: `merge` with `how="left"`, `"right"` and `"outer"`, whose rows without a partner hold
  `None`, and with `left_on=`, `right_on=` and `suffixes=`.
- **Grouping**: `size` and `nunique` in `groupby(...).agg(...)`.
- **pandas's arguments** on summaries and `sort_values`, `assign` of one value for every row, and
  `drop` and `rename` with `axis=1` or `axis="columns"`.
- **Speed**: sorting float and integer keys in about n steps, and `read_csv` reading number cells
  where they lie instead of copying each one, 7.7 s to 4.0 s for 10 million rows (#556). The
  [DataFrame guide](docs/guide/dataframes.md#how-fast-is-it) compares nine operations on 10
  million rows with pandas and Polars: Baryon is ahead of pandas in five and behind in
  `groupby`, `merge`, missing values and `read_csv`.

### Numerical libraries

- **[Special functions](docs/reference/special-functions.md)**: SciPy's special functions beyond
  the gamma family and the error functions: Bessel functions of whole, real and spherical order,
  Airy, Kelvin and Struve functions; incomplete gamma and beta functions; distribution functions,
  Kolmogorov's and Owen's T; exponential integrals, zeta, the dilogarithm and Lambert W; elliptic
  integrals and Jacobi's elliptic functions; orthogonal polynomials and spherical harmonics; the
  nodes and weights of Gauss quadrature; the confluent and Gauss hypergeometric functions;
  parabolic cylinder, Mathieu and spheroidal wave functions; and the everyday helpers and
  counting functions. Each is tested against high-precision values. A new
  [guide](docs/guide/special-functions.md) works through four physics problems with them and
  compares their speed with SciPy's.
- **[Numerical integration](docs/reference/integration.md)**
  ([decision 0065](docs/decisions/0065-integrate-api.md)): `integrate.quad` on finite and infinite
  intervals, QUADPACK's QAGS, QAGI and, with `points=`, QAGP; and the fixed rules `trapezoid`,
  `cumulative_trapezoid`, `simpson` and `romb`, with SciPy's bits.
- **[Interpolation](docs/reference/array-functions.md#interpolation)**: `Array.interp`, NumPy's
  one-dimensional linear interpolation, with NumPy's bits. The rest of `scipy.interpolate` is
  planned ([decision 0069](docs/decisions/0069-interpolate-api.md)).
- **Matrix products through BLAS**: with
  [`--blas`](docs/reference/commands.md#matrix-products-through-blas), `@` of two `f32` or `f64`
  matrices calls the system's BLAS, such as OpenBLAS or Accelerate.
- **FFT** of any length whose prime factors are small, through a mixed-radix transform.
- **`f64x2.of(x)`** builds a double-double float from an `f64`.

### Files and compression

- `gzip.open` in the binary and text modes, and `lzma.open` to read xz and `.lzma` files as bytes
  or text.
- `text.encode()` into an `Array[u8, 1]` of UTF-8 bytes, and `data.decode()` back
  ([decision 0064](docs/decisions/0064-utf-8-text-from-bytes.md)).
- NetCDF files stream their definitions instead of loading the whole file, and write values in
  place.
- `byplot` compresses the images inside SVG files with `zlib`.

### New in the language

- **Variadic generics** ([extra arguments for a
  callback](docs/reference/function-types.md#extra-arguments-for-a-callback)): a type parameter
  `*Ts` that stands for a list of types, and `f(*args)` on a tuple, so a library can pass a caller's
  extra arguments on to a callback, as `quad(f, a, b, args=(k,))` does.
- **Converting to a type parameter**, `T(x)`, and type arguments written on a struct's
  constructor, `Box[f64]([])`
  ([decision 0066](docs/decisions/0066-converting-to-and-naming-type-parameters.md)).
- **A struct called like a function** through its `__call__` method.
- **A list written with `None`** and no annotation takes its type from the other elements.
- **A local that holds a function** can be annotated and called.
- **`match` captures** that borrow a read-only subject.
- **Standard-library modules split into files** re-export their names
  ([decision 0062](docs/decisions/0062-standard-library-reexports.md)).

### Fixed

- The two known bugs of 0.2.0: a false "moved" error on `entry.name` in a `for` loop over paths,
  and a `try` that reuses one name in two `except ... as` clauses (#439).
- Array arithmetic: integer and true division, and `min` and `max` of `bool` arrays (#443).
- A `Callable` called inside a `prange` loop (#485), a local that holds a function outside
  generic code (#471), and an optional frame read after it was checked (#509).
- `**` on a value whose type is a parameter bound by `Float`, which passed the checker and then
  stopped the build (#555).
- Shortest float text breaks ties to the even digit, as Python does (#524), and an f-string
  writes any value as `print` does (#513).
- Mistakes that reached the backend and failed there are now compile errors that say what is
  wrong: `Array.zeros` of a union, callbacks decision 0026 leaves out, calls on type parameters
  the checker cannot type, members a standard module lacks, a non-integer index, `None` in an
  in-place operator, shifts and bitwise operators on arrays that are not whole numbers, type
  arguments that break their bounds or are written on built-in constructors, and values or
  number conversions a type parameter cannot show, `=`, `!r` and `!a` in f-strings, and tuples
  and dicts that hold the bare type `None` (#559).

### Decisions made for this release

Decisions [0062](docs/decisions/0062-standard-library-reexports.md),
[0064](docs/decisions/0064-utf-8-text-from-bytes.md),
[0065](docs/decisions/0065-integrate-api.md),
[0066](docs/decisions/0066-converting-to-and-naming-type-parameters.md) and
[0069](docs/decisions/0069-interpolate-api.md) were accepted since 0.2.0; the
[decision index](docs/decisions/README.md) lists each with its status.

### Known limits

- [What builds today](docs/reference/status.md) lists what is not built yet, among them Parquet
  files, writing HDF5 files, `df[mask] = ...`, `concat` of frames with different columns, `quad`
  with `weight=`, `solve_ivp` and the rest of `scipy.interpolate`.
- A list of only `None` with no type written, `[None, None]`, passes `baryon check` but fails when
  building (roadmap idea I.74). Write its type, such as `list[f64 | None]`.
- `groupby`, `merge` and `read_csv` are slower than pandas on large tables, and every DataFrame
  operation runs on one core.
- No packages outside the standard library, no interop with Python or C++, and no REPL yet.

## 0.2.0: Linux and macOS, real data and the first libraries

Never published: its notes are kept here because 0.3.0 is the first release to carry these
changes.

Cut early, on the chief designer's call of 2026-11-13, as the first run of the full release process;
the two-week schedule continues from it (roadmap R.5 and R.6). It holds everything merged to `main`
since 0.1.0: the Linux and macOS checkpoint (R.2), the real-data checkpoint (R.3), the native
numeric and data libraries that followed, and every fix since, among them the double frees closed
by #175 and #176.

The second release, and the first to download and use without building the compiler: prebuilt
`baryon` archives for Linux and macOS, programs written the way the reference describes them
without the 0.1.0 workarounds, files and other programs, and libraries for arrays, linear algebra,
statistics, data files, tables, plots and compression, written in Baryon. `baryon check` knows the
whole of version 0 of the language, and the compiler builds most of it.
[What builds today](docs/reference/status.md) lists, chapter by chapter, what it does not build
yet. Please [open an issue](https://github.com/Baryon-Lang/Baryon/issues) for anything wrong,
unclear or missing, with what `baryon --version` prints.

### License

Baryon is now dual-licensed: Apache-2.0 OR MIT, at your choice, as most Rust projects are
([decision 0055](docs/decisions/0055-dual-license.md)). 0.1.0 was Apache-2.0 only. Third-party
content the compiler carries, such as the font `byplot` draws text in, is listed with its license
in [`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md). Each archive holds both licenses, those
notices, and `CRATE-LICENSES.md`, the licenses of the Rust crates compiled into `baryon` and
`libruntime.a`.

### Platforms

| Platform | Needs |
| --- | --- |
| Linux on x86_64 with glibc 2.35 or newer: Ubuntu 22.04, Debian 12, Fedora 36 and later | `clang` 15 or newer (`sudo apt install clang-15` on Ubuntu 22.04, whose default is 14) |
| macOS 13.5 or newer on Apple silicon | The Command Line Tools 15 or newer, from `xcode-select --install` |

`clang` 15 is the floor because the LLVM backend writes opaque pointers
([decision 0020](docs/decisions/0020-llvm-backend-emits-text.md)). Both platforms are tested in CI
on every change. The release is tested on Ubuntu 22.04 and macOS 15; macOS 13.5 is the oldest
version whose `clang` is new enough, but no older Mac has run this release yet. Intel Macs and
musl Linux such as Alpine have no download and build from source. Windows is the next platform
(roadmap R.4).

### Install

The [beginner's guide](docs/guide/README.md#1-install-baryon) shows both ways:

- **Download** `baryon-0.2.0-x86_64-unknown-linux-gnu.tar.gz` or
  `baryon-0.2.0-aarch64-apple-darwin.tar.gz` from the release, with `curl` so macOS does not
  quarantine it, check it against its `.sha256` file, unpack it and put the directory on your
  `PATH`. `baryon` and the runtime library `libruntime.a` travel together in it. Before the
  archives are attached, the release workflow unpacks each on a fresh machine without Rust and
  builds, runs and tests the example programs and the guide's first program with it, in debug and
  `--release`, and checks that a missing `clang` gives the message that says how to install it.
- **Build from source** with `cargo`, as in 0.1.0.

### New in the language

- **Traits** ([decision 0031](docs/decisions/0031-traits-are-protocols.md)): declare one as a
  `Protocol` class, implement it by naming it as a base, and bound a type parameter with it,
  `[T: Body]`; calls resolve when compiling, with no run-time cost. `Embed[T]` fields reach an
  embedded struct's fields and methods through the outer one.
- **Sum types** ([decision 0032](docs/decisions/0032-sum-types-are-unions-of-structs.md)): unions
  of structs, `Circle | Square`, with class patterns in `match`, and methods and trait bounds on
  them.
- **A struct's methods called through its class**, `Point.origin()`, generic structs included,
  `Pair.both(1.5)` or `Pair[i64].both(2)`.
- **`with` and `for` on your own classes**
  ([decision 0053](docs/decisions/0053-with-and-for-on-user-classes.md)): `with` works on any class
  with `__enter__` and `__exit__`, and `for` on any class with `__iter__` and `__next__`.
- **Optional arguments of any type**: an `Array` or a `str` passes where a read-only parameter
  takes `T | None`, as `yerr=errors` does.
- **Array slices**: `a[i:j]`, `a[i:j:k]` and `a[:, k]` are views that copy nothing. Read them,
  pass them to read-only and `InOut` parameters, use them in whole-array arithmetic, and assign
  into them with `=` and `+=`, including `forces[a:b] += v` in a `prange` loop with
  `accumulate=`.
- **Arrays as NumPy has them**: [broadcasting](docs/reference/array-arithmetic.md#broadcasting)
  between arrays of different ranks, new axes with `None`, comparisons that give arrays of `bool`s,
  `a[mask]` and `a[positions]`, `sum`, `min` and `max` along an axis, `mean`, `var` and `std` with
  NumPy's bits, `argsort`, `unique` and `nunique`, the matrix product `@`, and `print(a)` in
  [NumPy's form](docs/decisions/0033-printing-arrays.md).
- **Arrays of text**, `Array[str, 1]` ([text arrays](docs/reference/text-arrays.md)): built from a
  list, sliced, masked, compared, sorted, searched with `in` and printed as NumPy prints them.
- **Complex numbers**: `complex128` (`complex`) and `complex64`, `2j` literals, arithmetic,
  `z.real`, `z.imag`, `z.conjugate()`, `abs(z)`, `complex(re, im)`, `print` and f-strings, with
  CPython's results bit for bit. Division by zero gives IEEE infinities and NaNs, as NumPy does,
  where Python raises.
- **Statements**: `for` over arrays, tuples, lists, `enumerate`, `zip` and `reversed`, a `range`
  step known only at run time, `**` and `**=` on integers, and nested unpacking `a, (b, c) = e`.
  `raise ... from` is rejected with a clear error
  ([decision 0034](docs/decisions/0034-no-error-chaining.md)).
- **Generics**: methods of generic structs, a `Callable` parameter passed on to another call or
  kept in a local, default parameter values computed at each call
  ([decision 0027](docs/decisions/0027-default-parameter-evaluation.md)), and `[T: Float]`
  functions that call `math` and divide.
- **`print` of every value**: `None`, optional values, tuples, enum members as `Phase.GAS`,
  structs as `Type(field=value, ...)`, lists and dicts as Python writes them, arrays as NumPy
  writes them, with the `sep=`, `end=`, `file=` and `flush=` keywords.
- **Reproducible floating point**: float sums and products in a `simd` loop add in 8 fixed lanes,
  `a.sum()` adds in NumPy's pairwise order, and scalar float loops are vectorized only in their
  written order, so a program gives the same bits on every machine.
- **Integer overflow** panics in debug builds, generic code, whole-array arithmetic and integer
  `sum`, `dot` and `@` included, and wraps with `--release`
  ([decision 0030](docs/decisions/0030-integer-overflow.md)).

### New in the standard library

Every library below is written in Baryon or the runtime from its specification, with no outside
library at run time, and keeps the Python or NumPy names its users already know.

- **Core**: the rest of Python's `math` for real numbers, `math.fsum`, and
  [`f64x2`](docs/decisions/0051-double-double-floats.md), a double-double float of about 32
  digits; `str` methods, indexing and slicing, `int(text)` and `float(text)` raising
  `ValueError`; lists of any type with slices and comprehensions; `dict`
  ([decision 0035](docs/decisions/0035-dict.md)); `sorted`, `round(x, digits)`, `min`, `max` and
  `sum` of lists.
- **[Files and processes](docs/reference/files-and-processes.md)**
  ([decision 0036](docs/decisions/0036-files-and-processes.md)): `sys.argv`, `sys.exit`, the
  environment, read only; text files with `open`, `with` and `for line in f`; the standard streams
  and `input`; `pathlib.Path` and the directory functions of `os`; `subprocess.run` with no shell;
  one `OSError` with `os.ErrorKind`.
- **[Linear algebra and FFT](docs/reference/linear-algebra.md)**
  ([decision 0040](docs/decisions/0040-linear-algebra-and-fft.md)): `linalg.solve`, `lu_factor`,
  `lu_solve`, `det`, `inv`, `cholesky`, `qr`, `eigh`, `eigvalsh`, `svd`, `svdvals`, `eig` and
  `eigvals`, at `f64` and most at `f32`, raising `LinAlgError`; `fft`, `ifft`, `rfft`, `irfft`,
  `fftfreq`, `rfftfreq` and the two-dimensional transforms.
- **[Statistics](docs/reference/statistics.md)** ([decision
  0042](docs/decisions/0042-statistics.md)): `stats.median`, `quantile`, `percentile`, `average`,
  `histogram`, `cov` and `corrcoef`, with NumPy's bits.
- **[Special functions](docs/reference/special-functions.md)**
  ([decision 0054](docs/decisions/0054-scipy-module-names.md)): a top-level `special` module with
  SciPy's gamma family (`gamma`, `gammaln`, `loggamma`, `digamma`, `polygamma`, `beta`, `poch` and
  more) and error functions (`erf`, `erfc`, `erfcx`, `erfinv`, `ndtr`, `ndtri`, `dawsn` and more),
  tested against high-precision values. The rest of SciPy's special functions follow (roadmap
  3.18).
- **[Data files](docs/reference/data-files.md)**: text tables with `Array.loadtxt` and `savetxt`,
  raw arrays with `Array.fromfile` and `a.tofile`, NumPy's `.npy` with `Array.load` and `save`
  ([decision 0043](docs/decisions/0043-array-data-files.md)); FITS images and headers with
  `fits.getdata`, `getheader` and `writeto` ([decision
  0044](docs/decisions/0044-fits-images-and-headers.md)); NetCDF classic files read and written
  through `netCDF4.Dataset`, and NetCDF-4 files read, compressed variables included, ([decision
  0047](docs/decisions/0047-netcdf-classic-files.md)); HDF5 files read through `h5by.File`
  ([decision 0052](docs/decisions/0052-hdf5-files.md)).
- **[DataFrame](docs/reference/dataframes.md)** ([decision 0045](docs/decisions/0045-dataframe.md)):
  a table whose schema is part of its type, `DataFrame[S]`, built from arrays or rows, with
  number, `bool` and text columns; rows chosen by mask, slice, `head` and `tail`; columns chosen,
  assigned, dropped and renamed; `sort_values`, `groupby(...).agg(...)`, the inner `merge`,
  `concat`, `drop_duplicates`, `value_counts` and `describe`; printed as pandas prints it.
- **[Plotting](docs/reference/plotting.md)** ([decision 0046](docs/decisions/0046-plotting.md)):
  `import byplot as plt` with matplotlib's names: line and scatter plots, bars, histograms, error
  bars, filled areas, images with colormaps and colorbars, contours, logarithmic axes, grids of
  plots, legends and text, saved as SVG, PNG or PDF.
- **[Compression](docs/reference/compression.md)**
  ([decision 0049](docs/decisions/0049-compression.md)): `zlib` and `gzip` in both directions,
  `zlib.decompressobj`, `compression.zstd` and `bz2` in both directions, and `lzma.decompress`.

### Faster programs and faster builds

- **Faster compiled code**: whole-array temporaries fused into the statement that reads them,
  arrays updated in place, bounds checks made once per loop, unit-stride inner loops, number locals
  kept in registers, and `@` run row by row. The [benchmark suite](bench/README.md) compares each
  kernel with its C++ and Fortran twin; the slowest is now within about 1.5 times of
  `gfortran -O3`.
- **Faster builds** ([decision 0048](docs/decisions/0048-debug-builds-compile-fast.md)): debug
  builds compile at `-O0`, in parallel modules, linked with `lld` where it is installed;
  `--timings` prints each stage's time. [`baryon watch`](docs/reference/commands.md#baryon-watch)
  keeps the package loaded and rebuilds it on each save, reusing the machine code of what did not
  change ([decision 0050](docs/decisions/0050-incremental-builds.md)).

### Learning Baryon

The [beginner's guide](docs/guide/README.md) is now the first of four pages of "How to code in
Baryon": a [language tour](docs/guide/language-tour.md),
[arrays and numbers](docs/guide/arrays-and-numbers.md), and
[data, files and plots](docs/guide/data-files-and-plots.md). CI builds and runs every example in
them and checks what it prints, so they cannot drift from the compiler.

### Editor support

`baryon lsp` shows a name's type and documentation on hover, goes to a definition across a
package's modules, completes names, members, fields and methods, shows inlay hints for inferred
types, and renames a name everywhere it is used. The [VS Code extension](editors/vscode/README.md),
now version 0.3.0, runs one test from the editor with `baryon test -k`, and the
[setup guide](docs/guide/vscode.md#10-debug-it) shows how to debug a program from VS Code.

### Fixed

- Double frees of a dict key read from a variable and of tuple parts (#175, #176), and the other
  memory-safety bugs found by the new ownership sweep, which builds every kind of owned value
  through every place a program can own, borrow, move or drop one and runs it under Valgrind on
  Linux in CI (#306, #311, #315, #352, #368, #375).
- An `InOut` argument must now have exactly its parameter's type: a `str` no longer passes as an
  `InOut[str | None]`, which the function could set to `None`
  ([values and references](docs/reference/values-and-references.md)). This closes a memory-layout
  bug (#411).
- A conditional expression that is only lent, such as `f(a if c else b)` where one branch names a
  variable whose value moves, is now a compile error instead of a use-after-free (#368).

### Decisions made for this release

Decisions 0031 to 0061 were accepted between the two releases; the
[decision index](docs/decisions/README.md) lists each with its status. Those that shape what comes
next, not built yet: operators on your own types through Python's dunder methods
([0058](docs/decisions/0058-operators-are-dunder-methods.md)), physical units checked at compile
time first ([0059](docs/decisions/0059-units-compile-time-first.md)), C++ interop as a C-shaped
subset ([0056](docs/decisions/0056-cpp-interop-is-a-c-shaped-subset.md)), TLS from the operating
system ([0060](docs/decisions/0060-tls-from-the-operating-system.md)), and AstroBaryon shipped with
Baryon ([0061](docs/decisions/0061-astrobaryon-ships-with-baryon.md)). The VS Code extension stays
a `.vsix` attached to each release, not on the Marketplace
([0057](docs/decisions/0057-vscode-extension-stays-a-vsix.md)).

### Known limits

- [What builds today](docs/reference/status.md) lists what `baryon check` accepts that the compiler
  does not build yet, such as CSV and Parquet files, missing values in tables, writing HDF5, and
  most of the libraries SciPy users expect beyond `special`. Each is reported as an error that names
  it, never miscompiled.
- Two bugs found while checking the documentation stay open: in a `for` loop over a list of paths,
  reading `entry.name` gives a false "moved" error (roadmap 1.9.31), and a `try` cannot reuse one
  name in two `except ... as error` clauses, which Python allows (1.9.32).
- No packages outside the standard library, no interop with Python or C++, and no REPL yet.
- Speed: the benchmark kernels run within about 1.5 times of `gfortran -O3`; within 5% is the
  Phase 1 gate, still ahead.

## 0.1.0: review release, 2026-11-09

The first release, made so that people outside the project can try the language and review its
documentation, code and design. It is a prototype: `baryon check` knows the whole of version 0 of
the language, but the compiler builds only part of it into programs. Reports of anything wrong,
unclear or missing are the point of this release: please
[open an issue](https://github.com/Baryon-Lang/Baryon/issues), and paste what
`baryon --version` prints into it.

### Where to start

- [Beginner's guide](docs/guide/README.md): install `baryon`, run a first program, let the
  compiler catch a mistake, write tests, and simulate a mass on a spring.
- [Coding Baryon in VS Code](docs/guide/vscode.md): set up the editor and write, run and test a
  first program in it.
- [What builds today](docs/reference/status.md): exactly which parts of the language this release
  compiles.
- [Language reference](docs/reference/README.md) and
  [differences from Python](docs/reference/differences-from-python.md): the language itself.
- [Decision records](docs/decisions/README.md): why it is designed this way.

CI builds and runs every program in both guides exactly as written, on macOS (Apple silicon) and
Linux.

### The `baryon` command

[The `baryon` command](docs/reference/commands.md) documents each one.

| Command | What it does |
| --- | --- |
| `baryon check <directory>` | Reports every syntax, module, name, type, ownership and parallel-loop error in a package, with Rust-style messages |
| `baryon build [--release] <directory> <output>` | Compiles a package through LLVM and `clang` into a native executable that starts at `main` in `main.byn` |
| `baryon run [--release] <directory>` | Builds and runs a package in one step |
| `baryon test [--release] <directory>` | Runs every `@test` function and reports which passed, cargo-style |
| `baryon doc <directory> <output>` | Writes the package's documentation strings as Markdown pages |
| `baryon lsp` | A language server that publishes `baryon check`'s diagnostics as the user types |
| `baryon --version`, `baryon --help` | Print the release, `baryon 0.1.0`, and the usage line |

### What compiles

[What builds today](docs/reference/status.md) is the full list. In short:

- Numbers of every width with Python's mixing rules, `bool`, `str` with f-strings and Python's
  escapes, tuples, optional values `T | None`, structs, enums, `match`, `Final` constants, and
  constants and functions read through their module.
- Generic functions, compiled once per type they are called at, and functions passed as
  arguments to a `Callable` parameter, compiled once per function passed so calls inline.
- Lists of numbers and other copy types: `[a, b]`, `append`, `len` and bounds-checked indexing.
- The `math` functions and constants (`sqrt`, `exp`, `log`, `sin`, `cos`, `pow`, `pi`, `e`,
  `tau`, `inf`, `nan`), `abs`, `round`, and the reproducible random number generator
  `random.Philox` with `uniform()`.
- Ownership as the reference describes it: moves, copies, read-only borrows, `InOut` and `Owned`
  parameters, and every value destroyed on every path out of a function.
- Errors: `Raises`, `raise`, `try` and `except`, and panics that report their location and a
  backtrace of `.byn` lines.
- Arrays: `Array` on the heap and `Fixed` inline, `Array(values)` from a list, bounds-checked
  indexing, `shape` and `size`, whole-array arithmetic, and a pairwise floating-point `sum` that
  matches NumPy.
- Parallel and vector loops: `prange` over a thread pool, with inferred reductions that combine
  in a fixed order, so results are reproducible; `accumulate=` for loops that add into shared
  arrays, including struct fields such as `atoms.forces`; and `simd` loops, which ask LLVM to
  vectorize.
- All five [example programs](docs/examples/README.md) build and run: a heat equation solver,
  Lennard-Jones molecular dynamics, the Lorenz system with Runge-Kutta, conjugate gradient, and
  Monte Carlo estimation of pi. A test checks what each prints against an independent NumPy run
  of the same steps, and they agree to every printed digit.

### Fixed during review testing

Testing the release before the tag turned up these, all fixed (roadmap 1.9.15):

- `baryon --version` (or `-V`) and `baryon --help` (or `-h`, `help`) print the release and the
  usage line, with exit status 0 (#116).
- Clearer checker errors: a method or member that does not exist on `str`, a number or a tuple
  is reported by `baryon check` instead of failing at build, and `y = None` followed by `y = 3`
  suggests declaring `y` optional (#116).
- A module-level `N = 10` gets the module-level variable error with a note to write `Final`
  (#114).
- `abs` builds, with Python's results for `-0.0` and `nan`; `a.size` and `a.shape[k]` build
  (#114).
- Methods of a generic struct and `float("nan")` are reported as not built yet instead of failing
  inside the backend or `clang` (#114).
- `Array.zeros` of a `Copy` struct zeroes every field; `zeros` and `ones` of an enum, whose
  members are not numbers, are reported instead of picking a member (#112).
- String literals and f-string text take Python's backslash escapes and raw strings (#115).
- A literal assigned to a field or element takes that place's type, so `p.w = 1.5` works on an
  `f32` field (#115).
- Constants and enum members read through their module, `units.G` and `units.Phase.GAS`, build
  (#115).

### Editor support

The [VS Code extension](editors/vscode/README.md) (version 0.2.0) opens `.byn` files as Baryon,
highlights them with VS Code's Python grammar plus Baryon's own types and loop functions, and
runs `baryon lsp` so errors are underlined as you type. It installs from a `.vsix` file; it is not
on the Visual Studio Marketplace (roadmap decision D.16). Any other editor with a Language Server
Protocol client can run `baryon lsp` directly.

### Known limits

- Not built yet, though `baryon check` accepts them: complex numbers, array and list slices,
  `for` over an array or list, the matrix product `@`, `==`, `in` and `len` on `str`, `**` on
  integers, lists of non-copy types such as `list[str]`, methods of generic structs, and
  `print` of tuples, arrays and structs. [What builds today](docs/reference/status.md) has the
  full list. Each is reported as an error that says it is not built yet, never miscompiled.
- Integer overflow panics in a debug build, the default, and wraps around with `--release`
  ([decision 0030](docs/decisions/0030-integer-overflow.md)). Some operations are not checked
  yet and wrap in both, such as arithmetic in generic functions and integer `a.sum()`; the panic
  names the operator but not its operands. [What builds today](docs/reference/status.md) lists
  them.
- The language server reports diagnostics only: no go to definition, hover or completion yet
  (roadmap 1.16).
- Speed is not yet compared with the C++ and Fortran baselines in [`bench/`](bench/README.md).
  Running within 5% of Fortran is the Phase 1 gate, still ahead.
- Tested on macOS (Apple silicon) and Linux. Windows is untested.
- Open design questions that may change the language are listed under
  [Decisions needed](ROADMAP.md#decisions-needed) in the roadmap.
