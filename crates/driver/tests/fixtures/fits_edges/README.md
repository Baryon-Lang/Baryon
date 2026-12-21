# HDUs counted from the end

`hdus.fits` holds five HDUs, for the test `a_negative_hdu_counts_from_the_end` of
[`tests/build/fits_edges.rs`](../../build/fits_edges.rs) (roadmap 1.9.1250): an empty primary
HDU, the 16-bit image `[10 11]`, a table with the column `a` of 5 and 6, the tile-compressed
image `[[0 1 2] [3 4 5]]` and the 16-bit image `[20 21]`. [`record.py`](record.py) writes it
with AstroPy and checks what AstroPy reads from each by its negative number.
