# 0085. A top-level `data/` folder holds downloadable data that is not in the release

Status: Proposed
Date: 2026-12-09
Roadmap: 4.2.4.4

## Context

The chief designer chose OpenNGC as the AstroBaryon prototype's small catalog on 2026-12-08
([0.5.0 plan, question 3](../design/astrobaryon-0.5.0-plan.md#q3-which-small-catalog-and-under-which-licence)):
an extract of NGC, IC and Messier objects with their other names, kept in a data folder in the
repository, outside the release archive, under its own CC-BY-SA-4.0 licence, with the script
that builds it, and with an exception to [rule 6](../../CONTRIBUTING.md#rule-6-few-dependencies)
for that folder. CC-BY-SA-4.0 is share-alike, so the data cannot be compiled into Baryon,
whose code is Apache-2.0 or MIT.

The repository layout in the [README](../../README.md#repository-layout) is fixed, and a new
top-level folder needs a decision record (rule 4). Data inside `crates/` would read as compiled
code, and next to the standard library it invites someone to compile it in, which would put it
in the release archive; `docs/` is documentation, which the Learn site and the link checker
walk.

## Decision

1. **`data/` holds third-party data a user downloads from the repository** and points Baryon
   at. It is never compiled into Baryon and never packed into the release archive. The release
   workflow copies only the files it names, so this needs no change to it.
2. **One dataset per subfolder, under its own licence.** Each carries its licence word for
   word, the upstream's attribution, a `README.md` that says what was changed from the
   upstream and how to use it, and a `generate.py` that rebuilds the files from a pinned
   upstream release.
3. **Rule 6's exception.** A dataset in `data/` may be under a licence that is not compatible
   with Apache-2.0 and MIT, such as CC-BY-SA-4.0, when that licence allows redistribution,
   commercial use included. Baryon's code never includes it, and it is still listed in
   [`THIRD-PARTY-NOTICES.md`](../../THIRD-PARTY-NOTICES.md).
4. **Refreshed before each release.** A step of the [release checklist](../releasing.md) runs
   each `generate.py` with the newest upstream release.
5. **Small.** Each dataset stays under 5 MB, since git keeps every version. Bigger data is
   linked to its official download page, not hosted.
6. **Checked as the rest is.** CI checks the folder's Markdown links and conflict markers, as
   everywhere, and a build test reads each dataset with the column map Baryon gives it, so the
   two cannot drift apart.

The first dataset is `data/openngc/`: `openngc.tsv`, 13,374 objects from OpenNGC `v20260501`
in 452 KB, which `Catalogs.add_openngc(path)` searches after every other catalog
([Star catalogs](../reference/catalogs.md#the-openngc-extract)).

## Consequences

- A user who wants the small catalog downloads it from the repository and names its path;
  the release archive alone does not find `M31`. The configuration file (roadmap 4.2.13.1) and
  `SkyCoord.from_name` (roadmap 4.2.4.2) will name the path once instead of in each program.
- A share-alike licence stays confined to its folder, so Baryon's own licences are unchanged.
- Every dataset adds its size to every clone, which the 5 MB limit keeps small.
