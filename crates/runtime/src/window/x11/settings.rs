//! The desktop's scale, from the settings a desktop leaves with the X server.

/// The dots in an inch that a scale of 1 stands for.
const PLAIN: f64 = 96.0;

/// How many pixels a desktop with the settings `resources` wants for each unit of a design,
/// 1 when it does not say: `Xft.dpi`, which GNOME, KDE and others set, over 96.
pub(super) fn scale(resources: &str) -> f64 {
    resources
        .lines()
        .find_map(|line| line.strip_prefix("Xft.dpi:"))
        .and_then(|dots| dots.trim().parse::<f64>().ok())
        .map(|dots| dots / PLAIN)
        .filter(|scale| (0.5..=8.0).contains(scale))
        .unwrap_or(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A desktop's scale is read, and a missing or senseless one is 1.
    #[test]
    fn the_scale_comes_from_the_settings() {
        let close = |resources, expected: f64| (scale(resources) - expected).abs() < 1e-12;
        assert!(close("Xcursor.size:\t48\nXft.dpi:\t192\n", 2.0));
        assert!(close("Xft.dpi: 0", 1.0));
        assert!(close("Xft.dpi: many", 1.0));
        assert!(close("", 1.0));
    }
}
