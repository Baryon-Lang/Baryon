# Instructions for AI agents

This file is for every AI coding agent working in this repository: Claude, Codex, Copilot, Cursor
and the rest. Humans should read it too.

## Read first

1. [`README.md`](README.md): what this language is for.
2. [`CONTRIBUTING.md`](CONTRIBUTING.md): the rules. They bind you exactly as they bind humans.
3. [`ROADMAP.md`](ROADMAP.md): what is planned, who is working on what, and what is done.
4. [`docs/architecture.md`](docs/architecture.md): crate kinds and what may depend on what.
5. [`docs/decisions/`](docs/decisions/README.md): choices already made. Do not reopen one silently.
6. [`docs/README.md`](docs/README.md): where every other document lives.
7. [`docs/agent-lanes.md`](docs/agent-lanes.md): which agent owns which paths, how to claim work,
   which numbers you may use, and where the agents coordinate. Read it before your first change.

The mission in one line: Python's readability with the speed and power of Rust, C and Fortran,
built to make physics, mathematics and data science at any scale routine. The motto: get to a
prototype fast, then optimize; a prototype is narrow, never sloppy. Documentation is paramount:
undocumented code is unfinished code.

## Rules specific to agents

- Stay in your lane. Edit only the paths [`docs/agent-lanes.md`](docs/agent-lanes.md) gives your
  agent, number new rows and records from your agent's range, and ask the other agent in an issue
  before touching anything else.
- Update [`ROADMAP.md`](ROADMAP.md) when you start a task and when you finish it: mark the item
  `In progress` with your name, then `Done` with the pull request link. Check it first, so you
  never start work someone else has claimed. Put any idea you have along the way in its Ideas
  table instead of acting on it.
- Run `cargo xtask ci` and make it pass before every push.
  xtask finds the repository from the path it was compiled in, so git worktrees that share one
  `CARGO_TARGET_DIR` can run a stale xtask against another worktree and report a false pass.
  Give each worktree its own target directory, or run `touch xtask/src/main.rs` first.
- Document everything you add or change, public and private, as `CONTRIBUTING.md` rule 2
  requires: what it is for, why it works this way, and a tested example for anything public.
  Update every document your change affects in the same pull request.
- Fix the code, never the checks. Do not change lint levels, architecture rules, CI or tests to
  get a pass. If a rule looks wrong, say so in the pull request and let a human decide.
- Keep the diff to the task. No drive-by refactors, renames or reformatting of unrelated code.
- Do not add an external dependency, a crate, a top-level directory or `unsafe` code without the
  justification or decision record the rules require.
- When the task needs a design choice that the docs and decision records do not settle, stop and
  ask, or propose a decision record for review. Do not decide it inside a code change.
- Match the style of the code around you. Read the neighbouring module before writing a new one.
- Refer to the project's lead as "the chief designer" in documents, code comments, commit
  messages and pull request text, never by name.

## Commands

| Task | Command |
| --- | --- |
| Every check CI runs | `cargo xtask ci` |
| Part K of N of every check, as each Linux CI machine runs it (part 1 runs every check with its share of the tests) | `cargo xtask ci --shard K/N` |
| The "Bugs fixed" counts of a release's notes, or with `--list` every fix by kind with its labels, from closed bug issues saved as JSON pages (see [the release checklist](docs/releasing.md)) | `cargo xtask bug-notes [--list] <version> <after> <page.json>...` |
| Crate dependency rules only | `cargo xtask check-architecture` |
| External dependency licenses, advisories, duplicates and sources only | `cargo xtask check-dependencies` |
| Documentation links only, headings included | `cargo xtask check-links` |
| Every ported file has its row in `THIRD-PARTY-NOTICES.md` only | `cargo xtask check-notices` |
| Leftover merge-conflict markers only | `cargo xtask check-conflicts` |
| Example programs parse as Python only | `cargo xtask check-examples` |
| Roadmap only | `cargo xtask check-roadmap` |
| Licenses of the crates linked into a release, as the release workflow writes them | `cargo xtask crate-licenses <output>` |
| Build the Learn site, `docs/` as HTML, into `target/learn-site/html` (needs `mdbook`) | `cargo xtask learn-site` |
| Build and open the API docs | `cargo doc --workspace --no-deps --open` |
| Tests for one crate | `cargo test --package <crate>` |
| Ownership sweep only: every kind of value through every ownership site, under Valgrind | `cargo test --package driver --test build ownership` |
| Fuzz seeds as the nightly run does, after `cargo build --release --package driver --package runtime` (see [`crates/driver/tests/fuzz/README.md`](crates/driver/tests/fuzz/README.md)) | `python3 crates/driver/tests/fuzz/fuzz.py --seeds 0:20` |
| Every example of the book Baryon Basics, its Python and Rust comparisons included, after `cargo build --release --package driver --package runtime`; `--write` puts the real outputs in the pages | `python3 crates/driver/tests/basics/check.py [--write] [PAGE.md ...]` |
| Format | `cargo fmt --all` |
| Baseline benchmarks: build, verify, time | `cargo kernels` (see [`bench/README.md`](bench/README.md)) |
