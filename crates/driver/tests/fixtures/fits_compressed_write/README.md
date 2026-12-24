# Tile-compressed FITS images to write

The files here are the images the write tests in
[`tests/build/fits_compressed.rs`](../../build/fits_compressed.rs) compress with
`fits.CompImageHDU` (roadmap 4.2.5.3), and what each written file must match.
[`record.py`](record.py) writes them again with AstroPy 8.0.3.

| File | Holds |
| --- | --- |
| `images.fits` | 48 plain images of one, two or three dimensions, one an HDU from HDU 1 on: whole numbers of all eight types, masks with runs longer than 4,095 and values up to 16,777,215, and `f32` and `f64` floats with a ramp, noise, a NaN and exact zeros |
| `readback.fits` | What AstroPy reads back from the file it writes for each image, in the same HDU |
| `cases.txt` | One line an image: its name, HDU, type, rank, codec, tile shape, quantize level, method and seed, then the check: the CRC-32 and length of AstroPy's file, which Baryon's must equal, quantized floats included; `exact` for gzip tiles, which carry the time of writing; `quantized` for quantized floats in gzip tiles, read back bit for bit as `readback.fits` holds them; or `seed`, the `ZDITHER0` AstroPy takes from the first tile's bytes, read back the same way |
| `write.byn` | The program that writes and checks every image |
