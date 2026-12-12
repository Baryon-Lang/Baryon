# Third-party notices

Baryon is licensed under the [Apache License 2.0](LICENSE) or the [MIT License](LICENSE-MIT), at
your option. This file lists every piece of third-party content the repository carries, as
opposed to a dependency `Cargo.toml` declares, with its license and the files that hold it. Each
license below permits the use made of it. [Rule 6](CONTRIBUTING.md#rule-6-few-dependencies) asks
that new content be listed here in the pull request that adds it.

## QUADPACK

The adaptive quadrature routines `dqagse`, `dqagpe`, `dqagie`, `dqk21`, `dqk15i`, `dqelg` and
`dqpsrt` of QUADPACK, and its routines for weight functions, `dqawoe`, `dqawfe`, `dqawce`,
`dqawse`, `dqc25f`, `dqc25c`, `dqc25s`, `dqk15w`, `dqwgtf`, `dqwgtc`, `dqwgts`, `dqcheb` and
`dqmomo`, by R. Piessens, E. de Doncker-Kapenga, C. Überhuber and D. Kahaner, translated to
Baryon step for step for `integrate.quad` (roadmap 3.19.4 and 3.19.5), with the Gauss-Kronrod
nodes and weights and the Clenshaw-Curtis cosines they hold. QUADPACK is in the public
domain, as Netlib distributes it, so no license applies.

| File | Holds |
| --- | --- |
| [`crates/driver/library/integrate_quadpack.byn`](crates/driver/library/integrate_quadpack.byn) | `dqk21` and `dqk15i` with their nodes and weights, `dqelg`, `dqpsrt` and the end of `dqagse`, `dqagpe` and `dqagie` |
| [`crates/driver/library/integrate_quad.byn`](crates/driver/library/integrate_quad.byn) | The bodies of `dqagse`, `dqagpe` and `dqagie` |
| [`crates/driver/library/integrate_chebyshev.byn`](crates/driver/library/integrate_chebyshev.byn) | `dqk15w` with its nodes and weights, `dqwgtf`, `dqwgtc`, `dqwgts` and `dqcheb` |
| [`crates/driver/library/integrate_oscillatory.byn`](crates/driver/library/integrate_oscillatory.byn) | `dqc25f`, with the moments it computes |
| [`crates/driver/library/integrate_fourier.byn`](crates/driver/library/integrate_fourier.byn) | `dqawoe` and `dqawfe` |
| [`crates/driver/library/integrate_weighted.byn`](crates/driver/library/integrate_weighted.byn) | `dqawce`, `dqc25c`, `dqawse`, `dqc25s` and `dqmomo` |

The source is the Fortran SciPy shipped under `scipy/integrate/quadpack/` until version 1.14.

## SciPy's FITPACK in C

The curve-fitting routines `curfit`, `fpcurf`, `fpback`, `fpchec`, `fpdisc`, `fpgivs`,
`fpknot`, `fprati` and `fprota`, and the evaluation routines `splev` and `splder`, of Paul
Dierckx's FITPACK, as SciPy 1.18.1 carries them translated to C in
`scipy/interpolate/src/dfitpack.c`, ported to Baryon step for step for `interpolate.splrep`
and `splev` (roadmap 3.21.4), with the argument checks of SciPy's wrappers in
`scipy/interpolate/_fitpack_impl.py` and `src/_fitpackmodule.c`. The C translation is part of
SciPy, under SciPy's BSD 3-clause license, whose text, from SciPy 1.18.1's `LICENSE.txt`, is:

```text
Copyright (c) 2001-2002 Enthought, Inc. 2003, SciPy Developers.
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions
are met:

1. Redistributions of source code must retain the above copyright
   notice, this list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above
   copyright notice, this list of conditions and the following
   disclaimer in the documentation and/or other materials provided
   with the distribution.

3. Neither the name of the copyright holder nor the names of its
   contributors may be used to endorse or promote products derived
   from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

| File | Holds |
| --- | --- |
| [`crates/driver/library/interpolate_fitpack.byn`](crates/driver/library/interpolate_fitpack.byn) | `fpgivs`, `fprota`, `fpback`, `fpdisc`, `fpknot`, `fprati`, `fpchec` and the interior knots of `fpcurf` |
| [`crates/driver/library/interpolate_curfit.byn`](crates/driver/library/interpolate_curfit.byn) | `curfit` and `fpcurf` |
| [`crates/driver/library/interpolate_splrep.byn`](crates/driver/library/interpolate_splrep.byn) | `splev`, `splder` and the checks of SciPy's `splrep` and `splev` |

## Apache parquet-testing

Ten Parquet files of the Apache Parquet project's
[`parquet-testing`](https://github.com/apache/parquet-testing) collection, copied unchanged
from its `data/` directory at commit `0e00127a431f83388d38eebb22cf644d06e86a15`. The tests of
`DataFrame.read_parquet` read them, as files other writers made (roadmap 3.14.6.3). They are
test data only: nothing of them is built into the compiler or into a program it compiles.

| File | Holds |
| --- | --- |
| [`crates/driver/tests/fixtures/parquet/apache/`](crates/driver/tests/fixtures/parquet/README.md#apache-files-of-other-writers) | `alltypes_plain.parquet`, `alltypes_plain.snappy.parquet`, `alltypes_dictionary.parquet`, `datapage_v2.snappy.parquet`, `delta_binary_packed.parquet`, `delta_byte_array.parquet`, `delta_encoding_optional_column.parquet`, `delta_length_byte_array.parquet`, `lz4_raw_compressed.parquet` and `rle_boolean_encoding.parquet`, and beside each a `.csv` of the values read from it |

The collection is licensed under the Apache License, Version 2.0, and carries no `NOTICE`
file. The license's text is this repository's own [`LICENSE`](LICENSE) file, word for word.
These are the only files here under that license alone: Baryon's own files are under it or
the MIT License, at the user's option.

## DejaVu Sans

The outlines, advances, kerning and character codes of DejaVu Sans, the font matplotlib draws
text in, for 135 characters: printable ASCII, the Greek letters, `×`, `−`, `°`, `±`, `µ` and `·`.
`byplot` draws text in PNG files and embeds the font in PDF files from them (decision
[0046](docs/decisions/0046-plotting.md)).

| File | Holds |
| --- | --- |
| [`crates/driver/library/dejavu_sans.byn`](crates/driver/library/dejavu_sans.byn) | The outlines and the notice below, written from matplotlib's copy of `DejaVuSans.ttf` by the script in the [plotting fixtures' README](crates/driver/tests/fixtures/plotting/README.md#dejavu-sans) |

Its notice, as the font states it:

```text
Fonts are (c) Bitstream (see below). DejaVu changes are in public domain. Glyphs imported from
Arev fonts are (c) Tavmjung Bah (see below)

Bitstream Vera Fonts Copyright
------------------------------

Copyright (c) 2003 by Bitstream, Inc. All Rights Reserved. Bitstream Vera is
a trademark of Bitstream, Inc.

Permission is hereby granted, free of charge, to any person obtaining a copy
of the fonts accompanying this license ("Fonts") and associated
documentation files (the "Font Software"), to reproduce and distribute the
Font Software, including without limitation the rights to use, copy, merge,
publish, distribute, and/or sell copies of the Font Software, and to permit
persons to whom the Font Software is furnished to do so, subject to the
following conditions:

The above copyright and trademark notices and this permission notice shall
be included in all copies of one or more of the Font Software typefaces.

The Font Software may be modified, altered, or added to, and in particular
the designs of glyphs or characters in the Fonts may be modified and
additional glyphs or characters may be added to the Fonts, only if the fonts
are renamed to names not containing either the words "Bitstream" or the word
"Vera".

This License becomes null and void to the extent applicable to Fonts or Font
Software that has been modified and is distributed under the "Bitstream
Vera" names.

The Font Software may be sold as part of a larger software package but no
copy of one or more of the Font Software typefaces may be sold by itself.

THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS
OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF COPYRIGHT, PATENT,
TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL BITSTREAM OR THE GNOME
FOUNDATION BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, INCLUDING
ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL DAMAGES,
WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF
THE USE OR INABILITY TO USE THE FONT SOFTWARE OR FROM OTHER DEALINGS IN THE
FONT SOFTWARE.

Except as contained in this notice, the names of Gnome, the Gnome
Foundation, and Bitstream Inc., shall not be used in advertising or
otherwise to promote the sale, use or other dealings in this Font Software
without prior written authorization from the Gnome Foundation or Bitstream
Inc., respectively. For further information, contact: fonts at gnome dot
org.

Arev Fonts Copyright
------------------------------

Copyright (c) 2006 by Tavmjong Bah. All Rights Reserved.

Permission is hereby granted, free of charge, to any person obtaining
a copy of the fonts accompanying this license ("Fonts") and
associated documentation files (the "Font Software"), to reproduce
and distribute the modifications to the Bitstream Vera Font Software,
including without limitation the rights to use, copy, merge, publish,
distribute, and/or sell copies of the Font Software, and to permit
persons to whom the Font Software is furnished to do so, subject to
the following conditions:

The above copyright and trademark notices and this permission notice
shall be included in all copies of one or more of the Font Software
typefaces.

The Font Software may be modified, altered, or added to, and in
particular the designs of glyphs or characters in the Fonts may be
modified and additional glyphs or characters may be added to the
Fonts, only if the fonts are renamed to names not containing either
the words "Tavmjong Bah" or the word "Arev".

This License becomes null and void to the extent applicable to Fonts
or Font Software that has been modified and is distributed under the
"Tavmjong Bah Arev" names.

The Font Software may be sold as part of a larger software package but
no copy of one or more of the Font Software typefaces may be sold by
itself.

THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT
OF COPYRIGHT, PATENT, TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL
TAVMJONG BAH BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
INCLUDING ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL
DAMAGES, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF THE USE OR INABILITY TO USE THE FONT SOFTWARE OR FROM
OTHER DEALINGS IN THE FONT SOFTWARE.

Except as contained in this notice, the name of Tavmjong Bah shall not
be used in advertising or otherwise to promote the sale, use or other
dealings in this Font Software without prior written authorization
from Tavmjong Bah. For further information, contact: tavmjong @ free
. fr.
```

## The Unicode Character Database

Which characters Python's `str.isprintable` calls not printable, as ranges of code points
derived from the Unicode Character Database, version 15.1.0, through Python 3.13's
`unicodedata`. The runtime escapes them when it writes a text as `repr` does (roadmap
1.9.176), so `print(["a b"])` prints what Python prints. The script that wrote the table
is in the file's documentation.

| File | Holds |
| --- | --- |
| [`crates/runtime/src/print/printable.rs`](crates/runtime/src/print/printable.rs) | `NOT_PRINTABLE`, 713 ranges of code points |

The Unicode Character Database is licensed under the Unicode License v3:

```text
UNICODE LICENSE V3

COPYRIGHT AND PERMISSION NOTICE

Copyright © 1991-2024 Unicode, Inc.

NOTICE TO USER: Carefully read the following legal agreement. BY
DOWNLOADING, INSTALLING, COPYING OR OTHERWISE USING DATA FILES, AND/OR
SOFTWARE, YOU UNEQUIVOCALLY ACCEPT, AND AGREE TO BE BOUND BY, ALL OF THE
TERMS AND CONDITIONS OF THIS AGREEMENT. IF YOU DO NOT AGREE, DO NOT
DOWNLOAD, INSTALL, COPY, DISTRIBUTE OR USE THE DATA FILES OR SOFTWARE.

Permission is hereby granted, free of charge, to any person obtaining a
copy of data files and any associated documentation (the "Data Files") or
software and any associated documentation (the "Software") to deal in the
Data Files or Software without restriction, including without limitation
the rights to use, copy, modify, merge, publish, distribute, and/or sell
copies of the Data Files or Software, and to permit persons to whom the
Data Files or Software are furnished to do so, provided that either (a)
this copyright and permission notice appear with all copies of the Data
Files or Software, or (b) this copyright and permission notice appear in
associated Documentation.

THE DATA FILES AND SOFTWARE ARE PROVIDED "AS IS", WITHOUT WARRANTY OF ANY
KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF
THIRD PARTY RIGHTS.

IN NO EVENT SHALL THE COPYRIGHT HOLDER OR HOLDERS INCLUDED IN THIS NOTICE
BE LIABLE FOR ANY CLAIM, OR ANY SPECIAL INDIRECT OR CONSEQUENTIAL DAMAGES,
OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS,
WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION,
ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THE DATA
FILES OR SOFTWARE.

Except as contained in this notice, the name of a copyright holder shall
not be used in advertising or otherwise to promote the sale, use or other
dealings in these Data Files or Software without prior written
authorization of the copyright holder.
```

## jplephem and AstroPy's solar system ephemeris

The method `jplephem` uses to read a JPL ephemeris (SPK) file and evaluate its segments, by
Brandon Rhodes, and the table and order in which AstroPy's `astropy.coordinates.solar_system`
adds a body's segments and prepares the Earth's position for ERFA, translated to Baryon step for
step for AstroBaryon's JPL ephemeris reader (roadmap 4.2.4.7), so that it gives their results to
the last bit. `jplephem` is under the MIT license and AstroPy under its BSD 3-clause license.

| File | Holds |
| --- | --- |
| [`crates/driver/library/astrobaryon_ephemeris.byn`](crates/driver/library/astrobaryon_ephemeris.byn) | `jplephem`'s DAF and SPK reading and its Chebyshev evaluation; AstroPy's body table, segment sums and Earth values for ERFA |
| [`crates/driver/library/astrobaryon_ephemeris_many.byn`](crates/driver/library/astrobaryon_ephemeris_many.byn) | The same, at many times |

`jplephem`'s license, from version 2.24's `LICENSE.txt`:

```text
Copyright 2012-2018 Brandon Rhodes (brandon@rhodesmill.org)

Permission is hereby granted, free of charge, to any person obtaining a
copy of this software and associated documentation files (the "Software"),
to deal in the Software without restriction, including without limitation
the rights to use, copy, modify, merge, publish, distribute, sublicense,
and/or sell copies of the Software, and to permit persons to whom the
Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL
THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE.
```

AstroPy's license, from version 8.0.3's `LICENSE.rst`:

```text
Copyright (c) 2011-2026, Astropy Developers

All rights reserved.

Redistribution and use in source and binary forms, with or without modification,
are permitted provided that the following conditions are met:

* Redistributions of source code must retain the above copyright notice, this
  list of conditions and the following disclaimer.
* Redistributions in binary form must reproduce the above copyright notice, this
  list of conditions and the following disclaimer in the documentation and/or
  other materials provided with the distribution.
* Neither the name of the Astropy Team nor the names of its contributors may be
  used to endorse or promote products derived from this software without
  specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND
ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED
WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE FOR
ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES
(INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES;
LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON
ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```
