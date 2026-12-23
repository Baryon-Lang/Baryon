# What images hold in every mode

The list [`../../build/images.rs`](../../build/images.rs) checks `images` against (roadmap 4.6.3.3,
4.6.5.1 and 4.6.5.2).

| File | What it is |
| --- | --- |
| `modes.txt` | For each of the 155 PNG files of [`../png/images.txt`](../png/README.md), the mode it opens in and the CRC-32 of its samples in each of the 12 modes. Pillow 13.0.0 makes the changes among 8-bit modes; it has no 16-bit or float colour, so NumPy makes the others, from the rules [the reference](../../../../../docs/reference/images.md) states |
| `modes.byn` | The program that opens each file, converts it to every mode, and saves it and opens it again in each one PNG can hold |
| `numbers.byn` | The program that changes every 8-bit and 16-bit value to the other types and back, and tries each error |
| `pieces.byn` | The program that saves and opens pictures larger than one piece of the compressor |
| `sizes.txt` | What Pillow makes of 527 resizes, crops, pastes and turns of small pictures of noise: a CRC-32 for 8 bits, the samples for 16-bit and float |
| `sizes.byn` | The program that does the same and compares |
| `record.py` | The script that writes `modes.txt` |
| `record_sizes.py` | The script that writes `sizes.txt` |

## Regenerating

With Pillow 13.0.0, `pypng` 0.20220715.0 and NumPy installed, run this from this directory:

```sh
python3 record.py
python3 record_sizes.py
```
