# The same program in Baryon and in Python

`run.py` times the seven programs of
[the Learn site's page](../../docs/guide/side-by-side.md), in Baryon and in Python, and prints the
page's table (roadmap 0.8.11). It reads the programs from the page, so the page is their only copy,
and it stops if the two languages print different results.

```text
$ cargo build --release --package driver --package runtime
$ python3 bench/side_by_side/run.py
```

It needs Linux, for `taskset`, and Python with NumPy and pandas. Name some programs to time those
alone: `run.py orbit drum`.

- **A time is that of a whole program**, from its start to its end, so Python's hold its own start
  and the import of NumPy or pandas. The first lines printed show how long those take alone.
- **Baryon and Python run in turn**, ten times each or as `--runs` says, and the fastest run of each
  counts, which other work on the machine disturbs least. Where the next one took over 10% longer,
  the table shows by how much, `(+12%)`: time that program again at another hour.
- **One core, then four**: the system holds both programs to them. OpenBLAS, which NumPy calls for
  eigenvalues, Python's `multiprocessing` and Numba use as many.
- Baryon's programs are built with `--release`, which the time leaves out.

## With Numba

The folder [`with_numba/`](with_numba/orbit.py) has the three programs that are loops over single
numbers, written for [Numba](https://numba.pydata.org), which compiles such Python. Where Python has
Numba, from `pip install numba`, `run.py` times them in a second table: in a run that compiles them,
and in one that finds the compiled code kept by an earlier run.
