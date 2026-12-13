//! Shared IEEE-754 comparison and payload-verification helpers for the `erfa` oracle suite.
//!
//! Used by both tranche 1 (`3.100.14`) and tranche 2 (`3.100.15`) submodules to validate
//! floating-point bits, `Astrom` struct layouts, calendar/sexagesimal tuples, integer tuples,
//! silent warnings, and `ErfaError` messages against pre-computed `pyerfa 2.0.1.5` fixtures.

use serde_json::Value;

/// Total number of `f64` slots in Baryon's `Astrom` struct (matching `eraASTROM`).
pub(crate) const ASTROM_F64_COUNT: usize = 31;

/// Index boundary separating space/ICRS-CIRS fields (`0..21`) from terrestrial fields (`21..31`).
const ASTROM_SPACE_END: usize = 21;

/// Index of `Astrom.phi`, which ERFA never populates in `apco`, `apco13`, or `apio`.
const ASTROM_PHI_INDEX: usize = 22;

/// Subset of `Astrom` fields populated by a given ERFA routine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AstromMode {
    /// All fields populated except `phi` (index 22), which must be `0.0` (`apco`, `apco13`).
    Full,
    /// Only space/ICRS-CIRS fields (`0..21`) populated; terrestrial fields (`21..31`) must be
    /// `0.0`.
    SpaceOnly,
    /// Only terrestrial/observed fields (`21` and `23..31`) populated; `0..21` and `22` must be
    /// `0.0`.
    TerrestrialOnly,
}

impl AstromMode {
    /// Parses a manifest `"mode"` tag (`"full"`, `"space"`, `"terrestrial"`).
    ///
    /// # Errors
    ///
    /// Returns an error if `mode` is not one of the three known mode tags.
    pub(crate) fn parse(mode: &str) -> Result<Self, String> {
        match mode {
            "full" => Ok(Self::Full),
            "space" => Ok(Self::SpaceOnly),
            "terrestrial" => Ok(Self::TerrestrialOnly),
            other => Err(format!("unknown Astrom mode `{other}`")),
        }
    }
}

/// Decodes a lowercase hexadecimal string into raw bytes.
///
/// # Errors
///
/// Returns an error if `hex` has an odd length or contains non-hexadecimal digits.
pub(crate) fn decode_hex(hex: &str) -> Result<Vec<u8>, String> {
    if !hex.len().is_multiple_of(2) {
        return Err(format!("odd hex length {}", hex.len()));
    }
    let mut bytes = Vec::with_capacity(hex.len() / 2);
    for pair in hex.as_bytes().chunks_exact(2) {
        let hi = hex_nibble(pair[0])?;
        let lo = hex_nibble(pair[1])?;
        bytes.push((hi << 4) | lo);
    }
    Ok(bytes)
}

/// Converts one ASCII hex digit into its `0..=15` nibble value.
///
/// # Errors
///
/// Returns an error for non-hexadecimal bytes.
fn hex_nibble(byte: u8) -> Result<u8, String> {
    match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        b'A'..=b'F' => Ok(byte - b'A' + 10),
        _ => Err(format!("invalid hex digit `{}`", byte as char)),
    }
}

/// Decodes little-endian IEEE-754 `f64` values from a hexadecimal string.
///
/// # Errors
///
/// Returns an error if the decoded byte count is not a multiple of 8 or the hex is malformed.
pub(crate) fn decode_f64_vec(hex: &str) -> Result<Vec<f64>, String> {
    let bytes = decode_hex(hex)?;
    if !bytes.len().is_multiple_of(8) {
        return Err(format!("expected multiple of 8 bytes, got {}", bytes.len()));
    }
    Ok(bytes
        .chunks_exact(8)
        .map(|chunk| {
            f64::from_le_bytes([
                chunk[0], chunk[1], chunk[2], chunk[3], chunk[4], chunk[5], chunk[6], chunk[7],
            ])
        })
        .collect())
}

/// Compares two `f64` values under ERFA's platform accuracy rule (`docs/reference/erfa.md`).
///
/// On Linux (glibc), requires exact IEEE-754 bit equality (treating any two `NaN`s as equal).
/// On non-Linux targets (such as macOS Apple `libm`), treats matching `NaN`s and same-signed
/// infinities as equal and allows `1e-14 * want.abs().max(1.0)` slack for finite values.
///
/// # Errors
///
/// Returns a diagnostic string if `got` diverges from `want` beyond the platform tolerance.
pub(crate) fn check_f64_erfa(label: &str, got: f64, want: f64) -> Result<(), String> {
    if want.is_nan() {
        return if got.is_nan() {
            Ok(())
        } else {
            Err(format!("{label}: got {got:?}, want NaN"))
        };
    }
    if got.is_nan() {
        return Err(format!("{label}: got NaN, want {want:?}"));
    }
    #[cfg(target_os = "linux")]
    {
        if got.to_bits() == want.to_bits() {
            Ok(())
        } else {
            Err(format!(
                "{label}: bit mismatch got {got:?} (0x{:016x}), want {want:?} (0x{:016x})",
                got.to_bits(),
                want.to_bits()
            ))
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        if got.is_infinite() || want.is_infinite() {
            return if got.is_infinite()
                && want.is_infinite()
                && got.is_sign_positive() == want.is_sign_positive()
            {
                Ok(())
            } else {
                Err(format!("{label}: got {got:?}, want {want:?}"))
            };
        }
        let diff = (got - want).abs();
        let bound = 1e-14 * want.abs().max(1.0);
        if diff <= bound {
            Ok(())
        } else {
            Err(format!(
                "{label}: got {got:?}, want {want:?} (diff {diff:.3e} > tol {bound:.3e})"
            ))
        }
    }
}

/// Compares an emitted IEEE-754 hex vector against an expected hex string.
///
/// # Errors
///
/// Returns a diagnostic string if lengths differ or any element violates [`check_f64_erfa`].
pub(crate) fn check_f64_slice(label: &str, got_hex: &str, want_hex: &str) -> Result<(), String> {
    let got_vals = decode_f64_vec(got_hex)?;
    let want_vals = decode_f64_vec(want_hex)?;
    if got_vals.len() != want_vals.len() {
        return Err(format!(
            "{label}: float count mismatch got {}, want {}",
            got_vals.len(),
            want_vals.len()
        ));
    }
    for (idx, (&got, &want)) in got_vals.iter().zip(&want_vals).enumerate() {
        check_f64_erfa(&format!("{label}[{idx}]"), got, want)?;
    }
    Ok(())
}

/// The `atoc13` cases whose result is the north celestial pole, declination `+π/2`.
const AT_POLE_CASES: [&str; 6] = [
    "atoc13/edge/j2000/R",
    "atoc13/edge/j2000/H",
    "atoc13/edge/j2000/A",
    "atoc13/edge/j2000/r",
    "atoc13/edge/j2000/h",
    "atoc13/edge/j2000/a",
];

/// How far apart, in radians, two directions at the pole may be off Linux: one microarcsecond,
/// the bound the chief designer set for angles on macOS (2026-12-13, card 169).
#[cfg(not(target_os = "linux"))]
const AT_POLE_SEPARATION: f64 = std::f64::consts::PI / 180.0 / 3_600_000_000.0;

/// Compares an `[ra, dec]` result at the north celestial pole.
///
/// Right ascension is undefined at the pole: a sub-ULP difference in the platform's `sin` or
/// `cos` is divided by `cos(dec)`, about 5e-15 there, so Apple `libm` moves `ra` by 1e-6 rad
/// while the direction moves by 1e-20 rad, and `pyerfa` itself moves `ra` by 1e-2 rad when its
/// input changes by one ULP. Linux still requires every bit, as [`check_f64_slice`] does;
/// elsewhere the two directions must lie within [`AT_POLE_SEPARATION`] of each other.
///
/// # Errors
///
/// Returns a diagnostic string if the result is not two numbers or the directions differ
/// beyond the platform's bound.
fn check_direction_at_pole(label: &str, got_hex: &str, want_hex: &str) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        check_f64_slice(label, got_hex, want_hex)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let got = decode_f64_vec(got_hex)?;
        let want = decode_f64_vec(want_hex)?;
        let ([got_ra, got_dec], [want_ra, want_dec]) = (got.as_slice(), want.as_slice()) else {
            return Err(format!(
                "{label}: expected `[ra, dec]`, got {got:?}, want {want:?}"
            ));
        };
        let unit = |ra: f64, dec: f64| [dec.cos() * ra.cos(), dec.cos() * ra.sin(), dec.sin()];
        let (a, b) = (unit(*got_ra, *got_dec), unit(*want_ra, *want_dec));
        let cross = [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ];
        let sine = cross.iter().map(|part| part * part).sum::<f64>().sqrt();
        let cosine = a.iter().zip(&b).map(|(x, y)| x * y).sum::<f64>();
        let separation = sine.atan2(cosine);
        if separation <= AT_POLE_SEPARATION {
            Ok(())
        } else {
            Err(format!(
                "{label}: got {got:?}, want {want:?} (separation {separation:.3e} rad > tol \
                 {AT_POLE_SEPARATION:.3e})"
            ))
        }
    }
}

/// Verifies a serialized `Astrom` (optionally followed by scalar `eo`) against `want_hex`.
///
/// Unused ERFA fields are verified to be exact `+0.0` (`to_bits() == 0`) in Baryon.
///
/// # Errors
///
/// Returns a diagnostic string if lengths differ, unused fields are non-zero, or active fields
/// diverge beyond [`check_f64_erfa`].
pub(crate) fn check_astrom(
    label: &str,
    got_hex: &str,
    want_hex: &str,
    mode: AstromMode,
    has_trailing_eo: bool,
) -> Result<(), String> {
    let expected_len = ASTROM_F64_COUNT + usize::from(has_trailing_eo);
    let got_vals = decode_f64_vec(got_hex)?;
    let want_vals = decode_f64_vec(want_hex)?;
    if got_vals.len() != expected_len || want_vals.len() != expected_len {
        return Err(format!(
            "{label}: expected {expected_len} floats for Astrom, got {} vs want {}",
            got_vals.len(),
            want_vals.len()
        ));
    }
    for idx in 0..ASTROM_F64_COUNT {
        let is_active = match mode {
            AstromMode::Full => idx != ASTROM_PHI_INDEX,
            AstromMode::SpaceOnly => idx < ASTROM_SPACE_END,
            AstromMode::TerrestrialOnly => idx >= ASTROM_SPACE_END && idx != ASTROM_PHI_INDEX,
        };
        if is_active {
            check_f64_erfa(&format!("{label}.f[{idx}]"), got_vals[idx], want_vals[idx])?;
        } else if got_vals[idx].to_bits() != 0 {
            return Err(format!(
                "{label}.f[{idx}]: expected unused field to be +0.0, got {:?} (0x{:016x})",
                got_vals[idx],
                got_vals[idx].to_bits()
            ));
        }
    }
    if has_trailing_eo {
        check_f64_erfa(
            &format!("{label}.eo"),
            got_vals[ASTROM_F64_COUNT],
            want_vals[ASTROM_F64_COUNT],
        )?;
    }
    Ok(())
}

/// Parses an integer array from a JSON manifest field.
///
/// # Errors
///
/// Returns an error if `node[key]` is missing or contains non-integer items.
fn json_i64_array(node: &Value, key: &str) -> Result<Vec<i64>, String> {
    let items = node[key]
        .as_array()
        .ok_or_else(|| format!("missing integer array `{key}`"))?;
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        out.push(
            item.as_i64()
                .ok_or_else(|| format!("non-integer element in `{key}`: {item}"))?,
        );
    }
    Ok(out)
}

/// Verifies a single emitted `CASE` payload against its manifest expectation object.
///
/// # Errors
///
/// Returns a diagnostic string if the emitted status, integers, sign, floats, or `ErfaError`
/// message do not match `case_node`.
pub(crate) fn verify_case_payload(case_node: &Value, payload: &str) -> Result<(), String> {
    let id = case_node["id"]
        .as_str()
        .ok_or_else(|| String::from("manifest case missing `id`"))?;
    let kind = case_node["kind"]
        .as_str()
        .ok_or_else(|| format!("{id}: missing `kind`"))?;
    if kind == "erfa_error" {
        let want_msg = case_node["message"]
            .as_str()
            .ok_or_else(|| format!("{id}: missing expected `message`"))?;
        let expected = format!("ERR\tErfaError\t{want_msg}");
        return if payload == expected {
            Ok(())
        } else {
            Err(format!("expected `{expected}`, got `{payload}`"))
        };
    }

    let ok_rest = payload
        .strip_prefix("OK\t")
        .ok_or_else(|| format!("expected OK payload, got `{payload}`"))?;
    match kind {
        "f64s" => {
            let want_hex = case_node["hex"]
                .as_str()
                .ok_or_else(|| format!("{id}: missing `hex`"))?;
            if AT_POLE_CASES.contains(&id) {
                check_direction_at_pole(id, ok_rest, want_hex)
            } else {
                check_f64_slice(id, ok_rest, want_hex)
            }
        }
        "astrom" | "astrom_f64" => {
            let mode = AstromMode::parse(
                case_node["mode"]
                    .as_str()
                    .ok_or_else(|| format!("{id}: missing `mode`"))?,
            )?;
            let want_hex = case_node["hex"]
                .as_str()
                .ok_or_else(|| format!("{id}: missing `hex`"))?;
            check_astrom(id, ok_rest, want_hex, mode, kind == "astrom_f64")
        }
        "d2tf" => verify_sign_hmsf(id, case_node, ok_rest),
        "jd2cal" => verify_jd2cal(id, case_node, ok_rest),
        "d2dtf" | "ints" => verify_ints_only(id, case_node, ok_rest),
        "fairhead_len" => {
            let want_len = case_node["len"]
                .as_i64()
                .ok_or_else(|| format!("{id}: missing `len`"))?;
            let got_len: i64 = ok_rest
                .parse()
                .map_err(|err| format!("{id}: bad len `{ok_rest}`: {err}"))?;
            if got_len == want_len {
                Ok(())
            } else {
                Err(format!("got length {got_len}, want {want_len}"))
            }
        }
        other => Err(format!("{id}: unsupported fixture kind `{other}`")),
    }
}

/// Verifies `d2tf` / `a2af` / `a2tf` output formatted as `<sign>\t<i0>\t<i1>\t<i2>\t<i3>`.
///
/// # Errors
///
/// Returns a diagnostic string if the sign or any integer component differs.
fn verify_sign_hmsf(id: &str, case_node: &Value, ok_rest: &str) -> Result<(), String> {
    let parts: Vec<&str> = ok_rest.split('\t').collect();
    if parts.len() != 5 {
        return Err(format!("{id}: expected 5 fields, got `{ok_rest}`"));
    }
    let want_sign = case_node["sign"]
        .as_str()
        .ok_or_else(|| format!("{id}: missing `sign`"))?;
    if parts[0] != want_sign {
        return Err(format!(
            "sign mismatch: got `{}`, want `{want_sign}`",
            parts[0]
        ));
    }
    let want_ints = json_i64_array(case_node, "ints")?;
    compare_int_tokens(id, &parts[1..], &want_ints)
}

/// Verifies `jd2cal` output formatted as `<year>\t<month>\t<day>\t<fd_hex>`.
///
/// # Errors
///
/// Returns a diagnostic string if calendar integers or the day fraction diverge.
fn verify_jd2cal(id: &str, case_node: &Value, ok_rest: &str) -> Result<(), String> {
    let parts: Vec<&str> = ok_rest.split('\t').collect();
    if parts.len() != 4 {
        return Err(format!("{id}: expected 4 fields, got `{ok_rest}`"));
    }
    let want_ints = json_i64_array(case_node, "ints")?;
    compare_int_tokens(id, &parts[..3], &want_ints)?;
    let want_hex = case_node["hex"]
        .as_str()
        .ok_or_else(|| format!("{id}: missing `hex`"))?;
    check_f64_slice(id, parts[3], want_hex)
}

/// Verifies integer tuple outputs formatted as `<i0>\t<i1>...`.
///
/// # Errors
///
/// Returns a diagnostic string if token counts or integer values diverge.
fn verify_ints_only(id: &str, case_node: &Value, ok_rest: &str) -> Result<(), String> {
    let parts: Vec<&str> = ok_rest.split('\t').collect();
    let want_ints = json_i64_array(case_node, "ints")?;
    compare_int_tokens(id, &parts, &want_ints)
}

/// Compares parsed `i64` tokens against `want_ints`.
///
/// # Errors
///
/// Returns a diagnostic string on count mismatch, parse error, or value difference.
fn compare_int_tokens(id: &str, tokens: &[&str], want_ints: &[i64]) -> Result<(), String> {
    if tokens.len() != want_ints.len() {
        return Err(format!(
            "{id}: int count mismatch got {}, want {}",
            tokens.len(),
            want_ints.len()
        ));
    }
    for (idx, (&tok, &want)) in tokens.iter().zip(want_ints).enumerate() {
        let got: i64 = tok
            .parse()
            .map_err(|err| format!("{id}[{idx}]: bad int `{tok}`: {err}"))?;
        if got != want {
            return Err(format!("{id}[{idx}]: got {got}, want {want}"));
        }
    }
    Ok(())
}
