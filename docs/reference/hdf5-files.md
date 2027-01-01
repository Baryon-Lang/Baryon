# HDF5 files

[What works and what is coming](status.md#data-files) says which parts of this chapter the compiler
builds into programs yet.

HDF5 is how much of physics, astronomy, materials science and machine learning stores large
arrays: simulation snapshots, instrument recordings, training data. An HDF5 file is a tree.
Its *groups* are like directories, its *datasets* are arrays of numbers, and both carry
*attributes*, small named values such as `units = "K"`. The `h5by` module reads and
[writes](#writing-an-hdf5-file) them with the names of the `h5py` package ([decision 0052](../decisions/0052-hdf5-files.md)), in Baryon and
Rust, with no C library: a program moved from Python changes `import h5py` to `import h5by`
and keeps its calls.

```python
import h5by


def main() -> Raises[None, OSError | KeyError | IndexError | ValueError]:
    with h5by.File("run.h5", "r") as f:
        temp: Array[f32, 3] = f["run1/temp"][...]
        first: Array[f32, 2] = f["run1"]["temp"][0, :, ::2]
        units: str = f["run1/temp"].attrs["units"]
        print(f.keys(), temp.mean(), units, first.shape)
```

This reads a dataset over three axes as `f32`s, every other value of its first plane, and its
units, as the same lines would in Python.

A `with` block closes the file when it ends, so `with f as g:` on a file opened before moves
`f` into the block: inside it the file is `g`, and after it `f` is gone. That holds for a netCDF
`Dataset` too.

| Code | Gives | Does |
| --- | --- | --- |
| `h5by.File(name, mode="r")` | `File` | opens the file and reads its structure; alone or in a `with` block |
| `f[path]`, `group[path]` | `Group` or `Dataset` | the object at `path`, such as `"run1/temp"`, from the group, or from the root when it starts with `/`; as in h5py, an empty part or a `.` part is left out, so `"run1//temp"`, `"run1/./temp"` and `"run1/"` name what `"run1/temp"` and `"run1"` name, and the empty path `""` names nothing |
| `dset[...]` | `Array[T, rank]` | reads every value of the dataset into a new array |
| `dset[0, :, ::2]`, `dset[0, ...]` | `Array[T, rank]` | reads the values a subscript picks, as h5py picks them; `...` stands for the axes the other items leave |
| `dset.shape`, `dset.ndim`, `dset.size` | `list[int]`, `int`, `int` | the dataset's lengths, slowest first, its number of axes and of values |
| `dset.dtype`, `obj.name` | `str` | the type as NumPy spells it, such as `"<f4"`, and the path from the root, such as `"/run1/temp"` |
| `obj.attrs[name]` | the type the context needs | an attribute of the file, a group or a dataset |
| `f.keys()`, `group.keys()`, `obj.attrs.keys()` | `list[str]` | the names of the members, or of the attributes, in name order as h5py lists them |
| `name in f`, `name in group`, `name in obj.attrs` | `bool` | whether there is an object or an attribute of that name |
| `f.close()` | `None` | closes the file, as h5py asks |

- **A lookup is a group or a dataset by how the program uses it.** In h5py, `f[path]` is
  whichever the file holds; a compiled program needs to know which before the file is read.
  A lookup indexed again by a name, `f["run1"]["temp"]`, asked for its `keys()`, or on the
  right of `in`, is a `Group`. So is one given the type, `run: h5by.Group = f["run1"]`. Any
  other lookup is a `Dataset`. A variable takes its type where it is assigned, so
  `run = f["run1"]` then `run["temp"]` is a compile error that asks for the type. A lookup
  that finds the other kind in the file raises `KeyError` saying which it is.
- **A dataset's element type and rank come from the context**, as a NetCDF variable's do:
  `temp: Array[f32, 3] = f["run1/temp"][...]`. With no context the result is an
  `Array[f64, 2]`. Whole numbers of 1, 2, 4 and 8 bytes and floats of 4 and 8 are read, in
  either byte order; other types, floats of 2 bytes among them, raise `OSError`. A float array
  reads any of them, an integer array those it can hold. Another rank, or values the type cannot
  hold, raise `OSError` with the kind `INVALID_DATA`.
- **A damaged file raises `OSError`** with the kind `INVALID_DATA`: a shape that needs more bytes
  than the file holds, a chunk where the dataset has none, a structure whose checksum is wrong or
  that is of another kind than its place asks for. So
  does a subscript that picks more values than memory holds, whether the file is damaged or that
  large. Bytes altered inside the values themselves are read as they are, unless the dataset has
  the fletcher32 filter.
- **An attribute's type comes from where it goes**: `units: str = dset.attrs["units"]`,
  `version: int = f.attrs["version"]`. A `float` reads an integer attribute too, and an
  `Array[f64, 1]` an attribute of several numbers. Where nothing gives a type, the checker asks
  for one. An unsigned 64-bit attribute larger than an `int` holds, which h5py gives as a
  Python `int`, raises `KeyError` where an `int` goes; a `float` reads it.
- **Errors are h5py's**: a missing object raises `KeyError` with h5py's message,
  `"Unable to synchronously open object (object 'nope' doesn't exist)"`, or
  `component not found` when a group on the way is missing; a missing attribute raises
  `KeyError` too. An index out of bounds raises `IndexError`, `Index (5) out of range for
  (0-1)`, and a step that is not positive `ValueError`, `Step must be >= 1 (got -1)`, since
  h5py takes no negative steps. So a subscripted read can fail with
  `OSError | IndexError | ValueError`; `dset[...]` only with `OSError`.
- **A small file cannot fill the memory.** A deflated chunk is inflated no further than the size
  its shape gives, and one that holds more raises `OSError`.
- **Every layout and filter h5py writes is read.** Contiguous, compact and chunked datasets,
  every chunk index of HDF5 1.8 to 2.0, and the deflate, shuffle and fletcher32 filters, in
  both the default layout and `libver="latest"`. A chunk passed through deflate is inflated by
  the native [`zlib`](compression.md), so Baryon has one deflate decoder.
- **Cost.** Opening reads the file's structure: its groups, datasets and attributes, not their
  values. A read makes one pass over the stored values it picks: a subscript of a chunked
  dataset reads only the chunks it touches, so one time step of a large file costs one step's
  chunks, and a contiguous dataset is read one run along the last axis at a time.

## Writing an HDF5 file

`h5by.File(name, "w")` makes a new file, replacing any there, and the program changes it with
h5py's calls. Every write goes through the `File`:

```python
import h5by


def main() -> Raises[None, OSError | ValueError | KeyError]:
    temp = Array.zeros((100, 64))
    with h5by.File("run.h5", "w") as f:
        f.attrs["title"] = "test run"
        f.create_group("run1")
        f["run1"].create_dataset("temp", data=temp, chunks=(10, 64), compression="gzip")
        f["run1/temp"].attrs["units"] = "K"
        f.create_dataset("steps/count", data=Array.fill((3,), 7))
        print(f.keys(), f["run1"].keys())
```

| Code | Does |
| --- | --- |
| `h5by.File(name, "w")` | makes a new, empty file, replacing any there; alone or in a `with` block |
| `f.create_group(path)`, `f[group].create_group(name)` | makes a group, and any groups on the way to it |
| `f.create_dataset(path, data=values)`, `f[group].create_dataset(name, data=values)` | makes a dataset of the array `values`, of any integer or float type and rank, and any groups on the way |
| `chunks=(10, 64)`, `chunks=True` | stores the dataset in chunks of those lengths, or of h5py's guess |
| `shuffle=True`, `fletcher32=True` | adds the shuffle filter or the fletcher32 checksum, in chunks of h5py's guess when none are given |
| `compression="gzip"`, `compression_opts=6`, `compression=6` | deflates each chunk at that level, h5py's 4 when none is given, in chunks of h5py's guess when none are given |
| `f.attrs[name] = value`, `f[path].attrs[name] = value` | sets an attribute of the file or of an object: a `str`, an `int` (stored as `<i8`, as h5py stores a Python `int`), a `float` (`<f8`) or an array of numbers; setting it again replaces it |
| `f.close()` | lets the file go; a later write raises `ValueError` |

- **The file matches h5py's byte for byte.** The same calls give the file h5py 3.16 writes with
  its defaults, the "earliest" layout every HDF5 library since 1.8 reads, so a program moved
  from Python writes the same bytes ([decision 0052](../decisions/0052-hdf5-files.md)). A gzip
  dataset keeps h5py's layout and reads in h5py, but its chunks are deflated by Baryon's own
  [`zlib`](compression.md), whose bytes differ from the C library's, so a file with one is a
  few bytes larger or smaller than h5py's (the chief designer, 2026-11-14).
- **The file is complete after every change.** It is kept open in memory, and each change
  writes only what it touched: the new object, the group that gains it, and the file's first
  block. A program that ends without closing the file loses nothing.
- **A dataset is made by `create_dataset`, not by assignment.** `f["temp"] = values`, which h5py
  takes, is a compile error that shows the call, and so is changing a dataset that is made,
  `f["temp"][...] = values`, which is not built yet. An attribute is set by a plain `=`: write
  `f.attrs["n"] = n + 1`, not `f.attrs["n"] += 1`.
- **The file reads as it is written.** `f.keys()`, `f[path]`, `name in f` and `attrs` see every
  change at once.
- **Any name or text is kept whole.** A group, dataset or attribute name, or a `str`
  attribute, may hold a tab, a comma or a `%`, as `f.attrs["a\tb"] = "x,y"`; it is written to
  the file as it is and reads back the same.
- **A path is read as HDF5 reads it.** An empty part and a `.` part name the group they are
  in, so `create_dataset("./temp")` and `create_group("run/./x")` make `temp` and `run/x`, which
  h5py and every HDF5 reader reach. A path whose last part is `.` names a group that is there
  already and raises `ValueError`, as h5py does; so does a dataset whose group the same call
  makes, followed by `.`, as `a/./b` in a file without `a`, where h5py leaves the group `a`
  behind and Baryon makes nothing.
- **Errors are h5py's** where it has them: a name already taken raises `ValueError`, `Unable
  to synchronously create group (name already exists)`, or `create dataset` for a dataset; so
  does a group or a dataset made in a file opened to read, `(no write intent on file)`. A write
  through `f[path]` raises `KeyError` when there is no such object, as `f[path]` does. Two
  messages are Baryon's: a change after `close()` raises `ValueError` with `(no write intent on
  file)`, where h5py's says `(invalid identifier type to function)` and an attribute's is a
  `KeyError`, and an attribute set in a file opened to read raises `ValueError`, where h5py
  raises `OSError`.
- **An attribute must fit in its object's header.** A header stores each message's size in 2
  bytes, so an attribute whose name, type, shape and values take more than 65,528 bytes, such
  as 8,184 or more `f64` values, raises `ValueError`, `Unable to synchronously create attribute
  (object header message is too large)`, and the file is as it was. h5py raises the same
  message as `OSError`, and up to 7 bytes past that size writes a file that HDF5 no longer
  opens (`message not aligned`); Baryon refuses those too. Store large values as a dataset.
- **Cost.** Each change costs work in proportion to what it touches, not to the file's size:
  in a release build, 10,000 datasets made in one group take about 1.8 s, and in groups of 100,
  each with an attribute, about 2 s. The open file keeps its metadata in memory, a few hundred
  bytes per object. A gzip dataset costs its deflate, which holds its compressed chunks in
  memory until the change is made: 10 million `f64` values take about 0.77 s at level 4, where
  h5py takes 0.35 s.

## Differences from h5py

- **Writes go through the `File`.** `f["run1"].create_dataset("temp", data=temp)` and
  `f["run1/temp"].attrs["units"] = "K"` write; a `Group` or a `Dataset` kept in a variable is
  a copy of what was read, and a write through one is a compile error that shows the `f[...]`
  form. `create_group` and `create_dataset` give nothing, where h5py gives the new object.
  The `File` is one a variable holds, as `f` or the name a `with` block gives it:
  `h5by.File("out.h5", "w").create_group("g")` is a compile error.
- **`create_dataset` takes `data=`**, `chunks=` as `True` or lengths written out, and
  `compression=` as `"gzip"` or a level, with `compression_opts=` a level, each a literal.
  h5py also makes an empty dataset from `shape=` and `dtype=`, and takes the LZF and szip
  compressors.
- **Types come from the program**: a lookup is a `Group` or a `Dataset` by its use, a dataset
  is read as the array type it goes into, and an attribute as the type it goes into, where
  h5py decides each from the file when it runs.
- **`dset.shape` is a `list[int]`**, where h5py gives a tuple of the same lengths, and
  `keys()` gives a `list[str]`, where h5py gives a view of the same names.
- **A subscript is integers, slices and at most one `...`.** `dset[...]` reads the whole
  dataset, and a `...` beside other items stands for the axes they leave, so `dset[0, ...]`,
  `dset[..., -1]` and `dset[1, ..., 0]` pick what h5py picks. h5py also takes lists of
  indices, boolean masks and fields of compound types; those are compile errors so far.
- **Links are followed as h5py follows them, except external links.** An object
  linked under two names, by hard or soft links, opens by either. A soft link is
  followed when a path through it is looked up, as HDF5 follows it: it may lead to another
  soft link, or through one, as `f["deep"] = h5py.SoftLink("/softg/y")` does where `softg` is
  a soft link to a group, and a path may pass through the same soft link many times. One
  lookup follows up to 16 soft links, as HDF5 does. A soft link to nothing, one in a cycle of
  soft links, or an external link, is in `keys()` and `in` but raises h5py's `KeyError` when
  looked up, where h5py raises `RuntimeError` for more than 16 links; `in` of a path through
  such a cycle is `False`, where h5py raises the same `RuntimeError`. A hard link back to a
  group above it, such as `g["back"] = f["/"]`, is followed too: `f["g/back/a"]` is `a`. A
  group is read once however many hard links lead to it. External links are not opened. A
  file Baryon writes has no links of these kinds.
- **Groups nest up to 512 deep.** A file that nests them deeper raises `OSError`, where HDF5 sets
  no limit.

## Coming

The mode `"a"`, which decision 0052 does not offer yet, comes later. The files external links name
come later too, as [the differences from h5py](#differences-from-h5py) say. Datasets of strings,
compound types, enums, references and variable-length data, external and virtual datasets, the
szip, LZF and Blosc filters, an extensible array's paged blocks (past about 100,000 chunks along
the growing axis), scalar datasets read as `dset[()]` come later. NetCDF-4 files open with
`netCDF4.Dataset`, as [NetCDF files](data-files.md#netcdf-files) shows. Each is an error that names
it, never silently ignored.
