//! The text of the functions of eight numbers that LLVM may call in place of eight calls of a
//! function of one, and the attribute that names one of them (the `eight_lanes` module says when).
//!
//! # A sine and a cosine together
//!
//! `baryon_rt_sin_and_cos_f64` returns two floats, and LLVM cannot vectorize a call that returns
//! two values. So where eight iterations can share the pair, a call returns it as one value of
//! 128 bits, the sine's bits in the lower half and the cosine's in the upper, which LLVM can
//! (roadmap 1.13.31). Eight such values are the eight pairs as the runtime's function of eight
//! writes them, so nothing is moved to pack them.
//!
//! The value is an `fp128`, a float of 128 bits, which no instruction ever computes with. An
//! `i128` holds the same bits, but LLVM keeps one in two integer registers, and the moves to them
//! and back took a tenth of the loop's time.

use crate::eight_lanes::Sharing;
use crate::function::Function;
use std::fmt::Write as _;

/// The start of the text that names a function of eight which takes which of them need it, in
/// LLVM's words for a vector function with a mask.
const MASKED: &str = "\"vector-function-abi-variant\"=\"_ZGV_LLVM_M8v";

/// `module`, the text of an LLVM module, for a `clang` older than version 17: the calls that some
/// iterations of a loop pass by no longer name a function of eight. Such a `clang` calls that
/// function for every element, needed or not, which takes several times as long where few are.
///
/// ```
/// let call = "%y = call double @f(double %x) \
///             \"vector-function-abi-variant\"=\"_ZGV_LLVM_M8v_f(f_of_eight)\"";
/// assert!(!llvm_backend::without_masks(call).contains("_ZGV_LLVM_M8v"));
/// ```
#[must_use]
pub fn without_masks(module: &str) -> String {
    module.replace(MASKED, "\"baryon-needs-clang-17\"=\"")
}

/// A function of the runtime that has a form for eight numbers, or the sine and cosine together.
#[derive(Clone, Copy)]
struct Shared<'a> {
    /// Its name between `baryon_rt_` and `_f64`, such as `exp`.
    name: &'a str,
    /// What a call gives, in LLVM's words: a `double`, or the two of a pair as an `fp128`.
    element: &'a str,
    /// The names of the numbers it takes.
    parameters: &'a [&'a str],
}

/// The sine and the cosine of one angle together.
const PAIR: Shared<'_> = Shared {
    name: "sin_and_cos",
    element: "fp128",
    parameters: &["x"],
};

impl Shared<'_> {
    /// The symbol of the function of a vector of eight.
    fn symbol(self) -> String {
        format!("baryon_{}_f64x8", self.name)
    }

    /// The symbol of the function of one number for a call every iteration makes.
    fn one(self) -> String {
        let Self { name, element, .. } = self;
        if element == "double" {
            format!("baryon_rt_{name}_f64")
        } else {
            format!("baryon_{name}_f64_packed")
        }
    }

    /// Its parameters of type `ty`, such as `double %x, double %y`.
    fn parameters(self, ty: &str) -> String {
        let named: Vec<String> = (self.parameters.iter())
            .map(|parameter| format!("{ty} %{parameter}"))
            .collect();
        named.join(", ")
    }

    /// The letters LLVM names its parameters with in the attribute: `v`, a vector, for each.
    fn letters(self) -> String {
        "v".repeat(self.parameters.len())
    }

    /// The lines that call the runtime's function of eight for the numbers of its parameters that
    /// the bits of the `i32` `needed` mark, and leave the results in `%all`. `%results` is memory
    /// for them.
    ///
    /// The numbers go in registers of two floats on every processor, as LLVM splits a vector.
    fn call_eight(self, needed: &str) -> String {
        let Self { name, element, .. } = self;
        let mut text = String::new();
        let mut pairs = Vec::new();
        for parameter in self.parameters {
            for pair in 0..4 {
                let first = 2 * pair;
                let _ = writeln!(
                    text,
                    "  %{parameter}{pair} = shufflevector <8 x double> %{parameter}, \
                     <8 x double> poison, <2 x i32> <i32 {first}, i32 {}>",
                    first + 1
                );
                pairs.push(format!("<2 x double> %{parameter}{pair}"));
            }
        }
        let _ = write!(
            text,
            "  call void @baryon_rt_{name}_f64x8(ptr %results, {}, i32 {needed})\n  \
             %all = load <8 x {element}>, ptr %results",
            pairs.join(", ")
        );
        text
    }

    /// The definition of the function of a vector of eight, which calls the runtime's.
    ///
    /// `weak_odr` keeps it until the loop vectorizer looks for it, though nothing calls it before,
    /// and lets every module that needs it hold one.
    fn eight(self) -> String {
        let element = self.element;
        format!(
            "define weak_odr hidden <8 x {element}> @{}({}) nounwind willreturn \
             readnone {{
  %results = alloca <8 x {element}>
{}
  ret <8 x {element}> %all
}}",
            self.symbol(),
            self.parameters("<8 x double>"),
            self.call_eight("255")
        )
    }

    /// The definition of `symbol`, the function of one number under a name of its own, which LLVM
    /// may move as `attributes` say. `noinline` keeps LLVM from seeing through it.
    fn one_named(self, symbol: &str, attributes: &str) -> String {
        let Self { name, element, .. } = self;
        let parameters = self.parameters("double");
        let body = if element == "double" {
            format!(
                "  %one = tail call double @baryon_rt_{name}_f64({parameters})\n  ret double %one"
            )
        } else {
            format!(
                "  %y = call {{ double, double }} @baryon_rt_{name}_f64(double %x)
  %sine = extractvalue {{ double, double }} %y, 0
  %cosine = extractvalue {{ double, double }} %y, 1
  %half = insertelement <2 x double> poison, double %sine, i64 0
  %both = insertelement <2 x double> %half, double %cosine, i64 1
  %packed = bitcast <2 x double> %both to fp128
  ret fp128 %packed"
            )
        };
        format!(
            "define weak_odr hidden {element} @{symbol}({parameters}) noinline nounwind willreturn \
             {attributes} {{\n{body}\n}}"
        )
    }

    /// The definition of the function of a vector of eight for calls behind a test, with which of
    /// the eight need the call. The others get no value.
    ///
    /// With one, it calls the function of one number, which takes a third of the time of eight.
    /// With more, it calls that of eight, which passes over the others.
    fn eight_tested(self) -> String {
        let element = self.element;
        let one = if element == "double" {
            self.one()
        } else {
            self.tested()
        };
        let mut taken = String::new();
        let mut arguments = Vec::new();
        for parameter in self.parameters {
            let _ = writeln!(
                taken,
                "  %{parameter}.one = extractelement <8 x double> %{parameter}, i8 %at"
            );
            arguments.push(format!("double %{parameter}.one"));
        }
        let arguments = arguments.join(", ");
        format!(
            "define weak_odr hidden <8 x {element}> @{}_tested({}, <8 x i1> %needed) \
             nounwind willreturn readnone {{
  %results = alloca <8 x {element}>
  %bits = bitcast <8 x i1> %needed to i8
  %none = icmp eq i8 %bits, 0
  br i1 %none, label %skip, label %some
some:
  %less = sub i8 %bits, 1
  %rest = and i8 %bits, %less
  %single = icmp eq i8 %rest, 0
  br i1 %single, label %one, label %eight
one:
  %at = call i8 @llvm.cttz.i8(i8 %bits, i1 true)
{taken}  %single.result = call {element} @{one}({arguments})
  %placed = insertelement <8 x {element}> poison, {element} %single.result, i8 %at
  ret <8 x {element}> %placed
eight:
  %wide = zext i8 %bits to i32
{}
  ret <8 x {element}> %all
skip:
  ret <8 x {element}> poison
}}",
            self.symbol(),
            self.parameters("<8 x double>"),
            self.call_eight("%wide")
        )
    }

    /// The symbol of the function of one number for a call behind a test.
    fn tested(self) -> String {
        format!("baryon_{}_f64_tested", self.name)
    }
}

impl Function<'_, '_, '_> {
    /// How the call, in the block being written, of the runtime's rounded function `name` at the
    /// float type `suffix` is written so that eight iterations of its loop can share it: the
    /// symbol to call in place of the runtime's, if another, and the attribute of the call, with a
    /// space before it. Nothing where there is no function of eight numbers, or no loop to use it
    /// in.
    pub(crate) fn in_lanes(&mut self, name: &str, suffix: &str) -> (Option<String>, String) {
        let parameters: &[&str] = match name {
            "exp" | "log" | "log2" | "log10" | "sin" | "cos" | "asin" | "atan"
                if suffix == "f64" =>
            {
                &["x"]
            }
            "pow" | "atan2" | "hypot" if suffix == "f64" => &["x", "y"],
            _ => return (None, String::new()),
        };
        let shared = Shared {
            name,
            element: "double",
            parameters,
        };
        match self.lanes.want(self.block) {
            Sharing::No | Sharing::Once => (None, String::new()),
            Sharing::Always => (None, self.name_eight(shared)),
            Sharing::Tested => {
                let attribute = self.name_eight_tested(shared);
                (Some(shared.tested()), attribute)
            }
        }
    }

    /// Calls the function that gives the sine and the cosine of `angle`, an operand with its type,
    /// at once, in a block where `Lanes::shares_pairs` holds. Returns the sine, or the cosine as
    /// `cosine` says. The other half is another call of the same function and argument, which LLVM
    /// merges with this one.
    pub(crate) fn half_of_pair_in_lanes(&mut self, angle: &str, cosine: bool) -> String {
        self.declare(
            "baryon_rt_sin_and_cos_f64",
            "declare { double, double } @baryon_rt_sin_and_cos_f64(double) nounwind willreturn \
             speculatable readnone",
        );
        let (symbol, attribute) = if self.lanes.want(self.block) == Sharing::Tested {
            (PAIR.tested(), self.name_eight_tested(PAIR))
        } else {
            let one = PAIR.one();
            self.declare(&one, &PAIR.one_named(&one, "speculatable readnone"));
            self.declare("llvm.sideeffect", "declare void @llvm.sideeffect()");
            self.line("call void @llvm.sideeffect()");
            (one, self.name_eight(PAIR))
        };
        let pair = self.emit(&format!("call fp128 @{symbol}({angle}){attribute}"));
        let mut bits = self.emit(&format!("bitcast fp128 {pair} to i128"));
        if cosine {
            bits = self.emit(&format!("lshr i128 {bits}, 64"));
        }
        let half = self.emit(&format!("trunc i128 {bits} to i64"));
        self.emit(&format!("bitcast i64 {half} to double"))
    }

    /// Writes the function of eight of `shared`, and returns the attribute of a call that every
    /// iteration makes, which names it.
    fn name_eight(&mut self, shared: Shared<'_>) -> String {
        let runtime = format!("baryon_rt_{}_f64x8", shared.name);
        let pairs = vec!["<2 x double>"; 4 * shared.parameters.len()].join(", ");
        self.declare(
            &runtime,
            &format!("declare void @{runtime}(ptr, {pairs}, i32) nounwind willreturn"),
        );
        let symbol = shared.symbol();
        self.declare(&symbol, &shared.eight());
        let one = shared.one();
        let letters = shared.letters();
        format!(" \"vector-function-abi-variant\"=\"_ZGV_LLVM_N8{letters}_{one}({symbol})\"")
    }

    /// Writes the functions `shared` needs for a call behind a test, and returns the attribute of
    /// the call, which names that of eight.
    fn name_eight_tested(&mut self, shared: Shared<'_>) -> String {
        self.name_eight(shared);
        let one = shared.tested();
        self.declare(&one, &shared.one_named(&one, "readnone"));
        self.declare("llvm.cttz.i8", "declare i8 @llvm.cttz.i8(i8, i1 immarg)");
        let symbol = format!("{}_tested", shared.symbol());
        self.declare(&symbol, &shared.eight_tested());
        // The mark holds the letter of the first parameter.
        let others = &shared.letters()[1..];
        format!(" {MASKED}{others}_{one}({symbol})\"")
    }
}
