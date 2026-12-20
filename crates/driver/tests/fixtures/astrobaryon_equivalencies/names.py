"""Writes `crates/driver/library/astrobaryon_units_equivalency_names.byn`: AstroPy's names for
the unit equivalencies that take a quantity, one overloaded function each, with a form for each
unit of the kinds it takes (roadmap 4.2.3.4, record 0094). Needs no AstroPy: run
`python3 names.py` from this directory after changing the units below."""

from pathlib import Path

LIBRARY = (
    Path(__file__).resolve().parents[3] / "library" / "astrobaryon_units_equivalency_names.byn"
)

# Each unit a form takes, and the unit of its kind that the kinds file's function takes, or
# `None` for that unit itself.
FREQUENCIES = [("Hz", None), ("kHz", "Hz"), ("MHz", "Hz"), ("GHz", "Hz"), ("THz", "Hz")]
WAVELENGTHS = [("AA", None), ("nm", "AA"), ("um", "AA"), ("mm", "AA"), ("cm", "AA"), ("m", "AA")]
ENERGIES = [("eV", None), ("keV", "eV")]
KINDS = {"Hz": ("hz", "frequency"), "AA": ("aa", "wavelength"), "eV": ("ev", "energy")}
VELOCITIES = {
    "doppler_radio": "the radio velocity `c (f0 - f) / f0`",
    "doppler_optical": "the optical velocity `c (λ - λ0) / λ0`",
    "doppler_relativistic": "the relativistic velocity",
}

HEADER = '''\
"""AstroPy's names for the unit equivalencies that take a quantity (roadmap 4.2.3.4, record
0094), for `astrobaryon.units`: `u.doppler_radio(rest)`, `u.doppler_optical(rest)` and
`u.doppler_relativistic(rest)` from a rest frequency, wavelength or energy,
`u.spectral_density(wav)` at a wavelength or frequency, and `u.brightness_temperature(frequency)`
with or without a beam's solid angle.

Each name is one overloaded function with a form for each unit it takes: Hz, kHz, MHz, GHz and
THz; Å, nm, µm, mm, cm and m; eV and keV. A call picks the form of its argument's unit, since
an overload is chosen by its exact type. Each form calls the one
`astrobaryon_units_equivalency_kinds` builds in Hz, Å or eV, converting a rest in another unit
of the same kind first, so such a rest can differ from AstroPy's in the last bit, where one in
Hz, Å or eV matches it exactly (that module's docstring). A quantity in another unit converts
first: `u.doppler_radio(rest.to(u.GHz))`.

GENERATED FILE: do not edit it by hand.
`crates/driver/tests/fixtures/astrobaryon_equivalencies/names.py` writes it; change that script
and run it again.

The compiler reads this file for `<std>/astrobaryon.units.byn`; a program cannot import it.
"""

from astrobaryon import units as u
from astrobaryon_units_equivalencies import Equivalencies
from astrobaryon_units_equivalency_kinds import (
    brightness_temperature_beam, brightness_temperature_one, doppler_optical_aa,
    doppler_optical_ev, doppler_optical_hz, doppler_radio_aa, doppler_radio_ev,
    doppler_radio_hz, doppler_relativistic_aa, doppler_relativistic_ev, doppler_relativistic_hz,
    spectral_density_aa, spectral_density_hz,
)
'''


def doppler(name):
    """The forms of the Doppler equivalency `name`."""
    forms = []
    for unit, base in FREQUENCIES + WAVELENGTHS + ENERGIES:
        suffix, word = KINDS[base or unit]
        argument = "rest" if base is None else f"rest.to(u.{base})"
        if not forms:
            doc = (
                f'    """AstroPy\'s `u.{name}(rest)` from a rest {word} in {unit}: a frequency, '
                f"wavelength\n    or energy and {VELOCITIES[name]}.\"\"\""
            )
        else:
            doc = f'    """`{name}` from a rest {word} in {unit}."""'
        forms.append(
            f"def {name}(rest: Quantity[u.{unit}]) -> Equivalencies:\n{doc}\n"
            f"    return {name}_{suffix}({argument})"
        )
    return forms


def density():
    """The forms of `spectral_density`."""
    forms = []
    for unit, base in WAVELENGTHS + FREQUENCIES:
        suffix, word = KINDS[base or unit]
        argument = "wav" if base is None else f"wav.to(u.{base})"
        if not forms:
            doc = (
                "    \"\"\"AstroPy's `u.spectral_density(wav)` at a wavelength in AA: flux, "
                "luminosity and\n    surface brightness per unit wavelength, per unit frequency, "
                "in photons and times the\n    wavelength or frequency, each into the "
                'others."""'
            )
        else:
            doc = f'    """`spectral_density` at a {word} in {unit}."""'
        forms.append(
            f"def spectral_density(wav: Quantity[u.{unit}]) -> Equivalencies:\n{doc}\n"
            f"    return spectral_density_{suffix}({argument})"
        )
    return forms


def brightness():
    """The forms of `brightness_temperature`, without and with a beam."""
    forms = []
    for unit, _ in FREQUENCIES:
        argument = "frequency" if unit == "GHz" else "frequency.to(u.GHz)"
        if unit == "Hz":
            one = (
                "    \"\"\"AstroPy's `u.brightness_temperature(frequency)` at a frequency in Hz: "
                "a surface\n    brightness in Jy / sr and the Rayleigh-Jeans brightness "
                'temperature in kelvins."""'
            )
            beam = (
                "    \"\"\"AstroPy's `u.brightness_temperature(frequency, beam_area)` at a "
                "frequency in Hz: a\n    flux density in janskys, or janskys per beam, and the "
                "brightness temperature in kelvins of\n    a beam of solid angle `beam_area`.\"\"\""
            )
        else:
            one = f'    """`brightness_temperature` at a frequency in {unit}."""'
            beam = f'    """`brightness_temperature` of a beam at a frequency in {unit}."""'
        forms.append(
            f"def brightness_temperature(frequency: Quantity[u.{unit}]) -> Equivalencies:\n"
            f"{one}\n    return brightness_temperature_one({argument})"
        )
        forms.append(
            f"def brightness_temperature(\n    frequency: Quantity[u.{unit}], "
            f"beam_area: Quantity[u.sr],\n) -> Equivalencies:\n{beam}\n"
            f"    return brightness_temperature_beam({argument}, beam_area)"
        )
    return forms


def main():
    forms = doppler("doppler_radio") + doppler("doppler_optical")
    forms += doppler("doppler_relativistic") + density() + brightness()
    LIBRARY.write_text(HEADER + "\n\n" + "\n\n\n".join(forms) + "\n")


if __name__ == "__main__":
    main()
