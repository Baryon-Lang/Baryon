# `match_frames` against scikit-image

This benchmark gives the same pairs of frames to `match_frames` of
[`images.transforms`](../../docs/reference/images-transforms.md#frames-without-stars) and to
`phase_cross_correlation` of scikit-image 0.26.0, to a hundredth of a pixel, by phase, its default, and by
plain correlation, `normalization=None` (roadmap 4.9.9.2). `frames.py` draws the frames, `main.byn` matches
them with Baryon, and `run.py` runs both and judges the answers.

A frame is 240 by 200 pixels and shows a planet 120 pixels wide with belts and spots, or ground like the
Moon's that fills it. The second frame is shifted by up to 40 pixels along x and y and 1.3 times as
bright. Noise is given as a share of the brightness.

Run it from this directory with NumPy and scikit-image installed. It takes about two minutes:

```sh
python3 run.py            # or: python3 run.py ../../target/release/baryon --count 20
```

## Results

Linux x86-64, a shared cloud machine with 4 cores, 2026-12-23. 50 pairs of each kind. An answer is
right within 2 pixels, and the error is the median of the right ones. A pair in neither count was
refused.

| Pairs | Baryon right | wrong | error, pixels | ms | scikit-image, phase, right | wrong | error, pixels | ms | plain correlation, right | wrong | error, pixels | ms |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| planet, noise 2% | 50 | 0 | 0.015 | 29.2 | 50 | 0 | 0.251 | 9.1 | 50 | 0 | 0.019 | 8.6 |
| planet, noise 10% | 50 | 0 | 0.074 | 28.6 | 49 | 1 | 0.894 | 6.3 | 50 | 0 | 0.325 | 5.4 |
| planet, noise 30% | 50 | 0 | 0.237 | 34.7 | 7 | 43 | 0.968 | 6.8 | 48 | 2 | 0.844 | 5.8 |
| ground, noise 2% | 47 | 0 | 0.005 | 36.4 | 0 | 50 | - | 6.5 | 21 | 29 | 1.287 | 6.3 |
| ground, noise 10% | 50 | 0 | 0.017 | 27.9 | 3 | 47 | 1.107 | 6.4 | 27 | 23 | 1.275 | 7.9 |
| ground, noise 30% | 50 | 0 | 0.056 | 22.6 | 1 | 49 | 0.785 | 4.5 | 25 | 25 | 1.125 | 4.8 |
| ground, shifts to 80 | 22 | 0 | 0.005 | 98.7 | 1 | 49 | 1.231 | 4.5 | 16 | 34 | 1.512 | 4.6 |
| unrelated ground | 0 | 0 | - | 122.4 | 0 | 50 | - | 4.5 | 0 | 50 | - | 4.6 |
| noise alone | 0 | 0 | - | 40.8 | 0 | 50 | - | 6.8 | 0 | 50 | - | 4.4 |

- **No answer of `match_frames` is wrong.** scikit-image returns the highest peak whatever it is, so a
  program that uses it has to judge the answer itself.
- **Ground that fills the frame needs a window and a common part.** The transform takes a frame to
  go on from one edge at the other, and the step there stays in place while the ground moves.
  `match_frames` fades the edges and repeats itself on the part both frames show. scikit-image leaves
  both to its caller, so its rows show the function as called, not the best that can be done with it.
- **It takes 3 to 20 times as long**, for the repeats: at least 12 transforms, where scikit-image makes 3.
- Shifts of up to 80 pixels leave too little in common in half of the pairs, which are refused.
