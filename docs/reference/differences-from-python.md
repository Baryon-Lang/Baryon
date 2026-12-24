# Differences from Python

Programs in this language are valid Python syntax and mostly read the way Python does. This page
lists every place where the same code means something different, or where Python code is rejected,
so that nothing surprises a Python programmer twice. Each row links to the rule and gives the
reason in a line. [How strict the compiler is](../guide/compiler-checks.md), in the guide, shows
the error each rejected habit gets, as the compiler prints it, with the fix.

## What a program means

The rows are grouped by subject. The first six groups are the language; the last three are
library modules that keep a Python module's name.

### Who owns a value

| Python | Here | Why |
| --- | --- | --- |
| `b = a` makes two names for one list | `b = a` moves an array, list or struct; `a` cannot be used afterward | No garbage collector; ownership decides when memory is freed. [Moves](values-and-references.md#moves) |
| `xs.copy()` is a new list of the same elements, and `d.copy()` a new dict of the same values | The elements and values are copied too, as `copy.deepcopy` does | Each value has one owner, so two lists cannot share an element. [What `.copy()` makes](copy-types.md#what-copy-makes) |
| A function can change any list passed to it | Parameters are read-only unless declared `InOut[T]` | The compiler must know what a call can change to prove arrays never alias. [Parameters](values-and-references.md#parameters) |
| After `for name in names:`, `name` holds the last element | When the elements are not copied, such as `str`s or lists, reading `name` after the loop is an error until it is assigned again; a number keeps its last value | The loop variable borrows each element; keeping one would be a hidden copy. [Loops over collections](values-and-references.md#loops-over-collections) |
| After `match v: case Cat(name=n):`, `n` holds the captured name, and a capture of an existing variable assigns it | A capture that is not a copy type, such as text or a list, can be used only inside its `case`, where neither it nor the subject can be changed or moved; using its name anywhere else in the function, before or after the `match`, is a compile error. A number is copied into the variable as in Python | The capture names the subject's part in place, as a loop variable borrows its element; storing it in the variable is not built yet, a current limit (roadmap 1.9.329). Keep a copy, `kept = n.copy()`. [Unions of structs](structs.md#unions-of-structs) |
| `n.kids = [n]` makes a node that holds itself, and `f(s, [s])` passes one string twice | A variable moved into a list, tuple or dict display cannot also be used where the display's call or the statement's target could see it: `n.kids = [n]`, `xs[0] = eat([xs])` and `both(s, [s])` are compile errors. A display passed read-only, `look([s])` or `len([s])`, moves nothing the statement still reads, but holds it to the statement's end, so nothing there may change or move it: `xs.append(len_of([xs]))` and `eat(xs, look([xs]))` are compile errors (roadmap 1.9.417, 1.9.1195). A built-in method that changes its receiver may not take it either: `n.kids.append(n)` and `xs.append([xs][0][1])` are compile errors (roadmap 1.9.418) | A value holding itself is a cycle no owner can free, and a call that receives the display may free the variable while the rest of the statement still reads it (roadmap 1.9.413). Pass a copy, `[s.copy()]`. [One statement, one change](values-and-references.md#one-statement-one-change) |
| `ps[1:]`, `ps + qs` and `ps * 2` hold the same objects as `ps` | Numbers and `str`s are copied. For structs, arrays, lists and other elements that own memory it is a compile error that shows the copies to write | Baryon has no shared objects, and a copy of a list of images should not be hidden. [Lists](collection-types.md#lists) |
| A slice of a list is a copy; a NumPy slice is a view | An array slice is a view, and cannot be bound to a name in version 0 | A named view would be a stored borrow. [Slices](values-and-references.md#slices) |

### Numbers and conditions

| Python | Here | Why |
| --- | --- | --- |
| `int` has no size limit | `int` is a 64-bit integer; sized types such as `i32` and `u8` exist | Fixed widths are what fit in a register. [Numbers](types.md#numbers) |
| `float32` and `float64` mix silently in NumPy | Mixing widths is an error until converted with `f64(x)` | Precision never changes without a visible conversion. [Number mixing](types.md#number-mixing) |
| `9007199254740993 / 3` is `3002399751580331.0`, the exact quotient rounded once, and `9007199254740993 == 9007199254740992.0` is `False` | Integer `/` converts each side to `f64` first and then divides, so above 2\*\*53 the quotient can differ in its last digit: `3002399751580330.5`. An integer compared with a float is converted to `f64` first, so the comparison is `True` | Both follow the number mixing rule that converts an integer to `f64` before it meets a float; Python's exact quotient and exact comparison are not built. A current limit (roadmap 1.9.187). [Number mixing](types.md#number-mixing) |
| `1.0 / 0.0`, `1.0 // 0.0` and `1.0 % 0.0` raise `ZeroDivisionError` | Float `/` and `//` by zero give an infinity with the quotient's sign, or NaN for `0.0 / 0.0` and `0.0 // 0.0`; `%` by zero gives NaN, as in IEEE 754 and NumPy | Numeric code expects IEEE results. [Numbers](types.md#numbers) |
| `(-8.0) ** (1 / 3)` is a complex number, and `math.sqrt(-1.0)` and `math.log(0.0)` raise `ValueError` | Float `**` and the `math` functions give IEEE 754 results, as NumPy does: `(-8.0) ** (1 / 3)` and `sqrt(-1.0)` are NaN, `log(0.0)` is `-inf` | The same rule as float division by zero: numeric code expects IEEE results, and a float never turns into a complex number. [Math functions](array-functions.md#math-functions) |
| `divmod(1.0, 0.0)`, `pow(2, 3, 0)`, `pow(2, -1, 4)` and `isclose(1.0, 1.0, rel_tol=-1.0)` raise, and `pow(2, -1)` is `0.5` | The first gives `(inf, nan)` and the others panic | They are the operators written as calls, with the operators' rules, and a wrong modulus or tolerance is a bug in the program. [`divmod` and `pow`](built-in-functions.md#divmod) |
| `z / 0j` and `0j ** -1` raise `ZeroDivisionError` | They give IEEE 754 results, as NumPy does: `(1+1j) / 0` is `inf+infj`, `0j ** -1` is `nan+nanj` | The same rule as float division by zero. [Complex numbers](types.md#complex-numbers) |
| In NumPy `z.real` of a complex array is a view, so `z.real[0] = 1.0` changes `z` | `z.real` and `z.imag` of an array are new arrays, and changing one is a compile error | They join the expression they are in with no array built. [Parts of a complex array](array-functions.md#parts-of-a-complex-array) |
| `True + 1` is `2` | `bool` is not a number; that is an error | [bool](types.md#bool) |
| Any value can be a condition: `if items:` | Conditions must be `bool`: `if len(items) > 0:` | A condition should not depend on a rule the reader has to remember. [bool](types.md#bool) |
| A variable can change type: `x = 1` then `x = "one"` | A variable keeps the type of its first value | One name meaning two things is a common bug in long code. [Type inference](types.md#type-inference) |
| `int("٣")` is 3: `int` and `float` read digits from every script | `int(text)` and `float(text)` read ASCII digits only, and an integer past 64 bits raises `ValueError` | Numbers in data files are ASCII, and `int` has 64 bits. [Decision 0037](../decisions/0037-reading-numbers-from-text.md) |
| `x == None` is `False` for any `x` that is not `None` | `x == None` on a value whose type cannot hold `None`, such as an `f64` or a variable a check has narrowed to one, is a compile error, as `==` on an `f64` and a `str` is; `x is None` works on any value | `==` compares values of one type; the identity test `is` is the one that takes any value. A current limit (roadmap 1.9.331). [Optional values](collection-types.md#optional-values) |
| `None in [1, 2]` is `False`, and `None` passes to any function, failing only inside it | A value that may be `None` given to `len`, `min`, a number conversion, a loop, a format specification or `in` text, or a container that may be `None` on the right of `in`, is a compile error until checked; `==`, `in` a list, dict or array, `print` and `str` take it as Python's do | Each of these needs a value; the check names the variable before the program runs. [Optional values](collection-types.md#optional-values) |
| `Color.RED == 1` and `"1" in [1, 2]` are `False` | Comparing values that can never be equal, an enum member with anything but a member of its own enum, a number with a `str`, a list with a `dict`, is a compile error, as is `"1" in [1, 2]`; `2.5 in [1, 2, 3]` compares in `f64`, as `==` does, and is `False` | A comparison that can only be `False` is a mistake, and the check finds it before the program runs. [Enums](structs.md#enums), [Lists](collection-types.md#lists) |
| Two enum members with one value, `RED = 1` and `CRIMSON = 1`, are one member with two names | A compile error for now | The compiler keeps an enum member's position, not its value, so the two would compare unequal. [Enums](structs.md#enums) |

### Indexing, lists and dictionaries

| Python | Here | Why |
| --- | --- | --- |
| `a[-1]` and `a[i]` with `i = -1` both read the last element | `a[-1]` reads the last element; a negative index computed at run time panics | In a stencil, `u[i - 1]` at `i = 0` is a bug, not a wrap-around. [Indexing](arrays.md#indexing) |
| `a[0:100]` on a 10-element list gives 10 elements | A slice past the end panics, for arrays, lists and `str`s alike | A range that does not fit is usually a bug. [Slicing](arrays.md#slicing), [strings](types.md#indexing-slicing-and-methods) |
| `sum` of an empty list is the integer `0`; `min([1.0, nan])` is `1.0` but `min([nan, 1.0])` is `nan`, and `sorted` leaves NaNs anywhere | `sum` of floats gives the element type, so an empty `list[f64]` sums to `0.0`, and `sum` of integers gives a 64-bit integer; `min` and `max` are NaN when any element is NaN, and panic on an empty list; `sorted` puts every NaN last | A value's type never depends on its length, and a NaN never hides depending on where it sits. [Lists](collection-types.md#lists) |
| `any([1, 0])` and `all(names)` read a nonzero number or text that is not empty as true | The values must be `bool`s: `any(n != 0 for n in counts)` | The same rule as an `if`: the test is written, not guessed. [`any` and `all`](built-in-functions.md#any-and-all) |
| `f"{a=}"` of a NumPy array writes `a=array([1., 2.])`, and of an enum member `c=<Color.RED: 1>`; a specification that does not fit raises `ValueError` | `a=[1. 2.]` and `c=Color.RED`, as `print` writes each inside a list; one that does not fit is a compile error, or a panic when the running program made it | One way to write each value, and a format that does not fit is a bug. [Text](types.md#indexing-slicing-and-methods) |
| `xs += (1, 2)` and `xs.extend(range(3))` add the items of anything a loop goes over | `+=` and `extend` add a list of the same type | Written `[1, 2]` or `[i for i in range(3)]`, the list says what is added and its type. [Lists](collection-types.md#lists) |
| A list can hold values of different types | `list[T]` holds one type | Values of one type are stored contiguously, with no boxing. [Lists](collection-types.md#lists) |
| `t == t` is `True` for a tuple or list `t` that holds a NaN, and `nan in t` depends on which object the NaN is | Items are compared with `==` alone, so both are `False` | A NaN equals nothing, wherever it is. [Comparing tuples and lists](collection-types.md#comparing-tuples-and-lists) |
| `xs.pop(i)` with `i = -1` takes the last element out | `xs.pop(-1)` does; a negative index computed at run time panics, as in `xs[i]`. `xs.insert(i, x)` takes any `i`, as in Python | [Lists](collection-types.md#lists) |
| `xs.remove(x)` and `xs.index(x)` raise `ValueError` when `x` is missing | The program stops: `'flux' is not in the list` | A missing `dict` key does the same. Ask `if x in xs:` first when it may be missing. [Lists](collection-types.md#lists) |
| Any hashable value is a `dict` key, floats included, and `d[k]` for a missing key raises `KeyError` | Keys are integers, `bool`, `str`, enums and tuples of them; a missing key panics | A float key that misses by rounding is a silent bug. [Dictionaries](collection-types.md#dictionaries) |
| A `set` keeps no order, and its loop may go differently on each run; `union`, `issubset` and others take any collections | A `set` keeps the order its elements were added in, and `pop` takes the newest; `union`, `issubset` and others take one set, `a.union(set(xs))` | A program prints and computes the same on every run. [Sets](collection-types.md#sets) |

### Errors

| Python | Here | Why |
| --- | --- | --- |
| Exceptions unwind, and any function may raise | A function that can fail says so with `Raises[T, E]`; errors are return values | Failure is visible in signatures and costs one branch. [Errors](errors.md) |
| Every failure is an exception and can be caught | Bugs such as an index out of range panic, and panics cannot be caught and run no `finally` | A caught bug is an ignored bug. [Panics](errors.md#panics) |
| `re.compile` raises `re.PatternError` for a bad pattern | It stops the program; `re.try_compile` raises | A pattern written in the program should need no `try`. [Regular expressions](regular-expressions.md#differences-from-python) |
| `except E as x:` rebinds an existing `x`, then deletes it when the block ends, so a later read of `x` raises `NameError` | The name belongs to its `except` block; an `x` outside the block keeps its value | A variable keeps one type for its whole scope, so the caught error cannot go in it. [Errors](errors.md) |
| `assert` is removed by `python -O` | `assert` is checked in every build | [Syntax](syntax.md#statements) |
| `sys.exit` raises `SystemExit`, which a `try` can catch | `sys.exit` ends the program at once; nothing catches it | It is not an error a caller can handle, and errors are values here. [Exit status](files-and-processes.md#exit-status) |
| The `"error"` warnings filter raises the warning as an exception | It panics | A filter set at run time cannot add a type to a checked `Raises`. [Warnings](warnings.md#differences-from-python) |
| Warning categories are subclasses, and a filter matches a category's subclasses | Categories are flat, and `message` and `module` filters are plain text matched at the start, not regular expressions | No class inheritance (decision 0015). [Warnings](warnings.md#differences-from-python) |

### Classes

| Python | Here | Why |
| --- | --- | --- |
| Classes have inheritance and reference semantics | A class is a struct, an error type or an enum: a value type with no inheritance. Types share behavior through traits | Inheritance would make struct sizes unknown and method calls indirect, which stops arrays of structs being contiguous and loops vectorizing. [Decision 0015](../decisions/0015-no-class-inheritance.md) |
| An attribute may refer to an instance of the same class, `self.next = Node()` | A struct holds itself only through a `list`, a `dict` or a `T \| None`, such as `next: Node \| None`; holding itself as a plain field is an error | A struct's fields are stored inside it, so one that held itself by value would be infinitely large. [Structs that hold themselves](structs.md#structs-that-hold-themselves) |
| The order of a class's attributes does not matter | A struct's fields are stored in declaration order, so the order can change its size through padding | Arrays of structs are shared byte for byte with C, NumPy and file formats. [Field layout](structs.md#field-layout) |
| `__init__` may leave attributes unset, call methods on `self` and add attributes it never declared | `__init__` sets every declared field on every path, uses `self` only through those fields, returns nothing, and is never called by name | A struct is whole before anyone can use it, so no field is ever read unset; the fields are the type's layout, fixed by the class. [`__init__`](structs.md#__init__) |
| `__del__` runs when CPython's reference count reaches zero, maybe at exit, maybe never in a cycle; an error in it is printed and ignored | `__del__` is written `def __del__(self: InOut[Self])` and runs exactly once, where the value is dropped; an error from it panics; a panic or `sys.exit` does not run it; calling it by name is an error | Drops happen at points the source shows, so `__del__` can finish a value; ignoring its error would lose data quietly. [`__del__`](values-and-references.md#code-that-runs-when-a-value-is-dropped-__del__) |
| CPython drops a function's locals at its end first declared first, and a list's or a tuple's items last to first, implementation details no rule promises | Locals drop last declared first, as Rust drops them; items drop first to last, the order struct fields use | Later locals may borrow earlier ones, so they go first; one order for everything a value holds. [`__del__`](values-and-references.md#code-that-runs-when-a-value-is-dropped-__del__) |
| An iterator's `__next__` changes it and raises `StopIteration`; `for` calls `__iter__` first | `__next__` is written `def __next__(self: InOut[Self]) -> Raises[T, StopIteration]`; `for` calls it on the iterator itself, without `__iter__`, and the body cannot change or move the iterator | Raising is how any Baryon function says it has no value, and borrowing the iterator lets a loop over a variable leave it usable. [Iterators](syntax.md#iterators) |
| A context manager's `__enter__` returns `self`, and `__exit__(self, exc_type, exc, tb)` sees the error and may swallow it | `__enter__` is written `def __enter__(self: Owned[Self]) -> Self`; `__exit__(self)` takes nothing else and cannot swallow an error; the name after `as` cannot be moved or reassigned in the block | A method returns `self` only when it owns it, and errors are handled by `try`, where the reader sees them. [`with` and context managers](syntax.md#with-and-context-managers) |
| `a + b` calls `a.__add__(b)`, and tries `b.__radd__(a)` when that returns `NotImplemented`; `__iadd__` returns the new value; `==` without `__eq__` compares identity | The method is picked when the program is compiled, by the operands' types: one definition of `__add__` for each operand type in place of `isinstance` tests, no `NotImplemented`; `__iadd__` takes `self: InOut[Self]` and returns nothing; `==` without `__eq__` is an error | An operator then costs what a direct call costs, and a missing operation is found before the program runs. [Operators on structs](operators.md) |
| `x[i]` on a class gives whatever object `__getitem__` returns, so changing it may change `x`; a class with `__getitem__` alone is looped over until `IndexError`; `in` falls back on a loop | `-> Borrow[T]` marks a `__getitem__` that hands out the element itself, and any other gives a new value, which cannot be changed in place; a loop needs `__len__` too, or `__iter__`; `in` needs `__contains__` | The signature alone tells a caller, and the compiler, whether a change reaches `x`. [Indexing on classes](class-indexing.md), [decision 0101](../decisions/0101-indexing-on-user-classes.md) |
| A `slice` past the end is cut short | A bound outside what it indexes panics, as in a written range | A range that is quietly shorter hides an error in its bounds. [Slices](class-indexing.md#slices) |
| `@property` may have a setter and a deleter, and may cache what it computes | A property is read-only and computed on every read; `@x.setter` is an error; it takes `self` read-only and declares its return type | The card that decided it asked for read-only computed attributes first; a read then never changes the struct. [Properties](properties.md) |
| `a.values[0] = 5.0`, where the property `values` makes a new list on each read, changes that list and drops it without a word | An error that says to name the value first; so is a method or an `InOut` argument that would change it | The change could never be seen, so the line is always a mistake. [Properties](properties.md) |
| `print` of a class instance writes `<Point object at 0x…>` unless the class defines `__repr__`; inside a list or tuple an enum member is `<Phase.GAS: 3>` | A struct prints as a dataclass does, `Point(x=1.0, y=2.0)`, unless its class defines [`__str__` or `__repr__`](structs.md#how-a-class-prints-__str__-and-__repr__), which cannot raise, and an enum member prints `Phase.GAS` everywhere | Every struct is a plain value, as a dataclass is, and the compiler keeps an enum member's position, not its value. [`print`](syntax.md#what-print-writes-for-each-value) |

### Functions and modules

| Python | Here | Why |
| --- | --- | --- |
| A default such as `history: list[f64] = []` is created once and shared by every call that leaves the argument out | A default is evaluated afresh at each call that leaves the argument out | A shared mutable default is a well-known bug, and shared state would race in parallel loops. [Default parameter values](function-types.md#default-parameter-values) |
| Top-level code runs on import; modules have global variables | Only definitions at the top level; the program starts at `main` | Shared mutable state would race in parallel loops. [Source files](syntax.md#source-files) |
| A second `def f` at the top level silently replaces the first | Each top-level name is defined once per module | A replaced definition is almost always a mistake. [Source files](syntax.md#source-files) |
| `from . import x` imports relative to the current package | Imports always name modules from the package root | An import reads the same wherever the file sits. [Source files](syntax.md#source-files) |
| `_` is an ordinary variable, and `print(_)` shows the last value given to it | `_` holds nothing: it takes a value of any type and drops it, and reading it is an error | A loop and an unpacking may both write `_` for values of different types. [The name `_`](syntax.md#the-name-_) |
| A leading `_` marks a name private by convention only | A leading `_` makes a name private to its module; importing it is an error | A module's private helpers stay free to change. [Source files](syntax.md#source-files) |

### The operating system: `sys`, `os`, `subprocess` and `time`

| Python | Here | Why |
| --- | --- | --- |
| `os.environ[name] = value` changes the program's environment | The environment is read-only | Changing it while another thread reads it is a data race in the C library, and `prange` loops run on several threads. [Environment variables](files-and-processes.md#environment-variables) |
| `subprocess.run("ls -l *.dat", shell=True)` hands a line to a shell | `subprocess.run` takes a `list[str]` and has no shell | A shell splits a file name with a space and lets a value become a command. [Running a program](subprocess.md#running-a-program) |
| `result.stdout` is `None` when output was not captured, and a timeout raises `TimeoutExpired` | `stdout` and `stderr` are `""` when not captured, and a timeout raises `OSError` with the kind `TIMEOUT` | A field has one type, and one error type covers every failure of the operating system. [Running a program](subprocess.md#running-a-program) |
| `sys.stdout = log` sends every later `print` to `log` | `sys.stdout`, `sys.stdin` and `sys.stderr` cannot be assigned; pass the file: `print(..., file=log)` | A module has no variables, so no function's output can be redirected from far away. [Standard streams](files-and-processes.md#standard-streams) |
| `print` to a closed pipe raises `BrokenPipeError`; `input()` raises `UnicodeDecodeError` on a byte that is not UTF-8 | A closed pipe ends the program quietly, as it ends a C program, and `input()` reads the byte as U+FFFD | `print` to standard output never raises, and `input` raises only `EOFError`. [Standard streams](files-and-processes.md#standard-streams) |
| `with open(path) as f:` lets the body call `f.close()`, and `f` stays usable after the block, where `f.closed` is `True` | Closing, moving or reassigning `f` in the body, and using `f` after the block, are compile errors | The block owns the file and closes it exactly once where the body ends. [Text files](files-and-processes.md#text-files) |
| `time.perf_counter()` counts from an undefined zero, on Linux the moment the machine started | It counts from the program's first reading of the clock, so the first reading is about `0.0` | Only differences mean anything in either, and a small zero keeps an `f64` exact to well under a nanosecond however long the machine has run. [Clocks](time.md#which-clock-to-use) |

### Text and compression

| Python | Here | Why |
| --- | --- | --- |
| `chr(i)` raises `ValueError` for a number that is no code point and gives a surrogate for 0xd800 to 0xdfff; `ord(c)` of any text but one character, and a `fill` of `ljust`, `rjust` or `center` of another length, raise `TypeError` | Each of them panics | These are mistakes in the program, not in its data, and a surrogate is half a character, which UTF-8 text cannot hold. [Strings](types.md#indexing-slicing-and-methods) |
| `data.decode()` raises `UnicodeDecodeError` for bytes that are not UTF-8, and `encode` and `decode` take any encoding and `errors=` | It raises `ValueError` with the same message; only `encoding="utf-8"` is accepted, another is a compile error, and there is no `errors=` | Baryon has no error subclasses, and its text is UTF-8 ([decision 0064](../decisions/0064-utf-8-text-from-bytes.md)). [Strings](types.md#indexing-slicing-and-methods) |
| `zlib.compress` and `zlib.decompress` take and give `bytes`, and raise `zlib.error` for a corrupt stream or a bad level | They take and give `Array[u8, 1]`, and raise `OSError` with the kind `INVALID_DATA` and Python's message; `compress`'s streams decode to the same data but are not always zlib's bytes | Baryon has no `bytes` type yet, and one error type covers every file and stream it cannot read. [Compression](compression.md#errors) |
| `gzip.decompress` raises `gzip.BadGzipFile`, `EOFError` or `zlib.error` for a bad file, and `gzip.compress(data)` records the current time | `gzip.decompress` raises `OSError` with the kind `INVALID_DATA` and Python's message; `gzip.compress(data)` records the time 0, "none", unless `mtime` is given | One error type covers every file Baryon cannot read, and Baryon has no clock yet. [Compression](compression.md#gzipcompress) |
| `gzip.open(path, "wb")` writes one member as data arrives | It writes a member for every 4 MiB, held in memory until `close()` | Baryon cannot yet add bytes to the end of a file. [Compression](compression.md#gzipopen) |
| `gzip.open` and `lzma.open` take a text mode such as `"rt"` from any expression, any `encoding`, and `errors=` and `newline=`, and give an `io.TextIOWrapper` | A text mode must be a string literal, a text mode in a variable raising `ValueError`; the encoding is UTF-8, another raising `ValueError`; `errors=` and `newline=` are not built; the file is a `gzip.GzipTextFile` or `lzma.LZMATextFile` | The compiler picks the class a call gives from the mode, and Baryon's text is UTF-8 ([decision 0064](../decisions/0064-utf-8-text-from-bytes.md)). [Compression](compression.md#text-modes) |
| `compression.zstd.decompress` raises `ZstdError` for a bad frame | It raises `OSError` with the kind `INVALID_DATA` and Python's message; a frame damaged in more than one way can name a different check | One error type covers every file Baryon cannot read. [Compression](compression.md#compressionzstddecompress) |
| `compression.zstd.compress(data)` writes the C library's frame, with no checksum unless `options` ask for one | It writes Baryon's own frame, always with the content size and a checksum, about 7% larger at the default level and larger still at high levels; `options` and `zstd_dict` are not built | One encoder strategy written in Baryon (decision 0049). [Compression](compression.md#compressionzstdcompress) |
| `bz2.decompress` raises `ValueError` for a stream cut short and `OSError` for a damaged one, and reads blocks in bzip2's old randomized form | It raises `OSError` with the kind `INVALID_DATA` and Python's message for both, and refuses randomized blocks; `bz2.compress`'s streams decode to the same data but are not always the C library's bytes | One error type covers every file Baryon cannot read, and no bzip2 since 1999 writes randomized blocks. [Compression](compression.md#bz2decompress) |
| `lzma.decompress` raises `LZMAError` for a bad file, decodes every filter xz defines, and takes `format`, `memlimit` and `filters` | It raises `OSError` with the kind `INVALID_DATA` and Python's message; blocks with a filter before LZMA2, such as the x86 branch filter, raise `Invalid or unsupported options`, and the three arguments are not built; `lzma.compress` takes only `preset`, writes Baryon's own bytes, and at presets 4 to 9 writes streams up to about 30% larger than Python's on text, and `lzma.open` reads only, as bytes or text, decompressing the whole file at its first `read` | One error type covers every file Baryon cannot read; the rest is not built yet. [Compression](lzma.md#lzmadecompress) |
| `lzma.open(path, "wb")` writes one xz stream for the whole file, and `preset` is keyword-only | A file opened to write holds one xz stream for each part of data, the preset's dictionary and at least 4 MiB, and `preset` may also be passed by position | Baryon cannot yet add bytes to a file, so it holds the compressed file in memory and compresses a part at a time to keep only one part of data; every xz reader joins the streams. [`lzma.open`](lzma.md#lzmaopen) |
| `base64.b64decode`, `b32decode` and `b16decode` raise `binascii.Error` for text that is not valid, and an `altchars` of another length than two or a `map01` of another length than one raises `AssertionError` | They raise `ValueError` with the same message, and a wrong `altchars` or `map01` panics | `binascii.Error` is a subclass of `ValueError`, and Baryon has no error subclasses. [Base64](base64.md#differences-from-python) |

### Data files and plots

| Python | Here | Why |
| --- | --- | --- |
| `numpy.loadtxt` gives a rank-1 array for a file of one row or column and a table otherwise | `Array.loadtxt` gives a table, `Array[f64, 2]`, unless the context asks for `Array[f64, 1]`; a rank-1 result from a table raises `ValueError` | The rank is part of an array's type, so it is known before the file is read. [Text tables](data-files.md#text-tables) |
| In h5py, `g = f.create_group("run1")` gives the group, and `g.create_dataset("t", data=t)` or `g.attrs["units"] = "K"` writes through it | `h5by` writes go through the `File`: `f.create_group("run1")`, `f["run1"].create_dataset("t", data=t)`, `f["run1/t"].attrs["units"] = "K"`; `create_group` and `create_dataset` give nothing, and a write through a `Group` or a `Dataset` kept in a variable is a compile error that shows the `f[...]` form | A kept `Group` or `Dataset` is a copy of what the file held when it was read, which a write through it would leave stale; writing through the one `File` keeps one owner of the open file. [Writing an HDF5 file](hdf5-files.md#writing-an-hdf5-file), [decision 0052](../decisions/0052-hdf5-files.md) |
| `plt.plot(x, y)` then `plt.savefig("out.png")` draws on a hidden current figure | `byplot` has no current figure, and `plt.plot`, `plt.savefig` and the other state-machine functions do not exist: write `ax = plt.axes()`, `ax.plot(x, y)`, `ax.savefig("out.png")` | The current figure is a module-level variable, which Baryon has none of, since a parallel loop would race on it; a script that uses one fails to compile rather than drawing in the wrong place. [Coming from matplotlib](plotting.md#coming-from-matplotlib), [decision 0046](../decisions/0046-plotting.md) |
| `fig, ax = plt.subplots()` gives a figure and its axes, and `fig, axs = plt.subplots(2, 2)` a grid | `ax = plt.axes()` gives one axes, saved with `ax.savefig`; `fig = plt.subplots(2, 2)` gives a figure that owns its axes, reached as `fig.axes[i]` row by row | A value has one owner, so `fig` and `ax` cannot share a figure: drawing on `ax` would not change what `fig.savefig` writes. [Coming from matplotlib](plotting.md#coming-from-matplotlib), [decision 0046](../decisions/0046-plotting.md) |

## What Python has that version 0 does not

Nested functions, a `lambda` kept in a variable rather than [given to a
call](function-types.md#a-lambda), generators and `yield`, `async`, `global` and `nonlocal`, `del`
other than `del d[k]`, `*args` in a definition, `*` on anything but a tuple in a call, `**kwargs`,
star assignment, `:=`, generator expressions but in [`sum`,
`any`, `all` and `next`](built-in-functions.md#generators-in-sum-any-all-and-next), `try` with
`else`, `raise ... from`, `with` other than `with unsafe:`, files and [context
managers](syntax.md#with-and-context-managers), decorators other than `@test`, `@bench`,
`@layout("C")`, [`@deprecated`](warnings.md#deprecations) and [`@property`](properties.md), and the
`type` statement. The compiler rejects each with a message; none is silently ignored. Some will come
later; the [Syntax](syntax.md) chapter lists what is accepted. Class inheritance will not come: it
is left out by design (see the table above).

## Names that look like Python's modules

`math`, `random`, `sys`, `os` and `subprocess` are this language's standard library modules, not
CPython's. They follow Python's names where Python has the function, so `from math import sqrt`
reads as expected, but `random` provides NumPy's `default_rng` and the counter-based `Philox`, which
Python's module does not. Running a program under CPython therefore needs a small shim library; roadmap
idea I.11 proposes one, to use CPython as a reference for checking the compiler's output.

A Python name Baryon does without is an error that names its replacement: `import numpy` says that
arrays are built in, `import pandas` that `DataFrame` is, and `FileNotFoundError`, `isinstance`,
`repr`, `random.random()` and `plt.xlabel()` each say what to write. So do the names of NumPy and
pandas that are written another way here: `Array.square(a)` says to write `a ** 2`, `df.iloc[1:3]`
to write `df[1:3]`, and `df * 2.0` to work on one column.
