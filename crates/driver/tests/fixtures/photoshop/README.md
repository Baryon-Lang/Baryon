# Photoshop files

Files of Photoshop, of GIMP 3.2.2 and of Baryon, and the pictures they make, which
[`../../build/photoshop.rs`](../../build/photoshop.rs) compares with `open_layers`, `merge_layers`,
`save_layers` and `Editor` of the image library (roadmap 4.8.23.1). The format is read from Adobe's
[Photoshop File Formats Specification](https://www.adobe.com/devnet-apps/photoshop/fileformatashtml/).
GIMP is run as a finished program, as [`../gimp/README.md`](../gimp/README.md) says, and so is
[psd-tools](https://github.com/psd-tools/psd-tools) 1.29.

| File | What it is |
| --- | --- |
| `locked.psd`, `blendmodes.psd` | Files that Photoshop saved: drawn lines in groups inside groups, and a layer for each blend mode, all clear. From the gem `psd` 3.9.0, under the [MIT License](../../../../../THIRD-PARTY-NOTICES.md#psdrb) |
| `gimp-*.psd`, `gimp-extras.psb` | Files that GIMP saved, from files of [`../gimp_xcf`](../gimp_xcf/README.md) |
| `gimp.npy` | What GIMP shows for them, one after another, as red, green, blue and alpha in linear light |
| `main.byn`, `printed.txt` | The program that opens those, and what it prints |
| `write.byn`, `written.txt` | The program that writes files with every blend mode and every way to hold a layer, and what it prints |
| `written-*.psd`, `written-stack.psb` | Those files |
| `psd_tools.npy` | What psd-tools shows for all of them but `written-float.psd`, in steps of 1/65535 |
| `damaged.byn`, `damaged.txt` | The program that cuts files short and changes their bytes, and what it prints |
| `tell.byn` | Prints a stack and compares pictures, for the programs |
| `record.py`, `inside_gimp.py` | The scripts that write the files of GIMP and psd-tools, the second run by GIMP |

## Read off files that Photoshop saved

A file holds a flat picture beside its layers, so each file of Photoshop says what its layers must
make. The 16 files of the gem and the 8 of Pillow's tests that can be read were compared; only two
are kept here.

| What | Found |
| --- | --- |
| Whether light or numbers are mixed | Numbers. The half clear layers of the gem's `example.psd` are at most 0.5 of 255 from Photoshop's picture that way, and 5.1 when light is mixed |
| How close the pictures are | Within 1 of 255, for every file without layer effects, away from the edges of texts |
| The edges of texts | Up to 18 of 255 away. Photoshop has a setting of its own for them, "Blend Text Colors Using Gamma", which is 1.45 at first; mixed that way they agree |
| The mask of a layer that is a shape or a fill | It is in the alpha of the layer already when its flag 8 is set |
| The flat picture where it is partly clear | Laid on white, with the alpha as one more channel |

No file of Photoshop that was at hand shows pixels in a mode other than Normal. Those are checked by
psd-tools, which shows all 26 modes and the stacks within 0.8 of 255 of what Baryon does, at 8 and at
16 bits, and follow the formulas that `images_numbers` names. In a picture of 32-bit floats Photoshop
mixes light; psd-tools does not, so `written-float.psd` is compared with nothing but itself.

## GIMP and these files

GIMP opens every file of `write.byn` with all its layers, groups, masks, channels and paths. Its
picture is the same in 13 modes. In the others it differs: some go past 0 and 1 there, it takes
Photoshop's Hue, Saturation, Color and Luminosity for its own LCh modes, and its Soft Light is
another one. That is why `gimp-layers.psd` is opened and listed, and its picture not compared.

A `.psb` file that GIMP 3.2.2 saves with a layer mask is damaged: neither GIMP nor any other program
tried opens it.
