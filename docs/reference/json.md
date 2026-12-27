# JSON

[What works and what is coming](status.md#data-files) says which parts of this chapter the compiler
builds into programs yet.

JSON is text that holds numbers, texts, lists and objects, which are values with names. Web
services answer in it, and programs keep their settings in it. The `json` module has Python's names
and gives Python 3.14's answers and messages, written in Baryon itself
([decision 0110](../decisions/0110-what-json-loads-gives.md)).

There are two ways to read it:

| Read | When | What a program gets |
| --- | --- | --- |
| [`json.loads(text)`](#reading-a-value) | A few settings, or a text whose shape is not known | A `json.Value`, which holds whatever the text holds: `data["bands"][0]["mag"]` |
| [`json.loads(text, Star)`](#reading-into-structs) | Many records of one shape | The program's own struct, whose fields have types, checked once when the text is read |

`json.load(file)` and `json.load(file, Star)` read the rest of an open file the same way, and
[`json.dumps(x)` and `json.dump(x, file)`](#writing) write.

## Reading a value

```python
import json


def main() -> Raises[None, ValueError]:
    text = '{"name": "Vega", "bands": [{"band": "V", "mag": 0.03}, {"band": "B", "mag": 0.03}]}'
    data = json.loads(text)
    print(data["name"], len(data["bands"]))              # Vega 2
    magnitude = float(data["bands"][0]["mag"])
    print(magnitude + 1.0)                               # 1.03
    for band in data["bands"]:
        print(str(band["band"]), float(band["mag"]))     # V 0.03, then B 0.03
    if "period" not in data:
        print("no period")                               # no period
```

A `json.Value` holds one of JSON's values, and only the running program knows which. So the program
says what it expects, with the names Python has for it: `float(v)`, `int(v)`, `str(v)` and
`bool(v)`. Without one, `data["mag"] + 1` is a compile error that shows what to write.

| Written | What it gives |
| --- | --- |
| `v["name"]`, `v[0]`, `v[-1]` | A part of an object or a list, read in place without a copy |
| `float(v)`, `int(v)`, `str(v)`, `bool(v)` | The value as that type. `float` and `int` take a number, a `bool` or a text that writes a number, as in Python |
| `v == x` | Whether it holds the text, the number, the `bool` or the other `Value` `x`. This never raises |
| `len(v)` | How many values a list or an object holds, or how many characters a text has |
| `"name" in v` | Whether an object has the name, a list holds the text, or a text has it inside |
| `for x in v` | The values of a list, each read in place |
| `v.keys()`, `v.values()`, `v.items()` | The names of an object as a `list[str]`, copies of its values, and both together |
| `v.get("name")`, `v.get("name", default)` | A copy of the value, or `None`, or the default, when the object has no such name |
| `v.is_null()` | Whether it is JSON's `null` |
| `v.kind` | The name of Python's type for it: `"dict"`, `"list"`, `"str"`, `"int"`, `"float"`, `"bool"` or `"NoneType"` |
| `print(v)`, `f"{v}"` | What Python prints for the same value |

A value that is not what the program expects raises `ValueError`, which says what was there:

```python
import json


def main() -> Raises[None, ValueError]:
    data = json.loads('{"mags": [0.03, null]}')
    try:
        print(float(data["mags"][1]))
    except ValueError as error:
        print(error)              # expected a number, found null
    try:
        print(data["magnitude"])
    except ValueError as error:
        print(error)              # no name 'magnitude' in the object, which has 'mags'
```

A text that is not JSON raises `ValueError` too, with Python's words, line and column:
`Expecting ',' delimiter: line 1 column 4 (char 3)`.

`v is None` is a compile error, since a `Value` is never `None` itself; `v.is_null()` asks for
JSON's `null`. `v.get("name")` may give `None`, so `v.get("name") is None` is allowed.

## Reading into structs

A struct that names `json.Record` can be read from JSON and written to it. The compiler writes the
code for both, a field at a time, from the types of its fields.

```python
import json


class Band(Struct, json.Record):
    name: str
    mag: float


class Star(Struct, json.Record):
    name: str
    bands: list[Band]
    period: float | None = None


def main() -> Raises[None, ValueError]:
    text = '[{"name": "Vega", "bands": [{"name": "V", "mag": 0.03}]}, {"name": "Mira", "bands": []}]'
    stars = json.loads(text, list[Star])
    print(stars[0].bands[0].mag + 1.0)            # 1.03
    print(stars[1])                               # Star(name='Mira', bands=[], period=None)
    print(json.dumps(stars[1]))                   # {"name": "Mira", "bands": [], "period": null}
```

- **What is read** is named after the text: one struct `Star`, a list of them `list[Star]`, or an
  object whose values are all of that shape, `dict[str, Star]`.
- **A field may hold** `str`, `bool`, `int` and the other integers up to 64 bits with a sign,
  `float` and `f32`, `json.Value` for a part of unknown shape, another struct that names
  `json.Record`, and `list[T]`, `dict[str, T]` or `T | None` of any of these. A field of another
  type is a compile error at the field. A struct with type parameters or an `__init__` of its own
  cannot name `json.Record` yet, and one that does cannot define `from_json` or `to_json`, the two
  methods the compiler writes.
- **Names are matched, not places.** The names of the text may come in any order. One that the
  struct does not have is passed over. One that the text does not have takes the field's default,
  and raises when the field has none.
- **`null`** is `None` for a `T | None` field, and an error for any other.
- **A whole number** fits a `float` field. A number with a fraction does not fit an `int` field,
  nor does one too large for the field's type.

What does not fit raises `ValueError`, which names the place inside the text, then its line and
column:

```text
bands[1].mag: expected a number, found a text: line 1 column 45 (char 44)
bands[0]: no 'name', which `Band` needs: line 1 column 12 (char 11)
```

## Writing

`json.dumps(x)` gives `x` as text, byte for byte as Python writes it. `x` may be a `json.Value`, a
`str`, a number, a `bool`, `None`, a struct that names `json.Record`, and a list, a tuple or a
`dict` of these. The names of a `dict` are `str` or whole numbers, which are written as text.
A set is an error, as in Python: write `sorted(names)`.

A list, a tuple or a `dict` written in the call may mix types, but a dict with a `**` part,
`{**settings, "n": 1}`, which holds [values of one type](collection-types.md#dictionaries):

```python
import json


def main() -> Raises[None, OSError]:
    name = "Vega"
    mags = [0.03, 0.58]
    print(json.dumps({"name": name, "mags": mags, "checked": True, "period": None}))
    # {"name": "Vega", "mags": [0.03, 0.58], "checked": true, "period": null}
    with open("star.json", "w") as file:
        json.dump({"name": name, "mags": mags}, file, indent=2)
```

| Keyword | What it does |
| --- | --- |
| `indent=None` | The spaces of each level, with every value on a line of its own; all on one line without it |
| `sort_keys=False` | Writes the names of each object in the order of their letters |
| `separators=None` | What stands between two values and after a name; `(",", ":")` is the shortest |
| `ensure_ascii=True` | Writes a character outside ASCII as `\u00e9`; `False` writes it as itself |

## Cost

Reading and writing take time in proportion to the text. 200,000 records of a name and six numbers,
39 MB of text, on one core of a 2.3 GHz Xeon:

| | Time | Memory held |
| --- | --- | --- |
| `json.loads(text)` | 0.23 s | 113 MB |
| `json.loads(text, list[Star])` | 0.2 s | 20 MB |
| Python's `json.loads(text)` | 0.56 s | 83 MB |

`json.dumps` of the value takes 0.63 s, and Python's 0.92 s. A `Value` takes 40 bytes, and a list or
an object the values it holds besides. An object of up to 24 names finds one by looking through
them, about 0.1 µs, and a larger one through a `dict`. A large table of numbers belongs in
[Parquet](parquet-files.md), [HDF5](hdf5-files.md) or [FITS](fits-tables.md).

## Differences from Python

| Python | Here |
| --- | --- |
| `json.loads` gives a `dict`, a `list`, a `str`, a number, a `bool` or `None` | It gives a `json.Value` that holds one of them, and `float(v)`, `int(v)`, `str(v)` or `bool(v)` takes it out |
| A missing name raises `KeyError`, an index past the end `IndexError`, and `float` of a list `TypeError` | Each raises `ValueError`, so that a function's `Raises` stays short |
| A loop over a `dict` gives its keys | A loop over an object raises and says to write `for name in v.keys()` |
| `v is None` asks for `null` | `v.is_null()` does |
| `data["mag"] = 5` changes what was read | A `Value` cannot be changed yet; read into a struct, whose fields can |
| Whole numbers of any size | One that does not fit 64 bits raises `ValueError` |
| A half of a surrogate pair, `"\ud83d"`, is read as a character no text can be written with | It raises `ValueError`, since a `str` is always valid Unicode |
| Lists and objects inside one another as deep as the stack allows | Up to 1,000 deep; more raises `ValueError` |
| `default=`, `cls=`, `object_hook=`, `parse_float=`, `allow_nan=` and `skipkeys=` | Coming; `json.Record` does what `default=` and `object_hook=` are mostly used for |
