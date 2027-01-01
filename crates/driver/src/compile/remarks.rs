//! Why a loop is slow: what `baryon build --remarks` says of each loop of a program's own files
//! (roadmap 3.7).
//!
//! Three sources answer, each only what it knows for certain. The source says where a loop stands
//! and what may end it early ([`source`]). The compiler's own passes say which array statements
//! became one loop, and which checks are still made on every pass ([`bodies`]). `clang` says how
//! many elements a loop takes at a time, and what is left of the checks and calls
//! ([`evidence`]). `clang` also gives reasons of its own, but words them for people who write
//! compilers, and other releases word them otherwise, so they only choose between reasons found
//! here. A loop that runs one element at a time for a reason nobody here knows is reported
//! without one.
//!
//! A loop is in the program several times: without its index checks, for arrays whose elements lie
//! next to each other, and once more in each function that holds a copy of the one it is in. The
//! remark is about the fastest of them.

mod bodies;
mod evidence;
mod source;
mod wording;

pub use evidence::Optimized;

use super::{Program, Split, instances, queries};
use crate::{Profile, Session};
use ::source::Span;
use bodies::{Facts, Stored, Why};
use diagnostics::Diagnostic;
use source::{Source, SourceLoop};
use std::collections::BTreeMap;
use std::fmt;
use types::TypeDb;

/// One line of what `baryon build --remarks` prints: how one loop of the program runs, and why.
/// Its text form is the line, and the advice on a line below it when there is some.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Remark {
    /// The file's name in the package, such as `physics/nbody.byn`.
    pub file: String,
    /// The line the loop starts on, counted from 1.
    pub line: u32,
    /// How the loop runs, and why it does not run faster where that is certain.
    pub message: String,
    /// What would make it faster, where there is a sure answer.
    pub advice: Option<String>,
}

impl fmt::Display for Remark {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}:{}: {}", self.file, self.line, self.message)?;
        if let Some(advice) = &self.advice {
            write!(formatter, "\n  = note: {advice}")?;
        }
        Ok(())
    }
}

/// The loops of a program's own files and what the compiler's own passes made of each, which
/// [`Session::compile_with_remarks`] gives beside the program's modules.
#[derive(Clone, Debug, Default)]
pub struct Loops {
    /// The loops, in the order of their files and lines.
    loops: Vec<Loop>,
}

/// One loop of the program, with places as lines and columns.
#[derive(Clone, Debug)]
struct Loop {
    /// What its text says.
    written: SourceLoop,
    /// What its fastest copy does on every pass.
    facts: Facts,
    /// The name of its file.
    file: String,
    /// Where it starts.
    start: (u32, u32),
    /// Where it ends.
    end: (u32, u32),
    /// Where what decides whether another pass runs starts and ends.
    header: [(u32, u32); 2],
    /// The line of each statement in `written.exits`.
    exits: Vec<u32>,
    /// The line and column of each of `facts.checks`, then of each of `facts.calls`.
    places: [Vec<(u32, u32)>; 2],
    /// The lines of the other statements that run in this one's loop.
    fused: Vec<u32>,
    /// The array it stores for a later statement, with the line of the one that reads it.
    stored: Option<(Stored, u32)>,
}

impl Session {
    /// The package compiled as [`compile_parts`](Self::compile_parts) does for a release build,
    /// with the loops of its own files, which say why each runs as it does once `clang` has
    /// optimized the modules ([`Loops::remarks`]). The modules are the same to the byte.
    ///
    /// ```
    /// use driver::{Optimized, Session};
    ///
    /// let text = "def last(xs: Array[f64, 1]) -> f64:\n    kept = 0.0\n    for x in xs:\n        \
    ///             kept = 0.5 * kept + x\n    return kept\n\ndef main():\n    \
    ///             print(last(Array([1.0, 2.0])))\n";
    /// let mut session = Session::new();
    /// session.add_file("main.byn", text)?;
    /// let (modules, loops) = session.compile_with_remarks(Some("/heat"), 1).unwrap();
    /// assert_eq!(modules.len(), 1);
    ///
    /// // What `clang` writes, cut short here: an instruction of line 4 is left.
    /// let module = "  %2 = fmul double %1, 5.0e-01, !dbg !3\n!1 = !DIFile(filename: \"main.byn\")\n\
    ///               !2 = !DISubprogram(file: !1)\n\
    ///               !3 = !DILocation(line: 4, column: 16, scope: !2)\n";
    /// let record = "--- !Analysis\nPass: loop-vectorize\n\
    ///               Name: NonReductionValueUsedOutsideLoop\n\
    ///               DebugLoc: { File: main.byn, Line: 3, Column: 14 }\n";
    /// let optimized = Optimized { record: record.into(), module: module.into() };
    /// assert_eq!(
    ///     loops.remarks(&[optimized])[0].to_string(),
    ///     "main.byn:3: this loop runs one element at a time, because each pass needs the `kept` \
    ///      of the pass before",
    /// );
    /// # Ok::<(), source::SourceError>(())
    /// ```
    ///
    /// Cost: that of `compile_parts`, and the first passes over the program's own functions once
    /// more.
    ///
    /// # Errors
    ///
    /// The same as [`compile`](Self::compile).
    pub fn compile_with_remarks(
        &self,
        root: Option<&str>,
        parts: usize,
    ) -> Result<(Vec<String>, Loops), Vec<Diagnostic>> {
        let split = Split::parts(Profile::Release, parts);
        let built = self.program(root, Profile::Release, Program::Main, split)?;
        let db: &dyn TypeDb = &self.database;
        let settings = queries::Settings::new(db, self.package, root.map(str::to_owned), true);
        let mut loops = Vec::new();
        for &file in &self.files {
            let source = Source {
                tree: db.parse(file).tree(),
                file: file.source(db),
            };
            let mut written = source.loops();
            let mut statements = bodies::Statements::default();
            let own = || {
                let wanted = built.functions.iter().copied();
                wanted.filter(|wanted| wanted.item(db).file(db) == file)
            };
            for wanted in own() {
                let Ok(body) = queries::prepared(db, settings, wanted, instances::Until::Fused)
                else {
                    continue;
                };
                let found = bodies::statements(db, &body);
                statements.stored.extend(found.stored);
                statements.fused.extend(found.fused);
            }
            statements.fused.sort_by_key(|(span, _)| span.start());
            statements.fused.dedup_by_key(|(span, _)| *span);
            let first = written.len();
            let spans = statements.fused.iter();
            written.extend(spans.map(|&(span, _)| SourceLoop::statement(span)));
            let mut facts = BTreeMap::new();
            for wanted in own() {
                if let queries::Ready::Body(body) = queries::ready_body(db, settings, wanted) {
                    bodies::facts(db, body, source, &written, &mut facts);
                }
            }
            for (index, facts) in facts {
                let mut made = Loop::new(source, written[index].clone(), facts);
                if let Some((span, fused)) = index
                    .checked_sub(first)
                    .and_then(|index| statements.fused.get(index))
                {
                    made.fused = fused.iter().map(|&it| line(source, it)).collect();
                    let mut stored = statements.stored.iter().filter(|(it, _)| it == span);
                    made.stored = stored.next().map(|(_, stored)| {
                        let reader = match stored.why {
                            Why::Integers(reader) => line(source, reader),
                            Why::ReadAgain => 0,
                        };
                        (stored.clone(), reader)
                    });
                }
                loops.push(made);
            }
        }
        loops.sort_by(|one, other| (&one.file, one.start).cmp(&(&other.file, other.start)));
        Ok((built.modules, Loops { loops }))
    }
}

/// The line that `span` starts on.
fn line(source: Source<'_>, span: Span) -> u32 {
    source.file.position(span.start()).line
}
