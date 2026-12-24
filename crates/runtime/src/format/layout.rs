//! Putting a formatted number or text together: its sign, its digits in groups, and the padding to
//! its width. Each text is measured first and then written once.

use super::FormatSpec;

/// The sign a number is written with: `-` when `negative`, and otherwise what the
/// specification asks for.
pub(super) fn sign(negative: bool, spec: &FormatSpec) -> &'static str {
    match (negative, spec.sign) {
        (true, _) => "-",
        (false, b'+') => "+",
        (false, b' ') => " ",
        _ => "",
    }
}

/// A number from its parts, grouped and padded: the sign and the prefix such as `0x`, the integer
/// `digits`, then `rest`, such as the point and decimals. `group` is how many digits a separator
/// follows. Zero padding goes between the prefix and the digits, grouped too, as in Python.
pub(super) fn number(
    [sign, prefix]: [&str; 2],
    digits: &str,
    rest: &str,
    group: usize,
    spec: &FormatSpec,
) -> String {
    let grouped_length = |count: usize| {
        if spec.grouping == 0 || count == 0 {
            count
        } else {
            count + (count - 1) / group
        }
    };
    // Zeros that pad after the sign are grouped too, written with `0` or as the fill of `=`.
    let zero_padded =
        (spec.zero == 1 && spec.align == 0) || (spec.fill == u32::from(b'0') && spec.align == b'=');
    let mut count = digits.len();
    if zero_padded {
        // Lengthen the digits until the whole number, grouped, fills the width: the fewest
        // digits whose grouped length, one separator per `group` after the first, reaches it.
        // Counted, not grown a zero at a time, which took time and memory growing as the square
        // of the width (roadmap 1.9.922).
        let width = usize::try_from(spec.width).unwrap_or(0);
        let fixed = sign.chars().count() + prefix.len() + rest.chars().count();
        let wanted = width.saturating_sub(fixed);
        count = count.max(if spec.grouping == 0 {
            wanted
        } else {
            wanted.saturating_mul(group) / (group + 1)
        });
        while grouped_length(count) < wanted {
            count += 1;
        }
    }
    let zeros = std::iter::repeat_n('0', count - digits.len());
    let mut body = String::with_capacity(grouped_length(count) + rest.len());
    if spec.grouping == 0 {
        body.extend(zeros);
        body.push_str(digits);
    } else {
        for (position, digit) in zeros.chain(digits.chars()).enumerate() {
            if position > 0 && (count - position).is_multiple_of(group) {
                body.push(char::from(spec.grouping));
            }
            body.push(digit);
        }
    }
    body.push_str(rest);
    // The prefix goes with the sign, so `=` pads after both: `+0x        1`.
    pad(&body, [sign, prefix], spec, b'>')
}

/// `body` after the two parts of `before`, a sign and a prefix, padded to the specification's
/// width with its fill character where its alignment says; `default` is the alignment when the
/// specification gives none.
pub(super) fn pad(body: &str, before: [&str; 2], spec: &FormatSpec, default: u8) -> String {
    let before_length: usize = before.iter().map(|part| part.chars().count()).sum();
    let width = usize::try_from(spec.width).unwrap_or(0);
    let missing = width.saturating_sub(before_length + body.chars().count());
    let fill = char::from_u32(spec.fill).unwrap_or(' ');
    let (fill, align) = match (spec.zero, spec.align) {
        // `0` pads a number after its sign, and text, which has none, at its end.
        (1, 0) => (
            if fill == ' ' { '0' } else { fill },
            if default == b'<' { b'<' } else { b'=' },
        ),
        (_, 0) => (fill, default),
        (_, align) => (fill, align),
    };
    // How much of the padding goes before everything, after `before`, and after everything.
    let (start, middle, end) = match align {
        b'<' => (0, 0, missing),
        b'^' => (missing / 2, 0, missing - missing / 2),
        b'=' => (0, missing, 0),
        _ => (missing, 0, 0),
    };
    let padding = |count| std::iter::repeat_n(fill, count);
    let bytes = before[0].len() + before[1].len() + body.len() + missing * fill.len_utf8();
    let mut text = String::with_capacity(bytes);
    text.extend(padding(start));
    text.push_str(before[0]);
    text.push_str(before[1]);
    text.extend(padding(middle));
    text.push_str(body);
    text.extend(padding(end));
    text
}
