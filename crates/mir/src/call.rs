//! What a call calls and how its arguments pass: the [`Callee`] of a
//! [`Call`](crate::TerminatorKind::Call), the [`Builtin`] operations the backends build inline or
//! call the runtime for, and each [`Argument`]'s mode. The [`MathFunction`]s a `Builtin::Math`
//! call computes live in the `math` module.

use crate::{
    ArrayFile, DeviceMethod, FileMethod, LineReduction, MathFunction, Operand, PathMethod, Place,
    TextArrayStep, TextMethod, WarningsFunction,
};
use types::{Item, Type};

/// The function a [`Call`](crate::TerminatorKind::Call) calls.
#[derive(Clone, Debug, PartialEq, Eq, salsa::SalsaValue)]
pub enum Callee<'db> {
    /// A function or method named in the source, at these type arguments.
    Function {
        /// The function.
        item: Item<'db>,
        /// One type per type parameter of the function, in order; empty when it has none. In a
        /// built generic body these may themselves contain type parameters.
        type_arguments: Vec<Type<'db>>,
    },
    /// A function passed in as a value, of a `Callable` type.
    Value(Operand<'db>),
    /// A function the language provides, which has no item: each backend writes it itself.
    Builtin(Builtin),
}

/// A function the language provides that a [`Call`](crate::TerminatorKind::Call) can call by
/// [`Callee::Builtin`]. Built-ins that are only arithmetic, such as `len` or a conversion, are
/// lowered to rvalues instead; the ones here need code a backend or the runtime provides.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, salsa::SalsaValue)]
pub enum Builtin {
    /// Writes each argument to standard output in order, as Python's `print` writes it, with
    /// nothing between them and nothing after the last. Lowering spells out the separator and
    /// the line end as arguments of their own, so `print(a, b)` is a call with the arguments
    /// `a`, `" "`, `b` and `"\n"`, and the `sep=` and `end=` keywords need nothing more here.
    ///
    /// An argument is passed `Borrow`, or `Owned` when it is a constant. A `str` argument writes
    /// its characters unquoted. Any other value writes as the language reference's `print`
    /// entry says: a number, a `bool`, `None`, a `T | None`, a tuple, an enum member or a struct,
    /// whose items and fields write as Python's `repr` writes them. A backend that cannot write
    /// a type yet reports it. The destination has type `None` and the call cannot fail.
    Print,
    /// [`Print`](Self::Print) to standard error, for `print(..., file=sys.stderr)` (decision
    /// 0036, part 6): the same arguments, written the same way. Standard error is not buffered,
    /// so each piece is written at once. A failed write is ignored, as `Print`'s is; the call
    /// cannot fail.
    PrintError,
    /// Writes out what standard output holds back, for `print(..., flush=True)`: no arguments;
    /// the destination has type `None`. Standard output holds a line until it ends, so this
    /// matters after a `print` with `end=""`. A failed write is ignored; the call cannot fail.
    FlushOutput,
    /// A mathematical function of floats. Every argument and the destination have one float
    /// type, `f32` or `f64`; lowering converts integer operands first. The one exception is
    /// [`Power`](MathFunction::Power) of complex numbers, where every argument and the
    /// destination have one complex type instead. The call cannot fail.
    Math(MathFunction),
    /// `a.sum()` of an `Array` or `Fixed` array: one argument, the array, passed `Borrow`; the
    /// destination has the element type, or `i64` for an array of `bool`s.
    ///
    /// Floats are added in row-major order in `NumPy`'s pairwise tree, so the result has the
    /// same bits as `numpy.sum` of the same array and rounding error grows with the logarithm of
    /// the length, not the length.
    ///
    /// Integers and `bool`s need no tree, since integer addition is exact: they are added one at
    /// a time in row-major order with checked `+` (decision 0030), so an overflow panics at the
    /// same element as lowering's own loop would, and a `bool` counts as 0 or 1. Lowering writes
    /// this form only on a temporary it has just assigned a whole-array expression to, which
    /// array expansion then sums without storing (decision 0041, amended); a sum of a stored
    /// integer array is lowered to a loop instead, so no backend builds it.
    Sum,
    /// `a.sum(axis=k)` of a whole-array expression (decision 0041, amended): two arguments, the
    /// array, an `Array` of rank 2 or more passed `Borrow`, and the axis, a non-negative `i64`
    /// constant below the array's rank, passed `Owned`; the destination gets a new `Array` of
    /// the array's element type, or `i64` for `bool`s, with the array's lengths less the axis.
    /// Each element of it is the sum of the values along the axis, in the order lowering's own
    /// loops add them: floats along the last axis in [`Sum`](Self::Sum)'s pairwise tree, every
    /// other case one at a time in row-major order, with checked `+` for integers. Lowering
    /// writes it only on a temporary it has just assigned a whole-array expression to, and array
    /// expansion rewrites every call into loops, so no backend builds it. The call cannot fail
    /// except by an integer overflow, which panics.
    SumAlong,
    /// `a.min()` of a whole-array expression (decision 0041, amended): one argument, the array,
    /// an `Array` of floats or integers passed `Borrow`; the destination has the element type and
    /// gets the smallest element. The bits are those of a scan of the array in row-major order
    /// that keeps the first of several equal elements, which matters for `0.0` and `-0.0`, and
    /// the last NaN if there is any. An empty array panics, through a
    /// [`NotEmpty`](crate::Check::NotEmpty) check at the call. Lowering writes it only on a
    /// temporary it has just assigned a whole-array expression to, and array expansion rewrites
    /// every call into loops, so no backend builds it. The call cannot fail otherwise.
    Min,
    /// `a.max()` of a whole-array expression: as [`Min`](Self::Min), the largest element.
    Max,
    /// `a.dot(b)` of two rank-1 `Array` or `Fixed` arrays of floats: two arguments, the arrays,
    /// each passed `Borrow`, of one element type and the same length, which lowering checks
    /// first; the destination has the element type. Each product is rounded to the element
    /// type, and the products are added in [`Sum`](Self::Sum)'s pairwise order, so `a.dot(b)`
    /// has the same bits as `(a * b).sum()` without building `a * b`. A multiply and an add are
    /// never fused into one rounding. Integer dot products lower to a loop, as integer sums do.
    Dot,
    /// `left @ right` of two matrices as one call (decision 0040): three arguments, `left` and
    /// `right` passed `Borrow` and the result passed `InOut`, each a rank-2 `Array` of one float
    /// type, `f32` or `f64`. Lowering has checked that `left`'s columns match `right`'s rows and
    /// made the result with `left`'s rows and `right`'s columns; the call overwrites every
    /// element of it. The destination has type `None`. The call cannot fail.
    MatrixProduct {
        /// Whether the system BLAS multiplies, in a program built with `--blas`. The backend then
        /// calls `cblas_dgemm` or `cblas_sgemm`, which may add the products in any order, so the
        /// result can differ in the last bits, as `NumPy`'s does. Otherwise the runtime
        /// multiplies, and each entry has the bits of adding its products one at a time from
        /// the first, as the loop nest does that lowering writes for a small product.
        blas: bool,
    },
    /// One number for each line of floats along an axis of a large array, on every core (roadmap
    /// 3.10.31): three arguments, the array, an `Array` of rank 2 or more of `f32` or `f64`, passed
    /// `Borrow`; a divisor of the element type for the sums, passed `Owned`; and the result passed
    /// `InOut`, a new `Array` of the same element type with the array's lengths less the axis,
    /// every element of which the call overwrites. The destination has type `None`. Lowering has
    /// checked that a [`Min`](LineReduction::Min) or a
    /// [`Max`](LineReduction::Max) has an element along the axis. The call cannot fail.
    ReduceLines {
        /// What becomes of each line.
        reduction: LineReduction,
        /// The dimension the lines lie along, from 0 and below the array's rank.
        axis: u32,
    },
    /// How many leaves the pairwise tree of [`Sum`](Self::Sum) has for `count` values (decision
    /// 0041): one argument, `count`, an `i64` passed `Owned`; the destination is an `i64`, 1 for
    /// up to 128 values. Array expansion calls it, with
    /// [`PairwiseLeafEnd`](Self::PairwiseLeafEnd) and [`PairwiseCombine`](Self::PairwiseCombine),
    /// to sum a whole-array expression one leaf at a time without storing it. The call cannot
    /// fail.
    PairwiseLeaves,
    /// Where the leaf of the pairwise tree of `count` values that starts at `start` ends: two
    /// arguments, `count` and `start`, each an `i64` passed `Owned`, `start` being 0 or the end
    /// of the leaf before; the destination is an `i64`, the index of the next leaf's first
    /// value, or `count` for the last. A leaf holds at most 128 values. The call cannot fail.
    PairwiseLeafEnd,
    /// The pairwise sum of `count` values from the sums of its leaves: two arguments, `count`,
    /// an `i64` passed `Owned`, and the leaf sums in order, a rank-1 `Array` of floats passed
    /// `Borrow`, one per leaf, each the [`Sum`](Self::Sum) of that leaf's values. The
    /// destination has the element type and the bits [`Sum`](Self::Sum) of all the values
    /// would give. The call cannot fail.
    PairwiseCombine,
    /// `xs.append(value)` on a `list`: two arguments, the list passed `InOut` and the value
    /// passed `Owned`, of the list's element type; the destination has type `None`. When the
    /// buffer is full it grows to twice its capacity, at least 4 elements, so a run of appends
    /// costs amortized constant time per element, as Python's and Rust's do. Running out of
    /// memory panics; the call cannot fail otherwise.
    Append,
    /// `xs.pop()` on a `list`: one argument, the list passed `InOut`; the destination has the
    /// list's element type. It removes the last element and moves it to the destination, in
    /// constant time, and keeps the buffer, so a later append does not allocate. An empty list
    /// panics with `pop from empty list`, the message of Python's `IndexError`; the call cannot
    /// fail otherwise.
    Pop,
    /// `random.Philox(seed, stream)`: two arguments, the seed and the stream, each an `i64`
    /// passed `Owned`; the destination has type `Philox`. It makes the generator whose numbers
    /// match `NumPy`'s `Generator(Philox(key=seed).jumped(stream))` (decision 0028). A negative
    /// seed or stream panics; the call cannot fail otherwise.
    Philox,
    /// `generator.uniform()`: one argument, a `Philox` passed `InOut`; the destination has type
    /// `f64`. It draws the generator's next 64-bit output `u` and gives `(u >> 11) * 2**-53`, a
    /// float in `[0, 1)`, as `NumPy`'s `Generator.random()` does. The call cannot fail.
    Uniform,
    /// The full product of two whole numbers with a carry added, `a * b + c`: three arguments,
    /// each a `u64` passed `Owned`; the destination is a `tuple[u64, u64]`, the high 64 bits of
    /// the 128 and then the low 64. The result always fits, so nothing is checked in any build
    /// and the call cannot fail. It is one multiplication and one addition of the processor:
    /// numbers of several words are multiplied, and with `b` of 1 added, by passing the high
    /// half on as the next carry. Only the standard library's own files can write it.
    CarryingProduct,
    /// Compares two `str`s as Python orders them, by code point with a prefix first: two
    /// arguments, each a `str` passed `Borrow`, or `Owned` for a literal; the destination has type
    /// `i64` and gets -1 when the first comes first, 0 when they are equal and 1 when the second
    /// comes first. Lowering compares that with 0 for `==`, `!=`, `<`, `<=`, `>` and `>=`. It
    /// reads both strings, so it costs time linear in the shorter. The call cannot fail.
    CompareStr,
    /// `needle in haystack` on two `str`s: two arguments, the haystack then the needle, each
    /// passed `Borrow`, or `Owned` for a literal; the destination has type `bool`. The empty
    /// string is in every string. The search takes time linear in the two lengths. The call
    /// cannot fail.
    ContainsStr,
    /// `len(text)` of a `str`: one argument passed `Borrow`, or `Owned` for a literal; the
    /// destination has type `i64`. It counts characters, code points, as Python does, not bytes,
    /// so it reads the whole string. The call cannot fail.
    LengthStr,
    /// One character of a `str`, for `for c in text` (roadmap 1.13.8): two arguments, the `str`
    /// passed `Borrow`, or `Owned` for a literal, and a cursor, an `i64` byte offset passed
    /// `InOut`; the destination is a `str` that borrows the bytes of the character that starts at
    /// the cursor, flagged as not owned (decision 0022), so it is never freed. The call moves the
    /// cursor past the character, so a loop that starts the cursor at 0 and calls it once for each
    /// of the [`LengthStr`](Self::LengthStr) characters visits each character in order.
    ///
    /// The cursor must be the first byte of a character inside the string, which that loop
    /// guarantees, so the call checks nothing. It reads one byte to find the character's width
    /// in UTF-8, so it takes constant time. The call cannot fail.
    CharacterStr,
    /// A method of `str`, such as `split` or `strip`, or indexing and slicing one (roadmap
    /// 1.13.12). [`TextMethod`] says what each takes and gives.
    Text(TextMethod),
    /// A step that builds or reads a text array, `Array[str, 1]` (roadmap 3.13.3).
    /// [`TextArrayStep`] says what each takes and gives.
    TextArray(TextArrayStep),
    /// Looks a key up in a `dict` (decision 0035): two arguments, the `dict` and the key, of the
    /// key type, each passed `Borrow`, so a constant key is put in a local first; the destination is an
    /// `i64`, the position of the key's entry, or -1 when the key is not there. The position
    /// names the entry with an [`Index`](crate::Projection::Index) step on the `dict`.
    ///
    /// It hashes the key once and compares it with the keys in its probe sequence, so it takes
    /// constant time on average, plus the key's length for a `str`. The call cannot fail.
    DictFind,
    /// Adds a key that is not in a `dict` yet: two arguments, the `dict` passed `InOut` and the
    /// key passed `Owned`, as a move or copy of a place; the destination is an `i64`, the position of the new entry, the last
    /// in insertion order. The entry's value is not set: the stage that writes this call writes
    /// the value with an [`Index`](crate::Projection::Index) step before anything reads the
    /// `dict`, as lowering of `d[k] = v` does after a [`DictFind`](Self::DictFind) that gave -1.
    ///
    /// Adding may move every entry, so a position from before the call is stale after it. The
    /// table grows by doubling, so a run of insertions costs amortized constant time each.
    /// Running out of memory panics; the call cannot fail otherwise.
    DictInsert,
    /// Removes the entry at a position from a `dict`, as `d.pop(k)` does once it has found `k`:
    /// two arguments, the `dict` passed `InOut` and the position, an `i64` from
    /// [`DictFind`](Self::DictFind) that is not -1, passed `Owned`; the destination has the
    /// value type and receives the value, moved out. The key is dropped. The entry becomes a hole
    /// that iteration skips, so the other entries keep their positions and their order. The call
    /// cannot fail.
    DictRemove,
    /// Steps through a `dict` in insertion order: two arguments, the `dict` passed `Borrow` and a
    /// position, an `i64` of 0 or more, passed `Owned`; the destination is an `i64`, the first
    /// position at or after the argument that holds an entry, or -1 when none does. A loop over a
    /// `dict` starts at 0 and passes one past each position it visits. The call cannot fail.
    DictNext,
    /// `s.pop()` on a set, a `dict` whose values take no memory: one argument, the `dict` passed
    /// `InOut`; the destination has the key type and receives the key of the newest entry, the
    /// last in insertion order, moved out. The entry is gone, at the same cost at any size, and
    /// the other entries keep their positions. The values must own no memory, since the call
    /// leaves the entry's value undropped. An empty one panics with `pop from an empty set`, the
    /// message of Python's `KeyError`; the call cannot fail otherwise.
    SetPop,
    /// `len(sys.argv)`, how many command-line arguments the program was started with, the
    /// program itself included (decision 0036): no arguments; the destination has type `i64`.
    /// Lowering builds `sys.argv` from it and [`Argument`](Self::Argument). The call cannot fail.
    ArgumentCount,
    /// One command-line argument, `sys.argv[i]` (decision 0036): one argument, the index, an
    /// `i64` passed `Owned`, at least 0 and below [`ArgumentCount`](Self::ArgumentCount), which
    /// lowering guarantees; the destination is a new owned `str`. Bytes that are not UTF-8 read
    /// as U+FFFD. It copies the argument, so it costs time linear in its length. The call cannot
    /// fail.
    Argument,
    /// Reads an environment variable, as `os.environ.get(name)` does (decision 0036): two
    /// arguments, the name, a `str` passed `Borrow`, or `Owned` for a literal, and a `bool`
    /// passed `InOut` that the call sets to whether the variable is set; the destination is a
    /// new owned `str`, the value, or the empty string when it is not set. Lowering builds the
    /// `str | None` of `get`, and the panic of `os.environ[name]`, from the two. A value that is
    /// not UTF-8 reads with U+FFFD in place of each bad sequence. The call cannot fail.
    EnvironmentGet,
    /// Every environment variable, for `os.environ.copy()` (decision 0036): no arguments; the
    /// destination is a new `list[str]` of two elements for each variable, its name then its
    /// value, with the variables in the reverse of the order the operating system gives. So
    /// popping the list twice gives the next variable's value, then its name, in the operating
    /// system's order, which is how lowering fills the `dict[str, str]`. Each name appears once:
    /// of two variables with one name, the first is kept, the one
    /// [`EnvironmentGet`](Self::EnvironmentGet) reads. A name or value that is not UTF-8 reads
    /// with U+FFFD in place of each bad sequence. It copies every name and value, one
    /// allocation each. The call cannot fail.
    EnvironmentEntries,
    /// `sys.exit(status)` (decision 0036): one argument, the status, an `i64` passed `Owned`;
    /// the destination has type `None`, and the call never returns. It writes out what `print`
    /// holds back and ends the program with the status, running nothing else on the way out. A
    /// status outside 0 to 255 panics.
    Exit,
    /// `time.perf_counter()` and `time.monotonic()` (roadmap 1.13.19): no arguments; the
    /// destination is an `f64`, seconds on a clock that never goes back and that a change of the
    /// system's date does not move. Only the difference of two readings means anything, as in
    /// Python. The clock is `CLOCK_MONOTONIC` on Linux, the one Python reads there, and
    /// `CLOCK_UPTIME_RAW` (`mach_absolute_time`) on macOS; neither counts time the machine
    /// sleeps. The call cannot fail.
    MonotonicClock,
    /// `time.time()` (roadmap 1.13.19): no arguments; the destination is an `f64`, the seconds
    /// since 1970-01-01 00:00:00 UTC on the system's clock, as Python gives them. That clock can
    /// jump when the system's date is set, so time a computation with
    /// [`MonotonicClock`](Self::MonotonicClock) instead. The call cannot fail.
    WallClock,
    /// How many seconds the computer's own clock is ahead of UTC at a moment, with summer time:
    /// one argument, an `i64` of seconds since 1970 began in UTC, passed `Owned`; the destination
    /// is an `i64`. The standard `datetime` module reads it.
    LocalOffset,
    /// A number the operating system knows (roadmap 1.7.155): one argument, an `i64` passed `Owned`
    /// that chooses it; the destination is an `i64`. 0 and 1 are nanoseconds, on the clock of
    /// [`MonotonicClock`](Self::MonotonicClock) and since 1970 on the system's; 2 is the process id
    /// and 3 how many threads the machine runs at once. The standard `time` and `os` modules read
    /// them. The call cannot fail.
    SystemNumber,
    /// `time.sleep(seconds)` (roadmap 1.7.92): one argument, an `f64` passed `Owned`; the
    /// destination has type `None`. The thread that calls it waits that long, or a little longer,
    /// and uses no processor time. A negative number of seconds, a NaN and one too large for the
    /// system's clock panic.
    Sleep,
    /// Sorts a `list` in place, for `sorted(values)` (roadmap 1.13.13): two arguments, the list
    /// passed `InOut` and a `bool` passed `Owned`, set to sort from the largest; the destination
    /// has type `None`. The elements are numbers, `bool`s or `str`s, which Python orders: numbers
    /// by value, `str`s by code point with a prefix first. The sort is stable, also from the
    /// largest, so equal elements keep their order, as Python's does, and every float NaN goes
    /// last either way, as `numpy.sort` puts it (chief designer, 2026-11-10). It is a merge sort:
    /// O(n log n) comparisons and a buffer of half the list. The call cannot fail.
    Sort,
    /// `x.copy()` where the type of `x` is a type parameter (roadmap 1.9.60, decision 0066):
    /// one argument, the value, passed `Borrow`; the destination has its type and owns memory
    /// of its own, so changing one leaves the other alone. Lowering builds a generic body once,
    /// where it cannot choose among the copies each type has, so it writes this in their place.
    /// Monomorphization turns it into a direct call of the type's own `copy` method when the
    /// type argument is a struct that has one. A backend writes it for every other type it
    /// knows how to copy and reports the rest. The call cannot fail; running out of memory
    /// panics.
    Copy,
    /// Whether the slot of a `@cached_property` holds a value: one argument, the slot's inner
    /// list passed `Borrow`; the destination is a `bool`. Other threads may fill the slot at the
    /// same time, so the read is atomic, and once it gives `True` the value stays where it is
    /// for as long as the struct is borrowed. The call cannot fail.
    KeptFilled,
    /// Fills the slot of a `@cached_property`: two arguments, the slot's inner list passed
    /// `Borrow` and a list of one value passed `Owned`; the destination is a list of the same
    /// type. When the slot is empty the value moves in and the destination is empty. When another
    /// thread filled it first, its value stays and the destination gets this one back, to be
    /// dropped. The call cannot fail.
    KeptFill,
    /// Empties the slot of a `@cached_property`, whose struct changed: one argument, the slot's
    /// inner list passed `Borrow`; the destination is the list that was there, to be dropped.
    /// The call cannot fail.
    KeptEmpty,
    /// `Array.frombuffer(data, dtype, count, offset, stride, byteorder)` (decision 0036 as
    /// amended, roadmap 1.14.6 and 1.14.26): five arguments, the bytes, an `Array[u8, 1]`
    /// passed `Borrow`, then the count, the offset and the stride, each an `i64` passed
    /// `Owned`, then whether the bytes are big-endian, a `bool` constant passed `Owned`. The
    /// destination is a new `Array[T, 1]`, and its `T` is the element type read: a number, a
    /// `bool`, a `Fixed` array or a `Copy` struct of them, and a whole number or a float that
    /// is not complex when the bytes are big-endian. The call skips `offset` bytes, then
    /// copies `count` elements whose starts lie `stride` bytes apart, or every element that
    /// fits when `count` is negative; a stride of 0 is the element's size, elements end to
    /// end. Each element is its bytes as they lie in memory, turned around when they are
    /// big-endian. A byte read into a `bool` becomes `True` unless it is 0. It panics when the
    /// offset is not from 0 to the number of bytes, when the stride is negative, when the
    /// bytes after the offset hold fewer than `count` elements, or, with a negative `count`
    /// and elements end to end, when they are not a whole number of elements. The call cannot
    /// fail otherwise: it has no error edge. It costs one allocation and one copy of the
    /// elements it reads.
    FromBuffer,
    /// `a.tobytes()` (decision 0036 as amended, roadmap 1.14.6): one argument, the array, of
    /// any rank and of elements that own no memory, passed `Borrow`. The destination is a new
    /// `Array[u8, 1]`: the bytes of every element the array sees, as they lie in memory, in
    /// row-major order, so a view gives only its own elements. The call cannot fail. It costs
    /// one allocation and one copy of the elements.
    ToBytes,
    /// `round(x, digits)` (roadmap 1.13.13): two arguments, each passed `Owned`, the number, an
    /// `f32`, an `f64` or an `i64`, and the digits, an `i64`; the destination has the number's
    /// type. It gives the multiple of `10 ** -digits` nearest the number's exact value, ties to
    /// the even multiple, as Python's `round` does, so `round(2.675, 2)` is `2.67`. An integer
    /// with zero or more digits is itself; one whose result does not fit panics with
    /// ``integer overflow in `round` ``. NaN and the infinities come back unchanged.
    RoundDigits,
    /// `sys.stdin`, `sys.stdout` or `sys.stderr` (decision 0036, part 6): one argument, the
    /// stream's number, an `i64` constant passed `Owned`, 0, 1 or 2 in that order; the
    /// destination is a new `File`, a handle on the stream. Every read of `sys.stdout` makes a
    /// handle of its own, so a module needs no variable to hold one. Closing or dropping the
    /// handle leaves the stream open. Making one allocates a few bytes. The call cannot fail.
    StandardStream,
    /// `input(prompt)` (decision 0036, part 6): one argument, the prompt, a `str` passed
    /// `Borrow`, or `Owned` for a literal, the empty string when the source gives none; the
    /// destination is a new owned `str`, the next line of standard input without its line end.
    /// It writes the prompt to standard output and writes standard output out first. Bytes that
    /// are not UTF-8 read as U+FFFD. At the end of the input it fails: its call has an error
    /// edge whose local is a `Raises[None, EOFError]`, with `EOFError` the class of the standard
    /// library's own source (decision 0038).
    Input,
    /// `open` or a method of the `File` it returns (decision 0036). [`FileMethod`] says what each
    /// takes and gives. Each can fail: its call has an error edge.
    File(FileMethod),
    /// An operation on a path or a directory: a part of a `pathlib.Path`, a question to the file
    /// system, or a directory function of `os` (decision 0036). [`PathMethod`] says what each
    /// takes and gives, and which can fail and so have an error edge.
    Path(PathMethod),
    /// `Array.fromfile` or `a.tofile`, which read and write an array's elements as a file of
    /// raw bytes (decision 0036), `Array.load` or `Array.save`, which read and write a `.npy`
    /// file (decision 0043), `fits.getheader`, `fits.getdata` or `fits.writeto`, which read
    /// and write a FITS file (decision 0044), the `netCDF4` module's reads of a `NetCDF`
    /// classic file (decision 0047), or the `h5by` module's reads and writes of an HDF5 file
    /// (decision 0052). [`ArrayFile`] says what each takes and gives. Each can fail, as a
    /// [`File`](Self::File) call can: its call has an error edge.
    ArrayFile(ArrayFile),
    /// `subprocess.run(args, ...)` (decision 0036, part 8): runs the program `args[0]` names,
    /// found on `PATH`, with the rest of `args` as its arguments and no shell, and waits for it.
    /// Six arguments, in this order:
    ///
    /// 1. `args`, a `list[str]` passed `Borrow`. An empty list panics.
    /// 2. `capture_output`, a `bool` passed `Owned`.
    /// 3. `input`, a `str` passed `Borrow`, or `Owned` for a literal: the program's standard
    ///    input.
    /// 4. `cwd`, a `str` passed the same way: the directory the program runs in.
    /// 5. `env`, a `dict[str, str]` passed `Borrow`: the program's whole environment.
    /// 6. `timeout`, an `f64` passed `Owned`: the seconds the program may run.
    ///
    /// Each of the last four is the constant `None`, passed `Owned`, when the call leaves its
    /// keyword out: the program then shares the caller's standard input, directory and
    /// environment, and runs without a limit.
    ///
    /// The destination is a new `CompletedProcess`, the class of the standard library's own
    /// source (decision 0038), whose `stdout` and `stderr` are empty unless `capture_output` is
    /// set. Like a [`File`](Self::File) call it can fail, so it has an error edge whose local is
    /// a `Raises[None, OSError]`: the program cannot be started, the timeout passed, or captured
    /// output is not UTF-8. A program that exits with a status other than 0 is not a failure.
    /// Captured output is held in memory whole.
    Run,
    /// An operation of the `warnings` module (decision 0082), such as `warnings.warn`; the
    /// [`WarningsFunction`] says which, and what its arguments and destination are. None can
    /// fail, so the call has no error edge.
    Warnings(WarningsFunction),
    /// An operation on an array in a GPU's memory, or on the GPU itself (decision 0093).
    /// [`DeviceMethod`] says what each takes and gives. Each can fail: its call has an error
    /// edge.
    Device(DeviceMethod),
}

impl Builtin {
    /// The name the source calls it by.
    ///
    /// ```
    /// assert_eq!(mir::Builtin::Print.name(), "print");
    /// assert_eq!(mir::Builtin::PrintError.name(), "print to sys.stderr");
    /// assert_eq!(mir::Builtin::StandardStream.name(), "standard stream");
    /// assert_eq!(mir::Builtin::Input.name(), "input");
    /// assert_eq!(mir::Builtin::Math(mir::MathFunction::Sqrt).name(), "math.sqrt");
    /// assert_eq!(mir::Builtin::Sum.name(), "sum");
    /// assert_eq!(mir::Builtin::SumAlong.name(), "sum along an axis");
    /// assert_eq!(mir::Builtin::Max.name(), "max");
    /// assert_eq!(mir::Builtin::Dot.name(), "dot");
    /// assert_eq!(mir::Builtin::MatrixProduct { blas: true }.name(), "@ through BLAS");
    /// assert_eq!(mir::Builtin::MatrixProduct { blas: false }.name(), "@");
    /// assert_eq!(mir::Builtin::PairwiseCombine.name(), "pairwise combine");
    /// assert_eq!(mir::Builtin::Append.name(), "list.append");
    /// assert_eq!(mir::Builtin::Pop.name(), "list.pop");
    /// assert_eq!(mir::Builtin::Philox.name(), "random.Philox");
    /// assert_eq!(mir::Builtin::Uniform.name(), "Philox.uniform");
    /// assert_eq!(mir::Builtin::CarryingProduct.name(), "carrying product");
    /// assert_eq!(mir::Builtin::ContainsStr.name(), "str in");
    /// assert_eq!(mir::Builtin::CharacterStr.name(), "str character");
    /// assert_eq!(mir::Builtin::Text(mir::TextMethod::Split).name(), "str.split");
    /// assert_eq!(mir::Builtin::DictFind.name(), "dict lookup");
    /// assert_eq!(mir::Builtin::Exit.name(), "sys.exit");
    /// assert_eq!(mir::Builtin::MonotonicClock.name(), "time.monotonic");
    /// assert_eq!(mir::Builtin::WallClock.name(), "time.time");
    /// assert_eq!(mir::Builtin::Sleep.name(), "time.sleep");
    /// assert_eq!(mir::Builtin::Sort.name(), "sorted");
    /// assert_eq!(mir::Builtin::Copy.name(), "copy through a type parameter");
    /// assert_eq!(mir::Builtin::KeptFill.name(), "kept value");
    /// assert_eq!(mir::Builtin::FromBuffer.name(), "Array.frombuffer");
    /// assert_eq!(mir::Builtin::ToBytes.name(), "Array.tobytes");
    /// assert_eq!(mir::Builtin::File(mir::FileMethod::Write).name(), "File.write");
    /// assert_eq!(mir::Builtin::Path(mir::PathMethod::Parent).name(), "Path.parent");
    /// assert_eq!(mir::Builtin::ArrayFile(mir::ArrayFile::ToFile).name(), "Array.tofile");
    /// assert_eq!(mir::Builtin::Run.name(), "subprocess.run");
    /// assert_eq!(
    ///     mir::Builtin::Warnings(mir::WarningsFunction::Warn).name(),
    ///     "warnings.warn"
    /// );
    /// assert_eq!(mir::Builtin::Device(mir::DeviceMethod::Open).name(), "gpu.device");
    /// ```
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Print => "print",
            Self::PrintError => "print to sys.stderr",
            Self::FlushOutput => "flush of print",
            Self::Math(function) => function.name(),
            Self::Sum => "sum",
            Self::SumAlong => "sum along an axis",
            Self::Min => "min",
            Self::Max => "max",
            Self::Dot => "dot",
            Self::MatrixProduct { blas: true } => "@ through BLAS",
            Self::MatrixProduct { blas: false } => "@",
            Self::ReduceLines { reduction, .. } => reduction.name(),
            Self::PairwiseLeaves => "pairwise leaves",
            Self::PairwiseLeafEnd => "pairwise leaf end",
            Self::PairwiseCombine => "pairwise combine",
            Self::Append => "list.append",
            Self::Pop => "list.pop",
            Self::Philox => "random.Philox",
            Self::Uniform => "Philox.uniform",
            Self::CarryingProduct => "carrying product",
            Self::CompareStr => "str comparison",
            Self::ContainsStr => "str in",
            Self::LengthStr => "len of str",
            Self::CharacterStr => "str character",
            Self::Text(method) => method.name(),
            Self::TextArray(step) => step.name(),
            Self::DictFind => "dict lookup",
            Self::DictInsert => "dict insert",
            Self::DictRemove => "dict remove",
            Self::DictNext => "dict iteration",
            Self::SetPop => "set pop",
            Self::ArgumentCount => "len of sys.argv",
            Self::Argument => "sys.argv item",
            Self::EnvironmentGet => "os.environ.get",
            Self::EnvironmentEntries => "os.environ.copy",
            Self::Exit => "sys.exit",
            Self::MonotonicClock => "time.monotonic",
            Self::WallClock => "time.time",
            Self::LocalOffset => "time._local_offset",
            Self::SystemNumber => "time._system_number",
            Self::Sleep => "time.sleep",
            Self::Sort => "sorted",
            Self::Copy => "copy through a type parameter",
            Self::KeptFilled => "kept value test",
            Self::KeptFill => "kept value",
            Self::KeptEmpty => "kept value removal",
            Self::FromBuffer => "Array.frombuffer",
            Self::ToBytes => "Array.tobytes",
            Self::RoundDigits => "round",
            Self::StandardStream => "standard stream",
            Self::Input => "input",
            Self::File(method) => method.name(),
            Self::Path(method) => method.name(),
            Self::ArrayFile(method) => method.name(),
            Self::Run => "subprocess.run",
            Self::Warnings(function) => function.name(),
            Self::Device(method) => method.name(),
        }
    }
}

/// One argument of a call, in the mode its parameter declares (decision 0006). The modes stay
/// visible here so the reference checker and the backends' `noalias` metadata read them directly.
#[derive(Clone, Debug, PartialEq, Eq, salsa::SalsaValue)]
pub enum Argument<'db> {
    /// A read-only borrow of the place, the default mode.
    Borrow(Place),
    /// An `InOut` borrow: the callee may change the place, and nothing else may touch it during
    /// the call.
    InOut(Place),
    /// An `Owned` argument: the value moves, or for a copy type copies, into the callee.
    Owned(Operand<'db>),
    /// `*args` in a generic body: each element of the tuple at the place, borrowed, as an
    /// argument of its own (the decision 0026 amendment). The tuple's type is `tuple[*Ts]`, so
    /// how many elements it has is known only in an instance: monomorphization replaces this
    /// with one [`Borrow`](Self::Borrow) of each element, and no later stage sees it.
    Spread(Place),
}
