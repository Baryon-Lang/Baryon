# Stacks of frames

What [`../../build/image_stacking.rs`](../../build/image_stacking.rs) checks `images.stacking` against
(roadmap 4.9.10.2 to 4.9.10.6).

| File | What it is |
| --- | --- |
| `stacks.txt` | 60 stacks of 13 small frames with outliers and holes: mean, weighted mean and median, by five ways of clipping, of `f64` and `f32`, as they are and with a scale and an offset for each; and how many values each pixel has |
| `record.py` | The program that writes `stacks.txt` with AstroPy's `sigma_clip` and NumPy, and checks the stacks without clipping against ccdproc's `Combiner`, whose own clipping makes one pass only |
| `stacks.byn` | The program that makes the same stacks and prints the same lines |
| `files` | Frames of every kind of number as FITS and `.npy`, tile-compressed ones, and files that are no frame or are cut short |
| `files.txt` | What AstroPy and NumPy read from them; `scaled.fits` is scaled as `f64`, where AstroPy gives `f32` |
| `record_files.py` | The program that writes `files` and `files.txt` |
| `files.byn` | The program that reads each file, and stacks them all with room for one row, a few and all |
| `rules.txt` | What Winsorized, linear-fit and drift clipping leave of 24 pixels of 1 to 40 frames, with outliers and holes, under a steady sky and a brightening one: how many values, and their mean. `tie` where two lines are equally good, so that either may be taken |
| `record_rules.py` | The program that writes `rules.txt`, by the published methods in NumPy |
| `rules.byn` | The program that makes the same stacks, then the worked example of AMC Technical Brief 6 and the edge cases |
| `levels.txt` | The scale, offset, weight and noise of five small frames with stars, one of them variable, one saturated and one with a missing pixel, by three calls |
| `record_levels.py` | The program that writes `levels.txt`, by the published methods in NumPy |
| `levels.byn` | The program that makes the same frames and works out the same numbers from arrays and files, then tries each misuse of `match_levels` |
| `drizzle.npy` | Four frames, moved, turned and mirrored, drizzled in four cases by STScI's `drizzle` 3.1.0: pictures and weights |
| `record_drizzle.py` | The program that writes `drizzle.npy` |
| `drizzle.byn` | The program that drizzles the same frames and compares, then what must hold for any frames, and each misuse. [`image_drizzle.rs`](../../build/image_drizzle.rs) runs it (roadmap 4.9.12) |
| `misuse.byn` | The program that tries each misuse |

## Regenerating

With AstroPy, ccdproc and `drizzle` installed, run `python3 record.py`, `python3 record_files.py`, `python3 record_rules.py`,
`python3 record_levels.py` and `python3 record_drizzle.py` in this directory.
