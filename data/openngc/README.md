# OpenNGC extract

The NGC, IC and Messier objects of [OpenNGC](https://github.com/mattiaverga/OpenNGC), with the
other names each goes by, as one tab-separated file a Baryon program can look names up in
(roadmap 4.2.4.4, decision [0085](../../docs/decisions/0085-data-folder-outside-the-release.md)).

## Attribution and licence

OpenNGC is by Mattia Verga and the contributors in [`AUTHORS`](AUTHORS), and is licensed under
the [Creative Commons Attribution-ShareAlike 4.0 International](LICENSE) licence
(CC-BY-SA-4.0). Its credit line, as its README gives it:

```text
Credits: Mattia Verga
	https://github.com/mattiaverga/OpenNGC
```

This extract is an adaptation of OpenNGC release `v20260501` and is licensed under the same
CC-BY-SA-4.0 licence, whose full text is in [`LICENSE`](LICENSE). It is not part of Baryon's
code, is not licensed under Baryon's Apache-2.0 or MIT licences, and is not in Baryon's release
archive ([rule 6](../../CONTRIBUTING.md#rule-6-few-dependencies)).

## What was changed

[`generate.py`](generate.py) made [`openngc.tsv`](openngc.tsv) from OpenNGC's
`database_files/NGC.csv` and `database_files/addendum.csv` at the tag `v20260501`:

- Only four columns are kept: `name`, OpenNGC's `Name`; `ra` and `dec`, its `RA` (hours) and
  `Dec` (degrees) at J2000 as sexagesimal text, unchanged; and `names`, the other names the
  object goes by, separated by commas.
- `names` is built from OpenNGC's `M`, `NGC` and `IC` columns, written `M 031`, `NGC 0224` and
  `IC 0011`, and its `Common names`.
- A duplicate entry (OpenNGC type `Dup`) is folded into the object it repeats: its name becomes
  one of that object's `names`, and its own row is dropped.
- An entry with no position is dropped.
- The other columns (type, constellation, sizes, magnitudes, identifiers, notes and sources)
  are left out.

## Using it

Download this folder, or the one file `openngc.tsv`, and tell a `Catalogs` value where it is;
it is then searched after every other catalog ([Star catalogs](../../docs/reference/catalogs.md)):

```python
from astrobaryon.coordinates import Catalogs

catalogs = Catalogs()
catalogs.add_openngc("data/openngc/openngc.tsv")
m31 = catalogs.lookup("M31")  # NGC0224, at 10.684792 and 41.269056 degrees
```

## Refreshing it

Before each release, set `TAG` in `generate.py` to OpenNGC's newest tag and run
`python3 generate.py` in this folder; it needs Python 3.10 or later and the network
([release checklist](../../docs/releasing.md)). Review the difference in `openngc.tsv` as for
any data change.
