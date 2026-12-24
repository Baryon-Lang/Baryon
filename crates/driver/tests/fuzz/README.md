# Fuzzing

Random Baryon programs, each checked against a twin in Python that should print the same thing.
The nightly fuzzing workflow ([`fuzz.yml`](../../../../.github/workflows/fuzz.yml), roadmap
1.18.3) runs them against `main` every night, under Valgrind. It is the first of the four rules
in [Bug hunts](../../../../docs/bug-hunts.md). It never runs on a pull request, so it never slows
the merge gate.

These files are not Rust tests: `cargo test` does not run them.

## What runs

| Generator | What its programs do | Twin |
| --- | --- | --- |
| [`ownership.py`](ownership.py) | `str`s, lists, a struct and a `str \| None` moved, borrowed, appended, popped and reassigned through `if`, loops, `try`, `with`, early returns and `raise` | CPython |
| [`control_flow.py`](control_flow.py) | Integers, floats and `bool`s through `if`, loops with `break` and `continue`, `while`, `try`, `match` and `raise` | CPython |
| [`struct_modes.py`](struct_modes.py) | `Copy` structs and a struct that owns memory, passed read-only, `InOut` and `Owned`, written through fields and elements, and returned | CPython |
| [`arrays.py`](arrays.py) | Array arithmetic with broadcasting, reductions, slices, `.T`, `.reshape` and assignments through views, `f64` for even seeds and `i64` for odd ones | NumPy |
| [`features.py`](features.py) | A struct with `__del__` and its own `copy`, unions, optionals, generic structs and functions, `InOut` and `Owned` parameters, tuples, dicts, lists of lists, `with`, a user iterator, `Callable` arguments, default arguments, comprehensions, `Raises` functions, and subscript assignments whose `@property` key or index reads a value moved by the same statement (including narrowed optionals), mixed in a few functions and `main` over one prelude, [`features_prelude.byn`](features_prelude.byn) | CPython, running the same prelude through [`features_shims.py`](features_shims.py) |
| [`sets.py`](sets.py) | Sets of integers, text and tuples through every method and operator a set has, printed sorted, since a Python set keeps no order | CPython |

For each seed, [`fuzz.py`](fuzz.py) writes the program and its twin, builds the program in a
debug build and with `--release`, and runs both builds under Valgrind and the twin under
Python. A seed fails when:

- either build fails, since every generator writes only programs the checker accepts;
- either build prints something other than the twin, or exits with an error;
- Valgrind finds a memory error, or a definite leak;
- anything runs longer than the timeout, 300 seconds by default;
- the twin itself fails, which is a bug in the generator.

Where NumPy raises, as for shapes that do not broadcast, the program must panic after printing
what NumPy printed first. A program that panics ends without freeing what it holds, so for such
a seed Valgrind checks for memory errors only, not leaks.

The `features` programs print `new <id>` and `del <id>` as each value is made and dropped.
Python drops values at other times, so those `del` lines are left out of the comparison;
instead every id must be dropped exactly once in the Baryon program, and it must drop as many
`Wrap`s as the twin made.

## Running it

Build the compiler and the runtime with `--release`, then run any generators over a range of
seeds. Python 3.10 or newer is needed, NumPy for `arrays`, and Valgrind unless you pass
`--no-valgrind`.

```sh
cargo build --release --package driver --package runtime
python3 crates/driver/tests/fuzz/fuzz.py --seeds 0:200 ownership control_flow
```

Each seed prints `ok` or `FAIL` with what went wrong and the command that runs it again. With
`--keep DIRECTORY`, each failing seed's program, twin, outputs and failure are copied to
`DIRECTORY/<generator>-<seed>/`. A seed always writes the same program, so one failure in the
nightly run is reproduced on any machine with:

```sh
python3 crates/driver/tests/fuzz/fuzz.py --seed 1234 --keep fuzz-failures ownership
```

| Option | Meaning |
| --- | --- |
| `--baryon PATH` | The compiler to test, `target/release/baryon` by default, with `libruntime.a` beside it |
| `--seeds FIRST:LAST` | The seeds from `FIRST` up to `LAST`, which is left out; `0:20` by default |
| `--seed N` | One seed |
| `--jobs N` | Seeds run at once, one per processor by default |
| `--timeout SECONDS` | How long a build or a program may run |
| `--keep DIRECTORY` | Where to copy each failing seed's files |
| `--no-valgrind` | Run the programs without Valgrind, as on macOS |
| `--summary FILE` | Write a Markdown list of the failures, which the nightly run puts in its issue |

The exit status is 0 when every seed passes and 1 when any fails.

## Adding a generator

A generator is a module in this directory with one function, `program(seed)`, that returns the
Baryon program and its Python twin as two strings. It must be deterministic: the same seed
always gives the same two programs, from its own `random.Random(seed)`. Set
`EXCEPTION_MEANS_PANIC = True` in the module when a twin that raises means the program must
panic. Two more functions are optional: `normalize(output)`, applied to both outputs before
they are compared, and `check(output, twin_errors)`, which returns what else is wrong with the
program's output, given the twin's standard error, or `None`. Add the generator's name to
`GENERATORS` in `fuzz.py` and a row to the table above.

A generator found during a hunt joins this directory once the bugs it found are fixed, so the
nightly run starts clean and a failure means something new.
