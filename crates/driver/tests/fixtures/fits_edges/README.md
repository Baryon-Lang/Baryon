# HDUs at the edges of a file

`hdus.fits` holds five HDUs, for the test `a_negative_hdu_counts_from_the_end` of
[`tests/build/fits_edges.rs`](../../build/fits_edges.rs) (roadmap 1.9.1250): an empty primary
HDU, the 16-bit image `[10 11]`, a table with the column `a` of 5 and 6, the tile-compressed
image `[[0 1 2] [3 4 5]]` and the 16-bit image `[20 21]`. [`record.py`](record.py) writes it
with AstroPy and checks what AstroPy reads from each by its negative number.

`empty_then_image.fits` and `no_axes_then_empty.fits` each hold an image of 0 rows and 3 columns,
the first as the primary HDU before another image, the second in HDU 1 after a primary HDU with no
axes. `fits.getdata` with no `ext` reads the empty image of both, as AstroPy does (roadmap
1.9.1309).

`no_axes_with_pcount.fits` holds an empty primary HDU, an `IMAGE` extension with `NAXIS = 0` and
`PCOUNT = 3`, the image `[1 2 3 4]` and the table of 5 and 6. No data follow a header without axes,
so the image is HDU 2 and the table HDU 3, as AstroPy counts them (roadmap 1.9.2262).
