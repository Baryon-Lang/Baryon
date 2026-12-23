//! f-strings with a specification made as the program runs, `f"{x:{width}}"` (roadmap 1.7.75),
//! and with `{x=}` and `!r` (roadmap 1.7.76), built and run.

use super::examples::prints;
use super::{baryon_build, package, panic_report, program_command, stderr};
use types::{FormatClass, FormatSpec};

/// The program of [`fstrings_write_what_python_writes`].
const FORMS: &str = r#"
def noisy(name: str, value: int) -> int:
    print("eval", name)
    return value


def main():
    x = 3.14159
    n = 42
    s = "neon"
    w = 10
    p = 3
    print(f"[{x:{w}}] [{x:{w}.{p}f}] [{x:.{p}e}] [{x:0{w}.{p}f}] [{x:>+{w}.{p}}]")
    print(f"[{n:{w}}] [{n:<{w}}] [{n:{w}d}] [{n:0{w}x}] [{n:{w},}] [{n:{'>'}{w}}]")
    print(f"[{s:{w}}] [{s:>{w}}] [{s:*^{w}.{p}}] [{s:.{p}}]")
    for fill in ["*", "é", "0"]:
        for align in ["<", ">", "^"]:
            print(f"[{s:{fill}{align}{w}}] [{n:{fill}{align}{w}}] [{True:{align}{w}}] [{1+2j:{align}{w}}]")
    spec = ">12.2f"
    print(f"[{x:{spec}}] [{x:{''}}] [{n:{''}}] [{s:{''}}] [{True:{''}}] [{1+2j:{''}}]")
    print(f"{noisy('value', 1):{noisy('width', 4)}} {x:{noisy('w', 8)}.{noisy('p', 2)}f}")
    print(f"{x:{w:d}} {x:{w - 2}} {s:{len(s) + 3}}|")
    print(f"{x=} {n=} {s=} {x = } {n =} { n= } {x=:.2f} {s=!s} {s!r} {s=!r} {s=:>8} {n=:}")
    print(f"{s!r:>10}| {n!r:>10}| {n!s:10}| {x!s:.4}| {s=!r:^10}| {n!s:>{w}}|")
    xs = [1, 2]
    ws = ["a", "it's"]
    print(f"{xs=} {ws=} {ws!r} {ws!s:>16} {xs[0]=} {(n)=} {(n + 1) = } {len(xs)=} {n == 42=} {n<=5 = }")
    print(f"{None=} {True=} {ws[1]=} {(1, 'a')=} {'a' + 'b'=} { {'k': 1}=}")
    print(f"""{
        n
        =}""")
    print(f"{s.upper()=} {s[0]=} {x*2=:{w}.{p}f} {n=!s:>{w}}")
    print(rf"\n{s=}\d{n:{w}}", f'{ws[0]:{"-"}>{w}}')
    m = 5
    m = int(m)
    print(f"{f'{m=}':>{w}}", f"{x:{'10'}}{x:{f'.{p}f'}}")
"#;

/// Widths, precisions, fills and alignments read from variables, `{x=}`, and the conversions,
/// against what CPython 3.13 prints for the same program.
#[test]
fn fstrings_write_what_python_writes() {
    prints(
        "fstring-forms",
        FORMS,
        r#"[   3.14159] [     3.142] [3.142e+00] [000003.142] [     +3.14]
[        42] [42        ] [        42] [000000002a] [        42] [        42]
[neon      ] [      neon] [***neo****] [neo]
[neon******] [42********] [1         ] [(1+2j)    ]
[******neon] [********42] [         1] [    (1+2j)]
[***neon***] [****42****] [    1     ] [  (1+2j)  ]
[neonéééééé] [42éééééééé] [1         ] [(1+2j)    ]
[ééééééneon] [éééééééé42] [         1] [    (1+2j)]
[éééneonééé] [éééé42éééé] [    1     ] [  (1+2j)  ]
[neon000000] [4200000000] [1         ] [(1+2j)    ]
[000000neon] [0000000042] [         1] [    (1+2j)]
[000neon000] [0000420000] [    1     ] [  (1+2j)  ]
[        3.14] [3.14159] [42] [neon] [True] [(1+2j)]
eval value
eval width
eval w
eval p
   1     3.14
   3.14159  3.14159 neon   |
x=3.14159 n=42 s='neon' x = 3.14159 n =42  n= 42 x=3.14 s=neon 'neon' s='neon' s=    neon n=42
    'neon'|         42| 42        | 3.14| s=  'neon'  |         42|
xs=[1, 2] ws=['a', "it's"] ['a', "it's"]    ['a', "it's"] xs[0]=1 (n)=42 (n + 1) = 43 len(xs)=2 n == 42=True n<=5 = False
None=None True=True ws[1]="it's" (1, 'a')=(1, 'a') 'a' + 'b'='ab'  {'k': 1}={'k': 1}

        n
        =42
s.upper()='NEON' s[0]='n' x*2=     6.283 n=        42
\ns='neon'\d        42 ---------a
       m=5    3.141593.142
"#,
    )
    .unwrap();
}

/// `{x=}` and `!r` of what Python has not, or shows in other words: units, structs, enums and
/// frames as `print` writes them, a `Path` as Python's `repr` does, and a type parameter.
#[test]
fn repr_of_other_values() {
    let program = r#"
from pathlib import Path
from astrobaryon import units as u


class Color(Enum):
    RED = 1


class Point(Struct):
    x: f64
    name: str


class Row(Struct):
    a: f64


def show[T](value: T, width: int) -> str:
    return f"{value=} {value!r:>{width}}"


def number[T: Float](value: T, width: int) -> str:
    return f"{value:{width}.2f}"


def maybe(value: str | None) -> str:
    return f"{value=} {value!r}"


def main():
    p = Path("a/b")
    c = Color.RED
    q = 3.0 * u.km
    a = Array([1.0, 2.0])
    pt = Point(1.0, "x")
    w = 9
    print(f"{p=} {p!r} {p} {c=} {q=} {q:{w}.2f} {a=} {pt=} {u.km=}")
    print(f"{p!s:>{w}} {q!s:>{w}} {[c]}")
    print(show(1.5, 8), show("t", 8), show([1], 8), number(f32(1.5), 8))
    print(maybe(None), maybe("k"))
    df = DataFrame({"a": a.copy()})
    print(f"{len(df)=} {df=}")
"#;
    prints(
        "fstring-repr",
        program,
        r"p=PosixPath('a/b') PosixPath('a/b') a/b c=Color.RED q=3.0 km      3.00 km a=[1. 2.] pt=Point(x=1.0, name='x') u.km=km
      a/b    3.0 km [Color.RED]
value=1.5      1.5 value='t'      't' value=[1]      [1]     1.50
value=None None value='k' 'k'
len(df)=2 df=     a
0  1.0
1  2.0
",
    )
    .unwrap();
}

/// The specifications [`made_specifications_follow_the_compilers_rules`] tries: every part of the
/// language, alone and together, and mistakes.
const SPECS: &str = "|7|<7|>7|^7|=7|*<7|0>7|é^9|<<7|+|-| |+7|#|#x|#09x|07|<07|*^07|,|_|09,|_x|,x|.2|9.3|\
                     .2f|+9.2f| .1e|.3g|#.0f|,.2f|.1%|E|F|G|d|b|o|x|X|s|.1s|n|c|z.1f|q|.|.f|5>>|7 |\
                     99999999999|.99999999999|7.2.1|٣";

/// The kinds of value a specification formats: a name, a value and its class.
const KINDS: [(&str, &str, FormatClass); 5] = [
    ("i64", "-42", FormatClass::Integer),
    ("f64", "1234.5", FormatClass::Float),
    ("bool", "True", FormatClass::Bool),
    ("str", "\"neon\"", FormatClass::Text),
    ("complex", "1.5-2j", FormatClass::Complex),
];

/// The program that takes a kind and `all`, and compares each specification that fits the kind,
/// made as it runs, with the same one written out; or takes a kind and one specification, and
/// formats with it. With it come the kind, text and message of each that does not fit.
fn agreement() -> (String, Vec<(&'static str, &'static str, String)>) {
    let mut program = vec![
        "import sys\n\n\ndef same(made: str, written: str):\n    \
                       if made != written:\n        print(made, \"is not\", written)\n\n\n\
                       def main():\n    kind = sys.argv[1].copy()\n    \
                       spec = sys.argv[2].copy()\n"
            .to_owned(),
    ];
    let mut failing = Vec::new();
    for (name, value, class) in KINDS {
        program.push(format!(
            "    if kind == \"{name}\":\n        v_{name} = {value}\n        \
             if spec != \"all\":\n            print(f\"{{v_{name}:{{spec}}}}\")\n            \
             return\n"
        ));
        for spec in SPECS.split('|') {
            match FormatSpec::parse(spec).and_then(|parsed| parsed.check(class)) {
                Ok(()) => {
                    program.push(format!(
                        "        same(f\"{{v_{name}:{{\"{spec}\"}}}}\", \
                         f\"{{v_{name}:{spec}}}\")\n"
                    ));
                }
                Err(error) => failing.push((name, spec, error.to_string())),
            }
        }
        program.push(format!("        print(\"{name} done\")\n"));
    }
    (program.concat(), failing)
}

/// A specification made as the program runs is read as the compiler reads one written out: the
/// same parts, the same kinds of value and the same messages, so the runtime's parser and
/// [`FormatSpec`] cannot drift apart.
#[test]
fn made_specifications_follow_the_compilers_rules() {
    let (program, failing) = agreement();
    let directory = package("fstring-agreement", &[("main.byn", &program)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let run = |kind: &str, spec: &str| {
        program_command(&executable)
            .args([kind, spec])
            .output()
            .unwrap()
    };
    for (name, _, _) in KINDS {
        let ran = run(name, "all");
        assert_eq!(
            String::from_utf8_lossy(&ran.stdout),
            format!("{name} done\n"),
            "{}",
            stderr(&ran)
        );
    }
    assert!(failing.len() > 60, "{} specifications fail", failing.len());
    for (name, spec, message) in failing {
        let report = panic_report(&run(name, spec));
        assert!(
            report.starts_with(&format!("panic: {message}\n  --> main.byn:")),
            "`{spec}` of a {name}: {report}, not {message}"
        );
    }
}

/// The program of [`computed_widths_and_precisions_write_what_python_writes`].
const NUMBERS: &str = r#"
def main():
    x = -1234.5678
    y = 42
    n = -7
    t = "neon"
    b = True
    for w in [0, 5, 12]:
        for p in [0, 3]:
            print(f"[{x:{w}.{p}f}] [{x:<{w}.{p}e}] [{x:>+{w}.{p}g}] [{x:*^{w}.{p}}]")
            print(f"[{x:0{w}.{p}f}] [{x:={w},.{p}f}] [{x:.{p}%}] [{x: {w}.{p}f}]")
            print(f"[{t:{w}.{p}}] [{t:^{w}.{p}s}]")
        print(f"[{y:{w}}] [{n:0{w}d}] [{n:<{w}}] [{n:#0{w}x}] [{y:+{w},}] [{b:{w}}]")
        print(f"[{b:<{w}d}] [{t:>{w}}] [{t:{w}s}] [{t:0{w}}]")
    for w in [-1, -5, -12]:
        print(f"[{y:{w}}] [{x:{w}.2f}] [{x:<{w}.1f}] [{n:{w}d}] [{b:{w}}]")
"#;

/// A width and a precision that are integers, which no text is made for: a width of 0, which is
/// the flag for zeros, a negative one, whose `-` is a sign, and every kind of value, against what
/// CPython prints for the same program.
#[test]
fn computed_widths_and_precisions_write_what_python_writes() {
    prints(
        "fstring-numbers",
        NUMBERS,
        "\
[-1235] [-1e+03] [-1e+03] [-1e+03]
[-1235] [-1,235] [-123457%] [-1235]
[] []
[-1234.568] [-1.235e+03] [-1.23e+03] [-1.23e+03]
[-1234.568] [-1,234.568] [-123456.780%] [-1234.568]
[neo] [neo]
[42] [-7] [-7] [-0x7] [+42] [1]
[1] [neon] [neon] [neon]
[-1235] [-1e+03] [-1e+03] [-1e+03]
[-1235] [-1,235] [-123457%] [-1235]
[     ] [     ]
[-1234.568] [-1.235e+03] [-1.23e+03] [-1.23e+03]
[-1234.568] [-1,234.568] [-123456.780%] [-1234.568]
[neo  ] [ neo ]
[   42] [-0007] [-7   ] [-0x07] [  +42] [    1]
[1    ] [ neon] [neon ] [neon0]
[       -1235] [-1e+03      ] [      -1e+03] [***-1e+03***]
[-00000001235] [-      1,235] [-123457%] [       -1235]
[            ] [            ]
[   -1234.568] [-1.235e+03  ] [   -1.23e+03] [*-1.23e+03**]
[-0001234.568] [-  1,234.568] [-123456.780%] [   -1234.568]
[neo         ] [    neo     ]
[          42] [-00000000007] [-7          ] [-0x000000007] [         +42] [           1]
[1           ] [        neon] [neon        ] [neon00000000]
[42] [-1234.57] [-1234.6] [-7] [1]
[   42] [-1234.57] [-1234.6] [   -7] [    1]
[          42] [    -1234.57] [-1234.6     ] [          -7] [           1]
",
    )
    .unwrap();
}

/// A computed width or precision that no specification can hold panics at the interpolation, where
/// Python raises `ValueError`.
#[test]
fn a_computed_number_that_is_no_width_or_precision_panics() {
    let program = "import sys\n\n\ndef main() -> Raises[None, ValueError]:\n    \
                   n = int(sys.argv[2])\n    x = 1.5\n    t = \"neon\"\n    \
                   if sys.argv[1] == \"precision\":\n        print(f\"{x:.{n}f}\")\n    \
                   elif sys.argv[1] == \"text\":\n        print(f\"{t:{n}}\")\n    \
                   elif sys.argv[1] == \"signed\":\n        print(f\"{x:+{n}}\")\n    \
                   else:\n        print(f\"{x:{n}}\")\n";
    let directory = package("fstring-bad-numbers", &[("main.byn", program)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    for (form, number, part) in [
        ("precision", "-1", "precision"),
        ("precision", "4294967296", "precision"),
        ("text", "-5", "width"),
        ("signed", "-5", "width"),
        ("width", "4294967296", "width"),
        ("width", "-9223372036854775808", "width"),
    ] {
        let ran = program_command(&executable)
            .args([form, number])
            .output()
            .unwrap();
        let report = panic_report(&ran);
        assert!(
            report.starts_with(&format!(
                "panic: {number} is not a {part} in a format specification\n  --> main.byn:"
            )),
            "{form} {number}: {report}"
        );
    }
}
