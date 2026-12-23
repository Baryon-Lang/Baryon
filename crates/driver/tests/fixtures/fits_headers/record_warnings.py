"""Writes `warnings_fits.byn` and `warnings_fits.txt`: header and card calls that make `AstroPy`
warn, as a program of ours, and the warnings `AstroPy` 8.0.3 gives for the same calls (roadmap
1.7.26). Run it here with `python3 record_warnings.py`; `warning_cases.py` says how it works."""

import sys
import tempfile
from pathlib import Path

from astropy.io import fits

sys.path.insert(0, str(Path(__file__).parents[1]))

from warning_cases import write

OURS_IMPORTS = """
import fits
"""

OURS = '''
def read(card: str) -> Raises[fits.Header, OSError]:
    """The header of a file that holds the card `card`, whatever it is."""
    records = ["SIMPLE  =                    T", "BITPIX  =                    8"]
    records.append("NAXIS   =                    0")
    records.append(card.copy())
    records.append("END")
    text = "".join([f"{record:<80}" for record in records])
    with open("faulty.fits", "w") as file:
        file.write(f"{text:<2880}")
    return fits.getheader("faulty.fits")


def verify(text: str, option: str) -> Raises[None, OSError | ValueError]:
    """Checks the card `text` of a file with `option`; `access.byn` says when that raises."""
    cards = read(text).cards
    try:
        cards[3].verify(option)
    except fits.VerifyError:
        return
'''


def read(card):
    """The header of a file that holds the card `card`, whatever it is."""
    records = ["SIMPLE  =                    T", "BITPIX  =                    8"]
    records += ["NAXIS   =                    0", card, "END"]
    text = "".join(f"{record:<80}" for record in records)
    with tempfile.NamedTemporaryFile(suffix=".fits") as file:
        Path(file.name).write_text(f"{text:<2880}")
        return fits.getheader(file.name)


def verify(text, option):
    """Checks the card `text` of a file with `option`; `record.py` says when that raises."""
    try:
        read(text).cards[3].verify(option)
    except fits.VerifyError:
        return


FAULTS = {
    "exponent": "GAIN    = 1.5e-3",
    "lower_case": "gain    = 2",
    "equal_sign": "GAIN = 3",
    "illegal": "GA.IN   = 1",
    "both": "GA.IN   = 1.5e-3",
    "sound": "GAIN    =                  1.5",
}

OPTIONS = [
    "ignore", "warn", "exception", "fix", "fix+ignore", "fix+warn", "fix+exception", "silentfix",
    "silentfix+ignore", "silentfix+warn", "silentfix+exception",
]

# The faults and options where `AstroPy` warns of a fault it cannot fix, because one it could
# comes after it, and ours raises as the option says.
RAISED = {("both", "fix"), ("both", "fix+exception")}

CASES = [
    ("long_keyword", """
        header = fits.Header()
        header["EXPOSURETIME"] = 30.0
        header["EXPOSURETIME"] = 40.0
        header["HIERARCH ESO DET DIT"] = 1.5
        header.append(("filter name", "R", "the filter"))
        header.insert(0, ("detector id", 3))
    """),
    ("long_keyword_renamed", """
        header = fits.Header()
        header["GAIN"] = 1.5
        header.rename_keyword("GAIN", "amplifier gain")
    """),
    ("card_with_a_long_keyword", 'fits.Card("exposure time", 30.0)'),
    ("duplicate", """
        header = fits.Header()
        header["GAIN"] = 1.5
        header["BIAS"] = 100
        header["DARK"] = 2.5
        header.insert(0, ("BIAS", 101))
        header.insert("DARK", ("gain", 1.6))
        header.insert("DARK", ("GAIN", 1.7), after=True)
        header.insert(-1, ("DARK", 2.6))
        header.insert(1, ("FLAT", 1))
        header.append(("FLAT", 2))
        header.insert(0, ("COMMENT", "one"))
        header.insert(0, ("COMMENT", "two"))
    """),
    ("duplicate_renamed", """
        header = fits.Header()
        header["GAIN"] = 1.5
        header["BIAS"] = 100
        header["DARK"] = 2.5
        header.rename_keyword("GAIN", "BIAS", force=True)
    """),
    ("comment_cut", f"""
        header = fits.Header()
        header.append(("GAIN", 1.5, "{'electrons per count ' * 4}"))
        header.tostring()
    """),
    ("written_with_faults", """
        read("GAIN    = 1.5e-3").tostring()
        read("gain    = 2").tostring()
        read("GA.IN   = 1").tostring()
        read("GAIN    =                  1.5").tostring()
    """),
] + [
    (f"verify_{fault}_{option.replace('+', '_')}", f'verify("{card}", "{option}")')
    for fault, card in FAULTS.items() for option in OPTIONS if (fault, option) not in RAISED
]

if __name__ == "__main__":
    write(
        Path(__file__).parent, "fits", "", CASES, ours=OURS, ours_imports=OURS_IMPORTS,
        shims={"fits": fits, "read": read, "verify": verify}, library="AstroPy", version="8.0.3",
        errors="KeyError | OSError | ValueError",
    )
