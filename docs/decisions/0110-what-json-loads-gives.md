# 0110. What `json.loads` gives

Status: Proposed
Date: 2026-12-24
Roadmap: 3.29.4

## Context

JSON is how programs read settings, web services answer and AstroPy's libraries keep small tables.
In Python `json.loads(text)` gives a `dict`, a `list`, a `str`, a number, a `bool` or `None`,
whichever the text holds. In Baryon the type of every value is known when the program is compiled,
and what a text holds is not. A decision is needed on what a program gets, and it is hard to change
once 1.0.0 or a 1.x release documents it ([decision 0105](0105-what-1-0-0-promises.md)).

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

## Decision

1. **`json.loads(text)` and `json.load(file)` give a `json.Value`**, one class that holds any JSON
   value. `v["key"]` and `v[0]` read a part without copying it, `len(v)`, `"key" in v` and `for x in
   v` work as on the `dict` or `list` it holds, with `get`, `keys`, `values` and `items`, and
   `print(v)` writes what Python writes. A loop over an object gives its keys, each a `Value` that
   can index it again; `v.keys()` gives them as `str`s.
2. **A program says what it expects with Python's own names:** `float(v)`, `int(v)`, `str(v)` and
   `bool(v)`. Each is a small addition to the language, Python's rule for a class with `__float__`,
   `__int__` or `__bool__`. A `Value` is never turned into a number or a text without one of them,
   so `v["mag"] + 1` is a compile error that shows `float(v["mag"]) + 1`.
3. **A wrong expectation in the data raises, never panics:** a missing key, an index past the end
   and `float(v)` of a list raise `ValueError` that names the place in the text's structure,
   `stars[3].mag`. One error type keeps a function's `Raises` short, where Python has `KeyError`,
   `IndexError` and `TypeError`. Text that is not JSON raises `ValueError` with the message of
   Python's `JSONDecodeError`, line and column included.
4. **`v.is_null()`** asks for JSON's `null`, and `v.kind` is the name of what it holds. `v is None`
   is a compile error that shows it, since a `Value` is never `None` itself.
5. **`json.dumps(x)` and `json.dump(x, file)`** write a `Value`, and any value built of numbers,
   `str`, `bool`, `None`, lists, tuples and `dict`s with `str` keys, with `indent`, `sort_keys`,
   `separators` and `ensure_ascii`, byte for byte as Python does. A `dict` or a list written in the
   call may mix types, `json.dumps({"name": name, "mag": 1.5})`, as a row of `csv.writer` may.
6. **Numbers.** A number without a fraction or exponent is an `int`, any other a `float`. One too
   large for 64 bits raises `ValueError`, where Python has integers of any size. `NaN` and
   `Infinity` are read and written as Python does.

Reading into a struct, `star: Star = json.loads(text)`, is left for a later release. It can be added
beside this without changing a program.

## Alternatives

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
- A `Value` costs more than a struct. Making 200,000 records of a name and six numbers took a rough
  prototype 0.2 s and 200 MB as `Value`s, and 0.07 s and 27 MB as structs; Python's `json.loads` of
  the same records takes 0.26 s, reading included, and 83 MB. A large array of numbers belongs in
  FITS, HDF5 or Parquet.
- Programs that do not import `json` are compiled as before.
