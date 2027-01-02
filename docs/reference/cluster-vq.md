# Clusters round centres: `cluster.vq`

`cluster.vq` groups points round a number of centres that you choose: each point belongs to the
nearest centre, and each centre is the mean of its points (k-means, roadmap 3.22.23). It suits round
groups of like size, and large tables: a million points take half a second, where
[a tree](cluster-hierarchy.md) needs the distance of every two. The names, arguments and results
are those of `scipy.cluster.vq`, and a seed gives the centres of SciPy 1.18.1.

Here are 600 sources of three kinds, told apart by two colours:

```python
from cluster.vq import kmeans, vq
from random import default_rng


def main() -> Raises[None, ValueError]:
    # The colours g - r and r - i of 600 sources: blue stars, red dwarfs and quasars.
    r = default_rng(42)
    colours = r.standard_normal((600, 2)) * 0.08
    for i in range(600):
        kind = i % 3
        colours[i, 0] += 0.3 if kind == 0 else 1.4 if kind == 1 else 0.1
        colours[i, 1] += 0.1 if kind == 0 else 1.3 if kind == 1 else 0.6
    centres, distortion = kmeans(colours, 3, rng=1)
    print(centres.round(2), round(distortion, 3))
    kinds, _ = vq(colours, centres)
    print(kinds[:6])
    # Which kind are two new sources, and how far from its centre?
    codes, apart = vq(Array([[1.35, 1.2], [0.9, 0.2]]), centres)
    print(codes, apart.round(2))
```

It prints:

```text
[[0.1  0.6 ]
 [1.4  1.31]
 [0.3  0.09]] 0.098
[2 1 0 2 1 0]
[1 2] [0.12 0.61]
```

The centres come back in no order. The second new source is 0.61 from its centre where most are
0.1 from theirs: it is of none of the three kinds.

A change to import the module: `from scipy.cluster.vq import kmeans` becomes
`from cluster.vq import kmeans`. A program that has its own `cluster.byn`, or a folder `cluster`,
goes on importing that.

## What it holds

| Name | What it does |
| --- | --- |
| `kmeans(obs, k_or_guess, iter=20, thresh=1e-05, *, rng=None)` | The best of `iter` searches, each from points picked at random: the centres, and the mean distance of a point from the nearest. Given centres instead of a number, one search from them |
| `kmeans2(data, k, iter=10, thresh=1e-05, minit="random", missing="warn", *, rng=None)` | `iter` steps of one search: the centres, and the number of the centre of each point. `k` is how many, or the centres to start from |
| `vq(obs, code_book)` | The number of the nearest centre of each point, the first of equally near ones, and its distance |
| `whiten(obs)` | Each column divided by its standard deviation |

Points are the rows of a table, or the numbers of a list. Columns in different units, such as
degrees and magnitudes, count as their sizes do, so `whiten` them first. An argument that SciPy
answers with `ValueError` stops the program with SciPy's message, as elsewhere in these modules.

## One search or many

A search goes downhill, and where it ends depends on where it starts: two centres can share one
group, and a third stand between two others. `kmeans` starts 20 times and keeps the best, so use it
unless one search is long enough already. For one search, `kmeans2` with `minit="++"` starts from
points far from each other, which ends well more often than `"points"`, any points, or `"random"`,
normal numbers as wide as the data. `minit="matrix"` is for centres of your own, which `kmeans2`
takes without it too.

A centre can lose all its points. `kmeans` drops it and gives fewer; `kmeans2` leaves it where it is
and warns, or stops the program with `missing="raise"`.

## How many centres

The mean distance falls with every centre more, steeply until each group has one and slowly after
that. Here are 400 spectra of four shapes:

```python
from cluster.vq import kmeans
from random import default_rng


def main() -> Raises[None, ValueError]:
    r = default_rng(7)
    spectra = r.standard_normal((400, 50)) * 0.1
    for i in range(400):
        for channel in range(50):
            spectra[i, channel] += 1.0 if channel // 10 == i % 4 else 0.0
    for k in range(1, 7):
        _, distortion = kmeans(spectra, k, rng=1)
        print(k, round(distortion, 3))
```

It prints:

```text
1 2.826
2 2.173
3 1.512
4 0.694
5 0.691
6 0.688
```

Four is where it stops falling: what is left is the noise.

## Time and memory

`kmeans2` of 20 steps and one call of `vq`, on 4 cores, in milliseconds, SciPy 1.18.1 beside them:

| Points | Centres | Columns | `kmeans2` | The same, groups far apart | `vq` |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 10 | 2 | 2 | 0.010 (SciPy 0.22) | 0.011 (SciPy 0.22) | 0.0007 (SciPy 0.0081) |
| 100 | 3 | 2 | 0.024 (SciPy 0.24) | 0.023 (SciPy 0.24) | 0.0021 (SciPy 0.0086) |
| 1,000 | 5 | 2 | 0.28 (SciPy 0.63) | 0.16 (SciPy 0.48) | 0.017 (SciPy 0.021) |
| 1,000 | 8 | 10 | 1.1 (SciPy 1.3) | 0.35 (SciPy 1.0) | 0.045 (SciPy 0.048) |
| 10,000 | 10 | 3 | 3.0 (SciPy 9.2) | 2.4 (SciPy 4.8) | 0.20 (SciPy 0.43) |
| 100,000 | 8 | 2 | 18.7 (SciPy 75.7) | 14.2 (SciPy 41.2) | 1.5 (SciPy 3.1) |
| 100,000 | 64 | 3 | 46.1 (SciPy 298) | 29.0 (SciPy 273) | 3.6 (SciPy 14.1) |
| 20,000 | 20 | 20 | 17.4 (SciPy 48.2) | 8.1 (SciPy 36.7) | 1.0 (SciPy 1.9) |
| 20,000 | 100 | 50 | 60.5 (SciPy 140) | 18.4 (SciPy 137) | 3.0 (SciPy 6.2) |

A step measures only the points whose centre can have changed, so groups far apart take less time
than points without groups. Neither this nor the number of cores changes a digit. Beside
the points it takes about 50 bytes of memory for each of them.

## What differs from SciPy

- `vq` measures each distance. SciPy gets it from a matrix product for five columns or more, which
  leaves about 1e-8 where a point is its own centre and the distance is 0.
- `kmeans2` with `minit="random"` starts from other centres than SciPy where there are more columns
  than points, since the signs of a singular value decomposition are free.
- `check_finite=` is left out: the check costs little, and every call makes it.
- `rng` is a seed or `None`. A wrong `minit` or an empty `code_book` stops the program.
- Points are `f64`.

The steps are those of S. Lloyd, Least squares quantization in PCM (1982). `"++"` is the start of
D. Arthur and S. Vassilvitskii, k-means++: the advantages of careful seeding (2007). Points are
skipped as in G. Hamerly, Making k-means even faster (2010).
