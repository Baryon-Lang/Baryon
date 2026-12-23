//! Differential oracle tests for invalid-input panics in `integrate.fixed_quad`,
//! `integrate.dblquad` and `integrate.tplquad` against `scipy.integrate` (`1.18.1`).

use super::{load_manifest, run_baryon_panic};
use crate::known::{KnownMismatch, assert_oracle_results};

/// Known differential mismatches for invalid-input panics.
const KNOWN_MULTI_PANICS: &[KnownMismatch] = &[];

/// Checks invalid-input panics carry `SciPy`'s exact error messages.
#[test]
fn integrate_multi_invalid_panics() {
    let manifest = load_manifest("multi.json").expect("load multi.json");
    let cases = [
        (
            "fq_n0",
            "from integrate import fixed_quad\ndef f(x: f64) -> f64:\n    return x\ndef main():\n    print(fixed_quad(f, 0.0, 1.0, n=0))\n",
            manifest["fixed_quad"]["err_n0"]["message"]
                .as_str()
                .unwrap(),
        ),
        (
            "fq_neg_n",
            "from integrate import fixed_quad\ndef f(x: f64) -> f64:\n    return x\ndef main():\n    print(fixed_quad(f, 0.0, 1.0, n=-3))\n",
            manifest["fixed_quad"]["err_neg_n"]["message"]
                .as_str()
                .unwrap(),
        ),
        (
            "fq_inf_b",
            "from math import inf\nfrom integrate import fixed_quad\ndef f(x: f64) -> f64:\n    return x\ndef main():\n    print(fixed_quad(f, 0.0, inf))\n",
            manifest["fixed_quad"]["err_inf_b"]["message"]
                .as_str()
                .unwrap(),
        ),
        (
            "fq_nan_a",
            "from math import nan\nfrom integrate import fixed_quad\ndef f(x: f64) -> f64:\n    return x\ndef main():\n    print(fixed_quad(f, nan, 1.0))\n",
            "Gaussian quadrature is only available for finite limits.",
        ),
        (
            "dbl_bad_tol",
            "from integrate import IntegrationError, dblquad\ndef f(y: f64, x: f64) -> f64:\n    return x\ndef main() -> Raises[None, IntegrationError]:\n    print(dblquad(f, 0.0, 1.0, 0.0, 1.0, epsabs=-1.0, epsrel=0.0))\n",
            manifest["dblquad"]["err_bad_tol"]["message"]
                .as_str()
                .unwrap(),
        ),
        (
            "dbl_nan_a",
            "from math import nan\nfrom integrate import IntegrationError, dblquad\ndef f(y: f64, x: f64) -> f64:\n    return x\ndef main() -> Raises[None, IntegrationError]:\n    print(dblquad(f, nan, 1.0, 0.0, 1.0))\n",
            "Integration limits must not be NaN.",
        ),
        (
            "tpl_bad_tol",
            "from integrate import IntegrationError, tplquad\ndef f(z: f64, y: f64, x: f64) -> f64:\n    return x\ndef main() -> Raises[None, IntegrationError]:\n    print(tplquad(f, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, epsabs=0.0, epsrel=1e-30))\n",
            manifest["tplquad"]["err_bad_tol"]["message"]
                .as_str()
                .unwrap(),
        ),
        (
            "tpl_nan_q",
            "from math import nan\nfrom integrate import IntegrationError, tplquad\ndef f(z: f64, y: f64, x: f64) -> f64:\n    return x\ndef main() -> Raises[None, IntegrationError]:\n    print(tplquad(f, 0.0, 1.0, 0.0, 1.0, nan, 1.0))\n",
            "Integration limits must not be NaN.",
        ),
    ];
    let mut results = Vec::new();
    for (id, prog, expected_msg) in cases {
        let outcome = run_baryon_panic(&format!("oracle-multi-panic-{id}"), prog).and_then(
            |(code, _stdout, report)| {
                if code == Some(0) {
                    return Err(format!("expected panic for `{id}`, got exit 0"));
                }
                if report.contains(expected_msg) {
                    Ok(())
                } else {
                    Err(format!(
                        "panic for `{id}` missing `{expected_msg}`; got `{report}`"
                    ))
                }
            },
        );
        results.push((id.to_owned(), outcome));
    }
    assert_oracle_results("integrate_multi_panics", KNOWN_MULTI_PANICS, &results);
}
