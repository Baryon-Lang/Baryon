# `images` against Pillow

This benchmark times `images` against Pillow 13.0.0 on a drawn picture of 24 megapixels, 6000 by
4000 pixels of 8-bit RGB (roadmap 4.6.3.4). `main.byn` draws the picture, saves it, opens it, turns
it into floats and makes it grey, each the fastest of three. `run.py` builds and runs it, then times
Pillow at the same steps on the file it wrote, with both at the default compression level, 6.

Run it from this directory with Pillow and NumPy installed; it takes about a minute:

```sh
python3 run.py            # or: python3 run.py ../../target/release/baryon
```

## Results

Linux x86-64, a shared cloud machine with 4 cores, 2026-12-25. Times on it vary by about a tenth.

| Step | Baryon (s) | Pillow (s) | Baryon / Pillow |
| --- | --- | --- | --- |
| `save` | 1.00 | 8.21 | 0.12 |
| `open` | 0.60 | 0.41 | 1.47 |
| `to_array(f32)` | 0.08 | 0.19 | 0.40 |
| `convert(L)` | 0.02 | 0.06 | 0.25 |

The file is 32.5 MB from Baryon and 34.0 MB from Pillow.

- **Saving uses every core**, where Pillow uses one. The rows are filtered at the same time, and
  compressed in pieces of 1 MiB; the file is the same however many cores there are. On one core
  Baryon takes 2.7 s.
- **The search for matches skips most candidates.** zlib walks up to 128 earlier positions that
  share three bytes, and in a photograph's rows then drops every match shorter than six. Baryon
  looks only at positions that share six, and counts the steps zlib would have taken, so the file
  is the one that walk gives (roadmap 4.8.107). Before that, saving took 3.6 s on 4 cores and 13 s
  on one.
- **Opening uses one core** in both, since each byte of a compressed file depends on those before
  it.
