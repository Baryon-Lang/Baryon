# HDF5 files written by h5py

These files were written by h5py 3.16 (HDF5 2.0) with NumPy 2.5.4 on Linux x86-64. The runtime's
tests read them, so the tests show that Baryon reads the files h5py writes (decision 0052)
without Python running in the tests. The two files hold the same objects:

- `earliest.h5` in h5py's default layout: a version 0 superblock, version 1 object headers,
  groups as symbol tables, and every chunked dataset indexed by a version 1 B-tree.
- `latest.h5` with `libver="latest"`: a version 3 superblock, version 2 object headers, links
  and attributes past eight kept densely in fractal heaps, and each chunk index the newer
  format has: a single chunk (`single`), a fixed array (`plain`, `deflated`, `shuffled`), an
  extensible array (`grow`, and `long`, whose 400 chunks reach its super blocks) and a version
  2 B-tree (`grow2`).

The objects:

- the root's attributes `title` (text), `version` (an `int32`) and `weights` (two `float64`s);
- `run1/temp`, `f4` of shape (2, 3, 4), the values 270.5 to 293.5, with `units = "K"`;
- `count`, `i4`, the values 7, -8 and 9; `big`, big-endian `i2`, the values 1, -2 and 300;
- `scalar`, one `f8`, 2.5; `compact`, four `i2` stored in the object header, 1 to 4;
- `plain`, `deflated`, `shuffled` and `single`: the same 6 by 5 `f8` grid, `0.5 * i`, chunked
  4 by 2 (6 by 5 for `single`), with no filter, with shuffle, deflate and Fletcher-32, with
  shuffle and Fletcher-32, and with deflate;
- `grow`, `i8` 0 to 9 in chunks of 3, deflated, along a dimension without limit; `long`, `i2`
  0 to 399 in chunks of 1, the same; `grow2`, `u1` 0 to 11 of shape (3, 4) in chunks of 2 by 2,
  both dimensions without limit;
- `many`, one `f4`, 1.5, with the ten attributes `a0` to `a9`, `int16`s from -5 in steps of 3.

To record them again, run this in this directory:

```text
import h5py
import numpy as np

def fill(f):
    f.attrs["title"] = "test run"
    f.attrs["version"] = np.int32(3)
    f.attrs["weights"] = np.array([0.5, 1.25])
    run = f.create_group("run1")
    temp = run.create_dataset("temp", data=np.arange(24, dtype="f4").reshape(2, 3, 4) + 270.5)
    temp.attrs["units"] = "K"
    f.create_dataset("count", data=np.array([7, -8, 9], dtype="i4"))
    f.create_dataset("big", data=np.array([1, -2, 300], dtype=">i2"))
    f.create_dataset("scalar", data=np.float64(2.5))
    dcpl = h5py.h5p.create(h5py.h5p.DATASET_CREATE)
    dcpl.set_layout(h5py.h5d.COMPACT)
    space = h5py.h5s.create_simple((4,))
    h5py.h5d.create(f.id, b"compact", h5py.h5t.NATIVE_INT16, space, dcpl=dcpl).write(
        h5py.h5s.ALL, h5py.h5s.ALL, np.array([1, 2, 3, 4], dtype="i2"))
    grid = np.arange(30, dtype="f8").reshape(6, 5) * 0.5
    f.create_dataset("plain", data=grid, chunks=(4, 2))
    f.create_dataset("deflated", data=grid, chunks=(4, 2), compression="gzip",
                     compression_opts=6, shuffle=True, fletcher32=True)
    f.create_dataset("single", data=grid, chunks=(6, 5), compression="gzip")
    grow = f.create_dataset("grow", data=np.arange(10, dtype="i8"), chunks=(3,),
                            maxshape=(None,), compression="gzip")
    f.create_dataset("shuffled", data=grid, chunks=(4, 2), shuffle=True, fletcher32=True)
    f.create_dataset("long", data=np.arange(400, dtype="i2"), chunks=(1,), maxshape=(None,))
    many = f.create_dataset("many", data=np.float32(1.5))
    for index in range(10):
        many.attrs[f"a{index}"] = np.int16(index * 3 - 5)
    f.create_dataset("grow2", data=np.arange(12, dtype="u1").reshape(3, 4), chunks=(2, 2),
                     maxshape=(None, None))

for libver, name in [("earliest", "earliest.h5"), ("latest", "latest.h5")]:
    with h5py.File(name, "w", libver=libver) as f:
        fill(f)
```

## Unsigned attributes

`unsigned.h5` holds two `uint64` attributes of the root group: `small`, 7, and `big`,
2 ** 63 + 123, which h5py reads as a Python `int` and an `int` (a 64-bit signed integer) cannot
hold. It was written in this directory with:

```python
import h5py
import numpy as np

with h5py.File("unsigned.h5", "w") as f:
    f.attrs["small"] = np.uint64(7)
    f.attrs["big"] = np.uint64(2**63 + 123)
```

## Links

`links.h5` holds the dataset `a`, `[1, 2]`, reached by every kind of link: the hard link
`g/a2`, the hard link `g/back` to the root (a cycle), the soft link `s` to the group `g`, the
soft links `g/sa` to `../a` and `nowhere` to `/nope`, which HDF5 cannot follow, and the
external link `outside`. It was written in this directory with:

```python
import h5py

with h5py.File("links.h5", "w") as f:
    f["a"] = [1, 2]
    g = f.create_group("g")
    g["a2"] = f["a"]
    g["back"] = f["/"]
    g["sa"] = h5py.SoftLink("../a")
    f["s"] = h5py.SoftLink("/g")
    f["nowhere"] = h5py.SoftLink("/nope")
    f["outside"] = h5py.ExternalLink("other.h5", "/x")
```

`shared.h5` holds 22 groups, each linked twice from the next, so the last leads to the first,
and its dataset `d`, by 2 ** 21 paths, written with h5py 3.16 (HDF5 2.0):

```python
import h5py

with h5py.File("shared.h5", "w", libver="latest") as f:
    below = f.create_group("g0")
    below["d"] = [1, 2]
    below.attrs["x"] = 1
    for level in range(1, 22):
        above = f.create_group(f"g{level}")
        above["a"] = below
        above["b"] = below
        below = above
```

`chains.h5` holds soft links that lead to other soft links, written with h5py 3.16 (HDF5 2.0)
and NumPy 2.5.5:

```python
import h5py

with h5py.File("chains.h5", "w") as f:
    g = f.create_group("g")
    g["x"] = [1.5, 2.5]
    h = g.create_group("h")
    h["y"] = [7, 8, 9]
    f["soft"] = h5py.SoftLink("/g/x")
    f["chain1"] = h5py.SoftLink("/chain2")
    f["chain2"] = h5py.SoftLink("/soft")
    f["softg"] = h5py.SoftLink("/g/h")
    f["deep"] = h5py.SoftLink("/softg/y")
    f["dotted"] = h5py.SoftLink("/g/./h//y")
    f["c1"] = h5py.SoftLink("/c2")
    f["c2"] = h5py.SoftLink("/c1")
```

h5py opens `chain1`, `deep` and `dotted`, and raises `RuntimeError` ("too many links") for `c1`.

## Writing

`writes.txt` holds the scenarios of the HDF5 writer's tests (`files::hdf5::writing` in the
runtime). Each is a log of changes, in the lines that module documents, after a line
`== name size digest`: the size and the 64-bit FNV-1a digest of the file h5py writes with the
same calls. A dataset's values are 0, 1, 2 and so on in its element type. A gzip dataset's
line ends with the sizes of the chunks h5py deflated, and the line `V` after it holds those
chunks in hexadecimal: the tests hand h5py's own compressed bytes to the writer, so the whole
file, layout and all, must match byte for byte even though the writer's own zlib compresses
differently. The digests stand in for the files, the largest of which is 17 MB: chunked
scenarios that fill the chunk cache.

To record the sizes and digests again, after adding a scenario with `== name 0 0`, run this in
this directory as `python record.py writes.txt`:

```python
import itertools
import os
import sys
import tempfile

import h5py
import numpy as np


def fnv(data):
    digest = 0xCBF29CE484222325
    for byte in data:
        digest = ((digest ^ byte) * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
    return digest


def lengths(text):
    return tuple(int(length) for length in text.split(",") if length)


def run(lines, path):
    with h5py.File(path, "w") as f:
        for line in lines:
            fields = line.split("\t", 4)
            if fields[0] == "G":
                f.create_group(fields[1])
            elif fields[0] == "D":
                shape = lengths(fields[3])
                values = np.arange(int(np.prod(shape))).astype(fields[2]).reshape(shape)
                if len(fields) == 4:
                    f.create_dataset(fields[1], data=values)
                else:
                    chunks, filters = fields[4].split("\t")[:2]
                    names = filters.split(",")
                    levels = [int(name[5:]) for name in names if name.startswith("gzip=")]
                    f.create_dataset(
                        fields[1],
                        data=values,
                        chunks=lengths(chunks) or True,
                        shuffle="shuffle" in names,
                        fletcher32="fletcher32" in names,
                        compression="gzip" if levels else None,
                        compression_opts=levels[0] if levels else None,
                    )
            elif fields[0] == "A":
                target = f[fields[1]] if fields[1] else f
                if fields[3] == "str":
                    target.attrs[fields[2]] = fields[4]
                else:
                    shape, digits = fields[4].split("\t")
                    values = np.frombuffer(bytes.fromhex(digits), dtype=fields[3])
                    target.attrs[fields[2]] = values.reshape(lengths(shape))[()]


def deflated(line, path):
    """A gzip dataset's line with the sizes of h5py's deflated chunks, and those chunks."""
    fields = line.split("\t")
    with h5py.File(path, "r") as f:
        dataset = f[fields[1]]
        counts = [-(-n // c) for n, c in zip(dataset.shape, dataset.chunks)]
        chunks = []
        for position in itertools.product(*map(range, counts)):
            offset = tuple(at * c for at, c in zip(position, dataset.chunks))
            chunk = dataset.id.read_direct_chunk(offset)[1]
            chunks.append(chunk[:-4] if dataset.fletcher32 else chunk)
    sizes = ",".join(str(len(chunk)) for chunk in chunks)
    return ["\t".join(fields[:6] + [sizes]), "V\t" + b"".join(chunks).hex()]


lines = [line for line in open(sys.argv[1]).read().split("\n") if not line.startswith("V\t")]
path = os.path.join(tempfile.gettempdir(), "record.h5")
out = []
heads = [index for index, line in enumerate(lines) if line.startswith("== ")]
out.extend(lines[: heads[0]] if heads else lines)
for start, end in zip(heads, heads[1:] + [len(lines)]):
    body = lines[start + 1 : end]
    run([line for line in body if line and not line.startswith("#")], path)
    data = open(path, "rb").read()
    out.append(f"== {lines[start].split()[1]} {len(data)} {fnv(data):016x}")
    for line in body:
        if line.startswith("D\t") and "gzip=" in line:
            out.extend(deflated(line, path))
        else:
            out.append(line)
open(sys.argv[1], "w").write("\n".join(out))
```

`soft.h5` holds soft links that a lookup follows inside other soft links: `a` and `z`, which
sort before and after the group `g` they lead to, the soft links `s`, `t` and `dang` inside
`g`, the soft links `g/in` and `g/k/out` that a path may pass through many times, `g/k/up` to
the root, and chains of 16 and 17 soft links to `g/x`, one within HDF5's limit and one past
it. It was written with h5py 3.16 (HDF5 2.0) and NumPy 2.5.5:

```python
import h5py

with h5py.File("soft.h5", "w") as f:
    g = f.create_group("g")
    g.attrs["units"] = "m"
    g["x"] = [1.5, 2.5]
    g["x"].attrs["scale"] = 2
    h = f.create_group("h")
    h["d"] = [1, 2, 3, 4]
    f["a"] = h5py.SoftLink("/g")
    g["s"] = h5py.SoftLink("/h/d")
    g["t"] = h5py.SoftLink("x")
    g["dang"] = h5py.SoftLink("/nope")
    f["z"] = h5py.SoftLink("/g")
    k = g.create_group("k")
    g["in"] = h5py.SoftLink("/g/k")
    k["out"] = h5py.SoftLink("/g")
    k["up"] = h5py.SoftLink("/")
    for count in (16, 17):
        for index in range(count):
            following = f"/c{count}_{index + 1}" if index + 1 < count else "/g/x"
            f[f"c{count}_{index}"] = h5py.SoftLink(following)
```

`paged.h5` holds datasets of more than 1,024 chunks written with `libver="latest"`, whose chunk
index is a paged fixed array: `full`, every chunk written; `gaps`, only its first three and
last two values written, so the middle page of its index was never written; and `packed`,
deflated. It was written with h5py 3.16 (HDF5 2.0) and NumPy 2.5.5:

```python
import h5py
import numpy as np

with h5py.File("paged.h5", "w", libver="latest") as f:
    f.create_dataset("full", data=np.arange(1100, dtype="<u2"), chunks=(1,))
    gaps = f.create_dataset("gaps", shape=(2100,), dtype="<i2", chunks=(1,), fillvalue=-1)
    gaps[0:3] = [5, 6, 7]
    gaps[2098:2100] = [8, 9]
    data = np.arange(2200, dtype="<i4") % 7
    f.create_dataset("packed", data=data, chunks=(2,), compression="gzip")
```

## Sizes of addresses and lengths

`sizes_8_4.h5` stores addresses in 8 bytes and lengths in 4, and `sizes_2_8.h5` addresses in 2 and
lengths in 8, where h5py writes 8 and 8 unless told otherwise. Each holds a dataset with a text
attribute, a group and a soft link. They were written with h5py 3.16 (HDF5 2.0) and NumPy 2.5.5:

```python
import h5py
import numpy as np

for offsets, lengths in [(8, 4), (2, 8)]:
    create = h5py.h5p.create(h5py.h5p.FILE_CREATE)
    create.set_sizes(offsets, lengths)
    name = f"sizes_{offsets}_{lengths}.h5".encode()
    with h5py.File(h5py.h5f.create(name, h5py.h5f.ACC_TRUNC, fcpl=create)) as f:
        f["data"] = [0.0, 1.0, 2.0, 3.0]
        f["data"].attrs["units"] = "km"
        f["g/packed"] = [5.0, 6.0]
        f["soft"] = h5py.SoftLink("/g/packed")
```
