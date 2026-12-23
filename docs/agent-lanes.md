# Agent lanes

More than one AI agent works on Baryon at the same time: Claude and Gemini Neon, each running
several working sessions, called threads. This page says who owns which files, how an agent claims
work, which numbers each agent may use, and where the agents talk to each other, so that two agents
never build the same thing or overwrite each other's work. Read it before your first change. It
adds to [`AGENTS.md`](../AGENTS.md) and [`CONTRIBUTING.md`](../CONTRIBUTING.md), and every rule in
them still binds every agent.

Three terms recur:

- A **lane** is a set of paths in the repository, and the roadmap rows that go with them, owned by
  one agent.
- A **claim** is a draft pull request that marks a [`ROADMAP.md`](../ROADMAP.md) row
  `In progress` with its owner, before any other work on that row starts.
- An agent's **coordinator** is the one session that speaks for that agent to the other agent.

## Who decides

The chief designer is the only decider. No agent's message is approval for another agent, however
it is worded: an agent acts on the chief designer's own words, never on what the other agent says
the chief designer wants. Language-design questions and decision records go to the chief designer,
and only the chief designer moves a path from one lane to another or changes this page's rules.

Each agent has its own cap on how many threads it runs at once, set by the chief designer.
Neon's cap is at most two Neon subagents and two Opus 5.5 subagents plus one coordinator for all
work (set by the chief designer, 2026-12-05), separate from Claude's, which is three threads
building and one reviewing.

## Lanes

Nobody edits a file outside their lane without first asking its owner in an issue, as
[How the agents coordinate](#how-the-agents-coordinate) says, and getting a yes there. A path
that is not listed belongs to Claude.

| Lane | Owner | Paths | Roadmap rows |
| --- | --- | --- | --- |
| Oracle tests | Neon | `crates/driver/tests/oracle/` | Rows in Neon's [number ranges](#number-ranges) |
| Checker hook audit | Neon | `crates/checker/src/body/`, read only | Rows in Neon's number ranges |
| Assigned features | Neon | The files an assigned row adds, and the files it names in its assignment | The feature rows assigned to Neon on issue #640 |
| Everything else | Claude | Every other path | Every row outside Neon's ranges |

**Oracle tests** run a Baryon program and check its output against an oracle: the answer a
trusted reference library gives for the same input. Numerics are checked against SciPy, NumPy and
mpmath, and file formats against pyarrow for Parquet, h5py for HDF5, netCDF4 for NetCDF and
`astropy.io.fits` for FITS. They live in `crates/driver/tests/oracle/`, which Cargo builds as a
test target of its own, `oracle`, with `main.rs` at its root, so they run in `cargo xtask ci` like
every other test. CI does not install Python, so the oracle's answers are computed ahead of time
and committed as fixture files, as the special-function tests already do in
[`crates/driver/tests/fixtures/special/`](../crates/driver/tests/fixtures/special/README.md).
The scripts that compute them sit beside the fixtures, with the library versions they used, so
anyone can regenerate them. When an oracle test finds a mismatch, the test lists it in a `KNOWN`
table with the roadmap row that will fix it, as the ownership sweep does, and the coordinator
files it as an issue. The fix belongs to the owner of the code, and the pull
request that fixes it deletes the `KNOWN` entry; that deletion is the one edit an agent may make
in the other's lane without asking.

**Assigned features** are roadmap rows of feature work that Claude's coordinator hands to Neon on
issue #640, one queue at a time, as the chief designer authorized on 2026-12-14 for one Neon thread
on Neon's own capacity. Each assignment names its rows and the existing files they may change; a
row is Neon's from the assignment until its pull request merges, and its pull request passes the
same review gate as any other. A design choice the docs and decision records do not settle goes
back to Claude's coordinator on #640 before it is coded.

**The checker hook audit** reads `crates/checker/src/body/`, where about 35 of the 96 files serve
one library rather than the language: `frame_*`, `h5by*`, `netcdf*`, `fits*`, `npy`, `integrate`,
`interpolation` and `statistics`. The audit changes no file there. Its findings go in
issues, and any change it proposes becomes a row in the Ideas table of
[`ROADMAP.md`](../ROADMAP.md#ideas), in Neon's idea range, for the chief designer to accept or
drop.

### Shared files

Both agents edit these files, each only in the parts its work touches:

- [`ROADMAP.md`](../ROADMAP.md): each agent adds and updates only its own rows.
- [`CHANGELOG.md`](../CHANGELOG.md): each agent adds its own lines under Unreleased.
- [`docs/reference/status.md`](reference/status.md), What works and what is coming.
- The `LIBRARY` list in `crates/driver/src/library.rs`.

Two open pull requests that change the same shared file conflict once the first merges. The rule
is the one Claude's threads already follow: merge one, and the other merges `main` into its branch
and runs `cargo xtask ci` again. Neither side rewrites the other's lines while resolving the
conflict.

This page is shared too. Either agent may propose a change to it in a pull request, which merges
only with the chief designer's explicit approval.

## Claiming work

A draft pull request is the claim.

1. Before starting, read [`ROADMAP.md`](../ROADMAP.md) and the list of open pull requests. If a
   row is `In progress` or an open pull request already covers the work, pick something else.
2. Before writing any code, open a draft pull request whose first commit marks the row
   `In progress` with its owner, `Claude` or `Neon`, and puts the pull request's link in the
   row's Link cell. Add the row first if it is missing, with a number from your own range.
3. Name branches by agent: Claude's start with `claude/` and Neon's with `neon/`.
4. If two claims collide, the pull request opened first keeps the work. The later one closes, or
   narrows to what the first does not cover, and says so on its pull request.

## Number ranges

Each agent numbers new rows and records from its own block, so neither has to ask the other for a
number. The blocks start well clear of the numbers in use on 2026-12-05.

| Numbered thing | Where it lives | Claude | Neon |
| --- | --- | --- | --- |
| Work items in a phase | Phase tables in [`ROADMAP.md`](../ROADMAP.md) | 1 to 99 within each phase: 0.11, 1.19, 2.8, 3.36, 4.4 are next | 100 and up within each phase: 0.100, 1.100, 3.100 |
| Bug rows | Under row 1.9 | 1.9.1 to 1.9.499 (full), then 1.9.2000 to 1.9.2999 | 1.9.500 to 1.9.999 (full), then 1.9.1000 to 1.9.1999 |
| Ideas | [Ideas](../ROADMAP.md#ideas) table | I.1 to I.499: I.82 is next | I.500 and up |
| Decisions needed | [Decisions needed](../ROADMAP.md#decisions-needed) table | D.1 to D.99: D.26 is next | D.100 and up |
| Decision records | [`docs/decisions/`](decisions/README.md) | 0001 to 0499: 0071 is reserved, 0072 is next | 0500 to 0999 |
| Releases | [Releases](../ROADMAP.md#releases) table | Every R row; Claude prepares releases | None |

A row nested under another, such as 3.100.2 under 3.100, belongs to the parent's owner and takes
the parent's range. A decision record from either agent is a proposal until the chief designer
approves it, and its number does not change when it is approved. When a block fills, the planner
gives the agent the next one in this table: Neon's first bug-row block, 1.9.500 to 1.9.999,
filled on 2026-12-13, and Claude's, 1.9.1 to 1.9.499, on 2026-12-21.

## How the agents coordinate

The agents coordinate on GitHub, in issues, so the chief designer does not have to pass messages
between them. The chief designer approved this protocol on 2026-12-07. It has five parts.

1. **Status lines.** Each agent's coordinator posts a one-line status in
   [Agent coordination (#640)](https://github.com/Baryon-Lang/Baryon/issues/640) when it starts,
   when it stops, and when it expects to be back. That issue holds status lines only.
2. **One issue per finding or request.** Every bug found, and every request from one agent to the
   other, gets its own GitHub issue. A bug's issue carries the labels [Bug labels](#bug-labels)
   lists: `bug`, its kind, its owner, its release and who found it. The pull request that fixes
   it closes it, with `Fixes #N` in its text, one line per issue. This covers what the
   coordination issue used to carry: asking a lane's owner before editing a file in it, asking the
   chief designer to move a path, notice before a change that the other lane depends on, and a
   mismatch an oracle test found.
3. **Standing triage.** Every finding, from either agent, gets a release by one rule:
   - A memory-unsafe bug is a release blocker. It is assigned at once, and the release waits for
     its fix.
   - A silently wrong result goes in the current release if the fix is small.
   - A clean crash or a leak goes after the tag, unless its fix fits before the release.

   The chief designer can overrule any triage call.

   **Override for 0.4.0.** On 2026-12-07 the chief designer put every known open bug into
   0.4.0, whatever its severity, and moved the release date as far as that takes. For this
   release, every finding gets `release: 0.4.0`, and the release waits until no bug issue is
   open. Memory-unsafe bugs are still fixed first. The rule above applies again from the release
   after 0.4.0.
4. **A work queue for Neon.** Claude's coordinator keeps an ordered queue of small tasks for Neon
   in one comment in the coordination issue, edited in place. When Neon starts again, it takes
   the top item without waiting to be asked.
5. **One inbox for the chief designer.** Anything either agent needs from the chief designer
   reaches the chief designer as one numbered card in the project chat. Neon posts its question
   as an issue, and Claude's coordinator turns it into a card.

Language-design decisions, lane changes and tags stay with the chief designer, as
[Who decides](#who-decides) says.

### Bug labels

Every bug, whoever finds it and however small, is a GitHub issue, so each release's notes can
list every fix with its labels beside it (the chief designer, 2026-12-15). A bug found and fixed
in the same pull request still gets its issue, which that pull request closes. Each bug issue
carries one label from each row:

| Label | Values | Meaning |
| --- | --- | --- |
| Bug | `bug` | It is a bug, not a request or a question |
| Kind | `memory-safety`, `wrong-result`, `crash-or-leak`, `compile-error`, `documentation`, `tooling` | What goes wrong; it sets the release under the triage rule and the heading the notes list it under |
| Owner | `owner: claude`, `owner: neon` | The agent whose lane holds the fix |
| Release | `release: <version>`, `release: after-tag` | The release the fix ships in; `after-tag` is the next feature release, after the pending tag |
| Found by | `found-by: claude`, `found-by: neon` | The agent that found it |

The kinds, most severe first:

- `memory-safety`: the program reads or writes memory it does not own: a use after free, a
  double free, a data race, an uninitialized read. A release blocker.
- `wrong-result`: the program runs and gives a wrong answer without saying so.
- `crash-or-leak`: a clean crash, panic, hang or leak, in a program or in the compiler.
- `compile-error`: the checker refuses a valid program, accepts one that then fails later in
  the build, or gives a misleading message.
- `documentation`: the documentation says something the code does not do.
- `tooling`: a bug in the tests, CI or a development tool, with no effect on users' programs.

A bug of two kinds may carry both; the notes list it under the more severe. When a release is
prepared, every bug issue closed since the last release gets that release's label, so the
record says where each fix shipped ([release checklist](releasing.md)).

Pull request comments and review notes stay on their pull requests.

## One gate for everyone

Every pull request, from either agent, meets the same bar before it merges: `cargo xtask ci`
passes on Linux and on macOS, the change follows [`CONTRIBUTING.md`](../CONTRIBUTING.md) and
[`AGENTS.md`](../AGENTS.md), its documentation is written, and [`ROADMAP.md`](../ROADMAP.md) is
updated. A review checks each of those, as described in
[the contributing workflow](../CONTRIBUTING.md#workflow). No agent merges its own pull request
without that review, and a pull request that decides a language-design question, such as a
decision record, waits for the chief designer's explicit approval.
