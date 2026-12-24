# NumPy's quickstart, line by line

[NumPy quickstart](https://numpy.org/doc/stable/user/quickstart.html) is the page most people read
second, once they know what an array is. This page goes through it in its own order: on the left
what the quickstart has you type, in the middle what you type here, and on the right what differs,
when anything does. Every line in the middle column is built and run in CI, and the program that
holds them prints what NumPy 2.5.5 prints for the same lines.

Read [Coming from NumPy](numpy.md) for whole programs side by side. This page is for looking a line
up.

Four things change on almost every line, so the tables do not repeat them:

- Nothing is imported for arrays: `np.` becomes `Array.`. Functions such as `sin` and `exp` come
  from `math`.
- The code goes inside `def main():`, and `print` shows a value. A bare `a` on a line shows
  nothing.
- A name keeps one type. Where the quickstart gives `a` a matrix and later a row, use a second name.
- An array has one owner. A new array is kept as it is, `a = Array.arange(15).reshape(3, 5)`; a
  second name for part of an array that has a name is a copy, `d = a.copy()`.

The quickstart's first example, as a whole program:

File `quickstart/main.byn`:

```python
def main():
    a = Array.arange(15).reshape(3, 5)
    print(a)
    print(a.shape, a.ndim, a.size)
    b = Array([6, 7, 8])
    print(b)
```

```text
$ baryon run quickstart
[[ 0  1  2  3  4]
 [ 5  6  7  8  9]
 [10 11 12 13 14]]
(3, 5) 2 15
[6 7 8]
```

## The basics

### Making arrays

| NumPy | Baryon | What differs |
| --- | --- | --- |
| `a = np.arange(15).reshape(3, 5)` | `a = Array.arange(15).reshape(3, 5)` | |
| `a.shape`, `a.ndim`, `a.size` | `a.shape`, `a.ndim`, `a.size` | |
| `a.dtype.name`, `type(a)` | | The type is part of the array's, `Array[i64, 2]`; an error message or the editor shows it |
| `a.itemsize` | `a.size * 8` | An `i64` or an `f64` takes 8 bytes |
| `np.array([1.2, 3.5, 5.1])` | `Array([1.2, 3.5, 5.1])` | |
| `np.array(1, 2, 3, 4)`, the usual mistake | `Array([1, 2, 3, 4])` | The compiler finds it, and shows this line |
| `np.array([(1.5, 2, 3), (4, 5, 6)])` | `Array([(1.5, 2, 3), (4, 5, 6)])` | |
| `np.array([[1, 2], [3, 4]], dtype=np.complex128)` | `Array([[1, 2], [3, 4]]).astype(complex)` | |
| `np.zeros((3, 4))` | `Array.zeros((3, 4))` | |
| `np.ones((2, 3, 4), dtype=np.int16)` | `Array.ones((2, 3, 4), dtype=i16)` | |
| `np.empty((2, 3))` | `Array.zeros((2, 3))` | No array starts with leftover memory in it |
| `np.arange(10, 30, 5)`, `np.arange(0, 2, 0.3)` | `Array.arange(10, 30, 5)`, `Array.arange(0, 2, 0.3)` | |
| `np.linspace(0, 2, 9)` | `Array.linspace(0, 2, 9)` | |
| `f = np.sin(x)` | `f = sin(x)` | |

### Printing

| NumPy | Baryon | What differs |
| --- | --- | --- |
| `np.arange(24).reshape(2, 3, 4)` | `Array.arange(24).reshape(2, 3, 4)` | |
| `np.arange(10000).reshape(100, 100)` | `Array.arange(10000).reshape(100, 100)` | Long arrays are cut short with `...`, as NumPy cuts them |
| `np.set_printoptions(threshold=sys.maxsize)` | `for i in range(b.shape[0]):` | Print the rows in a loop to see them all |

### Basic operations

| NumPy | Baryon | What differs |
| --- | --- | --- |
| `c = a - b`, `b**2`, `10 * np.sin(a)`, `a < 35` | `c = a - b`, `b ** 2`, `10 * sin(a)`, `a < 35` | |
| `A * B`, `A @ B`, `A.dot(B)` | `A * B`, `A @ B` | `dot` is for two rows of numbers |
| `rg = np.random.default_rng(1)` | `rg = Philox(1)` | From `random`; the numbers are NumPy's `Philox` generator's |
| `b = rg.random((2, 3))` | `n = Array([rg.uniform() for _ in range(6)]).reshape(2, 3)` | |
| `a *= 3`, `b += a` | `m *= 3`, `n += m` | |
| `a += b`, floats into whole numbers | `m += n.astype(int)` | NumPy raises an error when the line runs; here it does not compile |
| `np.ones(3, dtype=np.int32) + np.linspace(0, pi, 3)` | `Array.ones(3, dtype=i32) + Array.linspace(0, pi, 3)` | |
| `d = np.exp(c * 1j)` | `cos(angles) + sin(angles) * 1j` | `exp` takes real numbers |
| `a.sum()`, `a.min()`, `a.max()` | `n.sum()`, `n.min()`, `n.max()` | |
| `b.sum(axis=0)`, `b.min(axis=1)`, `b.cumsum(axis=1)` | `m.sum(axis=0)`, `m.min(axis=1)`, `m.cumsum(axis=1)` | |

### Universal functions

| NumPy | Baryon | What differs |
| --- | --- | --- |
| `np.exp(B)`, `np.sqrt(B)` | `exp(x)`, `sqrt(x)` | |
| `np.add(B, C)` | `x + y` | |

### Indexing, slicing and iterating

| NumPy | Baryon | What differs |
| --- | --- | --- |
| `a = np.arange(10)**3` | `a = Array.arange(10) ** 3` | |
| `a[2]`, `a[2:5]`, `a[::-1]` | `a[2]`, `a[2:5]`, `a[::-1]` | |
| `a[:6:2] = 1000` | `a[:6:2] = 1000` | |
| `for i in a:`, `print(i**(1 / 3.))` | `for i in a:`, `print(i ** (1 / 3.0))` | |
| `np.fromfunction(f, (5, 4), dtype=np.int_)` | `Array([[10 * x + y for y in range(4)] for x in range(5)])` | |
| `b[2, 3]`, `b[0:5, 1]`, `b[:, 1]`, `b[1:3, :]` | `b[2, 3]`, `b[0:5, 1]`, `b[:, 1]`, `b[1:3, :]` | |
| `b[-1]` | `b[-1, :]` | One place for each dimension |
| `c[1, ...]`, `c[..., 2]` | `c[1, :, :]`, `c[:, :, 2]` | |
| `for row in b:` | `for i in range(b.shape[0]):` | The row is `b[i, :]` |
| `for element in b.flat:` | `for element in b.reshape(-1):` | |

## Shape manipulation

| NumPy | Baryon | What differs |
| --- | --- | --- |
| `a = np.floor(10 * rg.random((3, 4)))` | `a = floor(10 * Array([rg.uniform() for _ in range(12)])).reshape(3, 4)` | |
| `a.ravel()`, `a.reshape(6, 2)`, `a.T` | `a.reshape(-1)`, `a.reshape(6, 2)`, `a.T` | Views for one line; `.copy()` keeps one |
| `a.reshape(3, -1)` | `a.reshape(3, -1)` | |
| `a.resize((2, 6))` | `a = a.copy().reshape(2, 6)` | A new array |
| `np.vstack((a, b))`, `np.hstack((a, b))` | `Array.vstack((a, b))`, `Array.hstack((a, b))` | |
| `np.column_stack((a, b))` | `Array.column_stack((a, b))` | |
| `a[:, newaxis]` | `p[:, None]` | `None` is what `newaxis` stands for in NumPy too |
| `np.hstack((a[:, newaxis], b[:, newaxis]))` | `Array.hstack((p[:, None], q[:, None]))` | |
| `np.r_[1:4, 0, 4]` | `Array.concatenate([Array.arange(1, 4), Array([0, 4])])` | |
| `np.hsplit(a, 3)` | `a[:, :4]`, `a[:, 4:8]`, `a[:, 8:]` | Write each part as a slice |
| `np.hsplit(a, (3, 4))` | `a[:, :3]`, `a[:, 3:4]`, `a[:, 4:]` | |

## Copies and views

This is where the two languages differ most. In NumPy two names can hold one array, so a change
through one shows in the other, and the quickstart spends a section on when that happens. Here an
array has one owner, so it cannot happen by accident. The rules are in
[Values and references](../reference/values-and-references.md).

| NumPy | Baryon | What differs |
| --- | --- | --- |
| `b = a`, then `b is a` | | `b = a` hands the array to `b`, and using `a` after it is an error |
| `def f(x):`, `f(a)` | `def show(row: Array[i64, 1]) -> None:`, `show(b[i, :])` | A call borrows the array and copies nothing, as in NumPy |
| `c = a.view()`, `c = c.reshape((2, 6))`, `c[0, 4] = 1234` | `a.reshape(2, 6)[0, 4] = 1234` | `a` changes, as in NumPy |
| `s = a[:, 1:3]`, `s[:] = 10` | `a[:, 1:3] = 10` | |
| `d = a.copy()`, `d[0, 0] = 9999` | `d = a.copy()`, `d[0, 0] = 9999` | |
| `b = a[:100].copy()`, `del a` | `b = Array.arange(int(1e6))[:100].copy()` | An array is freed when nothing uses it any more |

## Advanced indexing

### With arrays of positions

An array chooses along the first axis. The error for any other choice shows the line to write.

| NumPy | Baryon | What differs |
| --- | --- | --- |
| `a[i]` | `a[i]` | |
| `a[j]`, with `j` a matrix | `a[j.flatten()].copy().reshape(j.shape)` | |
| `palette[image]` | `palette[image.flatten()].copy().reshape(2, 4, 3)` | The result has the shape of `image`, 2 by 4, and a colour is 3 numbers |
| `a[i, j]` | `Array([m[i, j] for i, j in zip(r, s)])` | |
| `a[i, 2]` | `m[r][:, 2]` | |
| `a[:, j]` | `m.T[s].T` | Columns are the rows of the transpose |
| `ind = data.argmax(axis=0)`, `time_max = time[ind]` | `ind = data.argmax(axis=0)`, `time_max = time[ind]` | |
| `data[ind, range(data.shape[1])]` | `Array([data[i, k] for k, i in enumerate(ind)])` | |
| `np.all(data_max == data.max(axis=0))` | `(data_max == data.max(axis=0)).all()` | |
| `a[[1, 3, 4]] = 0`, `a[[0, 0, 2]] = [1, 2, 3]` | `a[[1, 3, 4]] = 0`, `a[[0, 0, 2]] = [1, 2, 3]` | |
| `a[[0, 0, 2]] += 1` | `a[[0, 0, 2]] += 1` | The first element goes up by 1, as in NumPy |

### With arrays of `bool`s

| NumPy | Baryon | What differs |
| --- | --- | --- |
| `b = a > 4`, `a[b]`, `a[b] = 0` | `b = a > 4`, `a[b]`, `a[b] = 0` | |
| `a[b1, :]`, `a[b1]` | `a[b1]` | |
| `a[:, b2]` | `a.T[b2].T` | |
| `a[b1, b2]` | `Array([a[r, c] for r, c in zip(b1.nonzero()[0], b2.nonzero()[0])])` | |

The quickstart's picture of the Mandelbrot set needs four changes: the types of its parameters,
`Array.zeros(C.shape, complex)` for `zeros_like`, `r + 0j` to put a real number in a complex array,
and a file in place of a window.

File `fractal/main.byn`:

```python
import byplot as plt


def mandelbrot(h: int, w: int, maxit: int = 20, r: f64 = 2.0) -> Array[int, 2]:
    """An image of the Mandelbrot fractal: the step at which each point ran away."""
    x = Array.linspace(-2.5, 1.5, 4 * h + 1)
    y = Array.linspace(-1.5, 1.5, 3 * w + 1)
    A, B = Array.meshgrid(x, y)
    C = A + B * 1j
    z = Array.zeros(C.shape, complex)
    divtime = maxit + Array.zeros(z.shape, dtype=int)
    for i in range(maxit):
        z = z ** 2 + C
        diverge = abs(z) > r
        div_now = diverge & (divtime == maxit)
        divtime[div_now] = i
        z[diverge] = r + 0j
    return divtime


def main() -> Raises[None, OSError | ValueError]:
    image = mandelbrot(400, 400)
    print(image.shape, image.max())
    ax = plt.axes()
    ax.imshow(image.astype(f64))
    ax.savefig("fractal.png")
```

```text
$ baryon run --release fractal
(1201, 1601) 20
```

### Combining vectors

| NumPy | Baryon | What differs |
| --- | --- | --- |
| `ax, bx, cx = np.ix_(a, b, c)`, `result = ax + bx * cx` | `result = a[:, None, None] + b[None, :, None] * c[None, None, :]` | Each `None` is a dimension of length 1 |
| `result[3, 2, 4]`, `a[3] + b[2] * c[4]` | `result[3, 2, 4]`, `a[3] + b[2] * c[4]` | |

## Tricks and tips

| NumPy | Baryon | What differs |
| --- | --- | --- |
| `np.arange(30).reshape((2, -1, 3))` | `Array.arange(30).reshape((2, -1, 3))` | |
| `np.vstack([x, y])`, `np.hstack([x, y])` | `Array.vstack([x, y])`, `Array.hstack([x, y])` | |
| `plt.hist(v, bins=50, density=True)` | `ax.hist(v, bins=50, density=True)` | After `import byplot as plt` and `ax = plt.axes()` |
| `(n, bins) = np.histogram(v, bins=50, density=True)` | `n, bins = histogram(v, bins=50)`, `density = n / (n.sum() * (bins[1] - bins[0]))` | From `stats`, which counts; the division is what `density=True` does |
| `plt.plot(.5 * (bins[1:] + bins[:-1]), n)` | `ax.plot(0.5 * (bins[1:] + bins[:-1]), density)` | |

## Where to go next

- [Coming from NumPy](numpy.md) has whole programs and what is not built yet.
- [Arrays and numbers](arrays-and-numbers.md) shows the loops that NumPy makes you avoid.
- [Arrays](../reference/arrays.md) in the reference has every rule.
