# The `baryon` command

`baryon` is the one tool for a Baryon program: it checks, builds, runs, tests and documents a
package, and serves an editor. This chapter lists every command, what it needs, what it prints and
the exit status it ends with. A command's directory and output are told apart by their order, and the
options are `--release`, `--blas`, `--timings`, `-W` for `build`, `run` and `test`, `-k` for `test`
and `--run` for `watch`.

| Command | What it does |
| --- | --- |
| [`baryon check <directory>`](#baryon-check) | Reports every error and warning in the package |
| [`baryon build [--release] [--blas] [--timings] [-W error] <directory> <output>`](#baryon-build) | Compiles the package into the executable `output` |
| [`baryon run [--release] [--blas] [--timings] [-W <filter>] <directory> [-- <argument>...]`](#baryon-run) | Builds the package and runs it with the arguments after `--` |
| [`baryon test [--release] [--blas] [--timings] [-W <filter>] [-k <text>] <directory>`](#baryon-test) | Builds and runs every `@test` function, or those whose name contains `text` |
| [`baryon watch [--release] [--blas] [--run] <directory> <output>`](#baryon-watch) | Builds the package, then rebuilds it each time a file is saved |
| [`baryon doc <directory> <output>`](#baryon-doc) | Writes the package's documentation as Markdown |
| [`baryon lsp`](#baryon-lsp) | Runs the language server an editor talks to |
| `baryon --version` | Prints the release, such as `baryon 1.0.0`; put it in a bug report |
| `baryon --help` | Lists every command and option, with a line on each; `baryon run --help` shows one command |

## Installing

[Install Baryon](../guide/install.md) has the steps: a prebuilt download for Linux on x86_64 and
macOS on Apple silicon, holding `baryon` and `libruntime.a` together, or a build from source. On
any other system, or to follow `main`, `baryon` is built from this repository with the pinned
Rust toolchain ([rustup](https://rustup.rs) installs it on first use):

```sh
cargo build --package driver --package runtime
```

That writes `target/debug/baryon` and, next to it, the runtime library `libruntime.a`, which every
program is linked with ([decision 0021](../decisions/0021-runtime-crate-and-unsafe-code.md)).
`baryon` looks for the runtime next to its own executable, so keep the two together; put
`target/debug` on your `PATH` or call `baryon` by its path. When it is not there, `baryon` says
where it looked: for a download, unpack the whole archive and keep its files together; for a
source build, run `cargo build --package runtime`.

`build`, `run` and `test` also need `clang` 15 or newer, which optimizes the compiled program and
links it ([decision 0020](../decisions/0020-llvm-backend-emits-text.md)); older versions reject
the opaque pointers the backend emits. `check`, `doc` and `lsp` do not need it.

- **macOS:** `clang` comes with the command line tools, `xcode-select --install`, which also
  provide the `dsymutil` that keeps line numbers for backtraces.
- **Linux:** install your distribution's `clang` package. Installing LLVM's linker too, the
  `lld` package, makes every build's link about twice as fast; `baryon` uses it when `clang`
  can find it, and links with the system linker otherwise.
- **Which `clang` runs:** `clang` if it is 15 or newer, and otherwise the newest of `clang-30`
  down to `clang-15` that `baryon` finds, the names distributions give versions installed side
  by side. So on Ubuntu 22.04 and Debian 12, whose `clang` is 14, `sudo apt install clang-15` is
  enough.
- **With no new enough `clang`,** `build` says which version it found and how to install one.

Only a build with [`--blas`](#matrix-products-through-blas) needs a BLAS library. macOS has one,
Accelerate. On Linux, install OpenBLAS: `sudo apt install libopenblas-dev` on Debian and
Ubuntu, `sudo dnf install openblas-devel` on Fedora.

## Packages

Every command except `lsp` takes the directory of a package. A package is every `.byn` file under
that directory, at any depth, and each file is a module named by its path:
`physics/nbody.byn` is the module `physics.nbody`, imported as `from physics.nbody import step`
([Syntax](syntax.md#source-files)). There is no manifest file yet. A link to a folder counts as a
folder, but for one that leads back to a folder it lies in. Folders that link to each other so often
that they are reached over 10,000 times again are an error, as is a `.byn` file that is a pipe or a
device, such as a link to `/dev/zero`.

Messages may quote a file you did not write. A character in it that would steer the terminal rather
than show, such as an escape, is printed as a sign for it (`␛`), and one that turns the direction of
the text around it as `�`.

A program starts at the function `main` in the file `main.byn` at the package's root; `build` and
`run` need it, and `check`, `test` and `doc` do not.

The directory is a path, relative to where the command is typed or absolute. Inside the package's
own directory it is `.`, as in `baryon run .`. A file is not accepted: `baryon run main.byn`
stops with ``baryon: main.byn is a file; name the folder that holds it instead: `.` ``. Every
command reads the files as they are on disk, so save an edit in your editor before running one.

## Exit status

Every command uses the same exit statuses for its own outcome:

| Status | Meaning |
| --- | --- |
| 0 | The command succeeded |
| 1 | The package has errors, or does not build, or a test failed |
| 2 | The command was called wrongly, or a file or directory could not be read |

`baryon run` is the exception: once the program starts, it exits with the program's own status, as
described under [`baryon run`](#baryon-run). `baryon --version` and `baryon --help` print to
standard output and exit with 0. A command called wrongly prints how to call it to standard error
and exits with 2:

```text
baryon: usage: baryon run [--release] [--blas] [--timings] [-W <filter>] <directory> [-- <argument>...]
```

The usage line says what the command takes, not which word was wrong. After `baryon run hello 1 2`,
it is the [`--` before the program's arguments](#arguments-for-the-program) that is missing.

Called with no arguments, `baryon` prints what `baryon --help` does, there, after `baryon: `. A
command it does not know gets the same list under a line that names it, such as
``baryon: there is no command `chekc` ``. The list is:

```text
usage: baryon check <directory>
       baryon build [--release] [--blas] [--timings] [-W error] <directory> <output>
       baryon run [--release] [--blas] [--timings] [-W <filter>] <directory> [-- <argument>...]
       baryon test [--release] [--blas] [--timings] [-W <filter>] [-k <text>] <directory>
       baryon watch [--release] [--blas] [--run] <directory> <output>
       baryon doc <directory> <output>
       baryon lsp

  check        report a program's errors without building it
  build        compile a program into the executable <output>
  run          build a program and run it
  test         run a program's @test functions
  watch        build a program again each time one of its files is saved
  doc          write a program's documentation as Markdown
  lsp          serve an editor

<directory> is the folder that holds main.byn; inside it, write a dot: baryon run .

  --release    optimize the program: slower to build, faster to run
  --blas       multiply matrices with the system's BLAS library
  --timings    print how long each stage of the build took
  --run        run the program after each build
  -W <filter>  add a warnings filter, as Python's -W does
  -k <text>    run only the tests whose name contains <text>
  <argument>   everything after -- goes to the program, as its sys.argv[1:]
  --version    print the release
```

## `baryon check`

```text
baryon check <directory>
```

Loads the package and checks it without building it: module names, syntax, the constructs the
language accepts, names that refer to nothing, imports, types, moves and borrows, and every other
rule in this reference. It prints each error and warning to standard error, each with its source
line, then a count:

```text
warning: reordering the fields of `S` would save 8 bytes
 --> main.byn:1:7
  |
1 | class S(Struct, Copy):
  |       ^ 24 bytes as declared, 16 reordered
  = note: declare the fields in the order `b, c, a`; the compiler keeps the order written, so the layout matches C and `numpy`
  = note: if the order is fixed by a file format or a C library, decorate the struct `@layout("C")` to keep it without this warning

checked 1 file(s): 0 error(s)
```

Exit status 0 when there are no errors, even with warnings; 1 when there is an error.

A folder that holds no `.byn` file at any depth is probably not the one you meant, so `check` fails
with 2 and says so. It does not ask for a `main` either, so a package whose `main` is in another file
than `main.byn` passes, and `run` then names that file.

`check` is the fastest way to find a mistake, and it accepts the whole of version 0. A package
that checks may still use a feature `build` cannot compile yet; see
[What works and what is coming](status.md).

## `baryon build`

```text
baryon build [--release] [--blas] [--timings] [-W error] <directory> <output>
```

Checks the package as `check` does, compiles it, and writes the executable `output`, linked with
the runtime. On success it prints `built <output> from <n> file(s)` to standard error and exits
with 0. A package with errors, or that uses a feature the compiler cannot build yet, gets its
errors printed and exits with 1, with nothing written. Warnings are shown only by `check` today,
unless `-W error` is given: then any warning, such as a call of a
[`@deprecated`](warnings.md#deprecations) function, is printed and stops the build with 1, as an
error does. The program's errors are printed with them.

The folder that `output` lies in must exist, and `output` itself must not be a folder. So
`baryon build hello hello` fails, since `hello` is the folder of the program, and the message names
`hello/program`. Nor may `output` be a `.byn` file that exists, since the program would replace your
source.

A debug build is compiled fast and not optimized (`clang -O0`); a release build is optimized
(`clang -O2`, with loops that sum floats vectorized while still adding in order, so results match
the debug build to the bit). Both keep their line tables, so a panic prints a backtrace of
`.byn` lines and `gdb` and `lldb` stop at and show them. On macOS the line tables are written to
`<output>.dSYM` beside the executable; keep it with the executable for backtraces to name lines.

### Debug and release builds

`build` makes a *debug build* unless given `--release`, anywhere after the command; `run` and
`test` take the same flag. Both keep their line tables. They differ in two things
([decision 0030](../decisions/0030-integer-overflow.md),
[decision 0048](../decisions/0048-debug-builds-compile-fast.md)):

| Build | Compiled | Integer arithmetic that overflows |
| --- | --- | --- |
| Debug, the default | Fast, not optimized: runs up to ten times slower | Panics with the operator and its location: ``panic: integer overflow in `+` `` |
| Release, `--release` | Optimized: takes about five times longer to compile | Wraps around in two's complement, and the check costs nothing |

Develop and test in a debug build, which compiles quickly and stops an overflow at the line that
caused it. Time, run long simulations in, and ship a release build. Every other check,
such as array bounds, stays on in both ([Integer overflow](types.md#integer-overflow)).

### Matrix products through BLAS

`--blas`, anywhere after `build`, `run`, `test` or `watch`, makes `a @ b` of two `Array`
matrices of `f64`, or of `f32`, call the system BLAS: `cblas_dgemm` or `cblas_sgemm` from
OpenBLAS on Linux and from Accelerate on macOS
([decision 0040](../decisions/0040-linear-algebra-and-fft.md)). Without the flag Baryon
multiplies in blocks on every core too
([The matrix product](array-methods.md#the-matrix-product) has the times). BLAS may round a
product and its sum once, where the processor can, and add in any order, so it takes about 0.6 of
that time for matrices of 500 × 500 and more.

What changes with the flag:

- **The last bits.** BLAS adds each entry's products in its own order, which depends on the
  processor and the number of threads, so results can differ from a build without the flag in
  the last bits, as NumPy's `@` does. Without the flag the order is fixed and every machine
  gets the same bits ([The matrix product](array-methods.md#the-matrix-product)).
- **Threads.** BLAS runs on as many threads as the machine has cores. `OPENBLAS_NUM_THREADS`
  on Linux and `VECLIB_MAXIMUM_THREADS` on macOS set fewer, which helps when `@` is called
  inside a `prange` loop that already uses every core.
- **Linking.** The program is linked with the BLAS library, dynamically
  ([decision 0040](../decisions/0040-linear-algebra-and-fft.md#amendment-2026-11-14-how---blas-links-on-linux)).
  On Linux the machine that runs it needs OpenBLAS's shared library, which the
  `libopenblas0` package installs and `libopenblas-dev` brings with it; without it the program
  does not start, and the system says `error while loading shared libraries:
  libopenblas.so.0`. A build without OpenBLAS installed stops with exit status 2, the linker's
  message and how to install it:

  ```text
  baryon: ld.lld: error: unable to find library -lopenblas
  clang: error: linker command failed with exit code 1 (use -v to see invocation)
  `--blas` links with OpenBLAS, which was not found: install it with `sudo apt install libopenblas-dev` on Debian or Ubuntu, or `sudo dnf install openblas-devel` on Fedora
  ```

Every product of two `Array` matrices of one float type goes to BLAS, small ones too. A matrix
times a vector, `Fixed` arrays, integers and mixed `f32` and `f64` stay compiled loops. A program
built without the flag never refers to a BLAS library.

### Timing a build

`--timings`, anywhere after `build`, `run` or `test`, prints to standard error how long each
stage of the build took, once the executable is linked, then the package's lines per second:

```text
$ baryon build --timings nbody nbody.out
timings for 106 line(s) in 1 file(s):
  load              0 ms
  compile          21 ms  check, lower, IR passes, LLVM text
  machine code    239 ms  clang: optimize, generate code
  link            136 ms  clang: link with the runtime
  total           397 ms  267 lines/s
built nbody.out from 1 file(s)
```

`compile` is the time spent in `baryon` itself; `machine code` and `link` are `clang`. In a debug
build, a program with enough code is split into one LLVM module per core and each is compiled by a
`clang` of its own at the same time, so `machine code` is the time the slowest of them took. A
release build is one module, with functions private to the program, so `clang` can inline any call,
fit each function to the calls it has and leave out one that nothing calls. One that is mostly the
library's code for tables or FITS files is split into up to four modules, with the program's own
functions together in the first, and a large one, such as a program that opens pictures or fits
stars, into up to eight: as many on every machine, so its machine code never depends on the cores of
the machine that built it. Each module then has copies of the small functions it calls in the
others, and knows what the large ones promise about their arguments, so the program runs as fast as
a whole one. Standard library modules a program uses, such as `linalg`, are compiled too but not
counted in its lines.
The [compile-speed baseline](../../bench/README.md#compile-speed) lists these numbers for the
benchmark kernels.

In a debug build the library's functions for tables have fewer copies of their loops than in a
release build. They compile faster for it, and `groupby` and `sort` run about 5% more instructions.

Running the executable runs `main`. It exits with:

| Status | Meaning |
| --- | --- |
| 0 | `main` returned |
| 1 | An error reached the end of `main`; it is printed as `error: ConfigError(line=3, path='heat.toml')` ([Errors](errors.md#main)) |
| 101 | A panic, such as a failed `assert` or an index out of range, printed with its location and a backtrace ([Panics](errors.md#panics)) |

## `baryon run`

```text
baryon run [--release] [--blas] [--timings] [-W <filter>] <directory> [-- <argument>...]
```

Builds the package as `build` does and runs it with the terminal's standard input and output. The
finished program is kept in your cache folder, so the next run of an unchanged package starts at
once ([The kept program](#the-kept-program)). Once the program has run, `baryon run` exits with the
program's own status from the table above, so a script can tell a panic (101) from an error (1). A
package that does not build exits with 1, as `build` does, and nothing runs. Unlike `build`, it
prints nothing of its own on success, so the program's output is all you see:

```text
$ baryon run hello
hello, world
```

`baryon run`, `test` and `build` work in a new folder that only you may open, inside the system's
folder for temporary files or the one `TMPDIR` names, and remove it at the end. On a computer that
several people use, nobody else can put a program in place of yours while it is built. Linux holds on
to the new folder even where others may rename it. On macOS a folder where others may do that is an
error, which asks you to set `TMPDIR` to a folder of your own.

### The kept program

A second `baryon run` of a package that has not changed does not build it again. It starts the
program that the last run built, about 4 ms after you press Enter where a build takes from 0.15 to
1.2 s. The output, the warnings, the exit status and the line numbers of a panic are the same. A
new program starts as soon as it is built and is kept while it runs, so keeping it holds nothing up.

`baryon run` builds again when anything that could change the program differs:

- the text of any `.byn` file in the package, a file that was added or removed, or the place of the
  package on the disk; a file saved without a change, or changed and changed back, is no difference;
- `--release`;
- `baryon` itself, its library, `clang`, the linker or the system's C library;
- the number of cores, `PATH`, or another environment variable that `clang` or the linker reads.

With `--timings`, whose times are those of a build, and with `--blas`, whose library may be
anywhere, it always builds. `baryon build`, `baryon test` and `baryon watch` never use a kept
program.

The programs are in `~/.cache/baryon/run` on Linux, or `$XDG_CACHE_HOME/baryon/run` when that is
set, and in `~/Library/Caches/baryon/run` on macOS, each with a copy of the source it was built
from. Together they take at most 512 MB: beyond that, the ones used longest ago are removed, though
never one that is running. You may delete the folder at any time. A program over 128 MB is not kept.

Nothing about these files can make a run fail. `baryon run` builds as if there were none when the
disk is full or read-only, when a file is damaged, and when the folder, or the cache folder it is
in, belongs to another user or lets another user write to it. The same holds when a folder above
them lets another user rename what is in it, as a group's shared folder does and `/tmp` does not.
Any number of runs may go on at once.

### Arguments for the program

Everything after `--` goes to the program, which reads it in
[`sys.argv`](files-and-processes.md#command-line-arguments). If `tool` holds this program,

```python
import sys


def main():
    print(sys.argv[1:])
```

then the same words arrive as when the built program is started with them:

```text
$ baryon run tool -- 1 2 "two words" --release
['1', '2', 'two words', '--release']
```

`baryon` reads no option after `--`, so the `--release` above is the program's. Options for `baryon`
go before it, `baryon run --release tool -- 1 2`. The `--` is always needed: `baryon run tool 1 2`
prints the usage line and exits with 2.

### Warnings filters

`-W <filter>`, on `run` and `test` and given as often as needed, adds a
[warnings filter](warnings.md#filters) for the program's run, in the syntax of Python's `-W`:
`action:message:category:module:line`, with fields left off matching everything. The filters
reach the program as its `BARYON_WARNINGS` environment variable, after any it already holds,
so the last one given wins, as in Python:

```text
baryon run -W error::RuntimeWarning simulation
```

turns every `RuntimeWarning` into a panic. A filter holds no comma, which separates filters in
`BARYON_WARNINGS`. One that cannot be read, such as `-W eror`, is skipped, and the program says so
on standard error.

## `baryon test`

```text
baryon test [--release] [--blas] [--timings] [-W <filter>] [-k <text>] <directory>
```

Builds every top-level function decorated `@test` into one test program and runs each test in its
own process, so a panic ends only its own test. It prints one line per test and a summary to
standard output, then the output and failure of each test that failed. The package needs no
`main`. [Tests](tests.md) defines what a test is and shows the full report.

With `-k <text>`, only the tests whose full name, `module.test_name`, contains `text` run, as
pytest's `-k` picks tests at its simplest: `-k test_flux` runs that test (and any whose name
contains it, such as `test_flux_speed`), and `-k heat.` runs the module `heat`'s tests. The
summary then counts the rest: `test result: ok. 1 passed; 0 failed; 3 filtered out`. The whole
package is still built, so a test elsewhere that does not compile stops the run.

Exit status 0 when every test passed, including when there are none; 1 when a test failed or the
package does not build.

## `baryon watch`

```text
baryon watch [--release] [--blas] [--run] <directory> <output>
```

Builds the package into the executable `output` as [`build`](#baryon-build) does, then keeps
running: each time a `.byn` file in the package is saved, it builds again, and prints
`built <output> in <n> ms, <k> of <m> modules compiled` to standard error. With `--run`, it
runs the program after each build, with the terminal's input and output, then prints
`exited with <status>`. An `output` given as a bare name, `program`, is written to and run
from the current directory, as `./program`. A build with errors prints them and
`watching for changes`, and the next save builds again, so `watch` never stops on its own; stop
it with `Ctrl-C`.

It keeps the package loaded between builds ([decision 0050]): only a saved file's text is read
again, and the compiler's query engine reuses the parsing and checking of every file the edit did
not change. Adding or removing a file reads the package again. It looks at the files five times a
second, so a save is seen within 0.2 s, and builds once they have stayed the same for 0.05 s, so
that a file an editor is still writing is not built half saved. With `--run`, it looks again only
once the program has ended, so a program that never ends holds up the next build until you stop it.

[decision 0050]: ../decisions/0050-incremental-builds.md

It also keeps the machine code. The program is split into LLVM modules of a few functions each,
cut so that an edit changes only the modules holding the functions it reaches, and a module whose
text did not change reuses its machine code instead of running `clang` again; the message counts
the modules `clang` compiled. A change inside one function recompiles one module. A line added or
removed moves the source lines of every function below it in that file, so their modules are
compiled again too, since each instruction records its line for the debugger.

It keeps each function's LLVM text too. A function's text is written again only when something
it reads changed: its own body, the declarations of the types it uses, the names of the
functions it calls, or the text above it in its file, which its line numbers count. The other
functions of the edited file are still lowered again, since lowering reads the file as a whole,
but their text is kept when their lowered body comes out the same.

On the 4,706-line program of roadmap 2.0, a rebuild after changing a number in one function takes
about 0.3 s, against 0.85 s for `baryon build`, on four cores: checking takes 0.02 s, lowering
the edited file again 0.05 s, writing the modules 0.02 s, `clang` on the one module 0.1 s and the
link 0.06 s. A function of more than about 2,000 lines of LLVM text gets a module of its own, so
editing it, or a function near it, recompiles only what changed. Roadmap 2.2.2 aims at a rebuild
under 200 ms after a one-function edit.

## `baryon doc`

```text
baryon doc <directory> <output>
```

Writes the package's documentation as Markdown into the directory `output`, creating it if needed:
one page per module, named after the module, such as `physics.nbody.md`, and an `index.md` listing
every module with its summary. It prints `documented <n> module(s) in <output>` to standard error.
What a page holds is in [Syntax](syntax.md#documentation-strings).

A package with syntax or module naming errors gets no pages: its errors are printed and the exit
status is 1. Type errors do not stop `doc`, so documentation can be written for a package that is
still being fixed.

## `baryon lsp`

```text
baryon lsp
```

Runs the language server: an editor starts it and talks to it over standard input and output in
the Language Server Protocol, version 3.17
([decision 0019](../decisions/0019-language-server-protocol.md)). It loads every `.byn` file under
the editor's workspace root as one package and reports the same errors and warnings as
`baryon check`, updated as you type. It also answers five questions about the place the cursor
is, and offers inlay hints, renames, quick fixes and test lenses, from the same checked package:

- **Hover**: what the name under the cursor is, as one line of code, and the documentation string
  of what it names, as `baryon doc` writes it. A variable shows the type the compiler inferred for
  it (`energy: f64`), a function its signature (`def step(dt: f64) -> None`), a constant its type
  and value (`G: Final[f64] = 9.81`), and a field, method or enum member what its class declares.
- **Go to definition**: the definition of a variable, parameter, function, class, constant, field,
  method or enum member, in whichever file of the package it is; a module goes to the start of its file.
  Names the language and the standard library provide have no source to go to.
- **Completion**: after `m.`, a module's public definitions and, for a package, its modules;
  after a struct value and a dot, its fields and methods; after an enum's name and a dot, its
  members; anywhere else, the names in scope: the function's variables bound on earlier lines,
  the module's definitions and imports, and the language's names. A dot asks for completion by
  itself. Names starting with `_` are offered only inside their own module. Methods of arrays,
  lists and `str` are not offered yet.
- **Signature help**: inside the parentheses of a call, what it takes, with the parameter that
  comes next marked, as `def step(dt: f64, count: i64 = ...) -> f64`. An opening parenthesis and
  a comma ask for it by themselves, and a call without its closing parenthesis has it too. A
  function with overloads shows each of them, those that take one more argument first; a class
  shows its `__init__`, or else its fields. Functions built into the language, such as `print`
  and `math.sqrt`, and methods of arrays, lists and `str` show nothing yet.
- **Inlay hints**: after the first assignment of each variable that has no annotation, the type
  the compiler inferred for it, as `energy: f64` where the code says `energy = …`; loop variables
  and the names a tuple is unpacked into get one too. Parameters and variables written
  `x: T = …` already say their type and get none.
- **Find references**: every place the package names the thing under the cursor, its definition
  included: a variable, a parameter with the calls that name it, a definition with its imports, a
  field, method or enum member wherever a value of its class is used, or a name of the language or
  the standard library, such as `math.sqrt`. The resolver and the checker say what each name
  refers to, so a different thing with the same name is never listed. A trait's method and the
  methods that implement it are listed apart. A name whose type the checker cannot find, in code
  that does not check yet, is left out.
- **Rename**: the same places, changed together, for anything the package itself defines but a
  module. The editor says why when it refuses:
  - a place may mean the same thing and nothing says so, such as the attribute of a value of
    unknown type; or a string is the name of the field, as a key may be;
  - the field gives a data frame a column, a trait asks for the method, a union's classes share
    it, or the language calls it by itself, as `__len__`;
  - the new name is taken where the rename reaches, so it would join two things or hide one: a
    builtin such as `print`, any name the variable's function uses, any name in a module the
    definition is defined or named in, a name the class uses from its module, or a
    member of the class or of one it embeds or is embedded in;
  - the new name starts with `_`, and another module uses the definition.

  A name given by `import name as other` stays as it is.
- **Quick fixes**: where a message says exactly what to write, the editor offers to write it, and
  changes nothing until you pick one:
  - a copy of a value that cannot be moved, or is used after it was: `b = a.copy()`, or
    `for value in values.copy():` for a loop that changes its own list;
  - the `Raises` of a function that lets an error pass on, `-> Raises[float, ValueError]`;
  - the import of a name that `math`, `stats` or another standard module has, and the name
    without its prefix for `np.sqrt`;
  - the nearest name for a misspelled one after a module of yours and a dot;
  - `==` for an `is` between two values, and the keyboard's character for a typeset quote or dash.

  Advice that leaves you something to choose, such as a name, stays in the message alone.
- **Test lenses**: a **Run test** link above each top-level function decorated `@test`, which
  asks the editor to run the command `baryon.runTest` with the test's full name. The VS Code
  extension runs it as `baryon test -k <name>`; another editor can bind the command itself.

Answers come from the parts of the file that parse and check, so code half typed still gets them
where it can, and gets nothing rather than an error where it cannot.

To use it, point your editor's Language Server Protocol client at `baryon lsp` for `.byn` files.
In VS Code, the [Baryon extension](../../editors/vscode/README.md) does this for you. It exits
with 0 after the editor sends `shutdown` and then `exit`, and with 1 if the editor exits or closes
the connection without `shutdown` first, as the protocol asks.
