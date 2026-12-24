# Linear systems

A driven oscillator, a filter made of resistors and capacitors, or a control loop is a differential
equation with constant coefficients. `TransferFunction` of the `signal` module holds one, and
`step`, `impulse`, `lsim` and `bode` say how it answers (roadmap 3.36.7). The names, arguments and
results are those of `scipy.signal`, so `from scipy.signal import TransferFunction, bode` becomes
`from signal import TransferFunction, bode`.

This mass on a spring obeys `y'' + 0.5 y' + 4 y = u`, where `u` is the force on it:

```python
from math import cos
from signal import TransferFunction, bode, lsim, step


def main():
    spring = TransferFunction(Array([1.0]), Array([1.0, 0.5, 4.0]))
    print(spring.poles)

    t, y = step(spring)
    print(f"highest {y.max():.4f} at {t[y.argmax()]:.2f} s, at rest {y[-1]:.4f}")

    w, magnitude, phase = bode(spring, w=Array([0.1, 2.0, 20.0]))
    for i in range(len(w)):
        print(f"{w[i]:5.1f} rad/s {magnitude[i]:8.2f} dB {phase[i]:8.2f} degrees")

    times = Array.linspace(0.0, 30.0, 601)
    _, position, _ = lsim(spring, cos(2.0 * times), times)
    print(f"driven at resonance {position[400:].max():.4f}")
```

```text
[-0.25+1.98431348j -0.25-1.98431348j]
highest 0.4140 at 1.70 s, at rest 0.2499
  0.1 rad/s   -12.02 dB    -0.72 degrees
  2.0 rad/s     0.00 dB   -90.00 degrees
 20.0 rad/s   -51.96 dB  -178.55 degrees
driven at resonance 0.9983
```

## Which function

| To | Take |
| --- | --- |
| Write down the system | `TransferFunction(num, den)`, the coefficients of the powers of `s` on each side, highest first: `den` those of `y`, `num` those of `u` |
| See whether it is stable | `system.poles`: it is when every real part is negative. `system.zeros` are the frequencies it blocks |
| Switch the input on and leave it | `t, y = step(system)` |
| Hit it once | `t, y = impulse(system)`. The answer to any input is that input convolved with this |
| Drive it with a recorded or computed input | `t, y, x = lsim(system, U, T)` |
| See what it does to each frequency | `w, magnitude, phase = bode(system)` in decibels and degrees, or `w, h = freqresp(system)` as complex factors |

Each is a method as well: `system.step()`, `system.impulse()`, `system.output(U, T)`,
`system.bode()` and `system.freqresp()`. To draw a Bode plot, give `w` and `magnitude` to
`semilogx` of [Axes`](plotting.md#logarithmic-axes).

## Times and starting states

- `step` and `impulse` choose 100 times, up to seven times the slowest decay. `N=` changes how many,
  and `T=` gives the times themselves.
- `T` must be evenly spaced and begin at 0 or later. When it begins later, the system runs without
  input until then.
- `X0=` is the state at the start. The state of a system with `den` of `n + 1` coefficients holds
  `n` numbers: the solution of `den(d/dt) x = u`, its derivatives first, from the highest down. For
  the spring above that is its speed, then its position.
- `x`, the third result of `lsim`, holds the state at each time, one row for each.
- `lsim` takes the input as straight lines between the times. With `interp=False` it stays at each
  value until the next time.

## Accuracy and speed

The steps are exact but for rounding: each is a product with
[`linalg.expm`](linear-algebra.md#linalgexpm) of the system's matrix, so a coarse `T` gives the same
values as a fine one when the input is a straight line between its times. The tests compare 103 lines
with SciPy 1.18.1 to 11 decimals.

`step` and `bode` of the spring above take about 16 µs each, where SciPy takes about 660 µs and
170 µs; `lsim` over 100,000 times takes about 3 ms, where SciPy takes 470 ms.

## Differences from SciPy

- `num` and `den` are `Array[f64, 1]`, and there is one input and one output.
- `x` is always a matrix. SciPy gives a vector when the system has one state.
- `TransferFunction(num, den, dt=...)`, a system that steps in time, is not built: filter with
  [`lfilter`](signal-filters.md). Nor are `lti`, `dlti`, `StateSpace` and `ZerosPolesGain`: turn
  zeros and poles into `num` and `den` with `zpk2tf`.
- A bad argument panics with the message that SciPy raises.
