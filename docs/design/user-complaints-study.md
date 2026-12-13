# What users complain about in AstroPy, Photutils and GIMP

Roadmap row 4.10. The chief designer asked on 2026-12-09 to read what users complain about in
AstroPy, GIMP and Photutils and decide whether Baryon's versions should improve on those points,
"or if they are even worth it", adding: "If there's nothing worth doing then there's nothing
worth doing, don't recommend something for the sake of recommendation."

This study is the answer. For each tool it lists the complaints that recur, with their sources,
and gives each one of four verdicts:

- **Solved by design**: Baryon's version removes the cause for free, because it is compiled, has
  static types, checks units at compile time ([decision 0078](../decisions/0078-units-syntax.md)),
  frees memory when its owner goes out of scope, and has no Python import step or packaging.
- **Already planned**: a row of the plan already does what the users ask for.
- **Worth doing**: a change not yet planned, with its cost.
- **Not worth doing**: with the reason.

The plans this study checks against are the [AstroBaryon roadmap](astrobaryon-roadmap.md), the
[AstroBaryon 0.5.0 plan](astrobaryon-0.5.0-plan.md), the [Photutils plan](photutils-roadmap.md)
and the [image library and editor plan](image-editing-roadmap.md).

## The answer in short

Most of what users complain about is the price of Python: per-call overhead on small inputs,
memory that is not freed, slow imports and broken installs. Baryon's versions pay none of it, so
those complaints need no work. Most of the rest are about features the plans already include, or
about upstream behaviour that Baryon keeps on purpose because it keeps the original's names and
results.

That leaves two changes worth asking about, both cheap, and two internal notes:

| Tool | Proposal | Kind | Cost |
| --- | --- | --- | --- |
| AstroBaryon | Never download Earth orientation tables on its own, once downloads exist | Decided by the chief designer, card 146 ([question 1](#question-1-earth-orientation-downloads)) | None: less code than AstroPy's behaviour |
| Editor | A second shortcut set for users coming from Photoshop or Krita, switched in Preferences, with GIMP's set the default | Decided by the chief designer: yes ([question 2](#question-2-a-second-shortcut-set-in-the-editor)) | About one week inside 4.8.27 (estimate) |
| AstroBaryon | ERFA's status messages say what went wrong and how to fix it, in plain words, under [decision 0082](../decisions/0082-warnings.md) | Internal: message wording | Nothing beyond writing the messages |
| Photutils-Baryon | Fit a group of stars as one parameter vector over one model, with buffers reused between groups | Internal: no name or result changes | None beyond the planned row 4.7 work |

Nothing else found is worth changing, for the reasons below.

## How the complaints were found

- **AstroPy and Photutils**: their GitHub issue trackers, read through GitHub's search API on
  2026-12-09, sorted by thumbs-up reactions and by comment count, plus searches for slow,
  memory, install and import errors. Issue numbers are cited so each can be checked; comment
  counts are as of that date. Also the AstroPy mailing list, the OpenAstronomy forum, and the
  Astropy community engagement report (Organizational Mycology, 2024-02-03).
- **GIMP**: published reviews of GIMP 3.0 (Creative Bloq, 2024-12-16 and 2025-07-20; Tedium,
  2024-01-22), the gimp-user mailing list, GIMP's own development roadmap (which lists the
  features users have asked for longest), and single GitLab issues. GitLab's issue API was not
  reachable from the study's machine, so GIMP's issues could not be ranked by votes; the GIMP
  section rests on reviews and mailing lists more than on vote counts. No GIMP source code was
  read, as the [clean-room rule](image-editing-roadmap.md) requires.
- **Measurements**: AstroPy 8.0.2, Photutils 3.1.1, NumPy 2.5.5 and CPython 3.13.18 on a 4-core
  Intel Xeon at 2.1 GHz, installed from PyPI. Each import time is the best of five fresh
  processes; a bare Python start took 0.02 s.

A complaint that rests on one post says so. A tracker skews towards developers and towards
people who hit a bug; users who left without writing are not counted anywhere.

## AstroPy

### Complaints and verdicts

**Units make small calculations slow. Solved by design.** The first complaint people meet: a
2015 mailing list thread "Using quantities is slow", issues #7438 and #10396 ("quantity
comparison to 0 is incredibly expensive"), #7546, and a page of performance tips in AstroPy's
own units documentation. Measured: adding two scalar `Quantity` values takes 7.4 µs and
`a * b + a * a` takes 56.5 µs, against about 40 ns for the same on plain floats in a Python
lambda, a factor of 200 to 1,400. Baryon checks units at compile time and erases them
([decision 0059](../decisions/0059-units-compile-time-first.md)), so a quantity costs what a
float costs. Issue #15808 (type stubs for the generated unit objects) asks for what Baryon's
static types give anyway.

**One coordinate at a time is slow. Solved by design.** Issue #3323 ("Iterating over a
SkyCoord object is very slow", 56 comments), #7030, and the performance pages for coordinates
and time. Measured: transforming one `SkyCoord` from ICRS to Galactic takes 950 µs; a million at
once take 0.37 s, or 0.37 µs each. The 2,500-fold gap is Python's overhead per call. Baryon
compiles the transform, so a loop over coordinates costs about what the array call costs, and
users no longer have to restructure code into arrays to make it fast.

**Earth orientation downloads fail. Solved for 0.5.0; question 1 decided.** Issue #8793
("download_file and flaky server (was: Trouble opening IERS table)", 38 comments), #14756
("Consider making iers.Conf.auto_max_age longer and bundling IERS-A with astropy", 36 comments,
open), mailing list threads "IERS issue again" (2020-11) and "Bad time file being downloaded"
(2022-03), and an OpenAstronomy thread on keeping local copies of downloaded files. The cause:
AstroPy fetches a fresh table during a time conversion when its copy is older than 30 days, so a
computation can fail on a cluster node with no network or a server that is down. AstroPy has
since bundled a copy in a separate package (`astropy-iers-data`), but still downloads when that
copy is stale. Baryon's 0.5.0 plan ships the table with the release and lets the user name their
own file, with no networking at all. Row 4.2.2 said the table would be "kept current through the
download cache" once that cache (3.30) exists, which would have brought the complaint back; the
chief designer decided on [question 1](#question-1-earth-orientation-downloads) that tables
refresh only when the user asks, and row 4.2.2 now says so.

**ERFA's warnings mean nothing to users. Worth doing, free.** The most up-voted AstroPy issue,
#9603 (12 thumbs up, 20 comments, open since 2019-11-13): a user who sees
`ERFA function "utctai" yielded 3 of "dubious year (Note 3)"` cannot tell what went wrong or how
to fix it; 17 issues in the tracker mention "dubious year".
[Decision 0082](../decisions/0082-warnings.md) (accepted 2026-12-09) gives Baryon's ports a
warning with a message, issued once per call with counts. When the ERFA and time rows adopt
it, the message should say in plain words what the status means and what to do: for example,
that UTC is not defined for dates after the last leap second in the bundled table, so the result
assumes no further leap seconds. This changes no name and no result, only the text, so it is a
note for the rows that write those messages, not a question.

**Import is slow. Solved by design; small anyway.** Issue #4598 ("importing astropy takes very
long", 52 comments, closed 2016), #9555, and #13821 ("Adopt Lazy Loading", open). Measured
today: `import astropy.units` 0.41 s, `astropy.time` 0.41 s, `astropy.coordinates` 0.67 s,
`astropy.io.fits` 0.44 s. The complaint is real but now matters mostly for short scripts and
for pipelines that start thousands of processes. A Baryon program has no import step.

**Tables are slow for some operations. Partly solved by design; the rest not worth doing.**
#7399 (`Table.read` ten times slower than `Table(fits.getdata(...))`, 43 comments), #6253
(arithmetic on columns), #3334 (`ascii.read` stalls on large files), #9212 (no efficient way to
add many rows). Reading and column arithmetic are Python overhead, which Baryon's compiled
DataFrame ([decision 0045](../decisions/0045-dataframe.md)) does not have. Adding rows one at a
time is slow in any column store, Baryon's included, because each column grows separately; the
fix is to build columns first, which row 4.2.6's documentation should show. No change.

**Memory is not returned, files stay open. Solved by design.** #9096 ("astropy.io.fits not
returning memory", 31 comments), #8479 (modeling memory leak with large arrays, 29 comments),
#7404 (files stay open on Windows despite `with`, 45 comments, open). Baryon frees a value and
closes a file when its owner goes out of scope, with no garbage collector holding references.
Windows is a later platform, but the cause does not carry over.

**WCSLIB is not safe across threads. Solved by design.** #16245 (38 comments). Row 3.32 writes
WCS natively in Baryon, which has no global mutable state ([CONTRIBUTING](../../CONTRIBUTING.md),
rule 1), so two threads can use two WCS objects at once.

**Missing values in `Time`. Already decided.** #6509 ("Scalar missing / invalid values and NaN
handling for astropy.time.Time", 60 comments, open since 2017). Question D.21 settled one form
of missing value for all arrays and tables, an optional element type with a validity bitmap, and
row 4.2.6 lists time columns with missing values.

**Units in a DataFrame. Already planned.** #19350 ("Native support for Quantity objects in
Pandas Series/DataFrame", 35 comments, open, 2026). Row 4.2.6 plans table columns with units on
Baryon's own DataFrame.

**No documented way to get fit uncertainties. Worth doing, free, within the plan.** #7202 (8
thumbs up, open since 2018) and an OpenAstronomy thread (2021-12) in which a maintainer calls
the feature undocumented: `LinearLSQFitter` and `LevMarLSQFitter` give `cov_matrix`, and each
parameter its `.std`, when the fitter is made with `calc_uncertainties=True`. AstroPy has the
feature; users cannot find it. Row 4.2.7 maps those names anyway, and the AstroBaryon
documentation rules require a reference entry and a worked example for each, so the reference
should show them on the fitting page. No new row.

**No convenient way to build a WCS. Not worth doing.** #12830 ("Add a better API for
constructing WCS objects", 5 thumbs up, 3 comments). A new constructor would be a name AstroPy
does not have, under a promise to map AstroPy's names
([decision 0039](../decisions/0039-astrobaryon-keeps-astropy-names.md)), for a complaint with
little weight. Revisit if AstroPy adds one.

**Requests about AstroPy's packaging, build and community. Not Baryon's concern.** Making SciPy
a required dependency (#12448, 62 comments), test files in wheels (#16152), the build system
(#17760), config and cache directories (#10738, #9970 on NFS), free-threaded CPython (#16916),
documentation search returning forks (#17007). The community report's findings (split forums,
hard to start contributing) are about the project, not the library. None carries over.

### Proposed changes

- [Question 1](#question-1-earth-orientation-downloads): Earth orientation tables are never
  downloaded behind the user's back.
- Internal: ERFA and time messages written in plain words under decision 0082.
- Documentation inside rows already planned: fit uncertainties (4.2.7), building tables by
  column (4.2.6).

## Photutils

### Complaints and verdicts

**PSF photometry is slow and runs out of memory. Solved by design, plus one internal note.**
The clearest complaint in the tracker, raised for nine years:

| Issue | Date | What the user hit |
| --- | --- | --- |
| #631 | 2017-12 | About 900 stars took 10 minutes; IRAF's `allstar` did them in seconds (26 comments) |
| #1217 | 2021-05 | Excessive resource use in PSF photometry |
| #1399 | 2022-08 | Performance question, PSF photometry |
| #1580 | 2023-07 | Out of memory after about 11,400 of 100,000 to 590,000 sources, at 2 to 30 sources a second (25 comments) |
| #1706 | 2024-02 | `IterativePSFPhotometry` memory from a deep copy |
| #1808 | 2024-07 | Excessive memory with source grouping (11 comments) |
| OpenAstronomy forum | 2022-01 | 5,000 stars took 2 hours; four processes exhausted 64 GB |

Measured on Photutils 3.1.1: fitting 500 and 2,000 isolated stars on a 2000×2000 image with a
5×5 fit box takes 2.4 ms per star, whatever the count. A 3-parameter fit over 25 pixels is a few
thousand floating-point operations per iteration, so nearly all of the 2.4 ms is Python and
`astropy.modeling` overhead (an estimate: Baryon's version is not built yet to time). The
compiled port removes that, and memory is freed per group by ownership. The memory blow-ups with
grouping come from building a compound model per group. Baryon's row 4.7 work should fit a group
as one parameter vector over one model and reuse its buffers between groups; this changes no
name and no result, so it is an internal note, not a question.

Isophote fitting (#802, #855, #1168, all "slow") and deblending (#1643, large memory footprint)
are the same story.

**Installing and importing fail. Solved by design.** Eight issues with 5 to 25 comments each:
#1149 (binary incompatibility with NumPy, 25), #964 (cannot import in Google Colab, 19), #1225
and #349 (compiled module missing, 13 and 12), #1123 (conda install fails, 12), #1021 (10), #1487
and #1396. A Baryon library is compiled with the program by the same compiler; there is no binary
to mismatch.

**ePSF building and isophote fits give poor results or fail. Not worth doing.** #969 (ePSF
gets worse at each iteration, 13 comments), #1066, #951 (20), #2076 (normalising an undersampled
PSF, 9), #920 ("No meaningful fit was possible", 12), #814, #1069, #1222. Most were answered as
how to use the method, and the method is the published one. Photutils-Baryon is checked against
Photutils 3.1.1's results ([plan](photutils-roadmap.md#validation-against-photutils)); changing the
algorithms would break that check for a gain no one has measured. The worked examples in row
4.7's documentation should cover the cases these issues asked about.

**The API changes under users. Not worth doing anything new.** Photutils has rewritten its PSF
classes and renamed models across releases; 3.1.0 removed `DEFAULT_COLUMNS` without a
deprecation period and 3.1.1 restored it; #2416 asks that deprecation warnings at least name the
package. Photutils-Baryon starts from 3.1.1's names without any deprecated ones, and
[decision 0082](../decisions/0082-warnings.md) makes Baryon's own deprecations compile-time
messages that name the caller's line. Whether to follow future Photutils renames is a question
for when one happens.

**Results differ from SExtractor. Not worth doing.** #1411 (8 comments). The two programs use
different methods by design; Photutils-Baryon matches Photutils.

**Output tables lack units. Solved once units exist.** #1403, #1970. The plan uses plain arrays
until AstroBaryon's units land, then units are part of the column type.

### Proposed changes

- Internal: group fits as one parameter vector with reused buffers (row 4.7's PSF work).
- Nothing that changes a name or a result.

## GIMP

### Complaints and verdicts

**The interface is hard to learn, and its shortcuts are not the ones other editors use. Worth
doing in part: question 2.** Every review read makes this its first point. Creative Bloq's GIMP
3.0 review (2024-12-16) lists "needlessly poor ergonomics" and a steep learning curve, and notes
that B does not pick the brush and C does not pick the crop tool as in Photoshop or Krita.
Tedium (2024-01-22) calls the interface "buried in decades of cruft". GitLab issue #4711 asks for
an option to switch GIMP's shortcuts to Photoshop's, pointing to Krita, which has one, and to
PhotoGIMP, a community fork made to fill the gap. A 2018 how-to (Linux Uprising) tells users to
replace GIMP's `menurc` file with one from a third-party project to get Photoshop's shortcuts.

The editor plan says "a GIMP user finds what they know: the same menus in the same places, the
same tools with the same single-key shortcuts" ([plan](image-editing-roadmap.md)). That is right
for GIMP's users, and it also copies the complaint. Redesigning the menus would cost GIMP's users
what they know and would make the editor a different program from the one the plan validates.
A second shortcut set costs little: shortcuts are a table that row 4.8.27 already builds.
That is [question 2](#question-2-a-second-shortcut-set-in-the-editor).

**Save writes only XCF; other formats need Export. Not worth doing.** The change in GIMP 2.8
drew mailing list threads titled "HATE the new save vs. export behavior" (2012-05) and "Save
Export Complaints" (2012-09), and reviews still raise it in 2024 and 2025. GIMP split the
commands so that a layered image is never silently flattened into a JPEG. The split protects
work, GIMP's users have learned it over fourteen years, and the transition guide (4.8.35) is
written for them. Keep it.

**Large images and big brushes are slow; no GPU for filters. Solved by design, GPU later.**
GitLab #4465 (dodge and burn with a 1,000-pixel brush takes seconds on a 6,700-pixel image, on a
Ryzen 3700X) and Creative Bloq's note that heavy operations take seconds where Photoshop's are
immediate. Baryon's library is compiled and works on tiles in parallel (row 4.8.3); the canvas is
GPU-drawn (4.8.28). Filters on the GPU wait for 4.5, after native work, by the project's order.

**Non-destructive editing, adjustment layers, linked and vector layers. Already planned.** The
longest-standing requests; GIMP 3.0 added non-destructive filters, and 3.2 added link and vector
layers. Rows 4.8.3 (the operation graph and non-destructive filters), 4.8.12 (layers and layer
effects), 4.8.14 (vector layers) and 4.8.33 (the non-destructive filter stack) cover them.

**Plug-ins and scripts broke in GIMP 3. Solved by design.** Python 2's end left GIMP 2.10's
Python plug-ins unloadable on newer systems (GitLab #8340); GIMP 3 changed Script-Fu and the
plug-in API enough to need porting guides. In Baryon a script is a Baryon program calling the
library, compiled with it, so a changed name is a compile error at the caller's line, and
deprecations warn at compile time first ([decision 0082](../decisions/0082-warnings.md)).

**HiDPI screens. Already planned.** Tedium reports years of trouble on a HiDPI laptop. Row
4.8.29 lists high-DPI.

**CMYK is limited. Not worth doing beyond the plan.** Creative Bloq lists it; GIMP's roadmap
targets CMYK pixel storage for 3.4 and spot colours with no date. Row 4.8.2 converts to and from
CMYK. Full CMYK storage and spot colours serve print production, which is far from Baryon's
mission in science and data, and would add a fourth pixel model to every filter.

**The healing tool is weak; no content-aware fill. Not worth doing.** One review (Creative Bloq,
2025-07-20). Row 4.8.17 builds GIMP's heal tool. Content-aware fill is a plug-in outside GIMP,
and in scientific images it invents data, which the image's users must not do quietly.

**The file dialog is poor. Not worth doing now.** One review (Creative Bloq, 2025-07-20): no
box to paste a path, little navigation. The dialog belongs to the toolkit, not to GIMP; row
4.8.34 decides it with the platform work of 4.6, and the evidence is one post.

**Not Baryon's concern.** The name, the release pace, a weaker Windows build (Windows is a later
platform), PSD files that open with errors (row 4.8.23 is checked against reference files).

### Proposed changes

- [Question 2](#question-2-a-second-shortcut-set-in-the-editor): a second, switchable shortcut
  set.
- Nothing else.

## Questions for the chief designer

Each question changes what a user sees, so it is the chief designer's to answer. Until then the
plans stay as they are; no row is added.

### Question 1: Earth orientation downloads

**Decided (the chief designer, card 146, 2026-12-09): option 1, only when the user asks.**
Conversions never fetch a table on their own; one call or command refreshes it, and a stale
table warns under decision 0082.

Once AstroBaryon can download files (row 3.30, after 0.5.0), should time conversions fetch a
newer Earth orientation table on their own when the copy is old, as AstroPy does?

1. **No: only when the user asks (recommended).** Conversions use the bundled table or the
   user's own file. A call or command refreshes the table, and a stale table is reported under
   decision 0082. Why: the downloads behind AstroPy's most-discussed failures (#8793, #14756,
   two mailing list threads) never happen, results do not change because a server answered,
   and the code is smaller.
2. **Yes, as AstroPy does.** Why not: brings back the failure on machines with no network and
   makes a result depend on when it ran. Its gain, fresher tables for recent dates, the user
   gets with one refresh call.

### Question 2: a second shortcut set in the editor

**Decided by the chief designer on 2026-12-09 (card 147): option 1, "Yes, GIMP's keys stay
default".** Row 4.8.27 carries the second set.

Should the editor offer, beside GIMP's shortcuts, a second set that matches the single-key
shortcuts most other editors use, switched in Preferences?

1. **Yes, GIMP's set stays the default (recommended).** About one week inside row 4.8.27.
   Why: the complaint is in every review read and in GIMP's own tracker, users already patch
   GIMP by hand to get it, and GIMP's users see no change.
2. **No, GIMP's shortcuts only.** Why not: keeps the one complaint that costs the least to
   answer.
3. **Make the other editors' shortcuts the default.** Why not: breaks the plan's promise to
   GIMP's users, and the transition guide and validation tasks assume GIMP's keys.

## Sources

- AstroPy issues: <https://github.com/astropy/astropy/issues>, numbers as cited.
- Photutils issues: <https://github.com/astropy/photutils/issues>, numbers as cited.
- AstroPy mailing list, "Using quantities is slow" (2015-08):
  <https://mail.python.org/pipermail/astropy/2015-August/003589.html>; "IERS issue again"
  (2020-11): <https://mail.python.org/pipermail/astropy/2020-November/004824.html>; "Bad time
  file being downloaded" (2022-03):
  <https://www.python.org/pipermail/astropy/2022-March/005035.html>.
- OpenAstronomy forum: fit uncertainties (2021-12),
  <https://community.openastronomy.org/t/is-it-possible-to-get-the-cor-variance-matrix-or-std-of-fitting-parameters/232>;
  PSF photometry memory (2022-01),
  <https://community.openastronomy.org/t/psf-photometry-that-doesnt-gobble-up-all-available-memory/253>;
  local copies of downloads,
  <https://community.openastronomy.org/t/how-can-i-locally-backup-downloaded-data-files/1192>.
- Astropy community engagement report, executive summary (2024-02-03):
  <https://astropy-report.orgmycology.com/exec-summary/>.
- Creative Bloq, GIMP 3.0 review (2024-12-16):
  <https://www.creativebloq.com/photography/photo-editing-software/gimp-3-0-review-20-years-on-from-2-0-has-gimp-kept-up-with-the-times>;
  GIMP 3.0 final, via Yahoo Tech (2025-07-20):
  <https://tech.yahoo.com/apps/articles/honest-experience-gimp-3-0-060000501.html>.
- Tedium, GIMP critique (2024-01-22): <https://tedium.co/2024/01/22/gimp-image-editor-critique/>.
- GIMP development roadmap: <https://developer.gimp.org/core/roadmap/>; GIMP 3.2 release notes:
  <https://gimp.org/release-notes/gimp-3.2.html>.
- gimp-user mailing list, "HATE the new save vs. export behavior" (2012-05):
  <https://mail.gnome.org/archives/gimp-user-list/2012-May/msg00009.html>; "Save Export
  Complaints" (2012-09):
  <https://lists.gnome.org/archives/gimp-user-list/2012-September/msg00121.html>.
- GIMP GitLab issues #4465, #4711 and #8340: <https://gitlab.gnome.org/GNOME/gimp/-/issues>.
- Photoshop shortcuts in GIMP (Linux Uprising, 2018):
  <https://www.linuxuprising.com/2018/11/configure-gimp-210-to-use-photoshop.html>.
