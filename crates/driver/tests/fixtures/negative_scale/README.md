# Stored zeros with a negative scale

`table.fits`, two 16-bit columns, and `image.fits`, a 16-bit image, hold 0, 3 and -4 with a scale
of -2 (roadmap 1.9.2011). AstroPy 8.0.3 reads the 0 as -0.0 where there is no offset, since it
adds only an offset that is not 0. `record.py` writes both files and prints what AstroPy reads.
