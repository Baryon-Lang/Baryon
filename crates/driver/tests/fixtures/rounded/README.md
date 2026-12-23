# Recording references with correctly rounded functions

Baryon's `sin`, `exp`, `**` and the other [correctly rounded
functions](../../../../../docs/reference/array-functions.md#correct-rounding) give the float nearest
the exact value. The C library that Python, NumPy, SciPy, AstroPy, Photutils and ERFA call misses it
now and then, and NumPy has functions of its own that miss it more often. To compare the two bit for
bit, the references in the directories beside this one are recorded with Python running on Baryon's
functions (the chief designer, 2026-12-10, card 161).

[`libm.c`](libm.c) makes that possible: a shared library whose `sin`, `sinf` and so on call the
runtime's. Preloaded, it takes the C library's place. From the repository's root, on Linux:

```sh
cargo build --release --package runtime
cc -O2 -fno-builtin -shared -fPIC -Wl,--exclude-libs,ALL -o libm_rounded.so \
    crates/driver/tests/fixtures/rounded/libm.c target/release/libruntime.a -lpthread -ldl -lm
```

Then run a directory's recorder with these two variables set, whatever its own usage line sets:

```sh
export LD_PRELOAD=$PWD/libm_rounded.so
export NPY_DISABLE_CPU_FEATURES="X86_V3 X86_V4 AVX512_ICL AVX512_SPR"
```

The second turns NumPy's own vector functions off, `X86_V3` those for processors with AVX2 (`tanh`
and most `f32` functions) and the rest those with AVX-512, so NumPy calls the library's.

[`check.py`](check.py) confirms the setup before recording: it compares every function, called
through NumPy and through `math`, with the library's, and prints `ready` when none differs.

A reference that calls none of these functions need not be recorded this way, and one recorded
before 2026-12-23 whose bits did not change was left as it was.
