# Stacks of layers from GIMP

What GIMP 3.2.2 makes of small stacks of layers, which
[`../../build/gimp_layers.rs`](../../build/gimp_layers.rs) compares with `images_layered` of the
image library (roadmap 4.8.12.2 and 4.8.12.5). GIMP is run as a finished program and its source is never read, as
[`../gimp/README.md`](../gimp/README.md) says.

| File | What it is |
| --- | --- |
| `below.png`, `above.png`, `third.png` | Three layers of 20 by 20 colours in 16 bits, the last 100 partly clear |
| `small.png` | A layer of 11 by 9 that lies 4 to the right and 3 over the upper edge |
| `mask.npy` | A mask: four clear rows, four full ones, then shares at random |
| `layers.npy` | What each stack of `cases.py` makes, as red, green, blue and alpha in linear light |
| `changes.npy` | The lowest layer filled under a locked alpha, with two modes; a layer merged down; two layers flattened on white |
| `cases.py` | The 63 stacks: opacity, masks, offsets, every kind of compositing, groups in groups, a lowest layer that is not Normal, and the modes of GIMP 2.8 and before |
| `main.byn` | The program that puts the same stacks together and compares |
| `record.py`, `inside_gimp.py` | The scripts that write the files, the second run by GIMP |

Each picture is within 1e-5, on a scale of 1, in alpha and in colour times alpha.

## Where the rules come from

| Rule | Source |
| --- | --- |
| How a layer covers, and what each kind of compositing keeps | Published: Porter and Duff (1984); W3C, "Compositing and Blending Level 1" |
| A mask multiplies the opacity | Published: ISO 32000-1, section 11.3.7 |
| A group is one picture, made on a clear one | Published: W3C, isolated groups; ISO 32000-1, section 11.4.5 |
| A group that passes through is laid on what is below it | Published: W3C, groups that are not isolated; GIMP's manual, "Layer Groups" |
| Its opacity and mask mix the pictures before and after it | Published: follows from ISO 32000-1, section 11.4.8 |
| The lowest layer that shows covers, whatever its mode | Read off GIMP's output |
| The modes of GIMP 2.8 and before | [`../gimp/sources.md`](../gimp/sources.md) |
| Those modes keep to their own compositing, whatever the layer asks for | Read off GIMP's output |
| Locking a layer's alpha is the change as it would be, with the old alpha put back | GIMP's manual says the alpha stays; what the colour does was read off GIMP's output |
| Merging down gives the picture of the two layers alone | Read off GIMP's output |

## Where GIMP differs

A group that passes through at less than 100%, or with a mask, and holds a layer composited "clip
to layer" or "intersection": GIMP scales the alpha of everything, so at 0% the picture below is gone
as well. Baryon follows ISO 32000-1, and at 0% such a group does nothing.
