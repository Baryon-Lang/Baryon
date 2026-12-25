//! pandas's exponentially weighted reductions of a column (roadmap 3.13.62), built and run:
//! `a.ewm(span=10).mean()`, `sum`, `var` and `std`. pandas 3.1.2 prints the same digits for the
//! same lines.

use super::time_columns::run;
use super::{baryon_build, package, stderr};
use std::process::Command;

/// The program of `weighted_reductions_are_those_of_pandas`.
const PROGRAM: &str = r"from math import nan, inf


def main() -> None:
    maybe: list[int | None] = [None, 2, None, 5, 1]
    s = Array([1.0, 2.0, nan, 4.0, nan, nan, 2.5, 3.0])
    print(s.ewm(span=3).mean().tolist(), s.ewm(span=3).sum().tolist())
    print(s.ewm(span=3).var().tolist(), s.ewm(span=3).std(bias=True).tolist())
    print(s.ewm(com=0.7, adjust=False).mean().tolist(), s.ewm(com=0.7, adjust=False).std().tolist())
    print(s.ewm(alpha=0.3, ignore_na=True).mean().tolist(), s.ewm(alpha=0.3, ignore_na=True).var().tolist())
    print(s.ewm(halflife=2, adjust=False, ignore_na=True).mean().tolist(), s.ewm(halflife=2, adjust=False, ignore_na=True).var(bias=True).tolist())
    print(s.ewm(2.0, min_periods=3).mean().tolist(), s.ewm(2.0, min_periods=3).sum().tolist())
    o = Array(maybe)
    print(o.ewm(span=2).mean().tolist(), Array([3, 3, 1]).ewm(span=2).mean(), Array([1.0, inf, 2.0]).ewm(com=1).var().tolist())
    print(s[:0].ewm(com=1).mean(), Array([0.1, 0.1, 0.1]).ewm(span=5).mean().tolist())
    print(s.ewm(alpha=1.0).mean().tolist(), s.ewm(alpha=1.0).var().tolist())
";

/// What [`PROGRAM`] prints.
const PRINTED: &str = r"[1.0, 1.6666666666666667, 1.6666666666666667, 3.3636363636363638, 3.3636363636363638, 3.3636363636363638, 2.6266666666666665, 2.8620689655172415] [1.0, 2.5, 1.25, 4.625, 2.3125, 1.15625, 3.078125, 4.5390625]
[nan, 0.5, 0.5, 2.6538461538461546, 2.6538461538461546, 2.6538461538461546, 1.0041095890410963, 0.25682478218780264] [0.0, 0.4714045207910317, 0.4714045207910317, 1.067940011315521, 1.067940011315521, 1.067940011315521, 0.510511725842044, 0.3588290414083609]
[1.0, 1.5882352941176472, 1.5882352941176472, 3.4603814128391077, 3.4603814128391077, 3.4603814128391077, 2.601890140613614, 2.8360724108408997] [nan, 0.7071067811865476, 0.7071067811865476, 1.6924377418071996, 1.6924377418071996, 1.6924377418071999, 1.0167375071235294, 0.48345492064900847]
[1.0, 1.5882352941176472, 1.5882352941176472, 2.6894977168949774, 2.6894977168949774, 2.6894977168949774, 2.6146861429135413, 2.753633118171] [nan, 0.5, 0.5, 2.4634703196347028, 2.4634703196347028, 2.4634703196347028, 1.3506481566608444, 0.8629348736023141]
[1.0, 1.2928932188134525, 1.2928932188134525, 2.085786437626905, 2.085786437626905, 2.085786437626905, 2.207106781186548, 2.439339828220179] [0.0, 0.20710678118654752, 0.20710678118654752, 1.664213562373095, 1.664213562373095, 1.664213562373095, 1.2123106012293745, 0.9874368670764581]
[nan, nan, nan, 2.9787234042553195, 2.9787234042553195, 2.9787234042553195, 2.6628959276018107, 2.830566295201274] [nan, nan, nan, 5.185185185185185, 3.4567901234567904, 2.304526748971194, 4.036351165980796, 5.690900777320531]
[nan, 2.0, 2.0, 4.7, 2.0] [3.         3.         1.61538462] [nan, nan, 0.5]
[] [0.1, 0.1, 0.1]
[1.0, 2.0, 2.0, 4.0, 4.0, 4.0, 2.5, 3.0] [nan, nan, nan, nan, nan, nan, nan, nan]
";

/// Each reduction, by each of the four ways to say how fast the weights fall, with `adjust`,
/// `ignore_na`, `min_periods` and `bias`, on whole numbers, floats with NaN and an infinity, a
/// column that may hold `None`, an empty one and equal values.
#[test]
fn weighted_reductions_are_those_of_pandas() {
    let (printed, _) = run("column_weights", PROGRAM, &[], &[]).unwrap();
    assert_eq!(printed, PRINTED);
}

/// The program of `arguments_are_worked_out_as_written_and_checked`.
const ORDER: &str = r#"
def said(name: str, value: int) -> int:
    print(name)
    return value


def main() -> None:
    a = Array([1.0, 2.0])
    print(a.ewm(min_periods=said("least", 2), span=said("span", 3)).mean())
    print(a.ewm(span=said("span", 3), min_periods=said("least", 2)).mean())
    print(a.ewm(halflife=said("halflife", 0)).std())
"#;

/// The numbers are worked out in the order they are written, and one that is no speed panics with
/// pandas's message.
#[test]
fn arguments_are_worked_out_as_written_and_checked() -> std::io::Result<()> {
    let directory = package("column_weights_order", &[("main.byn", ORDER)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    let printed = "least\nspan\n[       nan 1.66666667]\nspan\nleast\n[       nan 1.66666667]\n\
                   halflife\n";
    assert_eq!(String::from_utf8_lossy(&ran.stdout), printed);
    let error = stderr(&ran);
    assert!(
        !ran.status.success() && error.contains("halflife must satisfy: halflife > 0"),
        "{error}"
    );
    Ok(())
}
