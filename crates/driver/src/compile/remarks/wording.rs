//! What a remark says: how a loop runs, the first certain reason why it does not run faster, and
//! the advice that was measured to help.

use super::bodies::{Facts, Why};
use super::evidence::{At, Entry, Evidence, Optimized};
use super::source::{Kind, Source, SourceLoop};
use super::{Loop, Loops, Remark};
use source::Span;
use std::fmt::Write as _;

/// How a loop ended up in the program.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Run {
    /// It takes this many elements at a time.
    Wide(u32),
    /// It takes one element at a time.
    Single,
    /// Its passes are written out one after another.
    WrittenOut,
    /// It fills or copies memory in one step.
    Block,
    /// Nothing of it is left.
    Gone,
}

impl Loop {
    /// The loop `written` of `source`, of which its fastest copy does `facts`.
    pub(super) fn new(source: Source<'_>, written: SourceLoop, facts: Facts) -> Self {
        let position = |offset: u32| {
            let position = source.file.position(offset);
            (position.line, position.column)
        };
        let start = |span: Span| position(span.start());
        let checks = facts.checks.iter().map(|(span, _)| start(*span));
        let calls = facts.calls.iter().map(|(span, ..)| start(*span));
        Self {
            file: source.file.name().to_owned(),
            start: start(written.span),
            end: position(written.span.end()),
            header: [start(written.header), position(written.header.end())],
            exits: written
                .exits
                .iter()
                .map(|(_, span)| start(*span).0)
                .collect(),
            places: [checks.collect(), calls.collect()],
            fused: Vec::new(),
            stored: None,
            written,
            facts,
        }
    }

    /// Whether the place `at` is in the loop.
    fn holds(&self, at: &At) -> bool {
        let (file, line, column) = at;
        *file == self.file && (self.start..self.end).contains(&(*line, *column))
    }

    /// Whether the place `at` is where the loop decides if another pass runs.
    fn heads(&self, at: &At) -> bool {
        let (file, line, column) = at;
        let [from, to] = self.header;
        *file == self.file
            && ((*line, *column) == self.start || (from..to).contains(&(*line, *column)))
    }

    /// Whether `outer` runs the loop on each of its passes.
    fn is_inside(&self, outer: &Self) -> bool {
        let holds = |start, end| start <= self.start && self.end <= end;
        let [from, to] = outer.header;
        self.file == outer.file
            && (self.start, self.end) != (outer.start, outer.end)
            && holds(outer.start, outer.end)
            && !holds(from, to)
    }

    /// How the loop runs, given the entries of `clang`'s record about it; `None` when it holds a loop
    /// that the program does not write there and they may be about that one.
    fn run(&self, entries: &[&Entry], evidence: &Evidence) -> Option<Run> {
        let named = |pass: &str, name: &str| {
            let mut entries = entries.iter();
            entries.any(|it| it.pass == pass && it.name.starts_with(name))
        };
        let wide = entries.iter().filter(|it| it.width.is_some());
        let sure = wide.clone().filter(|it| self.heads(&it.at));
        if let Some(width) = sure.filter_map(|it| it.width).max() {
            return Some(Run::Wide(width));
        }
        if let Some(width) = wide.filter_map(|it| it.width).max() {
            return (!self.facts.hides).then_some(Run::Wide(width));
        }
        let missed = named("loop-vectorize", "");
        Some(if named("loop-idiom", "ProcessLoop") && !missed {
            Run::Block
        } else if named("loop-unroll", "FullyUnrolled") && !missed {
            if self.facts.hides {
                return None;
            }
            Run::WrittenOut
        } else if evidence.places.iter().any(|at| self.holds(at)) {
            // `clang` says something of every innermost loop. One it is silent on holds another,
            // from a function put in place of its call, as the loop over a simulation's steps does.
            if !missed && self.obstacle(evidence).is_none() {
                return None;
            }
            Run::Single
        } else {
            Run::Gone
        })
    }

    /// What alone keeps `clang` from taking more than one element at a time: the first of what ends
    /// the loop early, what it checks and what it calls.
    fn obstacle(&self, evidence: &Evidence) -> Option<String> {
        let at = |(line, column): (u32, u32)| (self.file.clone(), line, column);
        let [checks, calls] = &self.places;
        if self.facts.leaves
            && let Some(((word, _), line)) = self.written.exits.iter().zip(&self.exits).next()
        {
            return Some(format!("the `{word}` on line {line} may end it early"));
        }
        let mut left = self.facts.checks.iter().zip(checks);
        if let Some(((_, text), _)) = left.find(|(_, place)| evidence.checks.contains(&at(**place)))
        {
            return Some(format!("{text} is checked on every pass"));
        }
        let mut left = self.facts.calls.iter().zip(calls);
        if let Some(((_, (verb, object), _), _)) =
            left.find(|(_, place)| evidence.calls.contains(&at(**place)))
        {
            return Some(
                if self.written.kind == Kind::Comprehension && object.starts_with('[') {
                    "each value is appended to the list".to_owned()
                } else {
                    format!("it {verb} `{object}` on every pass")
                },
            );
        }
        let mut calls = self.facts.calls.iter();
        let (_, (_, object), _) = calls.find(|(.., raises)| *raises)?;
        Some(format!("it ends early when `{object}` raises an error"))
    }

    /// Why the loop, which has no [`obstacle`](Self::obstacle), takes one element at a time, where
    /// what `clang` says of it points to a certain reason.
    fn reason(&self, entries: &[&Entry]) -> Option<String> {
        let says = |word: &str| {
            let mut entries = entries.iter().filter(|it| it.pass == "loop-vectorize");
            entries.any(|it| it.name.contains(word))
        };
        if says("VectorizationNotBeneficial") {
            return Some("the compiler expects no gain from taking more".to_owned());
        }
        if self.written.kind == Kind::While && says("CantComputeNumberOfIterations") {
            return Some("only running it tells how many passes it makes".to_owned());
        }
        let plain = |name: &&String| {
            !self.written.sums.contains(name) && !self.written.counters.contains(name)
        };
        let names: Vec<String> = self.facts.carried.iter().filter(plain).cloned().collect();
        if says("NonReductionValue") && !names.is_empty() {
            let names = listed(names.iter().map(|name| format!("`{name}`")));
            return Some(format!("each pass needs the {names} of the pass before"));
        }
        // Some releases of `clang` keep `a[i - 1]` from the pass before in place of reading it.
        let (element, array) = self.written.reread.first()?;
        let is_one = self.written.reread.len() == 1;
        (says("Unsafe") || says("NonReductionValue")).then(|| {
            if is_one {
                format!("it reads `{element}`, which an earlier pass may have written")
            } else {
                format!("it reads elements of `{array}` that an earlier pass may have written")
            }
        })
    }

    /// How a remark names the loop, with the other statements that run in it, and the verb for
    /// how it runs.
    fn subject(&self) -> (String, &'static str) {
        let what = match self.written.kind {
            Kind::Comprehension => "this comprehension",
            Kind::Statement => "this statement",
            _ => "this loop",
        };
        let mut others: Vec<u32> = self.fused.clone();
        others.retain(|&line| line != self.start.0);
        others.sort_unstable();
        others.dedup();
        if others.is_empty() {
            return (what.to_owned(), "runs");
        }
        let lines = if others.len() == 1 { "line" } else { "lines" };
        let others = listed(others.iter().map(u32::to_string));
        let subject = format!("{what} and {lines} {others}");
        (subject, "run as one loop,")
    }

    /// Adds to `message` and `advice` what is to say of an array that the loop stores for a later
    /// statement.
    fn add_stored(&self, message: &mut String, advice: &mut Option<String>) {
        if let Some((stored, reader)) = &self.stored {
            let name = &stored.name;
            match stored.why {
                Why::ReadAgain => {
                    let _ = write!(
                        message,
                        ", and stores `{name}`, which is read more than once"
                    );
                }
                Why::Integers(_) => {
                    let _ = write!(message, ", and stores `{name}`, an array of whole numbers");
                    *advice = Some(format!(
                        "written into line {reader} in place of `{name}`, it runs in that line's loop"
                    ));
                }
            }
        }
    }

    /// The remark on the loop, which ends up as `run`.
    fn remark(&self, run: Run, entries: &[&Entry], evidence: &Evidence) -> Remark {
        let (subject, verb) = self.subject();
        let parallel = match self.written.kind {
            Kind::Parallel => " on every core,",
            _ => "",
        };
        let mut message = match run {
            Run::Wide(width) => format!("{subject} {verb}{parallel} {width} elements at a time"),
            Run::Single => format!("{subject} {verb}{parallel} one element at a time"),
            Run::WrittenOut => {
                format!("the few passes of {subject} are written out one after another")
            }
            Run::Block => format!("{subject} became a single fill or copy of memory"),
            Run::Gone => format!(
                "nothing is left of {subject}: its result is not used, or was worked out while building"
            ),
        };
        let mut advice = None;
        let sums = self.written.sums.iter();
        let sums: Vec<&String> = sums.filter(|it| self.facts.floats.contains(*it)).collect();
        let is_sum = self.written.kind == Kind::Simd && !sums.is_empty();
        let obstacle = self.obstacle(evidence);
        match run {
            // Lowering wrote the eight sums, whose instructions `clang` joins in a later pass, so
            // its record of this loop is about the passes left over at the end.
            Run::Wide(_) | Run::Single if is_sum && obstacle.is_none() => {
                let names = listed(sums.iter().map(|name| format!("`{name}`")));
                message = format!("{subject} adds to {names} in eight sums side by side");
            }
            Run::Single => {
                if let Some(reason) = obstacle.or_else(|| self.reason(entries)) {
                    message += ", because ";
                    message += &reason;
                    if self.written.is_counting && reason.starts_with("the index") {
                        advice = Some(
                            "`for` over a `range` checks its indices once, before the loop starts, \
                             and not on every pass"
                                .to_owned(),
                        );
                    }
                }
            }
            Run::Wide(_)
                if matches!(self.written.kind, Kind::For | Kind::While) && !sums.is_empty() =>
            {
                let names = listed(sums.iter().map(|name| format!("`{name}`")));
                let _ = write!(message, ", but adds to {names} in order, one after another");
                if self.written.is_range {
                    advice = Some(
                        "`simd(range(...))` adds in eight sums side by side, up to four times as \
                         fast; the last digits may differ"
                            .to_owned(),
                    );
                }
            }
            _ => {}
        }
        self.add_stored(&mut message, &mut advice);
        Remark {
            file: self.file.clone(),
            line: self.start.0,
            message,
            advice,
        }
    }
}

impl Loops {
    /// What to say of each loop, in the order of the files and lines, once `clang` has made
    /// `optimized` of the program's modules. A loop around other loops is left out, unless the
    /// passes of those are written out; so is one that holds a loop the program does not write,
    /// when `clang`'s record does not say which of the two it is about.
    ///
    /// ```
    /// use driver::Loops;
    ///
    /// assert!(Loops::default().remarks(&[]).is_empty());
    /// ```
    ///
    /// Cost: one look through each module's text, and one at each loop for each entry of the
    /// record.
    #[must_use]
    pub fn remarks(&self, optimized: &[Optimized]) -> Vec<Remark> {
        let evidence = Evidence::read(optimized);
        let mut entries: Vec<Vec<&Entry>> = vec![Vec::new(); self.loops.len()];
        for entry in &evidence.entries {
            let around = self.loops.iter().enumerate();
            let innermost = around
                .filter(|(_, it)| it.holds(&entry.at))
                .min_by_key(|(_, it)| it.written.span.end() - it.written.span.start());
            if let Some((index, _)) = innermost {
                entries[index].push(entry);
            }
        }
        let runs: Vec<Option<Run>> = self
            .loops
            .iter()
            .zip(&entries)
            .map(|(it, entries)| it.run(entries, &evidence))
            .collect();
        let mut remarks = Vec::new();
        for (index, it) in self.loops.iter().enumerate() {
            let inside = self
                .loops
                .iter()
                .zip(&runs)
                .filter(|(inner, _)| inner.is_inside(it));
            let mut inner = inside.map(|(_, run)| *run).peekable();
            let is_outer = inner.peek().is_some();
            let is_seen = entries[index].iter().any(|entry| it.heads(&entry.at));
            if is_outer && !(is_seen && inner.all(|run| run == Some(Run::WrittenOut))) {
                continue;
            }
            if let Some(run) = runs[index] {
                remarks.push(it.remark(run, &entries[index], &evidence));
            }
        }
        remarks
    }
}

/// `items` as a sentence lists them: `a`, `a and b`, or `a, b and c`.
fn listed(items: impl Iterator<Item = String>) -> String {
    let mut items: Vec<String> = items.collect();
    let last = items.pop().unwrap_or_default();
    if items.is_empty() {
        last
    } else {
        format!("{} and {last}", items.join(", "))
    }
}

#[cfg(test)]
mod tests {
    use crate::{Optimized, Session};
    use std::fmt::Write as _;

    /// What is said of `program` when `clang` leaves an instruction at each of `places`, a failed
    /// check's panic at each of `checks`, and the entries `record` of a loop's pass, name, line
    /// and column.
    fn said(
        program: &str,
        places: &[(u32, u32)],
        checks: &[(u32, u32)],
        record: &[(&str, &str, u32, u32)],
    ) -> Vec<String> {
        let mut session = Session::new();
        session.add_file("main.byn", program).unwrap();
        let (_, loops) = session.compile_with_remarks(Some("/p"), 1).unwrap();
        let mut module = String::new();
        for id in 0..places.len() {
            let _ = writeln!(module, "  fence seq_cst, !dbg !{}", id + 10);
        }
        for id in 0..checks.len() {
            let id = id + 10 + places.len();
            let _ = writeln!(module, "  call void @baryon_rt_panic_index(), !dbg !{id}");
        }
        module += "!1 = !DIFile(filename: \"main.byn\")\n!2 = !DISubprogram(file: !1)\n";
        for (id, (line, column)) in places.iter().chain(checks).enumerate() {
            let id = id + 10;
            let _ = writeln!(
                module,
                "!{id} = !DILocation(line: {line}, column: {column}, scope: !2)"
            );
        }
        let entry = |(pass, name, line, column): &(&str, &str, u32, u32)| {
            let (name, width) = match name.split_once(' ') {
                Some((name, width)) => (name, format!("  - VectorizationFactor: '{width}'\n")),
                None => (*name, String::new()),
            };
            format!(
                "--- !Analysis\nPass: {pass}\nName: {name}\nDebugLoc: {{ File: main.byn, \
                 Line: {line}, Column: {column} }}\nArgs:\n{width}...\n"
            )
        };
        let record = record.iter().map(entry).collect();
        let optimized = Optimized { record, module };
        let remarks = loops.remarks(&[optimized]);
        remarks.iter().map(ToString::to_string).collect()
    }

    /// A `while` loop that counts, whose index clang could not free of its check.
    const COUNTED: &str = "def double(a: InOut[Array[f64, 1]], n: int):\n    i = 0\n    \
                           while i < n:\n        a[i] = a[i] * 2.0\n        i += 1\n\n\n\
                           def main():\n    a = Array([1.0, 2.0])\n    double(a, len(a))\n    \
                           print(a)\n";

    #[test]
    fn a_counting_while_loop_with_a_check_should_be_a_for_loop() {
        assert_eq!(
            said(COUNTED, &[(4, 9)], &[(4, 11)], &[]),
            [
                "main.byn:3: this loop runs one element at a time, because the index in `a[i]` is \
              checked on every pass\n  = note: `for` over a `range` checks its indices once, \
              before the loop starts, and not on every pass"
            ]
        );
    }

    #[test]
    fn a_simd_sum_is_eight_sums() {
        let program = "def total(a: Array[f64, 1]) -> f64:\n    total = 0.0\n    \
                       for i in simd(range(len(a))):\n        total += a[i]\n    return total\n\n\n\
                       def main():\n    print(total(Array([1.0, 2.0])))\n";
        // What is left over after the last eight runs one at a time, which is all `clang` says.
        let record = [("loop-vectorize", "VectorizationNotBeneficial", 3, 14)];
        assert_eq!(
            said(program, &[(4, 18)], &[], &record),
            ["main.byn:3: this loop adds to `total` in eight sums side by side"]
        );
    }

    #[test]
    fn a_reason_nobody_knows_is_left_out() {
        assert_eq!(
            said(
                COUNTED,
                &[(4, 9)],
                &[],
                &[("loop-vectorize", "SomethingNew", 3, 11)]
            ),
            ["main.byn:3: this loop runs one element at a time"]
        );
    }

    #[test]
    fn a_loop_may_be_gone_or_written_out_or_one_copy() {
        assert_eq!(
            said(COUNTED, &[(2, 9)], &[], &[]),
            [
                "main.byn:3: nothing is left of this loop: its result is not used, or was worked \
              out while building"
            ]
        );
        assert_eq!(
            said(
                COUNTED,
                &[],
                &[],
                &[("loop-unroll", "FullyUnrolled", 3, 11)]
            ),
            ["main.byn:3: the few passes of this loop are written out one after another"]
        );
        let copied = [("loop-idiom", "ProcessLoopStoreOfLoopLoad", 4, 9)];
        assert_eq!(
            said(COUNTED, &[], &[], &copied),
            ["main.byn:3: this loop became a single fill or copy of memory"]
        );
    }

    #[test]
    fn what_an_earlier_pass_wrote_is_named() {
        let program = |value: &str| {
            format!(
                "def follow(a: InOut[Array[f64, 1]]):\n    for i in range(1, len(a) - 1):\n        \
                 a[i] = {value}\n\n\ndef main():\n    a = Array([1.0, 2.0, 3.0])\n    follow(a)\n    \
                 print(a)\n"
            )
        };
        // `clang` 18 finds the read unsafe, and 15 keeps the element from the pass before.
        for name in ["UnsafeDep", "NonReductionValueUsedOutsideLoop"] {
            let record = [("loop-vectorize", name, 3, 16)];
            assert_eq!(
                said(&program("a[i - 1] * 0.5"), &[(3, 9)], &[], &record),
                [
                    "main.byn:2: this loop runs one element at a time, because it reads `a[i - 1]`, \
                  which an earlier pass may have written"
                ]
            );
            assert_eq!(
                said(&program("a[i - 1] + a[i + 1]"), &[(3, 9)], &[], &record),
                [
                    "main.byn:2: this loop runs one element at a time, because it reads elements of \
                  `a` that an earlier pass may have written"
                ]
            );
        }
    }

    #[test]
    fn a_loop_around_others_is_left_out_unless_they_are_written_out() {
        let program = "def fill(a: InOut[Array[f64, 2]]):\n    for i in range(len(a)):\n        \
                       for j in range(3):\n            a[i, j] = 1.0\n\n\ndef main():\n    \
                       a = Array[f64, 2].zeros((2, 3))\n    fill(a)\n    print(a)\n";
        let wide = ("loop-vectorize", "Vectorized 2", 3, 18);
        assert_eq!(
            said(
                program,
                &[(4, 13)],
                &[],
                &[wide, ("loop-vectorize", "MissedDetails", 2, 14)]
            ),
            ["main.byn:3: this loop runs 2 elements at a time"]
        );
        let written_out = ("loop-unroll", "FullyUnrolled", 3, 18);
        let wide = ("loop-vectorize", "Vectorized 4", 2, 14);
        assert_eq!(
            said(program, &[(4, 13)], &[], &[written_out, wide]),
            [
                "main.byn:2: this loop runs 4 elements at a time",
                "main.byn:3: the few passes of this loop are written out one after another"
            ]
        );
    }
}
