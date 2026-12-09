"""Writes the OpenNGC extract `openngc.tsv`, with OpenNGC's `LICENSE` and `AUTHORS`.

Run it in this directory with Python 3.10 or later and nothing else: `python3 generate.py`.
It downloads OpenNGC's `NGC.csv` and `addendum.csv` at the tag `TAG` from GitHub, keeps each
object's name, position and the other names it goes by, and writes one tab-separated row per
object. The release checklist (`docs/releasing.md`) runs it with the newest tag before every
release.

The extract is OpenNGC changed as the README in this folder says, under OpenNGC's own
CC-BY-SA-4.0 licence, which `LICENSE` holds word for word.
"""

import csv
import io
import urllib.request

TAG = "v20260501"  # the OpenNGC release the extract is made from
SOURCE = f"https://raw.githubusercontent.com/mattiaverga/OpenNGC/{TAG}/"


def fetch(path):
    """The text of OpenNGC's file `path` at `TAG`."""
    with urllib.request.urlopen(SOURCE + path) as response:
        return response.read().decode("utf-8")


def rows(path):
    """The rows of OpenNGC's semicolon-separated table `path`, as dictionaries."""
    return list(csv.DictReader(io.StringIO(fetch(path)), delimiter=";"))


def other_names(row):
    """The names besides its own an object goes by: Messier, NGC and IC numbers, then its
    common names."""
    names = []
    for column, prefix in (("M", "M"), ("NGC", "NGC"), ("IC", "IC")):
        for number in row[column].split(","):
            if number.strip() != "":
                names.append(f"{prefix} {number.strip()}")
    names += [name.strip() for name in row["Common names"].split(",") if name.strip() != ""]
    return names


def master(duplicate, by_name, by_messier):
    """The row of the object the duplicate (type `Dup`) row `duplicate` repeats, named by its
    NGC, IC or Messier column, or `None` when OpenNGC holds no such row."""
    for column in ("NGC", "IC"):
        number = duplicate[column].split(",")[0].strip()
        if number != "" and column + number in by_name:
            return by_name[column + number]
    return by_messier.get(duplicate["M"].strip())


def main():
    objects = rows("database_files/NGC.csv") + rows("database_files/addendum.csv")
    placed = [row for row in objects if row["RA"] != "" and row["Dec"] != ""]
    by_name = {row["Name"]: row for row in placed if row["Type"] != "Dup"}
    by_messier = {row["M"]: row for row in placed if row["Type"] != "Dup" and row["M"] != ""}
    # A duplicate's name becomes another name of the object it repeats, as an online
    # resolver answers it; a duplicate whose object is missing keeps its own row.
    extra = {}
    ordered = []
    for row in placed:
        found = master(row, by_name, by_messier) if row["Type"] == "Dup" else None
        if found is None:
            ordered.append(row)
        else:
            extra.setdefault(found["Name"], []).append(row["Name"])
    with open("openngc.tsv", "w", encoding="utf-8", newline="\n") as out:
        out.write("name\tra\tdec\tnames\n")
        for row in ordered:
            names = []
            for name in other_names(row) + extra.get(row["Name"], []):
                if name.replace(" ", "") not in [known.replace(" ", "") for known in names]:
                    names.append(name)
            names = ",".join(names)
            for cell in (row["Name"], names):
                assert "\t" not in cell and "\n" not in cell, cell
            out.write(f"{row['Name']}\t{row['RA']}\t{row['Dec']}\t{names}\n")
    with open("LICENSE", "w", encoding="utf-8", newline="\n") as out:
        out.write(fetch("LICENSES/CC-BY-SA-4.0.txt"))
    with open("AUTHORS", "w", encoding="utf-8", newline="\n") as out:
        out.write(fetch("AUTHORS"))
    print(f"openngc.tsv: {len(ordered)} objects from OpenNGC {TAG}")


main()
