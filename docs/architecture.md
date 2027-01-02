# Architecture

The compiler is a set of small crates with one-way dependencies. Each crate declares a kind, and
the kind decides what it may depend on. The rules exist for one reason: any implementation can be
replaced without touching anything else.

## Crate kinds

| Kind | Holds | May depend on |
| --- | --- | --- |
| `foundation` | Building blocks with no compiler logic: source text, spans, diagnostics | `foundation` |
| `interface` | Data types and traits that stages exchange: syntax trees, types, IR | `foundation`, `interface` |
| `implementation` | One replaceable piece of the compiler: a parser, a type checker, a backend | `foundation`, `interface` |
| `application` | An executable that wires implementations together: the driver, the language server | `foundation`, `interface`, `implementation`, `runtime` |
| `tooling` | Repository automation | any kind except `tooling` |
| `runtime` | Code linked into every compiled program rather than into the compiler ([0021](decisions/0021-runtime-crate-and-unsafe-code.md)). Only `application` and `tooling` crates may depend on it | `runtime` |

A crate declares its kind in its `Cargo.toml`:

```toml
[package.metadata.architecture]
kind = "foundation"
```

`cargo xtask check-architecture` fails if a crate has no kind, an unknown kind, or a dependency its
kind forbids. CI runs it on every pull request.

## How stages connect

An implementation never depends on another implementation. Stages talk through interface crates:

```text
source, diagnostics            foundation
        │
syntax ─┼─ types ─ mir         interface: the data each stage produces
        │
parser   checker   backend     implementation: each reads and writes interface types only
        │
driver                         application: runs parser → checker → backend in order
```

Every stage runs as a cached query in one incremental database
([decision 0016](decisions/0016-salsa-query-engine.md)). The `database` interface crate defines
its inputs and a `Db` trait with one method per stage result; a stage asks for another stage's
result through `Db`, and only the application wires each method to an implementation. An
interface crate whose results need its own types adds a trait on top of `Db`: `types` adds
`TypeDb`, whose `declaration` query is what each definition declares and whose `body` query is
a function's checked body, so `database` never depends on `types`. An edit reruns only the
queries that read what changed.

The type checker reads `syntax` trees; it does not know which parser built them. To replace the
parser, write a new implementation crate that produces `syntax` trees and point the driver at it.
Nothing else changes.

## How an error remembers its calls

An error is a value that a function returns ([0005](decisions/0005-error-handling.md)), so when one
reaches the end of `main` the calls it came through are over. A debug build therefore notes them as
they end, and prints them before the error ([`main`](reference/errors.md#main)):

- The driver asks for it with `Module::trace_errors` in debug builds only. A release build's code is
  the same, byte for byte, as if this did not exist.
- `llvm_backend`'s `trail` module writes a call to the runtime at each `raise`, and at each place an
  error comes back from a call. The mid-level IR knows nothing of it. An error that its function
  puts aside first, for an `except` of its own or while a `finally` runs, gets its place then.
- The runtime's `trail` module keeps the last 256 steps of each thread in a ring: which place, and
  which step came before. Nothing is allocated, so there is nothing to free when an error is caught.
- Beside an error that a function may raise again, its code keeps where the error's trail ends and
  where it began, so the first `raise` is known even after the ring has moved on.
- Names, files and lines are constants in the program. They are read only when the trail is printed.

## Rules every stage follows

- **Inputs in, outputs out.** A stage returns its results and its diagnostics. It does not print,
  exit the process or keep global state.
- **Ids, not references.** Stages refer to files by `source::FileId` and to text by
  `source::Span`, and later to declarations by id. That keeps stage outputs small and cacheable,
  which the incremental query engine in the design plan depends on.
- **Diagnostics are data.** Problems are `diagnostics::Diagnostic` values. Only an application
  decides how to show them.

## Crates

| Crate | Kind | Purpose |
| --- | --- | --- |
| [`source`](../crates/source) | `foundation` | Source files, file ids, byte spans, line and column lookup |
| [`diagnostics`](../crates/diagnostics) | `foundation` | Compiler messages and their plain-text rendering |
| [`syntax`](../crates/syntax) | `interface` | The flat syntax tree: 16-byte nodes in preorder, their kinds, roles, operators and flags |
| [`database`](../crates/database) | `interface` | The incremental query database: source files and packages as inputs, module names and the module map, and the `Db` trait each stage's result is read through ([0016](decisions/0016-salsa-query-engine.md)) |
| [`types`](../crates/types) | `interface` | The type representation: interned types, number primitives including complex numbers, `Fixed` shapes, memory layouts, and physical units reduced to base units; each definition's declaration, each function's typed body, and the `TypeDb` queries that read them |
| [`mir`](../crates/mir) | `interface` | The mid-level IR: each function body as basic blocks of statements over typed locals and places, with explicit drops, bounds checks and error edges; its validator and text form ([0018](decisions/0018-mid-level-ir.md)) |
| [`monomorphize`](../crates/monomorphize) | `implementation` | Monomorphization: the body of an instance of a generic function, with every type parameter replaced by its argument in every type the `mir` body mentions ([0018](decisions/0018-mid-level-ir.md)). The driver collects the instances a program needs, and leaves out the arms of a union's `match` for structs that no collected body makes, and the writers of picture formats that none saves |
| [`parser`](../crates/parser) | `implementation` | Parses source text into a `syntax` tree with Ruff's Python parser, and reports syntax errors as diagnostics |
| [`resolver`](../crates/resolver) | `implementation` | Name resolution: finds the definition each name refers to, through scopes, modules and imports, and reports names that refer to nothing |
| [`checker`](../crates/checker) | `implementation` | The type checker: computes each definition's declaration from its annotations, including `Final` constants, infers the types in function bodies, and reports what does not type-check |
| [`lowering`](../crates/lowering) | `implementation` | Lowering: turns each type-checked function body into a `mir` body, reading the syntax tree, the names and the checker's typed body ([0018](decisions/0018-mid-level-ir.md)) |
| [`drop_elaboration`](../crates/drop_elaboration) | `implementation` | Drop elaboration: makes every drop in a `mir` body unconditional, removing drops of moved values, guarding partly moved ones with flags and dropping the remaining fields of a struct a field was moved out of; and, last of all passes, joins the exits of a function that end with the same drops, so their code is written once ([0018](decisions/0018-mid-level-ir.md)) |
| [`array_fusion`](../crates/array_fusion) | `implementation` | Array fusion: moves a whole-array temporary of floats or complex numbers, read once later in the same block, into the expression that reads it, so array expansion builds one loop and no array for it; an expression that reads a copy of an array, `a.copy() / 2.0`, reads the array; a copy of an array that nothing reads again becomes a move, and a column of a frame is freed after its last read; results and panics stay as written ([0018](decisions/0018-mid-level-ir.md)) |
| [`array_expansion`](../crates/array_expansion) | `implementation` | Array expansion: turns each whole-array expression in a `mir` body into a loop nest that broadcasts and checks lengths, and runs as one loop where the arrays lie in one piece, allocates the result and fills it element by element, or sums it without storing it ([0018](decisions/0018-mid-level-ir.md), [0041](decisions/0041-one-pass-reductions.md)) |
| [`bounds_hoisting`](../crates/bounds_hoisting) | `implementation` | Bounds-check hoisting: makes the index checks of a `for i in range(...)` loop once before it, and runs a copy of the loop without them when they all pass; results and panics stay as written ([0010](decisions/0010-bounds-checks.md)). The loop that keeps its checks gets no copies for strides of 1. In a debug build the library's functions for tables have no copies for strides of 1, so that they compile faster |
| [`llvm_backend`](../crates/llvm_backend) | `implementation` | The LLVM backend: writes each ready `mir` body as a function in LLVM's textual IR, which `clang` optimizes, compiles and links ([0020](decisions/0020-llvm-backend-emits-text.md)) |
| [`spirv_backend`](../crates/spirv_backend) | `implementation` | The GPU code writer: compiles the body of a `prange` loop over device arrays, and the functions it calls, from `mir` to a SPIR-V module, the binary form Vulkan drivers take. Functions such as `math.sin`, which each driver may round its own way, are compiled from the library's `gpu_math.byn` ([0103](decisions/0103-maths-functions-for-gpu-loops.md)). The driver hands the module to the LLVM backend, which stores it in the program ([0093](decisions/0093-gpu-backends-and-device-arrays.md), [0099](decisions/0099-parallel-loops-on-a-gpu.md)) |
| [`documentation`](../crates/documentation) | `implementation` | The documentation generator: reads each module's documentation strings and public signatures from its `syntax` tree and writes them as Markdown pages, for `baryon doc` |
| [`syntax_check`](../crates/syntax_check) | `implementation` | Reports each Python construct in a `syntax` tree that the language does not support, following the language reference |
| [`front_end_tests`](../crates/front_end_tests) | `application` | Tests only: runs the parser, then the syntax check, over a corpus and the example programs. Tests that need two implementations live in an application crate, since an implementation may not depend on another |
| [`driver`](../crates/driver) | `application` | The `baryon` command: owns the concrete database, wires the parser, the syntax check, the resolver, the checker, lowering, the passes after it, the LLVM backend and the GPU code writer into it, and runs `baryon check`, `baryon build`, which links with `clang` and the `runtime` archive, `baryon run`, which builds and runs, `baryon test`, which builds and runs each `@test` function, the documentation generator, `baryon doc`, and the language server, `baryon lsp` ([0019](decisions/0019-language-server-protocol.md)). Its `library/` directory holds the standard library's source files written in Baryon, which it adds to every package ([0038](decisions/0038-standard-library-in-baryon.md)) |
| [`runtime`](../crates/runtime) | `runtime` | The runtime linked into every compiled program: heap memory from the system allocator, panics that print their message and location, the thread pool that runs `prange` loops in fixed chunks, and the Vulkan driver calls behind the `gpu` module, found when a program first uses it, and the Xlib calls behind the `window` module, found the same way ([0089](decisions/0089-system-libraries-hidden-from-users.md)); the only crate outside a backend allowed `unsafe` ([0021](decisions/0021-runtime-crate-and-unsafe-code.md)) |
| [`bench`](../bench) | `tooling` | `cargo kernels`: builds, verifies and times the C++ and Fortran baseline kernels |
| [`xtask`](../xtask) | `tooling` | `cargo xtask`: the CI checks, including this document's rules, the merge-conflict marker check, the documentation link check, the roadmap check, the example syntax check and the external dependency check |

A crate is created when it has code to hold, never as a placeholder.

## Adding a crate

1. Create `crates/<name>/` with a `Cargo.toml` that inherits the workspace package fields and
   lints, as the existing crates do.
2. Declare its kind under `[package.metadata.architecture]`.
3. Open `src/lib.rs` with `//!` documentation: what the crate is for, where it sits in the
   pipeline, and a tested example.
4. Add it to `[workspace.dependencies]` in the root `Cargo.toml` if other crates will use it.
5. Add a row to the table above.
6. Run `cargo xtask ci`.
