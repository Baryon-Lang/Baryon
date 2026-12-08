# FFT and statistics (`fft_stats`) oracle fixtures

These pre-computed FFT, statistics, and array-reduction inputs and reference outputs were
generated on Linux x86-64 using:

- Python `3.12.16`
- `numpy 2.5.5`
- `scipy 1.18.1`
- `mpmath 1.4.1`

CI does not run Python; it runs compiled Baryon programs against these committed fixtures.

## Regenerating

From this directory (`crates/driver/tests/oracle/fixtures/fft_stats/`), run:

```sh
PYTHONDONTWRITEBYTECODE=1 uv run --with numpy==2.5.5 --with scipy==1.18.1 \
    --with mpmath==1.4.1 python3 generate.py
```

## Files

- `generate.py`: deterministic generator script (`np.random.default_rng` with fixed seeds and
  `mpmath.mp.dps = 50`).
- `fft_stats_inputs.bin`: contiguous 16-byte-aligned little-endian IEEE-754 and integer inputs
  (`<f8`, `<f4`, `<c16`, `<i8`, `<i4`, `u1`) read directly by Baryon via `Array.fromfile` and
  `Array.frombuffer`.
- `inputs.json`: byte offsets, lengths, shapes, dtypes, and hex digests for every array stored in
  `fft_stats_inputs.bin`.
- `fft_1d.json`: reference outputs from `numpy.fft`, `scipy.fft`, and 50-digit `mpmath` for
  1D `fft`, `ifft`, `rfft`, `irfft`, `fftfreq`, and `rfftfreq` across power-of-two, Stockham
  mixed-radix, and Bluestein lengths, extreme magnitudes, and odd/even `irfft` sizes.
- `fft_nd.json`: reference outputs from `numpy.fft` and `scipy.fft` for 2D and N-D transforms
  (`fft2`, `ifft2`, `rfft2`, `irfft2`, `fftn`, `ifftn` for ranks 1 to 4), including non-square
  rectangles, mixed Stockham/Bluestein axes, size-1 axes, and explicit `s` shapes.
- `stats_oracle.json`: reference IEEE-754 hex bytes and 50-digit `mpmath` values for `stats`
  (`median`, `quantile`, `percentile`, `average`, `histogram`, `cov`, `corrcoef`) and array
  reductions (`mean`, `var`, `std`, whole-array and along axes, with `ddof`, strided views,
  expressions, `Fixed` arrays, integer `mean`, NaNs, infinities, and extreme scales).
