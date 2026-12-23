# 0096. The `Fields` trait: a struct a library can read field by field, and `argparse`'s options struct

Status: Accepted (the chief designer, 2026-12-21, cards 228, 229 and 230); amended
2026-12-23 (card 265): a library function may take a number type
Date: 2026-12-21
Roadmap: 1.7.41, 1.7.46, 1.13.27

## Context

The chief designer asked for `argparse`, so that command-line tools can be built on AstroBaryon,
Photutils-Baryon and Baryon Gimp (roadmap 1.13.27). On card 226 (2026-12-21) he chose the
shape: a program declares its options as a struct with typed fields and defaults, and parsing
fills it, so a misspelled option name or a wrong type is a compile error rather than a
surprise at run time. Field defaults came first ([decision 0097](0097-struct-field-defaults.md)).

What was left is how a library reads a struct it has never seen. Until this record nothing in
Baryon could: a class could not be passed as an argument (`parse_args(Options)` was "lowering
does not handle names other than variables, parameters and constants yet"), a program could not
write a generic function's type arguments at the call, a trait could list only methods that
take `self`, and the compiler wrote no function a program had not written, besides the field
defaults of decision 0097. The coordinator asked for a general interface that config files,
environment variables and table rows can use later, not a rule for `argparse` alone.

Python has the same need and meets it with run-time reflection: `dataclasses.fields(Options)`,
`typing.get_type_hints`, and Typer or tyro, which build a parser from a function's parameters
or a dataclass's fields. Baryon has no reflection at run time; it does the same at compile time.

Card 228 (answered 2026-12-21, "Typer's rule") approved the trait, the two functions the
compiler writes, `type[S]` and the mapping below, as the card stated them. Card 229 (answered
the same day, "Accept all four as stated") approved the four points the card had left open:
which field types convert, the two edge errors, and subcommands as a listed limit. Card 230
(answered the same day, "Accept, but rename (g)") approved the seven details this record states
beyond those cards: how `bool` text reads, the errors of `from_texts` and their wording, that
only the standard library declares `type[S]` for now, where the two edge errors fire, that
generic structs cannot name `Fields` yet, and the third class function, renamed from
`__doc__()` to `docstring()`.

## Decision

1. **`Fields` is a standard trait a struct names to be read field by field:**
   `class Options(Struct, Fields)`. Like `Copy`, it is a name every module has without an
   import, and it adds no fields. A struct that names it must have fields of the types
   point 3 lists; any other field type is a compile error at the field, naming the field and
   its type.
2. **The compiler writes three class functions for such a struct:**
   - `Options.fields()` gives a `list[Field]`, one per field in declaration order. A `Field`
     holds the field's `name`, its `type` as written (`f64`, `list[str]`), its `doc`, the
     docstring written after it or `""`, and its `default` as written (`3.0`), or `None`
     when it has none.
   - `Options.from_texts(values)` builds an `Options` from a `dict[str, list[str]]` of texts
     by field name, converting each field's texts by its type. A field whose name is missing
     takes its default. It raises `ValueError` for text that does not convert, for a field
     with no default whose name is missing, and for a field that is not a list given more
     than one text. The message names the field first: `radius: invalid f64 value: 'abc'`.
   - `Options.docstring()` gives the struct's docstring, or `""` when it has none: the text
     Python reads as the attribute `Options.__doc__`. It has a plain name rather than
     Python's, so that `__doc__` stays free for a Python-style attribute if Baryon gains
     class attributes; it is how a generic reader such as `argparse` finds the description,
     which `fields()` does not hold.
3. **The types that convert, for now, are the built-in ones:** `str`, the integer types,
   `f32`, `f64`, `bool`, and `T | None` and `list[T]` of those. An integer reads as `int(text)`
   reads it and must fit its type; a float as `float(text)`; a `bool` from `True` or `False`.
   A library type such as `Angle`, `Quantity`, `Time` or `SkyCoord` does not convert yet: how
   it opts in, so that `--radius 3arcsec` reaches the type's own parser, comes later by card.
4. **A library function may take a class as a value, written `type[S]`:** a parameter
   `options: type[S]` takes the class name, `Options`, and binds `S` to it, as Python's
   `type[S]` annotation means. Inside a function whose `S` is bounded by `Fields`,
   `S.fields()`, `S.from_texts(values)` and `S.docstring()` call the struct's functions. The
   parameter holds no data and costs nothing at run time. In version 0 only standard-library functions
   declare a `type[S]` parameter; any function may pass a class to one.
5. **`argparse.parse_args(Options)` maps fields to the command line by Typer's rule:**
   - A field with no default is a positional argument, required, in declaration order.
   - A field with a default is an option `--name`, with each `_` written `-`.
   - A `bool` with default `False` is a flag `--name` that sets it; with default `True`, a
     flag `--no-name` that clears it.
   - A `list[T]` takes one value or more as a positional argument (`nargs="+"`), any number
     as an option (`nargs="*"`).
   - `T | None = None` is an option that may be left out.
   - The help of each argument is the field's docstring, and the description is the struct's
     docstring. Help, usage and errors are Python 3.13's, character for character.
6. **Three shapes are compile errors at the field,** because no reading of them is clear:
   - A `bool` field with no default: "a `bool` field read from the command line needs a
     default", with a note to give it `= False` or `= True`.
   - A second `list` field with no default: "only one list field may be a positional
     argument", since the split between two lists is ambiguous. Python's `argparse` accepts it
     and gives every value to the first; Baryon refuses rather than copy that.
   - Two fields with the same option, `clip: bool = True` beside `no_clip: bool = False`, or
     an option field named `help`: the second could never be given. Added in review; Python's
     `add_argument` raises "conflicting option string" for both.
   In version 0 `argparse` is the only reader of `Fields`, so the checker applies these at the
   struct that names `Fields`. When a second reader comes, they move to `argparse`'s own call.

## Listed limits

- **Subcommands** (`tool fit ...`, `tool plot ...`): one options struct per program. A later
  card decides their shape.
- **Short flags and choices** (`-r`, `choices=`): not yet; a later card adds them.
- **Library types as fields** (point 3): a later card decides how they opt in.
- **Generic structs and nested structs** cannot name `Fields` yet.

## Consequences

- No program that compiled before changes: `Fields`, `Field` and `type` are new names in
  the standard library's `builtins`, which a program's own names hide.
- A Baryon tool reads its flags, prints its help and reports errors as a Python tool built on
  `argparse` does, with exit status 2 on an error, so scripts that call Python tools can call
  Baryon ones unchanged.
- The three functions are the whole interface. A reader of config files, environment variables
  or table rows needs no new compiler work: it gathers texts by field name and calls
  `from_texts`.

## Options considered

- **Every field an option** (tyro's default): no positional arguments, so `tool m31.fits`
  becomes `tool --image m31.fits`. Rejected on card 228: the usual shape of an astronomy tool is
  a positional file.
- **The mapping written in the type** (`Positional[str]`, `Flag[f64, "-r"]`): more names to
  learn and more checker work before the first tool runs. Rejected on card 228; wrappers can
  come later for the cases that need them.
- **Typed getters on a parser** (`args.get_float("radius")`): rejected on card 226, since a
  misspelled name is found only at run time.

## Amendment, 2026-12-23: a library function may take a number type

An image holds its pixels as 8-bit, 16-bit or float numbers, and a program says which it wants:
`image.to_array(u16)`, as NumPy's `np.asarray(image, dtype=np.uint16)`. The type of the result
follows from the type named, `Array[u16, 3]`, so the name must reach the checker as a type.
Point 4 let a library function take a struct that way; the chief designer extended it to number
types on card 265 (2026-12-23, "Accept all five").

7. **Where a `type[...]` is expected, the name of a built-in number type is a value too:** an
   integer type (`int` and `i8` to `u64`), a float type (`float`, `f32`, `f64`) or a complex
   type (`complex`, `complex64`, `complex128`). `u16` there has the type `type[u16]`; `int` is
   `type[i64]`, as everywhere. As for a struct, the value holds nothing and costs nothing at
   run time.
8. **It picks an overload.** A library function declares one overload for each type it can give,
   and the call takes the one whose `type[...]` matches the name:

   ```python
   def zeros_like(count: int, dtype: type[u8]) -> Array[u8, 1]: ...
   def zeros_like(count: int, dtype: type[u16]) -> Array[u16, 1]: ...
   ```

   A type with no overload is the ordinary error for a call no overload takes, which lists them.
9. **The rest of point 4 stands.** Only standard-library functions declare a `type[...]`
   parameter; any program may pass a type to one. `bool` and `str` are not number types, and
   no library function takes one: passing either is the error for a type with no overload. A
   type held in a variable, `kind = u16`, is still an error.

A function generic over the number type, `def f[T: Number](dtype: type[T]) -> Array[T, 1]`, is
not part of this amendment: no library function needs one yet.

**Considered:** a name in text, `to_array("u16")`. A misspelled one could be caught only by
listing every spelling, and it says in a string what Baryon already has a name for. One method
for each type, `to_array_u16()`, matches no Python library.
