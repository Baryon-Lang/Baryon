# Numerical integration (`integrate`) oracle fixtures

These pre-computed JSON reference manifests were generated on Linux x86-64 using:

- Python `3.12.16`
- `numpy 2.5.5`
- `scipy 1.18.1`
- `mpmath 1.4.1`

CI does not run Python; it compiles and runs Baryon programs against these committed fixtures.

## Regenerating

From this directory (`crates/driver/tests/oracle/fixtures/integrate/`), run:

```sh
PYTHONDONTWRITEBYTECODE=1 uv run --with numpy==2.5.5 --with scipy==1.18.1 --with mpmath==1.4.1 \
    python3 generate.py
```

## Files

- `generate.py`: deterministic generator script (`mpmath` working precision `50` digits for
  integrals and `40` digits for `mp.odefun` checks).
- `quad.json`: finite QAGS, `points=` (QAGP), infinite and semi-infinite QAGI, `args=`,
  tolerances, `IntegrationError` messages, and invalid-input `ValueError` messages from `SciPy`
  and `mpmath`.
- `quad_weights.json`: weighted `quad` (`"cos"`, `"sin"`, `"cauchy"`, `"alg"`, `"alg-loga"`,
  `"alg-logb"`, `"alg-log"`), negative and edge `wvar` values, finite and infinite domains,
  `maxp1`/`limlst` limits, documented card-76 and `maxp1` cases, `IntegrationError`, and
  invalid-input messages.
- `fixed.json`: `trapezoid`, `simpson`, `cumulative_trapezoid` (with and without `initial=0.0`),
  and `romb` outputs with exact IEEE-754 little-endian bytes (`hex`), `mpmath` analytic
  integrals, and expected panic messages for invalid inputs.
- `ivp.json`: `solve_ivp` for `RK45` and `DOP853` across `f64`, `Fixed`, and `Array[f64, 1]`
  states, empty states, backward `t_span`, `t_eval`, `dense_output` (`sol(t)`), `args`, clamped
  `rtol`, failure statuses (`status = -1`), and invalid-input messages, alongside `mpmath.odefun`
  values.
- `ivp_events.json`: `solve_ivp` with `events=` (single scalar and vector events, `terminal`,
  `direction`, simultaneous events in one step forward and backward, zero-at-`t0`, step-boundary
  zeroes, tangent-touch events, `t_eval` and `dense_output` cutoffs, never-occurring events,
  `args`), and invalid-event error messages.
- `generate_multi.py` and `multi.json`: `fixed_quad`, `dblquad` and `tplquad` (finite, reversed,
  zero-width, infinite, variable/constant/mixed bounds, `args=`, custom tolerances,
  `IntegrationError` messages and invalid-input `ValueError` messages) from `SciPy 1.18.1` and
  `mpmath 1.4.1`. Regenerate with `PYTHONDONTWRITEBYTECODE=1 uv run --offline --with numpy==2.5.5
  --with scipy==1.18.1 --with mpmath==1.4.1 python3 generate_multi.py`.
