"""Records what AstroPy 8.0.3 makes of a FITS file changed by random calls of `fits.setval` and
`fits.delval`, for the test of roadmap 4.2.5.8.

Writes `start.fits`, a file of each type of HDU, and `changes.txt`: a line a call, tab-separated,
then after each group of calls a line with the SHA-256 of the whole file, or before it a line
with the message of the `KeyError` a call raised. Writes also `sealed.fits` and
`sealed_after.fits`, for the checksum cards, `open.txt`, what `open.byn` prints, and
`made.fits`, `joined.fits` and `write.txt`, what `write.byn` writes and prints first, and
`updated.fits` and `update.txt`, what `update.byn` writes and prints. Run it with
`python record.py` where AstroPy 8.0.3 is installed; it writes next to itself.
"""

import contextlib
import hashlib
import os
import random
import shutil
import warnings
from pathlib import Path

import numpy as np
from astropy.io import fits

HERE = Path(__file__).parent
KEYWORDS = ["GAIN", "OBJECT", "FLAG", "EXPTIME", "NOTE", "gain", "AIRMASS", "ESO DET DIT", "LONG",
            "HISTORY", "COMMENT", "SITE", "BLANKS"]
PLACES = ["GAIN", "OBJECT", "FLAG", "EXPTIME", "HISTORY", "NOPE", "SITE"]
VALUES = [("int", 7), ("int", -120), ("float", 1.5), ("float", 6.02e23), ("float", 30.0),
          ("bool", True), ("bool", False), ("str", "V"), ("str", "it's a filter"), ("str", ""),
          ("str", "a value far too long for one card, " * 3 + "so it goes on")]
COMMENTS = ["", "seconds", "a note", "a comment that does not fit on the card beside its value, no"]


def start(path):
    """Writes the file every group of calls starts from."""
    header = fits.Header()
    header["OBJECT"] = "M31"
    header["EXPTIME"] = (30.0, "seconds")
    header["GAIN"] = (2, "electrons")
    header["FLAG"] = True
    header["HISTORY"] = "one"
    header["HISTORY"] = "two"
    for number in range(20):
        header[f"KEY{number}"] = number
    image = np.arange(12, dtype="f4").reshape(3, 4)
    table = [fits.Column("a", "J", array=[1, 2, 3]), fits.Column("name", "5A", array=list("xyz"))]
    scaled = fits.ImageHDU(image.astype("i2"), name="lower")
    scaled.header["BSCALE"] = 2.0
    signed = fits.ImageHDU(image.astype("i1"), name="BYTES")
    odd = fits.ImageHDU(np.zeros(5, "u1"))
    odd.header["XTENSION"] = "FOREIGN"
    holes = np.zeros((20, 30), "f4")
    holes[3, 4] = np.nan
    fits.HDUList([
        fits.PrimaryHDU(image, header),
        fits.ImageHDU(image.astype("u2"), header, name="SCI", ver=2),
        fits.ImageHDU(name="EMPTY"),
        fits.BinTableHDU.from_columns(table, header, name="CAT"),
        fits.TableHDU.from_columns([fits.Column("b", "F8.2", array=[1.0, 2.0])]),
        fits.CompImageHDU(np.zeros((20, 30), "i2"), header, name="COMP"),
        fits.CompImageHDU(np.zeros((20, 30), "u2")),
        fits.CompImageHDU(holes, name="HOLES"),
        scaled,
        signed,
        fits.ImageHDU(np.zeros(7)),
    ]).writeto(path, overwrite=True)


def sealed():
    """Writes `sealed.fits`, whose HDUs have a `CHECKSUM` and a `DATASUM` card, a `DATASUM` alone or
    a `CHECKSUM` alone, and `sealed_after.fits`, what AstroPy makes of it with the changes of
    `sealed.byn`, which touch every HDU."""
    path = HERE / "sealed.fits"
    image = np.arange(12, dtype="f4").reshape(3, 4)
    table = [fits.Column("a", "J", array=[1, 2, 3])]
    hdus = [fits.PrimaryHDU(image), fits.ImageHDU(image + 1), fits.ImageHDU(image + 2),
            fits.BinTableHDU.from_columns(table, name="CAT")]
    for hdu in hdus:
        hdu.header["OBJECT"] = "M31"
    hdus[0].add_checksum()
    hdus[0].header["GAIN"] = 2
    hdus[1].add_datasum()
    hdus[2].add_checksum(override_datasum=True)
    hdus[3].add_checksum()
    fits.HDUList(hdus).writeto(path, overwrite=True)
    after = HERE / "sealed_after.fits"
    shutil.copy(path, after)
    fits.setval(after, "OBJECT", value="Vega")
    fits.setval(after, "NOTE", value=1.5, before="CHECKSUM")
    fits.setval(after, "DATASUM", value=3, ext=1)
    fits.delval(after, "OBJECT", 2)
    for number in range(40):
        fits.setval(after, f"KEY{number}", value=number, ext=3)


def opened():
    """What `open.byn` prints, by AstroPy."""
    os.chdir(HERE)
    with fits.open("start.fits") as hdul:
        hdul.info()
        print(len(hdul), "start.fits")
        for hdu in hdul:
            print(f"[{hdu.name}]", hdu.ver, hdu.is_image)
        for key in ["PRIMARY", "sci", " Cat ", "COMPRESSED_IMAGE", "", "nope", "it's"]:
            try:
                print(hdul.index_of(key), key in hdul, hdul[key].ver)
            except KeyError as error:
                print(error.args[0], key in hdul)
        for ver in range(1, 3):
            try:
                print(hdul.index_of(("SCI", ver)), ("SCI", ver) in hdul, hdul["SCI", ver].ver)
            except KeyError as error:
                print(error.args[0], ("SCI", ver) in hdul)
        for number in [0, 1, 5, 6, 8, 9]:
            image = hdul[number].data.astype("f8")
            print(number, image.sum(), image.shape, image.sum())
        print(hdul[-1].data.astype("f8"), hdul[-5].data.max(), hdul["SCI"].data[2, 3],
              hdul["CAT"].data["a"].sum(), hdul["CAT"].data["name"][1])
        exposure = hdul["SCI"].header["EXPTIME"]
        hdul[1].header["EXTNAME"] = "NEW"
        hdul[1].header["EXTVER"] = 7
        hdul[1].header["OBSERVER"] = "me"
        print(exposure, hdul["new", 7].header["OBSERVER"], "SCI" in hdul, hdul[1].name,
              hdul[1].ver)
        hdul[0].header["EXTNAME"] = "MAIN"
        print(hdul[0].name, hdul[0].is_image, hdul.index_of("primary"))


def written():
    """What `write.byn` writes, `made.fits` and `joined.fits`, and the list it prints, by
    AstroPy. `do_not_scale_image_data` copies the scaled image as it is stored, as Baryon
    does."""
    os.chdir(HERE)
    header = fits.Header()
    header["OBJECT"] = "M31"
    header["EXPTIME"] = (30.0, "seconds")
    header["BSCALE"] = 2.0
    header["BZERO"] = 7.0
    header["EXTNAME"] = ("old", "its name")
    header["EXTVER"] = 4
    header["LONG"] = "a value far too long for one card, " * 2 + "it's"
    header.add_comment("a comment")
    header.add_history("a step")
    counts = np.arange(6)
    grid = counts.reshape(2, 3)
    primary = fits.PrimaryHDU(grid.astype("u2"), header)
    primary.header["OBSERVER"] = "me"
    hdul = fits.HDUList([primary, fits.ImageHDU(grid.astype("i2"), header, name="sci")])
    hdul.append(fits.ImageHDU(grid.astype("i4"), hdul[0].header, "it's", ver=2))
    hdul.append(fits.ImageHDU(counts.reshape(1, 2, 3)))
    hdul.append(fits.ImageHDU(counts.astype("u1"), name="U8"))
    hdul.append(fits.ImageHDU(counts.astype("i1"), name="I8"))
    hdul.append(fits.ImageHDU(grid.astype("u4")[:, ::2], name="U32"))
    hdul.append(fits.ImageHDU(grid.T.astype("u8"), name="U64"))
    hdul.append(fits.ImageHDU(grid.astype("f4"), name="F32"))
    hdul.append(fits.PrimaryHDU(grid.astype("f8")))
    hdul.append(fits.ImageHDU(name="EMPTY", header=header))
    columns = [
        fits.Column("name", "6A", array=["Vega", "Sirius"]),
        fits.Column("mag", "D", array=[0.03, -1.46]),
        fits.Column("small", "I", null=-32768, array=np.array([1, -32768], "i2")),
        fits.Column("big", "J", bzero=2**31, array=np.array([7, 9], "u4")),
        fits.Column("seen", "L", array=[True, False]),
    ]
    hdul.append(fits.BinTableHDU.from_columns(columns, header, name="stars", ver=3))
    hdul.info()
    hdul.writeto("made.fits", overwrite=True, checksum=True)
    with fits.open("start.fits", do_not_scale_image_data=True) as start:
        start[0].header["OBJECT"] = "Vega"
        joined = fits.HDUList()
        joined.append(start[3])
        joined.append(fits.ImageHDU(start[0].data, start[0].header))
        joined.append(start[8])
        joined.append(start[5])
        joined.append(fits.ImageHDU(grid.astype("f4"), name="F32"))
        joined.append(start[1])
        joined.writeto("joined.fits", overwrite=True)


def updated():
    """Writes `updated.fits` with the calls of `update.byn` and prints what that program prints."""
    path = "updated.fits"
    image = np.arange(6, dtype="f4").reshape(2, 3)
    header = fits.Header()
    header["OBJECT"] = ("M31", "the target")
    header["GAIN"] = 2.0
    solved = fits.Header()
    solved["GAIN"] = (1.5, "electrons")
    solved["CRVAL1"] = 10.7
    solved.add_history("solved")
    header.update(solved)
    stars = np.array([(b"Vega", 0.03), (b"Sirius", -1.46)], dtype=[("name", "S6"), ("mag", "f8")])
    with contextlib.chdir(HERE):
        Path(path).unlink(missing_ok=True)
        fits.append(path, image, header)
        fits.append(path, stars)
        fits.append(path, image + 1.0, header, checksum=True)
        for ver in range(1, 4):
            named = fits.Header()
            named["EXTNAME"] = "SCI"
            named["EXTVER"] = ver
            fits.append(path, np.full((2, 2), ver, "u2"), named)
        fits.update(path, np.full(3, 7, "i8"), 2)
        fits.update(path, image, header, "sci")
        fits.update(path, stars, "SCI", 2)
        fits.update(path, np.full((2, 2, 2), 0.5), header=header, ext=("SCI", 3))
        for ext in [9, "NOPE", ("SCI", 7), 0]:
            try:
                fits.update(path, np.zeros((2, 2)), ext)
            except (IndexError, KeyError) as error:
                print(error.args[0])
            except fits.VerifyError as error:
                print(str(error).strip())
        print("a table")
        with fits.open(path) as hdul:
            hdul[0].data = image[:, :2] * 2.0
            hdul[2].data = np.full((2, 2), 9, "u2")
            hdul.insert(1, fits.ImageHDU(image, name="FIRST"))
            hdul.insert(-1, fits.PrimaryHDU(image, header))
            hdul[3] = fits.ImageHDU(name="EMPTY")
            hdul["FIRST"] = fits.BinTableHDU(stars, name="CAT")
            del hdul[-1]
            hdul.insert(0, fits.ImageHDU(image))
            print(hdul[1].data.sum())
            hdul.writeto(path, overwrite=True)
        fits.info(path)


def main():
    """Writes the start file, the calls and what comes of them."""
    warnings.simplefilter("ignore")
    choose = random.Random(20261223)
    start(HERE / "start.fits")
    sealed()
    with open(HERE / "write.txt", "w") as told, contextlib.redirect_stdout(told):
        written()
    with open(HERE / "update.txt", "w") as told, contextlib.redirect_stdout(told):
        updated()
    work = HERE / "work.fits"
    lines = []
    for _ in range(60):
        shutil.copy(HERE / "start.fits", work)
        for _ in range(choose.randint(1, 5)):
            keyword = choose.choice(KEYWORDS)
            ext = choose.choice([0, 1, 2, 3, 4, 9, 10, -1])
            if choose.random() < 0.2:
                lines.append(f"delval\t{keyword}\t{ext}")
                call = lambda: fits.delval(work, keyword, ext)
            else:
                kind, value = choose.choice(VALUES)
                comment = choose.choice([None, None] + COMMENTS)
                commentary = keyword in ("HISTORY", "COMMENT")
                if commentary:
                    kind, value, comment = "str", choose.choice(["seen", "text " * 30]), None
                if comment is not None and not commentary and choose.random() < 0.2:
                    kind, value = "none", None
                # Not next to itself: AstroPy removes the card, then finds no place for it.
                places = [place for place in PLACES if place != keyword.upper()]
                before = choose.choice([None] * 3 + places)
                after = choose.choice([None] * 3 + places)
                save = kind != "none" and choose.random() < 0.3
                given = ["-" if text is None else "=" + str(text)
                         for text in (value, comment, before, after)]
                given[0] = given[0].replace("True", "T").replace("False", "F")
                lines.append("\t".join(["setval", keyword, str(ext), kind, *given, str(int(save))]))
                call = lambda: fits.setval(work, keyword, ext, value=value, comment=comment,
                                           before=before, after=after, savecomment=save)
            kept = work.read_bytes()
            try:
                call()
            except KeyError as error:
                # AstroPy writes what it had changed before the error; Baryon changes nothing.
                work.write_bytes(kept)
                lines.append(f"error\t{error.args[0]}")
        lines.append("sum\t" + hashlib.sha256(work.read_bytes()).hexdigest())
    work.unlink()
    (HERE / "changes.txt").write_text("\n".join(lines) + "\n")
    with open(HERE / "open.txt", "w") as file, contextlib.redirect_stdout(file):
        opened()


if __name__ == "__main__":
    main()
