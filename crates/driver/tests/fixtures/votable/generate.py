"""Write the VOTable files of this directory with AstroPy 8.0.3.

Run as `python3 generate.py` in an environment with `astropy==8.0.3`. `README.md` says what each
file holds and which test reads it.
"""

import gzip
import warnings
from pathlib import Path

import numpy as np
from astropy import units as u
from astropy.io.votable import from_table
from astropy.io.votable.tree import Resource, VOTableFile
from astropy.table import MaskedColumn, Table

HERE = Path(__file__).parent

# The unit of each column of `units.vot`: some that VOUnits has, some it writes another way.
UNITS = {
    "speed": "km / s", "motion": "mas / yr", "flux": "erg / (Angstrom s cm2)", "wave": "micron",
    "pressure": "bar", "volume": "l", "angle": "uas", "ratio": "", "count": "ct / s",
    "mass": "solMass / yr", "root": "Jy(1/2) / Hz(1/2)", "far": "Mpc", "energy": "MeV",
    "force": "dyn", "tone": "Ms", "bright": "mag / arcsec2", "depth": "dm", "light": "ph / pix",
}

# A table as an archive serves it, which AstroPy reads and does not write: elements with a prefix,
# notes, a frame and a time scale, numbers that stand for missing ones, and every kind of markup.
ARCHIVE = """<?xml version="1.0" encoding="UTF-8"?>
<!-- an archive's answer -->
<vot:VOTABLE version="1.3" xmlns:vot="http://www.ivoa.net/xml/VOTable/v1.3">
<vot:RESOURCE type="results">
<vot:INFO name="QUERY_STATUS" value="OK"/>
<vot:COOSYS ID="GAIADR3" epoch="J2016.0" system="ICRS"/>
<vot:TIMESYS ID="T" refposition="BARYCENTER" timeorigin="2455197.5" timescale="TCB"/>
<vot:TABLE ID="stars" name="near">
<vot:DESCRIPTION>
 Stars &amp; more
</vot:DESCRIPTION>
<vot:PARAM name="radius" datatype="double" value="0.5" unit="deg"/>
<vot:FIELD ID="col1" name="source_id" datatype="long" ucd="meta.id"/>
<vot:FIELD ID="col2" name="ra" datatype="double" unit="deg" ref="GAIADR3">
<vot:DESCRIPTION>Right ascension</vot:DESCRIPTION>
<vot:VALUES><vot:MIN value="0"/></vot:VALUES>
</vot:FIELD>
<vot:FIELD ID="col3" name="B-V" datatype="float" unit="mag"/>
<vot:FIELD ID="col4" name="visits" datatype="int"><vot:VALUES null="-99"/></vot:FIELD>
<vot:FIELD ID="col5" name="pm" datatype="double" unit="mas.yr-1"><vot:VALUES null="0"/></vot:FIELD>
<vot:FIELD ID="col6" name="rate" datatype="double" unit="'electron'.s**-1"/>
<vot:FIELD ID="col7" name="variable" datatype="boolean"/>
<vot:FIELD ID="col8" name="note" datatype="unicodeChar" arraysize="*"/>
<vot:FIELD ID="col9" name="when" datatype="char" arraysize="12*" unit="&quot;h:m:s&quot;"/>
<vot:FIELD ID="col10" name="logg" datatype="float" unit="log(cm.s**-2)"/>
<vot:FIELD ID="col11" name="pair" datatype="double" arraysize="2"/>
<vot:FIELD ID="col12" name="flags" datatype="short"/>
<vot:DATA><vot:TABLEDATA>
<vot:TR><vot:TD>5853498713190525696</vot:TD><vot:TD> 217.39 </vot:TD><vot:TD>1.82</vot:TD>\
<vot:TD>-99</vot:TD><vot:TD>1.5e3</vot:TD><vot:TD>2</vot:TD><vot:TD>T</vot:TD>\
<vot:TD><![CDATA[a<b]]> &amp; &#233;<!-- no --> </vot:TD><vot:TD>14:29:42</vot:TD><vot:TD>5</vot:TD>\
<vot:TD>1 2</vot:TD><vot:TD>0x1F</vot:TD></vot:TR>
<!-- between rows -->
<vot:TR>
 <vot:TD>-1</vot:TD><vot:TD/><vot:TD>NaN</vot:TD><vot:TD>7</vot:TD><vot:TD>0.0</vot:TD>
 <vot:TD>+InF</vot:TD><vot:TD>?</vot:TD><vot:TD></vot:TD><vot:TD></vot:TD><vot:TD></vot:TD>
 <vot:TD></vot:TD><vot:TD>-3</vot:TD>
</vot:TR>
<vot:TR><vot:TD>3</vot:TD><vot:TD>1e-3</vot:TD><vot:TD>null</vot:TD><vot:TD>8</vot:TD>\
<vot:TD>-2</vot:TD><vot:TD>-InF</vot:TD><vot:TD>false</vot:TD><vot:TD>one two</vot:TD>\
<vot:TD>1:2:3</vot:TD><vot:TD>4.5</vot:TD><vot:TD>3 4</vot:TD><vot:TD>0</vot:TD></vot:TR>
</vot:TABLEDATA></vot:DATA>
</vot:TABLE>
</vot:RESOURCE>
</vot:VOTABLE>
"""


def one_of_several(rows, unit, identity, name):
    """A table of `several.vot`: `rows` rows, with its angles in `unit`."""
    numbers = np.arange(rows)
    table = Table({"id": numbers + 10 * rows, "wide": numbers * 0.5 * unit})
    element = next(from_table(table).iter_tables())
    element.ID, element.name = identity, name
    return element


def several():
    """Write `several.vot`: three tables in two resources, the second without an `ID`."""
    file, first, second = VOTableFile(), Resource(), Resource()
    file.resources.extend([first, second])
    middle = one_of_several(2, u.deg, None, "middle")
    middle.format = "binary2"
    first.tables.extend([one_of_several(3, u.arcmin, "stars", "s"), middle])
    second.tables.append(one_of_several(4, u.arcsec, "far", "f"))
    file.to_xml(str(HERE / "several.vot"))
    for table_id in [0, 1, 2, "stars", "middle", "far"]:
        table = Table.read(HERE / "several.vot", table_id=table_id)
        print(table_id, list(table["id"]), table["wide"].quantity.to("arcmin"))


def main() -> None:
    """Writes every file."""
    warnings.simplefilter("ignore")
    units = Table()
    for at, (name, unit) in enumerate(UNITS.items()):
        kind = "f4" if name == "flux" else "f8"
        units[name] = np.array([at + 0.1, -at * 1e6 / 3.0, np.nan], dtype=kind)
        units[name].unit = u.Unit(unit)
    units.write(HERE / "units.vot", format="votable", overwrite=True)

    stars = Table()
    stars["name"] = np.array(["Véga <&>", "", 'it"s 𝛼'])
    stars["pair"] = np.array([[1.0, 2.0], [3.0, 4.0], [5.0, 6.0]])
    stars["plx"] = np.array([130.23, np.nan, -1.5e-300]) * u.mas
    stars["B-V"] = np.array([0.0, np.inf, 0.1], dtype="f4")
    stars["id"] = MaskedColumn(np.array([2**62 + 1, 0, -5]), mask=[False, True, False])
    stars["id"].meta["values"] = {"null": -99}
    stars["good"] = MaskedColumn(np.array([True, False, False]), mask=[False, False, True])
    stars["byte"] = np.array([1, 255, 0], dtype="u1")
    stars["short"] = np.array([-1, -32768, 32767], dtype="i2")
    stars["int"] = np.array([-1, -(2**31), 2**31 - 1], dtype="i4")
    for form in ["tabledata", "binary", "binary2"]:
        given = {"format": "votable", "tabledata_format": form, "overwrite": True}
        stars.write(HERE / f"{form}.vot", **given)

    (HERE / "archive.vot").write_bytes(ARCHIVE.encode())
    (HERE / "archive.vot.gz").write_bytes(gzip.compress(ARCHIVE.encode(), mtime=0))
    print(Table.read(HERE / "archive.vot", format="votable"))
    for form in ["tabledata", "binary", "binary2"]:
        print(Table.read(HERE / f"{form}.vot", format="votable"))
    several()


main()
