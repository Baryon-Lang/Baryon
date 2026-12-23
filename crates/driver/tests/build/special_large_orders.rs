//! `special` at degrees in the thousands, where the value fits an `f64` but a part of it does
//! not (roadmap 1.9.2152): `sph_harm_y`. Each true value is mpmath's at 60 digits; the test
//! fails without its fix.

use super::special_sweep::matches;
use std::io;

/// `sph_harm_y` at a large degree (issue #2322): sinᵐθ, the start of its recurrence, underflowed
/// to 0, and with it every value above, of ordinary size in the first two lines.
#[test]
fn sph_harm_y_at_a_large_degree() -> io::Result<()> {
    let program = "\
from special import sph_harm_y


def main():
    print(sph_harm_y(2400, 600, 0.25, 0.0).real)
    print(sph_harm_y(5000, 1500, 0.35, 0.0).real)
    print(sph_harm_y(154, -126, 0.0026790004884507247, 0.0).real)
";
    matches(
        "special-large-orders-sph-harm-y",
        program,
        &[
            (0.429_372_110_620_694_5, 5e-12),
            (0.780_421_716_714_267_2, 5e-12),
            (1.531_553_680_094_244_5e-305, 1e-12),
        ],
    )
}
