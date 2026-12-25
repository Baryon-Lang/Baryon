# 0110. What `json.loads` gives

Status: Accepted (the chief designer, 2026-12-24)
Date: 2026-12-24
Roadmap: 3.29.4

## Context

JSON is how programs read settings, web services answer and AstroPy's libraries keep small tables.
In Python `json.loads(text)` gives a `dict`, a `list`, a `str`, a number, a `bool` or `None`,
whichever the text holds. In Baryon the type of every value is known when the program is compiled,
and what a text holds is not. A decision is needed on what a program gets, and it is hard to change
once a release documents it ([decision 0105](0105-what-1-0-0-promises.md)).

These are the lines programs write, and each should run in both languages:

```python
import json

data = json.loads(text)
name = str(data["name"])
magnitude = float(data["bands"][0]["mag"])
for star in data["stars"]:
    if "period" in star:
        print(star["period"])
print(json.dumps(data, indent=2))
```

## What the chief designer decided

On 2026-12-24 the chief designer chose **both** ways to read JSON:

- **A value like Python's.** `json.loads(text)` gives one value that holds whatever the text holds,
  and `data["bands"][0]["mag"]` reads from it.
- **Reading into a program's own structs.** A program that knows what the text holds declares it, and
  gets fields with types, checked once when the text is read.

## The details

The answer did not settle what follows. The points were built first to try them, and that changed
points 1, 3 and 7. The chief designer then accepted them as built, on the evening of the same day:
what follows is what was built, and "What building it changed" below says what each change costs a
user.

1. **`json.loads(text)` and `json.load(file)` give a `json.Value`**, one class that holds any JSON
   value. `v["key"]` and `v[0]` read a part without copying it, `len(v)`, `"key" in v` and `for x in
   v` work as on the `dict` or `list` it holds, with `keys`, and `get`, `values` and `items`, which
   give copies, and `print(v)` writes what Python writes. `v == x` compares with a text, a number, a
   `bool` or another `Value` as Python does, and never raises. `len` of a number or `null` is 0,
   where Python raises. A loop over an object raises and shows `v.keys()`.
2. **A program says what it expects with Python's own names:** `float(v)`, `int(v)`, `str(v)` and
   `bool(v)`. Each is a small addition to the language, for any class: Python's rule that `float(x)`
   calls `x.__float__()`, and the same with `__int__` and `__bool__`. The method may raise. A `Value`
   is never turned into a number or a text without one of them, so `v["mag"] + 1` is a compile error
   that shows `int(v["mag"])`. `if v:` stays an error, as for every class; `if bool(v):` is allowed.
3. **A wrong expectation in the data raises, never panics:** a missing key, an index past the end
   and `float(v)` of a list raise `ValueError` that says what was there instead. One error type
   keeps a function's `Raises` short, where Python has `KeyError`, `IndexError` and `TypeError`.
   Text that is not JSON raises `ValueError` with the message of Python's `JSONDecodeError`, line
   and column included.
4. **`v.is_null()`** asks for JSON's `null`, and `v.kind` is the name of Python's type for what it
   holds, such as `"dict"`. `v is None` is a compile error that shows `is_null`, since a `Value` is
   never `None` itself.
5. **`json.dumps(x)` and `json.dump(x, file)`** write a `Value`, and any value built of numbers,
   `str`, `bool`, `None`, lists, tuples and `dict`s whose keys are `str` or whole numbers, with
   `indent`, `sort_keys`, `separators` and `ensure_ascii`, byte for byte as Python does. A `dict`, a
   list or a tuple written in the call may mix types, `json.dumps({"name": name, "mag": 1.5})`, as a
   row of `csv.writer` may.
6. **Numbers.** A number without a fraction or exponent is an `int`, any other a `float`. One too
   large for 64 bits raises `ValueError`, where Python has integers of any size. `NaN` and
   `Infinity` are read and written as Python does.
7. **A program asks for a struct by naming it:** `json.loads(text, Star)`, as
   `argparse.parse_args(Options)` does ([decision 0096](0096-fields-trait-and-options-structs.md)),
   `json.loads(text, list[Star])` for a list and `json.loads(text, dict[str, Star])` for an object of
   them. The struct opts in where it is declared, `class Star(Struct, json.Record)`. The other form,
   `star: Star = json.loads(text)`, would take the type from the annotation: the same call would
   then give a `Value` or a `Star` by what stands to its left, and it reads in Python as if `loads`
   made a `Star`, which it does not.
8. **What a struct may hold:** `float` and `f32`, integers of up to 64 bits with a sign, `str`,
   `bool`, `T | None`, `list[T]`, `dict[str, T]`, other records, and `json.Value` for a part of
   unknown shape. A field of another type, a struct with type parameters and one with an `__init__`
   of its own are compile errors where they stand.
9. **What does not fit the struct:** a missing name takes the field's default, or raises `ValueError`
   when the field has none; a value of another type raises. Each names its place in the text's
   structure, `stars[3].mag: expected a number, found a text`, and its line and column. A name the
   struct does not have is ignored, since files gain names over time.
10. **Writing a struct.** `json.dumps(star)` writes its fields as an object in the order they are
    declared, where Python needs `dataclasses.asdict(star)` first.
11. **Limits.** Lists and objects stand at most 1,000 deep inside one another, so that a crafted
    text cannot use up the stack. Half a surrogate pair, `"\ud83d"`, raises, since a `str` is always
    valid Unicode. A `Value` cannot be changed.

### What building it changed

- **A struct says that it can be read from JSON (point 7).** The first proposal took any struct. A
  user now writes `json.Record` at each class, 13 characters, and a class of another module that
  does not name it cannot be read. In return an error about a field JSON cannot hold stands at the
  field, a program compiles the code that reads and writes only for those classes, and a field with
  a private meaning is never written by accident. `Fields` works the same way for options.
- **An error of a `Value` does not name its place (point 3).** The first proposal named
  `stars[3].mag` for `float(v)` too. A part of a value does not know where it stands, and keeping it
  would cost every one of a million values the memory for it. So `float(data["stars"][3]["mag"])`
  raises `expected a number, found null`, and a user finds the place from the line of the program.
  Reading into structs names the place, line and column.
- **A loop over an object raises (point 1).** The first proposal gave its keys as `Value`s. A loop
  over a list hands out its items in place, and an object's keys are not `Value`s it holds, so each
  would have to be made. A Python program writes `for name in data.keys():` in place of
  `for name in data:`, which Python accepts too. The error comes when the program runs, since only
  then is it known that the value is an object.

### What it adds to the language

- `float(x)`, `int(x)` and `bool(x)` of a class with `__float__`, `__int__` or `__bool__` (point 2).
- `__getitem__` may hand out an item of a field that may be `None`, taken apart by `match`, where
  [decision 0101](0101-indexing-on-user-classes.md) let it name only fields and indices. A tree
  whose nodes may have no children needs this.
- A library function may have several generic overloads when they take different classes, `type[S]`
  and `type[list[S]]`, which amends point 6 of [decision 0067](0067-library-overloading.md). It is a
  rule of the library alone.
- The compiler writes `from_json` and `to_json` for a class that names `json.Record`, so such a class
  cannot define a method or a field of those names. A class that only has a `to_json` of its own is
  no record.

## Alternatives

- **Only a value like Python's.** The shortest to build, but a file of 200,000 records then takes
  seven times the memory of structs, and a misspelled name shows only when the program runs.
- **Only reading into declared types**, as Rust's `serde` does. It is the fastest and finds every
  mistake at once, but the most common Python line, `data["name"]`, would not exist, and a program
  that needs one field would describe the whole file.
- **A union of `None | bool | int | f64 | str | list | dict`**, taken apart with `match`. It is the
  most exact, but a [union](../reference/structs.md#unions-of-structs) holds only structs today, and
  `data["bands"][0]["mag"]` would take three `match` statements.
- **Turning a `Value` into a number wherever one is expected.** It is the shortest to write, and
  hides where a program can fail.

## Consequences

- Python programs run unchanged where they convert what they read. Where they do not, the error
  shows the conversion, which Python accepts too.
- There are two ways to read JSON, so the documentation says when each fits: a value for a few
  settings or a text of unknown shape, structs for many records of one shape.
- A `Value` costs more than a struct. 200,000 records of a name and six numbers, 39 MB of text, take
  0.23 s and 113 MB as `Value`s and about 0.2 s and 20 MB as structs; Python's `json.loads` takes
  0.56 s and 83 MB. A large array of numbers belongs in FITS, HDF5 or Parquet.
- Programs that do not import `json` are compiled as before.
