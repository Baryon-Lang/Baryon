# Files that GIMP saved

XCF files from GIMP 3.2.2 and 2.8.22 and what GIMP 3.2.2 shows for each, which
[`../../build/gimp_xcf.rs`](../../build/gimp_xcf.rs) compares with `images_xcf` and `xcf_read` of the
image library (roadmap 4.8.18.1, 4.8.18.2, 4.8.18.4 and 4.8.18.6). GIMP is run as a finished program, as
[`../gimp/README.md`](../gimp/README.md) says. The format is read from
[the specification GIMP publishes](https://developer.gimp.org/core/standards/xcf/).

| File | What it is |
| --- | --- |
| `layers.xcf`, `layers.npy` | 70 by 66 pixels, so four tiles: groups, one that passes through, one with a mask and one that is empty; layers over the edge, hidden, masked, with a mask turned off, and with six modes |
| `zlib.xcf`, `plain.xcf` | The same with the other two kinds of tile, packed by `record.py` and opened by GIMP, which shows the same picture |
| `rgb-*.xcf`, `gray-*.xcf`, `indexed.xcf` | 9 by 7 pixels in every kind of sample GIMP has |
| `extras.xcf` | What a file holds beside its layers: guides, a path, a channel, a text, locks |
| `small.npy` | What GIMP shows for those 26 files, as red, green, blue and alpha in linear light |
| `older-*.xcf`, `older.npy` | Files that GIMP 2.8.22 saved, in versions 1 to 3 of the format: each of its modes in colour and in grey, groups with a masked and a hidden layer, and a palette; and what GIMP 3.2.2 shows for them |
| `dissolve.xcf` | A layer in the mode Dissolve |
| `erase.xcf`, `blend-space.xcf`, `composite-space.xcf`, `effect.xcf`, `floating.xcf` | Files that are refused, because a stack of layers cannot make their picture |
| `floating-plain.xcf` | A picture saved while what was pasted still floated above a layer and below another (roadmap 4.8.218) |
| `main.byn`, `printed.txt` | The program that opens them all, and what it prints |
| `write.byn`, `written-*.xcf` | The program that writes five of the stacks as new files (roadmap 4.8.18.3), and those files, for which GIMP shows the same picture within 1e-6 |
| `channels-*.xcf`, `channels.npy` | 70 by 66 pixels with two saved channels, a slope and an ellipse, in three kinds of sample; and how much GIMP selects by each |
| `channels.byn`, `written-channels-*.xcf` | The program that opens those and saves them again (roadmap 4.8.18.4), and the files it writes, by whose channels GIMP selects the same |
| `record_channels.py`, `inside_gimp_channels.py` | The scripts that write and check them, the second run by GIMP |
| `paths-*.xcf`, `paths-*.txt`, `paths.npy` | Files with paths: GIMP 3.2.2 saved `newer`, and GIMP 2.8.22 the three `older` ones; the points GIMP 3.2.2 finds in each; and how much it selects by the paths of `newer` |
| `paths.byn`, `written-paths.xcf` | The program that opens those and saves the newer one again (roadmap 4.8.18.6), and the file it writes, in which GIMP finds the same points and by which it selects the same |
| `record_paths.py`, `inside_gimp_paths.py`, `inside_gimp_2_8_paths.scm` | The scripts that write and check them, the last two run by GIMP |
| `texts-newer.xcf`, `texts-older.xcf` | Files with text layers (roadmap 4.8.18.7) that GIMP 3.2.2 and GIMP 2.8.22 saved |
| `texts.byn`, `texts-printed.txt`, `written-texts.xcf` | The program that reads them, writes the texts anew and saves them, what it prints, and the file, whose texts GIMP changes without moving them |
| `texts-boxes.xcf` | Texts in boxes, whose lines break by themselves (roadmap 4.8.206), saved by GIMP 3.2.2 |
| `texts_boxes.byn`, `texts-boxes-printed.txt`, `written-texts-boxes.xcf` | The program that compares where the lines lie and saves texts in boxes, what it prints, and the file, whose texts GIMP changes without changing the boxes |
| `texts-filtered.xcf` | Two texts with a shadow, an outline and more filters (roadmap 4.8.18.9), saved by GIMP 3.2.2 |
| `texts_filtered.byn`, `texts-filtered-printed.txt`, `written-texts-filtered.xcf` | The program that changes their words and saves them, what it prints, and the file, in which GIMP finds the words and the filters |
| `texts-marked.xcf` | Texts whose letters differ in size, colour and font (roadmap 4.8.236), saved by GIMP 3.2.2 |
| `texts_marked.byn`, `texts-marked-printed.txt`, `written-texts-marked.xcf` | The program that writes them anew, compares the room they take and saves them, what it prints, and the file, in which GIMP finds the looks |
| `texts-lined.xcf` | Texts with lines under and through letters (roadmap 4.8.268), saved by GIMP 3.2.2 |
| `texts_lined.byn`, `texts-lined-printed.txt`, `written-texts-lined.xcf` | The program that writes them anew, compares the rows of the lines and saves them, what it prints, and the file, in which GIMP finds the lines |
| `texts-outlined.xcf` | Texts with a line along the edges of their letters (roadmap 4.8.270), saved by GIMP 3.2.2 |
| `texts_outlined.byn`, `texts-outlined-printed.txt`, `written-texts-outlined.xcf` | The program that writes them anew, says how far that is from GIMP's, and saves them, what it prints, and the file, in which GIMP finds the outlines |
| `texts-raised.xcf` | Texts with letters above or below their line, or with space of their own between them (roadmap 4.8.272), saved by GIMP 3.2.2 |
| `texts_raised.byn`, `texts-raised-printed.txt`, `written-texts-raised.xcf` | The program that writes them anew, compares where the letters lie and saves them, what it prints, and the file, in which GIMP finds the same |
| `texts-indented.xcf` | Texts whose first lines, or those after them, begin farther in (roadmap 4.8.273), saved by GIMP 3.2.2 |
| `texts_indented.byn`, `texts-indented-printed.txt`, `written-texts-indented.xcf` | The program that writes them anew, compares where the letters lie and saves them, what it prints, and the file, in which GIMP finds the same |
| `texts-dashed.xcf` | The texts of `written-texts-dashed.xcf`, whose outlines have dashes (roadmap 4.8.275), drawn anew and saved by GIMP 3.2.2 |
| `texts_dashed.byn`, `texts-dashed-printed.txt`, `written-texts-dashed.xcf` | The program that writes these texts and compares what GIMP drew with ours, what it prints, and the file |
| `texts_alike.byn` | The program that saves a text under each kind of filter and opens it again: the picture stays the same, and the words stay where they can |
| `record_texts.py`, `inside_gimp_texts.py`, `inside_gimp_2_8_texts.scm` | The scripts that write and check them, the last two run by GIMP |
| `notes.jpg`, `notes-iptc.jpg` | Photographs made by `record_notes.py`, with the notes that Exif 3.0 describes and a caption, and with a caption in the older form of the IPTC (roadmap 4.8.24.2). The second is made and not kept |
| `notes-newer.xcf`, `notes-older.xcf`, `notes-iptc.xcf` | What GIMP 3.2.2, GIMP 2.8.22 and, of the second, GIMP 3.2.2 saved of them |
| `notes.byn`, `notes-printed.txt`, `written-notes.xcf`, `written-notes.psd` | The program that reads those and saves the notes with layers, what it prints, and the files, in which GIMP finds every note |
| `record_notes.py`, `inside_gimp_notes.py`, `inside_gimp_2_8_notes.scm` | The scripts that write and check them, the last two run by GIMP |
| `filters.xcf`, `filters-seen.xcf` | 54 layers of 16 bits, each with a filter that GIMP 3.2.2 keeps (roadmap 4.8.18.5), and what GIMP shows of each |
| `filters-more.xcf`, `filters-more-seen.xcf` | 26 more of them, with the six filters of roadmap 4.8.10.36 |
| `filters-stack.xcf`, `filters-stack-seen.xcf` | Filters one after the other, one that is off, one on a masked layer in a group, and what GIMP shows |
| `filters-parts.xcf`, `filters-parts-seen.xcf`, `filters-parts-deep.xcf`, `filters-parts-deep-seen.xcf` | Filters that change a part of a layer (roadmap 4.8.202), in 8 and 16 bits, and what GIMP shows of the files once it has opened them again |
| `filters-group.xcf`, `filters-mode.xcf`, `filters-part.xcf`, `filters-unknown.xcf` | Files whose filters are refused |
| `filters.byn` | The program that opens those for [`gimp_filters.rs`](../../build/gimp_filters.rs) |
| `filters_written.byn`, `written-filters-stack.xcf` | The program that saves the first three files again (roadmap 4.8.10.32), and one of the files it writes |
| `check_filters.py` | Has GIMP open what that program writes and compares: each of the 80 layers, and the stack, looks the same within 2e-5 |
| `effects_written.byn`, `effects-printed.txt`, `written-effects.xcf` | The program that saves a shadow, a glow and an outline of a layer as GIMP's Drop Shadow (roadmap 4.8.18.10), what it prints, and a file of it, which GIMP 3.2.2 opened and showed as here |
| `filters_odd.byn` | The program that opens files with filters that GIMP would not write, which it makes from `filters-part.xcf` |
| `filters.py`, `record_filters.py`, `inside_gimp_filters.py` | The filters with their settings, and the scripts that write the files, the last run by GIMP |
| `tell.byn` | Prints a stack, for both programs |
| `record.py`, `inside_gimp.py` | The scripts that write the files, the second run by GIMP |
| `record_older.py`, `inside_gimp_2_8.scm` | The same for GIMP 2.8, which `../gimp/prepare_gimp.sh` unpacks too |
| `check_written.py` | Has GIMP open the files of `write.byn` and compares |

The pictures are within 2e-6 on a scale of 1, and within 3e-5 where a mode works in LCh. Those of
GIMP 2.8 are within 5e-6. GIMP rounded what it shows of `extras.xcf` and of the files with a palette
to 8 bits.

Boxes along the edges of pixels select what they do in GIMP. For the curved leaf the two differ by
0.0009 in the mean and by 0.09 in the worst pixel.

GIMP 2.8 itself showed its files a little differently, because it rounded to 8 bits after every
layer: by 1 or 2 steps in most modes, by 10 at most in Dodge. In grey pictures it took the four HSV
and HSL modes for Normal, as its published description says; GIMP 3 does not, and Baryon does what
GIMP 3 does.

## Read off GIMP's files

The specification leaves these open:

| What | Found |
| --- | --- |
| The version after `v003` | `v` and three digits |
| Where the places in `PROP_ITEM_PATH` start | At 0, from the top; a group comes before its layers |
| Where a layer in a group lies | Its offsets count from the picture's corner, as those of the group do |
| How large a group and its mask are | As large as its layers together, hidden ones too; an empty group is 1 by 1 |
| The space of each mode when it is left to GIMP | The table `modes` in `images_xcf` |
| The points of a stroke | Three for each node: the handle before it, the node, the handle after it |
| What a point is in `PROP_PATHS` | 1 a node, 2 a handle, 3 the first node of one more stroke; the specification gives 0 and 1 |
| The strokes in `PROP_PATHS` | In one row. Each starts at its first node; the handle before that comes last when the stroke is closed, and is left out when it is open |
| What the length of a path counts from version 18 on | Its properties too |
| The order of the paths | The topmost first |
| The order of a layer's filters | The one used last comes first |
| The mode of a filter that is not mixed with what it changes | 62, Replace |
| The mask of a filter that changes the whole layer | One of zeros, as large as the layer |
| A colour in a filter's setting | The name of how it is written, such as `R'G'B'A float`, how many bytes follow, those, with the lowest byte first, and the length of a colour profile |
| The setting `config` of Levels, Curves and Hue-Saturation | A text of names in brackets, each with its values after it. GIMP draws a curve by the 256 `samples`, not by the points |
| The version of a filter | `1:0` for `gegl:exposure` and `0:0` for the others of the table. GIMP drops a filter with another |
| The place of a filter's mask | 0 does for the whole layer |
| Saved channels in a file of version 22 | The pointer to their pixels is enough, with nothing after it for filters: GIMP 3.2.2 opened `filters-stack.xcf`, saved again with a box and an ellipse kept as channels, without a warning, and found all filters and both channels |
| What a mask or a saved channel holds in a file of linear or sRGB samples | Shares that count as they are, in both |
