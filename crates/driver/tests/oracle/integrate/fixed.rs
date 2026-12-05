//! Differential oracle tests for the fixed-sample rules (`trapezoid`, `simpson`,
//! `cumulative_trapezoid`, `romb`) against `scipy.integrate` (`1.18.1`) and `mpmath` (`1.4.1`).

use super::{
    BARYON_HEX_HELPERS, check_array_hex, check_eq, decode_f64, load_manifest, parse_cases,
    run_baryon, run_baryon_panic,
};
use crate::known::{KnownMismatch, assert_oracle_results};

/// Known differential mismatches in the fixed-sample oracle tests.
const KNOWN_FIXED: &[KnownMismatch] = &[];

/// Baryon program exercising `trapezoid`, `simpson`, `cumulative_trapezoid`, and `romb` across
/// short arrays (`n = 0..7`), uniform/non-uniform/reversed/duplicate `x`, `initial=0.0`, and
/// Romberg grids (`k = 0, 1, 2, 3, 4, 6, 8`).
const FIXED_PROGRAM: &str = r#"from math import cos, exp, sin
from integrate import cumulative_trapezoid, romb, simpson, trapezoid


def main():
    for n in range(8):
        y: Array[f64, 1] = Array.zeros(n)
        x_nu: Array[f64, 1] = Array.zeros(n)
        x_rev: Array[f64, 1] = Array.zeros(n)
        for i in range(n):
            fi = f64(i)
            y[i] = (fi + 1.0) * (fi + 1.0) - 0.5 * fi
            x_nu[i] = 0.05 * fi * fi + 0.3 * fi
            x_rev[i] = f64(n) - 0.1 * fi * fi - 0.4 * fi
        print(f"CASE\ttrapz_unif_{n}\t{hex_f64(trapezoid(y, dx=0.25))}")
        print(f"CASE\ttrapz_neg_dx_{n}\t{hex_f64(trapezoid(y, dx=-0.5))}")
        print(f"CASE\ttrapz_zero_dx_{n}\t{hex_f64(trapezoid(y, dx=0.0))}")
        print(f"CASE\ttrapz_nonunif_{n}\t{hex_f64(trapezoid(y, x_nu))}")
        print(f"CASE\ttrapz_rev_{n}\t{hex_f64(trapezoid(y, x_rev))}")
        if n > 0:
            print(f"CASE\tsimpson_unif_{n}\t{hex_f64(simpson(y, dx=0.25))}")
            print(f"CASE\tsimpson_neg_dx_{n}\t{hex_f64(simpson(y, dx=-0.5))}")
            print(f"CASE\tsimpson_zero_dx_{n}\t{hex_f64(simpson(y, dx=0.0))}")
            print(f"CASE\tsimpson_nonunif_{n}\t{hex_f64(simpson(y, x_nu))}")
            print(f"CASE\tsimpson_rev_{n}\t{hex_f64(simpson(y, x_rev))}")
            c0 = cumulative_trapezoid(y, dx=0.25)
            print(f"CASE\tcumtrapz_none_dx_{n}\t{len(c0)}\t{hex_bytes(c0.tobytes())}")
            c1 = cumulative_trapezoid(y, dx=-0.5, initial=0.0)
            print(f"CASE\tcumtrapz_init0_dx_{n}\t{len(c1)}\t{hex_bytes(c1.tobytes())}")
            c2 = cumulative_trapezoid(y, x=x_nu)
            print(f"CASE\tcumtrapz_none_x_{n}\t{len(c2)}\t{hex_bytes(c2.tobytes())}")
            c3 = cumulative_trapezoid(y, x=x_rev, initial=0.0)
            print(f"CASE\tcumtrapz_init0_rev_{n}\t{len(c3)}\t{hex_bytes(c3.tobytes())}")

    x_de = Array([0.0, 1.0, 1.0, 2.0])
    y_de = Array([1.0, 2.0, 3.0, 4.0])
    x_do = Array([0.0, 1.0, 1.0, 2.5, 4.0])
    y_do = Array([1.0, 2.0, 3.0, 5.0, 7.0])
    print(f"CASE\ttrapz_dup_even\t{hex_f64(trapezoid(y_de, x_de))}")
    print(f"CASE\tsimpson_dup_even\t{hex_f64(simpson(y_de, x_de))}")
    print(f"CASE\tsimpson_dup_odd\t{hex_f64(simpson(y_do, x_do))}")
    cd = cumulative_trapezoid(y_de, x=x_de, initial=0.0)
    print(f"CASE\tcumtrapz_dup_even\t{len(cd)}\t{hex_bytes(cd.tobytes())}")

    for k in [0, 1, 2, 3, 4, 6, 8]:
        count = (1 << k) + 1
        y_exp: Array[f64, 1] = Array.zeros(count)
        dx = 2.0 / f64(count - 1)
        for i in range(count):
            t = 2.0 * f64(i) / f64(count - 1)
            y_exp[i] = exp(-t) * cos(t)
        print(f"CASE\tromb_pos_k{k}\t{hex_f64(romb(y_exp, dx=dx))}")
        print(f"CASE\tromb_neg_k{k}\t{hex_f64(romb(y_exp, dx=-dx))}")

    for n in [10, 11]:
        y_cub: Array[f64, 1] = Array.zeros(n)
        dx = 2.0 / f64(n - 1)
        for i in range(n):
            t = 2.0 * f64(i) / f64(n - 1)
            y_cub[i] = 1.0 + 2.0 * t - 3.0 * t * t + 0.5 * t * t * t
        print(f"CASE\tsimpson_cubic_n{n}\t{hex_f64(simpson(y_cub, dx=dx))}")

    y_sin: Array[f64, 1] = Array.zeros(65)
    for i in range(65):
        t = 2.0 * f64(i) / 64.0
        y_sin[i] = sin(t)
    csin = cumulative_trapezoid(y_sin, dx=2.0 / 64.0, initial=0.0)
    print(f"CASE\tcumtrapz_sin65\t{len(csin)}\t{hex_bytes(csin.tobytes())}")
"#;

/// Checks bit-for-bit agreement with `SciPy` across `trapezoid`, `simpson`,
/// `cumulative_trapezoid`, and `romb`, and verifies analytic convergence against `mpmath`
/// (50 digits).
#[test]
fn fixed_rules_match_scipy_and_mpmath() {
    let manifest = load_manifest("fixed.json").expect("read fixed.json");
    let program = format!("{BARYON_HEX_HELPERS}\n{FIXED_PROGRAM}");
    let stdout = run_baryon("integrate_fixed_oracle", &program).expect("run fixed oracle");
    let map = parse_cases(&stdout).expect("parse fixed output");
    let mut results = Vec::new();

    let scalar_keys: Vec<String> = manifest["scalars"]
        .as_object()
        .expect("scalars object")
        .keys()
        .cloned()
        .collect();
    for key in &scalar_keys {
        let expected_hex = manifest["scalars"][key]["hex"]
            .as_str()
            .expect("scalar hex");
        if key.starts_with("romb_") && !cfg!(target_os = "linux") {
            let got = map
                .get(key)
                .and_then(|h| decode_f64(h).ok())
                .unwrap_or(f64::NAN);
            let want = decode_f64(expected_hex).expect("want f64");
            let outcome = if (got - want).abs() <= 1e-13 * want.abs() + 1e-15 {
                Ok(())
            } else {
                Err(format!("got {got:?}, want {want:?}"))
            };
            results.push((key.clone(), outcome));
        } else {
            check_eq(&mut results, &map, key, expected_hex);
        }
    }

    let array_keys: Vec<String> = manifest["arrays"]
        .as_object()
        .expect("arrays object")
        .keys()
        .cloned()
        .collect();
    for key in &array_keys {
        check_array_hex(&mut results, &map, &manifest, key);
    }

    // Analytic checks against mpmath 50-digit values.
    let cubic_exact = decode_f64(
        manifest["analytic"]["cubic_0_2"]["hex"]
            .as_str()
            .expect("cubic hex"),
    )
    .expect("decode cubic");
    let cubic_got = map
        .get("simpson_cubic_n11")
        .and_then(|h| decode_f64(h).ok())
        .unwrap_or(f64::NAN);
    let cubic_outcome = if (cubic_got - cubic_exact).abs() <= 1e-14 {
        Ok(())
    } else {
        Err(format!("got {cubic_got:?}, mpmath exact {cubic_exact:?}"))
    };
    results.push(("analytic.simpson_cubic_n11".to_owned(), cubic_outcome));

    let exp_cos_exact = decode_f64(
        manifest["analytic"]["exp_cos_0_2"]["hex"]
            .as_str()
            .expect("exp_cos hex"),
    )
    .expect("decode exp_cos");
    let romb_k8 = map
        .get("romb_pos_k8")
        .and_then(|h| decode_f64(h).ok())
        .unwrap_or(f64::NAN);
    let romb_outcome = if (romb_k8 - exp_cos_exact).abs() <= 1e-14 {
        Ok(())
    } else {
        Err(format!("got {romb_k8:?}, mpmath exact {exp_cos_exact:?}"))
    };
    results.push(("analytic.romb_exp_cos_k8".to_owned(), romb_outcome));

    let sin_exact: Vec<f64> = manifest["analytic"]["sin_antideriv_65"]
        .as_array()
        .expect("sin array")
        .iter()
        .map(|v| v.as_f64().expect("f64"))
        .collect();
    let sin_got = map
        .get("cumtrapz_sin65")
        .and_then(|line| line.split_once('\t'))
        .and_then(|(_, hex)| super::decode_f64_vec(hex).ok())
        .unwrap_or_default();
    let sin_outcome =
        super::compare_f64_slices("cumtrapz_sin65", &sin_got, &sin_exact, 0.0, 2.0e-4);
    results.push(("analytic.cumtrapz_sin65".to_owned(), sin_outcome));

    assert_oracle_results("integrate::fixed", KNOWN_FIXED, &results);
}

/// Verifies documented panic behavior when fixed-sample rules receive invalid sample lengths or
/// `initial` values (matching `docs/reference/integration.md`).
#[test]
fn fixed_rules_invalid_inputs_panic_as_documented() {
    let cases = [
        (
            "trapz_len_mismatch",
            "print(trapezoid(Array([1.0, 2.0]), Array([0.0])))",
            "trapezoid needs x as long as y",
        ),
        (
            "simpson_empty",
            "print(simpson(Array.zeros(0)))",
            "simpson needs at least one sample",
        ),
        (
            "simpson_len_mismatch",
            "print(simpson(Array([1.0, 2.0, 3.0]), Array([0.0, 1.0])))",
            "simpson needs x as long as y",
        ),
        (
            "cumtrapz_empty",
            "print(cumulative_trapezoid(Array.zeros(0)))",
            "cumulative_trapezoid needs at least one sample",
        ),
        (
            "cumtrapz_len_mismatch",
            "print(cumulative_trapezoid(Array([1.0, 2.0]), Array([0.0])))",
            "cumulative_trapezoid needs x as long as y",
        ),
        (
            "cumtrapz_bad_initial",
            "print(cumulative_trapezoid(Array([1.0, 2.0]), initial=1.0))",
            "cumulative_trapezoid takes initial=None or initial=0.0",
        ),
        (
            "romb_len_0",
            "print(romb(Array.zeros(0)))",
            "romb needs one plus a power of 2 samples",
        ),
        (
            "romb_len_1",
            "print(romb(Array([1.0])))",
            "romb needs one plus a power of 2 samples",
        ),
        (
            "romb_len_4",
            "print(romb(Array([1.0, 2.0, 3.0, 4.0])))",
            "romb needs one plus a power of 2 samples",
        ),
        (
            "romb_len_6",
            "print(romb(Array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0])))",
            "romb needs one plus a power of 2 samples",
        ),
    ];

    let mut results = Vec::new();
    for (id, stmt, expected_msg) in cases {
        let program = format!(
            "from integrate import cumulative_trapezoid, romb, simpson, trapezoid\n\n\
             def main():\n    {stmt}\n"
        );
        let outcome = match run_baryon_panic(&format!("integrate_fixed_{id}"), &program) {
            Ok((Some(101), stdout, report))
                if stdout.is_empty() && report.contains(expected_msg) =>
            {
                Ok(())
            }
            Ok((code, stdout, report)) => Err(format!(
                "expected exit 101 with `{expected_msg}`, got code={code:?}, \
                 stdout=`{stdout}`, stderr=`{report}`"
            )),
            Err(err) => Err(err),
        };
        results.push((id.to_owned(), outcome));
    }
    assert_oracle_results("integrate::fixed_panics", &[], &results);
}
