//! The text of a unit in `AstroPy`'s formats, as `print(u.km / u.s)`, `f"{unit:latex}"` and
//! `unit.to_string("unicode")` write it. A unit is known when compiling, so each is a constant.
//!
//! The formats are `generic`, what `print` writes, `console`, `unicode`, `latex` and
//! `latex_inline`. `AstroPy`'s formats for files, such as `fits`, refuse some units, and the
//! checker says so before lowering.

use crate::table_files::values_of;
use crate::unit_names::symbol;
use types::{Exponent, Type, TypeDb, TypeKind, Unit};

/// How a unit's negative powers are written.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Fraction {
    /// As they are, `km s-1`.
    None,
    /// After a slash, `km / s`.
    Inline,
    /// Under a line, `\frac{km}{s}` or three lines of text.
    Multiline,
}

/// One of the formats: what separates and raises units in it.
struct Style {
    /// Between two units, and between the number and the first.
    space: &'static str,
    /// Between a number and its power of ten; empty for `generic`, which writes `1e-07`.
    times: &'static str,
    /// What the line of a multiline fraction is drawn with; empty for LaTeX, which draws it.
    line: &'static str,
}

/// `unit` as `AstroPy`'s `unit.to_string(format, fraction=fraction)` writes it, or `None` when
/// `format` or `fraction` is not one of the names this module knows. `fraction` is the empty text
/// for the format's own way, or `False`, `True`, `inline` or `multiline`.
pub(crate) fn written(unit: &Unit, format: &str, fraction: &str) -> Option<String> {
    let (own, style) = match format {
        "" | "generic" => (Fraction::Inline, Style::new(" ", "", "")),
        "console" => (Fraction::None, Style::new(" ", "*", "-")),
        "unicode" => (Fraction::None, Style::new(" ", "×", "─")),
        "latex" => (Fraction::Multiline, Style::new(r"\,", r" \times ", "")),
        "latex_inline" => (Fraction::None, Style::new(r"\,", r" \times ", "")),
        _ => return None,
    };
    let fraction = match fraction {
        "" => own,
        "False" => Fraction::None,
        "True" | "inline" => Fraction::Inline,
        "multiline" if style.times.is_empty() => Fraction::Inline,
        "multiline" => Fraction::Multiline,
        _ => return None,
    };
    let format = if format.is_empty() { "generic" } else { format };
    let text = style.unit(unit, format, fraction);
    Some(if format.starts_with("latex") {
        format!(r"$\mathrm{{{text}}}$")
    } else {
        text
    })
}

/// The unit of a table's column of `element`s as `unit.to_string("latex_inline")` writes it, for
/// the tables of a paper; empty for a column without one.
pub(crate) fn unit_of_column<'db>(db: &'db dyn TypeDb, element: Type<'db>) -> String {
    match values_of(db, element).0.kind(db) {
        TypeKind::Quantity { unit, .. } if !unit.to_string().is_empty() => {
            written(unit, "latex_inline", "").unwrap_or_default()
        }
        _ => String::new(),
    }
}

impl Style {
    /// The style with these three texts.
    fn new(space: &'static str, times: &'static str, line: &'static str) -> Self {
        Self { space, times, line }
    }

    /// The number of `unit` and its names in `format`, and the reference of a logarithm that has
    /// one after them in parentheses, `mag(ct / s)`.
    fn unit(&self, unit: &Unit, format: &str, fraction: Fraction) -> String {
        let named = self.product(unit, format, fraction);
        match unit.reference() {
            Some(reference) => {
                Self::counted_from(&named, &self.product(reference, format, fraction), format)
            }
            None => named,
        }
    }

    /// The logarithm `named` with its reference in parentheses, which stand beside the line of a
    /// fraction of three lines of text.
    fn counted_from(named: &str, reference: &str, format: &str) -> String {
        if format.starts_with("latex") {
            return format!(r"{named}\left({reference}\right)");
        }
        let lines: Vec<&str> = reference.split('\n').collect();
        if let [over, line, under] = lines.as_slice() {
            let margin = " ".repeat(named.chars().count() + 1);
            return format!("{margin}{over}\n{named}({line})\n{margin}{under}");
        }
        format!("{named}({reference})")
    }

    /// The number of `unit` and its names in `format`.
    fn product(&self, unit: &Unit, format: &str, fraction: Fraction) -> String {
        let mut scale = if unit.scale().to_bits() == 1.0_f64.to_bits() {
            String::new()
        } else {
            self.number(unit.scale(), format)
        };
        if unit.factors().is_empty() {
            return scale;
        }
        if !scale.is_empty() {
            scale.push_str(self.space);
        }
        let mut factors: Vec<&(String, Exponent)> = unit.factors().iter().collect();
        // `AstroPy` sorts `%` by its name in full.
        let name = |factor: &(String, Exponent)| factor.0.replace('%', "percent");
        factors.sort_by(|left, right| {
            let powers = right.1.cmp(&left.1);
            powers.then_with(|| name(left).cmp(&name(right)))
        });
        let (above, below): (Vec<_>, Vec<_>) =
            factors.iter().partition(|(_, power)| power.is_positive());
        if fraction == Fraction::None || below.is_empty() {
            return scale + &self.names(&factors, format, false);
        }
        let over = if above.is_empty() {
            "1".to_owned()
        } else {
            self.names(&above, format, false)
        };
        let under = self.names(&below, format, true);
        if fraction == Fraction::Multiline {
            return self.stacked(&scale, &over, &under);
        }
        let under = if below.len() > 1 {
            format!("({under})")
        } else {
            under
        };
        if !scale.is_empty() && above.is_empty() {
            return format!("{scale}/ {under}");
        }
        format!("{scale}{over} / {under}")
    }

    /// A fraction with a line: LaTeX's `\frac`, or three lines of text with the shorter part in
    /// the middle and the number beside the line.
    fn stacked(&self, scale: &str, over: &str, under: &str) -> String {
        if self.line.is_empty() {
            return format!(r"{scale}\frac{{{over}}}{{{under}}}");
        }
        let width = over.chars().count().max(under.chars().count());
        let margin = " ".repeat(scale.chars().count());
        format!(
            "{margin}{over:^width$}\n{scale}{}\n{margin}{under:^width$}",
            self.line.repeat(width)
        )
    }

    /// `factors` in `format`, each name with its power, or with the opposite power when
    /// `negated`, as under a fraction's line.
    fn names(&self, factors: &[&(String, Exponent)], format: &str, negated: bool) -> String {
        let written = factors.iter().map(|(name, power)| {
            let power = if negated { power.negated() } else { *power };
            named(name, power, format)
        });
        written.collect::<Vec<String>>().join(self.space)
    }

    /// The number `scale` in `format`: `1e-07` in `generic`, with six digits, and
    /// `1.5×10⁻⁷` in the others, with eight.
    fn number(&self, scale: f64, format: &str) -> String {
        if self.times.is_empty() {
            return general(scale, 6);
        }
        let text = general(scale, 8);
        let minus = |text: &str| {
            if format == "unicode" {
                text.replace('-', "−")
            } else {
                text.to_owned()
            }
        };
        let Some((digits, power)) = text.split_once('e') else {
            return minus(&text);
        };
        let negative = power.starts_with('-');
        let size = power.trim_start_matches(['+', '-', '0']);
        let power = raised(
            &format!("{}{size}", if negative { "-" } else { "" }),
            format,
        );
        format!("{}{}10{power}", minus(digits), self.times)
    }
}

/// The unit `name` to `power` in `format`, with its symbol there: `M_{\odot}`, `°`.
fn named(name: &str, power: Exponent, format: &str) -> String {
    let symbols = symbol(name);
    let shown = match (format, symbols) {
        ("latex" | "latex_inline", Some((latex, _))) => latex.to_owned(),
        ("latex" | "latex_inline", None) => name.replace('_', r"\_"),
        ("unicode", Some((_, unicode))) => unicode.to_owned(),
        _ => name.to_owned(),
    };
    if power == Exponent::ONE {
        return shown;
    }
    // A symbol that is itself raised, such as a degree's, gives way to the name.
    let already = match format {
        "unicode" => matches!(shown.as_str(), "°" | "e⁻" | "″" | "′" | "ʰ"),
        "latex" | "latex_inline" => {
            shown.ends_with('}')
                && shown
                    .rfind('{')
                    .is_some_and(|at| shown[..at].ends_with('^'))
        }
        _ => false,
    };
    let shown = if already { name.to_owned() } else { shown };
    if format == "generic" {
        return shown + &power.as_suffix();
    }
    let power = if power.denominator() == 1 {
        power.numerator().to_string()
    } else {
        format!("{}/{}", power.numerator(), power.denominator())
    };
    shown + &raised(&power, format)
}

/// `number` written as a power in `format`: `^2`, `²` or `^{2}`.
fn raised(number: &str, format: &str) -> String {
    match format {
        "unicode" => number
            .chars()
            .map(|letter| match letter {
                '0' => '⁰',
                '1' => '¹',
                '2' => '²',
                '3' => '³',
                '4' => '⁴',
                '5' => '⁵',
                '6' => '⁶',
                '7' => '⁷',
                '8' => '⁸',
                '9' => '⁹',
                '-' => '⁻',
                '/' => '⸍',
                other => other,
            })
            .collect(),
        "console" => format!("^{number}"),
        _ => format!("^{{{number}}}"),
    }
}

/// `number` with `digits` digits, as Python's `format(number, ".6g")` writes it: plain between
/// 0.0001 and ten to the power `digits`, else with an exponent, and no zeros at the end.
fn general(number: f64, digits: usize) -> String {
    let scientific = format!("{number:.*e}", digits - 1);
    let Some((mantissa, power)) = scientific.split_once('e') else {
        return scientific;
    };
    let shorter = |text: &str| {
        if text.contains('.') {
            text.trim_end_matches('0').trim_end_matches('.').to_owned()
        } else {
            text.to_owned()
        }
    };
    let power: i32 = power.parse().unwrap_or_default();
    let last = i32::try_from(digits).unwrap_or(i32::MAX) - 1;
    if (-4..=last).contains(&power) {
        let places = usize::try_from(last - power).unwrap_or_default();
        return shorter(&format!("{number:.places$}"));
    }
    let sign = if power < 0 { '-' } else { '+' };
    format!("{}e{sign}{:02}", shorter(mantissa), power.unsigned_abs())
}
