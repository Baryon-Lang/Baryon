# Fonts for letters that `gui` lacks

`gui` draws a letter that its own font lacks with a font installed on the computer. The test
`letters_of_other_scripts_come_from_installed_fonts` in `gui_letters.rs` installs these for a
program, so that it sees the same on every machine.

| File | What it is |
| --- | --- |
| `fonts.py` | Draws the fonts, all our own, with fontTools |
| `signs.ttf` | Two Chinese signs and a Cyrillic letter that is too wide, in TrueType's format |
| `letters.otf` | The Cyrillic letter alone, in PostScript's compact format |
| `two.ttc` | A collection: a heavy font with all three, and one with a Japanese letter of its own |
