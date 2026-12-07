# Linear algebra (`linalg`) oracle fixtures

These pre-computed linear algebra inputs and reference outputs were generated on Linux x86-64
using:

- Python `3.12.16`
- `numpy 2.5.5`
- `scipy 1.18.1`
- `mpmath 1.4.1`

CI does not run Python; it runs compiled Baryon programs against these committed fixtures.

## Regenerating

From this directory (`crates/driver/tests/oracle/fixtures/linalg/`), run:

```sh
PYTHONDONTWRITEBYTECODE=1 uv run --with numpy==2.5.5 --with scipy==1.18.1 \
    --with mpmath==1.4.1 python3 generate.py
```

## Files

- `generate.py`: deterministic generator script (`np.random.default_rng` with fixed seeds and
  `mpmath.mp.dps = 50`).
- `linalg_inputs.bin`: contiguous 16-byte-aligned little-endian IEEE-754 inputs (`<f8`, `<f4`,
  `<c16`) read directly by Baryon via `Array.fromfile` and `Array.frombuffer`.
- `solve_lu.json`: input index (`arrays`), special error inputs (`error_arrays`), and reference
  outputs for `solve` (1D and multi-RHS 2D), `lu_factor`, `lu_solve`, `det` (including permutation
  parity and balanced overflow/underflow cases), `inv`, and `cholesky` across `f64`, `f32`, and
  `complex128`, including high-precision `mpmath` reference answers for Hilbert matrices.
- `decompositions.json`: reference outputs and matrix metadata for rectangular/square/extreme `qr`,
  `svd`/`svdvals` (including `full_matrices` both ways, empty shapes, and rank-deficient
  nullspace completion), `eigh`/`eigvalsh` (degenerate, clustered Wilkinson, lower-triangle-only,
  pure-imaginary Hermitian, scaled), and `eig`/`eigvals` (zero matrices, permutations, Jordan
  blocks, skew-symmetric, orthogonal, companion, balanced, Hilbert, and Vandermonde matrices).
