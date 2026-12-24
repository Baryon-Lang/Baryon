# What ccdproc prints

Each `.byn` program reduces made camera frames with `ccdproc`, and the `.txt` file beside it is what
ccdproc 2.5.1 prints for the same program, with astroscrappy 1.3.0, AstroPy 8.0.3 and NumPy 2.5.5.

| Program | Checks |
| --- | --- |
| `combine.byn` | `Combiner` and `combine`: every method and clip, scales, masks, files |
| `steps.byn` | The overscan, trimming, bias, dark, flat, gain and uncertainty, their cards, and `ccd_process` |
| `cosmic.byn` | `cosmicray_lacosmic` with every option built, `cosmicray_median` and `ccdmask` on a frame with stars |
| `sky_flat.byn` | Frames whose stars are NaN, combined with a scale |
| `infinite.byn` | Frames with infinite pixels: every method, and a sigma clip |

`python3 -I record.py` writes the `.txt` files again, and runs the Python programs of
[the page](../../../../../docs/reference/ccd-reduction-guide.md).
