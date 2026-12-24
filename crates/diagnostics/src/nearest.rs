//! The name a misspelled one was probably meant to be, for a "did you mean" note.

/// The name among `names` that `wanted` was probably meant to be, or `None` when none is close.
///
/// A name that differs from `wanted` in capitals alone is the closest. After those, the closest
/// is the one with the fewest slips of the keyboard between the two: a letter left out, added,
/// changed or swapped with the next one, each counted once. One slip is allowed for every three
/// characters of `wanted`, so a name of one or two letters, which is one slip from many others,
/// matches by its capitals only. Of several that are equally close, the first in alphabetical
/// order is returned, so the same mistake always gets the same message.
///
/// Cost: about the length of `wanted` times the length of each name, so call it for a name that
/// was not found, never to find one.
///
/// ```
/// use diagnostics::nearest;
///
/// let names = ["sqrt", "sin", "sinh", "floor"];
/// assert_eq!(nearest("sqtr", names), Some("sqrt"));
/// assert_eq!(nearest("Floor", names), Some("floor"));
/// assert_eq!(nearest("solve", names), None);
/// ```
#[must_use]
pub fn nearest<'a>(wanted: &str, names: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    let letters: Vec<char> = wanted.chars().collect();
    let allowed = letters.len() / 3;
    names
        .into_iter()
        .filter_map(|name| {
            if name.to_lowercase() == wanted.to_lowercase() {
                return Some((0, name));
            }
            let other: Vec<char> = name.chars().collect();
            if other.len().abs_diff(letters.len()) > allowed {
                return None;
            }
            let slips = slips(&letters, &other);
            (slips <= allowed).then_some((slips, name))
        })
        .min()
        .map(|(_, name)| name)
}

/// The fewest slips that turn `from` into `to`, where a slip leaves out, adds or changes one
/// letter, or swaps two neighbours, and no letter takes part in two: the optimal string
/// alignment distance.
fn slips(from: &[char], to: &[char]) -> usize {
    // `row[j]` is the count for the letters of `from` read so far and the first `j` of `to`;
    // `last` and `before` are the rows one and two letters of `from` earlier.
    let mut before = vec![0; to.len() + 1];
    let mut last: Vec<usize> = (0..=to.len()).collect();
    for (i, &letter) in from.iter().enumerate() {
        let mut row = vec![i + 1];
        for (j, &other) in to.iter().enumerate() {
            let changed = last[j] + usize::from(letter != other);
            let mut fewest = changed.min(last[j + 1] + 1).min(row[j] + 1);
            if i > 0 && j > 0 && letter == to[j - 1] && from[i - 1] == other {
                fewest = fewest.min(before[j - 1] + 1);
            }
            row.push(fewest);
        }
        before = last;
        last = row;
    }
    last[to.len()]
}

#[cfg(test)]
mod tests {
    use super::nearest;

    #[test]
    fn each_kind_of_slip_counts_once() {
        let names = ["interpolate"];
        for wanted in ["interplate", "interpollate", "interpolote", "interploate"] {
            assert_eq!(nearest(wanted, names), Some("interpolate"), "{wanted}");
        }
    }

    #[test]
    fn a_longer_name_may_have_more_slips() {
        assert_eq!(nearest("sinn", ["sin"]), Some("sin"));
        assert_eq!(nearest("snni", ["sin"]), None);
        assert_eq!(nearest("intrplte", ["interpolate"]), None);
        assert_eq!(nearest("interplte", ["interpolate"]), Some("interpolate"));
    }

    #[test]
    fn a_short_name_matches_by_its_capitals_only() {
        assert_eq!(nearest("pI", ["pi"]), Some("pi"));
        assert_eq!(nearest("pj", ["pi"]), None);
        assert_eq!(nearest("", ["pi"]), None);
    }

    #[test]
    fn capitals_come_first_then_the_fewest_slips_then_the_alphabet() {
        assert_eq!(nearest("Time", ["Tile", "time"]), Some("time"));
        assert_eq!(nearest("cosine", ["cosines", "cosmic"]), Some("cosines"));
        assert_eq!(nearest("fan", ["tan", "fin"]), Some("fin"));
    }

    #[test]
    fn letters_outside_ascii_count_as_one() {
        assert_eq!(nearest("größe", ["grösse"]), None);
        assert_eq!(nearest("größen", ["größe"]), Some("größe"));
    }
}
