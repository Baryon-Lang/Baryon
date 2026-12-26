# Bug hunts

A bug hunt is a deliberate search for bugs that no test covers yet: programs written, often by a
generator, to make the compiler, the runtime or a library give a wrong answer, crash, leak or
touch memory it does not own. Before 0.4.0, three hunts run in parallel found dozens of bugs
that every test had passed, memory-unsafe ones among them. Since then hunting is standard
process. The chief designer agreed to the four rules below, and to the two things to avoid, on
2026-12-08 (roadmap 0.11.3), and on 2026-12-14 replaced the targeted hunt after each risky
merge with a weekly full hunt (roadmap 0.11.5).

## The four rules

1. **Nightly fuzzing.** A scheduled CI job runs the hunters' generators against `main` every
   night, under Valgrind, the memory checker the
   [ownership sweep](../CONTRIBUTING.md#rule-5-tested) uses. It never runs on a pull request, so
   it never slows the merge gate. A failure names the generator and the seed, so one command
   reproduces it, and it is reported in one open issue, "Nightly fuzzing found failures"
   (roadmap 1.18.3). [Fuzzing](../crates/driver/tests/fuzz/README.md) lists the generators and
   says how to run them.

   A second nightly job looks for data races: two threads touching the same memory, one of them
   writing, with nothing ordering them. The checker's rules for `prange` are meant to make a
   race impossible, and this job finds where they fall short (roadmap 1.18.5). It runs the build
   tests of parallel code with every program under Valgrind's Helgrind, and reports a race in
   one open issue, "Nightly race check found races". See
   [The nightly race check](#the-nightly-race-check).
2. **A full hunt every week.** Every Saturday, the three hunts of rule 3 run against `main`
   as it stands. They aim at the seams the week's merges opened: where new code meets the
   features already there, such as generics, unions and optionals, `__del__`, `InOut` and
   `Owned` parameters, `Embed` fields, `prange` and `try`, and, for a library addition, the same
   calls in Baryon and in the library it follows, such as NumPy, SciPy or pandas, over ordinary,
   edge and random inputs. No hunt follows a single merge: Neon, the second agent
   ([`agent-lanes.md`](agent-lanes.md)), hunts `main` continuously between the weekly hunts.
3. **A full hunt before every release.** At feature freeze, three hunts run at once, one per
   lane:
   - **Compiler:** the checker, lowering, the backend and ownership.
   - **Numerics and runtime:** the numeric libraries against their references, and the runtime.
   - **Data and feature interactions:** `DataFrame`, file formats and strings, and features
     combined with one another.

   When the findings are fixed, the hunt runs again, and again after the next fixes, until a full
   pass finds nothing at all, of any severity (card 106, 2026-12-07). The tag waits for that clean
   pass. The [release checklist](releasing.md) holds this step.
4. **Review stays a gate.** The reviewer of a pull request checks the change against the rules
   and its own tests. Review does not hunt: a hunt needs hours and a fresh eye on the whole
   compiler, and a review that hunts stops being a gate anyone can predict.

## What to avoid

- **A hunter per pull request.** Most pull requests are small, and a hunt costs hours. The
  weekly hunt in rule 2 covers a week's merges at once.
- **Hunting code that has not merged.** A finding in a pull request that changes the next day is
  wasted, and its issue goes stale. The weekly hunt takes `main` as it stands, and the release
  hunt in rule 3 starts at feature freeze, once nothing new lands.

## How a hunt works

A hunter finds and confirms bugs; it does not fix them. For each bug it:

1. writes the smallest program that shows it, and runs it in a debug build and with `--release`,
   under Valgrind where memory is involved;
2. compares the result with Python, or with the library the code follows, where one exists;
3. files one GitHub issue, with the program, what it does, what it should do and the cause where
   the hunter found it, and the labels that
   [`agent-lanes.md`](agent-lanes.md#bug-labels) lists: `bug`, its kind, owner, release and who
   found it.

The fix threads take the issues from there. Each fix adds a test that fails without it, as
[rule 5](../CONTRIBUTING.md#rule-5-tested) requires, so a bug a hunt found stays found.

A generator that found a bug is worth keeping: once the fix merges, it joins the nightly job,
where it shows the bug stays fixed and keeps looking for its neighbours.

## The nightly race check

`.github/workflows/races.yml` runs every night against `main`. It builds the runtime with its
`race-check` feature and runs the build tests of parallel code (`prange` loops, accumulators,
the examples and the AstroBaryon `_many` functions) with `BARYON_RACE_CHECK` set to a
directory. The test harness then starts each program under Helgrind and writes one report per
program there; a report with any error fails the job, and so does a run that wrote no report,
since a check of nothing must not pass.

Two things make Helgrind's reports trustworthy:

- **The runtime's `race-check` feature.** The thread pool hands each loop's work between
  threads through locks, and an accumulator hands each chunk's copy on through an atomic
  counter. The standard library's locks on Linux wait on the kernel directly, and Helgrind sees
  neither them nor the counter, so it would report every hand-off as a race: millions of
  reports for a correct program. With the feature, the pool and the runtime's other locks, such
  as the registry of open files, use POSIX thread locks
  (`crates/runtime/src/parallel/pthread.rs`), each accumulator hand-off takes one, every write
  to standard output or standard error takes one, and Helgrind follows them all. The list of
  warnings a loop holds uses one too, taken once more before the list is freed, and the runtime
  asks what the processor can do before it starts the pool, since Helgrind does not follow the
  atomic values behind these two either. The slot that keeps the value of a `@cached_property`
  is filled under one, and a debug build asks the runtime whether it is filled, which takes the
  same lock. Ordinary builds never use the feature.
- **Fair scheduling.** Valgrind runs one thread at a time. Left to itself, the thread that
  starts a loop takes every chunk before a worker wakes, no two threads touch the same memory,
  and a race goes unseen. `--fair-sched=yes` makes the threads take turns.
- **A short suppressions file.** `crates/driver/tests/build/helgrind.supp` hides the reports
  that are not races in the program, each with the reason: today a wake-up glibc passes on from
  inside `pthread_cond_wait`, and a thread cut off holding a lock when another ends the process.
  A new entry needs the same: a reason the report is not a race.

To run it on a machine with Valgrind:

```text
mkdir /tmp/races
BARYON_RACE_CHECK=/tmp/races cargo test --package driver --test build -- parallel::
grep -L 'ERROR SUMMARY: 0 errors' /tmp/races/*.log
```

The last command lists the reports with errors. A report names the two threads' accesses, with
the line of the `.byn` program each comes from.
