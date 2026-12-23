# Stacks of frames

What [`../../build/image_stacking.rs`](../../build/image_stacking.rs) checks `images.stacking` against
(roadmap 4.9.10.2).

| File | What it is |
| --- | --- |
| `stacks.txt` | 60 stacks of 13 small frames with outliers and holes: mean, weighted mean and median, by five ways of clipping, of `f64` and `f32`, as they are and with a scale and an offset for each; and how many values each pixel has |
| `record.py` | The program that writes `stacks.txt` with AstroPy's `sigma_clip` and NumPy, and checks the stacks without clipping against ccdproc's `Combiner`, whose own clipping makes one pass only |
| `stacks.byn` | The program that makes the same stacks and prints the same lines |
| `misuse.byn` | The program that tries each misuse |

## Regenerating

With AstroPy and ccdproc installed, run `python3 record.py` in this directory.
