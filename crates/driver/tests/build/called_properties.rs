//! Calls of what a property gives, `rotation.inverse(1.0, 2.0)` (roadmap 1.7.167). The programs run
//! under Valgrind on Linux.

use super::time_columns::run;
use std::io;

/// The property runs once for each call, the value it made is dropped after it, and a `__call__`
/// with overloads, a keyword or a property that raises or is embedded is called as from a variable.
#[test]
fn a_property_s_value_is_called_and_dropped() -> io::Result<()> {
    let program = r#"class Scale(Struct):
    factor: f64
    log: list[int]

    def __call__(self, x: f64, *, plus: f64 = 0.0) -> f64:
        return self.factor * x + plus

    def __call__(self, x: str) -> str:
        return x + x


class Holder(Struct):
    factor: f64

    @property
    def scale(self) -> Scale:
        print("read")
        return Scale(self.factor, [1, 2])

    @property
    def risky(self) -> Raises[Scale, ValueError]:
        if self.factor < 0.0:
            raise ValueError("negative")
        return Scale(self.factor, [3])


class Outer(Struct):
    inner: Embed[Holder]


def main():
    holder = Holder(2.0)
    print(holder.scale(4.0, plus=1.0), holder.scale("ab"))
    print(Outer(holder.copy()).scale(5.0))
    print([holder.scale(f64(k)) for k in range(2)])
    try:
        print(holder.risky(3.0))
        print(Holder(-1.0).risky(3.0))
    except ValueError as error:
        print(error)
"#;
    let (shown, _) = run("called-properties", program, &[], &[])?;
    let expected = "read\nread\n9.0 abab\nread\n10.0\nread\nread\n[0.0, 2.0]\n6.0\nnegative\n";
    assert_eq!(shown, expected);
    Ok(())
}

/// The inverses of `AstroPy`'s models are called as its guides write it, with its numbers.
#[test]
fn the_inverse_of_a_model_is_called() -> io::Result<()> {
    let program = "from astrobaryon.modeling.models import Rotation2D, Shift


def main() -> Raises[None, RuntimeError]:
    print(Rotation2D(30.0).inverse(1.0, 2.0), Shift(2.5).inverse(1.0))
    print((Shift(1.0) & Shift(2.0) | Rotation2D(30.0)).inverse(1.0, 2.0))
";
    let (shown, _) = run("called-inverses", program, &[], &[])?;
    let expected = "(1.8660254037844386, 1.2320508075688774) -1.5\n\
                    (0.8660254037844386, -0.7679491924311226)\n";
    assert_eq!(shown, expected);
    Ok(())
}

/// The page's example prints what its comments say.
#[test]
fn the_page_s_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/properties.md");
    let section = page.split("\n## Calling what a property gives\n").nth(1);
    let program = section.and_then(|text| text.split("```python\n").nth(1));
    let program = program.and_then(|text| text.split("```").next());
    let (shown, _) = run("called-page", program.unwrap_or_default(), &[], &[])?;
    assert_eq!(shown, "7.0 3.0\n[0.0, 1.0]\n");
    Ok(())
}
