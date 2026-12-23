# Pictures moved by a transform

What [`../../build/image_transforms.rs`](../../build/image_transforms.rs) checks
`images.transforms` against (roadmap 4.8.9.2, 4.8.9.3, 4.9.9.1 and 4.9.9.2).

| File | What it is |
| --- | --- |
| `moves.txt` | 200 moves of a picture of noise, 13 by 17 pixels. Each line holds a name, the kernel, the clamp, whether there are holes, whether flux is conserved, the fill, the new height and width, the nine numbers of the matrix, and every other pixel of every other row |
| `record.py` | The NumPy program that writes `moves.txt`, from the published formulas [the reference](../../../../../docs/reference/images-transforms.md#sources) names |
| `moves.byn` | The program that makes the same moves and compares, then moves pictures with alpha and flat fields, and tries each error |
| `points.txt` | 45 pairs of lists of places, exact and with scatter, for each `Motion`, and the best matrix SciPy's `least_squares` finds for each |
| `record_points.py` | The program that writes `points.txt` |
| `points.byn` | The program that finds the same transforms, compares, and tries each misuse |
| `match.byn` | The program that pairs the stars of drawn frames with `match_stars` and counts the right, wrong and refused matches (roadmap 4.9.9.1), then tries each misuse |
| `phase.byn` | The program that finds the shift between drawn planets and drawn ground with `match_frames` (roadmap 4.9.9.2), then tries each misuse |
| `stars.byn` | The program that moves drawn stars and noise and prints the numbers in the reference's tables |

## Regenerating

With NumPy and SciPy installed, run `python3 record.py` and `python3 record_points.py` in this
directory.
