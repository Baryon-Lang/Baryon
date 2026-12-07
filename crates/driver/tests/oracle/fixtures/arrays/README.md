# `arrays` oracle fixtures (`NumPy`)

Pre-computed differential oracle manifest for the `arrays` oracle suite
([`crates/driver/tests/oracle/arrays/`](../../arrays/mod.rs),
[`ROADMAP.md`](../../../../../../ROADMAP.md) row `3.100.13`), covering Baryon's 0.4.0 `NumPy`
array features (`#707`, `#714`, `#715`, `#722`, `#723`, `#724`, `#725`, `#726`).

## Reference library versions

- `numpy==2.5.5`
- Python `3.14` (via `uv run`)

## Regenerating

From this directory (`crates/driver/tests/oracle/fixtures/arrays/`), run:

```sh
PYTHONDONTWRITEBYTECODE=1 uv run --with numpy==2.5.5 python3 generate.py
```

`generate.py` writes `expected.json` deterministically with zero `__pycache__` artifacts.

## Contents

- `generate.py`: deterministic generator using `NumPy 2.5.5` across all three submodules:
  - `views_and_stores`: `.T` and `reshape` views (1D–4D, 0-length shapes, chained and strided
    views, aliasing, independent `.copy()`) and masked list stores and `**=` (1D–3D, nested and
    broadcast lists, edge exponents, views).
  - `clip_nonzero_in`: one-bound and keyword `clip` (`min=`, `max=`, `None`, crossed bounds,
    `±0.0`, `±inf`, `NaN`, multiple dtypes, views, empty arrays), arbitrary-rank `nonzero`
    (1D–4D, `-0.0`, `NaN`, `±inf`, subnormals, empty shapes, views), and `x in a` / `x not in a`.
  - `reductions`: `prod`, `sum`, `min`, `max`, `mean`, `any`, and `all` across 1D–4D, single and
    tuple axes, `keepdims=True`/`False`, views, empty zero-length axes, and `NaN`/`±inf`/`-0.0`.
- `expected.json`: golden `dtype`, `shape`, and little-endian `tobytes(order="C")` hex payloads.

## Documented intentional differences from `NumPy`

Per [`arrays.md`](../../../../../../docs/reference/arrays.md),
[`array-methods.md`](../../../../../../docs/reference/array-methods.md),
[`array-arithmetic.md`](../../../../../../docs/reference/array-arithmetic.md), and
[decision 0074](../../../../../../docs/decisions/0074-transpose-and-reshape-views.md):

- **`reshape` compile-time limits**: Baryon rejects `-1` lengths (`a.size // n` is tested instead
  of `-1`) and direct `reshape` on a view/slice (`.copy().reshape(...)` is tested instead).
  Invalid runtime sizes panic (`ReshapeSize`) where `NumPy` raises `ValueError`.
- **Masked store mismatches & overflow**: Wrong-length masked stores panic where `NumPy` raises
  `ValueError`. Integer `**=` panics on negative exponents or debug overflow.
- **Narrow integer `sum` / `prod`**: `sum` and `prod` on `i32` / `u8` preserve the element type
  instead of widening to 64 bits (`expected.json` checks the matching `i32` / `u8` representation).
- **Empty `min` / `max`**: Reducing along a zero-length axis panics where `NumPy` raises
  `ValueError`.
