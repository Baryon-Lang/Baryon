# ECSV header fixtures

These files check the reader and the writer of the YAML text at the top of an ECSV table (roadmap
4.2.6.1), the internal library files `yaml_nodes`, `yaml_scanner`, `yaml_reader` and `yaml_writer`,
against AstroPy 8.0.3 with PyYAML 6.0.5. `crates/driver/tests/build/yaml_headers.rs` builds
`headers.byn` with those four files beside it and compares what it prints with `expected.txt`.

| File | What it holds |
| --- | --- |
| `cases.txt` | 424 headers: 120 of random tables, which AstroPy wrote and our writer must write again byte for byte; 4 of tables with units, times, sky positions, a place on Earth and missing values, which use anchors; and 300 damaged on purpose |
| `expected.txt` | The tree PyYAML reads from each header, or `ERROR` where it refuses one or where our reader documents that it does; the lines of those written again; and one header the program builds itself |
| `kinds.txt` | 459 scalars without quotes, number, date and word shapes whole and damaged, each with the type YAML gives it |
| `headers.byn` | The program that reads, writes and checks them |
| `record.py` | The script that writes the three text files |

## Regenerating

With AstroPy 8.0.3 and PyYAML 6.0.5 installed:

```sh
cd crates/driver/tests/fixtures/ecsv_headers
python3 -W ignore record.py
```

It draws its cases from a fixed seed, so the files come out the same.
