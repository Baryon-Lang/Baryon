# Pictures moved by a transform

What [`../../build/image_transforms.rs`](../../build/image_transforms.rs) checks
`images.transforms` against (roadmap 4.8.9.2).

| File | What it is |
| --- | --- |
| `moves.txt` | 200 moves of a picture of noise, 13 by 17 pixels. Each line holds a name, the kernel, the clamp, whether there are holes, whether flux is conserved, the fill, the new height and width, the nine numbers of the matrix, and every other pixel of every other row |
| `record.py` | The NumPy program that writes `moves.txt`, from the published formulas [the reference](../../../../../docs/reference/images-transforms.md#sources) names |
| `moves.byn` | The program that makes the same moves and compares, then moves pictures with alpha and flat fields, and tries each error |
| `stars.byn` | The program that moves drawn stars and noise and prints the numbers in the reference's tables |

## Regenerating

With NumPy installed, run `python3 record.py` in this directory.
