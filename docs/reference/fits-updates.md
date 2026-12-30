# Changing a FITS file in place

`fits.open(name, mode="update")` opens a FITS file to change it, as AstroPy's does (roadmap
4.2.19.16). What the program does to the headers, the images and the list of HDUs is saved to the
same file when the `with` block ends:

```python
import fits


def main() -> Raises[None, OSError | KeyError | ValueError]:
    image = Array.ones((4, 5), f32)
    fits.writeto("m31.fits", image, overwrite=True)
    with fits.open("m31.fits", mode="update") as hdul:
        hdul[0].header["OBJECT"] = "M31"
        dark: Array[f32, 2] = hdul[0].data
        hdul[0].data = dark - f32(0.25)
        hdul.append(fits.ImageHDU(image, name="RAW"))
    fits.info("m31.fits")
    print(fits.getdata("m31.fits")[0, 0])
```

It prints:

```text
Filename: m31.fits
No.    Name      Ver    Type      Cards   Dimensions   Format
  0  PRIMARY       1 PrimaryHDU       7   (5, 4)   float32
  1  RAW           1 ImageHDU         8   (5, 4)   float32
0.75
```

| Code | Does |
| --- | --- |
| `fits.open(name, mode="update")` | opens a file that is there, and may be written, else raises `OSError`. `"readonly"`, `"copyonwrite"` and `"denywrite"` are `fits.open(name)`; any other mode stops the program |
| `hdul.flush()` | saves the changes made so far. The list stays open for more |
| `hdul.close()` | saves the changes, once. What is changed after it stays in the list |
| the end of a `with` block | is `hdul.close()`, also when an error ends the block, as in AstroPy |

All that [changes a list](data-files.md#changing-the-hdus-of-a-file) can be saved: cards, `hdu.data =
image`, `append`, `insert`, `del` and an HDU put in the place of another. The file saved is
AstroPy's byte for byte, but for the time in checksum cards. An HDU that did not change is copied
as it is, and one that did gets new `CHECKSUM` and `DATASUM` cards when it had them.

**An image must be set back.** `hdul[0].data` reads a new array on each use, so a change to that
array alone is not saved. AstroPy saves it, since its HDU keeps the array:

```python
image: Array[f32, 2] = hdul[0].data
image[0, 0] = 5.0
hdul[0].data = image  # without this line the file keeps its old pixel
```

`hdul[0].data[0, 0] = 5.0` is an error that says so. A table is changed the same way: put a new
`fits.BinTableHDU` of the frame in its place, `hdul["STARS"] = fits.BinTableHDU(stars, name="STARS")`.

## What a crash or a full disk leaves

A save picks one of two ways. Neither can lose the file.

- **In place**, when only headers changed, none of them needs another block of 2,880 bytes, or one
  fewer, and no card has to move: values changed, cards added at the end, or blank cards used up, or
  taken out where `END` stays in its page. Cards are written one page of the file, 4,096 bytes, at a
  time, and each page is on the disk before the next is written. If the program is killed, the power fails or a write fails halfway,
  every header is whole, each of its cards the old one or the new one, and no pixel was touched. A
  checksum may then not fit. This relies on the system and the disk writing one page in one go, as
  common ones do.
- **A new file**, for everything else: a new image, an HDU added or taken out, a longer header, a
  card deleted before others, or, seldom, a changed card that lies across two pages. The new file
  is written beside the old one, as `.m31.fits.baryon-` and a number, sent to the disk, and only
  then takes its name, in one step. Until then the old file is untouched. When the disk is full, the
  new file is removed, `OSError` is raised, and the changes are still in the list after `flush`. A
  killed program leaves the part it wrote under that name, which can be deleted.

AstroPy writes new pixels of the same size straight over the old ones, so a crash there can leave
half of each.

- **A new file needs room** for a second copy on the same disk, and the right to make files in the
  folder. In a shared folder such as `/tmp`, where only its owner may replace a file, saving another
  user's file this way raises `OSError`. The new file keeps the old one's permissions, and its owner
  and group where the system allows it: root's program leaves a user's file theirs, and another
  user's file becomes the property of whoever saves it. When its group cannot be kept, the new one
  may do no more than everybody could. A symbolic link is followed. A file with a second hard link
  is parted from it when a new file is written, and not when it is changed in place.
- **A file that others changed.** When the HDUs of the file are no longer where they were at
  `fits.open`, as after another program wrote it, a save raises `OSError` and leaves it alone.
- **Errors.** `flush` raises `OSError`, and `fits.VerifyError` where `hdul.writeto` does, as for a
  list whose first HDU is not a primary one. `close` and the end of a `with` block raise `OSError`
  for both, so a program that only reads files has no other error to name.
- **`flush` on a list that is not open for update** warns, as in AstroPy, and `close` does nothing.
- **Cost:** of a file of 256 MB on a local disk, a card changed in place takes less than a millisecond
  once the file itself is on the disk, and a new file 330 ms. AstroPy, which does not wait for the
  disk, takes 2 and 100 ms. An HDU with a checksum is read to sum it, on every core: one of 64 MB takes
  3 ms on four cores and 11 on one, where AstroPy takes 8.

## The calls that write in one step

They keep the old file as safe (roadmap 4.2.19.17):

- **`fits.setval`, `fits.delval`, `fits.append` and `fits.update`** save as `hdul.flush` does. A
  `fits.setval` whose header keeps its length is made in place: less than a millisecond in a file of
  256 MB. The others, and a longer header, write a new file, 210 ms for the same one.
- **`writeto` with `overwrite=True`**, of an image, a table, an HDU, a list or a compressed image,
  also writes a new file and then gives it the old one's name, so a failed write or a killed program
  leaves the old file. It does not wait until the disk holds the new file, which would take most of
  the time of a program that writes many small ones. After a loss of power the disk may then hold
  neither, which depends on its file system.
- **`writeto` writes over the old file itself** when that is a device, has a second hard link, is in
  a folder where the program may make no file, or is another user's file in a shared folder such as
  `/tmp`. A failure can then leave half a file.

## Coming

The modes `"append"` and `"ostream"`, and the arguments `save_backup=` and `output_verify=`.
`memmap=` is accepted and changes nothing.
