# FITS checksums

The files here check the `CHECKSUM` and `DATASUM` cards (roadmap 4.2.5.5) against AstroPy
8.0.3, in the test of [`tests/build/fits_checksum.rs`](../../build/fits_checksum.rs).
[`record.py`](record.py) writes them again with AstroPy: `python3 record.py` in this directory.

| File | Holds |
| --- | --- |
| `images.fits` | The image of each case, one HDU each from HDU 1 on |
| `astropy_<case>.fits` | What AstroPy writes for each case with `checksum=True`, its cards stamped `2026-12-19T12:00:00`: nine images through `fits.writeto`, with no header, a header whose blank cards the new cards use up, `CHECKSUM` or `DATASUM` cards already there, before, after or apart, an empty image, a cube and a header of two blocks; and two images through `CompImageHDU.writeto`, with `RICE_1` and `PLIO_1` |
| `bad_<what>.fits` | Files whose sums do not hold: a byte of data changed, a letter of a comment changed, a byte of a compressed table changed, and a `DATASUM` card left from other data |
| `checks.txt` | What AstroPy warns when it opens each file with `checksum=True`: `OK`, or its first warning |
| `checksum.byn` | The program that writes each case again as `ours_<case>.fits` and checks every file with `fits.getdata(..., checksum=True)`, printing what `checks.txt` holds |

The test compares Baryon's files with AstroPy's byte for byte, but for the time in the cards'
comments and so the 16 characters of `CHECKSUM`, which depend on it: Baryon's sums hold for
its own time, as `fits.getdata(..., checksum=True)` checks.
