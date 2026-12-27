//! Numbers with units in the loops over device arrays (roadmap 4.5.9).

use super::prints;
use std::io;

/// Quantities as variables, constants, a struct's fields, items of a tuple, arguments and results
/// of plain and generic functions, and reductions, with every operator and conversion, give the
/// host's bits: the same loop runs over the arrays of each. The sums are of numbers that need no
/// rounding.
#[test]
fn quantities_match_the_host() -> io::Result<()> {
    let compute = r"
def KIND(
    bodies: ARRAY[Body, 1], g: Quantity[u.m / u.s**2], out: InOut[ARRAY[f64, 2]]
) -> RESULT:
    total = 1.5 * u.km
    left = 1.0 * u.s
    low = 3.0 * u.km
    high = 2.0 * u.m
    grown = 2.0 * u.kg
    for i in prange(len(bodies)):
        body = bodies[i]
        time = f64(i) * u.s
        fall = 0.5 * g * time**2
        if fall > 1.0 * u.km:
            fall = 1000.0 * u.m
        pair = (energy(body, g), -body.height)
        out[i, 0] = fall.to_value(u.km)
        out[i, 1] = pair[0].value
        out[i, 2] = twice(pair[1]).to(u.pc).value
        out[i, 3] = (body.height / (3.7 * u.m)).to_value(u.dimensionless_unscaled)
        out[i, 4] = ((body.height + 1.0 * u.m) ** 0.5).value + abs(pair[1]).value
        out[i, 5] = (body.height % LIMIT).value + math.sin(time.value)
        out[i, 6] = body.speed.to_value(u.km / u.hour)
        step = f64((i * 37) % 1000 + 1) * u.m
        total += step
        left -= step / (4.0 * u.m / u.s)
        low = min(low, step)
        high = max(high, 2.0 * step)
        grown *= 2.0 if i % 100 == 0 else 1.0
    return Totals(total, left, low, high, grown)

";
    let program = format!(
        "import gpu
import math
from astrobaryon import units as u
from gpu import DeviceArray, DeviceError

LIMIT: Final = 7.0 * u.m


class Body(Struct, Copy):
    height: Quantity[u.km]
    mass: Quantity[u.kg]
    speed: Quantity[u.m / u.s]


class Totals(Struct, Copy):
    total: Quantity[u.km]
    left: Quantity[u.s]
    low: Quantity[u.m]
    high: Quantity[u.m]
    grown: Quantity[u.kg]


def energy(body: Body, g: Quantity[u.m / u.s**2]) -> Quantity[u.MJ]:
    return body.mass * g * body.height


def twice[T: Copy](x: T) -> T:
    return x

{}{}
def main() -> Raises[None, DeviceError]:
    n = 1000
    bodies = Array.zeros(n, dtype=Body)
    for i in range(n):
        x = f64(i)
        bodies[i] = Body(3.7 * x * u.m, f64(i % 7) * u.kg, math.cos(x) * u.km / u.s)
    g = 9.81 * u.m / u.s**2
    here = Array.zeros((n, 7))
    there = gpu.zeros((n, 7))
    print(on_host(bodies, g, here))
    print(on_device(gpu.to_device(bodies), g, there))
    back = there.to_host()
    wrong = 0
    for i in range(n):
        for j in range(7):
            if here[i, j] != back[i, j]:
                wrong += 1
    print(wrong, here[999, 1], back[999, 6])
",
        compute
            .replace("KIND", "on_host")
            .replace("ARRAY", "Array")
            .replace("RESULT", "Totals"),
        compute
            .replace("KIND", "on_device")
            .replace("ARRAY", "DeviceArray")
            .replace("RESULT", "Raises[Totals, DeviceError]"),
    );
    prints(
        "gpu-units",
        &program,
        "\
Totals(total=502.0 km, left=-125124.0 s, low=1.0 m, high=2000.0 m, grown=2048.0 kg)\n\
Totals(total=502.0 km, left=-125124.0 s, low=1.0 m, high=2000.0 m, grown=2048.0 kg)\n\
0 0.18130351500000003 3598.7394707309745\n",
    )
}
