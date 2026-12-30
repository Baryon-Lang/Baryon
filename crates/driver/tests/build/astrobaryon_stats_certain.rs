//! Long lines clipped by `SigmaClip` along their axis on every core (roadmap 4.2.9.20): the same
//! values as `AstroPy`'s compiled steps leave, and the estimates of the background made of them.

use super::library_warnings::prints_and_warns;
use std::io;

/// What a clipper says of values that are not finite.
const INVALID: &str = "AstropyUserWarning: Input data contains invalid values (NaNs or infs), \
                       which were automatically clipped.\n";

/// The values left in a long line are those inside the bounds found one step after another.
#[test]
fn long_lines_keep_what_the_bounds_keep() -> io::Result<()> {
    prints_and_warns(
        "astrobaryon-stats-certain-line",
        include_str!("../fixtures/astrobaryon_stats_certain/line.byn"),
        "done\n",
        INVALID,
    )
}

/// The estimates of the background of an image, all of whose sums the cores share, are those that
/// Photutils 3.2.0 printed for `estimates.py`.
#[test]
fn estimates_of_a_whole_image_match_photutils() -> io::Result<()> {
    prints_and_warns(
        "astrobaryon-stats-certain-estimates",
        include_str!("../fixtures/astrobaryon_stats_certain/estimates.byn"),
        "55.6578266261955\n\
         55.65928053053053\n\
         55.66218833920058\n\
         55.66218833920058\n\
         55.661461387033086\n\
         55.658197638245184\n\
         2.9158316645968987\n\
         3.7126356344980844\n\
         3.038143590129799\n\
         27.628478656556684\n\
         55.657833160134025\n\
         55.65927964964965\n\
         55.66217262868089\n\
         55.66217262868089\n\
         55.661449383923085\n\
         55.65820542163683\n\
         2.915830005799123\n\
         3.7126382464899867\n\
         3.0381413386725566\n",
        INVALID,
    )
}
