# Damaged FITS files

The files here are FITS files crafted to break a reader, one for each of Neon's issues #1733 to
#1745, for the test `damaged_compressed_images_raise_before_reading` in
[`tests/build/fits_compressed.rs`](../../build/fits_compressed.rs) (roadmap 1.9.1214 to
1.9.1226), and of #1790 to #1793, for `codec_bytes_no_coder_writes_read_as_in_astropy` in
[`tests/build/fits_edges.rs`](../../build/fits_edges.rs) (roadmap 1.9.1264 to 1.9.1267).
[`record.py`](record.py) writes them all again with the standard library alone.

| File | Holds | Issue |
| --- | --- | --- |
| `slash_in_extname.fits` | A primary image whose `EXTNAME` is `'A/B'` and whose `CHECKSUM` and `DATASUM` are wrong | #1733 |
| `too_many_pixels.fits` | A compressed image of 10^12 pixels in 8 bytes of tiles | #1734 |
| `blank_and_huge.fits` | A blank `HCOMPRESS_1` tile that claims 60,000 by 60,000 pixels in 26 bytes | #3148 |
| `not_simple_and_huge.fits` | A compressed image that claims 9 * 10^12 pixels, after a primary header with `SIMPLE = F` | #3702 |
| `dither_without_quotes.fits` | A compressed image of floats whose `ZQUANTIZ` is a name without quotes | #3714 |
| `too_many_axes.fits` | A table with `NAXIS = 999999999` | #1735 |
| `short_row.fits` | A compressed image whose rows are 4 bytes, too short for a descriptor | #1736 |
| `huge_descriptor.fits` | A `Q` descriptor whose count is 2^62 | #1737 |
| `overflowing_axes.fits` | A primary image of 10^10 by 10^10 bytes | #1738 |
| `plio_before_first.fits` | A `PLIO_1` tile that sets a pixel before its first | #1739 |
| `non_ascii_header.fits` | A primary image whose header holds `é`, two bytes in UTF-8 | #1740 |
| `text_zscale.fits` | A compressed image whose `ZSCALE` column holds text | #1741 |
| `missing_tform.fits` | A compressed image with no `TFORM1` | #1742 |
| `largest_i64.fits` | A `GZIP_1` tile of 16-bit pixels holding the largest and smallest `i64` | #1743 |
| `infinite_setting.fits` | A compressed image whose `ZVAL1` is `inf` | #1744 |
| `odd_tile_length.fits` | A `GZIP_1` tile of four floats that holds 10 bytes | #1745 |
| `nan_zblank.fits` | A quantized tile whose `ZBLANK` column holds NaN | #1790 |
| `smallest_seed.fits` | A dithered tile whose `ZDITHER0` is the smallest `i64` | #1791 |
| `largest_seed.fits` | Two dithered tiles whose `ZDITHER0` is the largest `i64` | #1791 |
| `plio_unknown_code.fits` | A `PLIO_1` tile with the instruction code 15, which means nothing | #1792 |
| `rice_unused_bytes.fits` | A `RICE_1` tile with a reserved split and bytes after its last pixel | #1793 |
| `rice_split_30.fits` | A `RICE_1` tile with the reserved split 30 | #1793 |
