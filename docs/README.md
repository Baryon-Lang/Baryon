# Documentation

Every piece of documentation in the repository, by who it is for. If something you needed was
missing or unclear, that is a bug: open an issue.

## Learning the language

The [Learn site](https://baryon-lang.github.io/Baryon/) publishes these pages as a website with a
sidebar and search. It opens on [Learn Baryon](guide/learn.md), which shows a first program and
says where a newcomer, a Python programmer, and a NumPy, pandas or SciPy user should start.
`cargo xtask learn-site` builds it, and the `learn.yml` workflow publishes it from `main`.

[Install Baryon](guide/install.md) comes first: numbered steps for macOS and Linux, from a
download or from source, a first program to prove the install, and troubleshooting.

[Baryon Basics](guide/basics/README.md) is a book for people who have never programmed: 21 chapters
from the first program to a simulation of the planets, each with recipes.
Boxes compare every chapter with Python, and with Rust where a program's memory is the subject. CI
runs its programs as it runs the guide's.

For readers who already program, how to code in Baryon is taught by the guide pages
below, read in order. CI runs every step of each as written, so every program in them builds and
prints what the page shows.

1. The [beginner's guide](guide/README.md) runs a first program, lets the compiler catch a
   mistake, simulates a mass on a spring and tests it.
2. [Coming from Python](guide/coming-from-python.md) goes through Python's official tutorial,
   chapters 3 to 10, with each program in Python and in Baryon and what had to change.
3. [A tour of the language](guide/language-tour.md) covers values, strings and collections,
   structs, enums and unions, generics and traits, who owns a value, errors and modules.
4. [How strict the compiler is](guide/compiler-checks.md) shows the errors a Python habit meets
   first, each message as the compiler prints it with the fix: types, `None`, every path, errors,
   classes and modules, and features not built yet.
5. [Ownership errors and how to fix them](guide/ownership-rules.md) does the same for moves,
   read-only parameters, one change at a time, functions as arguments and parallel loops.
6. [What is checked when a program runs](guide/runtime-checks.md) lists the checks that wait for
   values, index bounds and integer overflow among them, and what a panic prints.
7. [Arrays and numbers](guide/arrays-and-numbers.md) covers `Array`, parallel and vector loops,
   `math`, exact sums, random numbers, `linalg`, `fft` and `stats`.
8. [Coming from NumPy](guide/numpy.md) puts NumPy code beside the Baryon that does the same,
   and lists what NumPy does that Baryon does not do yet, with what to write instead.
   [NumPy's quickstart](guide/numpy-quickstart.md) and
   [NumPy's and pandas's beginner guides](guide/beginner-guides.md), line by line, are for looking
   one line up.
9. [Data, files and plots](guide/data-files-and-plots.md) covers `DataFrame`, files and paths,
   text tables and `.npy`, NetCDF, HDF5 and FITS, compression, and plots with `byplot`.
   [Tables and files](guide/tables-and-files.md) reads a table from each kind of file and writes it
   back, in six short programs.
10. [A worked analysis with DataFrame](guide/dataframes.md) writes one pandas analysis again in
    Baryon, CSV files and missing values included, and times `DataFrame` against pandas and
    Polars.
11. [Special functions](guide/special-functions.md) covers `scipy.special`'s functions in
    Baryon, what changes when a program moves from SciPy, and how fast they run.
    [SciPy's user guide](guide/scipy-guide.md), line by line, is for looking one up.
12. [Integration](guide/integration.md) covers `scipy.integrate` in Baryon: `quad`, the fixed
    rules and `solve_ivp`, what changes when a program moves from SciPy, and how fast it runs.
13. [Astronomy with AstroBaryon](guide/astronomy.md) plans a night's observation, writes times
    in every scale and turns a redshift into distances, each program beside its AstroPy version.
14. [Measuring with AstroBaryon](guide/astronomy-measurements.md) finds, centres, measures and
    fits the stars in an image, then writes a log's times in other formats and a spectral line
    in other units, each program beside its AstroPy and Photutils version.
15. [Photometry with Photutils-Baryon](guide/astronomy-photometry.md) takes the sky away and
    measures every source, measures stars given by their place on the sky, follows a star's
    light outward and fits ellipses to a galaxy, each program beside its Photutils version. To
    bring over a script of your own, [stars](guide/photutils-stars.md) and
    [galaxies](guide/photutils-galaxies.md) take six whole Photutils programs and list what has
    to change.
16. [Choosing how to measure](guide/astronomy-choices.md) compares the ways to estimate the sky,
    centre a star, measure its width, match images of different sharpness and group crowded
    stars, each program beside its Photutils version.
17. [Calibrated frames, crowded stars and spectra](guide/astronomy-calibration.md) turns a raw
    camera frame into light with an error for every pixel, measures stars that overlap, fits a
    galaxy's emission lines and draws a finding chart, each program beside its AstroPy and
    Photutils version.
18. [From a raw frame to a catalog](guide/astronomy-survey.md) measures one image from start to
    finish for an astronomer who knows Photutils: the sky, the sources, the stars and a check of
    the answer, beside the Photutils program that prints the same lines.
19. [Line up and stack a night's frames](guide/astronomy-align.md) finds the stars in five
    exposures, matches them, moves each frame onto the first and stacks them.
20. [Pictures and windows](guide/pictures-and-windows.md) starts with one photograph and ends with a
    small picture editor in a window of its own.
21. [Coming from GIMP](guide/coming-from-gimp.md) lists which call does the work of each entry in
    GIMP's menus, what is not here, and brightens the dark part of a picture.
22. [Coming from Pillow](guide/coming-from-pillow.md) goes through the jobs of Pillow's tutorial as
    Baryon programs, and lists what is written another way.
23. [Coming from scikit-image](guide/coming-from-scikit-image.md) does the same for finding and
    measuring things in pictures.
24. [Coming from AstroPy's tables](guide/astropy-tables.md) says what to write for each thing
    AstroPy's guide to data tables does.
25. [Look at a FITS image and measure a star](guide/astronomy-viewer.md) is a FITS viewer in a
    window, to use and to change.
26. [Ten everyday astronomy programs](guide/astronomy-examples.md) has ten short jobs, from
    stacking a night's frames to a table with units, each beside its AstroPy version.

To work in an editor, [Coding Baryon in VS Code](guide/vscode.md) sets up VS Code and walks
through a first program there.

`baryon check <directory>` reports every error the checker finds in any program, but `baryon build`,
`baryon run` and `baryon test` compile only part of the language so far;
[What works and what is coming](reference/status.md) lists, chapter by chapter, what builds.

- [The `baryon` command](reference/commands.md) says what each command does, what it prints and
  its exit status, `baryon lsp` for editors and `baryon doc` for documentation pages included.
- The [VS Code extension](../editors/vscode/README.md) highlights `.byn` files and runs
  `baryon lsp` for you.
- The [release notes](../CHANGELOG.md) say what each release holds.
- The [language reference](reference/README.md) defines what a program may say and what it means.
  Python programmers should start with its
  [differences from Python](reference/differences-from-python.md).
- [`examples/`](examples/README.md) has physics, mathematics, data and astronomy programs
  written in the language, and a photo editor, each explaining the features it uses. All build and
  run.
- The [decision records](decisions/README.md) explain each settled or proposed design choice.
- The [design plan](design/language-design-plan.md) gives the reasoning behind the whole design.
  Where it and a decision record differ, the decision record wins.

## Contributing to the compiler

| Document | What it covers |
| --- | --- |
| [`ROADMAP.md`](../ROADMAP.md) | The source of truth: phases, work items, who is on what, decisions needed, ideas |
| [`CONTRIBUTING.md`](../CONTRIBUTING.md) | The binding rules: modularity, documentation, roadmap, cleanliness, tests, dependencies, workflow |
| [`AGENTS.md`](../AGENTS.md) | Extra rules for AI coding agents |
| [`agent-lanes.md`](agent-lanes.md) | Which AI agent owns which paths, how work is claimed, each agent's number ranges, and how the agents coordinate through issues |
| [`bug-hunts.md`](bug-hunts.md) | How bugs are hunted: nightly fuzzing, a full hunt every week and before every release, and what a hunter files |
| [`fuzz/README.md`](../crates/driver/tests/fuzz/README.md) | The nightly fuzzing: each generator, what fails a seed, and how to run one seed again |
| [`releasing.md`](releasing.md) | The release checklist: feature freeze, the full hunt and clean re-scans, the release pull request, the dry run and the tag |
| [`architecture.md`](architecture.md) | Crate kinds, what may depend on what, and how stages connect |
| [`bench/README.md`](../bench/README.md) | The baseline benchmark suite: the kernels, how to run and record them, and the numbers Baryon must match |
| [`bench/astrobaryon/pipelines/README.md`](../bench/astrobaryon/pipelines/README.md) | Three end-to-end AstroBaryon pipelines against AstroPy 8, stage by stage, on one core and four |
| [`bench/astrobaryon/README.md`](../bench/astrobaryon/README.md) | The AstroBaryon prototype against AstroPy 8: what is timed, how, and the recorded numbers, slower cases included |
| [`bench/applications/tess/README.md`](../bench/applications/tess/README.md) | The TESS period search, a whole program against the same one in AstroPy: how to run it on 1,000 real light curves, the measured times, and the planets it finds |
| [`bench/applications/fast_escape/README.md`](../bench/applications/fast_escape/README.md) | The fast-escape search: which launches pass Voyager 1's distance within 10 to 25 years, how to run it, and what it finds |
| [`bench/frame_matching/README.md`](../bench/frame_matching/README.md) | `match_frames` against scikit-image on drawn planets and ground: how often each finds the shift, how accurate it is and how long it takes |
| [`bench/star_matching/README.md`](../bench/star_matching/README.md) | `match_stars` against astroalign on the same pairs of star lists: how often each is right, wrong or gives up, how accurate it is and how long it takes |
| [`bench/photutils/README.md`](../bench/photutils/README.md) | Photutils-Baryon against Photutils 3.1.1 on a large crowded field: backgrounds, star finding, segmentation, apertures and star fitting, on one core and four |
| [`bench/photutils/survey/README.md`](../bench/photutils/survey/README.md) | A realistic survey field measured end to end in Photutils-Baryon and Photutils 3.1.1: the results compared value by value, and the time of each step |
| [`bench/photutils/galaxies/README.md`](../bench/photutils/galaxies/README.md) | Nine galaxies measured in Photutils-Baryon and Photutils, value by value: isophotes, profiles, curves of growth and Sérsic fits, with times |
| [`bench/dataframe/README.md`](../bench/dataframe/README.md) | The `DataFrame` benchmark against pandas and Polars at 10 million rows: the operations, how they are timed, and the recorded numbers |
| [`decisions/`](decisions/README.md) | Every hard-to-reverse choice, why it was made, and what it costs |
| [`brand/`](brand/README.md) | Baryon's logo: what it shows, and the files the README and the VS Code extension use |
| [`design/language-design-plan.md`](design/language-design-plan.md) | Goals, language design, compiler architecture, roadmap and open questions |
| [`design/astrobaryon-roadmap.md`](design/astrobaryon-roadmap.md) | AstroBaryon, the astronomy library: scope, build order, prerequisite libraries, and the documentation each piece ships with, including the transition guide from AstroPy |
| [`design/astrobaryon-0.5.0-plan.md`](design/astrobaryon-0.5.0-plan.md) | AstroBaryon's 0.5.0 prototype: what a user can do with it, its rows in build order, the data it carries, offline name lookup with any catalog, and the chief designer's answers to its eight questions |
| [`design/photutils-roadmap.md`](design/photutils-roadmap.md) | Photutils-Baryon, Photutils remade in Baryon: what it covers, the base-library slices it needs first, its rows in build order, validation against Photutils 3.1.1, and a Photutils program side by side with its Baryon version |
| [`design/image-editing-roadmap.md`](design/image-editing-roadmap.md) | GIMP remade in Baryon (row 4.8): the image library and the editor, the clean-recreation licence rule, rows in build order, validation against GIMP's output, and how the library reads in code |
| [`design/pixinsight-roadmap.md`](design/pixinsight-roadmap.md) | PixInsight remade in Baryon: the published method behind each process, the clean-room rules, what it needs from the Photutils, GIMP, graphics and GPU rows, its library and application rows in build order, validation, and a stacking session as a Baryon program |
| [`design/warnings-study.md`](design/warnings-study.md) | Warnings for every library port: how Python's `warnings` module is used by AstroPy, Photutils, pyerfa and SciPy, what other compiled languages do, measured loop costs, and four designs compared |
| [`design/astrobaryon-performance-target.md`](design/astrobaryon-performance-target.md) | How much faster than AstroPy AstroBaryon can be on large telescope data, on one core and on several: three end-to-end pipelines measured stage by stage, the measured verdict on 5 and 3 times, the work that closes the gap, and the chief designer's answers to five questions |
| [`design/tess-period-search-demo.md`](design/tess-period-search-demo.md) | The TESS period search demo for the 1.0.0 release: the data, the steps, the AstroPy program it is measured against, how its answers are checked, what is left to measure, and its rows |
| [`design/correctly-rounded-maths-study.md`](design/correctly-rounded-maths-study.md) | Whether Baryon's `sin`, `cos`, `exp` and the rest should return the correctly rounded result: how often glibc, NumPy and Apple differ, what it costs, which libraries could supply it under which licence, and three questions for the chief designer |
| [`design/gpu-study.md`](design/gpu-study.md) | How GPU arrays and kernels fit Baryon: device arrays as their own type, kernels from checked `prange` loops, reductions, panics and device errors, a spike on Mesa's lavapipe, and the proposal for D.28 with five questions for the chief designer |
| [`design/windows-and-controls-study.md`](design/windows-and-controls-study.md) | Windows, input, drawing and controls for the image editor: what was measured, and a recommendation for D.30 to D.35 |
| [`design/astrobaryon-modeling-design.md`](design/astrobaryon-modeling-design.md) | Study: AstroBaryon modeling design. Compound models, parameters that carry units and tied parameters: AstroPy's behaviour, the options with their costs, measured run-time dispatch, and three questions for the chief designer |
| [`design/regular-expressions-design.md`](design/regular-expressions-design.md) | Regular expressions, Python's `re`: the matching engine, how it keeps patterns that explode elsewhere to a bounded time, what is built first, and what was settled |
| [`design/fast-escape-monte-carlo-plan.md`](design/fast-escape-monte-carlo-plan.md) | A Monte Carlo search in Baryon for launches that pass Voyager 1's distance within 10, 15, 20 or 25 years: the physics target, exotic trajectory layers, capability tiers, the top ten per bound, what it samples, how trajectories are followed, which Baryon features exist, validation and licences, run size and speed, and its rows |
| [`design/user-complaints-study.md`](design/user-complaints-study.md) | What users complain about in AstroPy, Photutils and GIMP, with sources and measurements, and whether AstroBaryon, Photutils-Baryon and the image editor should do anything about each |

## Integrating a crate

Every crate documents its full API, with tested examples, in rustdoc. Build and open it with:

```sh
cargo doc --workspace --no-deps --open
```

Add `--document-private-items` to read the internals as well. Start with
[`architecture.md`](architecture.md) to see which crate does what.
