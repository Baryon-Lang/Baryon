//! Numbers with units in the loops over device arrays (roadmap 4.5.9), and device
//! arrays with a unit (4.5.10).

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

/// Arrays with a unit keep it on the GPU: every copy, slices and `zeros_like` among them, elements
/// read, stored in another unit, added to and reduced, a struct's fields, items of a list, an
/// owned argument whose unit is spelled another way, and a swap. The numbers are the host's.
#[test]
fn arrays_keep_their_units() -> io::Result<()> {
    prints(
        "gpu-unit-arrays",
        r"import gpu
import math
from astrobaryon import units as u
from gpu import DeviceArray, DeviceError


class Gas(Struct):
    height: Quantity[DeviceArray[f64, 1], u.km]
    energy: Quantity[DeviceArray[f64, 2], u.J]


def fall(
    height: Quantity[DeviceArray[f64, 1], u.km], mass: Quantity[DeviceArray[f64, 1], u.kg],
    out: InOut[Quantity[DeviceArray[f64, 2], u.J]],
) -> Raises[Quantity[u.MJ], DeviceError]:
    g = 9.81 * u.m / u.s**2
    total = 0.0 * u.MJ
    for i in prange(len(height)):
        e = mass[i] * g * height[i]
        out[i, 0] = e
        out[i, 1] = 2.0 * e
        out[i, 1] += 1.0 * u.kJ
        out[i, 2] = height[i].to_value(u.m) * u.J
        total += e
    return total


def reset(gas: InOut[Gas]) -> Raises[None, DeviceError]:
    for i in prange(gas.height.shape[0]):
        gas.height[i] = 5.0 * u.m
        gas.energy[i, 0] = gas.height[i] * (1.0 * u.N)


def moved(d: Owned[Quantity[DeviceArray[f64, 2], u.N * u.m]]) -> Quantity[DeviceArray[f64, 2], u.J]:
    return d


def pick[T: Copy](d: DeviceArray[T, 1]) -> int:
    return len(d)


def reset_all(many: InOut[list[Quantity[DeviceArray[f64, 1], u.km]]]) -> Raises[None, DeviceError]:
    for k in range(len(many)):
        gpu.copy_into(many[k], Array.zeros(300) * u.km)


def main() -> Raises[None, DeviceError]:
    n = 300
    height = Array.linspace(0.0, 3.0, n) * u.km
    mass = (Array.zeros(n) + 2.0) * u.kg
    h = gpu.to_device(height)
    out = gpu.to_device(Array.zeros((n, 3)) * u.J)
    print(fall(h, gpu.to_device(mass), out))
    back = out.to_host()
    print(back[299, :], back.unit, back[:, 1].sum())
    print(h.shape, h.size, len(h), h.unit)
    part = h[10:12].to_host()
    print(part)
    gpu.copy_into(h[0:2], part)
    copied = h.copy()
    empty = gpu.zeros_like(copied)
    print(copied[:3].to_host(), empty.to_host().sum())
    gas = Gas(copied, moved(out))
    reset(gas)
    print(gas.height.to_host()[7], gas.energy.to_host()[7, 0])
    gpu.copy_into(height, h)
    print(height[0])
    plain = gpu.to_device(height.value)
    for i in prange(n):
        plain[i] = math.sin(h[i].value)
    print(plain.to_host()[299])
    many = [h, gpu.to_device(height)]
    reset_all(many)
    here, there = gpu.to_device(mass), gpu.to_device(mass)
    here, there = there, here
    print(len(many), here[:1].to_host())
",
        "\
8.829 MJ\n\
[ 58860. 118720.   3000.] J J 17958000.0 J\n\
(300,) 300 300 km\n\
[0.10033445 0.11036789] km\n\
[0.10033445 0.11036789 0.02006689] km 0.0 km\n\
0.005 km 5.0 J\n\
0.10033444816053512 km\n\
0.1411200080598672\n\
2 [2.] kg\n",
    )
}
