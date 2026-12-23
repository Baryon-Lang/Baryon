//! Finds the arrays a loop walks pixel by pixel, for one more version of the loop (roadmap
//! 2.16).
//!
//! A color image is an array of shape `(height, width, 3)`: the red, green and blue of a pixel
//! lie side by side, and a loop over the pixels names each by a constant,
//!
//! ```python
//! for x in range(image.shape[1]):
//!     out[y, x, 0] = u8(image[y, x, 0] * gain)
//!     out[y, x, 1] = u8(image[y, x, 1] * gain)
//!     out[y, x, 2] = u8(image[y, x, 2] * gain)
//! ```
//!
//! From one pixel to the next is 3 elements, but the loop reads that stride from the array's
//! header, and LLVM vectorizes elements that lie apart only by a constant it knows. So the `unit`
//! module tests before the loop that the stride is 3, and LLVM puts the constant in its place in
//! the copy that test leads to.
//!
//! The stride expected is one more than the largest constant the loop names, which is the number
//! of channels when it names them all. When it is not, as in a loop over the colors of an image
//! that also has an opacity, the test fails and the loop runs as it would have. A wrong guess
//! costs a test, never a result.

use crate::loops::CountedLoop;
use crate::unit::places;
use mir::{
    Body, Check, ConstantValue, Local, Operand, Place, Projection, Rvalue, StatementKind,
    TerminatorKind,
};

/// The most elements in a pixel. LLVM's vectors of elements further apart cost more to gather
/// than they gain.
const LARGEST_PIXEL: i128 = 4;

/// The arrays among `arrays`, each with its rank, that `counted` walks pixel by pixel: every
/// index names a constant in the last dimension, and something else in the one before it, whose
/// stride should be the number returned. None in a loop that still checks an index, which
/// nothing makes faster.
pub(crate) fn pixels(
    body: &Body<'_>,
    counted: &CountedLoop<'_>,
    arrays: &[(Place, u32)],
) -> Vec<(Place, u32, i128)> {
    let checks = counted.blocks.iter().any(|&block| {
        matches!(
            body.blocks[block].terminator.kind,
            TerminatorKind::Assert {
                check: Check::IndexInBounds { .. },
                ..
            }
        )
    });
    if checks {
        return Vec::new();
    }
    let places = places(body, counted);
    let mut found = Vec::new();
    for (array, rank) in arrays.iter().filter(|(_, rank)| *rank >= 2) {
        let depth = array.projections.len();
        let largest = places
            .iter()
            .filter(|place| {
                place.local == array.local && place.projections.starts_with(&array.projections)
            })
            .filter_map(|place| match place.projections.get(depth) {
                Some(Projection::Index(indices)) => Some(indices),
                _ => None,
            })
            .map(|indices| match indices.as_slice() {
                [.., pixel, channel] if constant(body, *pixel).is_none() => {
                    constant(body, *channel)
                }
                _ => None,
            })
            .try_fold(0, |largest: i128, channel| Some(largest.max(channel?)));
        if let Some(largest @ 1..LARGEST_PIXEL) = largest {
            found.push((array.clone(), rank - 2, largest + 1));
        }
    }
    found
}

/// The integer `local` always holds, when the one statement that writes it assigns a constant.
fn constant(body: &Body<'_>, local: Local) -> Option<i128> {
    let mut held = None;
    for block in &body.blocks {
        for statement in &block.statements {
            let StatementKind::Assign(place, rvalue) = &statement.kind else {
                continue;
            };
            if place.local != local {
                continue;
            }
            let Rvalue::Use(Operand::Constant(value)) = rvalue else {
                return None;
            };
            let ConstantValue::Integer(value) = value.value else {
                return None;
            };
            // A copied loop assigns its temporaries again, the same constant each time.
            if held.replace(value).is_some_and(|earlier| earlier != value) {
                return None;
            }
        }
    }
    held
}
