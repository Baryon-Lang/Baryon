"""Downloads the light curves the TESS period search runs on: a sample of one sector's 2-minute
light curves from the archive's public copy on Amazon S3, which needs no account.

Usage: `python3 fetch.py <directory> [--stars 1000] [--sector 20]`

The sample is every k-th star of the sector in the order of their TESS Input Catalog numbers,
which says nothing about what a star does, and the stars of `known-planets.csv`, so the search
has planets to find. `--stars 0` takes the whole sector: 19,967 stars and 38.5 GB for sector 20.
A file already there with the right size is kept. 1,000 stars are 1.9 GB.
"""

import argparse
import concurrent.futures
import csv
import pathlib
import sys
import urllib.parse
import urllib.request
import xml.etree.ElementTree as xml

HERE = pathlib.Path(__file__).resolve().parent
BUCKET = "https://stpubdata.s3.us-east-1.amazonaws.com/"
CONNECTIONS = 16


def sector_files(sector):
    """The key and size of each light curve file of `sector`, by star number."""
    found = {}
    token = None
    while True:
        query = {"list-type": "2", "prefix": f"tess/public/tid/s{sector:04}/"}
        if token:
            query["continuation-token"] = token
        with urllib.request.urlopen(BUCKET + "?" + urllib.parse.urlencode(query)) as reply:
            page = xml.parse(reply).getroot()
        space = page.tag.split("}")[0] + "}"
        for item in page.iter(space + "Contents"):
            key = item.findtext(space + "Key")
            if key.endswith("_lc.fits") and "fast" not in key:
                found[int(key.rsplit("/", 1)[1].split("-")[2])] = (
                    key, int(item.findtext(space + "Size")))
        token = page.findtext(space + "NextContinuationToken")
        if not token:
            return found


def sample(stars, known, count):
    """`count` of the star numbers `stars`: the `known` ones, and others evenly spaced."""
    ordered = sorted(stars)
    if count == 0 or count >= len(ordered):
        return ordered
    chosen = {tic for tic in known if tic in stars}
    others = [tic for tic in ordered if tic not in chosen]
    wanted = count - len(chosen)
    return sorted(chosen | {others[i * len(others) // wanted] for i in range(wanted)})


def download(directory, key, size):
    """Downloads `key` into `directory` unless it is there already, `size` bytes long."""
    path = directory / key.rsplit("/", 1)[1]
    if path.exists() and path.stat().st_size == size:
        return
    with urllib.request.urlopen(BUCKET + key) as reply:
        data = reply.read()
    if len(data) != size:
        raise OSError(f"{key}: {len(data)} bytes came, not {size}")
    path.write_bytes(data)


def main():
    """Lists the sector, picks the stars and downloads them."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("directory", type=pathlib.Path)
    parser.add_argument("--stars", type=int, default=1000)
    parser.add_argument("--sector", type=int, default=20)
    args = parser.parse_args()
    args.directory.mkdir(parents=True, exist_ok=True)
    with open(HERE / "known-planets.csv", newline="") as file:
        known = [int(row["tic"]) for row in csv.DictReader(file)]
    files = sector_files(args.sector)
    if not files:
        sys.exit(f"sector {args.sector} has no 2-minute light curves")
    chosen = [files[tic] for tic in sample(files, known, args.stars)]
    with concurrent.futures.ThreadPoolExecutor(CONNECTIONS) as pool:
        list(pool.map(lambda item: download(args.directory, *item), chosen))
    print(f"{len(chosen)} of the sector's {len(files)} stars, "
          f"{sum(size for _, size in chosen) / 1e9:.2f} GB, in {args.directory}")


if __name__ == "__main__":
    main()
