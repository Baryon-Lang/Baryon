//! A function kept where version 0 cannot keep one is an error of the checker (decision 0026): in
//! an annotated container, in a list, given to a plain type parameter, or chosen between by a
//! conditional expression. Each passed the checker and failed in a later stage (roadmap 1.9.1347,
//! 1.9.1348 and 1.9.2050; issues #1951, #1952 and #1959).
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// Checks `text` as the `main.byn` of a package and returns every diagnostic, rendered and
/// joined by blank lines.
fn check(text: &str) -> String {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", text.strip_prefix('\n').unwrap_or(text)) {
        return error.to_string();
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// The annotations of local variables that hold a `Callable` where none can be kept.
#[test]
fn an_annotation_that_holds_a_callable_is_an_error() {
    let program = r#"
def twice(x: f64) -> f64:
    return x * 2.0


def main():
    a: dict[str, Callable[[f64], f64]] = {"a": twice}
    b: list[Callable[[f64], f64]] = []
    c: Callable[[f64], f64] | None = None
    d: tuple[Callable[[f64], f64], i64] = (twice, 1)
    e: Callable[[f64], f64]
    e = twice
    f: Callable[[f64], f64] = twice
    print(a["a"](1.0), len(b), c is None, d[1], e(1.0), f(1.0))
"#;
    assert_eq!(check(program),
        "\
error: a variable of type `dict[str, Callable[[f64], f64]]` is not supported in version 0
 --> main.byn:6:8
  |
6 |     a: dict[str, Callable[[f64], f64]] = {\"a\": twice}
  |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ a `Callable` kept as a value
  = note: neither a container nor an optional can hold a function; choose the function with `if` or `match` where it is called (decision 0026)

error: a variable of type `list[Callable[[f64], f64]]` is not supported in version 0
 --> main.byn:7:8
  |
7 |     b: list[Callable[[f64], f64]] = []
  |        ^^^^^^^^^^^^^^^^^^^^^^^^^^ a `Callable` kept as a value
  = note: neither a container nor an optional can hold a function; choose the function with `if` or `match` where it is called (decision 0026)

error: a variable of type `Callable[[f64], f64] | None` is not supported in version 0
 --> main.byn:8:8
  |
8 |     c: Callable[[f64], f64] | None = None
  |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^ a `Callable` kept as a value
  = note: neither a container nor an optional can hold a function; choose the function with `if` or `match` where it is called (decision 0026)

error: a variable of type `tuple[Callable[[f64], f64], i64]` is not supported in version 0
 --> main.byn:9:8
  |
9 |     d: tuple[Callable[[f64], f64], i64] = (twice, 1)
  |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ a `Callable` kept as a value
  = note: a tuple knows which function it holds only without an annotation, `t = (f, 1)` (decision 0095)

error: a variable of type `Callable[[f64], f64]` needs its function where it is declared
  --> main.byn:10:8
   |
10 |     e: Callable[[f64], f64]
   |        ^^^^^^^^^^^^^^^^^^^^ a `Callable` kept as a value
   = note: which function a variable holds must be known when compiling (decision 0026); write `f = name`, with the function's name"
    );
}

/// Functions given to a plain type parameter of a function, a method, a class function, an
/// `__init__` and a constructor, a received function among them, and held in a list. A function
/// inside a tuple is allowed, as extra arguments for a callback are (decision 0095).
#[test]
fn a_function_kept_as_a_value_is_an_error() {
    let program = r"
def twice(x: f64) -> f64:
    return x * 2.0


def first[T](x: T, ys: list[f64]) -> f64:
    return ys[0]


class Box[T](Struct):
    value: T


class Named[T](Struct):
    size: i64

    def __init__(self, value: T):
        self.size = 1

    def of(value: T) -> i64:
        return 2

    def beside[S](self, other: S | None) -> i64:
        return 3


def received(f: Callable[[f64], f64]) -> f64:
    return first(f, [1.0])


def main():
    print(first(twice, [1.0]), received(twice))
    box = Box(twice)
    print(box.value(1.0), Box[Callable[[f64], f64]](twice).value(1.0))
    print(Named(twice).size, Named.of(twice), Named(1).beside(twice))
    functions = [twice, twice]
    print(functions[0](1.0), [g(1.0) for g in [twice]])
    print(first((twice, 1), [1.0]))
";
    assert_eq!(check(program),
        "\
error: `first` cannot take a function for `x` in version 0
  --> main.byn:27:18
   |
27 |     return first(f, [1.0])
   |                  ^ a function
   = note: a type parameter stands for a value kept when the program runs, which a function is not (decision 0026); a parameter written as a `Callable` takes one

error: `first` cannot take a function for `x` in version 0
  --> main.byn:31:17
   |
31 |     print(first(twice, [1.0]), received(twice))
   |                 ^^^^^ a function
   = note: a type parameter stands for a value kept when the program runs, which a function is not (decision 0026); a parameter written as a `Callable` takes one

error: `Box` cannot hold a function for `value` in version 0
  --> main.byn:32:15
   |
32 |     box = Box(twice)
   |               ^^^^^ a function
   = note: a type parameter stands for a value kept when the program runs, which a function is not (decision 0026); a parameter written as a `Callable` takes one

error: `Box` cannot hold a function for `value` in version 0
  --> main.byn:33:53
   |
33 |     print(box.value(1.0), Box[Callable[[f64], f64]](twice).value(1.0))
   |                                                     ^^^^^ a function
   = note: a type parameter stands for a value kept when the program runs, which a function is not (decision 0026); a parameter written as a `Callable` takes one

error: `Named` cannot take a function for `value` in version 0
  --> main.byn:34:17
   |
34 |     print(Named(twice).size, Named.of(twice), Named(1).beside(twice))
   |                 ^^^^^ a function
   = note: a type parameter stands for a value kept when the program runs, which a function is not (decision 0026); a parameter written as a `Callable` takes one

error: `of` cannot take a function for `value` in version 0
  --> main.byn:34:39
   |
34 |     print(Named(twice).size, Named.of(twice), Named(1).beside(twice))
   |                                       ^^^^^ a function
   = note: a type parameter stands for a value kept when the program runs, which a function is not (decision 0026); a parameter written as a `Callable` takes one

error: `beside` cannot take a function for `other` in version 0
  --> main.byn:34:63
   |
34 |     print(Named(twice).size, Named.of(twice), Named(1).beside(twice))
   |                                                               ^^^^^ a function
   = note: a type parameter stands for a value kept when the program runs, which a function is not (decision 0026); a parameter written as a `Callable` takes one

error: a list cannot hold a function in version 0
  --> main.byn:35:17
   |
35 |     functions = [twice, twice]
   |                 ^^^^^^^^^^^^^^ its items are functions
   = note: choose the function with `if` or `match` where it is called (decision 0026)

error: a list cannot hold a function in version 0
  --> main.byn:36:47
   |
36 |     print(functions[0](1.0), [g(1.0) for g in [twice]])
   |                                               ^^^^^^^ its items are functions
   = note: choose the function with `if` or `match` where it is called (decision 0026)"
    );
}

/// A conditional expression that chooses between two functions, for a `Callable` parameter too,
/// where each branch alone would fit. The same function in both branches is no choice.
#[test]
fn a_choice_between_functions_is_an_error() {
    let program = r"
def twice(x: f64) -> f64:
    return x * 2.0


def half(x: f64) -> f64:
    return x / 2.0


def applied(f: Callable[[f64], f64]) -> f64:
    return f(4.0)


def chosen(f: Callable[[f64], f64], g: Callable[[f64], f64], k: i64) -> f64:
    same = applied(f if k > 0 else f if k > 1 else f)
    return same + applied(f if k > 0 else g) + applied(f if k > 0 else twice)


def main():
    k = 3
    print(applied(twice if k > 0 else half), applied(twice if k > 0 else twice))
    print(chosen(twice, half, k))
";
    assert_eq!(check(program),
        "\
error: both branches must be one function, found `f` and `g`
  --> main.byn:15:27
   |
15 |     return same + applied(f if k > 0 else g) + applied(f if k > 0 else twice)
   |                           ^^^^^^^^^^^^^^^^^ branches differ
   = note: which function a value holds must be known when compiling (decision 0026); call each function in its own branch, `f(x) if condition else g(x)`

error: both branches must be one function, found `f` and `twice`
  --> main.byn:15:56
   |
15 |     return same + applied(f if k > 0 else g) + applied(f if k > 0 else twice)
   |                                                        ^^^^^^^^^^^^^^^^^^^^^ branches differ
   = note: which function a value holds must be known when compiling (decision 0026); call each function in its own branch, `f(x) if condition else g(x)`

error: both branches must have one type, found the functions `twice` and `half`
  --> main.byn:20:19
   |
20 |     print(applied(twice if k > 0 else half), applied(twice if k > 0 else twice))
   |                   ^^^^^^^^^^^^^^^^^^^^^^^^ branches differ
   = note: `twice` and `half` are different functions, and which function a value holds must be known when compiling (decision 0026)"
    );
}

/// A `Callable` parameter read straight out of a struct that holds its tuple, chosen with
/// its tuple, and tuples of two parameters in one list. Each passed the checker and stopped the
/// build (roadmap 1.9.1380 and 1.9.1381; issues #2014 and #2015). A tuple in a local, the same
/// parameter in both branches, and module-level functions check clean.
#[test]
fn a_callable_lost_in_a_list_a_struct_or_a_choice_is_an_error() {
    let program = r"
def twice(x: f64) -> f64:
    return x * 2.0


class Box[T](Struct):
    value: T


def clean(f: Callable[[f64], f64], k: i64) -> f64:
    pair = ((f, 1), 2)
    same = (f, 1) if k > 0 else (f, 2)
    boxed = Box([(twice, 1)])
    return pair[0][0](1.0) + same[0](1.0) + boxed.value[0][0](1.0)


def lost(f: Callable[[f64], f64], g: Callable[[f64], f64]) -> f64:
    b = Box((f, 1))
    h = b.value[0]
    both = [(f, 1), (g, 1)]
    return b.value[0](1.0) + h(1.0) + float(both[0][1])


def chosen(f: Callable[[f64], f64], g: Callable[[f64], f64], k: i64) -> i64:
    pair = (f, 1) if k > 0 else (g, 1)
    nested = (1, (f, 1)) if k > 0 else (1, (g, 1))
    return pair[1] + nested[0]


def main():
    print(clean(twice, 1), lost(twice, twice), chosen(twice, twice, 1))
";
    assert_eq!(check(program),
        "\
error: `b.value[0]` may be any function in version 0
  --> main.byn:18:9
   |
18 |     h = b.value[0]
   |         ^^^^^^^^^^ not known when compiling
   = note: which function a value holds must be known when compiling (decisions 0026 and 0095); use the parameter itself, or put the tuple in a variable first

error: list items must hold one function, found `f` and `g`
  --> main.byn:19:12
   |
19 |     both = [(f, 1), (g, 1)]
   |            ^^^^^^^^^^^^^^^^ not known when compiling
   = note: which function a value holds must be known when compiling (decisions 0026 and 0095); use the parameter itself, or put the tuple in a variable first

error: `b.value[0]` may be any function in version 0
  --> main.byn:20:12
   |
20 |     return b.value[0](1.0) + h(1.0) + float(both[0][1])
   |            ^^^^^^^^^^ not known when compiling
   = note: which function a value holds must be known when compiling (decisions 0026 and 0095); use the parameter itself, or put the tuple in a variable first

error: both branches must be one function, found `f` and `g`
  --> main.byn:24:12
   |
24 |     pair = (f, 1) if k > 0 else (g, 1)
   |            ^^^^^^^^^^^^^^^^^^^^^^^^^^^ branches differ
   = note: which function a value holds must be known when compiling (decision 0026); call each function in its own branch, `f(x) if condition else g(x)`

error: both branches must be one function, found `f` and `g`
  --> main.byn:25:14
   |
25 |     nested = (1, (f, 1)) if k > 0 else (1, (g, 1))
   |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ branches differ
   = note: which function a value holds must be known when compiling (decision 0026); call each function in its own branch, `f(x) if condition else g(x)`"
    );
}

/// Appending a tuple with another function, or storing one in an item or a field, says which
/// functions differ, as assigning it to a variable does: the two types print alike (roadmap
/// 1.9.2076, issue #2035).
#[test]
fn a_store_of_another_function_names_both() {
    let program = "\
class Box[T](Struct):
    value: T


def twice(x: f64) -> f64:
    return x * 2.0


def half(x: f64) -> f64:
    return x / 2.0


def main():
    xs = [(twice, 1)]
    xs.append((half, 4))
    xs[0] = (half, 4)
    box = Box((twice, 1))
    box.value = (half, 4)
";
    assert_eq!(check(program),
        "\
error: expected `tuple[Callable[[f64], f64], i64]`, found `tuple[Callable[[f64], f64], i64]`
  --> main.byn:15:15
   |
15 |     xs.append((half, 4))
   |               ^^^^^^^^^ the list holds `tuple[Callable[[f64], f64], i64]`
   = note: `twice` and `half` are different functions, and which function a value holds must be known when compiling (decision 0026)

error: expected `tuple[Callable[[f64], f64], i64]`, found `tuple[Callable[[f64], f64], i64]`
  --> main.byn:16:13
   |
16 |     xs[0] = (half, 4)
   |             ^^^^^^^^^ the target holds `tuple[Callable[[f64], f64], i64]`
   = note: `twice` and `half` are different functions, and which function a value holds must be known when compiling (decision 0026)

error: expected `tuple[Callable[[f64], f64], i64]`, found `tuple[Callable[[f64], f64], i64]`
  --> main.byn:18:17
   |
18 |     box.value = (half, 4)
   |                 ^^^^^^^^^ the target holds `tuple[Callable[[f64], f64], i64]`
   = note: `twice` and `half` are different functions, and which function a value holds must be known when compiling (decision 0026)"
    );
}

/// A `Callable` parameter that a loop, a comprehension or a `match` unpacks straight from a struct
/// and the function then uses is an error: `last` once called `f` for both loops, since `g` had
/// one type for the whole function (roadmap 1.9.2077 and 1.9.2082, issues #2047 and #2066). An
/// unpacked name that is never used, and a list or tuple put in a variable first, check clean.
#[test]
fn a_callable_unpacked_from_a_struct_is_an_error() {
    let program = r"
class Jobs[T](Struct):
    items: T


def double(x: i64) -> i64:
    return x * 2


def clean(f: Callable[[i64], i64]) -> i64:
    jobs = Jobs([(f, 10)])
    result = 0
    for g, n in jobs.items:
        result += n
    items = jobs.items
    for h, n in items:
        result += h(n)
    return result


def last(f: Callable[[i64], i64]) -> i64:
    received = Jobs([(f, 10)])
    named = Jobs([(double, 10)])
    result = 0
    for g, n in received.items:
        result = g(n)
    for g, n in named.items:
        result = g(n)
    return result


def others(f: Callable[[i64], i64]) -> i64:
    nested = Jobs([[(f, 1)]])
    result = sum([a(n) for a, n in nested.items[0]])
    for b, n in reversed(nested.items[0]):
        result += b(n)
    match Jobs((f, 1)).items:
        case (c, n):
            result += c(n)
    pair = Jobs(((f, 1), 2))
    match pair.items:
        case ((d, n), k):
            result += d(n) + k
    return result


def main():
    print(clean(double), last(double), others(double))
";
    assert_eq!(check(program),
        "\
error: `g` may be any function in version 0
  --> main.byn:24:9
   |
24 |     for g, n in received.items:
   |         ^ not known when compiling
   = note: which function a value holds must be known when compiling (decisions 0026 and 0095); put `received.items` in a variable first, as in `items = received.items`, and unpack that

error: `g` may be any function in version 0
  --> main.byn:26:9
   |
26 |     for g, n in named.items:
   |         ^ not known when compiling
   = note: which function a value holds must be known when compiling (decisions 0026 and 0095); put `named.items` in a variable first, as in `items = named.items`, and unpack that

error: `a` may be any function in version 0
  --> main.byn:33:28
   |
33 |     result = sum([a(n) for a, n in nested.items[0]])
   |                            ^ not known when compiling
   = note: which function a value holds must be known when compiling (decisions 0026 and 0095); put `nested.items[0]` in a variable first, as in `items = nested.items[0]`, and unpack that

error: `b` may be any function in version 0
  --> main.byn:34:9
   |
34 |     for b, n in reversed(nested.items[0]):
   |         ^ not known when compiling
   = note: which function a value holds must be known when compiling (decisions 0026 and 0095); put `nested.items[0]` in a variable first, as in `items = nested.items[0]`, and unpack that

error: `c` may be any function in version 0
  --> main.byn:37:15
   |
37 |         case (c, n):
   |               ^ not known when compiling
   = note: which function a value holds must be known when compiling (decisions 0026 and 0095); put `Jobs((f, 1)).items` in a variable first, as in `items = Jobs((f, 1)).items`, and unpack that

error: `d` may be any function in version 0
  --> main.byn:41:16
   |
41 |         case ((d, n), k):
   |                ^ not known when compiling
   = note: which function a value holds must be known when compiling (decisions 0026 and 0095); put `pair.items` in a variable first, as in `items = pair.items`, and unpack that"
    );
}
