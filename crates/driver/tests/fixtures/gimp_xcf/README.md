# Files that GIMP saved

XCF files from GIMP 3.2.2 and what GIMP shows for each, which
[`../../build/gimp_xcf.rs`](../../build/gimp_xcf.rs) compares with `images_xcf` and `xcf_read` of the
image library (roadmap 4.8.18.1). GIMP is run as a finished program and its source is never read, as
[`../gimp/README.md`](../gimp/README.md) says. The format is read from
[the specification GIMP publishes](https://developer.gimp.org/core/standards/xcf/).

| File | What it is |
| --- | --- |
| `layers.xcf`, `layers.npy` | 70 by 66 pixels, so four tiles: groups, one that passes through, one with a mask and one that is empty; layers over the edge, hidden, masked, with a mask turned off, and with six modes |
| `zlib.xcf`, `plain.xcf` | The same with the other two kinds of tile, packed by `record.py` and opened by GIMP, which shows the same picture |
| `rgb-*.xcf`, `gray-*.xcf`, `indexed.xcf` | 9 by 7 pixels in every kind of sample GIMP has |
| `extras.xcf` | What a file holds beside its layers: guides, a path, a channel, a text, locks |
| `small.npy` | What GIMP shows for those 26 files, as red, green, blue and alpha in linear light |
| `old-mode.xcf`, `dissolve.xcf`, `erase.xcf`, `blend-space.xcf`, `composite-space.xcf`, `effect.xcf`, `floating.xcf` | Files that are refused, because a stack of layers cannot make their picture |
| `main.byn`, `printed.txt` | The program that opens them all, and what it prints |
| `write.byn`, `written-*.xcf` | The program that writes four of the stacks as new files (roadmap 4.8.18.3), and those files, for which GIMP shows the same picture to the bit |
| `tell.byn` | Prints a stack, for both programs |
| `record.py`, `inside_gimp.py` | The scripts that write the files, the second run by GIMP |
| `check_written.py` | Has GIMP open the files of `write.byn` and compares |

The pictures are within 2e-6 on a scale of 1, and within 3e-5 where a mode works in LCh. GIMP rounded
what it shows of `extras.xcf` and `indexed.xcf` to 8 bits.

## Read off GIMP's files

The specification leaves these open:

| What | Found |
| --- | --- |
| The version after `v003` | `v` and three digits |
| Where the places in `PROP_ITEM_PATH` start | At 0, from the top; a group comes before its layers |
| Where a layer in a group lies | Its offsets count from the picture's corner, as those of the group do |
| How large a group and its mask are | As large as its layers together, hidden ones too; an empty group is 1 by 1 |
| The space of each mode when it is left to GIMP | The table `modes` in `images_xcf` |
| What a mask holds in a file of linear or sRGB samples | Shares that count as they are, in both |
