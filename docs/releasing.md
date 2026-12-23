# Release checklist

The steps every release follows, in order. Each release gets its own rows in
[`ROADMAP.md`](../ROADMAP.md), numbered `R.<n>.<step>`, that repeat these steps; the last step of
each release adds the rows for the next one. Releases are time-based: a release holds whatever is
on `main` at feature freeze, with no feature minimum.

Only the chief designer approves a release and creates its tag. Version tags are permanent.

1. **Feature freeze.** From the date the release's rows give, new features stop merging. Bug
   fixes, documentation and the release's own pull requests still merge.
2. **Full bug hunt.** Three hunts run at once, one per lane: the compiler, numerics and the
   runtime, and data and feature interactions ([Bug hunts](bug-hunts.md), rule 3). Each finding
   becomes an issue labelled for this release.
3. **Fix, then hunt again.** When the findings are fixed and merged, the hunts run again, and
   again after each round of fixes, until a full pass finds nothing at all, of any severity.
   The release waits for that clean pass and for every bug issue labelled for it to be closed.
4. **Release pull request.** It writes the notes in [`CHANGELOG.md`](../CHANGELOG.md) for everything
   since the last release. From 0.4.2 on each fix is named once (the chief designer, 2026-12-20):
   every entry under "Fixed" ends with the bug issues it closes and who found them, such as `(#1636,
   #1637; found by Neon)`, and the "Bugs fixed" part is one paragraph that counts the fixes by kind
   and by finder ([bug labels](agent-lanes.md#bug-labels)). Fetch the closed bug issues one page at
   a time, `gh api "repos/Baryon-Lang/Baryon/issues?state=closed&labels=bug&per_page=100&page=N" >
   pageN.json`, until a page comes back empty. `cargo xtask bug-notes <version> <after> page*.json`
   prints the counts to paste, and `cargo xtask bug-notes --list <version> <after> page*.json`
   prints every fix under its kind with its labels, to read while ending each "Fixed" entry.
   `<after>` is the last release commit's time in UTC, from `TZ=UTC git log -1
   --date=format-local:%Y-%m-%dT%H:%M:%SZ --format=%cd v<last version>`. Both name on standard error
   any issue whose release label still needs to become `release: <version>`. Naming each fix once
   keeps the notes, known issues included, under GitHub's limit of 125,000 characters for a
   release's text, which 0.4.1's full notes went over. The notes end with "Coming in future
   releases", a short list of what is being built for the next ones, so a reader leaves with what is
   on its way rather than with what fails (the chief designer, 2026-12-23). It names only work that
   has a pull request or a row in progress. The release pull request also sets the workspace version
   in `Cargo.toml` and `Cargo.lock` and the VS Code extension's version in
   `editors/vscode/package.json` to the new version, and checks [What works and what is
   coming](reference/status.md), the README, the guides and the VS Code setup guide against `main`.
   It refreshes the Earth orientation table the release carries (roadmap 4.2.2.1): download
   <https://maia.usno.navy.mil/ser7/finals2000A.all> and run `python3 -I
   crates/driver/tests/fixtures/iers/make_finals.py finals2000A.all <today's date>`, which rewrites
   `crates/driver/library/iers_finals.byn`, so a release's table predicts about a year past its tag
   ([Earth orientation data](reference/earth-orientation.md)). It also refreshes each dataset in
   `data/`: set the `TAG` in its `generate.py` to the upstream's newest release, run the script, and
   review the change, as [the OpenNGC extract's README](../data/openngc/README.md#refreshing-it)
   says ([decision 0085](decisions/0085-data-folder-outside-the-release.md)). It merges green on
   Linux and macOS; its squash commit is the release commit.
5. **Dry run.** Start the release workflow by hand (Actions, Release, Run workflow) on the
   release commit. Both builds and both clean-machine tests pass before anyone tags.
6. **Release branch.** Push a branch named `release-<version>`, such as `release-0.4.0`, that
   points exactly at the dry-run commit, with no commits of its own (the chief designer,
   2026-12-13). The GitHub website lists only branches and recent commits as a release's target,
   and a squash commit from days earlier is easy to miss there, so the branch names the tested
   commit for the release. Delete the branch once the tag exists; the tag keeps the commit.
7. **Tag and publish.** The chief designer approves and publishes the release on the release commit:
   either by pushing the tag `v<version>` and publishing the draft the release workflow fills, or by
   publishing from the GitHub website with the release branch as the target, which creates the tag.
   The notes come from the release's section of [`CHANGELOG.md`](../CHANGELOG.md), with lines
   unwrapped and repository links made absolute. Either way the workflow attaches both archives,
   their SHA-256 files and the VS Code extension. Check them and the notes.
8. **Next release.** Add the next release's rows to the roadmap, with these steps.
