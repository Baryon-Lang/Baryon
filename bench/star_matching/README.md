# `match_stars` against astroalign

This benchmark gives the same pairs of star lists to `match_stars` of
[`images.transforms`](../../docs/reference/images-transforms.md#stars-without-a-first-guess) and to
[astroalign](https://github.com/quatrope/astroalign) 2.6.2 (Beroiz, Cabral and Sanchez 2020), each
with its own settings left as they are (roadmap 4.9.9.1). `fields.py` draws the lists, `main.byn`
matches them with Baryon, and `run.py` runs both and judges the answers.

A frame is 2000 by 1500 pixels and shows about 120 stars, few bright and many faint, unless its row
says otherwise. In most rows each frame misses 1 star in 20, holds as many false detections, and
measures places with a scatter of 0.1 pixels along x and y, and brightness to 5%.

Run it from this directory with NumPy and astroalign installed. It takes about 7 minutes, nearly all
of them astroalign's; `--count 8` takes one:

```sh
python3 run.py            # or: python3 run.py ../../target/release/baryon --count 8
```

## Results

Linux x86-64, a shared cloud machine with 4 cores, 2026-12-23. 50 pairs of each kind. An answer is
right when it puts every corner of the first frame within 10 pixels of its true place, and the error
is how far off the worst corner is, the median over the right answers. A pair in neither count was
refused.

| Pairs | Baryon right | wrong | error, pixels | ms | astroalign right | wrong | error, pixels | ms |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| turned | 50 | 0 | 0.06 | 11.67 | 50 | 0 | 0.10 | 102.17 |
| scaled | 50 | 0 | 0.14 | 3.01 | 21 | 0 | 0.31 | 744.46 |
| mirrored | 50 | 0 | 0.05 | 7.14 | 0 | 0 | - | 1684.68 |
| 3 in 10 missing, 3 false | 50 | 0 | 0.13 | 4.46 | 31 | 0 | 0.24 | 669.71 |
| 5 in 10 missing, 5 false | 45 | 0 | 0.22 | 4.39 | 2 | 0 | 0.66 | 1583.16 |
| half overlap | 50 | 0 | 0.08 | 6.85 | 48 | 0 | 0.17 | 217.36 |
| quarter overlap | 50 | 0 | 0.18 | 4.47 | 34 | 0 | 0.30 | 605.74 |
| errors of 0.7 pixels | 50 | 0 | 0.32 | 8.05 | 50 | 0 | 1.07 | 177.41 |
| 10 stars | 50 | 0 | 0.16 | 0.46 | 50 | 0 | 0.17 | 14.69 |
| 5 stars | 50 | 0 | 0.24 | 0.04 | 34 | 0 | 0.25 | 7.30 |
| 3 stars | 41 | 0 | 0.36 | 0.03 | 48 | 0 | 0.36 | 1.40 |
| no overlap | 0 | 0 | - | 4.45 | 0 | 0 | - | 1556.85 |
| no overlap, 20 stars | 0 | 0 | - | 0.62 | 0 | 0 | - | 87.60 |

500 pairs of frames with few stars and none in common, where any answer is wrong
(`--only "no overlap, 3 stars" --count 500`, and the same with 5):

| Pairs | Baryon wrong | astroalign wrong |
| --- | --- | --- |
| no overlap, about 3 stars | 0 | 10 |
| no overlap, about 5 stars | 0 | 22 |

- **Neither gives a wrong answer for frames of many stars.** With a handful of stars astroalign
  matches some frames that have nothing in common. `match_stars` works out how likely chance is to
  give such a match, and refuses it. The price is at 3 stars, where it also refuses more true pairs.
- **astroalign does not look for mirrored frames**, so the row of those is no fault of its method.
- **The times are not of the same work.** `match_stars` tries every triangle of the 50 brightest
  stars with near neighbours, in compiled code. astroalign draws triangles at random, in Python, and
  goes on longest when it finds nothing.
- `match_stars` fits the final transform to every star of both lists, not only the 50 brightest,
  which is why its error is smaller.
