# Contributing

These rules bind every contributor, human or AI agent. A change that breaks one is not merged.
Most of them are enforced by `cargo xtask ci`; the rest are enforced in review.

## Mission

Baryon is a compiled language that reads like Python and runs like Rust, C and
Fortran. It exists to make physics, mathematics and data science fast to write and fast to run.
Enormous calculations and huge datasets should be routine work, not heroics.

Every decision is judged against that mission: does this change make a simulation, a solver or an
analysis easier to write, faster to run, or harder to get wrong? The full design is in
[`docs/design/language-design-plan.md`](docs/design/language-design-plan.md).

## Motto: prototype first, then optimize

We follow the Skunk Works golden rule: get to a working prototype as fast as possible, then
optimize.

- **A prototype is narrow, never sloppy.** Cut scope, not quality. A prototype implements less, and
  what it implements meets every rule below, documentation included.
- **Optimize with evidence.** Performance work starts from a benchmark that shows the problem and
  ends with one that shows the gain.
- **The best part is no part.** Before adding a crate, a dependency, an abstraction or an option,
  check whether the change works without it.

## Rule 1: modular and replaceable

No module may break another. Any implementation can be swapped for a new one without touching
the rest.

- One crate, one responsibility. Every crate declares a kind, and the kind limits what it may
  depend on. [`docs/architecture.md`](docs/architecture.md) defines the kinds;
  `cargo xtask check-architecture` enforces them.
- An implementation crate never depends on another implementation crate. Stages exchange data only
  through interface crates, and only application crates wire implementations together.
- A crate's public API is the smallest that does the job. Everything else is private or
  `pub(crate)`.
- No global mutable state. A stage takes inputs and returns outputs, including its diagnostics. It
  never prints, reads environment variables or touches the file system unless that is its one job.
- A change to an interface crate is its own pull request.
- A replacement implementation passes the same tests as the one it replaces.

## Rule 2: documented extensively

Documentation is paramount. A physicist new to the language and an engineer integrating one of
its crates should both be able to learn what they need from the documentation alone. Code without
documentation is unfinished, and unfinished code is not merged.

- **Every item is documented, public and private:** crates, modules, types, fields, variants,
  functions and constants. The `missing_docs` and `clippy::missing_docs_in_private_items` lints
  enforce it, and CI builds the documentation for private items with every rustdoc warning
  treated as an error.
- **Every crate explains itself.** Its `//!` documentation says what it is for, where it sits in
  the compiler, and shows an example.
- **Examples are tested.** Every public type or function a caller uses directly has an example in
  its documentation. Examples are doc tests, so they run in CI and cannot drift from the code.
- **The standard sections are always present:** `# Errors` on anything that returns a `Result`,
  `# Panics` on anything that can panic, `# Safety` on anything `unsafe`.
- **Say why and when, not only what.** Document units, invariants and limits, the cost of anything
  that touches large data, and the decision record behind a non-obvious choice.
- **Docs change with the code.** A pull request that changes behavior updates every document it
  affects: rustdoc, `docs/`, the README and, once it exists, the language reference. A language
  feature ships with its reference entry and a worked example in the same pull request, and a
  change that teaches lowering or a backend to build a feature updates
  [What works and what is coming](docs/reference/status.md).
- **Links stay alive.** `cargo xtask check-links` fails on any relative link in the Markdown
  documentation that points nowhere, or at a heading that is not there.
- **Write for a learner.** Plain words, short sentences, and a definition the first time a term
  appears.
- **Name roles, not people.** Documents, code comments, commit messages and pull request text
  refer to the project's lead as "the chief designer", never by name.

[`docs/README.md`](docs/README.md) maps all documentation by reader.

## Rule 3: the roadmap is the source of truth

[`ROADMAP.md`](ROADMAP.md) is where project management happens. It lists every phase, work item,
open decision and idea, with who is working on what.

- **Claim before you start.** Mark the item `In progress` with your name, or add the item if it is
  missing. Link your draft pull request so others can see the claim.
- **Close when you finish.** The pull request that completes an item marks it `Done` and links
  itself.
- **Ideas are always welcome, through the roadmap.** Add any new idea to the Ideas table. Work that
  is not on the roadmap does not get merged, so a good idea that skips the roadmap is lost.
- **Never delete a row.** Finished and dropped items are the project's history.
- **Agents keep to their lanes.** When more than one AI agent works on the repository,
  [`docs/agent-lanes.md`](docs/agent-lanes.md) says which paths and roadmap rows each owns, how a
  draft pull request claims work, and which numbers each may use.

`cargo xtask check-roadmap` validates every row, and CI fails any change that loses a row or does
not update `ROADMAP.md`.

## Rule 4: exceptionally clean

The repository should look like someone obsessive built it, because someone did.

- Formatted with `rustfmt`. Zero warnings under `clippy::pedantic` and the workspace lints in
  [`Cargo.toml`](Cargo.toml).
- `unsafe` is forbidden in every crate. A crate that truly needs it (the runtime, a backend) gets an
  exception through a decision record, and every `unsafe` block carries a `// SAFETY:` comment.
  The runtime's exception and its rules are
  [decision 0021](docs/decisions/0021-runtime-crate-and-unsafe-code.md).
- Library code never calls `unwrap`, `expect`, `panic!`, `todo!` or `dbg!`, and never prints.
  Errors are values. `assert!` is reserved for invariants whose violation is a bug.
- No dead code, no commented-out code, no `TODO` comments. Open an issue instead.
- Names are full words: `expression`, not `expr`. Universal abbreviations (`id`, `io`, `ir`) are
  fine.
- A file past about 500 lines is split by responsibility. When a standard-library module is split
  into internal files, its public file re-exports them with `from file import name as name`
  ([decision 0062](docs/decisions/0062-standard-library-reexports.md)).
- The top-level layout in the [README](README.md#repository-layout) is fixed. A new top-level
  directory needs a decision record.

## Rule 5: tested

- Every crate has unit tests. Every bug fix adds a test that fails without the fix.
- Every bug is a GitHub issue labelled `bug` with its kind, owner, release and finder, as
  [the bug labels](docs/agent-lanes.md#bug-labels) say, and the fix's pull request closes it with
  `Fixes #N`. The release notes list each fix by its issue and labels.
- Tests are deterministic and fast. Diagnostics are tested by their full rendered text.
- Never weaken, skip or delete a test to make a change pass.
- The ownership sweep (`crates/driver/tests/build/ownership.rs`) builds every kind of value that
  owns memory through every place a program can own, borrow, move or drop one, and runs the
  programs under Valgrind on Linux. A new type that owns memory, or a new way to move or drop a
  value, gets a kind or a site in it. A bug it finds is listed in its `KNOWN` table with the fix's
  owner, and the fix deletes the entry.
- The borrowed-value sweep (`crates/driver/tests/build/borrowed_values.rs`) lists every place that
  takes a value, such as an item of a list display or the default of `dict.get`, and gives each a
  value the program only borrows. New syntax, a new built-in function or a new method of a list,
  a dict or a set fails its tests until the change adds a place to
  `tests/fixtures/borrowed_values/`, or says why it takes no value.
- Hunting for bugs is standard process ([Bug hunts](docs/bug-hunts.md)): fuzzing runs every
  night under Valgrind; a full hunt runs every week against `main`, and at feature freeze, then
  again until a full pass is clean, before every tag ([release checklist](docs/releasing.md)).
  Review is a gate, not a hunt. No hunt per pull request or per merge, and no hunt of code that
  has not merged.

## Rule 6: few dependencies

- External crates are declared once, in `[workspace.dependencies]` in the root `Cargo.toml`.
- A pull request that adds one says in a sentence why writing it ourselves would be worse.
  Compiler crates aim for zero external dependencies.
- Every dependency, direct or indirect, passes the rules in [`deny.toml`](deny.toml): a license
  compatible with Apache-2.0 and MIT, no RustSec advisory, one version per crate, and crates.io
  as the only source. `cargo xtask check-dependencies` enforces them; `deny.toml` says how to
  record an exception and why each one exists.
- Third-party content carried in the repository, such as a font's outlines or a data table, is
  listed in [`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md) with its license text and the files
  that hold it, in the same pull request that adds it. Its license must permit the use and be
  compatible with Apache-2.0 and MIT. A ported file names `THIRD-PARTY-NOTICES.md` at its top, and
  `cargo xtask check-notices` fails when that file has no row there.
- The one exception is a dataset in [`data/`](data/openngc/README.md), which is never compiled
  into Baryon or packed into a release: its license must allow redistribution, commercial use
  included, but need not be compatible with Apache-2.0 and MIT, as OpenNGC's CC-BY-SA-4.0 is
  not. Its folder carries the license text and attribution, and it is still listed in
  `THIRD-PARTY-NOTICES.md`
  ([decision 0085](docs/decisions/0085-data-folder-outside-the-release.md)).
- The licenses of external crates need no hand-written list: each release archive carries
  `CRATE-LICENSES.md`, which `cargo xtask crate-licenses` writes from `Cargo.lock` with every
  linked crate's license files. A crate that ships no license file and is not MIT stops the
  release until its license is added.

## Rule 7: decisions are written down

A choice that is hard to reverse, or that affects more than one crate, gets a decision record in
[`docs/decisions/`](docs/decisions/README.md) before or with the code that implements it.

## License

Baryon is licensed under either of the [Apache License 2.0](LICENSE) or the
[MIT License](LICENSE-MIT), at the user's option
([decision 0055](docs/decisions/0055-dual-license.md)). Unless you say otherwise, a contribution
you submit is licensed the same way, under both, with no further terms. That is why every
dependency must be usable under both licenses (rule 6).

## Workflow

1. Find your item in [`ROADMAP.md`](ROADMAP.md), or add it.
2. Branch from `main` as `<type>/<short-description>`, for example `feat/syntax-tree-lowering`.
3. Mark the item `In progress` with your name, open a draft pull request, and link it from the
   item.
4. Make one logical change. Keep the pull request small enough to review in one sitting.
5. Update the documentation the change affects.
6. Mark the item `Done` when the work is complete.
7. Run `cargo xtask ci` and make it pass, then mark the pull request ready for review. A draft gets
   no CI run, so keep unfinished work as a draft. CI runs the same command on Linux for every push
   to a pull request that is ready, and on macOS (Apple silicon) too once it carries the
   `ready-to-merge` label, drafts included, and on every push to `main`. A macOS minute costs ten
   Linux minutes, so CI saves it for the run that decides the merge. On Linux, CI splits the
   command into four parts on four machines at once (`cargo xtask ci --shard K/4`), which together
   run exactly what `cargo xtask ci` runs. A change to Markdown alone, outside `docs/guide/`, runs
   only the conflict, roadmap, link and licence notice checks.
8. Write commits as [Conventional Commits](https://www.conventionalcommits.org/):
   `type(scope): summary`, imperative mood, at most 72 characters, with a body that explains why.
   Types: `feat`, `fix`, `perf`, `refactor`, `test`, `docs`, `build`, `ci`, `chore`.
9. Add the `ready-to-merge` label, which starts the macOS run. A pull request merges only when
   every job, macOS included, is green on its last commit. A skipped job, as a draft's are, is not
   a pass: the macOS job and all four Linux parts must each say `success`. `main` always passes CI;
   pull requests are squash-merged. Until 1.0.0 is out, 8 to 15 reviewed pull requests may share
   one run: they are stacked on one branch, every Linux and macOS job runs on the result, and when
   it is green they merge one after another and leave `main` as exactly the tree that was tested.
   After 1.0.0 every pull request needs its own green run again.

The Rust toolchain is pinned in [`rust-toolchain.toml`](rust-toolchain.toml) and `Cargo.lock` is
committed, so every machine builds the same thing.
