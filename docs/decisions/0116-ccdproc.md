# 0116. Baryon ships `ccdproc`, with ccdproc's names

Status: Accepted (chief designer, 2026-12-24)
Date: 2026-12-24
Roadmap: 4.2.12.4, 4.2.15.8

## Context

Before Photutils can measure a star, the camera's raw frames must be reduced: overscan, bias, dark
current, flat, cosmic rays. In Python that is ccdproc, a package the AstroPy project keeps apart
from AstroPy. AstroPy's CCD Data Reduction Guide is written around it. Baryon had `CCDData` and its
arithmetic, and `images.stacking`, but none of ccdproc's names, so no program from the guide ran.

A module that 1.0.0 ships keeps its names through every 1.x release
([decision 0105](0105-what-1-0-0-promises.md)), so its public names needed the chief designer's yes.

## Decision

1. **The module is `ccdproc`**, outside `astrobaryon`, as in Python. It is part of the standard
   library, and an import is all a program needs.
2. **Names, arguments and defaults are ccdproc 2.5.1's** wherever the behaviour is the same, as
   [decision 0039](0039-astrobaryon-keeps-astropy-names.md) has it for AstroPy. The public names are
   `combine`, `Combiner`, `subtract_overscan`, `trim_image`, `subtract_bias`, `subtract_dark`,
   `gain_correct`, `flat_correct`, `create_deviation`, `ccd_process`, `cosmicray_lacosmic`,
   `cosmicray_median` and `ccdmask`. `CCDData` gets AstroPy's slice, `ccd[:, :2048]`.
3. **The numbers are ccdproc's**, but where it goes against its own documentation or loses the
   meaning of a result: a weighted average is divided by the weights of the values used; a clip
   leaves masked and NaN values out of the centre and the deviation; a section past the frame's edge
   is an error; and `cosmicray_lacosmic` takes a true median and keeps the unit of counts. The
   [reference](../reference/ccdproc.md#differences-from-ccdproc) lists each case.
4. **A misspelt argument does not compile.** ccdproc's `combine` passes it over.
5. **The order of the steps in `combine` stays ccdproc's**, the clip before the scale, and the
   reference points to `images.stacking`'s `stack`, which scales first.

The chief designer approved the module, its names and what is left out. Points 3 to 5 were settled
while it was built, and can change until 1.0.0 is tagged.

Left out of 1.0.0: `ImageFileCollection`, `Keyword` and `wcs_project`. The page of the guide shows a
loop over a folder's headers in place of the first.

## Alternatives considered

- **`astrobaryon.ccdproc`.** It would say where the module belongs, but a program would need another
  import line than in Python, and ccdproc is not a part of AstroPy.
- **Only the functions of `images.stacking`.** They combine arrays, and carry no units,
  uncertainties, masks or cards.

## Consequences

- The guide's two reductions run with the same numbers. The lines that read differently are on
  [one page](../reference/ccd-reduction-guide.md).
- ccdproc and astroscrappy, whose cosmic-ray search `cosmicray_lacosmic` ports, are under the BSD
  3-clause license, and their notices are in
  [`THIRD-PARTY-NOTICES.md`](../../THIRD-PARTY-NOTICES.md).
- A program's own `ccdproc.byn` must be renamed, as for any standard module.
