# Photoshop files

Files of Photoshop, of GIMP 3.2.2 and of Baryon, and the pictures they make, which
[`../../build/photoshop.rs`](../../build/photoshop.rs) compares with `open_layers`, `merge_layers`,
`save_layers` and `Editor` of the image library (roadmap 4.8.23.1, 4.8.23.3 and 4.8.23.4). The format is read from Adobe's
[Photoshop File Formats Specification](https://www.adobe.com/devnet-apps/photoshop/fileformatashtml/).
GIMP is run as a finished program, as [`../gimp/README.md`](../gimp/README.md) says, and so is
[psd-tools](https://github.com/psd-tools/psd-tools) 1.29.

| File | What it is |
| --- | --- |
| `locked.psd`, `blendmodes.psd` | Files that Photoshop saved: drawn lines in groups inside groups, and a layer for each blend mode, all clear. From the gem `psd` 3.9.0, under the [MIT License](../../../../../THIRD-PARTY-NOTICES.md#psdrb) |
| `vivid-light.psd`, `hard-mix.psd`, `clipping-*.psd`, `mask-density-layervectormask.psd`, `layer_mask_data.psd` | Files that Photoshop saved: two modes that go their own way where a layer is black or white, layers clipped to a group that passes through and to one that lets them mix with what is below, and a painted mask and an outline on one layer. From the tests of psd-tools, under the [MIT License](../../../../../THIRD-PARTY-NOTICES.md#psd-tools) |
| `adjustment_clipping.psd`, `passthrough_clipping_mask_adjustment.psd`, `selectivecolor_rgb.psd`, `channelmixer_rgb.psd` | Files with adjustment layers that Photoshop saved: clipped ones, groups of them, one with layers clipped to it, and two kinds with their strongest settings. From the same tests |
| `vivid-flag0-fill128-16bit.psd`, `colorburn-flag1-fill204-16bit.psd`, `linearburn-flag1-fill128-baseclip-ca128-u.psd`, `lineardodge-flag0-fill128-baseclip-ca128-g.psd`, `colordodge-flag1-fill204-clip-a192.psd` | Files with a fill opacity that Photoshop saved: alone, with a layer clipped to them, and clipped themselves. `flag0` is for "Transparency Shapes Layer" off. From the same tests |
| `adjustments.psd` | Thirteen adjustment layers with the settings that Photoshop wrote, 48 colours for each, and the colours that Photoshop made of them as the flat picture. Put together by `record_adjustments.py` from files of the same tests |
| `gimp-*.psd`, `gimp-extras.psb` | Files that GIMP saved, from files of [`../gimp_xcf`](../gimp_xcf/README.md) |
| `gimp.npy` | What GIMP shows for them, one after another, as red, green, blue and alpha in linear light |
| `main.byn`, `printed.txt` | The program that opens those, and what it prints |
| `write.byn`, `written.txt` | The program that writes files with every blend mode and every way to hold a layer, and what it prints |
| `written-*.psd`, `written-stack.psb` | Those files |
| `psd_tools.npy` | What psd-tools shows for all of them but `written-float.psd`, in steps of 1/65535 |
| `damaged.byn`, `damaged.txt` | The program that cuts files short and changes their bytes, and what it prints |
| `adjust.byn`, `adjusted.txt` | The program that compares `adjustments.psd`, writes and edits adjustment layers, and what it prints |
| `fill.byn`, `filled.txt` | The program that mixes and edits layers with a fill opacity in each mode, and what it prints |
| `tell.byn` | Prints a stack and compares pictures, for the programs |
| `record.py`, `inside_gimp.py` | The scripts that write the files of GIMP and psd-tools, the second run by GIMP |
| `record_adjustments.py`, `before.byn` | The script that writes `adjustments.psd`, and the program that it asks for the colours below each adjustment |

## Read off files that Photoshop saved

A file holds a flat picture beside its layers, so each file of Photoshop says what its layers must
make. The 16 files of the gem, the 8 of Pillow's tests that can be read and the 679 of the tests of
psd-tools were compared; eighteen are kept here.

| What | Found |
| --- | --- |
| Whether light or numbers are mixed | Numbers. The half clear layers of the gem's `example.psd` are at most 0.5 of 255 from Photoshop's picture that way, and 5.1 when light is mixed |
| How close the pictures are | Within 1 of 255 for the files of the gem and of Pillow without layer effects, away from the edges of texts |
| The edges of texts | Up to 40 of 255 away. Photoshop has a setting of its own for them, "Blend Text Colors Using Gamma", which is 1.45 at first; mixed that way they agree |
| The mask of a layer that is a shape or a fill | It is in the alpha of the layer already when its flag 8 is set |
| The flat picture where it is partly clear | Laid on white, with the alpha as one more channel |
| Vivid Light | A layer that is black or white covers, whatever lies below |
| Hard Mix | Where the two numbers add up to exactly 1, the outcome is white only over more than a half |
| "Blend Clipped Layers as Group" off | The clipped layers mix with the picture and the lower layer on it, as if that had no clear part. Its alpha, mask and opacity then say how much of all this shows |
| "Transparency Shapes Layer" off too | The same, but only the mask and the opacity say how much shows |
| Layers clipped to a group that passes through | The group mixes with the picture as it does alone, and they with the outcome, as far as the group covers |
| The fill opacity in Color Burn, Linear Burn, Color Dodge, Linear Dodge and Vivid Light | The colour of the layer goes towards the one that changes nothing in the mode, white, black or the grey in the middle, by what the fill lacks, and covers as before. In 16 bits this is within 0.02 of 255 |
| The same with "Transparency Shapes Layer" off | What the alpha lacks moves the colour too, and the layer covers all |
| The same where the picture below is clear | The layer shows its own colour, as far as its alpha times the fill |
| The same with layers clipped to it | They are mixed with the layer first, at full fill, and the fill counts for the outcome |
| The mask of a layer with an outline too | The channel -2 is the painted mask with the outline cut out, and -3 the painted one. The densities of both, and their soft edges, are not in the samples |

Of the 679 files 39 are CMYK, Lab or multichannel, which are not read, and 21 have no flat picture in
colours to compare. 345 make the flat picture within 2 of 255, and 244 differ and say why in
`left_out`: most have effects. The last 30
have adjustment layers (17, below), are 2.1 of 255 away (3), have texts, whose edges are up to 40
away (3), or hold a flat picture that is not one of their layers (7).

Adobe names three more modes that take the fill opacity in a way of their own: Linear Light,
Difference and Hard Mix. No file with one of them was there to compare. The first two follow the
rule of the others, Hard Mix takes it as plain opacity, and `left_out` names all three.

## Adjustment layers

Adobe's help says what a setting is for, and the specification how it is stored, but neither has the
formulas. They were read off the files: each holds settings, the colours below and those that came
out. `images_adjusted.byn` and `images_adjustment_tables.byn` of the library hold what was found.

| What | How far from Photoshop, of 255, at most |
| --- | --- |
| Invert, brightness and contrast, channel mixer, black and white, selective colour | 2 |
| Levels, colorize | 3 |
| Exposure | 5, in the darkest colours |
| Curves | 12, in 7 pixels where the curve is steepest |
| Lightness | 4 |
| Hue and saturation | 21 for colours that are nearly grey and made much stronger, and 63 in a file with several bands. Half a step to 3 on average |
| Threshold and posterize | A whole step, in the few pixels that lie on the edge between two |
| Three files with adjustments in groups inside groups | 18 |

Photoshop does not let an adjustment change anything when it lies in a group that passes through and
has layers clipped to it, and neither does this: it is hidden, and named in `left_out`.

psd-tools shows all 26 modes and the stacks of `write.byn` within 0.8 of 255 of what Baryon does, at
8 and at 16 bits. In a picture of 32-bit floats Photoshop mixes light; psd-tools does not, so
`written-float.psd` is compared with nothing but itself.

## GIMP and these files

GIMP opens every file of `write.byn` with all its layers, groups, masks, channels and paths. Its
picture is the same in 13 modes. In the others it differs: some go past 0 and 1 there, it takes
Photoshop's Hue, Saturation, Color and Luminosity for its own LCh modes, and its Soft Light is
another one. That is why `gimp-layers.psd` is opened and listed, and its picture not compared.

A `.psb` file that GIMP 3.2.2 saves with a layer mask is damaged: neither GIMP nor any other program
tried opens it.
