//! Calls of the runtime's correctly rounded mathematical functions, such as
//! `baryon_rt_sin_f64`, whose results are the same bits on every platform.
//!
//! Each is declared `readnone`: LLVM may move a call out of a loop and merge two of the same
//! argument, but it does not know the function and so never folds or rewrites it. That spelling
//! rather than the newer `memory(none)` is the one `clang` 15, the oldest the driver supports,
//! reads too.
//!
//! `speculatable` lets a call whose arguments a loop does not change leave the loop even from
//! behind a check. It would also let LLVM make a call the program skips, `exp(-r)` for an `r` past
//! a cutoff: LLVM knows what its own `exp` costs, but takes one it does not know for as cheap as an
//! addition, and turns the `if` around it into a choice between two values. An
//! `llvm.sideeffect` before each call, which is no instruction in the program, is one LLVM may
//! not move above a test, so the test stays (roadmap 1.9.2156). A call behind a test that eight
//! iterations can share has no such mark, which would stop LLVM from sharing it. It calls a
//! function that is not `speculatable` instead (the `eight_lanes` module).
//!
//! A sine and a cosine written with the same argument both come from
//! `baryon_rt_sin_and_cos_f64`, which computes the two for less than the price of both. They are
//! then the same call, which LLVM merges into one. In a loop LLVM can vectorize, a function of
//! eight angles gives both (the `functions_of_eight` module).

use crate::function::Function;
use mir::{
    Argument, BlockId, Builtin, Callee, MathFunction, Operand, Place, Projection, Rvalue,
    StatementKind, TerminatorKind,
};

impl<'db> Function<'_, '_, 'db> {
    /// Calls the correctly rounded function `name` at the float type `suffix`, `llvm` in LLVM's
    /// words, with `values`, and returns the result.
    pub(crate) fn rounded(
        &mut self,
        name: &str,
        suffix: &str,
        llvm: &str,
        arguments: &[Argument<'db>],
        values: &[String],
    ) -> String {
        let part = match name {
            "sin" if suffix == "f64" => Some(0),
            "cos" if suffix == "f64" => Some(1),
            _ => None,
        };
        let part = part.filter(|_| self.takes_sine_and_cosine(arguments));
        let (symbol, result) = match (part, values) {
            (Some(part), [angle]) if self.lanes.shares_pairs(self.block) => {
                return self.half_of_pair_in_lanes(angle, part == 1);
            }
            (Some(_), _) => ("baryon_rt_sin_and_cos_f64".to_owned(), "{ double, double }"),
            _ => (format!("baryon_rt_{name}_{suffix}"), llvm),
        };
        let parameters = vec![llvm; values.len()].join(", ");
        self.declare(
            &symbol,
            &format!(
                "declare {result} @{symbol}({parameters}) nounwind willreturn speculatable readnone"
            ),
        );
        let (tested, lanes) = if result == llvm {
            self.in_lanes(name, suffix)
        } else {
            (None, String::new())
        };
        // Costs nothing, and keeps a test before the call where it is (the module documentation).
        // One call before the loop does for every iteration where its argument never changes.
        if tested.is_none() && !self.lanes.once(self.block) {
            self.declare("llvm.sideeffect", "declare void @llvm.sideeffect()");
            self.line("call void @llvm.sideeffect()");
        }
        let symbol = tested.unwrap_or(symbol);
        let call = self.emit(&format!(
            "call {result} @{symbol}({}){lanes}",
            values.join(", ")
        ));
        match part {
            Some(part) => self.emit(&format!("extractvalue {result} {call}, {part}")),
            None => call,
        }
    }

    /// Whether the innermost loop around the block being written, or the body outside its loops,
    /// takes both the sine and the cosine of the one argument of `arguments`, as far as its text
    /// shows: two arguments read the same way may still differ, which costs the time of one half
    /// and never a wrong result.
    fn takes_sine_and_cosine(&self, arguments: &[Argument<'db>]) -> bool {
        let angle = self.written(arguments);
        let takes = |wanted: MathFunction| {
            self.body.blocks.iter().enumerate().any(|(index, block)| {
                matches!(
                    &block.terminator.kind,
                    TerminatorKind::Call {
                        callee: Callee::Builtin(Builtin::Math(function)),
                        arguments,
                        ..
                    } if *function == wanted
                        && self.lanes.together(self.block, BlockId::new(index))
                        && self.written(arguments) == angle
                )
            })
        };
        takes(MathFunction::Sin) && takes(MathFunction::Cos)
    }

    /// How the one argument of `arguments` is computed, as text to compare.
    fn written(&self, arguments: &[Argument<'db>]) -> String {
        match arguments {
            [Argument::Owned(operand)] => self.origin(operand, 4),
            _ => format!("{arguments:?}"),
        }
    }

    /// How `operand` is computed: the operation that fills its local, if there is only one such,
    /// with the operands of that one looked up in the same way, up to `depth` steps back.
    fn origin(&self, operand: &Operand<'db>, depth: u32) -> String {
        let (Operand::Copy(place) | Operand::Move(place)) = operand else {
            return format!("{operand:?}");
        };
        let mut path = format!("{:?}", place.local);
        for projection in &place.projections {
            let step = match projection {
                Projection::Index(locals) if depth > 0 => locals
                    .iter()
                    .map(|&local| self.origin(&Operand::Copy(Place::from(local)), depth - 1))
                    .collect::<Vec<_>>()
                    .join(","),
                projection => format!("{projection:?}"),
            };
            path.push_str(&step);
        }
        let mut fills = self
            .body
            .blocks
            .iter()
            .flat_map(|block| &block.statements)
            .filter_map(|statement| match &statement.kind {
                StatementKind::Assign(filled, value) if filled == place => Some(value),
                _ => None,
            });
        let Some(value) = fills.next().filter(|_| depth > 0) else {
            return path;
        };
        // A loop written twice, with and without its checks, fills a local the same way twice.
        if fills.any(|other| other != value) {
            return path;
        }
        match value {
            Rvalue::Use(from) => self.origin(from, depth - 1),
            Rvalue::Unary(operator, from) => {
                format!("{operator:?}({})", self.origin(from, depth - 1))
            }
            Rvalue::Binary(operator, left, right) => format!(
                "{operator:?}({},{})",
                self.origin(left, depth - 1),
                self.origin(right, depth - 1)
            ),
            _ => path,
        }
    }
}
