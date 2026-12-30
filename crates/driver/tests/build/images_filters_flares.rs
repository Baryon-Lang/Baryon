//! `gradient_flare` of `images.filters`, the flare whose parts a program draws itself (roadmap
//! 4.8.10.33).

use super::images::printed;
use std::io;

/// The glow, the rays and the reflections put as much light at each place as their rules say, keep
/// the mode and the size of the picture, go by their seed, and refuse what they cannot do.
#[test]
fn flares_follow_their_rules() -> io::Result<()> {
    let found = printed(
        "images-flares",
        include_str!("../fixtures/images/flares.byn"),
        &[],
    )?;
    assert_eq!(found, FLARES);
    Ok(())
}

/// What `flares.byn` prints.
const FLARES: &str = "\
glow ['1.0000', '0.7500', '0.2500', '0.0125', '0.0000']
right to below True True
another hue 1.000 0.000
reach [1.0, 0.0] [1.0, 0.0]
True True True 
rays [True, False, False, False, True, True]
their light 0.167
discs True False True True False
corners True True False True
[(64, 64)] True True True (8, 6)
(8, 6)
(8, 6)
(8, 6)
True
True
a gradient needs a stop
a stop is from 0 to 1, not 1.5
unknown color specifier: 'whitish'
a gradient needs a stop
stops go from the start to the end
a reach needs a stop
a reach is 0 to 1, not 2.0
stops go from the start to the end
size is 0 to 1000000, not -1.0
rays is 0 to 1000, not 1001
thickness is 0 to 1, not 1.1
opacity is 0 to 1, not nan
a setting must be finite
count is 0 to 1000, not -1
sides is 3 to 100, not 2
size is 0 to 1000000, not inf
length is 0 to 1000000, not -1.0
a setting must be finite
a seed is at least 0, not -1
a setting must be finite
radius is 0 to 1000000, not 2000000.0
a setting must be finite
a setting must be finite
";
