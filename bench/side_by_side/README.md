# The same program in Baryon and in Python

`run.py` times the seven programs of
[the Learn site's page](../../docs/guide/side-by-side.md), in Baryon and in Python, and prints the
page's table (roadmap 0.8.11). It reads the programs from the page, so the page is their only copy,
and it stops if the two languages print different results.

```text
$ cargo build --release --package driver --package runtime
$ python3 bench/side_by_side/run.py --runs 7
```

It needs Linux, for `taskset`, and Python with NumPy and pandas. Name some programs to time those
alone: `run.py orbit drum`.

- **A time is that of a whole program**, from its start to its end, so Python's hold its own start
  and the import of NumPy or pandas. The first lines printed show how long those take alone.
- **The fastest run counts**, since whatever else the machine does can only add time. Where the
  middle run took over 5% longer, the table shows by how much, `(+8%)`.
- **One core, then four**: the system holds both programs to them. OpenBLAS, which NumPy calls for
  eigenvalues, and Python's `multiprocessing` use as many.
- Baryon's programs are built with `--release`, which the time leaves out.
