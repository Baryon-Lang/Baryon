# PixInsight in Baryon: the plan

PixInsight is the image processing platform most deep-sky astrophotographers use: it calibrates
and stacks raw frames, removes gradients, calibrates colour, stretches, sharpens and denoises the
result, and does all of it in a graphical application with process windows, live previews and
scripting. The chief designer asked on 2026-12-09 for "the functionality and usability" of
PixInsight in Baryon, by porting or by native recreation, whichever it takes, and kept both halves
in scope: the processing library and the graphical application. This file is the plan that row
4.9.1's study ends with: what PixInsight does, the published method behind each part, what
Baryon has and must build first, the rows in build order with the library and the application
sized separately, how the result is checked, and how a PixInsight user's work reads in Baryon.

The rows themselves, with status, owners and pull requests, are in
[`ROADMAP.md`](../../ROADMAP.md) under 4.9 and in the base-library rows this file names; it
cites rows by ID and never copies their status
([decision 0002](../decisions/0002-roadmap-source-of-truth.md)). The order of the work is the
chief designer's (2026-12-09): the Photutils, GIMP and PixInsight studies first, then the
AstroBaryon build (4.2), then the three tools. The [Photutils plan](photutils-roadmap.md)
covers 4.7, which this plan builds on.

The study's notes, the licence evidence and the log of what was and was not read are in the
project files under `pixinsight-study/`. Every size here is an **estimate** in the roadmap's
expert weeks, about 45 to a person-year.

## Summary

- **Recreate it; port nothing.** PixInsight is proprietary. The source its maker publishes, the
  PixInsight Class Library (PCL) and the JavaScript runtime (PJSR), is under the PCL License
  3.0 (25 November 2026), which permits use "solely for developing, building, testing,
  distributing and running PixInsight Extensions" and forbids translating or porting it to any
  other language or using it in any software that runs without PixInsight. Its "Software"
  includes the documentation published under that licence. So no PCL or PJSR source, PCL API
  documentation or PixInsight script is read. Each process is rebuilt from the papers and
  textbooks it rests on and from PixInsight's public reference pages, which describe what a
  process does and cite those papers. [Clean-room rules](#clean-room-rules) says how that is
  kept and shown.
- **Size: about 179 weeks of PixInsight rows (estimate; 130 to 300):** 139 for the processing
  library (4.9.2 to 4.9.26) and 40 for the application (4.9.27 to 4.9.30), plus 8.5 weeks of
  three new base-library slices (1.13.22, 3.21.8, 3.28.1). It stands on rows other plans
  already size: Photutils' slices (3.22.1, 3.22.2, 3.32.1, 4.2.9.1, 4.7.4, 4.7.8), GIMP's image
  library and editor shell (4.8), TIFF (4.6.13), windows and GUI controls (4.6) and GPU arrays
  (4.5).
- **A usable prototype comes early and needs no GUI:** read FITS or XISF frames, calibrate them,
  register them on their stars, stack them with outlier rejection, remove the gradient,
  neutralise the background and stretch, all from a Baryon program. That is 57 weeks of 4.9
  rows plus their prerequisites.
- **Baryon is the scripting language.** PixInsight users script in JavaScript and write pixel
  formulas in PixelMath, a small expression language of its own. In Baryon both are just Baryon
  code over arrays, compiled, so a script runs at the speed of the processes it calls, and
  every process is a function a program can call.
- **Some parts have no published method** and are not recreated as PixInsight has them: the
  machine-learning tools (RC Astro's BlurXTerminator, NoiseXTerminator and StarXTerminator,
  StarNet 2, PixInsight's own MLDenoise) and the tools that need PixInsight's private data
  (MultiscaleGradientCorrection on the MARS database). Each has a published alternative, listed
  under [Unpublished and restricted](#unpublished-and-restricted).
- **Four questions are the chief designer's** (see
  [Open questions](#open-questions-for-the-chief-designer)):
  the library's names, the machine-learning tools, star catalogue data under a non-commercial
  licence, and validating against PixInsight's own output.

## Clean-room rules

Every 4.9 row follows these rules, and its pull request says it did.

1. **Never read** PCL or PJSR source, PCL's API reference (`pixinsight.com/developer/pcl/doc`),
   PixInsight scripts (including WeightedBatchPreprocessing, ImageSolver and the scripts in its
   distribution), copies of any of them in other repositories, or decompiled PixInsight
   binaries. Search results that point into them are not opened.
2. **Read freely:** the papers and books each process cites, PixInsight's reference
   documentation pages for processes (`pixinsight.com/doc/tools/...`), the XISF 1.0
   specification (which says "Anyone shall be able to use or implement XISF freely without any
   monetary cost for any purpose"), published tutorials and books about using PixInsight, and
   the behaviour of PixInsight as a user sees it.
3. **Record the source.** Each function's documentation names the paper or specification it
   implements, as the table below starts to. Where PixInsight's reference page is the only
   description, the row says so and documents the method as Baryon's own.
4. **Do not read GPL code either.** Siril (GPL-3.0) and GIMP (GPL-3.0-or-later) are the obvious
   open alternatives, but their code cannot enter Apache-2.0 and MIT Baryon. Their documentation
   may be read; their code is treated like PCL's. BSD and MIT code (AstroPy, Photutils, ccdproc,
   STScI's `drizzle`, `astroalign`, SEP) may be read and ported with its notice, as the
   [Photutils plan](photutils-roadmap.md) does.
5. **Names and marks.** "PixInsight" and "Pleiades Astrophoto" may not be used to endorse or
   promote Baryon (PCL License section 6c); third-party tool names such as "BlurXTerminator"
   belong to their makers. The library and its documentation name PixInsight only to say what
   a function corresponds to, in the transition guide.

## What PixInsight does, and the published source of each part

PixInsight's public reference lists its processes by category; a third-party guide counted 334
processes and scripts in 2026. The table groups them into the parts a user works with, gives
the published method behind each, and the row that recreates it. "Docs" means PixInsight's
public reference page describes the method; "partly" means it describes the method but not
enough to reproduce PixInsight's numbers, so Baryon documents its own.

| Part | PixInsight processes | Published source | Row |
| --- | --- | --- | --- |
| File formats | XISF, FITS, TIFF, raw camera files | XISF 1.0 specification; FITS standard 4.0 (3.14.3); TIFF 6.0 (4.6.13); raw through 4.8.24 | 4.9.3 |
| Statistics and noise | Statistics, NoiseEvaluation script, the estimators ImageIntegration weights by | Starck and Murtagh (1998), *Automatic noise estimation from the multiresolution support*, PASP 110; Rousseeuw and Croux (1993) Sn and Qn; Wilcox (2012) biweight midvariance | 4.9.4 |
| Calibration | ImageCalibration (bias, dark with optimised scaling, flat, overscan, pedestal), CosmeticCorrection, DefectMap, Superbias | Standard CCD reduction (Howell, *Handbook of CCD Astronomy*); dark scaling that minimises the noise of the result (docs, partly); hot and cold pixels by local median and sigma | 4.9.5 |
| One-shot colour | Debayer (superpixel, bilinear, VNG), SplitCFA, MergeCFA | Chang, Cheung and Pang (1999), VNG; Bayer pattern from `BAYERPAT` (docs) | 4.9.6 on 4.8.24 |
| Stars and PSFs | StarDetector, DynamicPSF, PSFImage | Multiscale structure detection on the à trous transform (Starck and Murtagh); Moffat (1969) and Gaussian PSFs fitted by Levenberg-Marquardt (3.20.2) | 4.9.7 on 4.7.8 |
| Frame measurement | SubframeSelector, PSF signal weight, PSF SNR | FWHM, eccentricity and SNR from fitted PSFs; PSF signal weight (forum and docs, partly) | 4.9.8 |
| Registration | StarAlignment, FFTRegistration, distortion correction | Triangle matching after Valdes et al. (1995, PASP 107) and Groth (1986, AJ 91), refined after Marszalek and Rokita (2004); RANSAC (Fischler and Bolles 1981); homography by normalised DLT (Hartley 1997); thin-plate surface splines (Meinguet 1979, Duchon 1977); phase correlation (Reddy and Chatterji 1996); Lanczos and bicubic interpolation with clamping | 4.9.9 on 4.8.9, 3.21.8, 3.22.2 |
| Integration | ImageIntegration (average, median, min, max; additive, multiplicative and scaling normalisation; noise and PSF weights; rejection by min/max, percentile, sigma, Winsorized sigma, averaged sigma, linear fit, CCD noise model, generalised ESD and RCR; large-scale rejection) | Each rejection's paper: Huber and Ronchetti (2009) Winsorization; Shaw and Horne (1992) CCD noise model; Rosner (1983) generalised ESD; Maples et al. (2018, ApJS 238) robust chauvenet rejection; the estimators of 4.9.4 | 4.9.10 |
| Local normalisation | LocalNormalization, NormalizeScaleGradient script | Matching each frame's local background and scale to a reference by fits over a grid (docs, partly) | 4.9.11 |
| Drizzle | DrizzleIntegration, CFA drizzle | Fruchter and Hook (2002, PASP 114), square, circular and Gaussian drop kernels; STScI's BSD `drizzle` package as a readable reference | 4.9.12 |
| Background | AutomaticBackgroundExtractor (ABE), DynamicBackgroundExtraction (DBE), GradientCorrection | Polynomial surfaces fitted to sampled background with rejection (ABE, docs); thin-plate surface splines through weighted samples (DBE, docs; 3.21.8); subtract or divide | 4.9.13 |
| Colour calibration | BackgroundNeutralization, ColorCalibration, PhotometricColorCalibration, SpectrophotometricColorCalibration, SCNR | Background and white references (docs); synthetic photometry of Gaia DR3 XP spectra through filter and sensor curves (Montegriffo et al. 2023, A&A 674; De Angeli et al. 2023); aperture photometry (4.7.4); SCNR's average neutral protection (docs) | 4.9.14 |
| Plate solving and annotation | ImageSolver, ManualImageSolver, Annotation, CatalogStarGenerator, AlignByCoordinates | Blind solving by quads hashed into a sky index (Lang et al. 2010, AJ 139, astrometry.net); WCS with SIP distortion (Calabretta and Greisen 2002; Shupe et al. 2005; 3.32.1); HEALPix tiling of catalogues (Górski et al. 2005) | 4.9.15 |
| Stretches | HistogramTransformation and ScreenTransferFunction (midtones transfer function), ArcsinhStretch, GeneralizedHyperbolicStretch, MaskedStretch, ExponentialTransformation, AutoHistogram, AdaptiveStretch, LocalHistogramEqualization, HDRMultiscaleTransform, CurvesTransformation | Midtones transfer function and shadow and highlight clipping (docs); Lupton et al. (2004, PASP 116) arcsinh; GHS equations published by its authors, Cranfield and Payne; CLAHE (Zuiderveld 1994); curves on 4.8.5; AdaptiveStretch and HDRMultiscaleTransform (docs, partly) | 4.9.16 |
| Multiscale | ATrousWaveletTransform, MultiscaleLinearTransform, MultiscaleMedianTransform, LocalContrast | Starck, Murtagh and Bijaoui, *Image Processing and Data Analysis: The Multiscale Approach* (1998); Holschneider et al. (1989) and Shensa (1992) for à trous, built in 4.8.8 | 4.9.17 |
| Noise reduction | MLT and MMT denoising, TGVDenoise, MureDenoise script, ACDNR, GREYCstoration | Wavelet coefficient thresholding with noise per scale (Starck and Murtagh); total generalised variation (Bredies, Kunisch and Pock 2010) by primal-dual steps (Chambolle and Pock 2011); PURE-LET for mixed Poisson-Gaussian noise (Luisier, Blu and Unser 2011); ACDNR (docs, partly) | 4.9.18 |
| Deconvolution | Deconvolution (Richardson-Lucy, Van Cittert, regularised, deringing), RestorationFilter (Wiener) | Richardson (1972), Lucy (1974); Van Cittert (1931); wavelet-regularised Richardson-Lucy (Starck, Murtagh and Bijaoui 1998); Wiener filtering; deringing (docs, partly) | 4.9.19 |
| Masks and star tools | StarMask, RangeSelection, mask application, MorphologicalTransformation for star reduction, star removal | Structure detection (Starck and Murtagh); morphology (Serra 1982) on 4.8.8; masking as a blend `m·processed + (1 − m)·original` | 4.9.20 |
| Colour and channels | ChannelCombination, ChannelExtraction, LRGBCombination, ColorSaturation, PixelMath, narrowband palettes | Colour spaces of 4.8.2 (CIE L\*a\*b\*, LCh, HSV, HSI); luminance replacement in CIE L\*; PixelMath becomes Baryon expressions | 4.9.21 |
| Geometry and mosaics | Crop, DynamicCrop, Resample, IntegerResample, Rotation, FastRotation, MosaicByCoordinates, GradientMergeMosaic, PhotometricMosaic script | Resampling on 4.8.9; reprojection through the WCS (3.32.1); Poisson blending (Pérez, Gangnet and Blake 2003) | 4.9.22 |
| Flux and the rest | FluxCalibration, AperturePhotometry script, B3Estimator, CometAlignment, Blink | Photometry from 4.7; comet tracks from positions or an ephemeris; blink is the application's | 4.9.23 |
| Batch preprocessing | WeightedBatchPreprocessing (WBPP), FastBatchPreprocessing | A pipeline of the rows above, frames grouped by their header keywords; designed for Baryon, not from the script | 4.9.24 |

No patent on any of these methods turned up in the study's searches; a patent search is part of
the first pull request of each row that recreates a method the table marks "docs" or "partly".

### Unpublished and restricted

| PixInsight part | Why it is not recreated as it is | What Baryon does instead |
| --- | --- | --- |
| BlurXTerminator, NoiseXTerminator, StarXTerminator | RC Astro's proprietary neural networks, sold separately; no method or weights published | Deconvolution (4.9.19), denoising (4.9.18) and classical star removal (4.9.20); an open learned tool is a later idea on 4.4 (question 2) |
| StarNet 2 | Version 1 was open source; version 2 is closed | As above |
| MLDenoise (PixInsight 1.9.5, 2026) | A trained model with no published method | As above |
| MultiscaleGradientCorrection | Needs MARS, PixInsight's own database of gradient-free sky images, available to PixInsight users only | ABE, DBE and gradient correction (4.9.13); an open reference survey is an idea row |
| PixInsight's Gaia and APASS database files | PixInsight's own packaging of catalogues | Read the catalogues from their publishers (question 3) |
| Process icons, `.xpsm` and `.xosm` project files | PixInsight's private formats, defined only by its code | Baryon's own saved settings and project files (4.9.28, 4.9.30); a reader for PixInsight's files is not planned |
| Loading PixInsight modules or running PJSR scripts | Forbidden by PCL License 4c | Not planned |

## What Baryon has and what it must build first

Built on `main` today and used as they are: arrays with broadcasting and axis reductions (3.9),
`prange` and `simd`, FITS images and headers (3.14.3), one- and two-dimensional FFT (3.10.4,
3.10.5), linear algebra (3.10), `stats.median`, `percentile` and `histogram` (3.16),
Levenberg-Marquardt and Nelder-Mead (3.20.2, 3.20.3), splines (3.21.2 to 3.21.4), zlib, LZ4 and
Zstandard (3.27), and byplot's files (3.15).

| Needed | Row | Weeks | Status of the plan |
| --- | --- | --- | --- |
| `ndimage` filters, labels, `map_coordinates` | 3.22.1 | 6 | Photutils plan |
| k-d tree | 3.22.2 | 2 | Photutils plan |
| Sigma clipping, robust statistics, `convolve` | 4.2.9.1 | 4 | Photutils plan |
| Celestial WCS with SIP | 3.32.1 | 15 | Photutils plan, shared with AstroBaryon |
| Star finders, apertures | 4.7.8, 4.7.4 | 18 | Photutils plan |
| `RBFInterpolator` with thin-plate splines | 3.21.8 | 3 | **New in this plan** |
| XML parser and writer, the slice VOTable will use too | 3.28.1 | 4 | **New in this plan** |
| `hashlib` with SHA-1, SHA-256 and SHA-512 | 1.13.22 | 1.5 | **New in this plan** |
| TIFF, 8- and 16-bit integer and 32-bit float | 4.6.13 | GIMP plan | Shared row |
| Image model and colour spaces; tiled buffers for large images; curves and levels; convolution; à trous and morphology; resampling with clamping; layers and masks; demosaicing | 4.8.2, 4.8.3, 4.8.5, 4.8.7, 4.8.8, 4.8.9, 4.8.12, 4.8.24 | GIMP plan | Agreed with the GIMP study |
| Editor shell (documents, undo, docks), the image canvas and the extra GUI controls | 4.8.27, 4.8.28, 4.8.29 | GIMP plan | The application builds on them |
| Windows, GUI controls, event handlers, interactive plots | 4.6.6, 4.6.8, 4.6.9, 4.6.10 | 4.6 study | |
| GPU arrays | 4.5.2, 4.5.3 | 4.5 study | |
| Struct field reflection, for generated process windows and saved settings | I.508 | Idea | Deferred by the chief designer until JSON (3.29) is planned; without it each process window is written by hand |

The split with GIMP, agreed with the GIMP study and set out in the
[image editing plan](image-editing-roadmap.md): 4.8 owns general image operations (colour
spaces, curves, convolution, morphology, the à trous transform, resampling, layers, masks,
demosaicing, the canvas); 4.9 owns what is particular to astronomy (calibration, registration on
stars, integration, drizzle, background models, colour calibration, the multiscale tools and
denoising built on à trous, deconvolution, stretches, star masks, plate solving, XISF and the
pipeline).

## How PixInsight's ideas map onto Baryon

- **A process is a function with a settings struct.** PixInsight's process instance (its
  parameters) becomes a plain struct with defaults, and applying it is a call:
  `integrate(frames, IntegrationSettings(rejection=WinsorizedSigma(low=4.0, high=3.0)))`.
  Choices with their own parameters, such as the rejection algorithm, are a closed union of
  structs. No `Dyn` (3.5) and no inheritance
  ([decision 0015](../decisions/0015-no-class-inheritance.md)) are needed.
- **A process icon is a saved settings struct**, and a process container is a list of steps. Both
  need writing a struct to a file and back, which I.508 would give; until then each settings
  struct gets a written reader and writer.
- **PixelMath is Baryon.** `iif($T > 0.5, $T, 0)` becomes `where(image > 0.5, image, 0.0)` over
  arrays, compiled and fused into one pass (3.9). PixInsight's PixelMath helpers (`mtf`, `med`,
  `mdev`, `~`) are library functions of 4.9.16 and 4.9.4.
- **Masks are arrays.** Applying a process through a mask is a blend of the processed and the
  original image by a mask array, a function any process result can go through.
- **Large stacks stream.** ImageIntegration of hundreds of 60-megapixel frames does not fit in
  memory as `f64`; 4.9.10 integrates tile by tile, reading each frame's rows as it needs them,
  in a `prange` over tiles, and uses `f32` pixels as PixInsight does.
- **Image properties and headers.** XISF properties and FITS keywords both come through one
  `ImageMetadata` value; the pipeline groups frames by its fields.
- **Results that carry diagnostics are values.** A rejected frame, a failed registration or an
  unsolved plate is a value in the result, not a warning
  ([decision 0065](../decisions/0065-integrate-api.md)); a file that cannot be read raises
  `OSError`.

## The rows, in build order

Library and application are sized separately. All weeks are estimates.

### Processing library

| Step | Row | Weeks | Depends on |
| --- | --- | --- | --- |
| 1 | 1.13.22 `hashlib` | 1.5 | 1.13.12 (built) |
| 1 | 3.28.1 XML | 4 | 1.13.12 (built) |
| 1 | 3.21.8 `RBFInterpolator` | 3 | 3.10 (built) |
| 1 | 4.9.2 Skeleton, reference data, synthetic frames, transition-guide frame | 4 | 4.9.1 |
| 2 | 4.9.3 XISF | 5 | 1.13.22, 3.28.1, 4.8.2 |
| 2 | 4.9.4 Statistics and noise estimators | 3 | 4.2.9.1, 4.8.8 |
| 3 | 4.9.5 Calibration and cosmetic correction | 6 | 4.9.4, 4.9.10 |
| 3 | 4.9.6 One-shot colour frames | 1 | 4.8.24 |
| 3 | 4.9.7 Star detection and PSF fitting | 5 | 4.7.8, 4.9.4 |
| 3 | 4.9.10 Integration and rejection | 10 | 4.9.4, 4.8.3 |
| 4 | 4.9.8 Frame measurement and weights | 3 | 4.9.7 |
| 4 | 4.9.9 Registration | 8 | 3.21.8, 3.22.2, 4.8.9, 4.9.7 |
| 4 | 4.9.13 Background models | 6 | 3.21.8, 4.9.4 |
| 4 | 4.9.16 Stretches | 6 | 4.8.5, 4.9.4 |
| 5 | 4.9.11 Local normalisation | 4 | 4.9.9 |
| 5 | 4.9.12 Drizzle | 5 | 4.9.9, 4.9.10 |
| 5 | 4.9.15 Plate solving and annotation | 10 | 3.22.2, 3.32.1, 4.9.7 |
| 6 | 4.9.14 Colour calibration | 8 | 4.7.4, 4.9.13, 4.9.15 |
| 6 | 4.9.17 Multiscale transforms | 6 | 4.8.8 |
| 6 | 4.9.20 Masks and star tools | 4 | 4.8.8, 4.9.7 |
| 6 | 4.9.21 Colour, channels and pixel formulas | 3 | 4.8.2 |
| 7 | 4.9.18 Noise reduction | 8 | 4.9.17 |
| 7 | 4.9.19 Deconvolution | 6 | 4.9.7, 4.9.17 |
| 7 | 4.9.22 Geometry and mosaics | 6 | 3.32.1, 4.8.9 |
| 7 | 4.9.23 Flux, comets and the rest | 3 | 4.7.4, 4.9.15 |
| 8 | 4.9.24 Batch preprocessing pipeline | 8 | 4.9.5 to 4.9.12 |
| 8 | 4.9.25 GPU paths | 6 | 4.5.3, 4.9.10, 4.9.18, 4.9.19 |
| 9 | 4.9.26 Tutorials, transition guide, benchmarks | 5 | every library row |

Library rows 4.9.2 to 4.9.26: 139 weeks; with the three new slices, 147.5.

### Application

| Step | Row | Weeks | Depends on |
| --- | --- | --- | --- |
| 10 | 4.9.27 Image windows: views, previews, screen stretch, readouts, mask overlays | 8 | 4.8.27, 4.8.28, 4.9.16 |
| 11 | 4.9.28 Process windows, live preview, saved settings, history and replay | 12 | 4.6.10, 4.8.29, 4.9.27, I.508 |
| 11 | 4.9.29 Interactive tools: histograms, statistics, headers, blink, PSF picker, DBE samples, crop, frame plots, annotation | 10 | 4.6.9, 4.9.27 |
| 12 | 4.9.30 Script console, projects, pipeline window, preferences | 10 | 4.9.24, 4.9.28 |

Application rows: 40 weeks. Where the application lives is decision D.37, which the GIMP plan
opens for both editors.

Steps run in parallel where their dependencies allow, within the thread cap. 4.9.10 sits in
step 3 because calibration masters are integrations; 4.9.5 depends on it for that.

### Milestones

1. **Prototype: stack and stretch from a program** (steps 1 to 4, with 4.9.13's ABE and
   4.9.16): calibrate, register, integrate with rejection, remove a gradient, neutralise the
   background and stretch, written to FITS, XISF or TIFF. 57 weeks of 4.9 rows, plus 8.5 of new
   slices and the shared rows of 3.22, 4.2.9.1, 4.7.8, 4.8 and 4.6.13 they stand on.
2. **Preprocessing at PixInsight's quality** (step 5 and 4.9.24): frame weights, local
   normalisation, drizzle, the pipeline over a folder of frames.
3. **Colour and astrometry** (step 6's 4.9.14 and 4.9.15): plate solving, photometric and
   spectrophotometric colour calibration, annotation.
4. **Enhancement** (steps 6 and 7): multiscale processing, noise reduction, deconvolution,
   masks and star tools, mosaics.
5. **The application** (steps 10 to 12), on GIMP's editor shell and canvas.
6. **GPU and benchmarks** (4.9.25, 4.9.26).

## Validation

No row is `Done` until its results are checked as below. Recreating from papers means the
reference is first the method, then PixInsight's behaviour.

- **Against the method.** Each function is tested on synthetic frames (4.9.2: star fields with
  Gaussian and Moffat PSFs, gradients, hot pixels, cosmic rays, Poisson and read noise, known
  shifts, rotations and distortion) where the right answer is known: a registration recovers
  the transform it was given, a rejection removes the cosmic rays it was given, a noise
  estimator returns the sigma it was given, within stated tolerances.
- **Against open implementations.** Where a BSD or MIT implementation of the same paper exists,
  its output on the same input is recorded as reference data: AstroPy's and ccdproc's
  combination and sigma clipping, STScI's `drizzle`, `astroalign`'s triangle matching, SEP's
  background, Photutils' finders, scikit-image's CLAHE and morphology. Their code may be read,
  as rule 4 above allows.
- **Against PixInsight's output** (question 4). Run the same frames through PixInsight and
  record its results: noise estimates, star counts, registration residuals, rejection maps,
  integrated images and stretched images, compared by statistics and by image difference,
  not bit for bit. This needs a licensed copy of PixInsight and terms that allow it; the
  recorded outputs are data PixInsight produced, which the PCL licence leaves free (4d).
- **Data.** Real frames come from sets whose licence allows carrying them, or are referenced by
  download and not copied. No PixInsight example data set is copied.
- **Tolerances**, stated in each row's documentation: statistics and noise estimates to 1e-10
  relative against an open reference; registration to 0.01 pixel on synthetic frames;
  integration against an open reference to 1e-6 relative in `f32`; against PixInsight, by
  agreement within a stated per-pixel difference after the same stretch.

## How a PixInsight user's work reads in Baryon

A PixInsight user calibrates, registers and integrates with WBPP's window, then works on the
stack process by process. In Baryon the same work is a program, and the application (4.9.27 to
4.9.30) drives the same functions. The prototype, with the library's module name still to be
chosen (question 1; `astrophoto` here):

```python
from astrophoto import background, calibrate, color, files, integration, register, stretch


def main() -> Raises[None, OSError]:
    masters = calibrate.masters(bias="bias/*.fits", darks="darks/*.fits", flats="flats/*.fits")
    frames = calibrate.apply(files.glob("lights/*.fits"), masters)
    reference = register.best_reference(frames)
    aligned = register.align(frames, reference)
    stack = integration.integrate(
        aligned,
        rejection=integration.WinsorizedSigma(low=4.0, high=3.0),
        weights=integration.PsfSignalWeight(),
    )
    image = background.subtract(stack.image, background.Polynomial(degree=2))
    image = color.neutralize_background(image)
    files.write_xisf("stack.xisf", stretch.midtones(image, stretch.auto_stf(image)))
    print(f"{stack.rejected_frames} frames rejected")
```

Pixel formulas that PixInsight users write in PixelMath are ordinary Baryon. A PixelMath
narrowband blend, `R = 0.8*$T[0] + 0.2*$T[2]`, and a stretch through a mask read:

```python
rgb = color.combine(red=0.8 * ha + 0.2 * oiii, green=oiii, blue=oiii)
stars = masks.star_mask(rgb, scale=4)
result = masks.apply(stretch.curves(rgb, saturation=1.2), mask=1.0 - stars, original=rgb)
```

What differs from PixInsight comes from Baryon itself: every step is a function a program can
call and test, settings are structs the compiler checks, and a whole session is a script that
reruns from raw frames.

## Documentation is a deliverable

Each row meets the [five documentation rules](astrobaryon-roadmap.md#documentation-is-a-deliverable)
AstroBaryon's rows meet, with PixInsight in AstroPy's place, plus one: the source of every
method, as [Clean-room rules](#clean-room-rules) point 3 asks. The transition guide maps each
PixInsight process and each of its parameters to its Baryon function and argument, or says it
is not provided and why. Row 4.9.2 builds the guide's frame and a coverage list of the processes
in the table above, checked in CI.

## Not planned

| Part | Why |
| --- | --- |
| The machine-learning tools and MARS-based correction | See [Unpublished and restricted](#unpublished-and-restricted) |
| Reading PixInsight's `.xpsm`, `.xosm` and process icon files | Private formats defined only by PixInsight's code |
| Running PixInsight modules or PJSR scripts | Forbidden by the PCL licence |
| Camera and mount control, scheduling | Acquisition, which PixInsight does not do either |
| PixInsight's update and repository system | Baryon's packages (4.3) cover distribution |

## Open questions for the chief designer

The plan assumes the recommended option of each; none blocks this plan's pull request.

1. **Names.** Recommended: Baryon's own descriptive names for the library's module, functions
   and arguments, with a transition table from each PixInsight process and parameter. For: the
   licence forbids using "PixInsight" to promote derived products, the third-party tool names
   are trademarks, and names like `integration.integrate(rejection=WinsorizedSigma())` read
   better in code than `ImageIntegration`. Against: PixInsight users search by process name, so
   the guide must be good. The other option, PixInsight's process and parameter names as
   functions, is not recommended: it ties Baryon's API to a proprietary product's, with no
   licence behind it as AstroPy's and Photutils' had. The module name itself goes with D.37.
2. **Machine-learning tools.** Recommended: classical published methods now, and an open learned
   denoiser, deconvolver and star remover later on the deep learning library (4.4), trained on
   data with a known licence. Not recommended: leaving them out for good, which drops tools most
   users now run; or calling RC Astro's binaries, which is interop with closed software.
3. **Star catalogue data.** Plate solving and spectrophotometric colour calibration need Gaia
   DR3, which ESA distributes under CC BY-NC 3.0 IGO, a non-commercial licence. Recommended: do
   not carry Gaia in the repository or release; the library reads catalogue files the user
   downloads, with a how-to page, as the AstroBaryon name lookup does. Not recommended:
   carrying an extract with a non-commercial exception to rule 6, which makes part of every
   Baryon download non-commercial.
4. **Validation against PixInsight.** Recommended: validate first against the methods and open
   implementations, and add PixInsight's own outputs when someone with a PixInsight licence
   records them, if its end-user licence allows that use. Not recommended: making PixInsight's
   outputs the gate for every row, which ties progress to a licence and a person.
