# Correctly rounded values from MPFR

`values.txt` holds the values that the tests of the runtime's correctly rounded functions, in
[`tests.rs`](../../../src/rounded/tests.rs), check against (roadmap 1.13.25). Each line is a
function's name, the bits of its arguments and the bits of the correctly rounded result, in
hexadecimal. A name that ends in `_f32` takes and gives `f32`s. Every NaN is written with the same
bits:

```text
sin 3fe0000000000000 3fdeaee8744b05f0
sin_f32 3f000000 3ef57744
```

[`record.py`](record.py) wrote them with MPFR, a library that rounds every result correctly at any
precision, through `gmpy2` 2.3.2 on Python 3.13. The values do not depend on the machine:

```sh
python3 -m venv venv && venv/bin/pip install gmpy2==2.3.2
venv/bin/python record.py > values.txt
```

For each function they are:

- special arguments: zeros, infinities, NaN, 1.0 and its neighbours, the smallest and largest
  floats, and the arguments where a result first overflows or vanishes;
- 40 arguments drawn at random, over the ranges `record.py` gives;
- the 40 of 20,000 drawn arguments whose exact value lies closest to the middle between two
  floats. The fast step cannot decide such a value and hands it to the accurate one;
- for `pow`, powers that are a float or a middle exactly, such as `3.0**4`, and for `atan2`, angles
  just below the middle between two subnormal floats;
- for `hypot`, whole right triangles whose hypotenuse lies exactly in the middle between two floats,
  and their neighbours a hair to one side, for both types;
- for an `f32`, every argument for which the nearest `f64` lies halfway between two `f32`s. The
  table `HALFWAY` in `record.py` lists them. They were found by calling the `f64` function for each
  of the 4,294,967,296 `f32`s and keeping those whose result has its last 28 bits zero and is not an
  `f32`.

Neither MPFR nor Python is needed to run the tests. Beyond these values, every function was
checked against MPFR for 0.8 to 1.5 million arguments, with and without fused multiply-add,
without one difference. The short steps of the `f32` functions were compared with the `f64`
functions rounded once more, again without one difference: for every `f32` for a function of one
number, and for 4 billion random pairs for `pow`, `atan2` and
`hypot`.
