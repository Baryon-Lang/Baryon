//! `astrobaryon.visualization.wcsaxes.utils` (roadmap 4.2.10.7) against what `AstroPy` 8.0.3 printed for
//! the same program.

use super::examples::prints;
use std::io;

/// 400 steps between ticks of each kind, over ten powers of ten, are `AstroPy`'s.
#[test]
fn steps_match_astropy() -> io::Result<()> {
    prints(
        "axis-steps",
        include_str!("../fixtures/axis_steps/steps.byn"),
        include_str!("../fixtures/axis_steps/steps.txt"),
    )
}
