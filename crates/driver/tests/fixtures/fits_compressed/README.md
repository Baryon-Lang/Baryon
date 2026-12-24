# Tile-compressed FITS images

The files here are tile-compressed images that AstroPy 8.0.3 wrote with `fits.CompImageHDU`,
for the tests in [`tests/build/fits_compressed.rs`](../../build/fits_compressed.rs)
(roadmap 4.2.5.3). [`record.py`](record.py) writes them all again, and `compressed.txt`, the
pixels AstroPy reads from each image.

| File | Holds |
| --- | --- |
| `NOCOMPRESS.fits`, `GZIP_1.fits`, `GZIP_2.fits` | An empty primary HDU, then 24 images: `u8`, `i8`, `i16`, `u16`, `i32`, `u32`, `i64` and `u64` whole numbers of rank 1, 2 and 3 in tiles of many shapes, and `f32` and `f64` floats quantized without dithering, with `SUBTRACTIVE_DITHER_1` and `SUBTRACTIVE_DITHER_2`, with NaNs, at another quantize level and losslessly |
| `RICE_1.fits` | The same but the 64-bit whole numbers, which Rice does not code, and a tile of more than 10,000 dithered pixels, which runs off the end of the dither's random numbers |
| `PLIO_1.fits` | Eight masks: runs of values from 0 to 16,777,215, single pixels, and a tile of 18,000 pixels |
| `HCOMPRESS_1.fits` | Thirteen images of whole numbers and floats in tiles of 5 to 64 rows (roadmap 4.2.5.4), four of them with a scale that loses detail, one of these 3.5, and one with a scale of -3, which loses none |
| `smoothed.fits` | An 8 by 8 image that lost detail and asks for smoothing on reading, which is not read yet |
| `compressed.txt` | One line an image: its file, HDU, how the test reads it, its rank, shape and pixels |
| `compressed.byn` | The program that reads every image and compares it with `compressed.txt` |
