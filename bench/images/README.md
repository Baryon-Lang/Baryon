# `images` against Pillow

This benchmark times `images` against Pillow 13.0.0 on a 24-megapixel photograph, 6000 by 4000
pixels of 8-bit RGB (roadmap 4.6.3.4). `main.byn` draws the picture, saves it, opens it, turns it
into floats and makes it grey, each the fastest of three. `run.py` builds and runs it, then times Pillow at the
same steps on the file it wrote, with both at the default compression level, 6.

Run it from this directory with Pillow and NumPy installed; it takes about a minute:

```sh
python3 run.py            # or: python3 run.py ../../target/release/baryon
```

## Results

Linux x86-64, a shared cloud machine with 4 cores, 2026-12-23. Times on it vary by about a tenth.

| Step | Baryon (s) | Pillow (s) | Baryon / Pillow |
| --- | --- | --- | --- |
| `save` | 5.03 | 9.39 | 0.54 |
| `open` | 0.89 | 0.55 | 1.61 |
| `to_array(f32)` | 0.18 | 0.16 | 1.13 |
| `convert(L)` | 0.07 | 0.05 | 1.55 |

The file is 32.5 MB from Baryon and 34.0 MB from Pillow.

- **Saving uses every core**, where Pillow uses one. The rows are filtered at the same time, and
  compressed in pieces of 1 MiB; the file is the same however many cores there are. On one core
  Baryon takes 21.4 s and Pillow 8.7. Most of Baryon's time goes to finding matches, one byte at a
  time, each with a bounds check.
- **Opening uses one core** in both, since each byte of a compressed file depends on those before
  it.
- The compressor before roadmap 4.6.3.4 ran on one core only, and saving took three to four times
  as long on this machine.
