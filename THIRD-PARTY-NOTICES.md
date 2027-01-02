# Third-party notices

Baryon is licensed under the [Apache License 2.0](LICENSE) or the [MIT License](LICENSE-MIT), at
your option. This file lists every piece of third-party content the repository carries, as
opposed to a dependency `Cargo.toml` declares, with its license and the files that hold it. Each
license below permits the use made of it. [Rule 6](CONTRIBUTING.md#rule-6-few-dependencies) asks
that new content be listed here in the pull request that adds it.
[Sharing a program you built](docs/guide/sharing-programs.md) says when to ship this file.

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
| [`crates/driver/library/integrate_kronrod.byn`](crates/driver/library/integrate_kronrod.byn) | `dqk21` with its nodes and weights |
| [`crates/driver/library/integrate_quadpack.byn`](crates/driver/library/integrate_quadpack.byn) | `dqk15i` with its nodes and weights, `dqelg`, `dqpsrt` and the end of `dqagse`, `dqagpe` and `dqagie` |
| [`crates/driver/library/integrate_quad.byn`](crates/driver/library/integrate_quad.byn) | The bodies of `dqagse`, `dqagpe` and `dqagie` |
| [`crates/driver/library/integrate_chebyshev.byn`](crates/driver/library/integrate_chebyshev.byn) | `dqk15w` with its nodes and weights, `dqwgtf`, `dqwgtc`, `dqwgts` and `dqcheb` |
| [`crates/driver/library/integrate_oscillatory.byn`](crates/driver/library/integrate_oscillatory.byn) | `dqc25f`, with the moments it computes |
| [`crates/driver/library/integrate_fourier.byn`](crates/driver/library/integrate_fourier.byn) | `dqawoe` and `dqawfe` |
| [`crates/driver/library/integrate_weighted.byn`](crates/driver/library/integrate_weighted.byn) | `dqawce`, `dqc25c`, `dqawse`, `dqc25s` and `dqmomo` |

The source is the Fortran SciPy shipped under `scipy/integrate/quadpack/` until version 1.14.

## Python's standard library

Steps of CPython's own library modules, followed where a program must get Python's digits, line
breaks and messages, and written anew in Baryon with its types (roadmap 0.8.30).
What changed: the values have fixed types, whole numbers hold 64 bits, exact sums stand for
fractions and plain loops for regular expressions, and some errors stop the program. `argparse`
reads its arguments from a class rather than from calls, and the encoders and decoders work on
arrays of bytes. The parser of regular expressions comes from Python too, under a license of its own:
[Python's regular expression parser](#pythons-regular-expression-parser).

| File | Holds |
| --- | --- |
| [`crates/driver/library/argparse_parse.byn`](crates/driver/library/argparse_parse.byn) | How `_parse_known_args` of `argparse.py` and its helpers read a command line, and its messages |
| [`crates/driver/library/argparse_help.byn`](crates/driver/library/argparse_help.byn) | How `HelpFormatter` of `argparse.py` lays out the usage line and the help |
| [`crates/driver/library/argparse_text.byn`](crates/driver/library/argparse_text.byn) | How `textwrap.py` fills lines and breaks long words |
| [`crates/driver/library/base64.byn`](crates/driver/library/base64.byn) | The base64 decoder of `Modules/binascii.c`, `binascii_a2b_base64_impl`, and its messages |
| [`crates/driver/library/base64_base32.byn`](crates/driver/library/base64_base32.byn) | `_b32encode` and `_b32decode` of `base64.py`, and its messages |
| [`crates/driver/library/base64_base85.byn`](crates/driver/library/base64_base85.byn) | `_85encode`, `a85decode` and `b85decode` of `base64.py`, and its messages |
| [`crates/driver/library/calendar.byn`](crates/driver/library/calendar.byn) | How `TextCalendar` of `calendar.py` lays out a month and a year, and its messages |
| [`crates/driver/library/cmath.byn`](crates/driver/library/cmath.byn) | The formulas of `Modules/cmathmodule.c` and the sizes at which it scales a number |
| [`crates/driver/library/colorsys.byn`](crates/driver/library/colorsys.byn) | The formulas and constants of `colorsys.py` |
| `crates/driver/library/datetime_calendar.byn` | The day numbers and ISO weeks of `_pydatetime.py`, and its messages |
| `crates/driver/library/datetime_parsing.byn` | The checks and defaults of `_strptime.py`, and its messages |
| [`crates/driver/library/math.byn`](crates/driver/library/math.byn) | The partial sums and last rounding of `math_fsum`, and `math_isclose_impl`, from `Modules/mathmodule.c` |
| [`crates/driver/library/math_parts.byn`](crates/driver/library/math_parts.byn) | `remainder`, and `sumprod` with its sums kept in three floats, from `Modules/mathmodule.c` |
| `crates/driver/library/random_mersenne.byn` | `Random`: how `random.py` makes whole numbers, picks, samples and each distribution of the bits |
| `crates/driver/library/statistics.byn` | The steps of `quantiles`, `median_grouped`, `correlation` and `linear_regression`, from `statistics.py` |
| `crates/driver/library/textwrap.byn` | How `textwrap.py` fills lines, breaks long words, ends the last line and finds the common margin |
| `crates/driver/library/urllib.parse.byn` | How `parse_qsl` and `quote` of `urllib/parse.py` treat blank fields and characters, and the message for a bad field |
| [`crates/driver/library/ticker.byn`](crates/driver/library/ticker.byn) | `_divmod`, from `_float_div_mod` of `Objects/floatobject.c` |
| [`crates/runtime/src/complex.rs`](crates/runtime/src/complex.rs) | The power of complex numbers, from `Objects/complexobject.c` |
| [`crates/llvm_backend/src/complex.rs`](crates/llvm_backend/src/complex.rs) | The product and quotient of complex numbers, from `Objects/complexobject.c` |

`textwrap.py` also carries these lines: Copyright (C) 1999-2001 Gregory P. Ward. Copyright (C) 2002,
2003 Python Software Foundation.

Copyright (c) 2001-2024 Python Software Foundation; All Rights Reserved. The PYTHON SOFTWARE
FOUNDATION LICENSE VERSION 2:

```text
1. This LICENSE AGREEMENT is between the Python Software Foundation
("PSF"), and the Individual or Organization ("Licensee") accessing and
otherwise using this software ("Python") in source or binary form and
its associated documentation.

2. Subject to the terms and conditions of this License Agreement, PSF hereby
grants Licensee a nonexclusive, royalty-free, world-wide license to reproduce,
analyze, test, perform and/or display publicly, prepare derivative works,
distribute, and otherwise use Python alone or in any derivative version,
provided, however, that PSF's License Agreement and PSF's notice of copyright,
i.e., "Copyright (c) 2001-2024 Python Software Foundation; All Rights Reserved"
are retained in Python alone or in any derivative version prepared by Licensee.

3. In the event Licensee prepares a derivative work that is based on
or incorporates Python or any part thereof, and wants to make
the derivative work available to others as provided herein, then
Licensee hereby agrees to include in any such work a brief summary of
the changes made to Python.

4. PSF is making Python available to Licensee on an "AS IS"
basis.  PSF MAKES NO REPRESENTATIONS OR WARRANTIES, EXPRESS OR
IMPLIED.  BY WAY OF EXAMPLE, BUT NOT LIMITATION, PSF MAKES NO AND
DISCLAIMS ANY REPRESENTATION OR WARRANTY OF MERCHANTABILITY OR FITNESS
FOR ANY PARTICULAR PURPOSE OR THAT THE USE OF PYTHON WILL NOT
INFRINGE ANY THIRD PARTY RIGHTS.

5. PSF SHALL NOT BE LIABLE TO LICENSEE OR ANY OTHER USERS OF PYTHON
FOR ANY INCIDENTAL, SPECIAL, OR CONSEQUENTIAL DAMAGES OR LOSS AS
A RESULT OF MODIFYING, DISTRIBUTING, OR OTHERWISE USING PYTHON,
OR ANY DERIVATIVE THEREOF, EVEN IF ADVISED OF THE POSSIBILITY THEREOF.

6. This License Agreement will automatically terminate upon a material
breach of its terms and conditions.

7. Nothing in this License Agreement shall be deemed to create any
relationship of agency, partnership, or joint venture between PSF and
Licensee.  This License Agreement does not grant permission to use PSF
trademarks or trade name in a trademark sense to endorse or promote
products or services of Licensee, or any third party.

8. By copying, installing or otherwise using Python, Licensee
agrees to be bound by the terms and conditions of this License
Agreement.
```

## The Mersenne Twister

The generator MT19937 of Makoto Matsumoto and Takuji Nishimura, written anew in Baryon from their
`mt19937ar.c` for `random.Random` (roadmap 1.7.124): the seeding by words, the step to the next
state and the mixing of each number.

| File | Holds |
| --- | --- |
| `crates/driver/library/random_mersenne.byn` | `_start` and `_state`, from `init_genrand` and `init_by_array`; `_turn`, `_mixed` and `Random._word`, from `genrand_int32` |

```text
A C-program for MT19937, with initialization improved 2002/1/26.
Coded by Takuji Nishimura and Makoto Matsumoto.

Before using, initialize the state by using init_genrand(seed)
or init_by_array(init_key, key_length).

Copyright (C) 1997 - 2002, Makoto Matsumoto and Takuji Nishimura,
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions
are met:

 1. Redistributions of source code must retain the above copyright
    notice, this list of conditions and the following disclaimer.

 2. Redistributions in binary form must reproduce the above copyright
    notice, this list of conditions and the following disclaimer in the
    documentation and/or other materials provided with the distribution.

 3. The names of its contributors may not be used to endorse or promote
    products derived from this software without specific prior written
    permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED.  IN NO EVENT SHALL THE COPYRIGHT
OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED
TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR
PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF
LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING
NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.

Any feedback is very welcome.
http://www.math.keio.ac.jp/matumoto/emt.html
email: matumoto@math.keio.ac.jp
```

## Python's regular expression parser

The part of `re` that reads a pattern or a replacement text is derived from Python 3.13's
`Lib/re/_parser.py`, a part of Secret Labs' Regular Expression Engine (roadmap 3.26). Python carries
it under this notice:

```text
Copyright (c) 1998-2001 by Secret Labs AB.  All rights reserved.

This version of the SRE library can be redistributed under CNRI's
Python 1.6 license.  For any other use, please contact Secret Labs
AB (info@pythonware.com).

Portions of this engine have been developed in cooperation with
CNRI.  Hewlett-Packard provided funding for 1.6 integration and
other compatibility work.
```

What changed: it is written in Baryon, with fixed types; it reads `str` patterns only, never
`bytes`, so the `L` flag is refused; it makes a tree of Baryon's own kinds of node rather than a list
of operations; a set of characters is kept as ranges and classes; and it stops at 400 open parentheses.
What compiles that tree and matches text with it is Baryon's own.

| File | Holds |
| --- | --- |
| [`crates/driver/library/re_parse.byn`](crates/driver/library/re_parse.byn) | The parser of patterns and their flags, from `parse`, `_parse_sub`, `_parse` and `_parse_flags` |
| [`crates/driver/library/re_groups.byn`](crates/driver/library/re_groups.byn) | The state of the groups and the escapes, from `State`, `_class_escape` and `_escape` |
| [`crates/driver/library/re_source.byn`](crates/driver/library/re_source.byn) | The reader of a pattern's characters, from `Tokenizer`, and the places its errors name |
| [`crates/driver/library/re_template.byn`](crates/driver/library/re_template.byn) | The parser of replacement texts, from `parse_template` |
| [`crates/driver/library/re_tree.byn`](crates/driver/library/re_tree.byn) | `width`, the fewest and most characters a part can match, from `SubPattern.getwidth` |

CNRI's license, as Python carries it. It names Python 1.6.1, the last release under it:

```text
CNRI LICENSE AGREEMENT FOR PYTHON 1.6.1
---------------------------------------

1. This LICENSE AGREEMENT is between the Corporation for National
Research Initiatives, having an office at 1895 Preston White Drive,
Reston, VA 20191 ("CNRI"), and the Individual or Organization
("Licensee") accessing and otherwise using Python 1.6.1 software in
source or binary form and its associated documentation.

2. Subject to the terms and conditions of this License Agreement, CNRI
hereby grants Licensee a nonexclusive, royalty-free, world-wide
license to reproduce, analyze, test, perform and/or display publicly,
prepare derivative works, distribute, and otherwise use Python 1.6.1
alone or in any derivative version, provided, however, that CNRI's
License Agreement and CNRI's notice of copyright, i.e., "Copyright (c)
1995-2001 Corporation for National Research Initiatives; All Rights
Reserved" are retained in Python 1.6.1 alone or in any derivative
version prepared by Licensee.  Alternately, in lieu of CNRI's License
Agreement, Licensee may substitute the following text (omitting the
quotes): "Python 1.6.1 is made available subject to the terms and
conditions in CNRI's License Agreement.  This Agreement together with
Python 1.6.1 may be located on the internet using the following
unique, persistent identifier (known as a handle): 1895.22/1013.  This
Agreement may also be obtained from a proxy server on the internet
using the following URL: http://hdl.handle.net/1895.22/1013".

3. In the event Licensee prepares a derivative work that is based on
or incorporates Python 1.6.1 or any part thereof, and wants to make
the derivative work available to others as provided herein, then
Licensee hereby agrees to include in any such work a brief summary of
the changes made to Python 1.6.1.

4. CNRI is making Python 1.6.1 available to Licensee on an "AS IS"
basis.  CNRI MAKES NO REPRESENTATIONS OR WARRANTIES, EXPRESS OR
IMPLIED.  BY WAY OF EXAMPLE, BUT NOT LIMITATION, CNRI MAKES NO AND
DISCLAIMS ANY REPRESENTATION OR WARRANTY OF MERCHANTABILITY OR FITNESS
FOR ANY PARTICULAR PURPOSE OR THAT THE USE OF PYTHON 1.6.1 WILL NOT
INFRINGE ANY THIRD PARTY RIGHTS.

5. CNRI SHALL NOT BE LIABLE TO LICENSEE OR ANY OTHER USERS OF PYTHON
1.6.1 FOR ANY INCIDENTAL, SPECIAL, OR CONSEQUENTIAL DAMAGES OR LOSS AS
A RESULT OF MODIFYING, DISTRIBUTING, OR OTHERWISE USING PYTHON 1.6.1,
OR ANY DERIVATIVE THEREOF, EVEN IF ADVISED OF THE POSSIBILITY THEREOF.

6. This License Agreement will automatically terminate upon a material
breach of its terms and conditions.

7. This License Agreement shall be governed by the federal
intellectual property law of the United States, including without
limitation the federal copyright law, and, to the extent such
U.S. federal law does not apply, by the law of the Commonwealth of
Virginia, excluding Virginia's conflict of law provisions.
Notwithstanding the foregoing, with regard to derivative works based
on Python 1.6.1 that incorporate non-separable material that was
previously distributed under the GNU General Public License (GPL), the
law of the Commonwealth of Virginia shall govern this License
Agreement only as to issues arising under or with respect to
Paragraphs 4, 5, and 7 of this License Agreement.  Nothing in this
License Agreement shall be deemed to create any relationship of
agency, partnership, or joint venture between CNRI and Licensee.  This
License Agreement does not grant permission to use CNRI trademarks or
trade name in a trademark sense to endorse or promote products or
services of Licensee, or any third party.

8. By clicking on the "ACCEPT" button where indicated, or by copying,
installing or otherwise using Python 1.6.1, Licensee agrees to be
bound by the terms and conditions of this License Agreement.

        ACCEPT
```

## SciPy's FITPACK in C

The curve-fitting routines `curfit`, `fpcurf`, `fpback`, `fpchec`, `fpdisc`, `fpgivs`,
`fpknot`, `fprati` and `fprota`, the 1-D evaluation and integration routines `splev`, `splder` and
`fpintb`, and the 2-D rectangular-grid fitting, evaluation, derivative and integration routines
`regrid`, `fpregr`, `fpgrre`, `fpbisp`, `bispev`, `bispeu`, `pardtc`, `parder`, `pardeu` and
`dblint`, and the scattered-point routines `surfit`, `fpsurf`, `fporde` and `fprank`, of Paul
Dierckx's FITPACK, as SciPy 1.18.1 carries them translated to C in
`scipy/interpolate/src/dfitpack.c`, ported to Baryon step for step for `interpolate.splrep`,
`splev`, `UnivariateSpline` and `RectBivariateSpline` (roadmap 3.21.4 and 3.21.7), with the
argument checks of SciPy's wrappers in `scipy/interpolate/_fitpack_impl.py`, `_fitpack2.py` and
`src/_fitpackmodule.c`. The C translation is part of SciPy, under SciPy's BSD 3-clause license.
Where a file of SciPy names further authors, their notices are under
[Authors named in SciPy's files](#authors-named-in-scipys-files). The license's text, from SciPy
1.18.1's `LICENSE.txt`, is:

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
| [`crates/driver/library/interpolate_curfit.byn`](crates/driver/library/interpolate_curfit.byn) | `curfit`, `fpcurf`, `parcur` and `fppara` |
| [`crates/driver/library/interpolate_curfit_solve.byn`](crates/driver/library/interpolate_curfit_solve.byn) | The two linear problems of `fpcurf` and `fppara` |
| [`crates/driver/library/interpolate_surfit.byn`](crates/driver/library/interpolate_surfit.byn) | `surfit`, `fpsurf` and `fporde` |
| [`crates/driver/library/interpolate_surfit_solve.byn`](crates/driver/library/interpolate_surfit_solve.byn) | The rotations of `fpsurf` and `fprank` |
| [`crates/driver/library/interpolate_surfaces.byn`](crates/driver/library/interpolate_surfaces.byn) | The checks of SciPy's `bisplrep`, `bisplev`, `SmoothBivariateSpline` and `LSQBivariateSpline` |
| [`crates/driver/library/interpolate_splrep.byn`](crates/driver/library/interpolate_splrep.byn) | `splev`, `splder` and the checks of SciPy's `splrep` and `splev` |
| [`crates/driver/library/interpolate_regrid.byn`](crates/driver/library/interpolate_regrid.byn) | `regrid`, `fpregr` and `fpgrre` (for `s = 0`) |
| [`crates/driver/library/interpolate_bispev.byn`](crates/driver/library/interpolate_bispev.byn) | `fpbisp`, `bispev`, `bispeu`, `pardtc`, `parder`, `pardeu`, `fpintb` and `dblint` |
| [`crates/driver/library/interpolate_bivariate.byn`](crates/driver/library/interpolate_bivariate.byn) | `RectBivariateSpline` validation and `parder` / `pardeu` error messages |

## Authors named in SciPy's files

Some of SciPy's files that `spatial.distance`, `ndimage`, `stats`, `interpolate`, `optimize`,
`signal` and `special` follow name authors of their own beside SciPy's developers. Their notices, as
SciPy 1.18.1's files carry them, apply to what follows those files. The tables of the SciPy
sections after this one say which of Baryon's files those are.

The distances of `spatial.distance`, from `scipy/spatial/distance.py` and `src/distance_impl.h`:

```text
Copyright (c) 2007, 2008, Damian Eads. All rights reserved.
Adapted for incorporation into Scipy, April 9, 2008.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions
are met:
  - Redistributions of source code must retain the above
    copyright notice, this list of conditions and the
    following disclaimer.
  - Redistributions in binary form must reproduce the above copyright
    notice, this list of conditions and the following disclaimer
    in the documentation and/or other materials provided with the
    distribution.
  - Neither the name of the author nor the names of its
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

`scipy/ndimage`: its `_filters.py`, `_interpolation.py`, `_measurements.py` and `_morphology.py`,
and the C files under `src/`. The sliding minimum and maximum in `src/ni_filters.c` are adapted
from code by Richard Harter.

```text
Copyright (C) 2003-2005 Peter J. Verveer

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions
are met:

1. Redistributions of source code must retain the above copyright
   notice, this list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above
   copyright notice, this list of conditions and the following
   disclaimer in the documentation and/or other materials provided
   with the distribution.

3. The name of the author may not be used to endorse or promote
   products derived from this software without specific prior
   written permission.

THIS SOFTWARE IS PROVIDED BY THE AUTHOR ``AS IS'' AND ANY EXPRESS
OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED
WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
ARE DISCLAIMED. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR ANY
DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE
GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS
INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY,
WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING
NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

`scipy/stats/_stats_py.py`:

```text
Copyright 2002 Gary Strangman.  All rights reserved
Copyright 2002-2016 The SciPy Developers

The original code from Gary Strangman was heavily adapted for
use in SciPy by Travis Oliphant.  The original code came with the
following disclaimer:

This software is provided "as-is".  There are no expressed or implied
warranties of any kind, including, but not limited to, the warranties
of merchantability and fitness for a given application.  In no event
shall Gary Strangman be liable for any direct, indirect, incidental,
special, exemplary or consequential damages (including, but not limited
to, loss of use, data or profits, or business interruption) however
caused and on any theory of liability, whether in contract, strict
liability or tort (including negligence or otherwise) arising in any way
out of the use of this software, even if advised of the possibility of
such damage.
```

`scipy/optimize/_optimize.py`, which the minimizers and the simplex method follow:

```text
******NOTICE***************
optimize.py module by Travis E. Oliphant

You may copy and use this module as you see fit with no
guarantee implied provided you keep this notice in all copies.
*****END NOTICE************
```

`scipy/optimize/_lbfgsb_py.py`, SciPy's Python side of L-BFGS-B. L-BFGS-B itself, version 3.0, is by
Ciyou Zhu, Richard Byrd, Jorge Nocedal and Jose Luis Morales, under the BSD 3-clause license.

```text
Copyright (c) 2004 David M. Cooke <cookedm@physics.mcmaster.ca>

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
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE.
```

These files are under SciPy's own license, given under [SciPy's FITPACK in C](#scipys-fitpack-in-c),
and add these lines:

- `scipy/interpolate/_fitpack_impl.py`: Copyright 2002 Pearu Peterson all rights reserved.
- `scipy/interpolate/_interpnd.pyx`: Copyright (C) Pauli Virtanen, 2010.
- `scipy/optimize/_dual_annealing.py`: Copyright (c) 2018 Sylvain Gubian, Yang Xiang. Author:
  Sylvain Gubian, Yang Xiang, PMP S.A.
- `scipy/spatial/_hausdorff.pyx`: Copyright (C) Tyler Reddy, Richard Gowers, and Max Linke, 2016.
- `scipy/stats/_kde.py`: written by Robert Kern; Copyright 2004-2005 by Enthought, Inc.

And these name who wrote them or the code they are based on:

- `scipy/interpolate/_rgi.py`: based on `regulargrid` by Johannes Buchner.
- `scipy/interpolate/_cubic.py`: `Akima1DInterpolator` after a MATLAB program by N. Shamsundar, under
  a BSD license.
- `scipy/signal/_czt.py`: Paul Kienzle and Nadav Horesh, who put it in the public domain.
- `scipy/signal/_ltisys.py`, `_signaltools.py` and `_waveforms.py`: Travis Oliphant and others.
- `scipy/signal/_max_len_seq.py`: Eric Larson.
- `scipy/stats/_mstats_basic.py`: Pierre Gérard-Marchant.
- The estimate of how many Mathieu coefficients matter, in `special_mathieu_radial.byn`: from
  *Computation of Special Functions* (Wiley, 1996) by Shanjie Zhang and Jianming Jin, who keep the
  copyright and permit the use of their code in programs.

## SciPy's interpolate

The interpolators of SciPy 1.18's `scipy/interpolate`, whose steps are ported to Baryon for the
`interpolate` module: the kernels of its splines and piecewise polynomials, its checks and its
messages. Several solve their equations with LAPACK, whose own notice is under [LAPACK](#lapack).
All are part of SciPy, under the BSD 3-clause license whose text is given under
[SciPy's FITPACK in C](#scipys-fitpack-in-c) above.

| File | Holds |
| --- | --- |
| [`crates/driver/library/interpolate_banded.byn`](crates/driver/library/interpolate_banded.byn) | The collocation matrix of B-splines, and the banded solver of `gbsv` |
| [`crates/driver/library/interpolate_bspline.byn`](crates/driver/library/interpolate_bspline.byn) | `BSpline`: `_deBoor_D`, `_find_interval` and `_evaluate_spline` |
| [`crates/driver/library/interpolate_cubic.byn`](crates/driver/library/interpolate_cubic.byn) | `CubicSpline` |
| [`crates/driver/library/interpolate_grid.byn`](crates/driver/library/interpolate_grid.byn) | `RegularGridInterpolator` and `interpn`, from `_rgi.py` and `_rgi_cython` |
| [`crates/driver/library/interpolate_hermite.byn`](crates/driver/library/interpolate_hermite.byn) | `PchipInterpolator` and `Akima1DInterpolator` |
| [`crates/driver/library/interpolate_interp1d.byn`](crates/driver/library/interpolate_interp1d.byn) | `interp1d` |
| [`crates/driver/library/interpolate_lsq.byn`](crates/driver/library/interpolate_lsq.byn) | `make_lsq_spline` |
| [`crates/driver/library/interpolate_make.byn`](crates/driver/library/interpolate_make.byn) | `make_interp_spline` |
| [`crates/driver/library/interpolate_make_splrep.byn`](crates/driver/library/interpolate_make_splrep.byn) | `generate_knots` and `make_splrep`, from `_fitpack_repro.py` |
| [`crates/driver/library/interpolate_periodic.byn`](crates/driver/library/interpolate_periodic.byn) | `make_interp_spline` with `bc_type="periodic"` |
| [`crates/driver/library/interpolate_ppoly.byn`](crates/driver/library/interpolate_ppoly.byn) | `PPoly`, from the `_ppoly` kernels |
| [`crates/driver/library/interpolate_rbf.byn`](crates/driver/library/interpolate_rbf.byn) | `RBFInterpolator`, from `_rbfinterp.py` |
| [`crates/driver/library/interpolate_smoothing.byn`](crates/driver/library/interpolate_smoothing.byn) | `make_smoothing_spline` |
| [`crates/driver/library/interpolate_spalde.byn`](crates/driver/library/interpolate_spalde.byn) | `spalde` and `sproot`, from `dfitpack.c` |
| [`crates/driver/library/interpolate_through.byn`](crates/driver/library/interpolate_through.byn) | `CubicHermiteSpline` from `_cubic.py`, and `KroghInterpolator`, `BarycentricInterpolator` and their functions from `_polyint.py` |
| [`crates/driver/library/interpolate_univariate.byn`](crates/driver/library/interpolate_univariate.byn) | `UnivariateSpline`, `InterpolatedUnivariateSpline` and `LSQUnivariateSpline`, from `_fitpack2.py` |

## SciPy's ndimage and spatial

The image filters, morphology, labelling, measurements and spline interpolation of SciPy
1.18.1's `scipy/ndimage`, its C code under `src/` and the checks of its Python wrappers, and the
k-d tree of its `scipy/spatial`, the C++ code under `ckdtree/src/` and the wrappers
`_ckdtree.pyx` and `_kdtree.py`, ported to Baryon step for step for the `ndimage` and `spatial`
modules (roadmap 3.22.1 and 3.22.2); and the smooth surface over triangles of its
`scipy/interpolate/_interpnd.pyx`, by Pauli Virtanen, for `photutils.psf` (roadmap 4.7.12). The k-d
tree is copyright Anne M. Archibald 2008, with
contributions by Patrick Varilly, Sturla Molden and Jake Vanderplas, released under SciPy's
license. All are part of SciPy, under the BSD 3-clause license whose text is given under
[SciPy's FITPACK in C](#scipys-fitpack-in-c) above.

| File | Holds |
| --- | --- |
| [`crates/driver/library/ndimage.byn`](crates/driver/library/ndimage.byn) | The names the `ndimage` module re-exports |
| [`crates/driver/library/ndimage_lines.byn`](crates/driver/library/ndimage_lines.byn) | The boundary modes, `NI_ExtendLine` and the index mapping of `NI_InitFilterOffsets`, from `src/ni_support.c` and `src/ni_filters.c` |
| [`crates/driver/library/ndimage_filters.byn`](crates/driver/library/ndimage_filters.byn) | `NI_Correlate1D`, `NI_Correlate` and `NI_UniformFilter1D` from `src/ni_filters.c`, and the checks of `_filters.py` |
| [`crates/driver/library/ndimage_gaussian.byn`](crates/driver/library/ndimage_gaussian.byn) | The Gaussian weights, their derivatives and the checks of `_filters.py` |
| [`crates/driver/library/ndimage_derivatives.byn`](crates/driver/library/ndimage_derivatives.byn) | The edge filters as `_filters.py` builds them on the correlations |
| [`crates/driver/library/ndimage_order.byn`](crates/driver/library/ndimage_order.byn) | The checks and ranks of `_filters.py`'s rank, median and percentile filters |
| [`crates/driver/library/ndimage_rank.byn`](crates/driver/library/ndimage_rank.byn) | `NI_MinOrMaxFilter1D`, `NI_MinOrMaxFilter` and `NI_GenericFilter` from `src/ni_filters.c`, and the checks of `_filters.py` |
| [`crates/driver/library/ndimage_dilate.byn`](crates/driver/library/ndimage_dilate.byn) | The rounds of a dilation, and which pixels a mask, a border and an origin let turn, as `NI_BinaryErosion` and `NI_BinaryErosion2` of `src/ni_morphology.c` have them |
| [`crates/driver/library/ndimage_morphology.byn`](crates/driver/library/ndimage_morphology.byn) | The dilations, erosions, openings, closings and `binary_fill_holes` as `_morphology.py` builds them on `NI_BinaryErosion`, `NI_BinaryErosion2` and the rank filters |
| [`crates/driver/library/ndimage_measure.byn`](crates/driver/library/ndimage_measure.byn) | `label`, `find_objects`, `sum_labels`, `center_of_mass` and `generate_binary_structure`, numbered, ordered and checked as `_measurements.py`, `_morphology.py` and `src/ni_measure.c` do |
| [`crates/driver/library/ndimage_extremes.byn`](crates/driver/library/ndimage_extremes.byn) | `minimum`, `maximum`, their positions, `extrema` and `median`, as `_select` of `_measurements.py` finds them |
| [`crates/driver/library/ndimage_statistics.byn`](crates/driver/library/ndimage_statistics.byn) | `mean`, `variance` and `standard_deviation`, added in the order of `_stats` of `_measurements.py` |
| [`crates/driver/library/ndimage_tophat.byn`](crates/driver/library/ndimage_tophat.byn) | The top hats, `morphological_gradient` and `morphological_laplace` as `_morphology.py` builds them on the grey dilations and erosions |
| [`crates/driver/library/ndimage_splines.byn`](crates/driver/library/ndimage_splines.byn) | The spline weights, poles, gain and boundary starts of `src/ni_splines.c` |
| [`crates/driver/library/ndimage_interpolation.byn`](crates/driver/library/ndimage_interpolation.byn) | `NI_GeometricTransform` for `map_coordinates`, with `map_coordinate` and the prepadding, from `src/ni_interpolation.c` and `_interpolation.py` |
| [`crates/driver/library/ndimage_transform.byn`](crates/driver/library/ndimage_transform.byn) | `NI_ZoomShift` and the affine branch of `NI_GeometricTransform`, from `src/ni_interpolation.c`, and the checks of `_interpolation.py` |
| [`crates/driver/library/ndimage_rotation.byn`](crates/driver/library/ndimage_rotation.byn) | `shift` and `rotate`, as `_interpolation.py` builds them on `NI_ZoomShift` and `NI_GeometricTransform` |
| [`crates/driver/library/ndimage_distance.byn`](crates/driver/library/ndimage_distance.byn) | What `distance_transform_edt` of `_morphology.py` gives, by another algorithm |
| [`crates/driver/library/spatial.byn`](crates/driver/library/spatial.byn) | The names the `spatial` module re-exports |
| [`crates/driver/library/spatial_tree.byn`](crates/driver/library/spatial_tree.byn) | The tree construction of `ckdtree/src/build.cxx` |
| [`crates/driver/library/spatial_search.byn`](crates/driver/library/spatial_search.byn) | The k-nearest query and its heap, from `ckdtree/src/query.cxx`, and the distances of `distance.h` and `distance_base.h` |
| [`crates/driver/library/spatial_ranges.byn`](crates/driver/library/spatial_ranges.byn) | The rectangle distance tracker of `ckdtree/src/rectangle.h` and the traversals of `query_ball_point.cxx` and `query_pairs.cxx` |
| [`crates/driver/library/spatial_kdtree.byn`](crates/driver/library/spatial_kdtree.byn) | `KDTree` and `cKDTree` with the argument checks of `_kdtree.py` and `_ckdtree.pyx` |
| [`crates/driver/library/photutils_missing.byn`](crates/driver/library/photutils_missing.byn) | `_estimate_gradients_2d_global` and `_clough_tocher_2d_single`, from `interpolate/_interpnd.pyx` |
| [`crates/driver/tests/fixtures/ndimage/`](crates/driver/tests/fixtures/ndimage/) and [`crates/driver/tests/fixtures/spatial/`](crates/driver/tests/fixtures/spatial/) | Results recorded from SciPy 1.18.1, and the programs that check against them |
| [`crates/driver/library/interpolate_clough.byn`](crates/driver/library/interpolate_clough.byn) | `CloughTocher2DInterpolator`, from `_interpnd.pyx` |
| [`crates/driver/library/spatial.distance.byn`](crates/driver/library/spatial.distance.byn) | `cdist`, `pdist`, `squareform` and the measures of `scipy.spatial.distance` |

## SciPy's cluster

The clusters in a tree of SciPy 1.18.1's `scipy/cluster/hierarchy`, for the `cluster.hierarchy`
module (roadmap 3.22.22): its functions, the order of their steps and the numbers they give to
clusters. Part of SciPy, under the BSD 3-clause license whose text is given under [SciPy's FITPACK
in C](#scipys-fitpack-in-c) above.

| File | Holds |
| --- | --- |
| [`crates/driver/library/cluster.hierarchy.byn`](crates/driver/library/cluster.hierarchy.byn) | The names the `cluster.hierarchy` module re-exports |
| [`crates/driver/library/cluster_chain.byn`](crates/driver/library/cluster_chain.byn) | The chain of neighbours of `_hierarchy.pyx`, `nn_chain`, and the distances of `_hierarchy_distance_update.pxi`, over a list that is closed up |
| [`crates/driver/library/cluster_nearest.byn`](crates/driver/library/cluster_nearest.byn) | `mst_single_linkage`, `fast_linkage` and the heap of `_structures.pxi` |
| [`crates/driver/library/cluster_linkage.byn`](crates/driver/library/cluster_linkage.byn) | `linkage` with its checks, from `_hierarchy_impl.py`, and the numbering of `label` |
| [`crates/driver/library/cluster_tree.byn`](crates/driver/library/cluster_tree.byn) | `cophenet` and `leaves_list`, and the checks of `is_valid_linkage` |
| [`crates/driver/library/cluster_flat.byn`](crates/driver/library/cluster_flat.byn) | `fcluster`, `fclusterdata`, `inconsistent` and `maxdists`, with the numbering of `cluster_monocrit` |
| [`crates/driver/library/cluster_dendrogram.byn`](crates/driver/library/cluster_dendrogram.byn) | `dendrogram`, from `_hierarchy_impl.py` |
| [`crates/driver/tests/fixtures/scipy/`](crates/driver/tests/fixtures/scipy/) | `cluster_trees.txt`, results recorded from SciPy 1.18.1 |

`_hierarchy_impl.py` derives from Damian Eads's `hierarchy.py` and carries this notice of its own:

```text
Copyright (c) 2007, 2008, Damian Eads

All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions
are met:
  - Redistributions of source code must retain the above
    copyright notice, this list of conditions and the
    following disclaimer.
  - Redistributions in binary form must reproduce the above copyright
    notice, this list of conditions and the following disclaimer
    in the documentation and/or other materials provided with the
    distribution.
  - Neither the name of the author nor the names of its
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

## ODEPACK's LSODA, by way of SciPy

The solver of ordinary differential equations LSODA, of Alan C. Hindmarsh and Linda R. Petzold's
ODEPACK, as SciPy 1.18.1 carries it translated to C in `scipy/integrate/src/lsoda.c`, translated to
Baryon step for step for `odeint` in the `integrate` module (roadmap 3.19.12). ODEPACK, from
Lawrence Livermore National Laboratory, is in the public domain. The C translation is part of
SciPy, under the BSD 3-clause license whose text is given under
[SciPy's FITPACK in C](#scipys-fitpack-in-c) above.

| File | Holds |
| --- | --- |
| [`crates/driver/library/integrate_lsoda.byn`](crates/driver/library/integrate_lsoda.byn) | `lsoda` and `stoda` |
| [`crates/driver/library/integrate_lsoda_history.byn`](crates/driver/library/integrate_lsoda_history.byn) | `intdy`, `ewset`, `vmnorm` and the parts of `stoda` that work on the whole history |
| [`crates/driver/library/integrate_lsoda_matrix.byn`](crates/driver/library/integrate_lsoda_matrix.byn) | `prja`, `solsy`, `fnorm` and `bnorm` |
| [`crates/driver/library/integrate_lsoda_tables.byn`](crates/driver/library/integrate_lsoda_tables.byn) | `cfode` |
| [`crates/driver/library/integrate_odeint.byn`](crates/driver/library/integrate_odeint.byn) | The arguments, checks and messages of SciPy's `_odepack_py.py` |

## SciPy's stats

The exact distribution of Kendall's tau, `_kendall_p_exact` of SciPy 1.18.1's
`scipy/stats/_mstats_basic.py`, and the choice between methods and the Pelz-Good series of its
`scipy/stats/_ksstats.py`, and the steps and constants of `shapiro` from its
`scipy/stats/_ansari_swilk_statistics.pyx`, ported to Baryon for the `stats` module (roadmap
3.23.2), with the resampling of its `scipy/stats/_resampling.py` (roadmap 3.23.3),
and the measures, slopes and p-values listed below (roadmap 3.23.9). They are part of SciPy, under
the BSD 3-clause license whose text is given under
[SciPy's FITPACK in C](#scipys-fitpack-in-c) above.

| File | Holds |
| --- | --- |
| [`crates/driver/library/stats_bootstrap.byn`](crates/driver/library/stats_bootstrap.byn) | The draws and intervals of `bootstrap`, from `scipy/stats/_resampling.py` |
| [`crates/driver/library/stats_kendall.byn`](crates/driver/library/stats_kendall.byn) | `exact_pvalue`, from `_kendall_p_exact` |
| [`crates/driver/library/stats_kolmogorov.byn`](crates/driver/library/stats_kolmogorov.byn) | `two_sided` and `_pelz_good`, from `_select_and_clip_prob`, `_kolmogn` and `_kolmogn_PelzGood` |
| [`crates/driver/library/stats_normality.byn`](crates/driver/library/stats_normality.byn) | `shapiro`, from `swilk` |
| [`crates/driver/library/stats_resampling.byn`](crates/driver/library/stats_resampling.byn) | The order of the draws and the p-values of `permutation_test` and `monte_carlo_test`, from `scipy/stats/_resampling.py` |
| [`crates/driver/library/stats_binned.byn`](crates/driver/library/stats_binned.byn) | The edges and the choice of bin of `binned_statistic`, from `scipy/stats/_binned_statistic.py` |
| [`crates/driver/library/stats_binomtest.byn`](crates/driver/library/stats_binomtest.byn) | The p-value and the intervals of `binomtest`, from `scipy/stats/_binomtest.py` |
| [`crates/driver/library/stats_circular.byn`](crates/driver/library/stats_circular.byn) | `circmean`, `circvar` and `circstd`, from `scipy/stats/_morestats.py` |
| [`crates/driver/library/stats_measures.byn`](crates/driver/library/stats_measures.byn) | The formulas of `median_abs_deviation`, `sigmaclip`, `gstd`, `wasserstein_distance` and `percentileofscore` from `scipy/stats/_stats_py.py`, of `variation` from `_variation.py` and of `entropy` from `_entropy.py` |
| [`crates/driver/library/stats_pvalues.byn`](crates/driver/library/stats_pvalues.byn) | `combine_pvalues` and `false_discovery_control`, from `scipy/stats/_stats_py.py` and `_morestats.py` |
| [`crates/driver/library/stats_slopes.byn`](crates/driver/library/stats_slopes.byn) | `theilslopes` and `siegelslopes`, from `scipy/stats/_correlation.py` |
| [`crates/driver/tests/fixtures/scipy/`](crates/driver/tests/fixtures/scipy/) | Results recorded from SciPy 1.18.1, and the programs that check against them |

## Boost.Math's Bessel functions

The Bessel functions of real order of `special` are ported from two files of Boost.Math, as SciPy
1.17.1 carries it: `temme_jy`, `CF1_jy`, `CF2_jy` and the steps of `bessel_jy` from
`boost/math/special_functions/detail/bessel_jy.hpp`, copyright (c) 2006 Xiaogang Zhang, and
`temme_ik`, `CF1_ik`, `CF2_ik` and the steps of `bessel_ik` from `bessel_ik.hpp` beside it,
copyright (c) 2006 Xiaogang Zhang and (c) 2024 Matt Borland. Both are under this license, which
applies to the ported code:

```text
Boost Software License - Version 1.0 - August 17th, 2003

Permission is hereby granted, free of charge, to any person or organization
obtaining a copy of the software and accompanying documentation covered by
this license (the "Software") to use, reproduce, display, distribute,
execute, and transmit the Software, and to prepare derivative works of the
Software, and to permit third-parties to whom the Software is furnished to
do so, all subject to the following:

The copyright notices in the Software and this entire statement, including
the above license grant, this restriction and the following disclaimer,
must be included in all copies of the Software, in whole or in part, and
all derivative works of the Software, unless such copies or derivative
works are solely in the form of machine-executable object code generated by
a source language processor.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE, TITLE AND NON-INFRINGEMENT. IN NO EVENT
SHALL THE COPYRIGHT HOLDERS OR ANYONE DISTRIBUTING THE SOFTWARE BE LIABLE
FOR ANY DAMAGES OR OTHER LIABILITY, WHETHER IN CONTRACT, TORT OR OTHERWISE,
ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE.
```

| File | Holds |
| --- | --- |
| [`crates/driver/library/special_bessel_steed.byn`](crates/driver/library/special_bessel_steed.byn) | `bessel_jy`, `_cf1_j`, `_temme_y`, `_cf2_jy`, `bessel_ik_parts` and `_cf1_i` |
| [`crates/driver/library/special_bessel_k.byn`](crates/driver/library/special_bessel_k.byn) | `gamma_parts`, `_temme_k` and `_cf2_k` |
| [`crates/driver/library/special_bessel_complex.byn`](crates/driver/library/special_bessel_complex.byn) | `_temme_k`, `cf2_k`, `cf1_i` and the steps of `scaled_ik`, carried over to a complex argument |

## SciPy's constants

The names, the values and the sizes of units of SciPy 1.18.1's `scipy/constants/_constants.py`, for
the `constants` module (roadmap 3.36.6). They are part of SciPy, under the BSD 3-clause license whose
text is given under [SciPy's FITPACK in C](#scipys-fitpack-in-c) above. The values of physics are the
CODATA 2022 recommended ones, published by NIST.

| File | Holds |
| --- | --- |
| [`crates/driver/library/constants.byn`](crates/driver/library/constants.byn) | The 155 numbers of `scipy.constants` |
| [`crates/driver/tests/fixtures/constants/`](crates/driver/tests/fixtures/constants/) | The script that writes the module and its page, and the program that checks them |

## SciPy's signal

The Lomb-Scargle sums of SciPy 1.18.1's `scipy/signal/_spectral_py.py` `lombscargle`, which
AstroPy's `scipy` method calls, ported to Baryon with their weights and their floor on the
squared sums, for `astrobaryon.timeseries` (roadmap 4.2.9.2); and the design of filters, the
windows, the ways to run a filter, the spectra, the peaks and the test waves of its
`_filter_design.py`, `_fir_filter_design.py`, `_signaltools.py`, `_spectral_py.py`,
`_peak_finding.py`, `_peak_finding_utils.pyx`, `_waveforms.py`, `_ltisys.py`,
`_lti_conversion.py` and `windows/_windows.py`, for the `signal` module (roadmap 3.36). They are
part of SciPy, under the BSD 3-clause license whose text is given under
[SciPy's FITPACK in C](#scipys-fitpack-in-c) above.

| File | Holds |
| --- | --- |
| [`crates/driver/library/astrobaryon_ls_direct.byn`](crates/driver/library/astrobaryon_ls_direct.byn) | `lombscargle_scipy`, SciPy's `lombscargle` with equal weights and no floating mean |
| [`crates/driver/library/signal_design.byn`](crates/driver/library/signal_design.byn) | The prototypes of `butter`, `cheby1`, `cheby2` and `ellip` and their change of band, from `_filter_design.py` |
| [`crates/driver/library/signal_transfer.byn`](crates/driver/library/signal_transfer.byn) | The conversions between polynomials, sections and roots, from `_filter_design.py` |
| [`crates/driver/library/signal_sections.byn`](crates/driver/library/signal_sections.byn) | `zpk2sos` and `tf2sos`, from `_filter_design.py` |
| [`crates/driver/library/signal_iir.byn`](crates/driver/library/signal_iir.byn) | The design functions by name, from `_filter_design.py` |
| [`crates/driver/library/signal_iirfilter.byn`](crates/driver/library/signal_iirfilter.byn) | `iirfilter`, from `_filter_design.py` |
| [`crates/driver/library/signal_orders.byn`](crates/driver/library/signal_orders.byn) | `buttord`, `cheb1ord`, `cheb2ord`, `ellipord` and `iirdesign`, from `_filter_design.py` |
| [`crates/driver/library/signal_response.byn`](crates/driver/library/signal_response.byn) | `freqz`, `freqz_sos` and `freqs`, from `_filter_design.py` |
| [`crates/driver/library/signal_fir.byn`](crates/driver/library/signal_fir.byn) | `firwin`, `firwin2` and `kaiserord`, from `_fir_filter_design.py` |
| [`crates/driver/library/signal_notch.byn`](crates/driver/library/signal_notch.byn) | `iirnotch`, `iirpeak`, `iircomb` and `group_delay`, from `_filter_design.py` |
| [`crates/driver/library/signal_filtering.byn`](crates/driver/library/signal_filtering.byn) | `lfilter`, `filtfilt`, `sosfilt` and their starting states, from `_signaltools.py` |
| [`crates/driver/library/signal_windows.byn`](crates/driver/library/signal_windows.byn) | The windows, from `windows/_windows.py` |
| [`crates/driver/library/signal_convolution.byn`](crates/driver/library/signal_convolution.byn) | The choice of what a convolution keeps and of its lags, from `_signaltools.py` |
| [`crates/driver/library/signal_peaks.byn`](crates/driver/library/signal_peaks.byn) | `find_peaks` and its measures, from `_peak_finding.py` and `_peak_finding_utils.pyx` |
| [`crates/driver/library/signal_segments.byn`](crates/driver/library/signal_segments.byn) | The segments that `welch` and the rest average, from `_spectral_py.py` |
| [`crates/driver/library/signal_spectra.byn`](crates/driver/library/signal_spectra.byn) | `periodogram`, `welch`, `csd`, `coherence` and `spectrogram`, from `_spectral_py.py` |
| [`crates/driver/library/signal_stft.byn`](crates/driver/library/signal_stft.byn) | `stft`, `istft`, `check_COLA` and `check_NOLA`, from `_spectral_py.py` |
| [`crates/driver/library/signal_lombscargle.byn`](crates/driver/library/signal_lombscargle.byn) | `lombscargle` with weights and a floating mean, from `_spectral_py.py` |
| [`crates/driver/library/signal_resampling.byn`](crates/driver/library/signal_resampling.byn) | `resample`, `resample_poly`, `decimate` and `hilbert`, from `_signaltools.py` |
| [`crates/driver/library/signal_systems.byn`](crates/driver/library/signal_systems.byn) | `TransferFunction`, `step`, `impulse` and `lsim`, from `_ltisys.py` and `_lti_conversion.py` |
| [`crates/driver/library/signal_measures.byn`](crates/driver/library/signal_measures.byn) | `envelope`, `argrelextrema`, `vectorstrength`, `unique_roots` and `max_len_seq` with its table of taps, from `_signaltools.py`, `_peak_finding.py` and `_max_len_seq.py` |
| [`crates/driver/library/signal_zoom.byn`](crates/driver/library/signal_zoom.byn) | `czt`, `czt_points` and `zoom_fft`, from `_czt.py` |
| [`crates/driver/library/signal_waves.byn`](crates/driver/library/signal_waves.byn) | The test waves, from `_waveforms.py` |

## SciPy's integrate (solve_ivp)

The solvers of `solve_ivp` in SciPy 1.18.1 (`scipy/integrate/_ivp/`), ported to Baryon for
`integrate.solve_ivp` (roadmap 3.19.7 to 3.19.11). They are part of SciPy, under the BSD 3-clause
license whose text is given under [SciPy's FITPACK in C](#scipys-fitpack-in-c) above.

| File | Holds |
| --- | --- |
| [`crates/driver/library/integrate_ivp.byn`](crates/driver/library/integrate_ivp.byn) | `RK45` and the steps it shares, from `rk.py` and `common.py` |
| [`crates/driver/library/integrate_dop853.byn`](crates/driver/library/integrate_dop853.byn) | `DOP853` of `rk.py` |
| [`crates/driver/library/integrate_dop853_tableau.byn`](crates/driver/library/integrate_dop853_tableau.byn) | The coefficients of `dop853_coefficients.py` |
| [`crates/driver/library/integrate_implicit.byn`](crates/driver/library/integrate_implicit.byn) | What the implicit methods share: the checks and first step of `common.py`, and `num_jac` |
| [`crates/driver/library/integrate_radau.byn`](crates/driver/library/integrate_radau.byn) | `Radau` of `radau.py` |
| [`crates/driver/library/integrate_bdf.byn`](crates/driver/library/integrate_bdf.byn) | `BDF` of `bdf.py` |
| [`crates/driver/library/integrate_events.byn`](crates/driver/library/integrate_events.byn) | The events of `ivp.py`, and `brentq` of `scipy/optimize/Zeros/brentq.c` |
| [`crates/driver/library/integrate_solution.byn`](crates/driver/library/integrate_solution.byn) | `OdeResult` of `ivp.py`, and `OdeSolution` and the interpolants of `common.py`, `rk.py`, `radau.py` and `bdf.py` |

## MINPACK

The nonlinear solvers of J. J. Moré, B. S. Garbow and K. E. Hillstrom (Argonne National Laboratory,
1980), as SciPy 1.18.1 carries them translated to C in `scipy/optimize/src/minpack.c`, ported to
Baryon for `optimize` (roadmap 3.20.2 and 3.20.10). The C translation is part of SciPy, under the
BSD 3-clause license whose text is given under [SciPy's FITPACK in C](#scipys-fitpack-in-c) above.
This product includes software developed by the University of Chicago, as Operator of Argonne
National Laboratory. MINPACK's own notice is:

```text
Minpack Copyright Notice (1999) University of Chicago.  All rights reserved

Redistribution and use in source and binary forms, with or
without modification, are permitted provided that the
following conditions are met:

1. Redistributions of source code must retain the above
copyright notice, this list of conditions and the following
disclaimer.

2. Redistributions in binary form must reproduce the above
copyright notice, this list of conditions and the following
disclaimer in the documentation and/or other materials
provided with the distribution.

3. The end-user documentation included with the
redistribution, if any, must include the following
acknowledgment:

   "This product includes software developed by the
   University of Chicago, as Operator of Argonne National
   Laboratory.

Alternately, this acknowledgment may appear in the software
itself, if and wherever such third-party acknowledgments
normally appear.

4. WARRANTY DISCLAIMER. THE SOFTWARE IS SUPPLIED "AS IS"
WITHOUT WARRANTY OF ANY KIND. THE COPYRIGHT HOLDER, THE
UNITED STATES, THE UNITED STATES DEPARTMENT OF ENERGY, AND
THEIR EMPLOYEES: (1) DISCLAIM ANY WARRANTIES, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO ANY IMPLIED WARRANTIES
OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE, TITLE
OR NON-INFRINGEMENT, (2) DO NOT ASSUME ANY LEGAL LIABILITY
OR RESPONSIBILITY FOR THE ACCURACY, COMPLETENESS, OR
USEFULNESS OF THE SOFTWARE, (3) DO NOT REPRESENT THAT USE OF
THE SOFTWARE WOULD NOT INFRINGE PRIVATELY OWNED RIGHTS, (4)
DO NOT WARRANT THAT THE SOFTWARE WILL FUNCTION
UNINTERRUPTED, THAT IT IS ERROR-FREE OR THAT ANY ERRORS WILL
BE CORRECTED.

5. LIMITATION OF LIABILITY. IN NO EVENT WILL THE COPYRIGHT
HOLDER, THE UNITED STATES, THE UNITED STATES DEPARTMENT OF
ENERGY, OR THEIR EMPLOYEES: BE LIABLE FOR ANY INDIRECT,
INCIDENTAL, CONSEQUENTIAL, SPECIAL OR PUNITIVE DAMAGES OF
ANY KIND OR NATURE, INCLUDING BUT NOT LIMITED TO LOSS OF
PROFITS OR LOSS OF DATA, FOR ANY REASON WHATSOEVER, WHETHER
SUCH LIABILITY IS ASSERTED ON THE BASIS OF CONTRACT, TORT
(INCLUDING NEGLIGENCE OR STRICT LIABILITY), OR OTHERWISE,
EVEN IF ANY OF SAID PARTIES HAS BEEN WARNED OF THE
POSSIBILITY OF SUCH LOSS OR DAMAGES.
```

| File | Holds |
| --- | --- |
| [`crates/driver/library/optimize_minpack.byn`](crates/driver/library/optimize_minpack.byn) | `enorm`, `qrfac`, `qrsolv` and `lmpar` |
| [`crates/driver/library/optimize_lmdif.byn`](crates/driver/library/optimize_lmdif.byn) | `lmdif`, for `curve_fit` and `least_squares` |
| [`crates/driver/library/optimize_hybrid.byn`](crates/driver/library/optimize_hybrid.byn) | `hybrd`, `hybrj`, `dogleg`, `qform`, `r1updt` and `r1mpyq`, for `root` and `fsolve` |

## SciPy's optimize (TRF least squares)

The Trust Region Reflective nonlinear least-squares solver (`method="trf"`) of SciPy 1.18.1
(`scipy/optimize/_lsq/least_squares.py`, `trf.py`, `common.py` and `scipy/optimize/_numdiff.py`
two-point bounds-aware finite differences), ported to Baryon for `optimize.least_squares`
(roadmap 3.20.6). It is part of SciPy, under the BSD 3-clause license whose text is given under
[SciPy's FITPACK in C](#scipys-fitpack-in-c) above.

| File | Holds |
| --- | --- |
| [`crates/driver/library/optimize_trf_bounds.byn`](crates/driver/library/optimize_trf_bounds.byn) | Bounds/scaling/tolerance checks, `make_strictly_feasible`, Coleman-Li scaling, and bounds-aware 2-point FD Jacobians |
| [`crates/driver/library/optimize_trf_subproblem.byn`](crates/driver/library/optimize_trf_subproblem.byn) | Moré's SVD trust-region solver, reflection step selection, trust-region radius update, and robust loss functions |
| [`crates/driver/library/optimize_trf.byn`](crates/driver/library/optimize_trf.byn) | Unbounded and bounded TRF outer/inner loops (`trf_fd`, `trf_jac`) |
| [`crates/driver/library/optimize_least_squares.byn`](crates/driver/library/optimize_least_squares.byn) | `LeastSquaresResult` and the `method="trf"` overloads of `least_squares` |
| [`crates/driver/tests/oracle/fixtures/optimize/`](crates/driver/tests/oracle/fixtures/optimize/) | Reference TRF results recorded from SciPy 1.18.1 (`trf.json`) and [`generate.py`](crates/driver/tests/oracle/fixtures/optimize/generate.py) |

## SciPy's optimize (L-BFGS-B)

The L-BFGS-B bound-constrained optimizer of SciPy 1.18.1 (`scipy/optimize/_lbfgsb/` C source,
`_lbfgsb_py.py`, `_differentiable_functions.py`, `_numdiff.py`, and `_constraints.py`) and the
bounds handling of `_minimize_neldermead` in `scipy/optimize/_optimize.py`, ported to Baryon for
`optimize.minimize` (roadmap 3.20.7). Both are part of SciPy, under the BSD 3-clause license whose
text is given under [SciPy's FITPACK in C](#scipys-fitpack-in-c) above.

| File | Holds |
| --- | --- |
| [`crates/driver/library/optimize_minimize_bounds.byn`](crates/driver/library/optimize_minimize_bounds.byn) | Bounds broadcasting and validation, Nelder-Mead simplex reflection/clamping, and bounds-aware 2-point forward finite differences |
| [`crates/driver/library/optimize_lbfgsb_blas.byn`](crates/driver/library/optimize_lbfgsb_blas.byn) | BLAS-1/Cholesky/triangular-solve helpers (`dpotrf`/`dtrtrs`) and More-Thuente `dcsrch`/`dcstep` line search |
| [`crates/driver/library/optimize_lbfgsb_matrix.byn`](crates/driver/library/optimize_lbfgsb_matrix.byn) | `LbfgsbState`, compact BFGS representation (`bmv`, `matupd`), active-set initialization, and projected gradient norm |
| [`crates/driver/library/optimize_lbfgsb_cauchy.byn`](crates/driver/library/optimize_lbfgsb_cauchy.byn) | Generalized Cauchy point (`cauchy`) and breakpoint min-heap (`hpsolb`) |
| [`crates/driver/library/optimize_lbfgsb_subspace.byn`](crates/driver/library/optimize_lbfgsb_subspace.byn) | Free-variable partitioning (`freev`), KKT matrix assembly (`formk`), reduced gradient (`cmprlb`), and subspace minimization (`subsm`) |
| [`crates/driver/library/optimize_lbfgsb_step.byn`](crates/driver/library/optimize_lbfgsb_step.byn) | Iteration step driver (`prepare_step`), line-search loop (`lnsrlb`), convergence tests, and SciPy status messages |
| [`crates/driver/library/optimize_lbfgsb.byn`](crates/driver/library/optimize_lbfgsb.byn) | `LbfgsbResult` and the finite-difference and analytic-gradient `lbfgsb` entrypoints |
| [`crates/driver/tests/oracle/fixtures/optimize/`](crates/driver/tests/oracle/fixtures/optimize/) | Reference results recorded from SciPy 1.18.1 (`lbfgsb.json`, `nelder_mead.json`) and [`generate.py`](crates/driver/tests/oracle/fixtures/optimize/generate.py) |

## SciPy's optimize (gradients, equations and assignment)

`minimize` by BFGS, CG, Newton-CG and SLSQP, `nnls`, `root`, `fsolve` and `linear_sum_assignment`
of SciPy 1.18.1, ported to Baryon for `optimize` (roadmap 3.20.4, 3.20.9 and 3.20.10). They are
part of SciPy, under the BSD 3-clause license whose text is given under [SciPy's FITPACK in
C](#scipys-fitpack-in-c) above. The hybrid method comes from SciPy's C translation of MINPACK,
whose own notice is under [MINPACK](#minpack).

| File | Holds |
| --- | --- |
| [`crates/driver/library/optimize_descent.byn`](crates/driver/library/optimize_descent.byn) | The three searches, from `scipy/optimize/_optimize.py` |
| [`crates/driver/library/optimize_gradient.byn`](crates/driver/library/optimize_gradient.byn) | Their results and the calls of the functions, from `_optimize.py` and `_differentiable_functions.py` |
| [`crates/driver/library/optimize_wolfe.byn`](crates/driver/library/optimize_wolfe.byn) | The line searches, from `_linesearch.py` |
| [`crates/driver/library/optimize_rosen.byn`](crates/driver/library/optimize_rosen.byn) | Rosenbrock's function and its derivatives, from `_optimize.py` |
| [`crates/driver/library/optimize_root.byn`](crates/driver/library/optimize_root.byn) | `root` and `fsolve`, from `_minpack_py.py` |
| [`crates/driver/library/optimize_assignment.byn`](crates/driver/library/optimize_assignment.byn) | `linear_sum_assignment`, from `rectangular_lsap.cpp` by P. M. Larsen, under the same terms |
| [`crates/driver/library/optimize_slsqp.byn`](crates/driver/library/optimize_slsqp.byn) | SLSQP, by D. Kraft, from `src/slsqp.c` |
| [`crates/driver/library/optimize_quadratic.byn`](crates/driver/library/optimize_quadratic.byn) | Its least squares with constraints, `lsq`, `lsei`, `lsi` and `ldp`, from `src/slsqp.c` |
| [`crates/driver/library/optimize_nnls.byn`](crates/driver/library/optimize_nnls.byn) | `nnls`, from `src/nnls.c` and `_nnls.py` |
| [`crates/driver/library/optimize_evolution.byn`](crates/driver/library/optimize_evolution.byn) | `differential_evolution`, by A. Nelson, from `_differentialevolution.py` |
| [`crates/driver/library/optimize_annealing.byn`](crates/driver/library/optimize_annealing.byn) | `dual_annealing`, by S. Gubian and Y. Xiang, from `_dual_annealing.py` |
| [`crates/driver/library/optimize_hopping.byn`](crates/driver/library/optimize_hopping.byn) | `basinhopping`, from `_basinhopping.py` |

## SciPy's optimize (one variable, and the choice of a method)

The root finders and minimizers of a function of one variable of SciPy 1.18's `scipy/optimize`,
its Nelder-Mead simplex method, and the parts that its other methods share, ported to Baryon for
`optimize`. The bracketing root finders are Charles Harris's C code under
`scipy/optimize/Zeros/`. The steps of the trust region come from SciPy's C translation of
MINPACK, whose own notice is under [MINPACK](#minpack). All are part of SciPy, under the BSD
3-clause license whose text is given under [SciPy's FITPACK in C](#scipys-fitpack-in-c) above.

| File | Holds |
| --- | --- |
| [`crates/driver/library/optimize_bracket.byn`](crates/driver/library/optimize_bracket.byn) | `bracket` and `Brent.get_bracket_info`, from `_optimize.py` |
| [`crates/driver/library/optimize_minimize.byn`](crates/driver/library/optimize_minimize.byn) | The one entry `minimize` |
| [`crates/driver/library/optimize_minimize_scalar.byn`](crates/driver/library/optimize_minimize_scalar.byn) | `minimize_scalar`, from `_optimize.py` |
| [`crates/driver/library/optimize_neldermead.byn`](crates/driver/library/optimize_neldermead.byn) | `_minimize_neldermead`, from `_optimize.py` |
| [`crates/driver/library/optimize_newton.byn`](crates/driver/library/optimize_newton.byn) | `newton`, from `_zeros_py.py` |
| [`crates/driver/library/optimize_root_scalar.byn`](crates/driver/library/optimize_root_scalar.byn) | `root_scalar`, from `_root_scalar.py` |
| [`crates/driver/library/optimize_slsqp_calls.byn`](crates/driver/library/optimize_slsqp_calls.byn) | The calls of a program's functions for SLSQP |
| [`crates/driver/library/optimize_trf_factor.byn`](crates/driver/library/optimize_trf_factor.byn) | The factorization in each step of `method="trf"` |
| [`crates/driver/library/optimize_trf_steps.byn`](crates/driver/library/optimize_trf_steps.byn) | The steps of `method="trf"`, from `_lsq/trf.py` |
| [`crates/driver/library/optimize_trust.byn`](crates/driver/library/optimize_trust.byn) | The steps `lmdif` and `lmder` share, from `src/minpack.c` |
| [`crates/driver/library/optimize_zeros.byn`](crates/driver/library/optimize_zeros.byn) | `bisect`, `ridder`, `brentq` and `brenth`, from `Zeros/*.c` |
| [`crates/driver/library/optimize_fixed_point.byn`](crates/driver/library/optimize_fixed_point.byn) | `fixed_point`, from `_minpack_py.py` |
| [`crates/driver/library/optimize_isotonic.byn`](crates/driver/library/optimize_isotonic.byn) | `isotonic_regression`, from `_isotonic.py` and `_pava/pava_pybind.cpp` |
| [`crates/driver/library/optimize_slopes.byn`](crates/driver/library/optimize_slopes.byn) | `approx_fprime` and `check_grad`, from `_optimize.py` and `_numdiff.py` |

## ERFA

The routines of ERFA 2.0.1, the Essential Routines for Fundamental Astronomy, derived from the
International Astronomical Union's SOFA library, ported to Baryon step for step for the `erfa`
module (roadmaps 3.31.1 and 3.31.2), with their coefficient tables and the tests of
`t_erfa_c.c`. ERFA is under a BSD 3-clause license, whose text, from ERFA 2.0.1's `LICENSE`, is:

```text
Copyright (C) 2013-2021, NumFOCUS Foundation.
All rights reserved.

This library is derived, with permission, from the International
Astronomical Union's "Standards of Fundamental Astronomy" library,
available from http://www.iausofa.org.

The ERFA version is intended to retain identical
functionality to the SOFA library, but made distinct through
different function and file names, as set out in the SOFA license
conditions. The SOFA original has a role as a reference standard
for the IAU and IERS, and consequently redistribution is permitted only
in its unaltered state. The ERFA version is not subject to this
restriction and therefore can be included in distributions which do not
support the concept of "read only" software.

Although the intent is to replicate the SOFA API (other than replacement of
prefix names) and results (with the exception of bugs; any that are
discovered will be fixed), SOFA is not responsible for any errors found
in this version of the library.

If you wish to acknowledge the SOFA heritage, please acknowledge that
you are using a library derived from SOFA, rather than SOFA itself.


TERMS AND CONDITIONS

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

1 Redistributions of source code must retain the above copyright
   notice, this list of conditions and the following disclaimer.

2 Redistributions in binary form must reproduce the above copyright
   notice, this list of conditions and the following disclaimer in the
   documentation and/or other materials provided with the distribution.

3 Neither the name of the Standards Of Fundamental Astronomy Board, the
   International Astronomical Union nor the names of its contributors
   may be used to endorse or promote products derived from this software
   without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS
IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED
TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A
PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
HOLDER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED
TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR
PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF
LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING
NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

| File | Holds |
| --- | --- |
| [`crates/driver/library/erfa.byn`](crates/driver/library/erfa.byn) | The public module, which re-exports the rest |
| [`crates/driver/library/erfa_arguments.byn`](crates/driver/library/erfa_arguments.byn) | The fundamental arguments `fa*03` |
| [`crates/driver/library/erfa_astrometry.byn`](crates/driver/library/erfa_astrometry.byn) | `eraASTROM`, `ab`, `ld`, `ldsun`, `refco`, `pvtob`, `ae2hd`, the `apc*` and `apio` context builders, `atciqz` and `aticq` |
| [`crates/driver/library/erfa_calendar.byn`](crates/driver/library/erfa_calendar.byn) | `cal2jd`, `jd2cal`, the epochs, `dat` with its leap-second table, `d2dtf` and `dtf2d` |
| [`crates/driver/library/erfa_catalogs.byn`](crates/driver/library/erfa_catalogs.byn) | The Galactic, FK4, FK5 and Hipparcos conversions, with Seidelmann's FK4 matrices (roadmap 3.31.2) |
| [`crates/driver/library/erfa_cio.byn`](crates/driver/library/erfa_cio.byn) | The CIO locators `s00` with its series, `s00a`, `s00b`, `s06a`, the `xys*` routines, the `c2i*` matrices of IAU 2000 and `eo06a` (roadmap 3.31.2) |
| [`crates/driver/library/erfa_common.byn`](crates/driver/library/erfa_common.byn) | ERFA's constants and its `dint`, `dnint` and `dsign` macros |
| [`crates/driver/library/erfa_dates.byn`](crates/driver/library/erfa_dates.byn) | `jdcalf` (roadmap 3.31.2) |
| [`crates/driver/library/erfa_deflection.byn`](crates/driver/library/erfa_deflection.byn) | `LdBody`, `ldn`, `atciqn` and `aticqn` (roadmap 3.31.2) |
| [`crates/driver/library/erfa_ecliptic.byn`](crates/driver/library/erfa_ecliptic.byn) | `eqec06` and `eceq06` (roadmap 3.31.2) |
| [`crates/driver/library/erfa_ephemeris.byn`](crates/driver/library/erfa_ephemeris.byn) | `epv00` and `moon98` with the Moon's series |
| [`crates/driver/library/erfa_epv_earth_x.byn`](crates/driver/library/erfa_epv_earth_x.byn) | `epv00`'s Earth series for x |
| [`crates/driver/library/erfa_epv_earth_y.byn`](crates/driver/library/erfa_epv_earth_y.byn) | `epv00`'s Earth series for y |
| [`crates/driver/library/erfa_epv_earth_z.byn`](crates/driver/library/erfa_epv_earth_z.byn) | `epv00`'s Earth series for z |
| [`crates/driver/library/erfa_epv_sun.byn`](crates/driver/library/erfa_epv_sun.byn) | `epv00`'s Sun series |
| [`crates/driver/library/erfa_epv_terms.byn`](crates/driver/library/erfa_epv_terms.byn) | The sum over one of `epv00`'s series |
| [`crates/driver/library/erfa_fairhead.byn`](crates/driver/library/erfa_fairhead.byn) | `dtdb`'s 787 terms |
| [`crates/driver/library/erfa_geodetic.byn`](crates/driver/library/erfa_geodetic.byn) | `eform`, `gc2gd`, `gc2gde`, `gd2gc` and `gd2gce` |
| [`crates/driver/library/erfa_iau1980.byn`](crates/driver/library/erfa_iau1980.byn) | The IAU 1976 precession, the IAU 1980 nutation with its 106 terms, and the 1982 and 1994 sidereal times (roadmap 3.31.2) |
| [`crates/driver/library/erfa_horizon.byn`](crates/driver/library/erfa_horizon.byn) | `hd2ae` and `hd2pa` (roadmap 3.31.2) |
| [`crates/driver/library/erfa_iau2000.byn`](crates/driver/library/erfa_iau2000.byn) | The IAU 2000 bias, precession and nutation matrices and `nut00b` with its 77 terms (roadmap 3.31.2) |
| [`crates/driver/library/erfa_iau2006.byn`](crates/driver/library/erfa_iau2006.byn) | `pn06`, `pn06a`, `num06a`, `fw2xy` and `pb06` (roadmap 3.31.2) |
| [`crates/driver/library/erfa_longterm.byn`](crates/driver/library/erfa_longterm.byn) | The long-term precession routines `lt*` with their coefficients (roadmap 3.31.2) |
| [`crates/driver/library/erfa_lunisolar.byn`](crates/driver/library/erfa_lunisolar.byn) | `nut00a`'s luni-solar terms |
| [`crates/driver/library/erfa_nutation.byn`](crates/driver/library/erfa_nutation.byn) | `nut00a` and `nut06a` |
| [`crates/driver/library/erfa_observed.byn`](crates/driver/library/erfa_observed.byn) | `atioq` and `atoiq` |
| [`crates/driver/library/erfa_places.byn`](crates/driver/library/erfa_places.byn) | The `*13` context builders and transformations, `aper`, `atciq` and `atccq` (roadmap 3.31.2) |
| [`crates/driver/library/erfa_plan94.byn`](crates/driver/library/erfa_plan94.byn) | `plan94` with the planetary elements and periodic terms of Simon et al. (1994) (roadmap 3.31.2) |
| [`crates/driver/library/erfa_planetary.byn`](crates/driver/library/erfa_planetary.byn) | `nut00a`'s planetary terms |
| [`crates/driver/library/erfa_precession.byn`](crates/driver/library/erfa_precession.byn) | `obl06`, `obl80`, `pfw06`, `fw2m`, `pmat06`, `bp06`, `pnm06a` and `ecm06` |
| [`crates/driver/library/erfa_projections.byn`](crates/driver/library/erfa_projections.byn) | The gnomonic projections `tpxes`, `tpxev`, `tpsts`, `tpstv`, `tpors` and `tporv` (roadmap 3.31.2) |
| [`crates/driver/library/erfa_pv.byn`](crates/driver/library/erfa_pv.byn) | The vector, pv-vector and rotation-vector helpers of roadmap 3.31.2 |
| [`crates/driver/library/erfa_rotation.byn`](crates/driver/library/erfa_rotation.byn) | `era00`, the sidereal times, `bpn2xy`, `eors`, `s06` with its series, `c2ixys`, `c2i06a`, `sp00`, `pom00` and `c2tcio` |
| [`crates/driver/library/erfa_sexagesimal.byn`](crates/driver/library/erfa_sexagesimal.byn) | `a2af`, `a2tf`, `af2a`, `tf2a` and `tf2d` (roadmap 3.31.2) |
| [`crates/driver/library/erfa_sidereal.byn`](crates/driver/library/erfa_sidereal.byn) | `eect00` with its series, the `ee*` equations of the equinoxes, `gmst00`, `gst00a` and `gst00b` (roadmap 3.31.2) |
| [`crates/driver/library/erfa_stars.byn`](crates/driver/library/erfa_stars.byn) | `starpv`, `pvstar`, `starpm`, `pmsafe` and `pmpx` |
| [`crates/driver/library/erfa_terrestrial.byn`](crates/driver/library/erfa_terrestrial.byn) | The celestial-to-terrestrial matrices `c2t00a`, `c2t00b`, `c2t06a`, `c2txy`, `c2teqx` and `c2tpe` (roadmap 3.31.2) |
| [`crates/driver/library/erfa_time.byn`](crates/driver/library/erfa_time.byn) | The time-scale routines and `dtdb` |
| [`crates/driver/library/erfa_vector.byn`](crates/driver/library/erfa_vector.byn) | The vector and matrix routines |
| [`crates/driver/library/erfa_xy06.byn`](crates/driver/library/erfa_xy06.byn) | `xy06` with its polynomials (roadmap 3.31.2) |
| [`crates/driver/library/erfa_xy06_amplitudes.byn`](crates/driver/library/erfa_xy06_amplitudes.byn) | `xy06`'s 4755 amplitudes (roadmap 3.31.2) |
| [`crates/driver/library/erfa_xy06_frequencies.byn`](crates/driver/library/erfa_xy06_frequencies.byn) | `xy06`'s 1309 luni-solar and planetary frequencies (roadmap 3.31.2) |
| [`crates/driver/library/erfa_xy06_terms.byn`](crates/driver/library/erfa_xy06_terms.byn) | The sum over one of `xy06`'s frequency tables, and its frequency pointers (roadmap 3.31.2) |
| [`crates/driver/tests/fixtures/erfa/`](crates/driver/tests/fixtures/erfa/) | The tests of `t_erfa_c.c`, translated |

## AstroPy's time, units, statistics and convolution

AstroBaryon's `Time` and `TimeDelta` and their engine (roadmap 4.2.2.2) follow `astropy.time` 8.0.2
step for step: its two-part arithmetic, its JD, MJD, ISO and ISOT formats, its path between time
scales, and the classes' arithmetic, comparisons and error messages. AstroBaryon's table of units
(roadmap 4.2.3.1) is `astropy.units` 8.0.2's: each unit's names and its decomposition into AstroPy's
irreducible units. Its constants (roadmap 4.2.3.1) are `astropy.constants` 8.0.2's default set: its
names, units and the values it works out. Its sigma clipping and robust statistics (roadmap 4.2.9.1)
follow `astropy.stats` 8.0.2 step for step, the C code of its sigma clipping along an axis included,
with its error messages; the rest of its statistics (roadmap 4.2.9.3) follows `astropy.stats` 8.0.3;
and its convolution with kernels follows `astropy.convolution` 8.0.2 and the C code of its direct
convolution.
AstroPy is under its BSD 3-clause license, whose text, from AstroPy 8.0.2's `LICENSE.rst`, is:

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

| File | Holds |
| --- | --- |
| [`crates/driver/library/astrobaryon.time.byn`](crates/driver/library/astrobaryon.time.byn) | The `Time` class of `astropy/time/core.py`: its constructors, format and scale attributes, arithmetic and comparisons |
| [`crates/driver/library/astrobaryon_time_delta.byn`](crates/driver/library/astrobaryon_time_delta.byn) | The `TimeDelta` class of `astropy/time/core.py`: its constructors, attributes, arithmetic and comparisons |
| [`crates/driver/library/astrobaryon_time_spans.byn`](crates/driver/library/astrobaryon_time_spans.byn) | The formats `TimeDeltaQuantityString` and `TimeDeltaDatetime` of `astropy/time/formats.py` |
| [`crates/driver/library/astrobaryon_time_calendar.byn`](crates/driver/library/astrobaryon_time_calendar.byn) | The reading of a time in the format `TimeYMDHMS` of `astropy/time/formats.py` |
| [`crates/driver/library/astrobaryon_time_choices.byn`](crates/driver/library/astrobaryon_time_choices.byn) | The guessing of a format and the default scale of each format, from `Time._get_time_fmt` in `astropy/time/core.py` and `_default_scale` in `formats.py` |
| [`crates/driver/library/astrobaryon_time_counts.byn`](crates/driver/library/astrobaryon_time_counts.byn) | The `unix`, `unix_tai`, `gps`, `cxcsec`, `decimalyear`, `jyear`, `byear`, `jyear_str` and `byear_str` formats of `astropy/time/formats.py` |
| [`crates/driver/library/astrobaryon_time_texts.byn`](crates/driver/library/astrobaryon_time_texts.byn) | The `yday`, `fits` and `datetime` formats of `astropy/time/formats.py`, with the day-of-year fast parser of `astropy/time/src/parse_times.c` |
| [`crates/driver/library/astrobaryon_time_rules.byn`](crates/driver/library/astrobaryon_time_rules.byn) | The scale and format names of `astropy/time/core.py` and `formats.py`, with AstroPy's error messages |
| [`crates/driver/library/astrobaryon_timeseries_steps.byn`](crates/driver/library/astrobaryon_timeseries_steps.byn) | The fold of `TimeSeries.fold` in `astropy/timeseries/sampled.py` and the dates of the Kepler and TESS reader in `astropy/timeseries/io/kepler.py` |
| [`crates/driver/library/astrobaryon_timeseries_bins.byn`](crates/driver/library/astrobaryon_timeseries_bins.byn) | The binning of `aggregate_downsample` and `nanmean_reduceat` in `astropy/timeseries/downsample.py` |
| [`crates/driver/library/astrobaryon_timeseries_functions.byn`](crates/driver/library/astrobaryon_timeseries_functions.byn) | `TimeSeries.fold` in `astropy/timeseries/sampled.py`, the bins of `aggregate_downsample` and `BinnedTimeSeries` in `downsample.py` and `binned.py`, and the times of the Kepler and TESS reader in `io/kepler.py` |
| [`crates/driver/library/astrobaryon_light_curves.byn`](crates/driver/library/astrobaryon_light_curves.byn) | The Kepler and TESS reader of `astropy/timeseries/io/kepler.py`: its names, units and rows |
| [`crates/driver/library/astrobaryon_time_arithmetic.byn`](crates/driver/library/astrobaryon_time_arithmetic.byn) | `two_sum`, `two_product` and `day_frac` of `astropy/time/utils.py` |
| [`crates/driver/library/astrobaryon_time_deltas.byn`](crates/driver/library/astrobaryon_time_deltas.byn) | The `TimeDelta` formats, the scale offsets and `Time.__add__` and `__sub__` of `astropy/time/core.py` and `formats.py` |
| [`crates/driver/library/astrobaryon_time_formats.byn`](crates/driver/library/astrobaryon_time_formats.byn) | The JD, MJD, ISO and ISOT formats of `astropy/time/formats.py`, with the fast parser of `astropy/time/src/parse_times.c` |
| [`crates/driver/library/astrobaryon_time_scales.byn`](crates/driver/library/astrobaryon_time_scales.byn) | The scale changes of `Time._set_scale` and `_get_delta_tdb_tt` in `astropy/time/core.py` |
| [`crates/driver/library/astrobaryon_time_ut1.byn`](crates/driver/library/astrobaryon_time_ut1.byn) | `Time._get_delta_ut1_utc` of `astropy/time/core.py`: where UT1 − UTC is read on the way to and from UT1 |
| [`crates/driver/tests/fixtures/astrobaryon_time/`](crates/driver/tests/fixtures/astrobaryon_time/) | The programs that check `Time`, `TimeDelta` and the engine against AstroPy, with its values |
| [`crates/driver/tests/fixtures/astrobaryon_timeseries/`](crates/driver/tests/fixtures/astrobaryon_timeseries/) | The scripts and programs that check the time series steps against AstroPy, with its values |
| [`crates/driver/library/astrobaryon.units.byn`](crates/driver/library/astrobaryon.units.byn) | Every unit `astropy.units` names, with AstroPy's names, aliases and decomposed scales, generated from AstroPy |
| [`crates/driver/library/astrobaryon.units.imperial.byn`](crates/driver/library/astrobaryon.units.imperial.byn) | Every unit `astropy.units.imperial` names, with AstroPy's names, aliases and decomposed scales, generated from AstroPy |
| [`crates/driver/library/astrobaryon_units_names.byn`](crates/driver/library/astrobaryon_units_names.byn) | Every name AstroPy's unit registry reads in a unit's text, grouped under the name AstroPy writes the unit by, and the names and sizes of the units FITS has, generated from AstroPy |
| [`crates/lowering/src/unit_names.rs`](crates/lowering/src/unit_names.rs) | The symbols AstroPy writes units by in its LaTeX and Unicode text, from `NamedUnit._format`, generated |
| [`crates/driver/library/astrobaryon_units_fits.byn`](crates/driver/library/astrobaryon_units_fits.byn) | How `unit.to_string("fits")` writes a unit, in `astropy/units/format/fits.py` and `astropy/units/format/utils.py` |
| [`crates/driver/library/astrobaryon_units_text.byn`](crates/driver/library/astrobaryon_units_text.byn) | How AstroPy's `Unit(text)` reads a unit's text and how its `str(unit)` writes it back, in `astropy/units/format/generic.py` and `astropy/units/core.py` |
| [`crates/driver/library/astrobaryon_nddata_arithmetic.byn`](crates/driver/library/astrobaryon_nddata_arithmetic.byn) | How `CCDData`'s arithmetic carries uncertainties, units and masks, in `astropy/nddata/nduncertainty.py` and `astropy/nddata/mixins/ndarithmetic.py` |
| [`crates/driver/library/astrobaryon_nddata_ccd.byn`](crates/driver/library/astrobaryon_nddata_ccd.byn) | What `CCDData.write` and `CCDData.read` write and read, in `astropy/nddata/ccddata.py` |
| [`crates/driver/tests/fixtures/astrobaryon_units/`](crates/driver/tests/fixtures/astrobaryon_units/) | The script that generates the table, and the program that checks it against AstroPy, with its output |
| [`crates/driver/library/astrobaryon_units_equivalencies.byn`](crates/driver/library/astrobaryon_units_equivalencies.byn) | The pair matching of `UnitBase._apply_equivalencies` in `astropy/units/core.py`, and the pair functions of `astropy/units/equivalencies.py` |
| [`crates/driver/library/astrobaryon_units_equivalency_kinds.byn`](crates/driver/library/astrobaryon_units_equivalency_kinds.byn) | The equivalency functions of `astropy/units/equivalencies.py`: their pairs, units and constants |
| [`crates/driver/library/astrobaryon_units_equivalency_names.byn`](crates/driver/library/astrobaryon_units_equivalency_names.byn) | AstroPy's public names of the equivalency functions of `astropy/units/equivalencies.py` that take a quantity, generated |
| [`crates/driver/library/astrobaryon_units_equivalency_scales.byn`](crates/driver/library/astrobaryon_units_equivalency_scales.byn) | `beam_angular_area`, `pixel_scale`, `plate_scale`, `zero_point_flux`, `thermodynamic_temperature`, `magnetic_flux_field`, `doppler_redshift`, `logarithmic` and `molar_mass_amu` of `astropy/units/equivalencies.py` |
| [`crates/driver/library/astrobaryon_units_physical.byn`](crates/driver/library/astrobaryon_units_physical.byn) | AstroPy's physical types by irreducible units, from `astropy/units/physical.py`, generated |
| [`crates/driver/tests/fixtures/astrobaryon_equivalencies/`](crates/driver/tests/fixtures/astrobaryon_equivalencies/) | The scripts that write the physical-type table and the public names, and the programs that check the equivalencies against AstroPy, with AstroPy's results |
| [`crates/driver/library/astrobaryon.constants.byn`](crates/driver/library/astrobaryon.constants.byn) | Every constant `astropy.constants` gives by default, with AstroPy's names, values, units and sources, generated from AstroPy |
| [`crates/driver/tests/fixtures/astrobaryon_constants/`](crates/driver/tests/fixtures/astrobaryon_constants/) | The script that generates the constants, and the program that checks them against AstroPy, with its output |
| [`crates/driver/library/astrobaryon_stats_bounds.byn`](crates/driver/library/astrobaryon_stats_bounds.byn) | The clipping bounds of `astropy/stats/sigma_clipping.py` along an axis, with `compute_bounds.c` and `wirth_select.c` of `astropy/stats/src/` translated |
| [`crates/driver/library/astrobaryon_stats_whole.byn`](crates/driver/library/astrobaryon_stats_whole.byn) | The loop of `astropy/stats/sigma_clipping.py` that clips data as a whole |
| [`crates/driver/library/astrobaryon_stats_axis.byn`](crates/driver/library/astrobaryon_stats_axis.byn) | `sigma_clip` of stacks and `sigma_clipped_stats` along an axis, of `astropy/stats/sigma_clipping.py` |
| [`crates/driver/library/astrobaryon_stats_clip.byn`](crates/driver/library/astrobaryon_stats_clip.byn) | `SigmaClip` and `sigma_clip` of `astropy/stats/sigma_clipping.py` |
| [`crates/driver/library/astrobaryon_stats_summary.byn`](crates/driver/library/astrobaryon_stats_summary.byn) | `sigma_clipped_stats` of `astropy/stats/sigma_clipping.py` |
| [`crates/driver/library/astrobaryon_stats_grow.byn`](crates/driver/library/astrobaryon_stats_grow.byn) | Clipping that grows, `_sigmaclip_withaxis` of `astropy/stats/sigma_clipping.py` |
| [`crates/driver/library/astrobaryon_stats_biweight.byn`](crates/driver/library/astrobaryon_stats_biweight.byn) | `median_absolute_deviation` and `mad_std` of `astropy/stats/funcs.py`, and the biweight statistics of `astropy/stats/biweight.py` |
| [`crates/driver/library/astrobaryon_stats_circular.byn`](crates/driver/library/astrobaryon_stats_circular.byn) | The circular statistics, tests and von Mises fit of `astropy/stats/circstats.py` |
| [`crates/driver/library/astrobaryon_stats_kuiper.byn`](crates/driver/library/astrobaryon_stats_kuiper.byn) | `kuiper`, `kuiper_two` and `kuiper_false_positive_probability` of `astropy/stats/funcs.py` |
| [`crates/driver/library/astrobaryon_stats_resample.byn`](crates/driver/library/astrobaryon_stats_resample.byn) | `bootstrap` of `astropy/stats/funcs.py`, and `jackknife_resampling` and `jackknife_stats` of `astropy/stats/jackknife.py` |
| [`crates/driver/library/astrobaryon_stats_intervals.byn`](crates/driver/library/astrobaryon_stats_intervals.byn) | `binom_conf_interval` and `poisson_conf_interval` of `astropy/stats/funcs.py` |
| [`crates/driver/library/astrobaryon_stats_criteria.byn`](crates/driver/library/astrobaryon_stats_criteria.byn) | The information criteria of `astropy/stats/info_theory.py`, and `binned_binom_proportion` and `signal_to_noise_oir_ccd` of `astropy/stats/funcs.py` |
| [`crates/driver/library/astrobaryon_stats_clipped.byn`](crates/driver/library/astrobaryon_stats_clipped.byn) | `SigmaClippedStats` of `astropy/stats/sigma_clipping.py` |
| [`crates/driver/library/astrobaryon_stats_covariance.byn`](crates/driver/library/astrobaryon_stats_covariance.byn) | `biweight_midcovariance` and `biweight_midcorrelation` of `astropy/stats/biweight.py` |
| [`crates/driver/library/astrobaryon_stats_exposure.byn`](crates/driver/library/astrobaryon_stats_exposure.byn) | `fold_intervals`, `cdf_from_intervals`, `histogram_intervals` and `interval_overlap_length` of `astropy/stats/funcs.py` |
| [`crates/driver/library/astrobaryon_stats_ripley.byn`](crates/driver/library/astrobaryon_stats_ripley.byn) | `RipleysKEstimator` of `astropy/stats/spatial.py` |
| [`crates/driver/library/astrobaryon_stats_bayesian_counts.byn`](crates/driver/library/astrobaryon_stats_bayesian_counts.byn) | The Kraft, Burrows and Nousek interval, `_scipy_kraft_burrows_nousek` of `astropy/stats/funcs.py`, through the library's `brentq` and QUADPACK ports |
| [`crates/driver/library/astrobaryon.convolution.byn`](crates/driver/library/astrobaryon.convolution.byn) | `convolve` of `astropy/convolution/convolve.py`: its arguments, checks and masks |
| [`crates/driver/library/astrobaryon_convolution_core.byn`](crates/driver/library/astrobaryon_convolution_core.byn) | The padding and normalization of `convolve.py`, with `convolve1d` and `convolve2d` of `astropy/convolution/src/convolve.c` translated |
| [`crates/driver/library/astrobaryon_convolution_kernels.byn`](crates/driver/library/astrobaryon_convolution_kernels.byn) | `Kernel1D`, `Kernel2D` and their normalization from `astropy/convolution/core.py`, and five kernels of `kernels.py` |
| [`crates/driver/library/astrobaryon_convolution_models.byn`](crates/driver/library/astrobaryon_convolution_models.byn) | `discretize_model` of `astropy/convolution/utils.py` and the Gaussian, box, disk, ring, trapezoid, Ricker wavelet, Airy and Moffat models of `astropy/modeling/functional_models.py` |
| [`crates/driver/library/astrobaryon_convolution_model_kernels.byn`](crates/driver/library/astrobaryon_convolution_model_kernels.byn) | `Model1DKernel` and `Model2DKernel` of `astropy/convolution/kernels.py`, with the sampling of `discretize_model` of `astropy/convolution/utils.py` |
| [`crates/driver/library/astrobaryon_convolution_shapes.byn`](crates/driver/library/astrobaryon_convolution_shapes.byn) | `Ring2DKernel`, `Trapezoid1DKernel`, `TrapezoidDisk2DKernel`, `RickerWavelet1DKernel`, `RickerWavelet2DKernel`, `AiryDisk2DKernel` and `Moffat2DKernel` of `astropy/convolution/kernels.py` |
| [`crates/driver/library/astrobaryon_convolution_arithmetic.byn`](crates/driver/library/astrobaryon_convolution_arithmetic.byn) | `add_kernel_arrays_1D` and `add_kernel_arrays_2D` of `astropy/convolution/utils.py` |
| [`crates/driver/library/astrobaryon_convolution_fft.byn`](crates/driver/library/astrobaryon_convolution_fft.byn) | `convolve_fft` of `astropy/convolution/convolve.py`, with `human_file_size` of `astropy/utils/console.py` |
| [`crates/driver/library/astrobaryon_convolution_gaps.byn`](crates/driver/library/astrobaryon_convolution_gaps.byn) | `interpolate_replace_nans` of `astropy/convolution/convolve.py`, worked out at the missing pixels alone |
| [`crates/driver/library/astrobaryon_models_parameter.byn`](crates/driver/library/astrobaryon_models_parameter.byn) | `Parameter` of `astropy/modeling/parameters.py`, and the constants of `astropy/modeling/functional_models.py` |
| [`crates/driver/library/astrobaryon_models_gaussian.byn`](crates/driver/library/astrobaryon_models_gaussian.byn) | `Gaussian1D` and `Gaussian2D` of `astropy/modeling/functional_models.py` |
| [`crates/driver/library/astrobaryon_models_moffat.byn`](crates/driver/library/astrobaryon_models_moffat.byn) | `Moffat2D` and `Const2D` of `astropy/modeling/functional_models.py` |
| [`crates/driver/library/astrobaryon_wcs_wcs.byn`](crates/driver/library/astrobaryon_wcs_wcs.byn) | The names, arguments and error messages of the `WCS` class of `astropy/wcs/wcs.py`; the projections themselves are written from the FITS WCS papers, not from wcslib |
| [`crates/driver/library/astrobaryon_wcs_alternate.byn`](crates/driver/library/astrobaryon_wcs_alternate.byn) | `add_stokes_axis_to_wcs` of `astropy/wcs/utils.py` and the names of `find_all_wcs` of `astropy/wcs/wcs.py` |
| [`crates/driver/library/astrobaryon_wcs_info.byn`](crates/driver/library/astrobaryon_wcs_info.byn) | `CTYPE_TO_UCD1` and `axis_correlation_matrix` of `astropy/wcs/wcsapi/fitswcs.py` and `wcs_info_str` of `astropy/wcs/wcsapi/utils.py` |
| [`crates/driver/library/astrobaryon_wcs_letters.byn`](crates/driver/library/astrobaryon_wcs_letters.byn) | The error messages for a `key` of `astropy/wcs/wcs.py` |
| [`crates/driver/library/astrobaryon_wcs_sip.byn`](crates/driver/library/astrobaryon_wcs_sip.byn) | `Sip` and its polynomials, from `astropy/wcs/src/sip.c` and `sip_wrap.c`, and `WCS._read_sip_kw` of `astropy/wcs/wcs.py` |
| [`crates/driver/library/astrobaryon_wcs_solve.byn`](crates/driver/library/astrobaryon_wcs_solve.byn) | `WCS._all_world2pix` and `NoConvergence` of `astropy/wcs/wcs.py` |
| [`crates/driver/library/astrobaryon_wcs_slice.byn`](crates/driver/library/astrobaryon_wcs_slice.byn) | `WCS.slice`, `_scale_pixel_axis` and `_scale_sip_coefficients` of `astropy/wcs/wcs.py`, and `simplify_basic_index` of `astropy/utils/shapes.py` |
| [`crates/driver/library/astrobaryon_wcs_sky.byn`](crates/driver/library/astrobaryon_wcs_sky.byn) | `wcs_to_celestial_frame` of `astropy/wcs/utils.py` |
| [`crates/driver/library/astrobaryon_wcs_convert.byn`](crates/driver/library/astrobaryon_wcs_convert.byn) | `pixel_to_skycoord`, `skycoord_to_pixel` and `pixel_to_pixel` of `astropy/wcs/utils.py` |
| [`crates/driver/library/astrobaryon_wcs_fit.byn`](crates/driver/library/astrobaryon_wcs_fit.byn) | `fit_wcs_from_points` of `astropy/wcs/utils.py` |
| [`crates/driver/library/astrobaryon_wcs_made.byn`](crates/driver/library/astrobaryon_wcs_made.byn) | `celestial_frame_to_wcs` of `astropy/wcs/utils.py` |
| [`crates/driver/library/astrobaryon_wcs_scales.byn`](crates/driver/library/astrobaryon_wcs_scales.byn) | `proj_plane_pixel_scales`, `proj_plane_pixel_area`, `is_proj_plane_distorted`, `non_celestial_pixel_scales` and `local_partial_pixel_derivatives` of `astropy/wcs/utils.py` |
| [`crates/driver/library/astrobaryon_nddata_bitmask.byn`](crates/driver/library/astrobaryon_nddata_bitmask.byn) | `interpret_bit_flags` and `bitfield_to_boolean_mask` of `astropy/nddata/bitmask.py` |
| [`crates/driver/library/astrobaryon_nddata_blocks.byn`](crates/driver/library/astrobaryon_nddata_blocks.byn) | `reshape_as_blocks`, `block_reduce` and `block_replicate` of `astropy/nddata/blocks.py` |
| [`crates/driver/library/astrobaryon_nddata_ccd_files.byn`](crates/driver/library/astrobaryon_nddata_ccd_files.byn) | `fits_ccddata_reader` and `fits_ccddata_writer` of `astropy/nddata/ccddata.py` |
| [`crates/driver/library/astrobaryon_nddata_utils.byn`](crates/driver/library/astrobaryon_nddata_utils.byn) | `overlap_slices`, `extract_array`, `add_array` and `subpixel_indices` of `astropy/nddata/utils.py`, which Photutils' `CutoutImage` calls too |
| [`crates/driver/library/astrobaryon_nddata_cutout.byn`](crates/driver/library/astrobaryon_nddata_cutout.byn) | `Cutout2D` of `astropy/nddata/utils.py`: its rounding, modes, cut world coordinate system and error messages |
| [`crates/driver/tests/fixtures/astrobaryon_modeling/`](crates/driver/tests/fixtures/astrobaryon_modeling/) | The script that records AstroPy's models, and the program that checks them, with its values |
| [`crates/driver/tests/fixtures/wcs/`](crates/driver/tests/fixtures/wcs/) | The scripts that record AstroPy's answers for 180 systems, four headers, 60 SIP distortions and `SkyCoord` results, and the programs that check `astrobaryon.wcs` against them |
| [`crates/driver/library/astrobaryon_models_fittable.byn`](crates/driver/library/astrobaryon_models_fittable.byn) | The fittable model base classes of `astropy/modeling/core.py`, as traits |
| [`crates/driver/library/astrobaryon_models_integrate.byn`](crates/driver/library/astrobaryon_models_integrate.byn) | `discretize_integrate_1D` and `discretize_integrate_2D` of `astropy/convolution/utils.py` |
| [`crates/driver/library/astrobaryon_fitting.byn`](crates/driver/library/astrobaryon_fitting.byn) | The constraint handling, objective, Jacobian wrapper and covariance of `astropy/modeling/fitting.py`, with the `leastsq` driver and messages of SciPy's `scipy/optimize/_minpack_py.py` |
| [`crates/driver/library/astrobaryon_fitting_runs.byn`](crates/driver/library/astrobaryon_fitting_runs.byn) | The fitter runs and non-finite filtering of `astropy/modeling/fitting.py` |
| [`crates/driver/library/astrobaryon_models_profiles.byn`](crates/driver/library/astrobaryon_models_profiles.byn) | `Lorentz1D` and `Moffat1D` of `astropy/modeling/functional_models.py` |
| [`crates/driver/library/astrobaryon_models_lines.byn`](crates/driver/library/astrobaryon_models_lines.byn) | `Const1D` and `Linear1D` of `astropy/modeling/functional_models.py` |
| [`crates/driver/library/astrobaryon_models_powerlaws.byn`](crates/driver/library/astrobaryon_models_powerlaws.byn) | `PowerLaw1D` and `BrokenPowerLaw1D` of `astropy/modeling/powerlaws.py` |
| [`crates/driver/library/astrobaryon_models_curved_powerlaws.byn`](crates/driver/library/astrobaryon_models_curved_powerlaws.byn) | `ExponentialCutoffPowerLaw1D` and `LogParabola1D` of `astropy/modeling/powerlaws.py` |
| [`crates/driver/library/astrobaryon_models_tabular.byn`](crates/driver/library/astrobaryon_models_tabular.byn) | `Tabular1D` and `Tabular2D` of `astropy/modeling/tabular.py`; the values are read as in SciPy 1.18.1's `scipy/interpolate/_rgi.py`, under [SciPy's license](#scipys-fitpack-in-c) |
| [`crates/driver/library/astrobaryon_models_tabular_axes.byn`](crates/driver/library/astrobaryon_models_tabular_axes.byn) | The interpolation of SciPy 1.18.1's `scipy/interpolate/_rgi.py`, under [SciPy's license](#scipys-fitpack-in-c) |
| [`crates/driver/library/astrobaryon_models_text.byn`](crates/driver/library/astrobaryon_models_text.byn) | The text of a model, `Model.__str__` and `Model.__repr__` of `astropy/modeling/core.py`, with the table of `astropy/table/pprint.py` |
| [`crates/driver/library/astrobaryon_models_tree.byn`](crates/driver/library/astrobaryon_models_tree.byn) | The arithmetic, composition and `fix_inputs` of `CompoundModel` and its `fit_deriv` from `astropy/modeling/core.py` |
| [`crates/driver/library/astrobaryon_models_compound.byn`](crates/driver/library/astrobaryon_models_compound.byn) | `CompoundModel` and `fix_inputs` for models of one input, from `astropy/modeling/core.py` |
| [`crates/driver/library/astrobaryon_models_compound_2d.byn`](crates/driver/library/astrobaryon_models_compound_2d.byn) | `CompoundModel` for models of two inputs, from `astropy/modeling/core.py` |
| [`crates/driver/library/astrobaryon_models_network.byn`](crates/driver/library/astrobaryon_models_network.byn) | `CompoundModel` for models side by side, fed into one another and joined by arithmetic, from `astropy/modeling/core.py` |
| [`crates/driver/library/astrobaryon_models_transforms.byn`](crates/driver/library/astrobaryon_models_transforms.byn) | `CompoundModel` for models that give one value or two, from `astropy/modeling/core.py` |
| [`crates/driver/library/astrobaryon_models_transforms_3.byn`](crates/driver/library/astrobaryon_models_transforms_3.byn) | `CompoundModel` for models that give three values or four, from `astropy/modeling/core.py` |
| [`crates/driver/library/astrobaryon_models_separable.byn`](crates/driver/library/astrobaryon_models_separable.byn) | `is_separable` and `separability_matrix` of `astropy/modeling/separable.py` |
| [`crates/driver/library/astrobaryon_models_mappings.byn`](crates/driver/library/astrobaryon_models_mappings.byn) | `Mapping` and `Identity` of `astropy/modeling/mappings.py` |
| [`crates/driver/library/astrobaryon_models_rotations.byn`](crates/driver/library/astrobaryon_models_rotations.byn) | `Rotation2D` of `astropy/modeling/rotations.py` and `AffineTransformation2D` of `astropy/modeling/projections.py` |
| [`crates/driver/library/astrobaryon_models_several.byn`](crates/driver/library/astrobaryon_models_several.byn) | The parameters, inverses and text of the models of `mappings.py`, `rotations.py`, `projections.py` and `polynomial.py` that rearrange or turn coordinates |
| [`crates/driver/library/astrobaryon_models_sky_rotations.byn`](crates/driver/library/astrobaryon_models_sky_rotations.byn) | The rotations on the sky and in space of `astropy/modeling/rotations.py`, and `SIP` and `InverseSIP` of `astropy/modeling/polynomial.py` |
| [`crates/driver/library/astrobaryon_models_turns.byn`](crates/driver/library/astrobaryon_models_turns.byn) | The mathematics of the rotations of `astropy/modeling/rotations.py` |
| [`crates/driver/library/astrobaryon_models_sip.byn`](crates/driver/library/astrobaryon_models_sip.byn) | The mathematics and the text of `SIP` and `InverseSIP` of `astropy/modeling/polynomial.py` |
| [`crates/driver/library/astrobaryon_models_shifts.byn`](crates/driver/library/astrobaryon_models_shifts.byn) | `Shift`, `Scale` and `Multiply` of `astropy/modeling/functional_models.py` |
| [`crates/driver/library/astrobaryon_models_blackbody.byn`](crates/driver/library/astrobaryon_models_blackbody.byn) | `BlackBody` of `astropy/modeling/physical_models.py`, per unit frequency, with the spectral and spectral density conversions of `astropy/units/equivalencies.py` and `astropy/units/core.py` |
| [`crates/driver/library/astrobaryon_models_blackbody_lambda.byn`](crates/driver/library/astrobaryon_models_blackbody_lambda.byn) | `BlackBody` of `astropy/modeling/physical_models.py`, per unit wavelength, and its constructor's choice of output unit |
| [`crates/driver/library/astrobaryon_models_nfw.byn`](crates/driver/library/astrobaryon_models_nfw.byn) | `NFW` of `astropy/modeling/physical_models.py` |
| [`crates/driver/library/astrobaryon_models_boxes.byn`](crates/driver/library/astrobaryon_models_boxes.byn) | `Box1D` and `Trapezoid1D` of `astropy/modeling/functional_models.py` |
| [`crates/driver/library/astrobaryon_models_planes.byn`](crates/driver/library/astrobaryon_models_planes.byn) | `Box2D` and `Planar2D` of `astropy/modeling/functional_models.py` |
| [`crates/driver/library/astrobaryon_models_radial.byn`](crates/driver/library/astrobaryon_models_radial.byn) | `Sersic1D` and `Sersic2D` of `astropy/modeling/functional_models.py` |
| [`crates/driver/library/astrobaryon_models_airy.byn`](crates/driver/library/astrobaryon_models_airy.byn) | `AiryDisk2D` of `astropy/modeling/functional_models.py` |
| [`crates/driver/library/astrobaryon_fitting_outliers.byn`](crates/driver/library/astrobaryon_fitting_outliers.byn) | `FittingWithOutlierRemoval` of `astropy/modeling/fitting.py` |
| [`crates/driver/library/astrobaryon_fitting_simplex.byn`](crates/driver/library/astrobaryon_fitting_simplex.byn) | `SimplexLSQFitter` of `astropy/modeling/fitting.py`, with `Simplex` of `optimizers.py` and `leastsquare` of `statistic.py` |
| [`crates/driver/library/astrobaryon_fitting_slsqp.byn`](crates/driver/library/astrobaryon_fitting_slsqp.byn) | `SLSQPLSQFitter` of `astropy/modeling/fitting.py` |
| [`crates/driver/library/astrobaryon_fitting_least_squares.byn`](crates/driver/library/astrobaryon_fitting_least_squares.byn) | `DogBoxLSQFitter` and `LMLSQFitter` of `astropy/modeling/fitting.py` |
| [`crates/driver/library/astrobaryon_fitting_solvers.byn`](crates/driver/library/astrobaryon_fitting_solvers.byn) | How those fitters run SciPy's `least_squares`, with the steps of SciPy 1.18.1's `scipy/optimize/_lsq/dogbox.py`, under SciPy's BSD 3-clause license given under [SciPy's FITPACK in C](#scipys-fitpack-in-c) |
| [`crates/driver/library/astrobaryon_models_arcs.byn`](crates/driver/library/astrobaryon_models_arcs.byn) | `ArcSine1D`, `ArcCosine1D` and `ArcTangent1D` of `astropy/modeling/functional_models.py` |
| [`crates/driver/library/astrobaryon_models_bends.byn`](crates/driver/library/astrobaryon_models_bends.byn) | `SmoothlyBrokenPowerLaw1D` and `Schechter1D` of `astropy/modeling/powerlaws.py` |
| [`crates/driver/library/astrobaryon_models_clusters.byn`](crates/driver/library/astrobaryon_models_clusters.byn) | `KingProjectedAnalytic1D` of `astropy/modeling/functional_models.py` and `Plummer1D` of `physical_models.py` |
| [`crates/driver/library/astrobaryon_models_disks.byn`](crates/driver/library/astrobaryon_models_disks.byn) | `Disk2D`, `Ring2D` and `TrapezoidDisk2D` of `astropy/modeling/functional_models.py` |
| [`crates/driver/library/astrobaryon_models_ellipses.byn`](crates/driver/library/astrobaryon_models_ellipses.byn) | `Ellipse2D` and `GeneralSersic2D` of `astropy/modeling/functional_models.py` |
| [`crates/driver/library/astrobaryon_models_exponentials.byn`](crates/driver/library/astrobaryon_models_exponentials.byn) | `Exponential1D`, `Logarithmic1D` and `RedshiftScaleFactor` of `astropy/modeling/functional_models.py` |
| [`crates/driver/library/astrobaryon_models_features.byn`](crates/driver/library/astrobaryon_models_features.byn) | `RickerWavelet1D` of `astropy/modeling/functional_models.py` and `Drude1D` of `physical_models.py` |
| [`crates/driver/library/astrobaryon_models_hermite.byn`](crates/driver/library/astrobaryon_models_hermite.byn) | `Hermite1D` of `astropy/modeling/polynomial.py` |
| [`crates/driver/library/astrobaryon_models_peaks_2d.byn`](crates/driver/library/astrobaryon_models_peaks_2d.byn) | `Lorentz2D` and `RickerWavelet2D` of `astropy/modeling/functional_models.py` |
| [`crates/driver/library/astrobaryon_models_waves.byn`](crates/driver/library/astrobaryon_models_waves.byn) | `Sine1D`, `Cosine1D` and `Tangent1D` of `astropy/modeling/functional_models.py` |
| [`crates/driver/library/astrobaryon_models_voigt.byn`](crates/driver/library/astrobaryon_models_voigt.byn) | `Voigt1D` of `astropy/modeling/functional_models.py` |
| [`crates/driver/library/astrobaryon.visualization.wcsaxes.utils.byn`](crates/driver/library/astrobaryon.visualization.wcsaxes.utils.byn) | `select_step_degree`, `select_step_hour` and `select_step_scalar` of `astropy/visualization/wcsaxes/utils.py` |
| [`crates/driver/library/astrobaryon_axes_corners.byn`](crates/driver/library/astrobaryon_axes_corners.byn) | `add_beam` and `add_scalebar` of `astropy/visualization/wcsaxes/helpers.py` |
| [`crates/driver/library/astrobaryon_axes_shapes.byn`](crates/driver/library/astrobaryon_axes_shapes.byn) | `SphericalCircle` and `Quadrangle` of `astropy/visualization/wcsaxes/patches.py`, and the transforms of `wcsaxes/wcsapi.py` |
| [`crates/driver/library/astrobaryon_table_near.byn`](crates/driver/library/astrobaryon_table_near.byn) | `join_skycoord` and `join_distance` of `astropy/table/operations.py` |
| [`crates/driver/library/astrobaryon_models_polynomials.byn`](crates/driver/library/astrobaryon_models_polynomials.byn) | `Polynomial1D` and `Chebyshev1D` of `astropy/modeling/polynomial.py` |
| [`crates/driver/library/astrobaryon_models_legendre.byn`](crates/driver/library/astrobaryon_models_legendre.byn) | `Legendre1D` of `astropy/modeling/polynomial.py` |
| [`crates/driver/library/astrobaryon_models_coefficients.byn`](crates/driver/library/astrobaryon_models_coefficients.byn) | The names of the coefficients, `c0` and `c0_0` on, of the models of `astropy/modeling/polynomial.py` |
| [`crates/driver/library/astrobaryon_models_polynomial_2d.byn`](crates/driver/library/astrobaryon_models_polynomial_2d.byn) | `Polynomial2D` of `astropy/modeling/polynomial.py`, with its `multivariate_horner` |
| [`crates/driver/library/astrobaryon_models_series_2d.byn`](crates/driver/library/astrobaryon_models_series_2d.byn) | `Chebyshev2D` and `Legendre2D` of `astropy/modeling/polynomial.py` |
| [`crates/driver/library/astrobaryon_models_series_terms.byn`](crates/driver/library/astrobaryon_models_series_terms.byn) | The `horner` and `clenshaw` sums of `Polynomial1D`, `Chebyshev1D` and `Legendre1D`, and `imhorner` and the series terms of `OrthoPolynomialBase`, in `astropy/modeling/polynomial.py` |
| [`crates/driver/library/astrobaryon_models_windows.byn`](crates/driver/library/astrobaryon_models_windows.byn) | `poly_map_domain` and the domain and window handling of `astropy/modeling/polynomial.py` and `utils.py` |
| [`crates/driver/library/astrobaryon.modeling.utils.byn`](crates/driver/library/astrobaryon.modeling.utils.byn) | `ellipse_extent` and `poly_map_domain` of `astropy/modeling/utils.py` |
| [`crates/driver/library/astrobaryon_models_spline.byn`](crates/driver/library/astrobaryon_models_spline.byn) | `Spline1D` and its four fitters, of `astropy/modeling/spline.py` |
| [`crates/driver/library/astrobaryon_fitting_linear.byn`](crates/driver/library/astrobaryon_fitting_linear.byn) | The steps of `LinearLSQFitter` in `astropy/modeling/fitting.py` |
| [`crates/driver/library/astrobaryon.modeling.fitting.byn`](crates/driver/library/astrobaryon.modeling.fitting.byn) | `LevMarLSQFitter`, `TRFLSQFitter` and `LinearLSQFitter` of `astropy/modeling/fitting.py` |
| [`crates/driver/tests/fixtures/astrobaryon_modeling/`](crates/driver/tests/fixtures/astrobaryon_modeling/) | The script that records AstroPy's models, and the program that checks them, with its values |
| [`crates/driver/tests/fixtures/astrobaryon_fitting/`](crates/driver/tests/fixtures/astrobaryon_fitting/) | The script that records AstroPy's fits, and the program that checks them, with its results |
| [`crates/driver/library/astrobaryon_stats_blocks.byn`](crates/driver/library/astrobaryon_stats_blocks.byn) | `bayesian_blocks` and its `Events`, `RegularEvents` and `PointMeasures` fitness functions, of `astropy/stats/bayesian_blocks.py` |
| [`crates/driver/library/astrobaryon_stats_histogram.byn`](crates/driver/library/astrobaryon_stats_histogram.byn) | `histogram`, `calculate_bin_edges` and the Knuth, Scott and Freedman bin widths of `astropy/stats/histogram.py` |
| [`crates/driver/library/astrobaryon_bls_search.byn`](crates/driver/library/astrobaryon_bls_search.byn) | `run_bls` of `astropy/timeseries/periodograms/bls/bls.c` and `bls_slow` of `bls/methods.py` |
| [`crates/driver/library/astrobaryon_bls_boxes.byn`](crates/driver/library/astrobaryon_bls_boxes.byn) | The objective of a box, and the search over the boxes of one duration, of `bls/bls.c` |
| [`crates/driver/library/astrobaryon_bls_class.byn`](crates/driver/library/astrobaryon_bls_class.byn) | `BoxLeastSquares` and `BoxLeastSquaresResults` of `bls/core.py` |
| [`crates/driver/library/astrobaryon_bls_stats.byn`](crates/driver/library/astrobaryon_bls_stats.byn) | `compute_stats` and `model` of `bls/core.py` |
| [`crates/driver/library/astrobaryon_ls_class.byn`](crates/driver/library/astrobaryon_ls_class.byn) | `LombScargle` of `astropy/timeseries/periodograms/lombscargle/core.py` |
| [`crates/driver/library/astrobaryon_ls_direct.byn`](crates/driver/library/astrobaryon_ls_direct.byn) | The `slow`, `cython` and `scipy` methods of `lombscargle/implementations/`; the `scipy` method's sums follow SciPy, listed under [SciPy's signal](#scipys-signal) |
| [`crates/driver/library/astrobaryon_ls_fit.byn`](crates/driver/library/astrobaryon_ls_fit.byn) | `design_matrix` of `lombscargle/implementations/mle.py` and the `chi2` method |
| [`crates/driver/library/astrobaryon_ls_fast.byn`](crates/driver/library/astrobaryon_ls_fast.byn) | The `fast` and `fastchi2` methods of `lombscargle/implementations/` |
| [`crates/driver/library/astrobaryon_ls_trig.byn`](crates/driver/library/astrobaryon_ls_trig.byn) | `trig_sum`, `extirpolate` and the low-rank NUFFT of `lombscargle/implementations/utils.py` |
| [`crates/driver/library/astrobaryon_ls_methods.byn`](crates/driver/library/astrobaryon_ls_methods.byn) | The method choice of `lombscargle/implementations/main.py`, `autofrequency`, and the bootstrap of `lombscargle/_statistics.py` |
| [`crates/driver/library/astrobaryon_ls_stats.byn`](crates/driver/library/astrobaryon_ls_stats.byn) | The single-frequency, naive, Davies and Baluev statistics of `lombscargle/_statistics.py` |
| [`crates/driver/library/astrobaryon_ls_multiband.byn`](crates/driver/library/astrobaryon_ls_multiband.byn) | `LombScargleMultiband` of `lombscargle_multiband/core.py`, and `mbfast_impl.py` |
| [`crates/driver/library/astrobaryon_ls_multiband_fit.byn`](crates/driver/library/astrobaryon_ls_multiband_fit.byn) | `mbflex_impl.py` and `mle.py` of `lombscargle_multiband/implementations/` |
| [`crates/driver/tests/fixtures/lombscargle_multiband/`](crates/driver/tests/fixtures/lombscargle_multiband/) | The script that records AstroPy's multiband periodograms, and the programs that check them, with their values |
| [`crates/driver/tests/fixtures/astrobaryon_tied/`](crates/driver/tests/fixtures/astrobaryon_tied/) | The script that records AstroPy's fits with tied parameters, and the program that checks them, with its results |
| [`crates/driver/tests/fixtures/astrobaryon_functional/`](crates/driver/tests/fixtures/astrobaryon_functional/) | The script that records AstroPy's functional models, and the program that checks them, with its values |
| [`crates/driver/tests/fixtures/astrobaryon_linear/`](crates/driver/tests/fixtures/astrobaryon_linear/) | The script that records AstroPy's linear fits, and the program that checks them, with its results |
| [`crates/driver/tests/fixtures/astrobaryon_stats/`](crates/driver/tests/fixtures/astrobaryon_stats/) | The script that records AstroPy's statistics, kernels and convolutions, and the programs that check them, with its values |
| [`crates/driver/tests/fixtures/astrobaryon_convolution/`](crates/driver/tests/fixtures/astrobaryon_convolution/) | The scripts that record AstroPy's other kernels, model kernels, kernel arithmetic, `convolve_fft` and `interpolate_replace_nans`, and the programs that check them, with their results |
| [`crates/driver/tests/fixtures/bls/`](crates/driver/tests/fixtures/bls/) | The script that records AstroPy's box least-squares periodograms and transit statistics, and the programs that check them, with its values |
| [`crates/driver/tests/fixtures/blocks/`](crates/driver/tests/fixtures/blocks/) | The script that records AstroPy's Bayesian blocks, histograms and bin widths, and the programs that check them, with its values |
| [`crates/driver/tests/fixtures/lombscargle/`](crates/driver/tests/fixtures/lombscargle/) | The script that records AstroPy's periodograms, models and false-alarm statistics, and the programs that check `astrobaryon.timeseries` against them, with its values |
| [`crates/driver/tests/fixtures/nddata/`](crates/driver/tests/fixtures/nddata/) | The scripts that record AstroPy's cutouts, containers and `CCDData` arithmetic, and the programs that check `astrobaryon.nddata` against them, with its values |
| [`crates/driver/tests/fixtures/statistics/`](crates/driver/tests/fixtures/statistics/) | The script that records AstroPy's circular statistics, Kuiper tests, resampling and confidence intervals, and the programs that check them, with its values |
| [`crates/driver/library/astrobaryon.modeling.models.byn`](crates/driver/library/astrobaryon.modeling.models.byn) | The names, parameters and formulas of `astropy.modeling.models` |
| [`crates/driver/library/astrobaryon.stats.byn`](crates/driver/library/astrobaryon.stats.byn) | The public names of `astropy.stats` |
| [`crates/driver/library/astrobaryon.table.byn`](crates/driver/library/astrobaryon.table.byn) | Reading and writing tables in files, after `astropy.table` |
| [`crates/driver/library/astrobaryon.timeseries.byn`](crates/driver/library/astrobaryon.timeseries.byn) | The periodograms and time series operations of `astropy.timeseries` |
| [`crates/driver/library/astrobaryon_time_many.byn`](crates/driver/library/astrobaryon_time_many.byn) | The steps of `Time` for many times |
| [`crates/driver/library/astrobaryon_time_moments.byn`](crates/driver/library/astrobaryon_time_moments.byn) | `TimeDatetime`, a `Time` as a `datetime` and back |
| [`crates/driver/library/astrobaryon_time_order.byn`](crates/driver/library/astrobaryon_time_order.byn) | `Time`'s `argmin`, `argmax`, `argsort` and `mean` |
| [`crates/driver/library/astrobaryon_time_shown.byn`](crates/driver/library/astrobaryon_time_shown.byn) | The text of `Time` and `TimeDelta` |
| [`crates/driver/library/astrobaryon_time_sidereal.byn`](crates/driver/library/astrobaryon_time_sidereal.byn) | `Time.sidereal_time` and `Time.earth_rotation_angle` |
| [`crates/driver/library/astrobaryon_time_strings.byn`](crates/driver/library/astrobaryon_time_strings.byn) | `Time.strftime` and `Time.strptime` |
| [`crates/driver/library/astrobaryon_wcs_shown.byn`](crates/driver/library/astrobaryon_wcs_shown.byn) | The text of `WCS.__repr__` |
| [`crates/driver/library/astrobaryon_wcs_tables.byn`](crates/driver/library/astrobaryon_wcs_tables.byn) | The lookup-table distortions of `astropy/wcs/src/distortion.c` and `astropy/wcs/wcs.py` |
| [`crates/driver/tests/fixtures/astrobaryon_constants/record.py`](crates/driver/tests/fixtures/astrobaryon_constants/record.py) | The script that records AstroPy's constants |
| [`crates/driver/tests/fixtures/astrobaryon_equivalencies/record.py`](crates/driver/tests/fixtures/astrobaryon_equivalencies/record.py) | The script that records AstroPy's equivalencies |
| [`crates/driver/tests/fixtures/astrobaryon_units/record.py`](crates/driver/tests/fixtures/astrobaryon_units/record.py) | The script that records AstroPy's units |

## Authors named in AstroPy's files

AstroPy carries code that began in other projects, and keeps their notices. Where Baryon follows that
code, they apply here too. The tables of the AstroPy sections say which of Baryon's files those are.

`astropy/io/fits` began as PyFITS, of the Space Telescope Science Institute. Its license, which
AstroPy 8.0.3 carries as `licenses/PYFITS.rst`, applies to the files listed under
[AstroPy's FITS headers](#astropys-fits-headers) and
[AstroPy's compressed images](#astropys-compressed-images):

```text
Copyright (C) 2014 Association of Universities for Research in Astronomy (AURA)

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

    1. Redistributions of source code must retain the above copyright
       notice, this list of conditions and the following disclaimer.

    2. Redistributions in binary form must reproduce the above
       copyright notice, this list of conditions and the following
       disclaimer in the documentation and/or other materials provided
       with the distribution.

    3. The name of AURA and its representatives may not be used to
       endorse or promote products derived from this software without
       specific prior written permission.

THIS SOFTWARE IS PROVIDED BY AURA ``AS IS'' AND ANY EXPRESS OR IMPLIED
WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF
MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL AURA BE LIABLE FOR ANY DIRECT, INDIRECT,
INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING,
BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS
OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND
ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR
TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE
USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH
DAMAGE.
```

`astropy/stats/bayesian_blocks.py`, `astropy/stats/histogram.py` and `astropy/visualization/hist.py`
were ported from [astroML](https://github.com/astroML/astroML):

```text
Copyright (c) 2012-2013, Jacob Vanderplas
All rights reserved.

Redistribution and use in source and binary forms, with or without modification, are permitted
provided that the following conditions are met:

Redistributions of source code must retain the above copyright notice, this list of conditions
and the following disclaimer.
Redistributions in binary form must reproduce the above copyright notice, this list of
conditions and the following disclaimer in the documentation and/or other materials provided
with the distribution.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND ANY EXPRESS OR
IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND
FITNESS FOR A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR
CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR
CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR
OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE
POSSIBILITY OF SUCH DAMAGE.
```

`astropy/timeseries/periodograms/lombscargle_multiband/` comes from gatspy, whose license AstroPy
carries as `licenses/GATSPY_LICENSE.rst`:

```text
Copyright (c) 2014, Jake Vanderplas
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

* Redistributions of source code must retain the above copyright notice, this
  list of conditions and the following disclaimer.

* Redistributions in binary form must reproduce the above copyright notice,
  this list of conditions and the following disclaimer in the documentation
  and/or other materials provided with the distribution.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE
FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY,
OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

The low-rank transform in `astropy/timeseries/periodograms/lombscargle/implementations/utils.py` is
based on [FastTransforms.jl](https://github.com/JuliaApproximation/FastTransforms.jl), under the MIT
license:

```text
Copyright (c) 2016-2019: Richard Mikael Slevinsky and other contributors:

https://github.com/JuliaApproximation/FastTransforms.jl/graphs/contributors

Permission is hereby granted, free of charge, to any person obtaining
a copy of this software and associated documentation files (the
"Software"), to deal in the Software without restriction, including
without limitation the rights to use, copy, modify, merge, publish,
distribute, sublicense, and/or sell copies of the Software, and to
permit persons to whom the Software is furnished to do so, subject to
the following conditions:

The above copyright notice and this permission notice shall be
included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.
IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT,
TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE
SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
```

`astropy/units` is adapted from the units module of pynbody by Andrew Pontzen, who gave the AstroPy
project permission to use it under a BSD license. `sip.c`, `sip_wrap.c` and `distortion.c` of
`astropy/wcs/src/` are by Michael Droettboom of the Space Telescope Science Institute.

## Apache parquet-testing

Ten Parquet files of the Apache Parquet project's
[`parquet-testing`](https://github.com/apache/parquet-testing) collection, copied unchanged
from its `data/` directory at commit `0e00127a431f83388d38eebb22cf644d06e86a15`. The tests of
`DataFrame.read_parquet` read them, as files other writers made (roadmap 3.14.6.3). They are
test data only: nothing of them is built into the compiler or into a program it compiles.

| File | Holds |
| --- | --- |
| [`crates/driver/tests/fixtures/parquet/apache/`](crates/driver/tests/fixtures/parquet/README.md#apache-files-of-other-writers) | `alltypes_plain.parquet`, `alltypes_plain.snappy.parquet`, `alltypes_dictionary.parquet`, `datapage_v2.snappy.parquet`, `delta_binary_packed.parquet`, `delta_byte_array.parquet`, `delta_encoding_optional_column.parquet`, `delta_length_byte_array.parquet`, `lz4_raw_compressed.parquet` and `rle_boolean_encoding.parquet`, and beside each a `.csv` of the values read from it |
| [`crates/driver/tests/build/frame_parquet_apache.rs`](crates/driver/tests/build/frame_parquet_apache.rs) | The tests that read them, with the values they hold |

The collection is licensed under the Apache License, Version 2.0, and carries no `NOTICE`
file. The license's text is this repository's own [`LICENSE`](LICENSE) file, word for word.
These are the only files here under that license alone: Baryon's own files are under it or
the MIT License, at the user's option.

## OpenNGC

The NGC, IC and Messier objects of [OpenNGC](https://github.com/mattiaverga/OpenNGC), by Mattia
Verga and its contributors, release `v20260501`, adapted into one table of names and positions
for `Catalogs.add_openngc` (roadmap 4.2.4.4). OpenNGC and this adaptation are licensed under
the Creative Commons Attribution-ShareAlike 4.0 International licence (CC-BY-SA-4.0), which
is not compatible with Apache-2.0 and MIT; under the exception in
[rule 6](CONTRIBUTING.md#rule-6-few-dependencies)
([decision 0085](docs/decisions/0085-data-folder-outside-the-release.md)), it lives only in
`data/openngc/`, is never compiled into Baryon and is not in the release archive. The licence
text and the list of authors are in that folder, and its README says what was changed.

| File | Holds |
| --- | --- |
| [`data/openngc/openngc.tsv`](data/openngc/openngc.tsv) | The extract, written from OpenNGC's `NGC.csv` and `addendum.csv` by [`data/openngc/generate.py`](data/openngc/generate.py) |
| [`data/openngc/LICENSE`](data/openngc/LICENSE) | The CC-BY-SA-4.0 licence text, as OpenNGC carries it |
| [`data/openngc/AUTHORS`](data/openngc/AUTHORS) | OpenNGC's authors, as OpenNGC lists them |

Its credit line, as OpenNGC's README gives it:

```text
Credits: Mattia Verga
	https://github.com/mattiaverga/OpenNGC
```

## matplotlib

`byplot` places ticks, writes their labels, fits a figure's labels, draws annotations and colors
images as matplotlib 3.11.2 does (decision [0046](docs/decisions/0046-plotting.md)). The files below
follow its steps, or carry its colors. The rest of `byplot` draws in its own way and shares only
matplotlib's names, defaults and messages.

What changed: the steps are written anew in Baryon, with fixed types, for the cases `byplot` has, so
options it lacks are left out. Ticks are placed on linear and logarithmic axes only. The place of
a legend is scored against points and boxes that `byplot` finds itself. An arrow is cut off at the
upright rectangle of its text, and a rounded corner is drawn with eight sides. The colormaps are
tables of 256 colors as bytes.

| File | Holds |
| --- | --- |
| [`crates/driver/library/ticker.byn`](crates/driver/library/ticker.byn) | `MaxNLocator`, `ScalarFormatter`, `LogLocator` and `LogFormatterSciNotation`, from `ticker.py` |
| [`crates/driver/library/tight_layout.byn`](crates/driver/library/tight_layout.byn) | `tight_edges` and its warnings, from `_auto_adjust_subplotpars` of `_tight_layout.py` |
| [`crates/driver/library/artist.byn`](crates/driver/library/artist.byn) | `plot_format`, from `_process_plot_format` of `axes/_base.py` |
| [`crates/driver/library/transforms.byn`](crates/driver/library/transforms.byn) | `nonsingular`, from `transforms.py`, and the margins and sticky edges of `autoscale`, from `autoscale_view` of `axes/_base.py` |
| [`crates/driver/library/legend.byn`](crates/driver/library/legend.byn) | How the place `"best"` is scored, from `_find_best_position` of `legend.py` |
| [`crates/driver/library/contour.byn`](crates/driver/library/contour.byn) | `contour_levels`, from `_autolev` of `contour.py` |
| [`crates/driver/library/backend_agg.byn`](crates/driver/library/backend_agg.byn) | `_snap`, the rule of the C++ class `PathSnapper` |
| [`crates/driver/library/annotation.byn`](crates/driver/library/annotation.byn) | Where an annotation and the ends of its arrow go, from `text.py`, and the box styles `square` and `round`, from `patches.py` |
| [`crates/driver/library/arrows.byn`](crates/driver/library/arrows.byn) | The connection style `arc3` and the arrow styles, from `patches.py` and `bezier.py` |
| [`crates/driver/library/tick_marks.byn`](crates/driver/library/tick_marks.byn) | `between`, the steps of `AutoMinorLocator` of `ticker.py` |
| [`crates/driver/library/text_box.byn`](crates/driver/library/text_box.byn) | Where the lines of a text go, from `Text._get_layout` of `text.py` |
| [`crates/driver/library/cm.byn`](crates/driver/library/cm.byn) | The colors of nine colormaps, recorded from matplotlib |
| [`crates/driver/library/axes_base.byn`](crates/driver/library/axes_base.byn) | What every axes holds, its ranges, scales and ticks, after `axes/_base.py` |
| [`crates/driver/library/axes_fields.byn`](crates/driver/library/axes_fields.byn) | Images, contours, meshes and arrows, after `axes/_axes.py` |
| [`crates/driver/library/streamplot.byn`](crates/driver/library/streamplot.byn) | How a flow's lines are followed, spaced and given arrows, from `streamplot.py` |
| [`crates/driver/library/axes_marks.byn`](crates/driver/library/axes_marks.byn) | Steps, bands, segments and text, after `axes/_axes.py` |

matplotlib's license, and the one its older parts are under:

```text
License agreement for matplotlib versions 1.3.0 and later
=========================================================

1. This LICENSE AGREEMENT is between the Matplotlib Development Team
("MDT"), and the Individual or Organization ("Licensee") accessing and
otherwise using matplotlib software in source or binary form and its
associated documentation.

2. Subject to the terms and conditions of this License Agreement, MDT
hereby grants Licensee a nonexclusive, royalty-free, world-wide license
to reproduce, analyze, test, perform and/or display publicly, prepare
derivative works, distribute, and otherwise use matplotlib
alone or in any derivative version, provided, however, that MDT's
License Agreement and MDT's notice of copyright, i.e., "Copyright (c)
2012- Matplotlib Development Team; All Rights Reserved" are retained in
matplotlib  alone or in any derivative version prepared by
Licensee.

3. In the event Licensee prepares a derivative work that is based on or
incorporates matplotlib or any part thereof, and wants to
make the derivative work available to others as provided herein, then
Licensee hereby agrees to include in any such work a brief summary of
the changes made to matplotlib .

4. MDT is making matplotlib available to Licensee on an "AS
IS" basis.  MDT MAKES NO REPRESENTATIONS OR WARRANTIES, EXPRESS OR
IMPLIED.  BY WAY OF EXAMPLE, BUT NOT LIMITATION, MDT MAKES NO AND
DISCLAIMS ANY REPRESENTATION OR WARRANTY OF MERCHANTABILITY OR FITNESS
FOR ANY PARTICULAR PURPOSE OR THAT THE USE OF MATPLOTLIB
WILL NOT INFRINGE ANY THIRD PARTY RIGHTS.

5. MDT SHALL NOT BE LIABLE TO LICENSEE OR ANY OTHER USERS OF MATPLOTLIB
 FOR ANY INCIDENTAL, SPECIAL, OR CONSEQUENTIAL DAMAGES OR
LOSS AS A RESULT OF MODIFYING, DISTRIBUTING, OR OTHERWISE USING
MATPLOTLIB , OR ANY DERIVATIVE THEREOF, EVEN IF ADVISED OF
THE POSSIBILITY THEREOF.

6. This License Agreement will automatically terminate upon a material
breach of its terms and conditions.

7. Nothing in this License Agreement shall be deemed to create any
relationship of agency, partnership, or joint venture between MDT and
Licensee.  This License Agreement does not grant permission to use MDT
trademarks or trade name in a trademark sense to endorse or promote
products or services of Licensee, or any third party.

8. By copying, installing or otherwise using matplotlib ,
Licensee agrees to be bound by the terms and conditions of this License
Agreement.

License agreement for matplotlib versions prior to 1.3.0
========================================================

1. This LICENSE AGREEMENT is between John D. Hunter ("JDH"), and the
Individual or Organization ("Licensee") accessing and otherwise using
matplotlib software in source or binary form and its associated
documentation.

2. Subject to the terms and conditions of this License Agreement, JDH
hereby grants Licensee a nonexclusive, royalty-free, world-wide license
to reproduce, analyze, test, perform and/or display publicly, prepare
derivative works, distribute, and otherwise use matplotlib
alone or in any derivative version, provided, however, that JDH's
License Agreement and JDH's notice of copyright, i.e., "Copyright (c)
2002-2011 John D. Hunter; All Rights Reserved" are retained in
matplotlib  alone or in any derivative version prepared by
Licensee.

3. In the event Licensee prepares a derivative work that is based on or
incorporates matplotlib  or any part thereof, and wants to
make the derivative work available to others as provided herein, then
Licensee hereby agrees to include in any such work a brief summary of
the changes made to matplotlib.

4. JDH is making matplotlib  available to Licensee on an "AS
IS" basis.  JDH MAKES NO REPRESENTATIONS OR WARRANTIES, EXPRESS OR
IMPLIED.  BY WAY OF EXAMPLE, BUT NOT LIMITATION, JDH MAKES NO AND
DISCLAIMS ANY REPRESENTATION OR WARRANTY OF MERCHANTABILITY OR FITNESS
FOR ANY PARTICULAR PURPOSE OR THAT THE USE OF MATPLOTLIB
WILL NOT INFRINGE ANY THIRD PARTY RIGHTS.

5. JDH SHALL NOT BE LIABLE TO LICENSEE OR ANY OTHER USERS OF MATPLOTLIB
 FOR ANY INCIDENTAL, SPECIAL, OR CONSEQUENTIAL DAMAGES OR
LOSS AS A RESULT OF MODIFYING, DISTRIBUTING, OR OTHERWISE USING
MATPLOTLIB , OR ANY DERIVATIVE THEREOF, EVEN IF ADVISED OF
THE POSSIBILITY THEREOF.

6. This License Agreement will automatically terminate upon a material
breach of its terms and conditions.

7. Nothing in this License Agreement shall be deemed to create any
relationship of agency, partnership, or joint venture between JDH and
Licensee.  This License Agreement does not grant permission to use JDH
trademarks or trade name in a trademark sense to endorse or promote
products or services of Licensee, or any third party.

8. By copying, installing or otherwise using matplotlib,
Licensee agrees to be bound by the terms and conditions of this License
Agreement.
```

The colors of `RdBu`, `Greys`, `Blues`, `Reds`, `Greens`, `YlOrRd` and `Spectral` are ColorBrewer's, by Cynthia Brewer, which matplotlib carries
under this notice; the Apache License 2.0 it names is in [`LICENSE`](LICENSE). Those of `coolwarm` are
Kenneth Moreland's, from "Diverging Color Maps for Scientific Visualization".

```text
Apache-Style Software License for ColorBrewer software and ColorBrewer Color Schemes

Copyright (c) 2002 Cynthia Brewer, Mark Harrower, and The Pennsylvania State University.

Licensed under the Apache License, Version 2.0 (the "License"); you may not use this file except in compliance with the License.
You may obtain a copy of the License at

http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software distributed
under the License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
CONDITIONS OF ANY KIND, either express or implied. See the License for the
specific language governing permissions and limitations under the License.
```

## DejaVu Sans

The outlines, advances, kerning and character codes of DejaVu Sans, the font matplotlib draws
text in, for 218 characters: printable ASCII, the Greek letters, raised and lowered digits, the
signs of formulas, dashes, arrows and sixteen accented letters.
`byplot` draws text in PNG files and embeds the font in PDF files from them (decision
[0046](docs/decisions/0046-plotting.md)). `images.fonts` draws text on pictures with them when a
program names no font. The `gui` module draws its controls in the same font and adds the outlines
of 214 more: the letters and signs of Europe's Latin alphabets and quotation marks.

| File | Holds |
| --- | --- |
| [`crates/driver/library/dejavu_sans.byn`](crates/driver/library/dejavu_sans.byn) | The outlines and the notice below, written from matplotlib's copy of `DejaVuSans.ttf` by the script in the [plotting fixtures' README](crates/driver/tests/fixtures/plotting/README.md#dejavu-sans) |
| [`crates/driver/library/dejavu_sans_latin.byn`](crates/driver/library/dejavu_sans_latin.byn) | The outlines of the 214 more and the same notice, written by the [second script there](crates/driver/tests/fixtures/plotting/README.md#dejavu-sans) |
| [`crates/driver/library/dejavu_sans_math.byn`](crates/driver/library/dejavu_sans_math.byn) | The outlines of 137 characters of formulas and the same notice, which all three fonts state: slanted letters from `DejaVuSans-Oblique.ttf`, signs and accents from `DejaVuSans.ttf`, and `∑`, `∏`, `∫` and `∮` from `DejaVuSansDisplay.ttf`, written by the [third script there](crates/driver/tests/fixtures/plotting/README.md#dejavu-sans) |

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

## IERS Earth orientation data

UT1-UTC and polar motion from the IERS Rapid Service file `finals2000A.all`, which the U.S. Naval
Observatory publishes at <https://maia.usno.navy.mil/ser7/finals2000A.all> for the International
Earth Rotation and Reference Systems Service. The `astrobaryon.utils.iers` module reads the table
the release carries (roadmap 4.2.2.1). The copy in this repository came through `astropy-iers-data`
0.2026.12.21.0.35.56, which carries USNO's file; the release checklist replaces it before each tag
with one downloaded from USNO.

| File | Holds |
| --- | --- |
| [`crates/driver/library/iers_finals.byn`](crates/driver/library/iers_finals.byn) | Each day's UT1-UTC and polar motion, the values of the file's Bulletin A and B columns, written by [`make_finals.py`](crates/driver/tests/fixtures/iers/make_finals.py) |
| [`crates/driver/tests/fixtures/iers/finals2000A-slice.all`](crates/driver/tests/fixtures/iers/README.md) | 44 lines of the file, unchanged |

USNO marks its Earth orientation products as follows; no other terms were found:

```text
Distribution Statement A: Approved for public release; distribution unlimited.
```

## The Unicode Character Database

Which characters Python's `str.isprintable` calls not printable, as ranges of code points
derived from the Unicode Character Database, version 15.1.0, through Python 3.13's
`unicodedata`. The runtime escapes them when it writes a text as `repr` does (roadmap
1.9.176), so `print(["a
b"])` prints what Python prints. The script that wrote the table
is in the file's documentation.

Which characters are letters and digits, and which lower case each letter has, through Python 3.13's
`str.isalnum`, `str.isdecimal` and `re`, for the patterns of `re` (roadmap 3.26). The script that
wrote the tables is `crates/driver/tests/fixtures/regular_expressions/letters.py`.

| File | Holds |
| --- | --- |
| [`crates/runtime/src/print/printable.rs`](crates/runtime/src/print/printable.rs) | `NOT_PRINTABLE`, 713 ranges of code points |
| [`crates/driver/library/re_letters.byn`](crates/driver/library/re_letters.byn) | 749 ranges of letters and digits, 64 of decimal digits, and 182 runs and 24 families of lower case |

How characters behave where a line of text may break, from version 18.0.0, as the Unicode
Consortium's ICU carries it (roadmap 4.8.15.7). `font_breaks.py` in the second folder writes both.

| File | Holds |
| --- | --- |
| [`crates/driver/library/images_fonts_breakclasses.byn`](crates/driver/library/images_fonts_breakclasses.byn) | 1,117 ranges of code points with their class |
| [`crates/driver/tests/fixtures/images/font_breaks.txt`](crates/driver/tests/fixtures/images/font_breaks.txt) | 200 examples of `LineBreakTest.txt` |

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

## AstroPy's cosmology

The cosmology core of AstroBaryon (roadmap 4.2.8.1) follows `astropy.cosmology` 8.0.3 formula
for formula: the FLRW models of `astropy/cosmology/_src/flrw/`, their compiled integrands in
`scalar_inv_efuncs.pyx`, the closed forms of `lambdacdm.py`, and the constants they hold. Its
eight built-in parameter sets are the published values of the WMAP and Planck papers each cites,
as AstroPy records them in `astropy/cosmology/data/*.ecsv`. AstroPy is under the BSD 3-clause
license quoted in
[AstroPy's time, units, statistics and convolution](#astropys-time-units-statistics-and-convolution).

| File | Holds |
| --- | --- |
| [`crates/driver/library/cosmology_flrw.byn`](crates/driver/library/cosmology_flrw.byn) | The model's parameters and checks, the photon and neutrino densities, `efunc` and `inv_efunc` |
| [`crates/driver/library/cosmology_densities.byn`](crates/driver/library/cosmology_densities.byn) | The densities, Hubble parameter and temperatures at a redshift |
| [`crates/driver/library/cosmology_integrals.byn`](crates/driver/library/cosmology_integrals.byn) | The compiled integrands, and the distances, times and volumes |
| [`crates/driver/library/cosmology_closed.byn`](crates/driver/library/cosmology_closed.byn) | The closed forms for `LambdaCDM` without radiation |
| [`crates/driver/library/cosmology_compare.byn`](crates/driver/library/cosmology_compare.byn) | `cosmology_equal`, of the comparisons of `astropy/cosmology/_src/core.py` |
| [`crates/driver/library/cosmology_realizations.byn`](crates/driver/library/cosmology_realizations.byn) | The parameter sets `WMAP1` to `Planck18` |
| [`crates/driver/library/cosmology_default.byn`](crates/driver/library/cosmology_default.byn) | `default_cosmology` of `astropy/cosmology/_src/default.py` |
| [`crates/driver/library/cosmology_arrays.byn`](crates/driver/library/cosmology_arrays.byn) | The array forms of the distances, under `prange` |
| [`crates/driver/library/astrobaryon.cosmology.units.byn`](crates/driver/library/astrobaryon.cosmology.units.byn) | The units and equivalencies of `astropy/cosmology/_src/units.py` and `units_equivalencies.py` |
| [`crates/driver/library/astrobaryon.cosmology.byn`](crates/driver/library/astrobaryon.cosmology.byn) | The public names, parameters and units of `astropy.cosmology` |
| [`crates/driver/library/cosmology_text.byn`](crates/driver/library/cosmology_text.byn), [`cosmology_files.byn`](crates/driver/library/cosmology_files.byn) | The columns, descriptions and notes of the file `Cosmology.write` writes, and how `Cosmology.read` takes them, of `astropy/cosmology/_src/io/builtin/` |
| [`crates/driver/library/cosmology_shown.byn`](crates/driver/library/cosmology_shown.byn) | The text of a model |

## AstroPy's coordinates

The engine of AstroBaryon's sky coordinates (roadmap 4.2.4.2) follows `astropy.coordinates`
8.0.2 step for step: its frame transforms, its own versions of ERFA's `atciqz` and `aticq`,
separations and position angles, space motion, and `get_body` with the built-in ephemeris.
AstroPy is under the BSD 3-clause license quoted in
[AstroPy's time, units, statistics and convolution](#astropys-time-units-statistics-and-convolution).

| File | Holds |
| --- | --- |
| [`crates/driver/library/astrobaryon_frames.byn`](crates/driver/library/astrobaryon_frames.byn) | `rotation_matrix`, `Angle.wrap_at`, the ICRS, FK5, Galactic and mean ecliptic transforms, `angular_separation`, `position_angle` and `SkyCoord.apply_space_motion` |
| [`crates/driver/library/astrobaryon_frames_dated.byn`](crates/driver/library/astrobaryon_frames_dated.byn) | `EarthLocation`'s geodetic conversions, `ErfaAstrom.apcs` and `apco`, `atciqz`, and the GCRS, CIRS, ITRS, true ecliptic and `AltAz` transforms |
| [`crates/driver/library/astrobaryon_frames_bodies.byn`](crates/driver/library/astrobaryon_frames_bodies.byn) | `get_body` with the built-in ephemeris, `EarthLocation.get_gcrs_posvel`, `atciqz` and `aticq` with a distance, and GCRS to `AltAz` through ICRS |
| [`crates/driver/library/astrobaryon_frames_many.byn`](crates/driver/library/astrobaryon_frames_many.byn) | The array forms of the above, in the order of operations `SkyCoord` uses for a catalog |
| [`crates/driver/library/coordinates_frames_more.byn`](crates/driver/library/coordinates_frames_more.byn) | The FK4 and FK4NoETerms transforms with `fk4_e_terms` and the FK4 precession, the Galactic to Supergalactic rotation, and the true ecliptic's rotation |
| [`crates/driver/library/coordinates_frame_paths.byn`](crates/driver/library/coordinates_frame_paths.byn) | The transform graph's paths between the fixed frames and the attributes `CompositeTransform` gives the frames between |
| [`crates/driver/library/coordinates_dated_more.byn`](crates/driver/library/coordinates_dated_more.byn) | HCRS, the heliocentric and geocentric ecliptics, `PrecessedGeocentric` and Galactocentric: `icrs_to_hcrs`, `icrs_to_helioecliptic`, `gcrs_to_hcrs`, `gcrs_to_geoecliptic`, `gcrs_precession_mat`, `icrs_to_galactocentric` and the merged affine loopback, with their inverses |
| [`crates/driver/library/coordinates_galactocentric.byn`](crates/driver/library/coordinates_galactocentric.byn) | Galactocentric's default attributes (the `"v4.0"` parameter set and `_ROLL0`) and `get_matrix_vectors` |
| [`crates/driver/library/coordinates_sphere.byn`](crates/driver/library/coordinates_sphere.byn) | `angular_separation`, `position_angle` and `offset_by` of `astropy/coordinates/angles/utils.py` |
| [`crates/driver/library/coordinates_points.byn`](crates/driver/library/coordinates_points.byn) | `cartesian_to_spherical` and `spherical_to_cartesian` of `astropy/coordinates/funcs.py`, `rotation_matrix` and `is_rotation_or_reflection` of `matrix_utilities.py`, and the grids of points of `angles/utils.py` |
| [`crates/driver/library/coordinates_constellations.byn`](crates/driver/library/coordinates_constellations.byn) | `get_constellation` of `astropy/coordinates/funcs.py`, and the data it reads: `constellation_data_roman87.dat`, N. G. Roman's table of the constellations' boundaries (Publications of the Astronomical Society of the Pacific 99, 695, 1987; CDS catalogue VI/42), and `constellation_names.dat` |
| [`crates/driver/library/coordinates_space_match.byn`](crates/driver/library/coordinates_space_match.byn) | `match_coordinates_3d` and `search_around_3d` of `astropy/coordinates/matching.py` |
| [`crates/driver/library/coordinates_offset.byn`](crates/driver/library/coordinates_offset.byn), [`crates/driver/library/coordinates_sky_offset.byn`](crates/driver/library/coordinates_sky_offset.byn) | `SkyOffsetFrame` of `astropy/coordinates/builtin_frames/skyoffset.py`, and the offset methods of `SkyCoord` in `astropy/coordinates/sky_coordinate.py` |
| [`crates/driver/library/coordinates_angle_text.byn`](crates/driver/library/coordinates_angle_text.byn) | The angle text grammar of `astropy/coordinates/angles/formats.py`: `_AngleParser`'s tokens, rules and messages, and the range checks of hours, minutes and seconds |
| [`crates/driver/tests/fixtures/sky_engine/`](crates/driver/tests/fixtures/sky_engine/) | The programs that check the engine against AstroPy's values in `tests/fixtures/astropy/` |
| [`crates/driver/library/coordinates_angle_warnings.byn`](crates/driver/library/coordinates_angle_warnings.byn) | The warnings of `astropy/coordinates/angles/errors.py` |
| [`crates/driver/library/coordinates_apparent.byn`](crates/driver/library/coordinates_apparent.byn) | The steps into and out of `TETE` and `TEME` |
| [`crates/driver/library/coordinates_apparent_frames.byn`](crates/driver/library/coordinates_apparent_frames.byn) | The frames `TETE` and `TEME` |
| [`crates/driver/library/coordinates_bodies.byn`](crates/driver/library/coordinates_bodies.byn) | `get_body` and `get_sun` |
| [`crates/driver/library/coordinates_dated.byn`](crates/driver/library/coordinates_dated.byn) | `SkyCoord` in the frames that depend on a time |
| [`crates/driver/library/coordinates_dated_frames.byn`](crates/driver/library/coordinates_dated_frames.byn) | The frames `GCRS`, `CIRS`, `ITRS` and `AltAz` |
| [`crates/driver/library/coordinates_dated_interpolated.byn`](crates/driver/library/coordinates_dated_interpolated.byn) | `ErfaAstromInterpolator` |
| [`crates/driver/library/coordinates_dated_paths.byn`](crates/driver/library/coordinates_dated_paths.byn) | The paths between ICRS and the dated frames, and among those |
| [`crates/driver/library/coordinates_distance.byn`](crates/driver/library/coordinates_distance.byn) | `Distance` |
| [`crates/driver/library/coordinates_frames_shown.byn`](crates/driver/library/coordinates_frames_shown.byn) | The text of a frame |
| [`crates/driver/library/coordinates_hadec.byn`](crates/driver/library/coordinates_hadec.byn) | The frame `HADec` |
| [`crates/driver/library/coordinates_latitude.byn`](crates/driver/library/coordinates_latitude.byn) | `Latitude` |
| [`crates/driver/library/coordinates_observed.byn`](crates/driver/library/coordinates_observed.byn) | The last step into `AltAz` and `HADec`, and the first out |
| [`crates/driver/library/coordinates_radial_velocity.byn`](crates/driver/library/coordinates_radial_velocity.byn) | `SkyCoord.radial_velocity_correction` |
| [`crates/driver/library/coordinates_sexagesimal.byn`](crates/driver/library/coordinates_sexagesimal.byn) | `hms`, `dms` and `signed_dms` |
| [`crates/driver/library/coordinates_sky_dated.byn`](crates/driver/library/coordinates_sky_dated.byn) | `SkyCoord` made in a frame of a time |
| [`crates/driver/library/coordinates_sky_fixed.byn`](crates/driver/library/coordinates_sky_fixed.byn) | `SkyCoord` made with the frame itself |
| [`crates/driver/library/coordinates_sky_joined.byn`](crates/driver/library/coordinates_sky_joined.byn) | `concatenate` |
| [`crates/driver/library/coordinates_sky_numbers.byn`](crates/driver/library/coordinates_sky_numbers.byn) | `SkyCoord` made with `unit=` |
| [`crates/driver/library/coordinates_sky_observed.byn`](crates/driver/library/coordinates_sky_observed.byn) | `SkyCoord` in `AltAz` and `HADec` |
| [`crates/driver/library/coordinates_sky_offset_each.byn`](crates/driver/library/coordinates_sky_offset_each.byn) | `spherical_offsets_to` and `spherical_offsets_by` for many positions |
| [`crates/driver/library/coordinates_sky_shown.byn`](crates/driver/library/coordinates_sky_shown.byn) | The text of a `SkyCoord` |
| [`crates/driver/library/coordinates_sky_text.byn`](crates/driver/library/coordinates_sky_text.byn) | `SkyCoord.to_string` |
| [`crates/driver/library/coordinates_stokes.byn`](crates/driver/library/coordinates_stokes.byn) | `StokesCoord` and `StokesSymbol` |

## AstroPy's compressed images

The reader of tile-compressed FITS images (roadmap 4.2.5.3) follows AstroPy 8.0.3's
`astropy/io/fits/hdu/compressed/_tiled_compression.py` and `utils.py` where the tiled-image
convention leaves AstroPy a choice: the order of the tiles, how wide the numbers of a gzipped
tile are taken to be, which `ZBLANK` a tile uses and what a missing whole number reads as, and
the gzipped and plain fallbacks for floats that did not quantize. The codecs themselves are
written from the convention, section 10 of the FITS standard 4.0, not from AstroPy's or
CFITSIO's C code; the quantizer of floats is ported from CFITSIO, under
[CFITSIO's quantizer](#cfitsios-quantizer). AstroPy is under the BSD 3-clause license quoted in
[AstroPy's time, units, statistics and convolution](#astropys-time-units-statistics-and-convolution).

The writer follows AstroPy's `compressed.py`, `header.py`, `_tiled_compression.py` and
`_codecs.py` for the header's cards, their order and comments, the default tiles, the dither
seed from the clock or the first tile's bytes, the gzip fallback and the conversions of unsigned
and 64-bit numbers. The two choices of the Rice and PLIO coders that the convention leaves open,
a Rice block's split and the order of PLIO's instructions, were found from the bytes of
AstroPy's own tiles, again without CFITSIO's code. The transform, the rounding and the bytes of
`HCOMPRESS_1` (roadmap 4.2.5.4) were worked out from the published description, by R. White, in the
convention's appendix B, and from test files that AstroPy wrote and read, without consulting
existing source: of CFITSIO's files for it, only the notices and the first line of one function
were looked at. An AI model did this work and has very likely seen that source in its training,
so it is not claimed to be fully independent.

| File | Holds |
| --- | --- |
| [`crates/driver/library/fits_tiles.byn`](crates/driver/library/fits_tiles.byn) | The tiles decoded and put together into the image, the fallbacks and missing pixels |
| [`crates/driver/library/fits_tiles_header.byn`](crates/driver/library/fits_tiles_header.byn) | The `Z` keywords and the codec's settings, with AstroPy's defaults |
| [`crates/driver/library/fits_tiles_write.byn`](crates/driver/library/fits_tiles_write.byn) | The tiles cut, compressed and written with AstroPy's header |
| [`crates/driver/library/fits_compimage.byn`](crates/driver/library/fits_compimage.byn) | `CompImageHDU`, its defaults and its type conversions |

## CFITSIO's quantizer

The quantizer of floats in tile-compressed FITS images (roadmap 4.2.5.3) is ported from
CFITSIO's `quantize.c`, the functions `fits_quantize_float`, `fits_quantize_double`,
`FnNoise5_float` and `FnNoise5_double`, as AstroPy 8.0.3 bundles them, so a quantized image
matches AstroPy's file byte for byte (the chief designer, card 205). `quantize.c` says its
algorithms were written by Richard White at STScI and made available for use in CFITSIO.
CFITSIO is distributed under this notice, which applies to the ported code:

```text
Copyright (Unpublished--all rights reserved under the copyright laws of
the United States), U.S. Government as represented by the Administrator
of the National Aeronautics and Space Administration.  No copyright is
claimed in the United States under Title 17, U.S. Code.

Permission to freely use, copy, modify, and distribute this software
and its documentation without fee is hereby granted, provided that this
copyright notice and disclaimer of warranty appears in all copies.

DISCLAIMER:

THE SOFTWARE IS PROVIDED 'AS IS' WITHOUT ANY WARRANTY OF ANY KIND,
EITHER EXPRESSED, IMPLIED, OR STATUTORY, INCLUDING, BUT NOT LIMITED TO,
ANY WARRANTY THAT THE SOFTWARE WILL CONFORM TO SPECIFICATIONS, ANY
IMPLIED WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR
PURPOSE, AND FREEDOM FROM INFRINGEMENT, AND ANY WARRANTY THAT THE
DOCUMENTATION WILL CONFORM TO THE SOFTWARE, OR ANY WARRANTY THAT THE
SOFTWARE WILL BE ERROR FREE.  IN NO EVENT SHALL NASA BE LIABLE FOR ANY
DAMAGES, INCLUDING, BUT NOT LIMITED TO, DIRECT, INDIRECT, SPECIAL OR
CONSEQUENTIAL DAMAGES, ARISING OUT OF, RESULTING FROM, OR IN ANY WAY
CONNECTED WITH THIS SOFTWARE, WHETHER OR NOT BASED UPON WARRANTY,
CONTRACT, TORT , OR OTHERWISE, WHETHER OR NOT INJURY WAS SUSTAINED BY
PERSONS OR PROPERTY OR OTHERWISE, AND WHETHER OR NOT LOSS WAS SUSTAINED
FROM, OR AROSE OUT OF THE RESULTS OF, OR USE OF, THE SOFTWARE OR
SERVICES PROVIDED HEREUNDER.
```

| File | Holds |
| --- | --- |
| [`crates/driver/library/fits_quantize.byn`](crates/driver/library/fits_quantize.byn) | `noises` and `quantized`, ported from CFITSIO |

## AstroPy's FITS headers

A FITS header's cards (roadmap 4.2.5.5) are read, written, placed and fixed as AstroPy 8.0.3's
`astropy/io/fits/card.py`, `header.py` and `util.py` do it, ported to Baryon: the patterns that
read a card's value and comment, walked by hand since Baryon has no regular expressions yet;
how a keyword, value and comment are formatted, a HIERARCH keyword written and a long string
broken over `CONTINUE` cards; where `append`, `insert` and a set put a card and how blank cards
at the end are used up; the faults `Card._verify` finds and how it fixes them, with
AstroPy's messages; and the `CHECKSUM` and `DATASUM` cards of `astropy/io/fits/hdu/base.py`:
the ones' complement sum, its 16-character encoding, where the cards go and how a file's sums
are checked. AstroPy is under the BSD 3-clause license quoted in
[AstroPy's time, units, statistics and convolution](#astropys-time-units-statistics-and-convolution).

| File | Holds |
| --- | --- |
| [`crates/driver/library/fits_card_match.byn`](crates/driver/library/fits_card_match.byn) | AstroPy's value and comment patterns, matched by hand |
| [`crates/driver/library/fits_card_parse.byn`](crates/driver/library/fits_card_parse.byn) | A card read: its keyword, HIERARCH, long strings joined from `CONTINUE` cards |
| [`crates/driver/library/fits_card_format.byn`](crates/driver/library/fits_card_format.byn) | A card written: keywords, values, `_words_group` and the long-string cards |
| [`crates/driver/library/fits_card_verify.byn`](crates/driver/library/fits_card_verify.byn) | A card checked and fixed, with AstroPy's messages |
| [`crates/driver/library/fits_header_edit.byn`](crates/driver/library/fits_header_edit.byn) | Cards found, placed, set and removed among a header's records |
| [`crates/driver/library/fits_header_moves.byn`](crates/driver/library/fits_header_moves.byn) | `Header`'s `set`, `extend` and `del`, and its wildcards |
| [`crates/driver/library/fits_header_ops.byn`](crates/driver/library/fits_header_ops.byn) | `Header`'s methods: append, insert, remove, rename, count, index and text |
| [`crates/driver/library/fits_header_values.byn`](crates/driver/library/fits_header_values.byn) | A header's values read and set by type |
| [`crates/driver/library/fits_files.byn`](crates/driver/library/fits_files.byn) | `setval` and `delval` of `convenience.py`, with `Header.set` |
| [`crates/driver/library/fits_info.byn`](crates/driver/library/fits_info.byn) | The lines of `info`, from the `_summary` of each HDU class and the image header of `hdu/compressed/header.py` |
| [`crates/driver/library/fits_save.byn`](crates/driver/library/fits_save.byn) | `HDUList.flush` and `close` of `hdu/hdulist.py`: what is saved, and when |
| [`crates/driver/library/fits_section.byn`](crates/driver/library/fits_section.byn) | `Section` of `hdu/image.py`: which pixels a subscript picks and how their file is laid out |
| [`crates/driver/library/fits_diff.byn`](crates/driver/library/fits_diff.byn) | `FITSDiff` and `HDUDiff` of `astropy/io/fits/diff.py`, and their reports |
| [`crates/driver/library/fits_diff_header.byn`](crates/driver/library/fits_diff_header.byn) | `HeaderDiff` of `diff.py` |
| [`crates/driver/library/fits_diff_image.byn`](crates/driver/library/fits_diff_image.byn) | `ImageDataDiff` and `RawDataDiff` of `diff.py`, and how `hdu/image.py` scales an image |
| [`crates/driver/library/fits_diff_table.byn`](crates/driver/library/fits_diff_table.byn) | `TableDataDiff` of `diff.py` |
| [`crates/driver/library/fits_diff_cells.byn`](crates/driver/library/fits_diff_cells.byn) | The cells of a table as `fitsrec.py` reads them |
| [`crates/driver/library/fits_diff_values.byn`](crates/driver/library/fits_diff_values.byn) | `where_not_allclose` and the arrays of `report_diff_values`, of `astropy/utils/diff.py` |
| [`crates/driver/library/fits_diff_text.byn`](crates/driver/library/fits_diff_text.byn) | The two lines of `report_diff_values` |
| [`crates/driver/library/fits_diff_print.byn`](crates/driver/library/fits_diff_print.byn) | `printdiff` of `convenience.py` |
| [`crates/driver/tests/fixtures/fits_diff/`](crates/driver/tests/fixtures/fits_diff/) | The script that records AstroPy's reports, the files it compares and the programs that check `fits.FITSDiff` against them |
| [`crates/driver/tests/fixtures/fits_files/`](crates/driver/tests/fixtures/fits_files/) | The script that records AstroPy's changed files, and the programs that compare them |
| [`crates/driver/tests/fixtures/fits_header_place/`](crates/driver/tests/fixtures/fits_header_place/) | The script that records AstroPy's results of random edits of a header, and its output |
| [`crates/driver/tests/fixtures/fits_headers/`](crates/driver/tests/fixtures/fits_headers/) | The script that records AstroPy's edits and readings, and the programs that check `fits.Header` against them, with its output |
| [`crates/runtime/src/files/fits/checksum.rs`](crates/runtime/src/files/fits/checksum.rs) | The checksum cards `fits.writeto` writes, and the check of `fits.getdata(..., checksum=True)` |
| [`crates/driver/library/fits_checksum.byn`](crates/driver/library/fits_checksum.byn) | The checksum cards `CompImageHDU.writeto` writes |
| [`crates/driver/tests/fixtures/fits_checksum/`](crates/driver/tests/fixtures/fits_checksum/) | The script that records AstroPy's files with checksums and its checks, and the program that writes and checks them again |
| [`crates/driver/library/fits_card_warnings.byn`](crates/driver/library/fits_card_warnings.byn) | The warnings of `card.py`, `header.py` and `verify.py` |
| [`crates/driver/library/fits_column_cells.byn`](crates/driver/library/fits_column_cells.byn) | A column's cells and their bytes, from `column.py` and `fitsrec.py` |
| [`crates/driver/library/fits_ascii_write.byn`](crates/driver/library/fits_ascii_write.byn) | The ASCII tables that `column.py` and `fitsrec.py` write |
| [`crates/driver/library/fits_dump.byn`](crates/driver/library/fits_dump.byn) | `tabledump` and `tableload` of `convenience.py`, with `dump` and `load` of `hdu/table.py` |
| [`crates/driver/library/fits_groups.byn`](crates/driver/library/fits_groups.byn) | `GroupsHDU`, `GroupData` and `Group` of `hdu/groups.py` |
| [`crates/driver/library/fits_stream.byn`](crates/driver/library/fits_stream.byn) | `StreamingHDU` of `hdu/streaming.py` |
| [`crates/driver/library/fits_columns.byn`](crates/driver/library/fits_columns.byn) | `Column` and `ColDefs`, from `column.py` |
| [`crates/driver/library/fits_columns_table.byn`](crates/driver/library/fits_columns_table.byn) | `BinTableHDU.from_columns` and `hdu.columns`, from `hdu/table.py` and `fitsrec.py` |
| [`crates/driver/library/fits_image_header.byn`](crates/driver/library/fits_image_header.byn) | The header of a compressed image, from `hdu/compressed/header.py` |
| [`crates/driver/library/fits_make.byn`](crates/driver/library/fits_make.byn) | The headers of new HDUs, from `hdu/image.py` and `hdu/table.py` |
| [`crates/driver/library/fits_open.byn`](crates/driver/library/fits_open.byn) | `HDU` and `HDUList`, from `hdu/hdulist.py` |
| [`crates/driver/library/fits_opening.byn`](crates/driver/library/fits_opening.byn) | `fits.open` and `fits.info`, from `hdu/hdulist.py` |
| [`crates/driver/library/fits_update.byn`](crates/driver/library/fits_update.byn) | `fits.append`, `fits.update` and a new image, from `convenience.py` and `hdu/image.py` |
| [`crates/driver/tests/fixtures/fits_columns/record.py`](crates/driver/tests/fixtures/fits_columns/record.py) | The script that records AstroPy's columns |
| [`crates/driver/tests/fixtures/fits_diff/record.py`](crates/driver/tests/fixtures/fits_diff/record.py) | The script that records AstroPy's reports of differences |

## Python's difflib

The marks `fits.FITSDiff` puts under two values that differ (roadmap 4.2.19.9) are those of
`difflib.ndiff`, which AstroPy calls. The functions that find them follow `SequenceMatcher` and
`Differ` of CPython 3.14's `Lib/difflib.py`, by Tim Peters. What was changed: written in Baryon, for
two lines at a time and characters alone, with the ranges still to search in a list and without the
functions a program could give.

| File | Holds |
| --- | --- |
| [`crates/driver/library/fits_diff_text.byn`](crates/driver/library/fits_diff_text.byn) | The longest runs two lines share, and the marks under the rest |

Python is under this license:

```text
PYTHON SOFTWARE FOUNDATION LICENSE VERSION 2
--------------------------------------------

1. This LICENSE AGREEMENT is between the Python Software Foundation
("PSF"), and the Individual or Organization ("Licensee") accessing and
otherwise using this software ("Python") in source or binary form and
its associated documentation.

2. Subject to the terms and conditions of this License Agreement, PSF hereby
grants Licensee a nonexclusive, royalty-free, world-wide license to reproduce,
analyze, test, perform and/or display publicly, prepare derivative works,
distribute, and otherwise use Python alone or in any derivative version,
provided, however, that PSF's License Agreement and PSF's notice of copyright,
i.e., "Copyright (c) 2001 Python Software Foundation; All Rights Reserved"
are retained in Python alone or in any derivative version prepared by Licensee.

3. In the event Licensee prepares a derivative work that is based on
or incorporates Python or any part thereof, and wants to make
the derivative work available to others as provided herein, then
Licensee hereby agrees to include in any such work a brief summary of
the changes made to Python.

4. PSF is making Python available to Licensee on an "AS IS"
basis.  PSF MAKES NO REPRESENTATIONS OR WARRANTIES, EXPRESS OR
IMPLIED.  BY WAY OF EXAMPLE, BUT NOT LIMITATION, PSF MAKES NO AND
DISCLAIMS ANY REPRESENTATION OR WARRANTY OF MERCHANTABILITY OR FITNESS
FOR ANY PARTICULAR PURPOSE OR THAT THE USE OF PYTHON WILL NOT
INFRINGE ANY THIRD PARTY RIGHTS.

5. PSF SHALL NOT BE LIABLE TO LICENSEE OR ANY OTHER USERS OF PYTHON
FOR ANY INCIDENTAL, SPECIAL, OR CONSEQUENTIAL DAMAGES OR LOSS AS
A RESULT OF MODIFYING, DISTRIBUTING, OR OTHERWISE USING PYTHON,
OR ANY DERIVATIVE THEREOF, EVEN IF ADVISED OF THE POSSIBILITY THEREOF.

6. This License Agreement will automatically terminate upon a material
breach of its terms and conditions.

7. Nothing in this License Agreement shall be deemed to create any
relationship of agency, partnership, or joint venture between PSF and
Licensee.  This License Agreement does not grant permission to use PSF
trademarks or trade name in a trademark sense to endorse or promote
products or services of Licensee, or any third party.

8. By copying, installing or otherwise using Python, Licensee
agrees to be bound by the terms and conditions of this License
Agreement.

Copyright (c) 2001 Python Software Foundation; All Rights Reserved
```

## AstroPy's visualization

AstroBaryon's image stretches, intervals and normalizations (roadmap 4.2.10.1) follow
`astropy.visualization` 8.0.3 step for step: each stretch's formula, inverse and clipping, each
interval's limits, `ImageNormalize`, `simple_norm` and their error messages. AstroPy is under the
BSD 3-clause license quoted in [AstroPy's time and
units](#astropys-time-units-statistics-and-convolution). AstroPy's `ZScaleInterval` comes from
`zscale.py` of the Space Telescope Science Institute's `stsci.numdisplay`, under the Association of
Universities for Research in Astronomy's license, which AstroPy 8.0.3 carries as
`licenses/AURA_LICENSE.rst`:

```text
Copyright (C) 2005 Association of Universities for Research in Astronomy (AURA)

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

    1. Redistributions of source code must retain the above copyright
      notice, this list of conditions and the following disclaimer.

    2. Redistributions in binary form must reproduce the above
      copyright notice, this list of conditions and the following
      disclaimer in the documentation and/or other materials provided
      with the distribution.

    3. The name of AURA and its representatives may not be used to
      endorse or promote products derived from this software without
      specific prior written permission.

THIS SOFTWARE IS PROVIDED BY AURA ``AS IS'' AND ANY EXPRESS OR IMPLIED
WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF
MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL AURA BE LIABLE FOR ANY DIRECT, INDIRECT,
INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING,
BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS
OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND
ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR
TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE
USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH
DAMAGE.
```

| File | Holds |
| --- | --- |
| [`crates/driver/library/astrobaryon_viz_stretch.byn`](crates/driver/library/astrobaryon_viz_stretch.byn) | The linear, square root, power, squared and contrast-bias stretches of `astropy/visualization/stretch.py` |
| [`crates/driver/library/astrobaryon_viz_curves.byn`](crates/driver/library/astrobaryon_viz_curves.byn) | The power-distribution, log, asinh and sinh stretches and their inverses, of `stretch.py` |
| [`crates/driver/library/astrobaryon_viz_histeq.byn`](crates/driver/library/astrobaryon_viz_histeq.byn) | `HistEqStretch` and its inverse, of `stretch.py` |
| [`crates/driver/library/astrobaryon_viz_apply.byn`](crates/driver/library/astrobaryon_viz_apply.byn) | The clipping and `invalid` rules of `stretch.py`, `CompositeStretch`, and `CompositeTransform` of `transform.py` |
| [`crates/driver/library/astrobaryon_viz_interval.byn`](crates/driver/library/astrobaryon_viz_interval.byn) | The intervals of `astropy/visualization/interval.py` but zscale |
| [`crates/driver/library/astrobaryon_viz_zscale.byn`](crates/driver/library/astrobaryon_viz_zscale.byn) | `ZScaleInterval` of `interval.py`, from `stsci.numdisplay`'s `zscale.py` |
| [`crates/driver/library/astrobaryon_viz_lupton.byn`](crates/driver/library/astrobaryon_viz_lupton.byn) | The Lupton stretches and the mappings of `astropy/visualization/lupton_rgb.py` |
| [`crates/driver/library/astrobaryon_viz_rgb.byn`](crates/driver/library/astrobaryon_viz_rgb.byn) | `make_rgb` of `astropy/visualization/basic_rgb.py` and `make_lupton_rgb` of `lupton_rgb.py` |
| [`crates/driver/library/astrobaryon_viz_hist.byn`](crates/driver/library/astrobaryon_viz_hist.byn) | `hist` of `astropy/visualization/hist.py` |
| [`crates/driver/library/astrobaryon_viz_normalize.byn`](crates/driver/library/astrobaryon_viz_normalize.byn) | `ImageNormalize`, `SimpleNorm`, `simple_norm`, `imshow_norm` and `imshow_simple_norm` of `astropy/visualization/mpl_normalize.py` |
| [`crates/driver/tests/fixtures/visualization/`](crates/driver/tests/fixtures/visualization/) | The script that records AstroPy's stretches, intervals and normalizations, and the programs that check them, with its values |

## PyYAML

The YAML header of an ECSV table (roadmap 4.2.6.1) is read and written by the rules of PyYAML 6.0.5,
which AstroPy uses for it, ported to Baryon: how `yaml/scanner.py` finds the ends of a scalar, what
`yaml/resolver.py` takes a scalar without quotes for, and how `yaml/emitter.py` chooses quotes and
breaks lines.

| File | Holds |
| --- | --- |
| [`crates/driver/library/yaml_nodes.byn`](crates/driver/library/yaml_nodes.byn) | The types of scalars without quotes |
| [`crates/driver/library/yaml_scanner.byn`](crates/driver/library/yaml_scanner.byn) | Scalars, tags, anchors and aliases read |
| [`crates/driver/library/yaml_reader.byn`](crates/driver/library/yaml_reader.byn) | Mappings and sequences read |
| [`crates/driver/library/yaml_writer.byn`](crates/driver/library/yaml_writer.byn) | A document written |
| [`crates/driver/tests/fixtures/ecsv_headers/`](crates/driver/tests/fixtures/ecsv_headers/) | The script that records what PyYAML writes and reads, and its values |

PyYAML is under the MIT license:

```text
Copyright (c) 2017-2021 Ingy döt Net
Copyright (c) 2006-2016 Kirill Simonov

Permission is hereby granted, free of charge, to any person obtaining a copy of
this software and associated documentation files (the "Software"), to deal in
the Software without restriction, including without limitation the rights to
use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies
of the Software, and to permit persons to whom the Software is furnished to do
so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## Photutils

Photutils-Baryon (roadmap 4.7) ports Photutils 3.1.1, keeping its names, with corrections from
Photutils 3.2.0, whose notice is the same. `photutils.datasets`
follows Photutils' `photutils/datasets` step for step and carries the source parameters of its
two example images, copied from `datasets/data/4gaussians_params.ecsv` and
`100gaussians_params.ecsv`. `photutils.aperture` follows Photutils' `photutils/geometry` overlap
routines and its batch photometry driver, `aperture/_batch_photometry.pyx`.
`photutils.background` follows `background/background_2d.py`, the batch statistics of
`aperture/_batch_stats.pyx` and the estimators of `background/core.py`. `photutils.detection`
follows `detection/peakfinder.py`, `core.py`, `daofinder.py` and `irafstarfinder.py`,
`photutils.centroids` follows `centroids/core.py`, `gaussian.py` and `_utils.py`, and
`photutils.segmentation` follows `segmentation/detect.py`, `core.py`, `utils.py`, `deblend.py`,
`finder.py`, `_deblend_markers.pyx` and `_deblend_watershed.pyx`. The recorded names and values
were written by Photutils itself.

| File | Holds |
| --- | --- |
| [`crates/driver/library/photutils.aperture.byn`](crates/driver/library/photutils.aperture.byn) | `aperture_photometry`, and the names the module re-exports |
| [`crates/driver/library/photutils.background.byn`](crates/driver/library/photutils.background.byn) | The names `photutils.background` re-exports |
| [`crates/driver/library/photutils.centroids.byn`](crates/driver/library/photutils.centroids.byn) | The names `photutils.centroids` re-exports |
| [`crates/driver/library/photutils.datasets.byn`](crates/driver/library/photutils.datasets.byn) | `make_4gaussians_image`, `make_100gaussians_image`, `make_noise_image` and `apply_poisson_noise` |
| [`crates/driver/library/photutils.detection.byn`](crates/driver/library/photutils.detection.byn) | `find_peaks`, and the names the module re-exports |
| [`crates/driver/library/photutils.isophote.byn`](crates/driver/library/photutils.isophote.byn) | The names `photutils.isophote` re-exports |
| [`crates/driver/library/photutils.morphology.byn`](crates/driver/library/photutils.morphology.byn) | The names `photutils.morphology` re-exports |
| [`crates/driver/library/photutils.profiles.byn`](crates/driver/library/photutils.profiles.byn) | The names `photutils.profiles` re-exports |
| [`crates/driver/library/photutils.psf.byn`](crates/driver/library/photutils.psf.byn) | The names `photutils.psf` re-exports |
| [`crates/driver/library/photutils.psf_matching.byn`](crates/driver/library/photutils.psf_matching.byn) | The names `photutils.psf_matching` re-exports |
| [`crates/driver/library/photutils.segmentation.byn`](crates/driver/library/photutils.segmentation.byn) | The names `photutils.segmentation` re-exports |
| [`crates/driver/library/photutils.utils.byn`](crates/driver/library/photutils.utils.byn) | The names `photutils.utils` re-exports |
| [`crates/driver/library/photutils_anyaperture.byn`](crates/driver/library/photutils_anyaperture.byn) | The conversion and checks of a list of apertures, from `aperture/photometry.py` and `aperture/stats.py` |
| [`crates/driver/library/photutils_aperstats.byn`](crates/driver/library/photutils_aperstats.byn) | `ApertureStats` and its properties, from `aperture/stats.py` |
| [`crates/driver/library/photutils_apcutout.byn`](crates/driver/library/photutils_apcutout.byn) | `ApertureStats`' cutouts and their masks, from `aperture/stats.py` |
| [`crates/driver/library/photutils_apmeasure.byn`](crates/driver/library/photutils_apmeasure.byn) | `AperturePhotometry`'s measuring, from `aperture/photometry.py`, and the segmentation inputs' checks, from `aperture/_segmentation.py` |
| [`crates/driver/library/photutils_appixels.byn`](crates/driver/library/photutils_appixels.byn) | Each aperture's pixel gathering and sigma clipping, from `aperture/_batch_stats.pyx` |
| [`crates/driver/library/photutils_apsegment.byn`](crates/driver/library/photutils_apsegment.byn) | The segmentation masking of one aperture pixel, from `aperture/_batch_overlap.pxd`'s `_classify_seg_pixel` |
| [`crates/driver/library/photutils_apselect.byn`](crates/driver/library/photutils_apselect.byn) | `ApertureStats.select_ids`, from `aperture/stats.py` |
| [`crates/driver/library/photutils_apshape.byn`](crates/driver/library/photutils_apshape.byn) | `ApertureStats`' checks and quality flags, from `aperture/stats.py`, and the covariance, its floor and eigenvalues, from `utils/_moments.py` |
| [`crates/driver/library/photutils_apstable.byn`](crates/driver/library/photutils_apstable.byn) | `ApertureStats.to_table`'s default columns, from `aperture/stats.py` |
| [`crates/driver/library/photutils_apstats.byn`](crates/driver/library/photutils_apstats.byn) | Each aperture's statistics, moments and clipped sums, from `aperture/_batch_stats.pyx` |
| [`crates/driver/library/photutils_background.byn`](crates/driver/library/photutils_background.byn) | `Background2D`, from `background/background_2d.py` |
| [`crates/driver/library/photutils_bkgstate.byn`](crates/driver/library/photutils_bkgstate.byn) | The checks and steps of `Background2D`, from `background/background_2d.py` |
| [`crates/driver/library/photutils_boxes.byn`](crates/driver/library/photutils_boxes.byn) | The rectangular apertures and annuli |
| [`crates/driver/library/photutils_boxstats.byn`](crates/driver/library/photutils_boxstats.byn) | Each box's sigma clipping, median, median absolute deviation and biweight sums, from `aperture/_batch_stats.pyx` |
| [`crates/driver/library/photutils_calc.byn`](crates/driver/library/photutils_calc.byn) | The estimators' `_prepare_data`, their `axis` and SExtractor's mix, from `background/core.py`, and NumPy's `nanmean`, `nanmedian` and `nanstd`, which they call |
| [`crates/driver/library/photutils_catalog.byn`](crates/driver/library/photutils_catalog.byn) | `SourceCatalog` and its properties, from `segmentation/catalog.py` |
| [`crates/driver/library/photutils_catapertures.byn`](crates/driver/library/photutils_catapertures.byn) | The per-source apertures of `SourceCatalog`, from `segmentation/catalog.py` |
| [`crates/driver/library/photutils_catcutout.byn`](crates/driver/library/photutils_catcutout.byn) | `SourceCatalog`'s cutouts and `make_cutouts`, from `segmentation/catalog.py` |
| [`crates/driver/library/photutils_catdetect.byn`](crates/driver/library/photutils_catdetect.byn) | `SourceCatalog`'s `detection_catalog`, from `segmentation/catalog.py` |
| [`crates/driver/library/photutils_catflags.byn`](crates/driver/library/photutils_catflags.byn) | The catalog's quality flags and `decode_segmentation_flags`, from `segmentation/catalog.py` and `segmentation/utils.py` |
| [`crates/driver/library/photutils_catkron.byn`](crates/driver/library/photutils_catkron.byn) | The Kron radii, apertures and fluxes, from `segmentation/catalog.py` and `segmentation/_batch_catalog.pyx` |
| [`crates/driver/library/photutils_catlocal.byn`](crates/driver/library/photutils_catlocal.byn) | The local background annulus and its estimate, from `segmentation/_batch_catalog.pyx` |
| [`crates/driver/library/photutils_catmeasure.byn`](crates/driver/library/photutils_catmeasure.byn) | The catalog's checks and its one measuring pass, from `segmentation/catalog.py` |
| [`crates/driver/library/photutils_catpass.byn`](crates/driver/library/photutils_catpass.byn) | The per-source gathering, sums, extremes, moments and perimeter, from `segmentation/_batch_catalog.pyx` |
| [`crates/driver/library/photutils_catphot.byn`](crates/driver/library/photutils_catphot.byn) | The catalog's aperture sums with the mask plane, from `aperture/_batch_overlap.pxd` |
| [`crates/driver/library/photutils_catquad.byn`](crates/driver/library/photutils_catquad.byn) | The quadratic centroids, from `segmentation/catalog.py` and `segmentation/_batch_catalog.pyx` |
| [`crates/driver/library/photutils_catradius.byn`](crates/driver/library/photutils_catradius.byn) | The circular photometry and flux radius, from `segmentation/_batch_catalog.pyx` |
| [`crates/driver/library/photutils_catsky.byn`](crates/driver/library/photutils_catsky.byn) | The sky centroids, their errors, the bounding-box corners and the orientation of `segmentation/catalog.py` |
| [`crates/driver/library/photutils_cattable.byn`](crates/driver/library/photutils_cattable.byn) | The catalog table's row, Photutils' default columns from `segmentation/catalog.py` |
| [`crates/driver/library/photutils_catview.byn`](crates/driver/library/photutils_catview.byn) | The catalog's per-source views and ellipses, from `segmentation/catalog.py` |
| [`crates/driver/library/photutils_catwin.byn`](crates/driver/library/photutils_catwin.byn) | The windowed centroids, from `segmentation/catalog.py` and `segmentation/_batch_catalog.pyx` |
| [`crates/driver/library/photutils_centroid_gaussian.byn`](crates/driver/library/photutils_centroid_gaussian.byn) | `centroid_1dg` and `centroid_2dg`, from `centroids/gaussian.py`, and `_validate_gaussian_inputs`, `_gaussian1d_moments` and `_gaussian2d_moments`, from `centroids/_utils.py` |
| [`crates/driver/library/photutils_centroid_sources.byn`](crates/driver/library/photutils_centroid_sources.byn) | `centroid_sources`, from `centroids/core.py` |
| [`crates/driver/library/photutils_centroids.byn`](crates/driver/library/photutils_centroids.byn) | `centroid_com`, `centroid_quadratic`, `CentroidQuadratic` and `_process_data_mask`, from `centroids/core.py` and `centroids/_utils.py`, and `as_pair`'s checks, from `utils/_parameters.py` |
| [`crates/driver/library/photutils_colormap.byn`](crates/driver/library/photutils_colormap.byn) | `make_random_cmap`, from `utils/colormaps.py` |
| [`crates/driver/library/photutils_cornerfracs.byn`](crates/driver/library/photutils_cornerfracs.byn) | The exact fractions of a whole box of pixels inside a rectangle or a polygon, from the per-pixel overlaps of `geometry/` |
| [`crates/driver/library/photutils_cutout.byn`](crates/driver/library/photutils_cutout.byn) | `CutoutImage`, from `utils/cutouts.py` |
| [`crates/driver/library/photutils_daofind.byn`](crates/driver/library/photutils_daofind.byn) | `DAOStarFinder` and its catalog's filters, from `detection/daofinder.py` and `core.py` |
| [`crates/driver/library/photutils_daostats.byn`](crates/driver/library/photutils_daostats.byn) | The DAOFIND measures of `_DAOStarFinderCatalog`, from `detection/daofinder.py` |
| [`crates/driver/library/photutils_deblend.byn`](crates/driver/library/photutils_deblend.byn) | `deblend_sources` and `_compute_thresholds`, from `segmentation/deblend.py`, and `_source_stats`, from `segmentation/_deblend_markers.pyx` |
| [`crates/driver/library/photutils_depth.byn`](crates/driver/library/photutils_depth.byn) | `ImageDepth`, from `utils/depths.py`, and `apply_separation`, from `utils/_coords.py` |
| [`crates/driver/library/photutils_detect_sources.byn`](crates/driver/library/photutils_detect_sources.byn) | `detect_threshold` and `detect_sources`, from `segmentation/detect.py`, and `_make_binary_structure`, from `segmentation/utils.py` |
| [`crates/driver/library/photutils_ellipse.byn`](crates/driver/library/photutils_ellipse.byn) | The exact and subpixel overlap of an ellipse and a pixel, with the unit-circle triangle overlap of `geometry/core.pyx` |
| [`crates/driver/library/photutils_ellipticals.byn`](crates/driver/library/photutils_ellipticals.byn) | The elliptical apertures and annuli |
| [`crates/driver/library/photutils_errors.byn`](crates/driver/library/photutils_errors.byn) | `calc_total_error` and `circular_footprint`, from `utils/errors.py` and `utils/footprints.py` |
| [`crates/driver/library/photutils_boxgrow.byn`](crates/driver/library/photutils_boxgrow.byn) | A box measured by a clipper that grows, from `background/background_2d.py` |
| [`crates/driver/library/photutils_estimators.byn`](crates/driver/library/photutils_estimators.byn) | The background estimators, from `background/core.py` |
| [`crates/driver/library/photutils_pill.byn`](crates/driver/library/photutils_pill.byn) | The exact and subpixel overlap of a pill and a pixel, from 3.2.0's `geometry/_pill_overlap.pyx` |
| [`crates/driver/library/photutils_pills.byn`](crates/driver/library/photutils_pills.byn) | The pill apertures and annuli, from 3.2.0's `aperture/pill.py` |
| [`crates/driver/library/photutils.simulation.byn`](crates/driver/library/photutils.simulation.byn) | The noise and coordinate system of simulated images, from 3.2.0's `simulation/noise.py` and `simulation/wcs.py` |
| [`crates/driver/library/photutils_simdraws.byn`](crates/driver/library/photutils_simdraws.byn) | The distributions of simulated sources, from 3.2.0's `simulation/distributions.py` |
| [`crates/driver/library/photutils_simimage.byn`](crates/driver/library/photutils_simimage.byn) | The simulated images, from 3.2.0's `simulation/images.py` |
| [`crates/driver/library/photutils_simplaces.byn`](crates/driver/library/photutils_simplaces.byn) | The random places of sources, from 3.2.0's `simulation/_positions.py` |
| [`crates/driver/library/photutils_simrender.byn`](crates/driver/library/photutils_simrender.byn) | One source integrated over pixels and blurred, from 3.2.0's `simulation/_render.py` |
| [`crates/driver/library/photutils_simsersic.byn`](crates/driver/library/photutils_simsersic.byn) | `SersicSource`, from 3.2.0's `simulation/models.py` |
| [`crates/driver/library/photutils_simsources.byn`](crates/driver/library/photutils_simsources.byn) | The tables of simulated sources, from 3.2.0's `simulation/sources.py` |
| [`crates/driver/library/photutils_rms.byn`](crates/driver/library/photutils_rms.byn) | The background RMS estimators, from `background/core.py` |
| [`crates/driver/library/photutils_finder.byn`](crates/driver/library/photutils_finder.byn) | `SourceFinder`, from `segmentation/finder.py` |
| [`crates/driver/library/photutils_gaussians.byn`](crates/driver/library/photutils_gaussians.byn) | The two parameter tables, and `make_model_image`'s drawing of AstroPy's `Gaussian2D` |
| [`crates/driver/library/photutils_geometry.byn`](crates/driver/library/photutils_geometry.byn) | The exact and subpixel overlap of a circle and a pixel grid, `circular_overlap_grid` |
| [`crates/driver/library/photutils_growth.byn`](crates/driver/library/photutils_growth.byn) | `CurveOfGrowth`, `EllipticalCurveOfGrowth` and `EnsquaredCurveOfGrowth`, from `profiles/curve_of_growth.py` |
| [`crates/driver/library/photutils_idw.byn`](crates/driver/library/photutils_idw.byn) | The inverse-distance filling of left-out boxes, from `utils/interpolation.py`'s `ShepardIDWInterpolator` |
| [`crates/driver/library/photutils_iraffind.byn`](crates/driver/library/photutils_iraffind.byn) | `IRAFStarFinder` and its catalog's filters, from `detection/irafstarfinder.py` |
| [`crates/driver/library/photutils_epsf_builder.byn`](crates/driver/library/photutils_epsf_builder.byn) | `EPSFBuilder`, from `psf/epsf_builder.py` |
| [`crates/driver/library/photutils_epsf_center.byn`](crates/driver/library/photutils_epsf_center.byn) | The centring of the model, from `psf/epsf_builder.py` |
| [`crates/driver/library/photutils_epsf_checks.byn`](crates/driver/library/photutils_epsf_checks.byn) | The argument and star checks of `EPSFBuilder`, from `psf/epsf_builder.py` |
| [`crates/driver/library/photutils_epsf_extract.byn`](crates/driver/library/photutils_epsf_extract.byn) | `extract_stars`, from `psf/epsf_stars.py` |
| [`crates/driver/library/photutils_epsf_filters.byn`](crates/driver/library/photutils_epsf_filters.byn) | The smoothing kernels, the alias filter, the wing smoothing and the scaling, from `psf/epsf_builder.py` |
| [`crates/driver/library/photutils_epsf_fit.byn`](crates/driver/library/photutils_epsf_fit.byn) | The median residual and the fits of the stars, from `psf/epsf_builder.py` |
| [`crates/driver/library/photutils_epsf_from_psf.byn`](crates/driver/library/photutils_epsf_from_psf.byn) | `make_epsf_from_psf`, from `psf/model_helpers.py` |
| [`crates/driver/library/photutils_epsf_linked.byn`](crates/driver/library/photutils_epsf_linked.byn) | The shared places and fluxes of `LinkedEPSFStar`, from `psf/epsf_stars.py` |
| [`crates/driver/library/photutils_epsf_results.byn`](crates/driver/library/photutils_epsf_results.byn) | `EPSFBuildResults` and its checks, from `psf/epsf_builder.py` |
| [`crates/driver/library/photutils_epsf_stars.byn`](crates/driver/library/photutils_epsf_stars.byn) | `EPSFStar` and `EPSFStars`, from `psf/epsf_stars.py` |
| [`crates/driver/library/photutils_irafstats.byn`](crates/driver/library/photutils_irafstats.byn) | The `starfind` sky and moments of `_IRAFStarFinderCatalog`, from `detection/irafstarfinder.py` and `core.py` |
| [`crates/driver/library/photutils_isoellipse.byn`](crates/driver/library/photutils_isoellipse.byn) | `Ellipse`, `fit_image` and `fit_isophote`, from `isophote/ellipse.py` |
| [`crates/driver/library/photutils_isoellsample.byn`](crates/driver/library/photutils_isoellsample.byn) | `EllipseSample`, from `isophote/sample.py` |
| [`crates/driver/library/photutils_isofit.byn`](crates/driver/library/photutils_isofit.byn) | The fitter and its correctors, from `isophote/fitter.py` |
| [`crates/driver/library/photutils_isogeometry.byn`](crates/driver/library/photutils_isogeometry.byn) | `EllipseGeometry`, from `isophote/geometry.py` |
| [`crates/driver/library/photutils_isoharmonics.byn`](crates/driver/library/photutils_isoharmonics.byn) | The harmonic functions and fits, from `isophote/harmonics.py` |
| [`crates/driver/library/photutils_isointegrate.byn`](crates/driver/library/photutils_isointegrate.byn) | The four integrators, from `isophote/integrator.py` |
| [`crates/driver/library/photutils_isolist.byn`](crates/driver/library/photutils_isolist.byn) | `IsophoteList`, from `isophote/isophote.py` |
| [`crates/driver/library/photutils_isomeasure.byn`](crates/driver/library/photutils_isomeasure.byn) | What an isophote measures from its samples, from `isophote/isophote.py` |
| [`crates/driver/library/photutils_isomodel.byn`](crates/driver/library/photutils_isomodel.byn) | `build_ellipse_model`, from `isophote/model.py` and `isophote/_ellipse_model.pyx` |
| [`crates/driver/library/photutils_isopixels.byn`](crates/driver/library/photutils_isopixels.byn) | Reading pixels at a point and the errors of samples that share them, from `isophote/integrator.py` and `isophote/sample.py` |
| [`crates/driver/library/photutils_isoresult.byn`](crates/driver/library/photutils_isoresult.byn) | `Isophote` and the central pixel's, from `isophote/isophote.py` |
| [`crates/driver/library/photutils_isosample.byn`](crates/driver/library/photutils_isosample.byn) | The sampling, clipping and gradient of `EllipseSample`, from `isophote/sample.py` |
| [`crates/driver/library/photutils_labels.byn`](crates/driver/library/photutils_labels.byn) | The label measurements and relabelling of `segmentation/core.py` and its `_label_stats` kernel |
| [`crates/driver/library/photutils_local.byn`](crates/driver/library/photutils_local.byn) | `LocalBackground`, from `background/local_background.py`, with the ring statistics of `aperture/stats.py` and `aperture/_batch_stats.pyx` |
| [`crates/driver/library/photutils_markers.byn`](crates/driver/library/photutils_markers.byn) | `_markers_core`, the deblending markers, from `segmentation/_deblend_markers.pyx` |
| [`crates/driver/library/photutils_masks.byn`](crates/driver/library/photutils_masks.byn) | `BoundingBox` and `ApertureMask`, from `aperture/bounding_box.py` and `aperture/mask.py` |
| [`crates/driver/library/photutils_matching.byn`](crates/driver/library/photutils_matching.byn) | `make_kernel`, `make_wiener_kernel`, `create_matching_kernel` and `_build_penalty_array`, from `psf_matching/fourier.py`, and `resize_psf` and its helpers, from `psf_matching/utils.py` |
| [`crates/driver/library/photutils_missing.byn`](crates/driver/library/photutils_missing.byn) | `_interpolate_missing_data`, from `psf/utils.py`, over the surface of SciPy, listed under [SciPy's ndimage and spatial](#scipys-ndimage-and-spatial) |
| [`crates/driver/library/photutils_model_image.byn`](crates/driver/library/photutils_model_image.byn) | `make_model_image`, from `datasets/images.py` |
| [`crates/driver/library/photutils_model_params.byn`](crates/driver/library/photutils_model_params.byn) | `make_model_params`, `make_random_models_table` and `params_table_to_models`, from `datasets/model_params.py` |
| [`crates/driver/library/photutils_morph.byn`](crates/driver/library/photutils_morph.byn) | `gini` and `data_properties`, from `morphology/non_parametric.py` and `morphology/core.py` |
| [`crates/driver/library/photutils_mesh.byn`](crates/driver/library/photutils_mesh.byn) | The mesh of box statistics, its median filter and its resampling to every pixel, from `background/background_2d.py` |
| [`crates/driver/library/photutils_morans.byn`](crates/driver/library/photutils_morans.byn) | `make_morans_i_map`: how alike neighbouring pixels are, from 3.2.0's `background/morans_i.py` |
| [`crates/driver/library/photutils_morans_mask.byn`](crates/driver/library/photutils_morans_mask.byn) | `make_morans_i_mask`: the threshold, the holes filled and the opening, from 3.2.0's `background/morans_i.py` |
| [`crates/driver/library/photutils_isotext.byn`](crates/driver/library/photutils_isotext.byn) | How isophotes print, from `isophote/` |
| [`crates/driver/library/photutils_pixelcov.byn`](crates/driver/library/photutils_pixelcov.byn) | `pixel_to_sky_covariance`, from 3.2.0's `utils/` |
| [`crates/driver/library/photutils_psf_sky.byn`](crates/driver/library/photutils_psf_sky.byn) | The places on the sky of fitted stars and their errors, from 3.2.0's `psf/photometry.py` |
| [`crates/driver/library/photutils_nddata.byn`](crates/driver/library/photutils_nddata.byn) | `unpack_nddata`, from `aperture/_common.py`, and `_coerce_nddata`, from `psf/photometry.py` |
| [`crates/driver/library/photutils_outline.byn`](crates/driver/library/photutils_outline.byn) | The outlines of `SegmentationImage.polygons` and `Segment.polygon`, which `segmentation/core.py` takes from rasterio's `shapes` |
| [`crates/driver/library/photutils_peakcentres.byn`](crates/driver/library/photutils_peakcentres.byn) | `find_peaks`' centroids, from `detection/peakfinder.py` |
| [`crates/driver/library/photutils_peaks.byn`](crates/driver/library/photutils_peaks.byn) | The peak finding of `detection/peakfinder.py` |
| [`crates/driver/library/photutils_peakties.byn`](crates/driver/library/photutils_peakties.byn) | The plateau collapsing and tie thinning of `detection/peakfinder.py` |
| [`crates/driver/library/photutils_photometry.byn`](crates/driver/library/photutils_photometry.byn) | The per-source sums, areas and quality flags of the batch photometry driver and `_counts_to_flag_bits` |
| [`crates/driver/library/photutils_pixelarea.byn`](crates/driver/library/photutils_pixelarea.byn) | `compute_pixel_areas` and `compute_pixel_area_map` of `utils/wcs.py` |
| [`crates/driver/library/photutils_plot.byn`](crates/driver/library/photutils_plot.byn) | The aperture outlines of each aperture's `_to_patch` and `plot` |
| [`crates/driver/library/photutils_polyaperture.byn`](crates/driver/library/photutils_polyaperture.byn) | `PolygonAperture`, from `aperture/polygon.py` |
| [`crates/driver/library/photutils_clipping.byn`](crates/driver/library/photutils_clipping.byn) | The exact overlap of a polygon and a pixel, from `geometry/_polygon_overlap.pyx` |
| [`crates/driver/library/photutils_polygon.byn`](crates/driver/library/photutils_polygon.byn) | The subpixel overlap of a polygon and a pixel, from `geometry/_polygon_overlap.pyx`, and the polygon checks of `aperture/polygon.py` |
| [`crates/driver/library/photutils_profile.byn`](crates/driver/library/photutils_profile.byn) | `ProfileBase`'s checks, photometry and normalization, from `profiles/core.py`, and `_calc_ee` and `_calc_size`, from `profiles/curve_of_growth.py` |
| [`crates/driver/library/photutils_psf_airy.byn`](crates/driver/library/photutils_psf_airy.byn) | `AiryDiskPSF` and `AiryDiskPRF`, from `psf/functional_models.py` |
| [`crates/driver/library/photutils_psf_engine.byn`](crates/driver/library/photutils_psf_engine.byn) | The cutouts, errors and residual sums of `PSFPhotometry`, from `psf/_components.py` and `psf/photometry.py` |
| [`crates/driver/library/photutils_psf_files.byn`](crates/driver/library/photutils_psf_files.byn) | `stdpsf_reader` and `webbpsf_reader`, from `psf/model_io.py` |
| [`crates/driver/library/photutils_psf_flags.byn`](crates/driver/library/photutils_psf_flags.byn) | The quality flags and `decode_psf_flags`, from `psf/flags.py` |
| [`crates/driver/library/photutils_psf_gaussian.byn`](crates/driver/library/photutils_psf_gaussian.byn) | `GaussianPSF` and `CircularGaussianPSF`, from `psf/functional_models.py` |
| [`crates/driver/library/photutils_psf_gaussian_prf.byn`](crates/driver/library/photutils_psf_gaussian_prf.byn) | `GaussianPRF`, `CircularGaussianPRF` and `CircularGaussianSigmaPRF`, from `psf/functional_models.py` |
| [`crates/driver/library/photutils_psf_gridded.byn`](crates/driver/library/photutils_psf_gridded.byn) | `GriddedPSFModel`, from `psf/gridded_models.py` |
| [`crates/driver/library/photutils_psf_groupers.byn`](crates/driver/library/photutils_psf_groupers.byn) | `SourceGrouper` and `SourceGroups`, from `psf/groupers.py` |
| [`crates/driver/library/photutils_psf_image.byn`](crates/driver/library/photutils_psf_image.byn) | `ImagePSF`, from `psf/image_models.py` |
| [`crates/driver/library/photutils_psf_iterative.byn`](crates/driver/library/photutils_psf_iterative.byn) | `IterativePSFPhotometry`, from `psf/iterative.py` |
| [`crates/driver/library/photutils_psf_moffat.byn`](crates/driver/library/photutils_psf_moffat.byn) | `MoffatPSF` and `MoffatPRF`, from `psf/functional_models.py` |
| [`crates/driver/library/photutils_psf_normal.byn`](crates/driver/library/photutils_psf_normal.byn) | The Gaussians averaged over a pixel and their derivatives, from `psf/functional_models.py` |
| [`crates/driver/library/photutils_psf_photometry.byn`](crates/driver/library/photutils_psf_photometry.byn) | `PSFPhotometry`, from `psf/photometry.py` |
| [`crates/driver/library/photutils_psf_profile.byn`](crates/driver/library/photutils_psf_profile.byn) | The quadrature over a pixel and the bounding boxes, from `psf/functional_models.py` |
| [`crates/driver/library/photutils_psf_render.byn`](crates/driver/library/photutils_psf_render.byn) | The model images, from `psf/_components.py` |
| [`crates/driver/library/photutils_psf_results.byn`](crates/driver/library/photutils_psf_results.byn) | What a run keeps and reads back, from `psf/photometry.py` |
| [`crates/driver/library/photutils_psf_shapes.byn`](crates/driver/library/photutils_psf_shapes.byn) | The shapes of the Gaussian, Moffat and Airy models and their derivatives, from `psf/functional_models.py` |
| [`crates/driver/library/photutils_psf_simulation.byn`](crates/driver/library/photutils_psf_simulation.byn) | `make_psf_model_image`, from `psf/simulation.py` |
| [`crates/driver/library/photutils_psf_solve.byn`](crates/driver/library/photutils_psf_solve.byn) | The fit of a group of stars, `PSFFitter` and the flat group model, from `psf/_components.py` |
| [`crates/driver/library/photutils_psf_spline.byn`](crates/driver/library/photutils_psf_spline.byn) | `bispline_sum` and `bispline_sum_deriv`, from `psf/_bispline.pyx` |
| [`crates/driver/library/photutils_psf_start.byn`](crates/driver/library/photutils_psf_start.byn) | The first places, sky and fluxes, from `psf/_components.py` |
| [`crates/driver/library/photutils_psf_table.byn`](crates/driver/library/photutils_psf_table.byn) | The table and its flags, from `psf/_components.py` |
| [`crates/driver/library/photutils_psf_utils.byn`](crates/driver/library/photutils_psf_utils.byn) | `fit_2dgaussian` and `fit_fwhm`, from `psf/utils.py` |
| [`crates/driver/library/photutils_radial.byn`](crates/driver/library/photutils_radial.byn) | `RadialProfile` and `_data_profile`, from `profiles/radial_profile.py` |
| [`crates/driver/library/photutils_rectangle.byn`](crates/driver/library/photutils_rectangle.byn) | The exact and subpixel overlap of a turned rectangle and a pixel |
| [`crates/driver/library/photutils_regular.byn`](crates/driver/library/photutils_regular.byn) | Regular polygons and their measures, and circles, ellipses and rectangles as polygons, from `aperture/polygon.py`, `circle.py`, `ellipse.py` and `rectangle.py` |
| [`crates/driver/library/photutils_results.byn`](crates/driver/library/photutils_results.byn) | `AperturePhotometry` and `decode_aperture_flags`, from `aperture/photometry.py` and `aperture/flags.py` |
| [`crates/driver/library/photutils_segmedit.byn`](crates/driver/library/photutils_segmedit.byn) | The renumbering and keeping of `SegmentationImage`'s edits and `make_source_mask`'s growing of the mask, from `segmentation/core.py` |
| [`crates/driver/library/photutils_segment.byn`](crates/driver/library/photutils_segment.byn) | `Segment`, from `segmentation/core.py` |
| [`crates/driver/library/photutils_segmimage.byn`](crates/driver/library/photutils_segmimage.byn) | `SegmentationImage`, from `segmentation/core.py` |
| [`crates/driver/library/photutils_segmkernel.byn`](crates/driver/library/photutils_segmkernel.byn) | `make_2dgaussian_kernel`, from `segmentation/utils.py` |
| [`crates/driver/library/photutils_segmplot.byn`](crates/driver/library/photutils_segmplot.byn) | The patches and random colour table of `SegmentationImage`, from `segmentation/core.py` |
| [`crates/driver/library/photutils_segmrecord.byn`](crates/driver/library/photutils_segmrecord.byn) | The deblending record of `SegmentationImage` and `_remap_deblend_label_map`, `_remap_flags_map` and `_make_flags_map`, from `segmentation/core.py` and `segmentation/deblend.py` |
| [`crates/driver/library/photutils_shapes.byn`](crates/driver/library/photutils_shapes.byn) | The circular apertures and annuli |
| [`crates/driver/library/photutils_skyapertures.byn`](crates/driver/library/photutils_skyapertures.byn) | The circular and elliptical sky apertures and their `to_pixel`, from `aperture/circle.py` and `aperture/ellipse.py` |
| [`crates/driver/library/photutils_skypills.byn`](crates/driver/library/photutils_skypills.byn) | The sky pill apertures and annuli, from 3.2.0's `aperture/pill.py` |
| [`crates/driver/library/photutils_skypolygon.byn`](crates/driver/library/photutils_skypolygon.byn) | `SkyPolygonAperture` and `PolygonAperture.to_sky` of `aperture/polygon.py` |
| [`crates/driver/library/photutils_skystats.byn`](crates/driver/library/photutils_skystats.byn) | `pixel_to_sky_covariance` and `sky_orientation_from_covariance`, from `utils/_moments.py`, and the sky centroids of `aperture/stats.py` |
| [`crates/driver/library/photutils_skywcs.byn`](crates/driver/library/photutils_skywcs.byn) | The Jacobians, mean scales, shape carrying and frame rotation of `utils/_wcs_helpers.py` |
| [`crates/driver/library/photutils_starfinder.byn`](crates/driver/library/photutils_starfinder.byn) | `StarFinder`, its kernel's preparation and its catalog's filters, from `detection/starfinder.py` |
| [`crates/driver/library/photutils_starkernel.byn`](crates/driver/library/photutils_starkernel.byn) | `_StarFinderKernel`, the cutouts and `StarFinderBase._find_stars`, from `detection/core.py` and `utils/cutouts.py` |
| [`crates/driver/library/photutils_symmetry.byn`](crates/driver/library/photutils_symmetry.byn) | `centroid_symmetry`, `_asymmetry`, `_negative_mean` and `_is_lower_inside`, from `centroids/core.py` |
| [`crates/driver/library/photutils_shepard.byn`](crates/driver/library/photutils_shepard.byn) | `ShepardIDWInterpolator`, from `utils/interpolation.py` |
| [`crates/driver/library/photutils_sizes.byn`](crates/driver/library/photutils_sizes.byn) | The checks of positions, sizes and angles of `aperture/attributes.py` |
| [`crates/driver/library/photutils_skyboxes.byn`](crates/driver/library/photutils_skyboxes.byn) | `SkyRectangularAperture` and `SkyRectangularAnnulus`, from `aperture/rectangle.py` |
| [`crates/driver/library/photutils_skysizes.byn`](crates/driver/library/photutils_skysizes.byn) | The checks and the pixel sizes the sky apertures share, from `aperture/attributes.py` and `aperture/core.py` |
| [`crates/driver/library/photutils_watershed.byn`](crates/driver/library/photutils_watershed.byn) | The heap, `_watershed_core` and `_contrast_core`, from `segmentation/_deblend_watershed.pyx` |
| [`crates/driver/library/photutils_windows.byn`](crates/driver/library/photutils_windows.byn) | The five windows, from `psf_matching/windows.py` |
| [`crates/driver/tests/fixtures/background/`](crates/driver/tests/fixtures/background/) | `Background2D`'s values recorded from Photutils, and the program that checks against them |
| [`crates/driver/tests/fixtures/catalog/`](crates/driver/tests/fixtures/catalog/) | The source catalogs recorded from Photutils, and the programs that check against them and its messages |
| [`crates/driver/tests/fixtures/centroids/`](crates/driver/tests/fixtures/centroids/) | The centroids recorded from Photutils, and the programs that check against them and its messages |
| [`crates/driver/tests/fixtures/depth/`](crates/driver/tests/fixtures/depth/) | The depths and colour tables recorded from Photutils with Baryon's random draws, and the programs that check against them and its messages |
| [`crates/driver/tests/fixtures/detection/`](crates/driver/tests/fixtures/detection/) | The tables of `find_peaks` and the three star finders recorded from Photutils, and the programs that check against them |
| [`crates/driver/tests/fixtures/photutils/`](crates/driver/tests/fixtures/photutils/) | Photutils' public names and values recorded from Photutils, and the programs that check against them |
| [`crates/driver/tests/fixtures/epsf/`](crates/driver/tests/fixtures/epsf/) | The effective PSFs recorded from Photutils, and the programs that check against them and its messages |
| [`crates/driver/tests/fixtures/isophote/`](crates/driver/tests/fixtures/isophote/) | The samples, harmonic fits, image fits, models and centres recorded from Photutils, and the programs that check against them and its messages |
| [`crates/driver/tests/fixtures/model_images/`](crates/driver/tests/fixtures/model_images/) | The simulated images recorded from Photutils, and the programs that check against them and its messages |
| [`crates/driver/tests/fixtures/polygons/`](crates/driver/tests/fixtures/polygons/) | The polygon apertures recorded from Photutils, and the programs that check against them and its messages |
| [`crates/driver/tests/fixtures/profiles/`](crates/driver/tests/fixtures/profiles/) | The radial profiles and curves of growth recorded from Photutils, and the programs that check against them and its messages |
| [`crates/driver/tests/fixtures/psf_images/`](crates/driver/tests/fixtures/psf_images/) | The image-based PSF models recorded from Photutils, seven of its own test FITS files (`psf/tests/data/`), and the programs that check against them and its messages |
| [`crates/driver/tests/fixtures/psf_matching/`](crates/driver/tests/fixtures/psf_matching/) | The windows, kernels and resized PSFs recorded from Photutils, and the programs that check against them and its messages |
| [`crates/driver/tests/fixtures/psf_models/`](crates/driver/tests/fixtures/psf_models/) | The functional PSF models recorded from Photutils, and the program that checks against them |
| [`crates/driver/tests/fixtures/segment_images/`](crates/driver/tests/fixtures/segment_images/) | The pixels, ticks and labels of label images drawn by Photutils with matplotlib, and the programs that check against them |
| [`crates/driver/tests/fixtures/segmentation/`](crates/driver/tests/fixtures/segmentation/) | The thresholds, segmentation images, deblended images, kernels, finder results and segmentation-masked photometry recorded from Photutils, and the programs that check against them and its messages |
| [`crates/driver/tests/fixtures/pills/`](crates/driver/tests/fixtures/pills/) | The pills' sums, weights and messages recorded from Photutils, and the programs that check against them |
| [`crates/driver/tests/fixtures/simulation/`](crates/driver/tests/fixtures/simulation/) | The simulated sources, noise, images and messages recorded from Photutils, and the programs that check against them |
| [`crates/driver/tests/fixtures/sky_apertures/`](crates/driver/tests/fixtures/sky_apertures/) | The sky apertures carried through 40 systems, circles as ellipses too, and the photometry, the polygons, the catalogs and the pixel areas through 20 of them recorded from Photutils, and the programs that check against them and its messages |
| [`crates/driver/tests/fixtures/utils/`](crates/driver/tests/fixtures/utils/) | The Gini coefficients, one-source properties, total errors, footprints, cutouts and interpolations recorded from Photutils, and the programs that check against them and its messages |
| [`crates/driver/library/photutils_aperstats_results.byn`](crates/driver/library/photutils_aperstats_results.byn) | The measurements of `ApertureStats` and their properties |
| [`crates/driver/library/photutils_apflags.byn`](crates/driver/library/photutils_apflags.byn) | The names of the photometry flags, `decode_aperture_flags` |
| [`crates/driver/library/photutils_boxfracs.byn`](crates/driver/library/photutils_boxfracs.byn) | The fractions of a whole box of pixels inside an aperture |
| [`crates/driver/library/photutils_catalog_core.byn`](crates/driver/library/photutils_catalog_core.byn) | `SourceCatalog`'s measurements and the first half of its properties |
| [`crates/driver/library/photutils_catalog_values.byn`](crates/driver/library/photutils_catalog_values.byn) | The second half of `SourceCatalog`'s properties |
| [`crates/driver/library/photutils_catselect.byn`](crates/driver/library/photutils_catselect.byn) | `SourceCatalog.select_labels` |
| [`crates/driver/library/photutils_epsf_warnings.byn`](crates/driver/library/photutils_epsf_warnings.byn) | The warnings of `EPSFBuilder`, with Photutils' messages |
| [`crates/driver/library/photutils_exceptions.byn`](crates/driver/library/photutils_exceptions.byn) | The warning categories of `utils/exceptions.py` |
| [`crates/driver/library/photutils_peaksky.byn`](crates/driver/library/photutils_peaksky.byn) | `find_peaks` with a position on the sky, from `detection/peakfinder.py` |
| [`crates/driver/library/photutils_profile_plots.byn`](crates/driver/library/photutils_profile_plots.byn) | The plots of `profiles/core.py` |
| [`crates/driver/library/photutils_psf_plots.byn`](crates/driver/library/photutils_psf_plots.byn) | `SourceGroups.plot`, `plot_grid` and `EPSFBuildResults`' plots |
| [`crates/driver/library/photutils_psf_stdpsf.byn`](crates/driver/library/photutils_psf_stdpsf.byn) | `STDPSFGrid` |
| [`crates/driver/library/photutils_radial_fits.byn`](crates/driver/library/photutils_radial_fits.byn) | The Gaussian and Moffat fits of `profiles/radial_profile.py` |
| [`crates/driver/library/photutils_segmregions.byn`](crates/driver/library/photutils_segmregions.byn) | `SegmentationImage.to_regions`, from `_shapely_polygon_to_region` |
| [`crates/driver/library/photutils_shown.byn`](crates/driver/library/photutils_shown.byn) | The text of Photutils' `str` and `repr` |
| [`crates/driver/library/photutils_sums.byn`](crates/driver/library/photutils_sums.byn) | The weighted sums of `aperture/_batch_photometry.pyx` |

```text
Copyright (c) 2011-2026, Photutils Developers
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

1. Redistributions of source code must retain the above copyright
   notice, this list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright
   notice, this list of conditions and the following disclaimer in the
   documentation and/or other materials provided with the distribution.

3. Neither the name of the copyright holder nor the names of its
   contributors may be used to endorse or promote products derived from
   this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
HOLDER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

## ccdproc

The steps of a camera frame's reduction, the combining of frames, the cosmic rays found by a median
and the mask of bad pixels, ported from `core.py` and `combiner.py` of ccdproc 2.5.1 for `ccdproc`
(roadmap 4.2.15.8), under ccdproc's BSD 3-clause license.

| File | Holds |
| --- | --- |
| [`crates/driver/library/ccdproc_steps.byn`](crates/driver/library/ccdproc_steps.byn), [`ccdproc_section.byn`](crates/driver/library/ccdproc_section.byn) | The steps, and the sections of a FITS header |
| [`crates/driver/library/ccdproc_combiner.byn`](crates/driver/library/ccdproc_combiner.byn), [`ccdproc_combine.byn`](crates/driver/library/ccdproc_combine.byn), [`ccdproc_pixels.byn`](crates/driver/library/ccdproc_pixels.byn) | `Combiner` and `combine` |
| [`crates/driver/library/ccdproc_cosmic.byn`](crates/driver/library/ccdproc_cosmic.byn) | `cosmicray_lacosmic`, `cosmicray_median` and `ccdmask` |

```text
Copyright (c) 2011-2025, Astropy-ccdproc Developers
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

## astroscrappy

L.A.Cosmic, which finds the cosmic rays of one frame, ported from `astroscrappy.pyx` and `utils/` of
astroscrappy 1.3.0 for `ccdproc.cosmicray_lacosmic` (roadmap 4.2.15.8), under astroscrappy's BSD
3-clause license, in
[`crates/driver/library/ccdproc_lacosmic.byn`](crates/driver/library/ccdproc_lacosmic.byn).
L.A.Cosmic is Pieter van Dokkum's, and astroscrappy was first adapted from Malte Tewes's `cosmics.py`.

```text
Copyright (c) 2015-2018, Curtis McCully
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

## AstroPy's regions

`regions` (roadmap 4.7.35) follows the `regions` package 0.13 of the AstroPy project in reading and
writing DS9 region files, warnings and error messages included, and Photutils 3.1.1 in turning the
shapes into apertures. The recorded apertures were made by both. The notice below is `regions`',
and Photutils' is [above](#photutils).

| File | Holds |
| --- | --- |
| [`crates/driver/library/regions.byn`](crates/driver/library/regions.byn) | `Regions`, from `core/regions.py` |
| [`crates/driver/library/regions_ds9_lines.byn`](crates/driver/library/regions_ds9_lines.byn) | The statements of a file and their settings, from `io/ds9/read.py` |
| [`crates/driver/library/regions_ds9_read.byn`](crates/driver/library/regions_ds9_read.byn) | The frames, shapes and warnings of a file, from `io/ds9/read.py` |
| [`crates/driver/library/regions_ds9_shapes.byn`](crates/driver/library/regions_ds9_shapes.byn) | Each shape's numbers and units, from `io/ds9/read.py`, and its aperture, from Photutils' `aperture/region_converters.py` |
| [`crates/driver/library/regions_ds9_write.byn`](crates/driver/library/regions_ds9_write.byn) | The text of a file, from `io/ds9/write.py` |

```text
Copyright (c) 2015-2026, Regions Developers
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

1. Redistributions of source code must retain the above copyright
   notice, this list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright
   notice, this list of conditions and the following disclaimer in the
   documentation and/or other materials provided with the distribution.

3. Neither the name of the copyright holder nor the names of its
   contributors may be used to endorse or promote products derived from
   this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
HOLDER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

## NumPy

Photutils-Baryon repeats some of NumPy 2.5's own arithmetic step for step where Photutils calls
it, so that its results round as Photutils' do: the pairwise summation of
`numpy/_core/src/umath/loops_utils.h.src` and the NaN-ignoring statistics of
`numpy/lib/_nanfunctions_impl.py`. The `random` module's `default_rng` repeats NumPy's
random number generation in the same way (roadmap 1.14.31), whose parts have licenses of their own,
in [NumPy's random numbers](#numpys-random-numbers). NumPy is under the BSD 3-clause license below.

| File | Holds |
| --- | --- |
| [`crates/driver/library/astrobaryon_stats_nan.byn`](crates/driver/library/astrobaryon_stats_nan.byn) | NumPy's `nansum`, `nanmean`, `nanmedian` and `nanstd`, which AstroPy's clipping calls |
| [`crates/driver/library/photutils_calc.byn`](crates/driver/library/photutils_calc.byn) | NumPy's `nanmean`, `nanmedian` and `nanstd`, which Photutils' estimators call |
| [`crates/driver/library/photutils_polygon.byn`](crates/driver/library/photutils_polygon.byn) | NumPy's pairwise `sum`, which Photutils' polygon overlap calls |
| [`crates/driver/library/arrays_grids.byn`](crates/driver/library/arrays_grids.byn) | `interp`, NumPy's C loop step for step, and `indices` and `meshgrid` |
| [`crates/runtime/src/files/npy.rs`](crates/runtime/src/files/npy.rs) | The header of an `.npy` file, laid out as `numpy/lib/format.py` lays it out |
| [`crates/runtime/src/print_array.rs`](crates/runtime/src/print_array.rs) | How an array prints, after `numpy/_core/arrayprint.py`, written by Konrad Hinsen with Jim Hugunin, Perry Greenfield and Travis Oliphant |
| [`crates/runtime/src/sum.rs`](crates/runtime/src/sum.rs) | The pairwise sum |

```text
Copyright (c) 2005-2025, NumPy Developers.
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

    * Redistributions of source code must retain the above copyright
       notice, this list of conditions and the following disclaimer.

    * Redistributions in binary form must reproduce the above
       copyright notice, this list of conditions and the following
       disclaimer in the documentation and/or other materials provided
       with the distribution.

    * Neither the name of the NumPy Developers nor the names of any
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
```

## NumPy's random numbers

The `random` module's `default_rng` (roadmap 1.14.31) repeats NumPy 2.5.5's `numpy.random` step for
step, so that a seed gives the same numbers. `SeedSequence`, the `Generator` methods and their
arguments are by Kevin Sheppard and the NumPy developers, the first after Melissa O'Neill's
`std::seed_seq` alternative; PCG64 is by Melissa O'Neill; the distributions are the NumPy
developers', and their ziggurat method and tables come from Julia.

| File | Holds |
| --- | --- |
| [`crates/driver/library/random.byn`](crates/driver/library/random.byn) | The methods of `Generator`, and their defaults, from `_generator.pyx` |
| [`crates/driver/library/random_checks.byn`](crates/driver/library/random_checks.byn) | The checks of arguments and their messages, from `_common.pyx` |
| [`crates/driver/library/random_choice.byn`](crates/driver/library/random_choice.byn) | `choice`, `permutation` and `shuffle`, from `_generator.pyx` |
| [`crates/driver/library/random_exponential.byn`](crates/driver/library/random_exponential.byn) | The exponential ziggurat and its three tables, from `distributions.c` and `ziggurat_constants.h` |
| [`crates/driver/library/random_normal.byn`](crates/driver/library/random_normal.byn) | The normal ziggurat and its three tables, from the same two files |
| [`crates/driver/library/random_poisson.byn`](crates/driver/library/random_poisson.byn) | The two Poisson samplers and the logarithm of the gamma function, from `distributions.c` |
| [`crates/driver/library/random_seed.byn`](crates/driver/library/random_seed.byn) | How a seed is cut into 32-bit words, from `bit_generator.pyx` |
| [`crates/driver/library/random_stream.byn`](crates/driver/library/random_stream.byn) | `SeedSequence`'s hash, from `bit_generator.pyx`; PCG64, from `pcg64.h`; bounded whole numbers, from `distributions.c` |

`numpy.random`, offered under this license or the NCSA license:

```text
Copyright (c) 2019 Kevin Sheppard. All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice,
   this list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright notice,
   this list of conditions and the following disclaimer in the documentation
   and/or other materials provided with the distribution.

3. Neither the name of the copyright holder nor the names of its contributors
   may be used to endorse or promote products derived from this software
   without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE
LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR
CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF
SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS
INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN
CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE)
ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF
THE POSSIBILITY OF SUCH DAMAGE.
```

`SeedSequence`:

```text
Copyright (c) 2015 Melissa E. O'Neill
Copyright (c) 2019 NumPy Developers

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

PCG64:

```text
PCG Random Number Generation for C.

Copyright 2014 Melissa O'Neill <oneill@pcg-random.org>
Copyright 2015 Robert Kern <robert.kern@gmail.com>

Permission is hereby granted, free of charge, to any person obtaining
a copy of this software and associated documentation files (the "Software"),
to deal in the Software without restriction, including without limitation
the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS
FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR
COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER
IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN
CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
```

The distributions:

```text
Copyright (c) 2005-2017, NumPy Developers.
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

* Redistributions of source code must retain the above copyright
   notice, this list of conditions and the following disclaimer.

* Redistributions in binary form must reproduce the above
   copyright notice, this list of conditions and the following
   disclaimer in the documentation and/or other materials provided
   with the distribution.

* Neither the name of the NumPy Developers nor the names of any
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

The ziggurat methods, from Julia (contributors: https://github.com/JuliaLang/julia/contributors):

```text
Copyright (c) 2009-2019: Jeff Bezanson, Stefan Karpinski, Viral B. Shah,
and other contributors:

https://github.com/JuliaLang/julia/contributors

Permission is hereby granted, free of charge, to any person obtaining
a copy of this software and associated documentation files (the
"Software"), to deal in the Software without restriction, including
without limitation the rights to use, copy, modify, merge, publish,
distribute, sublicense, and/or sell copies of the Software, and to
permit persons to whom the Software is furnished to do so, subject to
the following conditions:

The above copyright notice and this permission notice shall be
included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE
LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION
WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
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
| [`crates/driver/library/astrobaryon_ephemeris_earth.byn`](crates/driver/library/astrobaryon_ephemeris_earth.byn) | AstroPy's Earth values for ERFA from a file or from `epv00` |
| [`crates/driver/library/astrobaryon_frames_bodies.byn`](crates/driver/library/astrobaryon_frames_bodies.byn) | AstroPy's light travel time for a body from a file, in km |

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

## LLVM's C library

The fast steps of the runtime's correctly rounded mathematical functions (roadmap 1.13.25) are
ported to Rust from LLVM's C library, `libc/src/__support/math/` of the
[llvm-project](https://github.com/llvm/llvm-project) repository at commit
`29eda8910b52f2b173a88e28e01dd99a32de0804`, with the polynomial coefficients and tables they use:
`sin.h`, `cos.h`, `tan.h`, `asin.h`, `acos.h`, `atan.h`, `atan2.h`, `exp.h`, `log.h`, `log2.h`,
`log10.h`, `pow.h`, `sinh.h`, `cosh.h`, `tanh.h` and `cbrt.h`, and the headers they include. The
code is changed: it is restructured, serves one rounding mode, and has accurate steps of its own for
most functions. `hypot` is not from there. The ported code is under the Apache License 2.0 with LLVM
exceptions below. The project's older license, which its `LICENSE.TXT` also carries, applies to
contributions made before 2019; none of these files is that old.

| File | Holds |
| --- | --- |
| [`crates/runtime/src/rounded.rs`](crates/runtime/src/rounded.rs) | The functions and Ziv's rounding test |
| [`crates/runtime/src/rounded/trigonometry.rs`](crates/runtime/src/rounded/trigonometry.rs), [`tangent.rs`](crates/runtime/src/rounded/tangent.rs) and [`reduction.rs`](crates/runtime/src/rounded/reduction.rs) | Sine, cosine, tangent and their range reduction |
| [`crates/runtime/src/rounded/arcsine.rs`](crates/runtime/src/rounded/arcsine.rs) and [`arctangent.rs`](crates/runtime/src/rounded/arctangent.rs) | The inverse functions |
| [`crates/runtime/src/rounded/exponential.rs`](crates/runtime/src/rounded/exponential.rs), [`logarithm.rs`](crates/runtime/src/rounded/logarithm.rs), [`power.rs`](crates/runtime/src/rounded/power.rs) and [`hyperbolic.rs`](crates/runtime/src/rounded/hyperbolic.rs) | Exponential, logarithms, powers and hyperbolic functions |
| [`crates/runtime/src/rounded/lanes/steps.rs`](crates/runtime/src/rounded/lanes/steps.rs) | The exponential, sine and cosine of several numbers at once |
| [`crates/runtime/src/rounded/cube_root.rs`](crates/runtime/src/rounded/cube_root.rs) | Cube root |
| [`crates/runtime/src/rounded/sine_tables.rs`](crates/runtime/src/rounded/sine_tables.rs), [`reduction_tables.rs`](crates/runtime/src/rounded/reduction_tables.rs), [`inverse_tables.rs`](crates/runtime/src/rounded/inverse_tables.rs), [`exponential_tables.rs`](crates/runtime/src/rounded/exponential_tables.rs), [`logarithm_tables.rs`](crates/runtime/src/rounded/logarithm_tables.rs) and [`logarithm2_tables.rs`](crates/runtime/src/rounded/logarithm2_tables.rs) | The tables |

```text
==============================================================================
The LLVM Project is under the Apache License v2.0 with LLVM Exceptions:
==============================================================================

                                 Apache License
                           Version 2.0, January 2004
                        http://www.apache.org/licenses/

    TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

    1. Definitions.

      "License" shall mean the terms and conditions for use, reproduction,
      and distribution as defined by Sections 1 through 9 of this document.

      "Licensor" shall mean the copyright owner or entity authorized by
      the copyright owner that is granting the License.

      "Legal Entity" shall mean the union of the acting entity and all
      other entities that control, are controlled by, or are under common
      control with that entity. For the purposes of this definition,
      "control" means (i) the power, direct or indirect, to cause the
      direction or management of such entity, whether by contract or
      otherwise, or (ii) ownership of fifty percent (50%) or more of the
      outstanding shares, or (iii) beneficial ownership of such entity.

      "You" (or "Your") shall mean an individual or Legal Entity
      exercising permissions granted by this License.

      "Source" form shall mean the preferred form for making modifications,
      including but not limited to software source code, documentation
      source, and configuration files.

      "Object" form shall mean any form resulting from mechanical
      transformation or translation of a Source form, including but
      not limited to compiled object code, generated documentation,
      and conversions to other media types.

      "Work" shall mean the work of authorship, whether in Source or
      Object form, made available under the License, as indicated by a
      copyright notice that is included in or attached to the work
      (an example is provided in the Appendix below).

      "Derivative Works" shall mean any work, whether in Source or Object
      form, that is based on (or derived from) the Work and for which the
      editorial revisions, annotations, elaborations, or other modifications
      represent, as a whole, an original work of authorship. For the purposes
      of this License, Derivative Works shall not include works that remain
      separable from, or merely link (or bind by name) to the interfaces of,
      the Work and Derivative Works thereof.

      "Contribution" shall mean any work of authorship, including
      the original version of the Work and any modifications or additions
      to that Work or Derivative Works thereof, that is intentionally
      submitted to Licensor for inclusion in the Work by the copyright owner
      or by an individual or Legal Entity authorized to submit on behalf of
      the copyright owner. For the purposes of this definition, "submitted"
      means any form of electronic, verbal, or written communication sent
      to the Licensor or its representatives, including but not limited to
      communication on electronic mailing lists, source code control systems,
      and issue tracking systems that are managed by, or on behalf of, the
      Licensor for the purpose of discussing and improving the Work, but
      excluding communication that is conspicuously marked or otherwise
      designated in writing by the copyright owner as "Not a Contribution."

      "Contributor" shall mean Licensor and any individual or Legal Entity
      on behalf of whom a Contribution has been received by Licensor and
      subsequently incorporated within the Work.

    2. Grant of Copyright License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      copyright license to reproduce, prepare Derivative Works of,
      publicly display, publicly perform, sublicense, and distribute the
      Work and such Derivative Works in Source or Object form.

    3. Grant of Patent License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      (except as stated in this section) patent license to make, have made,
      use, offer to sell, sell, import, and otherwise transfer the Work,
      where such license applies only to those patent claims licensable
      by such Contributor that are necessarily infringed by their
      Contribution(s) alone or by combination of their Contribution(s)
      with the Work to which such Contribution(s) was submitted. If You
      institute patent litigation against any entity (including a
      cross-claim or counterclaim in a lawsuit) alleging that the Work
      or a Contribution incorporated within the Work constitutes direct
      or contributory patent infringement, then any patent licenses
      granted to You under this License for that Work shall terminate
      as of the date such litigation is filed.

    4. Redistribution. You may reproduce and distribute copies of the
      Work or Derivative Works thereof in any medium, with or without
      modifications, and in Source or Object form, provided that You
      meet the following conditions:

      (a) You must give any other recipients of the Work or
          Derivative Works a copy of this License; and

      (b) You must cause any modified files to carry prominent notices
          stating that You changed the files; and

      (c) You must retain, in the Source form of any Derivative Works
          that You distribute, all copyright, patent, trademark, and
          attribution notices from the Source form of the Work,
          excluding those notices that do not pertain to any part of
          the Derivative Works; and

      (d) If the Work includes a "NOTICE" text file as part of its
          distribution, then any Derivative Works that You distribute must
          include a readable copy of the attribution notices contained
          within such NOTICE file, excluding those notices that do not
          pertain to any part of the Derivative Works, in at least one
          of the following places: within a NOTICE text file distributed
          as part of the Derivative Works; within the Source form or
          documentation, if provided along with the Derivative Works; or,
          within a display generated by the Derivative Works, if and
          wherever such third-party notices normally appear. The contents
          of the NOTICE file are for informational purposes only and
          do not modify the License. You may add Your own attribution
          notices within Derivative Works that You distribute, alongside
          or as an addendum to the NOTICE text from the Work, provided
          that such additional attribution notices cannot be construed
          as modifying the License.

      You may add Your own copyright statement to Your modifications and
      may provide additional or different license terms and conditions
      for use, reproduction, or distribution of Your modifications, or
      for any such Derivative Works as a whole, provided Your use,
      reproduction, and distribution of the Work otherwise complies with
      the conditions stated in this License.

    5. Submission of Contributions. Unless You explicitly state otherwise,
      any Contribution intentionally submitted for inclusion in the Work
      by You to the Licensor shall be under the terms and conditions of
      this License, without any additional terms or conditions.
      Notwithstanding the above, nothing herein shall supersede or modify
      the terms of any separate license agreement you may have executed
      with Licensor regarding such Contributions.

    6. Trademarks. This License does not grant permission to use the trade
      names, trademarks, service marks, or product names of the Licensor,
      except as required for reasonable and customary use in describing the
      origin of the Work and reproducing the content of the NOTICE file.

    7. Disclaimer of Warranty. Unless required by applicable law or
      agreed to in writing, Licensor provides the Work (and each
      Contributor provides its Contributions) on an "AS IS" BASIS,
      WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
      implied, including, without limitation, any warranties or conditions
      of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
      PARTICULAR PURPOSE. You are solely responsible for determining the
      appropriateness of using or redistributing the Work and assume any
      risks associated with Your exercise of permissions under this License.

    8. Limitation of Liability. In no event and under no legal theory,
      whether in tort (including negligence), contract, or otherwise,
      unless required by applicable law (such as deliberate and grossly
      negligent acts) or agreed to in writing, shall any Contributor be
      liable to You for damages, including any direct, indirect, special,
      incidental, or consequential damages of any character arising as a
      result of this License or out of the use or inability to use the
      Work (including but not limited to damages for loss of goodwill,
      work stoppage, computer failure or malfunction, or any and all
      other commercial damages or losses), even if such Contributor
      has been advised of the possibility of such damages.

    9. Accepting Warranty or Additional Liability. While redistributing
      the Work or Derivative Works thereof, You may choose to offer,
      and charge a fee for, acceptance of support, warranty, indemnity,
      or other liability obligations and/or rights consistent with this
      License. However, in accepting such obligations, You may act only
      on Your own behalf and on Your sole responsibility, not on behalf
      of any other Contributor, and only if You agree to indemnify,
      defend, and hold each Contributor harmless for any liability
      incurred by, or claims asserted against, such Contributor by reason
      of your accepting any such warranty or additional liability.

    END OF TERMS AND CONDITIONS

    APPENDIX: How to apply the Apache License to your work.

      To apply the Apache License to your work, attach the following
      boilerplate notice, with the fields enclosed by brackets "[]"
      replaced with your own identifying information. (Don't include
      the brackets!)  The text should be enclosed in the appropriate
      comment syntax for the file format. We also recommend that a
      file or class name and description of purpose be included on the
      same "printed page" as the copyright notice for easier
      identification within third-party archives.

    Copyright [yyyy] [name of copyright owner]

    Licensed under the Apache License, Version 2.0 (the "License");
    you may not use this file except in compliance with the License.
    You may obtain a copy of the License at

       http://www.apache.org/licenses/LICENSE-2.0

    Unless required by applicable law or agreed to in writing, software
    distributed under the License is distributed on an "AS IS" BASIS,
    WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
    See the License for the specific language governing permissions and
    limitations under the License.


---- LLVM Exceptions to the Apache 2.0 License ----

As an exception, if, as a result of your compiling your source code, portions
of this Software are embedded into an Object form of such source code, you
may redistribute such embedded portions in such Object form without complying
with the conditions of Sections 4(a), 4(b) and 4(d) of the License.

In addition, if you combine or link compiled forms of this Software with
software that is licensed under the GPLv2 ("Combined Software") and if a
court of competent jurisdiction determines that the patent provision (Section
3), the indemnity provision (Section 9) or other Section of the License
conflicts with the conditions of the GPLv2, you may retroactively and
prospectively choose to deem waived or otherwise exclude such Section(s) of
the License, but only in their entirety and only with respect to the Combined
Software.

==============================================================================
Software from third parties included in the LLVM Project:
==============================================================================
The LLVM Project contains third party software which is under different license
terms. All such code will be identified clearly using at least one of two
mechanisms:
1) It will be in a separate directory tree with its own `LICENSE.txt` or
   `LICENSE` file at the top containing the specific license and restrictions
   which apply to that software, or
2) It will contain specific license and restriction terms at the top of every
   file.
```

## Pillow

`images` follows Pillow 13.0.0's `src/libImaging/Draw.c` step for step to choose the pixels of a
line, a rectangle and an ellipse (roadmap 4.6.5.4), and of an arc, a chord, a slice of a pie and a
polygon (roadmap 4.8.62), its `ImageDraw.py` for a rectangle with round corners (roadmap 4.8.72)
and the corners of a regular polygon (roadmap 4.8.77),
and its `Paste.c`, `Blend.c`, `Filter.c`, `BoxBlur.c`, `UnsharpMask.c`, `ModeFilter.c` and
`Chops.c`, and `ImageFilter.py`, `ImageOps.py` and `ImageEnhance.py`, for the filters and tools of
its own names (roadmap 4.8.38 and 4.8.39). The steps in which `Image.reduce` and
`Image.alpha_composite` round are those of its `Reduce.c` and `AlphaComposite.c` (roadmap 4.8.59).
The places `Image.rotate` and `Image.transform` read are those of
its `Geometry.c` and `Image.py` (roadmap 4.8.69). How the fields of the IPTC's older form lie one
after another is taken from its `IptcImagePlugin.py` (roadmap 4.8.24.1).
Pillow is under the MIT-CMU license below. Its `UnsharpMask.c` is by Kevin Cazabon, copyright 2003,
who gave it to Pillow's project under the same license in 2009.

| File | Holds |
| --- | --- |
| [`crates/driver/library/images_shapes.byn`](crates/driver/library/images_shapes.byn) | The lines, rectangles, ellipses and the polygon behind a wide line |
| [`crates/driver/library/images_arcs.byn`](crates/driver/library/images_arcs.byn) | The arcs, chords, slices of a pie, the outline of a polygon, the corners of a regular one and the rectangle with round corners |
| [`crates/driver/library/images_paste.byn`](crates/driver/library/images_paste.byn) | A colour filled in through a mask |
| [`crates/driver/library/images_each_sample.byn`](crates/driver/library/images_each_sample.byn) | Two pictures blended, and the sum of `UnsharpMask` |
| [`crates/driver/library/images_matrices.byn`](crates/driver/library/images_matrices.byn) | The weights of the ready-made filters, and the sums with them |
| [`crates/driver/library/images_pillow.byn`](crates/driver/library/images_pillow.byn) | The means of `reduce`, and one picture over another by its alpha |
| [`crates/driver/library/images_between.byn`](crates/driver/library/images_between.byn) | The reading between pixels for `rotate` and `transform` |
| [`crates/driver/library/images_places.byn`](crates/driver/library/images_places.byn) | Where each pixel of `rotate` and `transform` comes from |
| [`crates/driver/library/images_box_passes.byn`](crates/driver/library/images_box_passes.byn) | The box blur, and the Gaussian blur of three |
| [`crates/driver/library/images_windows.byn`](crates/driver/library/images_windows.byn) | What `ModeFilter` counts, in `commonest` |
| [`crates/driver/library/images.ImageFilter.byn`](crates/driver/library/images.ImageFilter.byn) | What each filter does with its settings |
| [`crates/driver/library/images.ImageOps.byn`](crates/driver/library/images.ImageOps.byn) | Each function |
| [`crates/driver/library/images.ImageEnhance.byn`](crates/driver/library/images.ImageEnhance.byn) | The picture each slider starts from |
| [`crates/driver/library/images.ImageChops.byn`](crates/driver/library/images.ImageChops.byn) | Each sum |
| [`crates/driver/library/images_caption_files.byn`](crates/driver/library/images_caption_files.byn) | The steps of `iptc_fields` |

```text
The Python Imaging Library (PIL) is

    Copyright © 1997-2011 by Secret Labs AB
    Copyright © 1995-2011 by Fredrik Lundh and contributors

Pillow is the friendly PIL fork. It is

    Copyright © 2010 by Jeffrey 'Alex' Clark and contributors

Like PIL, Pillow is licensed under the open source MIT-CMU License:

By obtaining, using, and/or copying this software and/or its associated
documentation, you agree that you have read, understood, and will comply
with the following terms and conditions:

Permission to use, copy, modify and distribute this software and its
documentation for any purpose and without fee is hereby granted,
provided that the above copyright notice appears in all copies, and that
both that copyright notice and this permission notice appear in supporting
documentation, and that the name of Secret Labs AB or the author not be
used in advertising or publicity pertaining to distribution of the software
without specific, written prior permission.

SECRET LABS AB AND THE AUTHOR DISCLAIMS ALL WARRANTIES WITH REGARD TO THIS
SOFTWARE, INCLUDING ALL IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS.
IN NO EVENT SHALL SECRET LABS AB OR THE AUTHOR BE LIABLE FOR ANY SPECIAL,
INDIRECT OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES WHATSOEVER RESULTING FROM
LOSS OF USE, DATA OR PROFITS, WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE
OR OTHER TORTIOUS ACTION, ARISING OUT OF OR IN CONNECTION WITH THE USE OR
PERFORMANCE OF THIS SOFTWARE.
```

## scikit-image

`images.analysis` follows scikit-image 0.26.0 (roadmap 4.8.42, 4.8.43, 4.8.46, 4.8.47, 4.8.49 to
4.8.56, 4.8.67, 4.8.68, 4.8.70, 4.8.73, 4.8.74): the steps of its functions, their settings and its messages. scikit-image is under the BSD licenses below,
whose copyright lines are those its `LICENSE.txt` gives for the files followed. Its `radon` is
based on code of Justin K. Romberg, and its `hessian` was written by Marc Schrijver and D. J. Kroon.

| File | Holds |
| --- | --- |
| [`crates/driver/library/images_analysis_levels.byn`](crates/driver/library/images_analysis_levels.byn) | Histograms, equalising, stretching, gamma, log and sigmoid curves, and grey from colour |
| [`crates/driver/library/images_analysis_thresholds.byn`](crates/driver/library/images_analysis_thresholds.byn) | The thresholds |
| [`crates/driver/library/images_analysis_edges.byn`](crates/driver/library/images_analysis_edges.byn) | `gaussian`, `difference_of_gaussians`, the edge filters and `canny` |
| [`crates/driver/library/images_analysis_morphology.byn`](crates/driver/library/images_analysis_morphology.byn) | Footprints, erosion, dilation and what is made of them |
| [`crates/driver/library/images_analysis_lab.byn`](crates/driver/library/images_analysis_lab.byn) | `rgb2lab` and `lab2rgb` |
| [`crates/driver/library/images_analysis_labels.byn`](crates/driver/library/images_analysis_labels.byn) | Labels, borders, small objects, `expand_labels` and `find_boundaries` |
| [`crates/driver/library/images_analysis_regions.byn`](crates/driver/library/images_analysis_regions.byn) | `regionprops`, `regionprops_table` and the properties |
| [`crates/driver/library/images_analysis_hull.byn`](crates/driver/library/images_analysis_hull.byn) | The convex hull that `area_convex` counts and `convex_hull_image` fills |
| [`crates/driver/library/images_analysis_patches.byn`](crates/driver/library/images_analysis_patches.byn) | `denoise_nl_means` |
| [`crates/driver/library/images_analysis_peaks.byn`](crates/driver/library/images_analysis_peaks.byn) | `peak_local_max` |
| [`crates/driver/library/images_analysis_contours.byn`](crates/driver/library/images_analysis_contours.byn) | `find_contours` |
| [`crates/driver/library/images_analysis_background.byn`](crates/driver/library/images_analysis_background.byn) | `rolling_ball` and its kernels |
| [`crates/driver/library/images_analysis_blobs.byn`](crates/driver/library/images_analysis_blobs.byn) | `blob_log`, `blob_dog` and `blob_doh` |
| [`crates/driver/library/images_analysis_colors.byn`](crates/driver/library/images_analysis_colors.byn) | `label2rgb` and `mark_boundaries` |
| [`crates/driver/library/images_analysis_fits.byn`](crates/driver/library/images_analysis_fits.byn) | `ransac`, `LineModelND` and `CircleModel` |
| [`crates/driver/library/images_analysis_hog.byn`](crates/driver/library/images_analysis_hog.byn) | `hog` |
| [`crates/driver/library/images_analysis_hough.byn`](crates/driver/library/images_analysis_hough.byn) | The Hough transforms, their peaks and `circle_perimeter` |
| [`crates/driver/library/images_analysis_segments.byn`](crates/driver/library/images_analysis_segments.byn) | `probabilistic_hough_line` |
| [`crates/driver/library/images_analysis_corners.byn`](crates/driver/library/images_analysis_corners.byn) | `structure_tensor`, `corner_harris` and `corner_peaks` |
| [`crates/driver/library/images_analysis_contrast.byn`](crates/driver/library/images_analysis_contrast.byn) | `equalize_adapthist` and `match_histograms` |
| [`crates/driver/library/images_analysis_polar.byn`](crates/driver/library/images_analysis_polar.byn) | `warp_polar` |
| [`crates/driver/library/images_analysis_rebuild.byn`](crates/driver/library/images_analysis_rebuild.byn) | The settings and messages of `reconstruction`; its method is our own, after the paper it names |
| [`crates/driver/library/images_analysis_registration.byn`](crates/driver/library/images_analysis_registration.byn) | `phase_cross_correlation` and `estimate_transform` |
| [`crates/driver/library/images_analysis_metrics.byn`](crates/driver/library/images_analysis_metrics.byn) | How far apart two pictures are, and `structural_similarity` |
| [`crates/driver/library/images_analysis_models.byn`](crates/driver/library/images_analysis_models.byn) | `rgb2hsv`, `hsv2rgb`, `gray2rgb` and `invert` |
| [`crates/driver/library/images_analysis_multilevel.byn`](crates/driver/library/images_analysis_multilevel.byn) | `threshold_multiotsu` and `threshold_minimum` |
| [`crates/driver/library/images_analysis_noise.byn`](crates/driver/library/images_analysis_noise.byn) | `random_noise` and `denoise_tv_chambolle` |
| [`crates/driver/library/images_analysis_sampling.byn`](crates/driver/library/images_analysis_sampling.byn) | The interpolation of `warp` |
| [`crates/driver/library/images_analysis_skeleton.byn`](crates/driver/library/images_analysis_skeleton.byn) | `skeletonize`, with its table |
| [`crates/driver/library/images_analysis_superpixels.byn`](crates/driver/library/images_analysis_superpixels.byn) | `slic` |
| [`crates/driver/library/images_analysis_template.byn`](crates/driver/library/images_analysis_template.byn) | The settings and messages of `match_template`; its sums are our own |
| [`crates/driver/library/images_analysis_texture.byn`](crates/driver/library/images_analysis_texture.byn) | `graycomatrix`, `graycoprops` and `local_binary_pattern` |
| [`crates/driver/library/images_analysis_warps.byn`](crates/driver/library/images_analysis_warps.byn) | Transforms, `warp`, `rotate`, `resize` and `rescale` |
| [`crates/driver/library/images_analysis_wavelets.byn`](crates/driver/library/images_analysis_wavelets.byn) | `denoise_wavelet` and `estimate_sigma` |
| [`crates/driver/library/images_analysis_deblur.byn`](crates/driver/library/images_analysis_deblur.byn) | `richardson_lucy` |
| [`crates/driver/library/images_analysis_moments.byn`](crates/driver/library/images_analysis_moments.byn) | `centroid` and the moments |
| [`crates/driver/library/images_analysis_outline.byn`](crates/driver/library/images_analysis_outline.byn) | `perimeter`, `perimeter_crofton`, `euler_number` and `profile_line` |
| [`crates/driver/library/images_analysis_tomography.byn`](crates/driver/library/images_analysis_tomography.byn) | `radon` and `iradon` |
| [`crates/driver/library/images_analysis_active.byn`](crates/driver/library/images_analysis_active.byn) | `chan_vese` |
| [`crates/driver/library/images_analysis_flood.byn`](crates/driver/library/images_analysis_flood.byn) | `flood`, `flood_fill`, `relabel_sequential` and `join_segmentations` |
| [`crates/driver/library/images_analysis_trees.byn`](crates/driver/library/images_analysis_trees.byn) | `felzenszwalb` |
| [`crates/driver/library/images_analysis_ridges.byn`](crates/driver/library/images_analysis_ridges.byn) | `sato`, `frangi`, `meijering` and `hessian` |
| [`crates/driver/library/images_analysis_thinning.byn`](crates/driver/library/images_analysis_thinning.byn) | `thin` and `medial_axis` |
| [`crates/driver/library/images_analysis_agreement.byn`](crates/driver/library/images_analysis_agreement.byn) | `adapted_rand_error`, `variation_of_information`, `normalized_mutual_information`, `shannon_entropy` and `blur_effect` |
| [`crates/driver/library/images_analysis_blocks.byn`](crates/driver/library/images_analysis_blocks.byn) | `integral_image` and `downscale_local_mean` |
| [`crates/driver/library/images_analysis_extrema.byn`](crates/driver/library/images_analysis_extrema.byn) | `local_maxima`, `local_minima`, `h_maxima` and `h_minima` |
| [`crates/driver/library/images_analysis_overlap.byn`](crates/driver/library/images_analysis_overlap.byn) | `pearson_corr_coeff`, `manders_coloc_coeff`, `manders_overlap_coeff`, `intersection_coeff` and `hausdorff_distance` |

```text
Files: *
Copyright: 2009-2022 the scikit-image team
License: BSD-3-Clause

Files: skimage/feature/_canny.py
       skimage/filters/edges.py
       skimage/morphology/_skeletonize.py
       skimage/segmentation/_watershed.py
Copyright: 2003-2009 Massachusetts Institute of Technology
           2009-2011 Broad Institute
           2003 Lee Kamentsky
           2003-2005 Peter J. Verveer
License: BSD-3-Clause

Files: skimage/filters/thresholding.py
Copyright: 2009-2015 Board of Regents of the University of
           Wisconsin-Madison, Broad Institute of MIT and Harvard,
           and Max Planck Institute of Molecular Cell Biology and
           Genetics
           2009 Zachary Pincus
           2009 Almar Klein
License: BSD-2-Clause

File: skimage/morphology/grayreconstruct.py
Copyright: 2003-2009 Massachusetts Institute of Technology
           2009-2011 Broad Institute
           2003 Lee Kamentsky
License: BSD-3-Clause

File: skimage/segmentation/_expand_labels.py
Copyright: 2020 Broad Institute
           2020 CellProfiler team
License: BSD-3-Clause

File: skimage/exposure/_adapthist.py
Copyright: 1994 Karel Zuiderveld
License: BSD-3-Clause

License: BSD-2-Clause

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions
are met:
1. Redistributions of source code must retain the above copyright
   notice, this list of conditions and the following disclaimer.
2. Redistributions in binary form must reproduce the above copyright
   notice, this list of conditions and the following disclaimer in the
   documentation and/or other materials provided with the distribution.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
``AS IS'' AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE HOLDERS OR
CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL,
EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO,
PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR
PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF
LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING
NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.

License: BSD-3-Clause

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions
are met:
1. Redistributions of source code must retain the above copyright
   notice, this list of conditions and the following disclaimer.
2. Redistributions in binary form must reproduce the above copyright
   notice, this list of conditions and the following disclaimer in the
   documentation and/or other materials provided with the distribution.
3. Neither the name of the University nor the names of its contributors
   may be used to endorse or promote products derived from this software
   without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
``AS IS'' AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE HOLDERS OR
CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL,
EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO,
PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR
PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF
LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING
NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

scikit-image's `phase_cross_correlation` is a port of Manuel Guizar's `dftregistration`, number 18401
of the MathWorks File Exchange. The licence file of version 1.1.0 there says:

```text
Copyright (c) 2016, Manuel Guizar Sicairos, James R. Fienup, University of Rochester
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions
are met:
1. Redistributions of source code must retain the above copyright
   notice, this list of conditions and the following disclaimer.
2. Redistributions in binary form must reproduce the above copyright
   notice, this list of conditions and the following disclaimer in the
   documentation and/or other materials provided with the distribution.
3. Neither the name of the University of Rochester nor the names of its
   contributors may be used to endorse or promote products derived from
   this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
``AS IS'' AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE HOLDERS OR
CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL,
EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO,
PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR
PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF
LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING
NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

## PyWavelets

The wavelet transform in [`crates/driver/library/images_analysis_wavelets.byn`](crates/driver/library/images_analysis_wavelets.byn)
(roadmap 4.8.51) follows PyWavelets: the numbers of its filters, how it mirrors an edge and the order
of its sums. Its license is:

```text
Copyright (c) 2006-2012 Filip Wasilewski <http://en.ig.ma/>
Copyright (c) 2012-     The PyWavelets Developers <https://github.com/PyWavelets/pywt>

Permission is hereby granted, free of charge, to any person obtaining a copy of
this software and associated documentation files (the "Software"), to deal in
the Software without restriction, including without limitation the rights to
use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies
of the Software, and to permit persons to whom the Software is furnished to do
so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## PngSuite

24 of the PNG test images of Willem van Schaik's PngSuite, as libpng ships them in
`contrib/pngsuite`, which test the PNG decoder (roadmap 4.6.3.1). None is compiled into Baryon or
packed into a release. Their notice is:

```text
Copyright (c) Willem van Schaik, 1999, 2011, 2012
Two images (ftbbn0g01.png and ftbbn0g02.png) are by Glenn Randers-Pehrson, 2012

Permission to use, copy, modify, and distribute these images for any
purpose and without fee is hereby granted.
```

| File | Holds |
| --- | --- |
| [`crates/driver/tests/fixtures/png/suite/`](crates/driver/tests/fixtures/png/README.md) | The images |
| [`crates/driver/tests/fixtures/png/images.txt`](crates/driver/tests/fixtures/png/images.txt) | The same images in hexadecimal, beside Baryon's own |

## LAPACK

The files below solve linear systems, factor matrices and find eigenvalues by the steps of LAPACK's
routines, some ported operation for operation, so that results round as NumPy's and SciPy's do. A
routine's name without its first letter, as in `getf2`, stands for its real and complex forms.
LAPACK is under a modified BSD license, whose text, from the `LICENSE` file of LAPACK 3.12.1, is:

```text
Copyright (c) 1992-2023 The University of Tennessee and The University
                        of Tennessee Research Foundation.  All rights
                        reserved.
Copyright (c) 2000-2023 The University of California Berkeley. All
                        rights reserved.
Copyright (c) 2006-2023 The University of Colorado Denver.  All rights
                        reserved.

$COPYRIGHT$

Additional copyrights may follow

$HEADER$

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

- Redistributions of source code must retain the above copyright
  notice, this list of conditions and the following disclaimer.

- Redistributions in binary form must reproduce the above copyright
  notice, this list of conditions and the following disclaimer listed
  in this license in the documentation and/or other materials
  provided with the distribution.

- Neither the name of the copyright holders nor the names of its
  contributors may be used to endorse or promote products derived from
  this software without specific prior written permission.

The copyright holders provide no reassurances that the source code
provided does not infringe any patent, copyright, or any other
intellectual property rights of third parties.  The copyright holders
disclaim any liability to any recipient for claims brought against
recipient by any third party for infringement of that parties
intellectual property rights.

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
| [`crates/driver/library/linalg_banded.byn`](crates/driver/library/linalg_banded.byn) | `gbtf2` and `gtsv` |
| [`crates/driver/library/linalg_blocks.byn`](crates/driver/library/linalg_blocks.byn) | `getf2` and `potf2` |
| [`crates/driver/library/linalg_common.byn`](crates/driver/library/linalg_common.byn) | The bound at which `larfg` rescales, and the scaling of LAPACK's drivers |
| [`crates/driver/library/linalg_complex.byn`](crates/driver/library/linalg_complex.byn) | `zgetrf`'s order, `zpotf2`, `zgeqr2`, `zung2r`, `zlarf` and `dznrm2` |
| [`crates/driver/library/linalg_eig.byn`](crates/driver/library/linalg_eig.byn) | The permutations of `gebal` |
| [`crates/driver/library/linalg_eigh_tridiagonal.byn`](crates/driver/library/linalg_eigh_tridiagonal.byn) | `stebz` and `stein` |
| [`crates/driver/library/linalg_factor.byn`](crates/driver/library/linalg_factor.byn) | `getf2`, `getrs`, `gesv` and `potf2` |
| [`crates/driver/library/linalg_qr.byn`](crates/driver/library/linalg_qr.byn) | `geqr2`, `org2r`, `larf` and `larft` |
| [`crates/driver/library/linalg_schur.byn`](crates/driver/library/linalg_schur.byn) | The tests of `lahqr` and `dlaln2` for a small entry |
| [`crates/driver/library/linalg_svd.byn`](crates/driver/library/linalg_svd.byn) | The tolerance of `dgesvj` |
| [`crates/driver/library/linalg_symmetric.byn`](crates/driver/library/linalg_symmetric.byn) | The scaling of `syevd`, the steps of `sygvd` and `zlarfg` |
| [`crates/driver/library/linalg_tridiagonal.byn`](crates/driver/library/linalg_tridiagonal.byn) | The iteration limit of `steqr` |
| [`crates/driver/library/integrate_band.byn`](crates/driver/library/integrate_band.byn) | `gbtf2` and `gbtrs` |
| [`crates/driver/library/integrate_oscillatory.byn`](crates/driver/library/integrate_oscillatory.byn) | `dgtsv`, as SciPy's C code repeats it |
| [`crates/driver/library/interpolate_banded.byn`](crates/driver/library/interpolate_banded.byn) | `dgbtf2` and `dgbtrs` |
| [`crates/driver/library/interpolate_cubic.byn`](crates/driver/library/interpolate_cubic.byn) | `gtsv` |
| [`crates/driver/library/interpolate_lsq.byn`](crates/driver/library/interpolate_lsq.byn) | `dpbtf2`, `dpbtrs` and `dlartg` |
| [`crates/driver/library/interpolate_make.byn`](crates/driver/library/interpolate_make.byn) | The use of `gbsv` |
| [`crates/driver/library/interpolate_periodic.byn`](crates/driver/library/interpolate_periodic.byn) | `getf2` and `getrs` |
| [`crates/driver/library/interpolate_smoothing.byn`](crates/driver/library/interpolate_smoothing.byn) | `dpbtf2` |
| [`crates/driver/library/optimize_lbfgsb_blas.byn`](crates/driver/library/optimize_lbfgsb_blas.byn) | `dpotrf` and `dtrtrs` |
| [`crates/driver/library/optimize_lmdif.byn`](crates/driver/library/optimize_lmdif.byn) | `dtrti2` |
| [`crates/driver/library/optimize_nnls.byn`](crates/driver/library/optimize_nnls.byn) | `dlarfgp` |
| [`crates/driver/library/optimize_trf_factor.byn`](crates/driver/library/optimize_trf_factor.byn) | `dgeqr2` |
| [`crates/driver/library/astrobaryon_wcs_scales.byn`](crates/driver/library/astrobaryon_wcs_scales.byn) | The order of the LU factorization behind NumPy's `det` |

## JAMA and EISPACK

Eigenvalues are found by the methods of EISPACK's `balanc`, `orthes`, `ortran`, `hqr2`, `tred2` and
`tql2` as JAMA, a Java matrix package, writes them. JAMA's own statement is:

```text
This software is a cooperative product of The MathWorks and
the National Institute of Standards and Technology (NIST) which has
been released to the public domain. Neither The MathWorks nor NIST assumes
any responsibility whatsoever for its use by other parties, and makes no
guarantees, expressed or implied, about its quality, reliability, or any
other characteristic.
```

| File | Holds |
| --- | --- |
| [`crates/driver/library/linalg_eig.byn`](crates/driver/library/linalg_eig.byn) | `balanc`, `orthes` and `ortran` |
| [`crates/driver/library/linalg_schur.byn`](crates/driver/library/linalg_schur.byn) | `hqr2` |
| [`crates/driver/library/linalg_symmetric.byn`](crates/driver/library/linalg_symmetric.byn) | The use of `tred2` and `tql2` |
| [`crates/driver/library/linalg_tridiagonal.byn`](crates/driver/library/linalg_tridiagonal.byn) | `tred2` and `tql2` |

## The HDF5 library

Baryon writes HDF5 files that match those of the HDF5 library 2.0 byte for byte, so its writer takes
the library's steps: how B-trees split, where object headers, heaps and chunks go, and what happens
to space that is given back. The C files it follows are named below. The reader, the other files
under `crates/runtime/src/files/hdf5/`, follows the published file format specification. The HDF5
library is under a BSD 3-clause license, whose text, from the `LICENSE` file of HDF5 2.0.0, is:

```text
Copyright Notice and License Terms for
HDF5 (Hierarchical Data Format 5) Software Library and Utilities
-----------------------------------------------------------------------------

HDF5 (Hierarchical Data Format 5) Software Library and Utilities
Copyright 2006 by The HDF Group.

NCSA HDF5 (Hierarchical Data Format 5) Software Library and Utilities
Copyright 1998-2006 by The Board of Trustees of the University of Illinois.

All rights reserved.

This software library and utilities is covered by the 3-clause BSD License.

Redistribution and use in source and binary forms, with or without
modification, are permitted for any purpose (including commercial purposes)
provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice,
   this list of conditions, and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright notice,
   this list of conditions, and the following disclaimer in the documentation
   and/or materials provided with the distribution.

3. Neither the name of The HDF Group, the name of the University, nor the
   name of any Contributor may be used to endorse or promote products derived
   from this software without specific prior written permission from
   The HDF Group, the University, or the Contributor, respectively.

DISCLAIMER:
THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
“AS IS” AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO,
THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE
FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS
OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR
TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.

For further details, please refer to the full license text available
at https://opensource.org/licenses/bsd-3-clause

You are under no obligation whatsoever to provide any bug fixes, patches, or
upgrades to the features, functionality or performance of the source code
("Enhancements") to anyone; however, if you choose to make your Enhancements
available either publicly, or directly to The HDF Group, without imposing a
separate written license agreement for such Enhancements, then you hereby
grant the following license: a non-exclusive, royalty-free perpetual license
to install, use, modify, prepare derivative works, incorporate into other
computer software, distribute, and sublicense such enhancements or derivative
works thereof, in binary and source code form.

-----------------------------------------------------------------------------
-----------------------------------------------------------------------------

Contributors:   National Center for Supercomputing Applications (NCSA) at
the University of Illinois, Fortner Software, Unidata Program Center
(netCDF), The Independent JPEG Group (JPEG), Jean-loup Gailly and Mark Adler
(gzip), and Digital Equipment Corporation (DEC).

-----------------------------------------------------------------------------

Portions of HDF5 were developed with support from the Lawrence Berkeley
National Laboratory (LBNL) and the United States Department of Energy
under Prime Contract No. DE-AC02-05CH11231.

-----------------------------------------------------------------------------

Portions of HDF5 were developed with support from Lawrence Livermore
National Laboratory and the United States Department of Energy under
Prime Contract No. DE-AC52-07NA27344.

-----------------------------------------------------------------------------

Portions of HDF5 were developed with support from the University of
California, Lawrence Livermore National Laboratory (UC LLNL).
The following statement applies to those portions of the product and must
be retained in any redistribution of source code, binaries, documentation,
and/or accompanying materials:

   This work was partially produced at the University of California,
   Lawrence Livermore National Laboratory (UC LLNL) under contract
   no. W-7405-ENG-48 (Contract 48) between the U.S. Department of Energy
   (DOE) and The Regents of the University of California (University)
   for the operation of UC LLNL.

   DISCLAIMER:
   THIS WORK WAS PREPARED AS AN ACCOUNT OF WORK SPONSORED BY AN AGENCY OF
   THE UNITED STATES GOVERNMENT. NEITHER THE UNITED STATES GOVERNMENT NOR
   THE UNIVERSITY OF CALIFORNIA NOR ANY OF THEIR EMPLOYEES, MAKES ANY
   WARRANTY, EXPRESS OR IMPLIED, OR ASSUMES ANY LIABILITY OR RESPONSIBILITY
   FOR THE ACCURACY, COMPLETENESS, OR USEFULNESS OF ANY INFORMATION,
   APPARATUS, PRODUCT, OR PROCESS DISCLOSED, OR REPRESENTS THAT ITS USE
   WOULD NOT INFRINGE PRIVATELY- OWNED RIGHTS. REFERENCE HEREIN TO ANY
   SPECIFIC COMMERCIAL PRODUCTS, PROCESS, OR SERVICE BY TRADE NAME,
   TRADEMARK, MANUFACTURER, OR OTHERWISE, DOES NOT NECESSARILY CONSTITUTE
   OR IMPLY ITS ENDORSEMENT, RECOMMENDATION, OR FAVORING BY THE UNITED
   STATES GOVERNMENT OR THE UNIVERSITY OF CALIFORNIA. THE VIEWS AND
   OPINIONS OF AUTHORS EXPRESSED HEREIN DO NOT NECESSARILY STATE OR REFLECT
   THOSE OF THE UNITED STATES GOVERNMENT OR THE UNIVERSITY OF CALIFORNIA,
   AND SHALL NOT BE USED FOR ADVERTISING OR PRODUCT ENDORSEMENT PURPOSES.

-----------------------------------------------------------------------------

Portions of HDF5 were developed with support from the National Science
Foundation under Federal Award No. 2534078.

-----------------------------------------------------------------------------
```

| File | Holds |
| --- | --- |
| [`crates/runtime/src/files/hdf5/writing/attributes.rs`](crates/runtime/src/files/hdf5/writing/attributes.rs) | The global heap of `H5HG` and `H5F_cwfs_add` |
| [`crates/runtime/src/files/hdf5/writing/btree.rs`](crates/runtime/src/files/hdf5/writing/btree.rs) | Version 1 B-trees, `H5B.c` |
| [`crates/runtime/src/files/hdf5/writing/chunked.rs`](crates/runtime/src/files/hdf5/writing/chunked.rs) | Datasets in chunks, `H5Dchunk.c` and `H5Dbtree.c` |
| [`crates/runtime/src/files/hdf5/writing/chunks.rs`](crates/runtime/src/files/hdf5/writing/chunks.rs) | The chunks and their cache, `H5Dchunk.c` and `H5Dbtree.c` |
| [`crates/runtime/src/files/hdf5/writing/condense.rs`](crates/runtime/src/files/hdf5/writing/condense.rs) | `H5O__condense_header` and what it calls, `H5Oalloc.c` |
| [`crates/runtime/src/files/hdf5/writing/filters.rs`](crates/runtime/src/files/hdf5/writing/filters.rs) | The filters of `H5Zshuffle.c`, `H5Zdeflate.c` and `H5Zfletcher32.c`, and `H5checksum.c` |
| [`crates/runtime/src/files/hdf5/writing/groups.rs`](crates/runtime/src/files/hdf5/writing/groups.rs) | Groups and local heaps, `H5G` and `H5HL` |
| [`crates/runtime/src/files/hdf5/writing/header.rs`](crates/runtime/src/files/hdf5/writing/header.rs) | Version 1 object headers, `H5Oalloc.c` |
| [`crates/runtime/src/files/hdf5/writing/objects.rs`](crates/runtime/src/files/hdf5/writing/objects.rs) | New groups and datasets, `H5G__create` and `H5G__stab_insert` |
| [`crates/runtime/src/files/hdf5/writing/space.rs`](crates/runtime/src/files/hdf5/writing/space.rs) | Where the file's space comes from, `H5MF` and `H5FS` |

## h5py

The size of a chunk when a program gives none is found as h5py's `guess_chunk` in
`h5py/_hl/filters.py` finds it. h5py is under the BSD 3-clause license, whose text, from its
`LICENSE` file, is:

```text
Copyright (c) 2008 Andrew Collette and contributors
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

1. Redistributions of source code must retain the above copyright
   notice, this list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright
   notice, this list of conditions and the following disclaimer in the
   documentation and/or other materials provided with the
   distribution.

3. Neither the name of the copyright holder nor the names of its
   contributors may be used to endorse or promote products derived from
   this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
HOLDER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

| File | Holds |
| --- | --- |
| [`crates/driver/library/h5by_deflate.byn`](crates/driver/library/h5by_deflate.byn) | `guess_chunk` |
| [`crates/runtime/src/files/hdf5/writing/filters.rs`](crates/runtime/src/files/hdf5/writing/filters.rs) | The tests of `guess_chunk`'s results |

## zlib

Baryon's DEFLATE encoder is written in Baryon and follows zlib's: its hash of three bytes, its search
of the chains and the settings of each level, its choice between stored, fixed and dynamic blocks,
and how it codes the code lengths. Its decoder follows RFC 1951, with zlib's checks and messages.
What changed: the encoder's bytes are not zlib's. zlib's notice, from its `LICENSE` file, is:

```text
Copyright notice:

 (C) 1995-2026 Jean-loup Gailly and Mark Adler

  This software is provided 'as-is', without any express or implied
  warranty.  In no event will the authors be held liable for any damages
  arising from the use of this software.

  Permission is granted to anyone to use this software for any purpose,
  including commercial applications, and to alter it and redistribute it
  freely, subject to the following restrictions:

  1. The origin of this software must not be misrepresented; you must not
     claim that you wrote the original software. If you use this software
     in a product, an acknowledgment in the product documentation would be
     appreciated but is not required.
  2. Altered source versions must be plainly marked as such, and must not be
     misrepresented as being the original software.
  3. This notice may not be removed or altered from any source distribution.

  Jean-loup Gailly        Mark Adler
  jloup@gzip.org          madler@alumni.caltech.edu
```

| File | Holds |
| --- | --- |
| [`crates/driver/library/zlib_deflate.byn`](crates/driver/library/zlib_deflate.byn) | `deflate_fast`, `deflate_slow`, `configuration_table`, `scan_tree` and `_tr_flush_block` |
| [`crates/driver/library/zlib_matches.byn`](crates/driver/library/zlib_matches.byn) | `longest_match`, `fill_window` and `slide_hash` |
| [`crates/driver/library/zlib_codes.byn`](crates/driver/library/zlib_codes.byn) | The rule that at least two symbols get a code |
| [`crates/driver/library/zlib_inflate.byn`](crates/driver/library/zlib_inflate.byn) | The check for an incomplete set of codes |
| [`crates/driver/library/zlib_streams.byn`](crates/driver/library/zlib_streams.byn) | `NMAX`, and the checks and messages of the zlib and gzip containers |
| [`crates/driver/library/zstd_writer.byn`](crates/driver/library/zstd_writer.byn) | The rule that at least two symbols get a code |

## miniz

Huffman codes that come out too long are shortened as miniz shortens them. miniz is under the MIT
license, whose text, from its `LICENSE` file, is:

```text
Copyright 2013-2014 RAD Game Tools and Valve Software
Copyright 2010-2014 Rich Geldreich and Tenacious Software LLC

All Rights Reserved.

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
THE SOFTWARE.
```

| File | Holds |
| --- | --- |
| [`crates/driver/library/zlib_codes.byn`](crates/driver/library/zlib_codes.byn) | `limited_lengths` |
| [`crates/driver/library/zstd_writer.byn`](crates/driver/library/zstd_writer.byn) | The same for Zstandard's literals |

## Zstandard

The tables of Zstandard's finite state entropy codes are built, written and read as the functions
named below do in zstd, the reference implementation. The rest follows RFC 8878. zstd is
under the BSD 3-clause license, which one may choose in place of the GPL, and whose text, from its
`LICENSE` file, is:

```text
BSD License

For Zstandard software

Copyright (c) Meta Platforms, Inc. and affiliates. All rights reserved.

Redistribution and use in source and binary forms, with or without modification,
are permitted provided that the following conditions are met:

 * Redistributions of source code must retain the above copyright notice, this
   list of conditions and the following disclaimer.

 * Redistributions in binary form must reproduce the above copyright notice,
   this list of conditions and the following disclaimer in the documentation
   and/or other materials provided with the distribution.

 * Neither the name Facebook, nor Meta, nor the names of its contributors may
   be used to endorse or promote products derived from this software without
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

| File | Holds |
| --- | --- |
| [`crates/driver/library/zstd_tables.byn`](crates/driver/library/zstd_tables.byn) | `FSE_buildDTable` and `FSE_readNCount` |
| [`crates/driver/library/zstd_writer.byn`](crates/driver/library/zstd_writer.byn) | `FSE_buildCTable`, `FSE_initCState2` and `FSE_writeNCount` |

## bzip2

The encoder of `bz2` chooses its Huffman tables, and shortens codes that come out too long, as
bzip2 does. bzip2's license, from its `COPYING` file, is:

```text
--------------------------------------------------------------------------

This program, "bzip2", the associated library "libbzip2", and all
documentation, are copyright (C) 1996-2010 Julian R Seward.  All
rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions
are met:

1. Redistributions of source code must retain the above copyright
   notice, this list of conditions and the following disclaimer.

2. The origin of this software must not be misrepresented; you must
   not claim that you wrote the original software.  If you use this
   software in a product, an acknowledgment in the product
   documentation would be appreciated but is not required.

3. Altered source versions must be plainly marked as such, and must
   not be misrepresented as being the original software.

4. The name of the author may not be used to endorse or promote
   products derived from this software without specific prior written
   permission.

THIS SOFTWARE IS PROVIDED BY THE AUTHOR ``AS IS'' AND ANY EXPRESS
OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED
WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
ARE DISCLAIMED.  IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR ANY
DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE
GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS
INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY,
WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING
NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.

Julian Seward, jseward@acm.org
bzip2/libbzip2 version 1.1.0 of 6 September 2010

--------------------------------------------------------------------------
```

| File | Holds |
| --- | --- |
| [`crates/driver/library/bz2_encoder.byn`](crates/driver/library/bz2_encoder.byn) | The choice of the Huffman tables and their code lengths |

## XZ Utils

The encoder of `lzma` chooses its matches as the fast mode of liblzma, the library in XZ Utils,
chooses them, with the dictionary size and search depth of XZ Utils' presets. liblzma is under the
BSD Zero Clause License, which asks for no notice. Its text, from the `COPYING.0BSD` file, is:

```text
Permission to use, copy, modify, and/or distribute this
software for any purpose with or without fee is hereby granted.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL
WARRANTIES WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED
WARRANTIES OF MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL
THE AUTHOR BE LIABLE FOR ANY SPECIAL, DIRECT, INDIRECT, OR
CONSEQUENTIAL DAMAGES OR ANY DAMAGES WHATSOEVER RESULTING FROM
LOSS OF USE, DATA OR PROFITS, WHETHER IN AN ACTION OF CONTRACT,
NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF OR IN
CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.
```

| File | Holds |
| --- | --- |
| [`crates/driver/library/lzma_encoder.byn`](crates/driver/library/lzma_encoder.byn) | The fast mode's choice of a match, and the presets |

## Expat

The scanner of Baryon's XML reader takes the steps of the tokenizer in expat, the C library behind
Python's `xml` modules, so that an error names the line and column that Python names. Expat is under
the MIT license, whose text, from its `COPYING` file, is:

```text
Copyright (c) 1998-2000 Thai Open Source Software Center Ltd and Clark Cooper
Copyright (c) 2001-2025 Expat maintainers

Permission is hereby granted, free of charge, to any person obtaining
a copy of this software and associated documentation files (the
"Software"), to deal in the Software without restriction, including
without limitation the rights to use, copy, modify, merge, publish,
distribute, sublicense, and/or sell copies of the Software, and to
permit persons to whom the Software is furnished to do so, subject to
the following conditions:

The above copyright notice and this permission notice shall be included
in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.
IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT,
TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE
SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
```

| File | Holds |
| --- | --- |
| [`crates/driver/library/xml_names.byn`](crates/driver/library/xml_names.byn) | The words of expat's errors about a prefix |
| [`crates/driver/library/xml_scan.byn`](crates/driver/library/xml_scan.byn) | The steps of the tokenizer |
| [`crates/driver/library/xml_values.byn`](crates/driver/library/xml_values.byn) | The steps that read the XML declaration |

## The tables of RFC 6386 (VP8)

The internal file below holds the fixed numbers of the VP8 format, which a lossy WebP picture is
stored in: the probabilities of the ways to predict a block and of its coefficients, and the sizes
of the steps. They are the tables of [RFC 6386](https://www.rfc-editor.org/rfc/rfc6386), "VP8 Data
Format and Decoding Guide" (J. Bankoski and others, 2011), and any program that reads such a picture
needs the same. The RFC's section 20.26 gives this license for the code in it:

```text
Copyright (c) 2010, 2011, Google Inc.  All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions
are met:

o  Redistributions of source code must retain the above copyright
   notice, this list of conditions and the following disclaimer.

o  Redistributions in binary form must reproduce the above copyright
   notice, this list of conditions and the following disclaimer in
   the documentation and/or other materials provided with the
   distribution.

o  Neither the name of Google nor the names of its contributors may
   be used to endorse or promote products derived from this software
   without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED.  IN NO EVENT SHALL THE COPYRIGHT
HOLDER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT,
INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING,
BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS
OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED
AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT
LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY
WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE
POSSIBILITY OF SUCH DAMAGE.
```

| File | Holds |
| --- | --- |
| [`crates/driver/library/vp8_tables.byn`](crates/driver/library/vp8_tables.byn) | The tables of sections 11.5, 13.4, 13.5 and 14.1 |

## OpenEXR

How the numbers in an OpenEXR file are packed, translated to Baryon from the official library
(roadmap 4.8.20), [OpenEXR](https://github.com/AcademySoftwareFoundation/openexr) 3.4.6, commit
`1abff6d7ca6b79766473efdb389b7a298382e827`: the files `internal_rle.c`, `internal_zip.c`,
`internal_piz.c`, `internal_huf.c`, `internal_pxr24.c` and `internal_b44.c` of
`src/lib/OpenEXRCore`. What changed: every length is checked before it is used, a damaged chunk is an
error, and the table for channels whose equal steps look equal is computed from its formula. How a
file is laid out follows the project's published "OpenEXR File Layout". The license, from the
project's `LICENSE.md`, is:

```text
Copyright (c) Contributors to the OpenEXR Project. All rights reserved.

Redistribution and use in source and binary forms, with or without modification, are permitted
provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this list of conditions
and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright notice, this list of
conditions and the following disclaimer in the documentation and/or other materials provided with
the distribution.

3. Neither the name of the copyright holder nor the names of its contributors may be used to
endorse or promote products derived from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND ANY EXPRESS OR
IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND
FITNESS FOR A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR
CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER
IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT
OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

| File | Holds |
| --- | --- |
| [`crates/driver/library/exr_codes.byn`](crates/driver/library/exr_codes.byn) | The unpacking of RLE, ZIP, PXR24 and B44 |
| [`crates/driver/library/exr_wavelets.byn`](crates/driver/library/exr_wavelets.byn) | The unpacking of PIZ: its codes and its wavelets |
| [`crates/driver/library/exr_write.byn`](crates/driver/library/exr_write.byn) | How bytes are ordered before zlib packs them |

## psd.rb

The tests carry two files that Photoshop saved, from the examples of the Ruby gem
[`psd`](https://rubygems.org/gems/psd) 3.9.0, unchanged. None of its code is used. It is under the
MIT License:

```text
Copyright (c) 2013 LayerVault

MIT License

Permission is hereby granted, free of charge, to any person obtaining
a copy of this software and associated documentation files (the
"Software"), to deal in the Software without restriction, including
without limitation the rights to use, copy, modify, merge, publish,
distribute, sublicense, and/or sell copies of the Software, and to
permit persons to whom the Software is furnished to do so, subject to
the following conditions:

The above copyright notice and this permission notice shall be
included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE
LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION
WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
```

| File | Holds |
| --- | --- |
| [`crates/driver/tests/fixtures/photoshop/locked.psd`](crates/driver/tests/fixtures/photoshop/locked.psd) | Drawn lines on layers and in groups, some of them locked |
| [`crates/driver/tests/fixtures/photoshop/blendmodes.psd`](crates/driver/tests/fixtures/photoshop/blendmodes.psd) | A clear layer for each blend mode |

## psd-tools

The tests carry files that Photoshop saved, from the tests of
[psd-tools](https://github.com/psd-tools/psd-tools): thirty-eight unchanged, three
without the pixels of their layer, two with some of their layers and without
what makes letters a text, and one put together from parts of others.
None of its code is used. It is under the MIT License:

```text
Copyright (c) 2019 Kota Yamaguchi

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
THE SOFTWARE.
```

| File | Holds |
| --- | --- |
| [`crates/driver/tests/fixtures/photoshop/inner-effects.psd`](crates/driver/tests/fixtures/photoshop/inner-effects.psd) | Letters with seven layer effects, a part of `layer_effects.psd` |
| [`crates/driver/tests/fixtures/photoshop/contours.psd`](crates/driver/tests/fixtures/photoshop/contours.psd) | A figure and letters with layer effects and contours, a part of `layer_params.psd` |
| [`crates/driver/tests/fixtures/photoshop/vivid-light.psd`](crates/driver/tests/fixtures/photoshop/vivid-light.psd) | Three circles in the mode Vivid Light |
| [`crates/driver/tests/fixtures/photoshop/hard-mix.psd`](crates/driver/tests/fixtures/photoshop/hard-mix.psd) | Three circles in the mode Hard Mix |
| [`crates/driver/tests/fixtures/photoshop/clipping-mask4.psd`](crates/driver/tests/fixtures/photoshop/clipping-mask4.psd) | A square clipped to a group that passes through |
| [`crates/driver/tests/fixtures/photoshop/clipping-independent-multiply-base-soft-edge.psd`](crates/driver/tests/fixtures/photoshop/clipping-independent-multiply-base-soft-edge.psd) | A layer clipped to one that does not blend as a group with it |
| [`crates/driver/tests/fixtures/photoshop/clipping-independent-no-shapes-small.psd`](crates/driver/tests/fixtures/photoshop/clipping-independent-no-shapes-small.psd) | The same with a lower layer whose clear parts count as solid |
| [`crates/driver/tests/fixtures/photoshop/mask-density-layervectormask.psd`](crates/driver/tests/fixtures/photoshop/mask-density-layervectormask.psd) | Layers with a painted mask and an outline of some density |
| [`crates/driver/tests/fixtures/photoshop/layer_mask_data.psd`](crates/driver/tests/fixtures/photoshop/layer_mask_data.psd) | Shapes with masks of every kind |
| [`crates/driver/tests/fixtures/photoshop/adjustment_clipping.psd`](crates/driver/tests/fixtures/photoshop/adjustment_clipping.psd) | Curves clipped to gradients and in groups |
| [`crates/driver/tests/fixtures/photoshop/passthrough_clipping_mask_adjustment.psd`](crates/driver/tests/fixtures/photoshop/passthrough_clipping_mask_adjustment.psd) | An exposure in a group that others are clipped to |
| [`crates/driver/tests/fixtures/photoshop/selectivecolor_rgb.psd`](crates/driver/tests/fixtures/photoshop/selectivecolor_rgb.psd) | Three adjustments of the kind Selective Color |
| [`crates/driver/tests/fixtures/photoshop/channelmixer_rgb.psd`](crates/driver/tests/fixtures/photoshop/channelmixer_rgb.psd) | Three adjustments of the kind Channel Mixer |
| [`crates/driver/tests/fixtures/photoshop/vivid-flag0-fill128-16bit.psd`](crates/driver/tests/fixtures/photoshop/vivid-flag0-fill128-16bit.psd) | Vivid Light with a fill opacity, whose clear parts count as solid |
| [`crates/driver/tests/fixtures/photoshop/colorburn-flag1-fill204-16bit.psd`](crates/driver/tests/fixtures/photoshop/colorburn-flag1-fill204-16bit.psd) | Color Burn with a fill opacity |
| [`crates/driver/tests/fixtures/photoshop/linearburn-flag1-fill128-baseclip-ca128-u.psd`](crates/driver/tests/fixtures/photoshop/linearburn-flag1-fill128-baseclip-ca128-u.psd) | A layer clipped to one in Linear Burn with a fill opacity, which does not blend as a group with it |
| [`crates/driver/tests/fixtures/photoshop/lineardodge-flag0-fill128-baseclip-ca128-g.psd`](crates/driver/tests/fixtures/photoshop/lineardodge-flag0-fill128-baseclip-ca128-g.psd) | A layer clipped to one in Linear Dodge with a fill opacity |
| [`crates/driver/tests/fixtures/photoshop/colordodge-flag1-fill204-clip-a192.psd`](crates/driver/tests/fixtures/photoshop/colordodge-flag1-fill204-clip-a192.psd) | A clipped layer in Color Dodge with a fill opacity |
| [`crates/driver/tests/fixtures/photoshop/drop-shadow-stroke-center.psd`](crates/driver/tests/fixtures/photoshop/drop-shadow-stroke-center.psd) | A shape with a line around it and a shadow |
| [`crates/driver/tests/fixtures/photoshop/drop-shadow-stroke-effect-knockout.psd`](crates/driver/tests/fixtures/photoshop/drop-shadow-stroke-effect-knockout.psd) | A square with a half clear stroke over its shadow |
| [`crates/driver/tests/fixtures/photoshop/outer-glow-softer-range.psd`](crates/driver/tests/fixtures/photoshop/outer-glow-softer-range.psd) | A square with a blurred glow of another range |
| [`crates/driver/tests/fixtures/photoshop/outer-glow-precise-feathered.psd`](crates/driver/tests/fixtures/photoshop/outer-glow-precise-feathered.psd) | A soft square with a glow that fades by its distance |
| [`crates/driver/tests/fixtures/photoshop/center-stroke-sizes.psd`](crates/driver/tests/fixtures/photoshop/center-stroke-sizes.psd) | Squares with strokes of five widths |
| [`crates/driver/tests/fixtures/photoshop/gradient-overlay-methods.psd`](crates/driver/tests/fixtures/photoshop/gradient-overlay-methods.psd) | Squares with gradients that mix in three ways |
| [`crates/driver/tests/fixtures/photoshop/clipping-interior-independent.psd`](crates/driver/tests/fixtures/photoshop/clipping-interior-independent.psd) | A layer clipped to one with a colour over it, which it covers |
| [`crates/driver/tests/fixtures/photoshop/clipping-independent.psd`](crates/driver/tests/fixtures/photoshop/clipping-independent.psd) | The same with the colour over both |
| [`crates/driver/tests/fixtures/photoshop/pattern-downscale.psd`](crates/driver/tests/fixtures/photoshop/pattern-downscale.psd) | Squares with a pattern over them, around them and in them, made smaller |
| [`crates/driver/tests/fixtures/photoshop/patt-scrn-dodge-fill128-lop255.psd`](crates/driver/tests/fixtures/photoshop/patt-scrn-dodge-fill128-lop255.psd) | A pattern in Screen over a layer in Color Dodge with a fill opacity |
| [`crates/driver/tests/fixtures/photoshop/artboard-duplicate.psd`](crates/driver/tests/fixtures/photoshop/artboard-duplicate.psd) | Two artboards with a text, shapes and pictures |
| [`crates/driver/tests/fixtures/photoshop/shape-stroke-raster-mask-density.psd`](crates/driver/tests/fixtures/photoshop/shape-stroke-raster-mask-density.psd) | A shape with a partly clear gradient, a mask and a stroke |
| [`crates/driver/tests/fixtures/photoshop/mask-fill-canvas-edge-shadow-45.psd`](crates/driver/tests/fixtures/photoshop/mask-fill-canvas-edge-shadow-45.psd) | A fill whose shadow falls into the picture from beyond its edge |
| [`crates/driver/tests/fixtures/photoshop/adjustments.psd`](crates/driver/tests/fixtures/photoshop/adjustments.psd) | Settings of 15 adjustments from fourteen files, with 48 colours each before and after |
