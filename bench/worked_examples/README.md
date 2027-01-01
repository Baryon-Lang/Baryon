# The worked examples, timed

The programs of the guide's page
[Three worked examples, timed](../../docs/guide/worked-examples.md), in Baryon and in Python, and
the script that times them. The page has the explanations and the latest numbers.

| Folder | The job | In Python |
| --- | --- | --- |
| [`planets`](planets/main.byn) | The Sun and four planets for 10,000 years, in a million steps | [plain](planets/main.py), [NumPy](planets/with_numpy.py) |
| [`mandelbrot`](mandelbrot/main.byn) | The area of the Mandelbrot set from 2,000 by 1,000 points, 1,000 steps each | [plain](mandelbrot/main.py), [NumPy](mandelbrot/with_numpy.py) |
| [`stations`](stations/main.byn) | The mean of each station and month from 5 million readings | [plain](stations/main.py), [pandas](stations/with_pandas.py) |

## Run it

You need a built `baryon`, Linux, and Python 3 with NumPy and pandas.

```sh
cargo build --release --package driver --package runtime
python3 bench/worked_examples/run.py target/release/baryon
```

| Option | Effect | Default |
| --- | --- | --- |
| `--runs <n>` | Runs of each program; the fastest counts | 5 |
| `--small` | Small inputs, which take seconds: does every program build and agree? | off |

The time of a run is the whole program's, from its start to its end: starting Python and importing
NumPy or pandas counts, and building the Baryon program does not. "One core" holds the program to a
single core. The Python programs may use every core, and do so where a library knows how.

The script fails when two programs of one example print different numbers, to five digits. It
writes the file of readings itself, by a formula, so everybody times the same one.

`planets/main.byn`, `mandelbrot/main.byn` and `stations/main.byn` are the programs of the page word
for word; a test, `the_timed_programs_are_the_ones_on_the_page`, holds them together.
