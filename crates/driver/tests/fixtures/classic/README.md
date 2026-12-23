# Classic picture formats and what the files hold

The files [`../../build/classic.rs`](../../build/classic.rs) reads (roadmap 4.8.19).

| File | What it is |
| --- | --- |
| `bmp.txt` | 60 pictures in BMP files, of every layout that is read. Each line is a name, the file in hexadecimal, the picture's height, width, channels and bits a sample, and the CRC-32 of its samples |
| `bmp_damaged.txt` | Files that are broken or use what is not supported, one or more for each rule the reader checks |
| `bmp.byn` | The program that reads both lists, cuts and changes the small files at every byte, and writes some pictures again |
| `record_bmp.py` | The script that writes both lists |
| `pnm.txt`, `pnm_damaged.txt`, `pnm.byn`, `record_pnm.py` | The same for PBM, PGM, PPM, PAM and PFM, with 83 pictures |
| `tga.txt`, `tga_damaged.txt`, `tga.byn`, `record_tga.py` | The same for TGA, with 58 pictures |
| `qoi.txt`, `qoi_damaged.txt`, `qoi.byn`, `record_qoi.py` | The same for QOI and farbfeld, with 76 pictures |
| `raster.txt`, `raster_damaged.txt`, `raster.byn`, `record_raster.py` | The same for PCX, SGI and Sun raster, with 85 pictures |
| `icons.txt`, `icons_damaged.txt`, `icons.byn`, `record_icons.py` | The same for ICO, CUR, XPM and XBM, with 35 pictures |
| `hdr.txt`, `hdr_damaged.txt`, `hdr.byn`, `record_hdr.py` | The same for Radiance HDR, with 27 pictures |
| `dds.txt`, `dds_damaged.txt`, `dds.byn`, `record_dds.py` | The same for DDS, with 73 pictures |
| `gif.txt`, `gif_damaged.txt`, `gif.byn`, `record_gif.py` | The same for GIF, with 127 pictures, 96 of them in animations. The picture noted is what is seen in the turn of the file's last |
| `bmp_printed.txt` and the other `_printed.txt` | What each program prints when all is well |
| `checks.byn` | What the programs for each format share |

## Where the expected samples come from

The scripts build each file byte by byte from the format's description, out of an array, and record
that array. So the check is against what went in, and not against another reader's opinion, but for
DDS's BC6H and BC7. Where Pillow reads the same layout, it sees the same picture, but for these:

- **BMP, channels of 5 or 6 bits:** Pillow rounds down when it spreads them over 0 to 255, and is up
  to 1 lower. Here they go to the nearest number.
- **BMP, 5 bits a colour with 1 bit of alpha:** Pillow leaves the alpha out.
- **PGM and PPM, a largest sample below 255:** Pillow rounds some samples to the other neighbour.
- **PPM, more than 8 bits:** Pillow gives 8. Here 16 are kept.
- Pillow does not read PAM and colour PFM.
- **TGA, notes that say what alpha means:** Pillow does not read them. Here colours multiplied by
  their alpha are divided by it.
- **TGA, 5 bits a colour:** Pillow is up to 1 lower, as with BMP, and takes the spare bit as alpha,
  1 for transparent. Here that bit counts only when the notes say so, and 1 is opaque.
- Pillow refuses TGA packets that go on in the next row, and some palettes.
- **Sun raster, run-length encoded with rows of an odd number of bytes:** Pillow does not expect the
  byte that fills a row up, and shifts the picture. The manual page fills every row up to 16 bits.
- **Sun raster, 32 bits a pixel:** Pillow takes the last byte for the spare one. The Encyclopedia of
  Graphics File Formats puts it first.
- **Sun raster, one bit a pixel:** that book calls 1 white. Here, as in Pillow, it is black, the ink
  on Sun's white screens.
- **SGI, 16 bits a sample:** Pillow gives 8. Here 16 are kept.
- Pillow does not read PCX without run lengths or with 3 or 4 bits in some layouts, a Sun raster of
  one bit with a palette, and SGI greys with alpha.
- **XBM:** Pillow shows a bit of 1 white. X11 draws it in the foreground colour, which is black, and
  so do web browsers and this reader.
- **Icons of 32 bits whose alpha is 0 everywhere:** Pillow shows nothing. Windows, and this reader,
  then use the rows of one bit.
- **Icons of the same size, or cursors of several sizes:** Pillow may choose another one. Here the
  largest counts, then the one with the most bits.
- Pillow does not read XPM colours given by a name, by keys for several screens or by more than 6
  digits, and XBM with numbers of 16 bits, in decimal or in capitals.
- Pillow does not read Radiance HDR.
- **GIF, pictures that leave a part of the frame empty:** Pillow fills it with the background
  colour, makes the frame larger for a picture that reaches past it, and shows another picture after
  some that are wiped. Here the empty part is clear and the frame keeps its size, as in web
  browsers: Chromium's `ImageDecoder` sees all 127 pictures as they are noted here.
- **DDS, blocks of BC1 to BC5:** the script works the colours out by the formulas, in fractions, and
  rounds once. Pillow is up to 1 off. It does not divide colours that are stored multiplied by
  alpha.
- **DDS, blocks of BC6H and BC7:** their description fixes every bit, so the pictures are those that
  the package imagecodecs gives. Pillow sees the same, but shows a block of BC7 in a mode that does
  not exist as black, where the description makes it clear.

The files whose names start with `write-` have the layout that the writer chooses, so what it writes
is compared byte for byte.

## Regenerating

With NumPy 2.5.3, Pillow 13.0.0 and, for DDS, imagecodecs 2026.11.11 installed, run a script from
this directory:

```sh
python3 record_bmp.py
python3 record_pnm.py
python3 record_tga.py
python3 record_qoi.py
python3 record_raster.py
python3 record_icons.py
python3 record_hdr.py
python3 record_dds.py
python3 record_gif.py
```
