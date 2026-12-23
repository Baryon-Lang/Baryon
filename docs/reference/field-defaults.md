# Field defaults

A field of a [struct](structs.md) may have a default value, written after its type as a Python
dataclass writes it ([decision 0097](../decisions/0097-struct-field-defaults.md)). Building the
struct may then leave the field out, by position or by keyword, and the field takes its default:

```python
SCALE: Final = 2.5


class Options(Struct):
    """What a photometry tool measures."""

    image: str
    """The FITS file to measure."""
    radius: f64 = 3.0
    """The aperture's radius, in pixels."""
    scale: f64 = SCALE
    tags: list[str] = []


first = Options("m31.fits")
second = Options("m42.fits", tags=["bright"])
first.tags.append("faint")
print(first)    # Options(image='m31.fits', radius=3.0, scale=2.5, tags=['faint'])
print(second)   # Options(image='m42.fits', radius=3.0, scale=2.5, tags=['bright'])
```

The rules are those of a [parameter's default](function-types.md#default-parameter-values):

- The default has the field's type and is checked as an argument is: `radius: f64 = "wide"` is
  an error at the default.
- Once a field has a default, every later field needs one too, so building the struct with
  fewer arguments leaves out the last ones. A field without one after a field with one is an
  error that names both:

  ```text
  error: field `y` has no default, but follows `x`, which has one
  ```

- A default may use literals, `Final` constants, arithmetic and calls, but not another field,
  which does not exist yet when the default is computed:
  `w: int = z + 1` beside a field `z` is an error.
- A default is computed each time a struct is built without that field, after the arguments
  that were passed, in the order the fields are declared. Each struct gets a value of its own:
  above, `first` and `second` hold different lists, where a Python class attribute would be
  one list shared by all.
- Building a struct raises nothing, so a default that can raise, such as `int(text)`, is an
  error; compute the value where the struct is built and pass it.
- A struct that defines [`__init__`](structs.md#__init__) cannot give its fields defaults yet;
  give the default to `__init__`'s parameter instead.
- Error types, `Copy` structs and generic structs take defaults too. A field of a generic struct
  whose type is a type parameter may default to a number, `step: T = T(1)`, which becomes that
  number at the type each struct is built with, and one of type `T | None` to `None`.
  [What works and what is coming](status.md#syntax) lists the defaults of generic structs that do
  not build yet.

A struct of options with defaults can name the trait `Fields`, and `argparse.parse_args` then
fills it from a tool's command line ([Command-line tools](command-line-tools.md)).
