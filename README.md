<img src="docs/brand/baryon-logo.svg" alt="The Baryon logo" width="96">

# Baryon: A new language for math and physics

A compiled language that reads like Python and runs like Rust, C and Fortran, built so that
physics, mathematics and data science at any scale are routine work.

A baryon is three quarks bound into one particle; Baryon binds Python's readability, Rust's safety
and Fortran's speed into one language. Source files end in `.byn`, and the command-line tool is
`baryon`. [Decision 0023](docs/decisions/0023-language-name-baryon.md) records the choice.

```python
def heat_step(u: Array[f64, 2], alpha: f64) -> Array[f64, 2]:
    out = u.copy()
    for i in range(1, u.shape[0] - 1):
        for j in range(1, u.shape[1] - 1):
            laplacian = u[i + 1, j] + u[i - 1, j] + u[i, j + 1] + u[i, j - 1] - 4.0 * u[i, j]
            out[i, j] = u[i, j] + alpha * laplacian
    return out
```

## Goals

- **Reads like Python.** Python's syntax wherever Python has a spelling for something, with static
  types.
- **Runs like Fortran.** Numeric kernels within 5% of `gfortran -O3`. Arrays never alias, so every
  loop can be vectorized.
- **Safe like Rust.** Ownership and no garbage collector; no use-after-free or data races in safe
  code.
- **Built for science.** N-dimensional arrays, complex numbers, parallel loops, reproducible
  random numbers and per-block floating-point control are part of the language, not add-ons.
  Together with the `math`, `random`, `stats`, `linalg` and `fft` modules they are
  [NumBaryon](docs/reference/arrays.md#numbaryon), Baryon's native answer to NumPy.
- **Documented to learn from.** Every feature, crate and function is documented with tested
  examples, so the language can be learned and integrated from its documentation alone.

## Status

The compiler builds a package through LLVM into a native executable. A program that builds with 1.0.0
keeps building with every 1.x release ([the promise](docs/reference/README.md#what-100-promises)).

| Part | What works today |
| --- | --- |
| The tool | `baryon run` builds and runs a package, `baryon build` keeps the executable, `baryon check` reports errors without building, `baryon test` runs every `@test` function, `baryon watch` rebuilds on every save, and `baryon doc` writes documentation strings as Markdown pages ([The `baryon` command](docs/reference/commands.md)) |
| The language | Numbers, complex numbers, `str`, lists, dicts, tuples, optionals, structs, enums, unions of structs with `match`, traits, generics, functions as arguments, errors, arrays with slices, broadcasting and `@`, `prange` and `simd` loops, and `with` and `for` on a program's own classes ([What works and what is coming](docs/reference/status.md) lists every feature) |
| The standard library, written in Baryon | `math` (with the double-double `f64x2` and `fsum`), `random` (NumPy's `default_rng`, and `Philox` for parallel loops), `stats`, `linalg`, `fft`, `special`, `integrate`, `interpolate`, `ndimage`, `spatial` and `optimize`; `DataFrame` with pandas's names; plotting with `byplot` (SVG, PNG and PDF); data files (text tables, `.npy`, CSV, Parquet, FITS, NetCDF and HDF5); compression (`zlib`, `gzip`, `compression.zstd`, `bz2` and `lzma`); `re`, `argparse`, `collections`, `itertools`, `functools`, `statistics`, `datetime`, `time`, `csv`, `string`, `textwrap`, `base64`, `hashlib`, `warnings` and `xml.etree.ElementTree`; files, paths and processes ([Python's modules](docs/reference/python-modules.md)) |
| Pictures and windows | [`images`](docs/reference/images.md) with Pillow's names, and [windows with buttons and drawings](docs/reference/gui.md), both previews that a later release may change |
| Astronomy | [AstroBaryon](docs/reference/astropy-transition.md), with AstroPy's names: units checked by the compiler, times, sky positions and frames, cosmology, world coordinates, models and fits, periodograms, FITS images and tables; and [Photutils-Baryon](docs/reference/photutils-coverage.md), with Photutils' names |
| Loops on a GPU | [A preview](docs/reference/gpu.md) for Linux with a Vulkan driver, tested on a software driver only so far |
| Editors | `baryon lsp` is a language server for any editor, and the [VS Code extension](editors/vscode/README.md) runs it for you |
| Examples | All ten [example programs](docs/examples/README.md) build and run |

Release 1.0.0 is the latest, with prebuilt downloads for Linux and macOS. Releases are
time-based: a new one every two weeks, cut from `main`. [`CHANGELOG.md`](CHANGELOG.md) says what
each holds, and the [roadmap](ROADMAP.md#releases) says how releases are made.

[`ROADMAP.md`](ROADMAP.md) is the source of truth for what is planned, in progress and done, and the
place to add new ideas. The reasoning behind it is in the
[design plan](docs/design/language-design-plan.md).

## Getting started

To write Baryon programs, [install Baryon](docs/guide/install.md), from a download or from
source, then follow the [beginner's guide](docs/guide/README.md).

To work on the compiler, install [rustup](https://rustup.rs). The pinned toolchain installs itself
on first use.

```sh
cargo xtask ci
```

That runs every check CI runs: format, roadmap, architecture rules, documentation links, example
syntax, dependency rules, lints, tests and API docs. It needs Python 3.12 or newer to check the
example programs, and [cargo-deny](https://github.com/EmbarkStudios/cargo-deny) to check
dependencies:

```sh
cargo install --locked cargo-deny@0.20.2
```

On Linux, the test of [`--blas`](docs/reference/commands.md#matrix-products-through-blas) needs
OpenBLAS (`sudo apt install libopenblas-dev`) and Valgrind runs the ownership sweep. Without
either, the check still passes: the `--blas` test prints why it skipped, and the sweep runs its
programs without Valgrind. CI has both, and there a missing OpenBLAS fails the test.

## Documentation

The [Learn site](https://baryon-lang.github.io/Baryon/) publishes all of `docs/` as a website with
a sidebar and search, opening on [Learn Baryon](docs/guide/learn.md), which says where each kind
of reader should start.

| To | Read |
| --- | --- |
| Install `baryon` | [Install Baryon](docs/guide/install.md) |
| Learn to program from the beginning | [Baryon Basics](docs/guide/basics/README.md), a book of 21 chapters, compared with Python all the way through |
| Write a first program | The [beginner's guide](docs/guide/README.md), the first of the pages on how to code in Baryon |
| Set up an editor | [Coding Baryon in VS Code](docs/guide/vscode.md) |
| Move from Python, NumPy, pandas or SciPy | [Coming from Python](docs/guide/coming-from-python.md), [Coming from NumPy](docs/guide/numpy.md), [a worked analysis with DataFrame](docs/guide/dataframes.md), [special functions](docs/guide/special-functions.md) and [integration](docs/guide/integration.md) |
| Look something up | The [language reference](docs/reference/README.md) and [The `baryon` command](docs/reference/commands.md) |
| See what a release holds | [`CHANGELOG.md`](CHANGELOG.md) |

[`docs/README.md`](docs/README.md) lists every document by reader: learning the language,
contributing to the compiler, or integrating one of its crates.

## Repository layout

| Path | Contents |
| --- | --- |
| `ROADMAP.md` | Phases, work items, decisions and ideas: the source of truth |
| `CHANGELOG.md` | Release notes: what each release holds |
| `THIRD-PARTY-NOTICES.md` | Third-party content the repository carries, such as the DejaVu Sans outlines, with its licenses |
| `crates/` | The compiler, one crate per responsibility |
| `xtask/` | Repository automation behind `cargo xtask` |
| `deny.toml` | Dependency rules: allowed licenses and sources, advisories, duplicate crates |
| `editors/` | Editor integrations; `editors/vscode/` is the VS Code extension |
| `bench/` | Baseline physics kernels in C++ and Fortran, `cargo kernels`, which times them, and whole programs timed against their originals in `bench/applications/` |
| `data/` | Third-party data to download and point Baryon at, each folder under its own license, never in a release; `data/openngc/` is the OpenNGC catalog extract ([decision 0085](docs/decisions/0085-data-folder-outside-the-release.md)) |
| `docs/README.md` | Map of all documentation |
| `docs/architecture.md` | Crate kinds and dependency rules |
| `docs/brand/` | Baryon's logo |
| `docs/decisions/` | Decision records |
| `docs/design/` | The language design plan and the AstroBaryon roadmap |
| `docs/guide/` | How to code in Baryon, from installing it to data and plots, the book Baryon Basics, and the VS Code setup guide, all run in CI as written |
| `docs/examples/` | Example programs written in the language |
| `docs/reference/` | The language reference: what a program may say and what it means |
| `.github/` | CI workflow and pull request template |

## Contributing

Read [`CONTRIBUTING.md`](CONTRIBUTING.md), then pick or add an item in [`ROADMAP.md`](ROADMAP.md).
AI agents start with [`AGENTS.md`](AGENTS.md).

## License

Baryon is licensed under either of the [Apache License 2.0](LICENSE) or the
[MIT License](LICENSE-MIT), at your option ([decision 0055](docs/decisions/0055-dual-license.md)).
Unless you say otherwise, a contribution you submit is licensed the same way, under both, with no
further terms. Third-party content the repository carries, such as the DejaVu Sans
font's outlines, is under its own licenses, listed in
[`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md).
